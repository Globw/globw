//! Checking expressions: their types, conversions and the hints they give
//! to variables of still-unknown type.

use crate::ast::{BinOp, Expr, ExprKind, Shape, UnOp};
use crate::builtins::Builtin;
use crate::errors::{Error, Pos};
use crate::lexer::miscased_value_keyword;
use crate::tir::*;

use super::Checker;

/// The placeholder for an expression whose type is not known (yet, or because of an error).
pub(crate) fn unknown(pos: Pos) -> TExpr {
    TExpr { kind: TExprKind::Int(0), ty: Type::Unknown, pos }
}

fn base(kind: TExprKind, t: BaseType, pos: Pos) -> TExpr {
    TExpr { kind, ty: Type::Base(t), pos }
}

/// Folds `+`, `-`, `*` between two numeric literals into a single literal at compile
/// time, so a constant expression like `(5 + 2) * (5 - 4)` costs nothing at run time
/// (it collapses to `7`). Integer overflow is left to the run time, so the result is
/// always identical to evaluating the operation normally.
fn fold_const(op: BinOp, a: &TExpr, b: &TExpr, pos: Pos) -> Option<TExpr> {
    use BinOp::*;
    let int = |k: &TExprKind| if let TExprKind::Int(n) = k { Some(*n) } else { None };
    let real = |k: &TExprKind| match k {
        TExprKind::Int(n) => Some(*n as f64),
        TExprKind::Real(r) => Some(*r),
        _ => None,
    };
    if let (Some(x), Some(y)) = (int(&a.kind), int(&b.kind)) {
        let r = match op {
            Add => x.checked_add(y),
            Sub => x.checked_sub(y),
            Mul => x.checked_mul(y),
            _ => return None,
        }?;
        return Some(base(TExprKind::Int(r), BaseType::Int, pos));
    }
    let (x, y) = (real(&a.kind)?, real(&b.kind)?);
    let r = match op {
        Add => x + y,
        Sub => x - y,
        Mul => x * y,
        _ => return None,
    };
    Some(base(TExprKind::Real(r), BaseType::Real, pos))
}

// ---- grid expression fusion -------------------------------------------------
// A tree of element-wise grid builtins (a+b, a*k, sqrt(a), ...) is collapsed
// into a single `grid.eval` call carrying an RPN program, so the whole
// expression runs in one parallel pass with no temporary grids.

#[derive(Default)]
struct Fuser {
    leaves: Vec<TExpr>,
    scalars: Vec<TExpr>,
    prog: Vec<String>,
}

impl Fuser {
    fn leaf(&mut self, e: TExpr) {
        // the same grid used twice (sqrt(a) and a/3) becomes one leaf, read once
        let k = self.leaves.iter().position(|x| *x == e).unwrap_or_else(|| {
            self.leaves.push(e);
            self.leaves.len() - 1
        });
        self.prog.push(format!("l{}", k));
    }
    fn scalar(&mut self, e: TExpr) {
        self.prog.push(format!("s{}", self.scalars.len()));
        self.scalars.push(e);
    }
    fn walk(&mut self, e: TExpr) {
        use Builtin::*;
        let TExprKind::Builtin(b, mut args) = e.kind else {
            self.leaf(fuse_children(e));
            return;
        };
        match b {
            GridAdd | GridSub | GridMul | GridDiv => {
                let rhs = args.pop().expect("binary");
                let lhs = args.pop().expect("binary");
                self.walk(lhs);
                self.walk(rhs);
                self.prog.push(matches!(b, GridAdd).then(|| "+").or_else(|| matches!(b, GridSub).then(|| "-")).or_else(|| matches!(b, GridMul).then(|| "*")).unwrap_or("/").to_string());
            }
            GridScale | GridOffset | GridSubScalar | GridDivScalar => {
                let s = args.pop().expect("scalar");
                let g = args.pop().expect("grid");
                self.walk(g);
                self.scalar(s);
                self.prog.push(match b {
                    GridScale => "*",
                    GridOffset => "+",
                    GridSubScalar => "-",
                    _ => "/",
                }.to_string());
            }
            GridScalarSub | GridScalarDiv => {
                let s = args.pop().expect("scalar");
                let g = args.pop().expect("grid");
                self.scalar(s);
                self.walk(g);
                self.prog.push(if b == GridScalarSub { "-" } else { "/" }.to_string());
            }
            GridSqrt | GridSquare | GridAbs => {
                let g = args.pop().expect("grid");
                self.walk(g);
                self.prog.push(match b {
                    GridSqrt => "q",
                    GridSquare => "sq",
                    _ => "ab",
                }.to_string());
            }
            _ if crate::library::grid_unary_token(b).is_some() => {
                // tanh, exp, sin, sign, recip, ... fuse as one-arg ops, so a whole
                // activation chain collapses into a single kernel (resident on GPU).
                let g = args.pop().expect("grid");
                self.walk(g);
                self.prog.push(crate::library::grid_unary_token(b).expect("unary").to_string());
            }
            _ if crate::library::grid_binary_token(b).is_some() => {
                // pow, atan2, hypot, mod, maximum, minimum between two arrays fuse
                // as two-arg ops (so they compose and stay resident on the GPU).
                let rhs = args.pop().expect("binary");
                let lhs = args.pop().expect("binary");
                self.walk(lhs);
                self.walk(rhs);
                self.prog.push(crate::library::grid_binary_token(b).expect("binary").to_string());
            }
            _ => self.leaf(fuse_children(TExpr { kind: TExprKind::Builtin(b, args), ty: e.ty, pos: e.pos })),
        }
    }
}

/// Fuses the element-wise grid sub-expressions sitting in the arguments of a node
/// that is NOT itself a fuseable grid operator (a matmul, an append, a reduction,
/// a user function, ...). Without this, a grid expression in argument position --
/// e.g. `nungw.matmul(nungw.scale(a, 2.0), w)` or `append(xs, nungw.exp(g))` --
/// would run op by op and, on the GPU, download instead of staying resident.
fn fuse_children(mut e: TExpr) -> TExpr {
    use TExprKind::*;
    e.kind = match e.kind {
        Builtin(b, args) => Builtin(b, args.into_iter().map(fuse).collect()),
        Call(i, args) => Call(i, args.into_iter().map(fuse).collect()),
        VCall { slot, args } => VCall { slot, args: args.into_iter().map(fuse).collect() },
        New { class, init, ctor, args } => New { class, init, ctor, args: args.into_iter().map(fuse).collect() },
        Elem(p, idx) => Elem(p, idx.into_iter().map(fuse).collect()),
        Index(a, k) => Index(Box::new(fuse(*a)), Box::new(fuse(*k))),
        Length(a) => Length(Box::new(fuse(*a))),
        ListLit(items) => ListLit(items.into_iter().map(fuse).collect()),
        other => other,
    };
    e
}

fn is_fuseable_root(e: &TExpr) -> bool {
    use Builtin::*;
    matches!(&e.kind, TExprKind::Builtin(b, _) if matches!(b,
        GridAdd | GridSub | GridMul | GridDiv | GridScale | GridOffset | GridSubScalar
        | GridScalarSub | GridDivScalar | GridScalarDiv | GridSqrt | GridSquare | GridAbs)
        || crate::library::grid_unary_token(*b).is_some()
        || crate::library::grid_binary_token(*b).is_some())
}

/// Collapses an element-wise grid expression into one fused `grid.eval` call.
pub(crate) fn fuse(e: TExpr) -> TExpr {
    if e.ty != Type::Grid || !is_fuseable_root(&e) {
        // not a fuseable grid op itself, but it may hold grid expressions in its
        // arguments (matmul, append, a reduction, a user call): fuse those.
        return fuse_children(e);
    }
    let pos = e.pos;
    let mut f = Fuser::default();
    f.walk(e);
    let mut args = Vec::with_capacity(1 + f.leaves.len() + f.scalars.len());
    args.push(TExpr { kind: TExprKind::Str(f.prog.join(" ").into()), ty: Type::Base(BaseType::Str), pos });
    args.extend(f.leaves);
    args.extend(f.scalars);
    TExpr { kind: TExprKind::Builtin(Builtin::GridEval, args), ty: Type::Grid, pos }
}

/// Converts an integer expression to real when `target` is real.
pub(crate) fn convert(e: TExpr, target: Option<BaseType>) -> TExpr {
    if target != Some(BaseType::Real) || e.ty != Type::Base(BaseType::Int) {
        return e;
    }
    let pos = e.pos;
    if let TExprKind::Int(n) = &e.kind {
        return base(TExprKind::Real(*n as f64), BaseType::Real, pos);
    }
    base(TExprKind::ToReal(Box::new(e)), BaseType::Real, pos)
}

/// The enum of the elements of a list, or of the values of a dictionary.
pub(crate) fn enum_collection(t: Type) -> Option<u16> {
    let inner = crate::tir::list_elem(t).or_else(|| crate::tir::dict_parts(t).map(|(_, v)| v));
    match inner {
        Some(Type::Enum(id)) => Some(id),
        _ => None,
    }
}

/// True when a value must be converted to show enum names instead of numbers.
pub(crate) fn shows_enum(t: Type) -> bool {
    matches!(t, Type::Enum(_)) || enum_collection(t).is_some()
}

pub(crate) fn to_str(e: TExpr) -> TExpr {
    if e.ty == Type::Base(BaseType::Str) {
        return e;
    }
    let pos = e.pos;
    if let Some(id) = enum_collection(e.ty) {
        // a list or dictionary of enum values, written with their names
        let names: Vec<TExpr> = crate::tir::enum_members(id)
            .into_iter()
            .map(|n| base(TExprKind::Str(n.as_str().into()), BaseType::Str, pos))
            .collect();
        let list = TExpr { kind: TExprKind::ListLit(names), ty: Type::List(Some(BaseType::Str)), pos };
        return base(TExprKind::Builtin(crate::builtins::Builtin::EnumText, vec![e, list]), BaseType::Str, pos);
    }
    if let Type::Enum(id) = e.ty {
        // the name of the value: [names][position + 1]
        let names: Vec<TExpr> = crate::tir::enum_members(id)
            .into_iter()
            .map(|n| base(TExprKind::Str(n.as_str().into()), BaseType::Str, pos))
            .collect();
        let list = TExpr { kind: TExprKind::ListLit(names), ty: Type::List(Some(BaseType::Str)), pos };
        let as_int = TExpr { ty: Type::Base(BaseType::Int), ..e };
        let one = base(TExprKind::Int(1), BaseType::Int, pos);
        let index = base(TExprKind::Binary(BinOp::Add, BaseType::Int, Box::new(as_int), Box::new(one)), BaseType::Int, pos);
        return base(TExprKind::Index(Box::new(list), Box::new(index)), BaseType::Str, pos);
    }
    base(TExprKind::ToStr(Box::new(e)), BaseType::Str, pos)
}

fn numeric(a: BaseType, b: BaseType) -> Option<BaseType> {
    match (a, b) {
        (BaseType::Int, BaseType::Int) => Some(BaseType::Int),
        (BaseType::Int | BaseType::Real, BaseType::Int | BaseType::Real) => Some(BaseType::Real),
        _ => None,
    }
}

fn symbol(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::IntDiv => "div",
        BinOp::Mod => "mod",
        BinOp::Eq => "==",
        BinOp::NotEq => "!=",
        BinOp::Lt => "<",
        BinOp::LtEq => "<=",
        BinOp::Gt => ">",
        BinOp::GtEq => ">=",
        BinOp::And => "and",
        BinOp::Or => "or",
    }
}

impl<'p> Checker<'p> {
    pub(crate) fn expr(&mut self, e: &Expr) -> TExpr {
        let pos = e.pos;
        match &e.kind {
            ExprKind::Int(n) => base(TExprKind::Int(*n), BaseType::Int, pos),
            ExprKind::Real(r) => base(TExprKind::Real(*r), BaseType::Real, pos),
            ExprKind::Str(s) => base(TExprKind::Str(s.as_str().into()), BaseType::Str, pos),
            ExprKind::Bool(b) => base(TExprKind::Bool(*b), BaseType::Bool, pos),
            ExprKind::Var(name) => match self.lookup(name) {
                Some(p) => {
                    self.check_assigned(p, name, pos);
                    TExpr { kind: TExprKind::Load(p), ty: self.var(p).full_type(), pos }
                }
                None if self.sub_by_name.contains_key(name) => self.func_value(name, pos),
                None if name.split_once('.').is_some_and(|(e, _)| crate::tir::enum_id(e).is_some()) => {
                    self.enum_value(name, pos)
                }
                None if name.contains('.') => self.field_chain(name, pos),
                None => {
                    let err = self.undeclared(name, pos);
                    self.report_structural(err);
                    unknown(pos)
                }
            },
            ExprKind::Index(name, indices) => match self.lookup(name) {
                Some(p) if matches!(self.var(p).full_type(), Type::Dict(..) | Type::ListOf(_)) => {
                    let container = TExpr { kind: TExprKind::Load(p), ty: self.var(p).full_type(), pos };
                    self.subscript(container, indices, pos)
                }
                None if name.contains('.') => {
                    let container = self.field_chain(name, pos);
                    self.subscript(container, indices, pos)
                }
                _ => self.index(name, indices, pos),
            },
            ExprKind::Subscript(base, indices) => {
                let container = self.expr(base);
                self.subscript(container, indices, pos)
            }
            ExprKind::ListLit(items) => self.list_literal(items, pos),
            ExprKind::Comprehension { item, var, var_pos, iter, cond } => {
                self.comprehension(item, var, *var_pos, iter, cond.as_deref(), pos)
            }
            ExprKind::New(class, args) => self.construct(class, args, pos),
            ExprKind::Field(obj, field) => {
                let object = self.expr(obj);
                self.get_field(object, field, pos)
            }
            ExprKind::MethodCall(obj, method, args) => self.method_on(obj, method, args, pos, true),
            ExprKind::FuncRef(name) => self.func_value(name, pos),
            ExprKind::NoneLit => TExpr { kind: TExprKind::NoneVal, ty: Type::None, pos },
            ExprKind::TupleLit(items) => {
                let ts: Vec<TExpr> = items.iter().map(|e| self.expr(e)).collect();
                if ts.iter().any(|t| t.ty == Type::Unknown) {
                    return unknown(pos);
                }
                let ty = crate::tir::tuple_type(ts.iter().map(|t| t.ty).collect());
                TExpr { kind: TExprKind::TupleLit(ts), ty, pos }
            }
            ExprKind::TupleGet(e, n) => {
                let t = self.expr(e);
                match crate::tir::tuple_parts(t.ty) {
                    Some(parts) if *n >= 1 && *n <= parts.len() => {
                        TExpr { kind: TExprKind::TupleGet(Box::new(t), *n), ty: parts[*n - 1], pos }
                    }
                    Some(parts) => {
                        self.report(Error::new(pos, format!("this tuple has {} parts, there is no .{}", parts.len(), n)));
                        unknown(pos)
                    }
                    None if t.ty == Type::Unknown => unknown(pos),
                    None => {
                        self.report(Error::new(pos, format!(".{} works only on a tuple, here it is {}", n, t.ty.full_name())));
                        unknown(pos)
                    }
                }
            }
            ExprKind::IsType(obj, class) => {
                let object = self.expr(obj);
                if !matches!(object.ty, Type::Object(_) | Type::Unknown) {
                    self.report(Error::new(pos, format!("\"is\" tests an object; {} is not one", object.ty.full_name())));
                }
                match crate::tir::class_id(class) {
                    Some(cid) => base(TExprKind::IsType(Box::new(object), cid), BaseType::Bool, pos),
                    None => {
                        self.report_structural(Error::new(pos, format!("unknown class \"{}\"", class)));
                        base(TExprKind::Bool(false), BaseType::Bool, pos)
                    }
                }
            }
            ExprKind::Named(..) => {
                self.report_structural(Error::new(
                    pos,
                    "a value with a name (like size = 3) can only be passed to a function or procedure of the program",
                ));
                unknown(pos)
            }
            ExprKind::Cond(c, a, b) => {
                let c = self.expr(c);
                if !matches!(c.ty, Type::Base(BaseType::Bool) | Type::Unknown) {
                    self.report(Error::new(
                        c.pos,
                        format!("the condition of if(...) must be true or false, here it is {}", c.ty.full_name()),
                    ));
                }
                let (a, b) = (self.expr(a), self.expr(b));
                if a.ty == Type::Unknown || b.ty == Type::Unknown {
                    return unknown(pos);
                }
                let num = |t: Type| matches!(t, Type::Base(BaseType::Int | BaseType::Real));
                let (a, b, ty) = if a.ty == b.ty {
                    let ty = a.ty;
                    (a, b, ty)
                } else if num(a.ty) && num(b.ty) {
                    (convert(a, Some(BaseType::Real)), convert(b, Some(BaseType::Real)), Type::Base(BaseType::Real))
                } else if a.ty == Type::None && matches!(b.ty, Type::Object(_) | Type::Func(_)) {
                    let ty = b.ty;
                    (a, b, ty)
                } else if b.ty == Type::None && matches!(a.ty, Type::Object(_) | Type::Func(_)) {
                    let ty = a.ty;
                    (a, b, ty)
                } else {
                    self.report(Error::new(
                        pos,
                        format!(
                            "both values of if(...) ... else ... must have the same type, here they are {} and {}",
                            a.ty.full_name(),
                            b.ty.full_name()
                        ),
                    ));
                    return unknown(pos);
                };
                TExpr { kind: TExprKind::Cond(Box::new(c), Box::new(a), Box::new(b)), ty, pos }
            }
            ExprKind::Binary(op, a, b) => {
                let a = self.expr(a);
                let b = self.expr(b);
                self.binary(*op, a, b, pos)
            }
            ExprKind::Unary(op, x) => {
                let x = self.expr(x);
                self.unary(*op, x, pos)
            }
            ExprKind::Call(name, args) => self.call_expr(name, args, pos),
        }
    }

    /// `container[key]` where the container is any expression: a list
    /// (nested or not), a dictionary, an array or a string.
    pub(crate) fn subscript(&mut self, container: TExpr, indices: &[Expr], pos: Pos) -> TExpr {
        if indices.len() != 1 {
            self.report(Error::new(pos, "use one index at a time, like a[i][j]"));
            return unknown(pos);
        }
        let key = self.expr(&indices[0]);
        let element = match container.ty {
            Type::Array(Some(b)) => Some(Type::Base(b)),
            t => list_elem(t),
        };
        match (container.ty, element) {
            (Type::Unknown, _) => unknown(pos),
            (Type::Base(BaseType::Str), _) => {
                let k = self.int_expr(key, "the index");
                base(TExprKind::Char(Box::new(container), Box::new(k)), BaseType::Str, pos)
            }
            (_, Some(elem)) => {
                let k = self.int_expr(key, "the index");
                TExpr { kind: TExprKind::Index(Box::new(container), Box::new(k)), ty: elem, pos }
            }
            (Type::Dict(k, v), _) => {
                if !fits(Type::Base(k), key.ty) {
                    self.report(Error::new(key.pos, format!("the key must be {}, here it is {}", k.name(), key.ty.full_name())));
                }
                TExpr { kind: TExprKind::Index(Box::new(container), Box::new(key)), ty: resolve(v), pos }
            }
            (other, _) => {
                self.report(Error::new(
                    pos,
                    format!("[ ] can be used on lists, dictionaries and strings, not on {}", other.full_name()),
                ));
                unknown(pos)
            }
        }
    }

    /// `[a, b, c]`: every element must have the same type (ints and floats mix as floats).
    fn list_literal(&mut self, items: &[Expr], pos: Pos) -> TExpr {
        let texprs: Vec<TExpr> = items.iter().map(|e| self.expr(e)).collect();
        let empty = list_of(Type::Unknown);
        let mut elem: Option<Type> = None;
        for t in &texprs {
            let next = match (elem, t.ty) {
                (_, Type::Unknown) => elem,
                (None, x) => Some(x),
                (Some(Type::Base(a)), Type::Base(b)) => join(a, b).map(Type::Base),
                (Some(a), b) if a == b => Some(a),
                (Some(a), b) if a == empty && list_elem(b).is_some() => Some(b),
                (Some(a), b) if b == empty && list_elem(a).is_some() => Some(a),
                _ => None,
            };
            if next.is_none() {
                self.report(Error::new(pos, "all the elements of a list must have the same type"));
                return unknown(pos);
            }
            elem = next;
        }
        let elem = elem.unwrap_or(Type::Unknown);
        let converted = texprs.into_iter().map(|t| convert(t, elem.base())).collect();
        TExpr { kind: TExprKind::ListLit(converted), ty: list_of(elem), pos }
    }

    /// `[item for var in iter if cond]`: like a `for ... in` loop, but it builds a
    /// list of the `item` values. The variable must be declared, as in a for-each.
    fn comprehension(&mut self, item: &Expr, var: &str, var_pos: Pos, iter: &Expr, cond: Option<&Expr>, pos: Pos) -> TExpr {
        let it = self.expr(iter);
        let (elem, kind) = match it.ty {
            Type::Unknown => (Type::Unknown, IterKind::Items),
            Type::Base(BaseType::Str) => (Type::Base(BaseType::Str), IterKind::Chars),
            Type::Array(Some(b)) => (Type::Base(b), IterKind::Items),
            Type::Dict(k, _) => (Type::Base(k), IterKind::Keys),
            Type::Set(e) => (Type::Base(e), IterKind::Set),
            t => match list_elem(t) {
                Some(e) => (e, IterKind::Items),
                None => {
                    self.report(Error::new(
                        it.pos,
                        format!("a comprehension iterates over lists, arrays, dictionaries and strings, not over {}", t.full_name()),
                    ));
                    (Type::Unknown, IterKind::Items)
                }
            },
        };
        let Some(p) = self.lookup(var) else {
            let err = self.undeclared(var, var_pos);
            self.report_structural(err);
            return unknown(pos);
        };
        let declared = self.var(p).full_type();
        if !fits(declared, elem) {
            let what = if kind == IterKind::Keys { "the keys" } else { "the elements" };
            self.report(Error::new(var_pos, format!("\"{}\" is {}, but {} are {}", var, declared.full_name(), what, elem.plural())));
        }
        let to_real = declared == Type::Base(BaseType::Real) && elem == Type::Base(BaseType::Int);
        let before = self.assigned.clone();
        if let Place::Local(i) = p {
            self.assigned[i as usize] = true;
        }
        let item_t = self.expr(item);
        let cond_t = cond.map(|c| {
            let ct = self.expr(c);
            if !matches!(ct.ty, Type::Base(BaseType::Bool) | Type::Unknown) {
                self.report(Error::new(ct.pos, format!("the condition in a comprehension must be true or false, here it is {}", ct.ty.full_name())));
            }
            Box::new(ct)
        });
        self.assigned = before;
        let result_ty = list_of(item_t.ty);
        TExpr {
            kind: TExprKind::Comprehension { item: Box::new(item_t), var: p, iter: Box::new(it), kind, to_real, cond: cond_t },
            ty: result_ty,
            pos,
        }
    }

    /// Reads `base.field.field...` where `base` is a variable and the rest are
    /// object fields.
    pub(crate) fn field_chain(&mut self, name: &str, pos: Pos) -> TExpr {
        let mut segs = name.split('.');
        let base = segs.next().expect("a name has at least one segment");
        let Some(p) = self.lookup(base) else {
            let err = self.undeclared(base, pos);
            self.report_structural(err);
            return unknown(pos);
        };
        self.check_assigned(p, base, pos);
        let mut cur = TExpr { kind: TExprKind::Load(p), ty: self.var(p).full_type(), pos };
        for field in segs {
            cur = self.get_field(cur, field, pos);
        }
        cur
    }

    /// Reads one field of an object expression.
    pub(crate) fn get_field(&mut self, object: TExpr, field: &str, pos: Pos) -> TExpr {
        match object.ty {
            Type::Unknown => unknown(pos),
            Type::Object(cid) => match crate::tir::class_field(cid, field) {
                Some((slot, ty)) => TExpr { kind: TExprKind::GetField(Box::new(object), slot), ty, pos },
                None => {
                    self.report(Error::new(
                        pos,
                        format!("class \"{}\" has no field \"{}\"", crate::tir::class_name(cid), field),
                    ));
                    unknown(pos)
                }
            },
            other => {
                self.report(Error::new(pos, format!("only objects have fields; {} does not", other.full_name())));
                unknown(pos)
            }
        }
    }

    pub(crate) fn undeclared(&self, name: &str, pos: Pos) -> Error {
        let e = Error::new(pos, format!("variable \"{}\" is not declared", name));
        if let Some(k) = miscased_value_keyword(name) {
            return e.with_hint(format!("keywords are written in lowercase: write {}", k));
        }
        if self.sub_by_name.contains_key(name) {
            return e.with_hint(format!("\"{}\" is a function: call it with {}(...)", name, name));
        }
        let in_sub = self.instances[self.current].sub.is_some();
        if in_sub && self.prog.locals.iter().any(|d| d.name == name) {
            return e.with_hint(format!(
                "\"{}\" belongs to the main program: to use it here declare it with global variables:",
                name
            ));
        }
        e.with_hint(if in_sub {
            "add it to \"variables:\" at the top of the function"
        } else {
            "add it to \"variables:\" at the top of the program"
        })
    }

    /// Checks that an expression is an integer (hinting it if unknown).
    pub(crate) fn int_expr(&mut self, t: TExpr, what: &str) -> TExpr {
        self.hint(&t, BaseType::Int);
        if t.ty != Type::Base(BaseType::Int) && t.ty != Type::Unknown {
            self.report(Error::new(t.pos, format!("{} must be an int, here it is {}", what, t.ty.name())));
        }
        t
    }

    pub(crate) fn condition(&mut self, e: &Expr) -> TExpr {
        let t = self.expr(e);
        self.hint(&t, BaseType::Bool);
        if t.ty != Type::Base(BaseType::Bool) && t.ty != Type::Unknown {
            self.report(
                Error::new(t.pos, format!("the condition must be true or false, here it is {}", t.ty.name()))
                    .with_hint("to compare values use ==, !=, <, >, <= or >="),
            );
        }
        t
    }

    fn index(&mut self, name: &str, indices: &[Expr], pos: Pos) -> TExpr {
        let Some(p) = self.lookup(name) else {
            let err = self.undeclared(name, pos);
            self.report_structural(err);
            return unknown(pos);
        };
        let idx: Vec<TExpr> = indices
            .iter()
            .map(|i| {
                let t = self.expr(i);
                self.int_expr(t, "the index")
            })
            .collect();
        if self.var(p).full_type() == Type::Grid {
            self.check_assigned(p, name, pos);
            if idx.len() != 1 {
                self.report(Error::new(pos, format!("a nungw needs exactly 1 index, like {}[i]", name)));
                return unknown(pos);
            }
            let g = TExpr { kind: TExprKind::Load(p), ty: Type::Grid, pos };
            let i = idx.into_iter().next().expect("one index");
            return TExpr { kind: TExprKind::Builtin(Builtin::GridGet, vec![g, i]), ty: Type::Base(BaseType::Real), pos };
        }
        let v = self.var(p);
        let (shape, elem) = (v.shape.clone(), v.ty);
        let elem_ty = elem.map_or(Type::Unknown, Type::Base);
        match shape {
            Shape::Array(_) | Shape::List if idx.len() == 1 => TExpr { kind: TExprKind::Elem(p, idx), ty: elem_ty, pos },
            Shape::Matrix(..) if idx.len() == 2 => TExpr { kind: TExprKind::Elem(p, idx), ty: elem_ty, pos },
            Shape::Matrix(..) => {
                self.report(Error::new(pos, format!("\"{}\" is a matrix: it needs 2 indices, like {}[i, j]", name, name)));
                unknown(pos)
            }
            Shape::Array(_) | Shape::List | Shape::Dict => {
                self.report(Error::new(pos, format!("\"{}\" needs exactly 1 index, like {}[i]", name, name)));
                unknown(pos)
            }
            Shape::Set => {
                self.report(Error::new(pos, format!("a set is not indexed; use contains({}, x) or for(x in {})", name, name)));
                unknown(pos)
            }
            Shape::Scalar => {
                if elem.is_none() {
                    // only strings can be indexed, so an unknown variable must be one
                    self.widen(p, BaseType::Str, pos);
                } else if elem != Some(BaseType::Str) {
                    self.report(Error::new(pos, format!("\"{}\" is not an array: [ ] cannot be used on it", name)));
                    return unknown(pos);
                }
                if idx.len() != 1 {
                    self.report(Error::new(pos, format!("a string needs exactly 1 index, like {}[i]", name)));
                    return unknown(pos);
                }
                self.check_assigned(p, name, pos);
                let s = TExpr { kind: TExprKind::Load(p), ty: Type::Base(BaseType::Str), pos };
                let i = idx.into_iter().next().expect("one index");
                base(TExprKind::Char(Box::new(s), Box::new(i)), BaseType::Str, pos)
            }
        }
    }

    /// `Color.red` (a value of an enum) or `Color.values` (all of them, in order).
    fn enum_value(&mut self, name: &str, pos: Pos) -> TExpr {
        let (ename, member) = name.split_once('.').expect("a dotted name");
        let id = crate::tir::enum_id(ename).expect("an enum");
        let members = crate::tir::enum_members(id);
        let value = |i: usize| TExpr { kind: TExprKind::Int(i as i64), ty: Type::Enum(id), pos };
        if member == "values" {
            let all = (0..members.len()).map(value).collect();
            return TExpr { kind: TExprKind::ListLit(all), ty: crate::tir::list_of(Type::Enum(id)), pos };
        }
        match members.iter().position(|m| m == member) {
            Some(i) => value(i),
            None => {
                self.report(Error::new(
                    pos,
                    format!("enum {} has no value \"{}\"; its values are {}", ename, member, members.join(", ")),
                ));
                unknown(pos)
            }
        }
    }

    /// Operators on enum values: comparisons between values of the same enum
    /// (by their order in the declaration), and `+` with text.
    fn enum_binary(&mut self, op: BinOp, a: TExpr, b: TExpr, pos: Pos) -> TExpr {
        use BinOp::*;
        if a.ty == Type::Unknown || b.ty == Type::Unknown {
            return unknown(pos);
        }
        let text = Type::Base(BaseType::Str);
        if op == Add && (a.ty == text || b.ty == text) {
            return self.binary(Add, to_str(a), to_str(b), pos);
        }
        if !matches!(op, Eq | NotEq | Lt | LtEq | Gt | GtEq) {
            self.report(Error::new(
                pos,
                "enum values can be compared (==, !=, <, >) and joined to text, but not used in arithmetic",
            ));
            return unknown(pos);
        }
        if a.ty != b.ty {
            self.report(Error::new(
                pos,
                format!("{} can only be compared with another value of its enum, not with {}", a.ty.full_name(), b.ty.full_name()),
            ));
            return unknown(pos);
        }
        let int = Type::Base(BaseType::Int);
        self.binary(op, TExpr { ty: int, ..a }, TExpr { ty: int, ..b }, pos)
    }

    fn binary(&mut self, op: BinOp, a: TExpr, b: TExpr, pos: Pos) -> TExpr {
        use BaseType::*;
        use BinOp::*;
        // comparing an object or function value to `none`
        if matches!(op, Eq | NotEq) && (a.ty == Type::None || b.ty == Type::None) {
            let other = if a.ty == Type::None { b } else { a };
            if !matches!(other.ty, Type::Object(_) | Type::Func(_) | Type::None | Type::Unknown) {
                self.report(Error::new(pos, format!("{} cannot be none", other.ty.full_name())));
                return unknown(pos);
            }
            let check = base(TExprKind::IsNone(Box::new(other)), Bool, pos);
            return if op == NotEq { base(TExprKind::Not(Box::new(check)), Bool, pos) } else { check };
        }
        // two objects: the same object? (`a == b` is identity, as in "is it this one")
        if matches!(op, Eq | NotEq) && matches!(a.ty, Type::Object(_)) && matches!(b.ty, Type::Object(_)) {
            let same = base(TExprKind::Builtin(crate::builtins::Builtin::Same, vec![a, b]), Bool, pos);
            return if op == NotEq { base(TExprKind::Not(Box::new(same)), Bool, pos) } else { same };
        }
        // operators on grids become calls to the grid engine
        if a.ty == Type::Grid || b.ty == Type::Grid {
            return self.grid_binary(op, a, b, pos);
        }
        if matches!(a.ty, Type::Enum(_)) || matches!(b.ty, Type::Enum(_)) {
            return self.enum_binary(op, a, b, pos);
        }
        // fold a constant sub-expression (5+2)*(5-4) into a literal at compile time
        if let Some(folded) = fold_const(op, &a, &b, pos) {
            return folded;
        }
        match op {
            And | Or => {
                self.hint(&a, Bool);
                self.hint(&b, Bool);
            }
            IntDiv | Mod => {
                self.hint(&a, Int);
                self.hint(&b, Int);
            }
            Sub | Mul | Div => {
                // numeric-only operators: an unknown operand is at least an integer
                let t = b.ty.base().or(a.ty.base()).unwrap_or(Int);
                self.hint(&a, t);
                self.hint(&b, t);
            }
            Add if a.ty == Type::Base(Str) || b.ty == Type::Base(Str) => {}
            _ => {
                if let Some(t) = b.ty.base() {
                    self.hint(&a, t);
                }
                if let Some(t) = a.ty.base() {
                    self.hint(&b, t);
                }
            }
        }
        let (ta, tb) = match (a.ty, b.ty) {
            (Type::Base(x), Type::Base(y)) => (x, y),
            (Type::Unknown, _) | (_, Type::Unknown) => return unknown(pos),
            (x, y) => {
                let collection = if x.base().is_none() { x } else { y };
                // an object or a function has no elements to pick: the hint is
                // about what can be compared instead
                let hint = match collection {
                    Type::Object(_) | Type::Named(_) => "compare their fields, like a.id == b.id",
                    Type::Func(_) | Type::None => "compare simple values (numbers, text, true/false)",
                    _ => "use one element, like v[i]",
                };
                self.report(
                    Error::new(pos, format!("cannot use {} on {}", symbol(op), collection.name())).with_hint(hint),
                );
                return unknown(pos);
            }
        };
        let typed = |k: BinOp, operands: BaseType, a: TExpr, b: TExpr, result: BaseType| {
            base(TExprKind::Binary(k, operands, Box::new(a), Box::new(b)), result, pos)
        };
        let mismatch = format!("cannot use {} between {} and {}", symbol(op), ta.name(), tb.name());
        match op {
            Add if ta == Str || tb == Str => typed(Add, Str, to_str(a), to_str(b), Str),
            Add | Sub | Mul => match numeric(ta, tb) {
                Some(t) => typed(op, t, convert(a, Some(t)), convert(b, Some(t)), t),
                None => {
                    self.report(Error::new(pos, mismatch));
                    unknown(pos)
                }
            },
            Div => match numeric(ta, tb) {
                Some(_) => typed(Div, Real, convert(a, Some(Real)), convert(b, Some(Real)), Real),
                None => {
                    self.report(Error::new(pos, mismatch));
                    unknown(pos)
                }
            },
            IntDiv | Mod => {
                if ta == Int && tb == Int {
                    typed(op, Int, a, b, Int)
                } else {
                    self.report(Error::new(pos, "div and mod only work with integers"));
                    unknown(pos)
                }
            }
            Eq | NotEq | Lt | LtEq | Gt | GtEq => {
                let ordered = !matches!(op, Eq | NotEq);
                match numeric(ta, tb) {
                    Some(t) => typed(op, t, convert(a, Some(t)), convert(b, Some(t)), Bool),
                    None if ta == tb && (!ordered || ta == Str) => typed(op, ta, a, b, Bool),
                    None => {
                        self.report(Error::new(pos, format!("cannot compare {} with {}", ta.name(), tb.name())));
                        unknown(pos)
                    }
                }
            }
            And | Or => {
                if ta == Bool && tb == Bool {
                    typed(op, Bool, a, b, Bool)
                } else {
                    self.report(Error::new(pos, format!("{} needs conditions (true/false) on both sides", symbol(op))));
                    unknown(pos)
                }
            }
        }
    }

    /// Lowers an operator with a grid operand to a call to the `grid` engine.
    fn grid_binary(&mut self, op: BinOp, a: TExpr, b: TExpr, pos: Pos) -> TExpr {
        use BinOp::*;
        let grid = |bi: Builtin, args: Vec<TExpr>| TExpr { kind: TExprKind::Builtin(bi, args), ty: Type::Grid, pos };
        if a.ty == Type::Grid && b.ty == Type::Grid {
            return match op {
                Add => grid(Builtin::GridAdd, vec![a, b]),
                Sub => grid(Builtin::GridSub, vec![a, b]),
                Mul => grid(Builtin::GridMul, vec![a, b]),
                Div => grid(Builtin::GridDiv, vec![a, b]),
                _ => {
                    self.report(Error::new(pos, format!("cannot use {} between two nungws", symbol(op))));
                    unknown(pos)
                }
            };
        }
        // one side is a grid, the other a number
        let (g, scalar, grid_left) = if a.ty == Type::Grid { (a, b, true) } else { (b, a, false) };
        if scalar.ty.base().map_or(true, |t| !matches!(t, BaseType::Int | BaseType::Real)) {
            self.report(Error::new(pos, format!("cannot use {} between a nungw and {}", symbol(op), scalar.ty.name())));
            return unknown(pos);
        }
        let s = convert(scalar, Some(BaseType::Real));
        match (op, grid_left) {
            (Add, _) => grid(Builtin::GridOffset, vec![g, s]),
            (Mul, _) => grid(Builtin::GridScale, vec![g, s]),
            (Sub, true) => grid(Builtin::GridSubScalar, vec![g, s]),
            (Sub, false) => grid(Builtin::GridScalarSub, vec![g, s]),
            (Div, true) => grid(Builtin::GridDivScalar, vec![g, s]),
            (Div, false) => grid(Builtin::GridScalarDiv, vec![g, s]),
            _ => {
                self.report(Error::new(pos, format!("cannot use {} between a nungw and a number", symbol(op))));
                unknown(pos)
            }
        }
    }

    fn unary(&mut self, op: UnOp, x: TExpr, pos: Pos) -> TExpr {
        match op {
            UnOp::Neg => {
                self.hint(&x, BaseType::Int);
                // fold -5 and -2.5 into literals (only real literals: the
                // `unknown` placeholder is also an Int(0), but of unknown type)
                if matches!(x.ty, Type::Base(_)) {
                    match &x.kind {
                        TExprKind::Int(n) => return base(TExprKind::Int(-n), BaseType::Int, pos),
                        TExprKind::Real(r) => return base(TExprKind::Real(-r), BaseType::Real, pos),
                        _ => {}
                    }
                }
                match x.ty {
                    Type::Base(t @ (BaseType::Int | BaseType::Real)) => base(TExprKind::Neg(t, Box::new(x)), t, pos),
                    Type::Unknown => unknown(pos),
                    other => {
                        self.report(Error::new(pos, format!("cannot use - on {}", other.name())));
                        unknown(pos)
                    }
                }
            }
            UnOp::Not => {
                self.hint(&x, BaseType::Bool);
                match x.ty {
                    Type::Base(BaseType::Bool) => base(TExprKind::Not(Box::new(x)), BaseType::Bool, pos),
                    Type::Unknown => unknown(pos),
                    other => {
                        self.report(Error::new(pos, format!("not needs a condition (true/false), here it is {}", other.name())));
                        unknown(pos)
                    }
                }
            }
        }
    }

    fn call_expr(&mut self, name: &str, args: &[Expr], pos: Pos) -> TExpr {
        if name == "pylib.__call" || name == "pylib.__get" {
            // a Python value (after import pylib.x) where no type says what it should become
            args.iter().skip(2).for_each(|a| {
                match &a.kind {
                    ExprKind::Named(_, v) => self.expr(v),
                    _ => self.expr(a),
                };
            });
            let call = match (&args[0].kind, &args[1].kind) {
                (ExprKind::Str(m), ExprKind::Str(f)) => format!("{}.{}", m.rsplit('.').next().unwrap_or(m), f),
                _ => "the Python call".to_string(),
            };
            self.report(
                Error::new(pos, format!("{}: a Python value needs a Globw type here", call))
                    .with_hint(format!(
                        "put it in a variable first (n = {}(...) with n as int, float, string or bool), or convert it: pylib.to_int(...), pylib.to_float(...), pylib.to_text(...)",
                        call
                    )),
            );
            return unknown(pos);
        }
        // values by name for Python (random.sample(xs, k = 2), pylib.method(df, "to_csv", f, index = false)):
        // the positional values first, then the named ones, their names in one text
        let named_form = match name {
            "pylib.__pcall" => Some(("pylib.__pcallk", 2)),
            "pylib.call" => Some(("pylib.__callk", 1)),
            "pylib.method" => Some(("pylib.__methodk", 2)),
            _ => None,
        };
        if let Some((target, fixed)) = named_form {
            if args.iter().any(|a| matches!(a.kind, ExprKind::Named(..))) {
                if args.len() <= fixed || args[..fixed].iter().any(|a| matches!(a.kind, ExprKind::Named(..))) {
                    self.report_structural(Error::new(pos, format!("{}: the values by name come after the others", name)));
                    return unknown(pos);
                }
                let mut names: Vec<String> = Vec::new();
                let (mut plain, mut by_name) = (Vec::new(), Vec::new());
                for a in &args[fixed..] {
                    match &a.kind {
                        ExprKind::Named(n, v) => {
                            if names.contains(n) {
                                self.report_structural(Error::new(a.pos, format!("\"{}\" gets two values", n)));
                                return unknown(pos);
                            }
                            names.push(n.clone());
                            by_name.push(if is_python(v) { python_handle((**v).clone()) } else { (**v).clone() });
                        }
                        _ => plain.push(if is_python(a) { python_handle(a.clone()) } else { a.clone() }),
                    }
                }
                let mut all = args[..fixed].iter().map(|a| if is_python(a) { python_handle(a.clone()) } else { a.clone() }).collect::<Vec<_>>();
                all.push(Expr { kind: ExprKind::Str(names.join(",")), pos });
                all.extend(plain);
                all.extend(by_name);
                return self.call_expr(target, &all, pos);
            }
        }
        if name.starts_with("pylib.") && !name.starts_with("pylib.__") && args.iter().any(is_python) {
            // pylib.to_int(random.randint(1, 6)): inside pylib's own functions it stays a handle
            let args: Vec<Expr> = args.iter().map(|a| if is_python(a) { python_handle(a.clone()) } else { a.clone() }).collect();
            return self.call_expr(name, &args, pos);
        }
        match name {
            "length" => {
                if args.len() != 1 {
                    self.report_structural(Error::new(pos, format!("length takes 1 value, here it gets {}", args.len())));
                    return unknown(pos);
                }
                let x = self.expr(&args[0]);
                match x.ty {
                    Type::Unknown => {
                        self.hint(&x, BaseType::Str);
                        unknown(pos)
                    }
                    Type::Array(_) | Type::List(_) | Type::ListOf(_) | Type::Dict(..) | Type::Set(_) | Type::Base(BaseType::Str) => {
                        base(TExprKind::Length(Box::new(x)), BaseType::Int, pos)
                    }
                    Type::Matrix(_) => {
                        self.report(
                            Error::new(pos, "length cannot be used on a matrix")
                                .with_hint("use the sizes written in \"variables:\""),
                        );
                        unknown(pos)
                    }
                    other => {
                        self.report(Error::new(
                            pos,
                            format!("length works with arrays, lists and strings, not with {}", other.name()),
                        ));
                        unknown(pos)
                    }
                }
            }
            "input" | "output" | "append" | "remove" => {
                self.report_structural(Error::new(
                    pos,
                    format!("{} does not return a value: use it as a statement on its own line", name),
                ));
                unknown(pos)
            }
            "transform" | "keep" | "reduce" => self.hof(name, args, pos),
            _ => match self.builtin_for(name) {
                Some(b) => self.builtin_call(b, args, pos, true),
                None => self.call(name, args, pos, true),
            },
        }
    }
}

/// `random.randint(1, 6)` after `import pylib.random` (as the module stage wrote it).
pub(crate) fn is_python(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Call(n, _) if n == "pylib.__call" || n == "pylib.__get")
}

/// The Python call as the builtin that gives a handle.
pub(crate) fn python_handle(e: Expr) -> Expr {
    match e.kind {
        ExprKind::Call(n, a) => {
            let n = if n == "pylib.__get" { "pylib.__pget" } else { "pylib.__pcall" };
            Expr { kind: ExprKind::Call(n.to_string(), a), pos: e.pos }
        }
        _ => e,
    }
}

/// The pylib conversion that gives a value of this type, if Python values can become it.
pub(crate) fn python_conversion(t: &Type) -> Option<&'static str> {
    Some(match t {
        Type::Base(BaseType::Int) => "pylib.to_int",
        Type::Base(BaseType::Real) => "pylib.to_float",
        Type::Base(BaseType::Str) => "pylib.to_text",
        Type::Base(BaseType::Bool) => "pylib.to_bool",
        Type::List(Some(BaseType::Int)) => "pylib.to_ints",
        Type::List(Some(BaseType::Real)) => "pylib.to_floats",
        Type::List(Some(BaseType::Str)) => "pylib.to_texts",
        Type::Grid => "pylib.to_nungw",
        _ => return None,
    })
}

/// The Python call converted to `t`; None (left as it is, so it is reported) when `t`
/// is not known yet or cannot hold a Python value.
pub(crate) fn python_as(e: &Expr, t: &Type) -> Option<Expr> {
    if !is_python(e) {
        return None;
    }
    let conv = python_conversion(t)?;
    Some(Expr { kind: ExprKind::Call(conv.to_string(), vec![python_handle(e.clone())]), pos: e.pos })
}
