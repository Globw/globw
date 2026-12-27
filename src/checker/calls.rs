//! Calls to user-defined functions and procedures, and to built-ins.

use crate::ast::{Decl, Expr, ExprKind, Shape};
use crate::builtins::{Builtin, CheckError};
use crate::errors::{Error, Pos};
use crate::lexer::miscased_statement_keyword;
use crate::tir::*;

use super::exprs::{convert, unknown};
use super::{Checker, Instance, Var, BUILTINS};

/// How a call name and its argument counts are shown. A method is stored as
/// `Class#method` with an implicit first parameter `self`; the user sees
/// `Class.method` and counts that start after `self`.
fn shown_call(name: &str) -> (String, usize) {
    match name.split_once(crate::classes::SEP) {
        Some((class, method)) => (format!("{}.{}", class, method), 1),
        None => (name.to_string(), 0),
    }
}

/// Adds the round/div hint when a float is given where an int is expected.
pub(crate) fn float_hint(e: Error, expected: Type, actual: Type) -> Error {
    if expected == Type::Base(BaseType::Int) && actual == Type::Base(BaseType::Real) {
        e.with_hint(super::FLOAT_TO_INT_HINT)
    } else {
        e
    }
}

/// The type a declaration gives to its variable.
pub(crate) fn declared_type(d: &Decl) -> Type {
    d.full
}

impl<'p> Checker<'p> {
    /// The built-in a call to `name` means: none when the program defines a
    /// function (or a function variable) of that name, since the program's own
    /// definition wins.
    pub(crate) fn builtin_for(&self, name: &str) -> Option<crate::builtins::Builtin> {
        if let Some(forced) = name.strip_prefix(super::FORCE_BUILTIN) {
            return crate::builtins::lookup(forced);
        }
        let b = crate::builtins::lookup(name)?;
        if self.sub_by_name.contains_key(name) {
            return None;
        }
        if let Some(p) = self.lookup(name) {
            if matches!(self.var(p).full_type(), Type::Func(_)) {
                return None;
            }
        }
        Some(b)
    }

    pub(crate) fn call(&mut self, name: &str, args: &[Expr], pos: Pos, in_expr: bool) -> TExpr {
        if let Some(p) = self.lookup(name) {
            if matches!(self.var(p).full_type(), Type::Func(_)) {
                return self.call_value(p, name, args, pos, in_expr);
            }
        }
        let prog = self.prog;
        let Some(&s) = self.sub_by_name.get(name) else {
            if name.contains('.') {
                if let Some(tx) = self.try_method_call(name, args, pos, in_expr) {
                    return tx;
                }
            }
            let err = self.unknown_function(name, pos);
            self.report_structural(err);
            for a in args {
                self.expr(a);
            }
            return unknown(pos);
        };
        let sub = &prog.subprograms[s];
        let n = sub.params.len();
        let Some(args) = self.arrange(name, &sub.params, args, pos) else {
            return unknown(pos);
        };
        let args = &args[..];
        if in_expr && !sub.is_function {
            self.report_structural(Error::new(pos, format!("procedure \"{}\" does not return a value", name)));
            return unknown(pos);
        }
        let targs: Vec<TExpr> = args.iter().map(|a| self.expr(a)).collect();
        let inst = self.instance(s);
        let index = self.reach(inst);
        let mut out = Vec::with_capacity(n);
        for (k, (t, d)) in targs.into_iter().zip(&sub.params).enumerate() {
            let expected = declared_type(d);
            if !fits(expected, t.ty) {
                let (shown, off) = shown_call(name);
                let e = Error::new(
                    t.pos,
                    format!(
                        "argument {} of \"{}\" must be {}, here it is {}",
                        k + 1 - off,
                        shown,
                        expected.full_name(),
                        t.ty.full_name()
                    ),
                );
                self.report(float_hint(e, expected, t.ty));
            }
            out.push(if d.shape == Shape::Scalar { convert(t, Some(d.ty)) } else { t });
        }
        let ret = self.instances[inst].ret;
        let ty = if in_expr { ret.unwrap_or(Type::Unknown) } else { Type::Unknown };
        TExpr { kind: TExprKind::Call(index, out), ty, pos }
    }

    /// The values of a call in parameter order: positional ones first, then
    /// named ones (`size = 3`), then the defaults of the parameters left out.
    fn arrange(&mut self, name: &str, params: &[Decl], args: &[Expr], pos: Pos) -> Option<Vec<Expr>> {
        let n = params.len();
        let required = params.iter().filter(|d| d.default.is_none()).count();
        let positional = args.iter().take_while(|a| !matches!(a.kind, ExprKind::Named(..))).count();
        let named = args.len() > positional;
        let (shown, off) = shown_call(name);
        let takes = if required == n { (n - off).to_string() } else { format!("{} to {}", required - off, n - off) };
        if positional > n || (!named && positional < required) {
            self.report_structural(Error::new(
                pos,
                format!("\"{}\" takes {} value{}, here it gets {}", shown, takes, if n - off == 1 { "" } else { "s" }, positional - off),
            ));
            return None;
        }
        let mut out: Vec<Option<Expr>> = vec![None; n];
        for (slot, a) in out.iter_mut().zip(&args[..positional]) {
            *slot = Some(a.clone());
        }
        let mut ok = true;
        for a in &args[positional..] {
            let ExprKind::Named(p, value) = &a.kind else { continue };
            match params.iter().position(|d| &d.name == p) {
                None => {
                    self.report_structural(Error::new(a.pos, format!("\"{}\" has no parameter called \"{}\"", name, p)));
                    ok = false;
                }
                Some(i) if out[i].is_some() => {
                    self.report_structural(Error::new(a.pos, format!("parameter \"{}\" gets two values", p)));
                    ok = false;
                }
                Some(i) => out[i] = Some((**value).clone()),
            }
        }
        for (slot, d) in out.iter_mut().zip(params) {
            if slot.is_none() {
                match &d.default {
                    Some(e) => *slot = Some(Expr { kind: e.kind.clone(), pos }),
                    None => {
                        self.report_structural(Error::new(pos, format!("parameter \"{}\" of \"{}\" gets no value", d.name, name)));
                        ok = false;
                    }
                }
            }
        }
        if ok {
            Some(out.into_iter().map(|e| e.expect("filled above")).collect())
        } else {
            None
        }
    }

    /// The single instance of subprogram `s`, created on first use with its
    /// parameters and locals typed as declared.
    pub(crate) fn instance(&mut self, s: usize) -> usize {
        let prog = self.prog;
        let sub = &prog.subprograms[s];
        let key: Vec<Type> = sub.params.iter().map(declared_type).collect();
        if let Some(&i) = self.by_key.get(&(s, key.clone())) {
            return i;
        }
        let mut locals: Vec<Var> = sub
            .params
            .iter()
            .map(|d| Var { is_param: true, ..Var::declared(d) })
            .collect();
        locals.extend(sub.locals.iter().map(Var::declared));
        self.instances.push(Instance { sub: Some(s), locals, ret: sub.ret, final_index: None });
        let i = self.instances.len() - 1;
        self.by_key.insert((s, key), i);
        self.changed = true;
        i
    }

    /// A call of a built-in procedure or function: arity, use and argument types.
    pub(crate) fn builtin_call(&mut self, b: Builtin, args: &[Expr], pos: Pos, in_expr: bool) -> TExpr {
        let name = b.name();
        if in_expr && !b.is_function() {
            self.report_structural(Error::new(
                pos,
                format!("{} does not return a value: use it as a statement on its own line", name),
            ));
            return unknown(pos);
        }
        if !in_expr && b.is_function() {
            self.report_structural(Error::new(
                pos,
                format!("{} returns a value: use it in an expression, like v = {}(...)", name, name),
            ));
            return unknown(pos);
        }
        let mut targs: Vec<TExpr> = args.iter().map(|a| self.expr(a)).collect();
        // to_text and format show an enum value by its name
        if matches!(b, Builtin::ToText | Builtin::Format) {
            if let Some(first) = targs.first_mut() {
                if super::exprs::shows_enum(first.ty) {
                    let t = std::mem::replace(first, unknown(pos));
                    *first = super::exprs::to_str(t);
                }
            }
        }
        let types: Vec<Type> = targs.iter().map(|t| t.ty).collect();
        match b.check(&types) {
            Ok(checked) => {
                self.check_unit_names(b, args);
                let out = targs.into_iter().zip(checked.convert).map(|(t, c)| convert(t, c)).collect();
                TExpr { kind: TExprKind::Builtin(b, out), ty: checked.ret, pos }
            }
            Err(CheckError::Arity(n)) => {
                self.report_structural(Error::new(
                    pos,
                    format!("\"{}\" takes {} value{}, here it gets {}", name, n, if n == 1 { "" } else { "s" }, args.len()),
                ));
                unknown(pos)
            }
            Err(CheckError::Arg { index, expected }) => {
                let t = &targs[index];
                let e = Error::new(
                    t.pos,
                    format!("argument {} of \"{}\" must be {}, here it is {}", index + 1, name, expected.full_name(), t.ty.full_name()),
                );
                self.report(float_hint(e, expected, t.ty));
                unknown(pos)
            }
            Err(CheckError::Other(message)) => {
                self.report(Error::new(pos, message));
                unknown(pos)
            }
        }
    }

    /// `object.method(args)`: routed through `call` with the object as the
    /// implicit first argument `self`. None when it is not a method call.
    fn try_method_call(&mut self, name: &str, args: &[Expr], pos: Pos, in_expr: bool) -> Option<TExpr> {
        let (recv, method) = name.rsplit_once('.')?;
        let first = recv.split('.').next().expect("a name has at least one segment");
        let is_object =
            recv == "parent" || self.lookup(first).is_some_and(|p| matches!(self.var(p).full_type(), Type::Object(_)));
        if !is_object {
            return None;
        }
        let recv_expr = Expr { kind: ExprKind::Var(recv.to_string()), pos };
        Some(self.method_on(&recv_expr, method, args, pos, in_expr))
    }

    /// A method call on an already-parsed receiver expression.
    pub(crate) fn method_on(&mut self, recv: &Expr, method: &str, args: &[Expr], pos: Pos, in_expr: bool) -> TExpr {
        // `parent.method(...)` calls the parent class's version directly (super)
        if matches!(&recv.kind, ExprKind::Var(n) if n == "parent") {
            return self.parent_call(method, args, pos, in_expr);
        }
        let cid = match self.expr(recv).ty {
            Type::Unknown => return unknown(pos),
            Type::Object(cid) => cid,
            other => {
                self.report(Error::new(pos, format!("only objects have methods; {} does not", other.full_name())));
                return unknown(pos);
            }
        };
        let Some(fn_index) = class_method(cid, method) else {
            self.report(Error::new(pos, format!("class \"{}\" has no method \"{}\"", class_name(cid), method)));
            return unknown(pos);
        };
        let full = self.prog.subprograms[fn_index].name.clone();
        let mut full_args = Vec::with_capacity(args.len() + 1);
        full_args.push(recv.clone());
        full_args.extend_from_slice(args);
        let tx = self.call(&full, &full_args, pos, in_expr);
        // dispatch on the object's runtime class; make sure every class that
        // could be the object has its version checked and compiled
        if let TExprKind::Call(_, out) = tx.kind {
            for c in 0..class_count() as u16 {
                if is_subclass(c, cid) {
                    if let Some(f) = class_method(c, method) {
                        let inst = self.instance(f);
                        self.reach(inst);
                    }
                }
            }
            TExpr { kind: TExprKind::VCall { slot: method_slot(method), args: out }, ty: tx.ty, pos }
        } else {
            tx
        }
    }

    /// `parent.method(...)` inside a method: a direct call to the parent class's
    /// version, passing the current `self`.
    fn parent_call(&mut self, method: &str, args: &[Expr], pos: Pos, in_expr: bool) -> TExpr {
        let Some(p) = self.lookup("self") else {
            self.report_structural(Error::new(pos, "\"parent\" can only be used inside a method"));
            return unknown(pos);
        };
        let Type::Object(cid) = self.var(p).full_type() else {
            return unknown(pos);
        };
        let Some(parent) = class_parent(cid) else {
            self.report(Error::new(pos, format!("class \"{}\" has no parent class", class_name(cid))));
            return unknown(pos);
        };
        let Some(fn_index) = class_method(parent, method) else {
            self.report(Error::new(pos, format!("the parent class \"{}\" has no method \"{}\"", class_name(parent), method)));
            return unknown(pos);
        };
        let full = self.prog.subprograms[fn_index].name.clone();
        let mut full_args = Vec::with_capacity(args.len() + 1);
        full_args.push(Expr { kind: ExprKind::Var("self".to_string()), pos });
        full_args.extend_from_slice(args);
        self.call(&full, &full_args, pos, in_expr)
    }

    /// `new Class(args)`: makes the object and, if there is a constructor,
    /// type-checks the arguments against it.
    pub(crate) fn construct(&mut self, class: &str, args: &[Expr], pos: Pos) -> TExpr {
        let Some(cid) = class_id(class) else {
            self.report_structural(Error::new(pos, format!("unknown class \"{}\"", class)));
            for a in args {
                self.expr(a);
            }
            return unknown(pos);
        };
        // the fields' first values, run before the constructor
        let init = crate::tir::class_init(cid).map(|s| {
            let inst = self.instance(s);
            self.reach(inst)
        });
        let Some(s) = class_method(cid, "new") else {
            if !args.is_empty() {
                self.report_structural(
                    Error::new(pos, format!("class \"{}\" has no constructor, so new {}() takes no values", class, class))
                        .with_hint(format!("add a procedure new(...) to class {}", class)),
                );
            }
            return TExpr { kind: TExprKind::New { class: cid, init, ctor: None, args: vec![] }, ty: Type::Object(cid), pos };
        };
        let params: Vec<Decl> = self.prog.subprograms[s].params[1..].to_vec();
        let Some(bound) = self.arrange(class, &params, args, pos) else {
            return unknown(pos);
        };
        let targs: Vec<TExpr> = bound.iter().map(|a| self.expr(a)).collect();
        let inst = self.instance(s);
        let index = self.reach(inst);
        let mut out = Vec::with_capacity(targs.len());
        for (k, (t, d)) in targs.into_iter().zip(&params).enumerate() {
            let expected = declared_type(d);
            if !fits(expected, t.ty) {
                let e = Error::new(
                    t.pos,
                    format!("value {} of new {} must be {}, here it is {}", k + 1, class, expected.full_name(), t.ty.full_name()),
                );
                self.report(float_hint(e, expected, t.ty));
            }
            out.push(if d.shape == Shape::Scalar { convert(t, Some(d.ty)) } else { t });
        }
        TExpr { kind: TExprKind::New { class: cid, init, ctor: Some(index), args: out }, ty: Type::Object(cid), pos }
    }

    /// A named function (or lambda) used as a value.
    pub(crate) fn func_value(&mut self, name: &str, pos: Pos) -> TExpr {
        let Some(&s) = self.sub_by_name.get(name) else {
            let err = self.unknown_function(name, pos);
            self.report_structural(err);
            return unknown(pos);
        };
        let sub = &self.prog.subprograms[s];
        let params: Vec<Type> = sub.params.iter().map(declared_type).collect();
        let ret = sub.ret;
        let ty = func_type(params, ret);
        let inst = self.instance(s);
        let index = self.reach(inst);
        TExpr { kind: TExprKind::FuncVal(index), ty, pos }
    }

    /// A call `f(args)` where `f` is a variable holding a function value.
    fn call_value(&mut self, p: Place, name: &str, args: &[Expr], pos: Pos, in_expr: bool) -> TExpr {
        let fty = self.var(p).full_type();
        let func = TExpr { kind: TExprKind::Load(p), ty: fty, pos };
        let (params, ret) = func_parts(fty).expect("a function type");
        if in_expr && ret.is_none() {
            self.report_structural(Error::new(pos, format!("\"{}\" is a procedure value and returns nothing", name)));
            return unknown(pos);
        }
        if args.len() != params.len() {
            self.report_structural(Error::new(
                pos,
                format!("\"{}\" takes {} value{}, here it gets {}", name, params.len(), if params.len() == 1 { "" } else { "s" }, args.len()),
            ));
            return unknown(pos);
        }
        let targs: Vec<TExpr> = args.iter().map(|a| self.expr(a)).collect();
        let mut out = Vec::with_capacity(targs.len());
        for (k, (t, expected)) in targs.into_iter().zip(&params).enumerate() {
            if !fits(*expected, t.ty) {
                let e = Error::new(
                    t.pos,
                    format!("value {} passed to \"{}\" must be {}, here it is {}", k + 1, name, expected.full_name(), t.ty.full_name()),
                );
                self.report(float_hint(e, *expected, t.ty));
            }
            out.push(convert(t, expected.base()));
        }
        let ty = if in_expr { ret.unwrap_or(Type::Unknown) } else { Type::Unknown };
        TExpr { kind: TExprKind::CallVal { func: Box::new(func), args: out }, ty, pos }
    }

    /// `transform` / `keep` / `reduce`: a list operation driven by a function.
    pub(crate) fn hof(&mut self, name: &str, args: &[Expr], pos: Pos) -> TExpr {
        use crate::tir::HofOp;
        let op = match name {
            "transform" => HofOp::Transform,
            "keep" => HofOp::Keep,
            _ => HofOp::Reduce,
        };
        let want = if op == HofOp::Reduce { 3 } else { 2 };
        if args.len() != want {
            self.report_structural(Error::new(pos, format!("{} takes {} values, here it gets {}", name, want, args.len())));
            return unknown(pos);
        }
        let list = self.expr(&args[0]);
        let func = self.expr(&args[1]);
        let elem = match list.ty {
            Type::Array(Some(b)) => Some(Type::Base(b)),
            other => list_elem(other),
        };
        let (Some(elem), Some((fparams, fret))) = (elem, func_parts(func.ty)) else {
            if list.ty != Type::Unknown && func.ty != Type::Unknown {
                self.report(Error::new(
                    pos,
                    format!("{} works on a list with a function, here it gets {} and {}", name, list.ty.full_name(), func.ty.full_name()),
                ));
            }
            return unknown(pos);
        };
        let matches_one = |params: &[Type], a: Type| params.len() == 1 && fits(params[0], a);
        let (init, result) = match op {
            HofOp::Transform => {
                if !matches_one(&fparams, elem) || fret.is_none() {
                    self.report(Error::new(pos, format!("transform needs a function({}) that returns a value", elem.full_name())));
                    return unknown(pos);
                }
                (None, list_of(fret.expect("checked")))
            }
            HofOp::Keep => {
                if !matches_one(&fparams, elem) || fret != Some(Type::Base(BaseType::Bool)) {
                    self.report(Error::new(pos, format!("keep needs a function({}) as bool", elem.full_name())));
                    return unknown(pos);
                }
                (None, list.ty)
            }
            HofOp::Reduce => {
                let start = self.expr(&args[2]);
                let acc = start.ty;
                let ok = fparams.len() == 2 && fits(fparams[0], acc) && fits(fparams[1], elem) && fret == Some(acc);
                if !ok {
                    self.report(Error::new(
                        pos,
                        format!("reduce needs a function({}, {}) as {}", acc.full_name(), elem.full_name(), acc.full_name()),
                    ));
                    return unknown(pos);
                }
                (Some(Box::new(start)), acc)
            }
        };
        TExpr { kind: TExprKind::Hof { op, list: Box::new(list), func: Box::new(func), init }, ty: result, pos }
    }

    /// A unit or constant name written as text is checked before the program runs.
    fn check_unit_names(&mut self, b: Builtin, args: &[Expr]) {
        use crate::library::units;
        let lit = |i: usize| match args.get(i).map(|a| &a.kind) {
            Some(ExprKind::Str(s)) => Some(s.as_str()),
            _ => None,
        };
        let result = match b {
            Builtin::UnitsConvert => match (lit(1), lit(2)) {
                (Some(from), Some(to)) => units::compatible(from, to).map_err(|e| (if units::unit(from).is_err() { 1 } else { 2 }, e)),
                (Some(from), None) => units::unit(from).map(|_| ()).map_err(|e| (1, e)),
                (None, Some(to)) => units::unit(to).map(|_| ()).map_err(|e| (2, e)),
                _ => Ok(()),
            },
            Builtin::UnitsKind => lit(0).map_or(Ok(()), |n| units::unit(n).map(|_| ()).map_err(|e| (0, e))),
            Builtin::ConstantsValue => lit(0).map_or(Ok(()), |n| units::constant(n).map(|_| ()).map_err(|e| (0, e))),
            _ => Ok(()),
        };
        if let Err((i, e)) = result {
            self.report(Error::new(args[i].pos, format!("{}: {}", b.name(), e)));
        }
    }

    pub(crate) fn unknown_function(&self, name: &str, pos: Pos) -> Error {
        let e = Error::new(pos, format!("function \"{}\" does not exist", name));
        if let Some(new) = crate::builtins::moved_function(name) {
            return if new.is_empty() {
                e.with_hint(format!("{} was removed from the standard library", name))
            } else {
                e.with_hint(format!("{} is now {}", name, new))
            };
        }
        // names other languages use for something Globw writes differently
        let other = match name {
            "len" => Some("the length of a list or a text is length(x)"),
            "exit" | "quit" => Some("to end the program write stop()"),
            "average" | "mean" | "avg" => Some("the average of a list is stats.mean(list), after import stats"),
            _ => None,
        };
        if let Some(hint) = other {
            return e.with_hint(hint);
        }
        if let Some(k) = miscased_statement_keyword(name) {
            return e.with_hint(format!("keywords are written in lowercase: write {}", k));
        }
        if let Some(b) = BUILTINS.iter().find(|b| b.eq_ignore_ascii_case(name)) {
            return e.with_hint(format!("did you mean {}?", b));
        }
        if let Some(b) = crate::builtins::lookup(&name.to_lowercase()) {
            return e.with_hint(format!("did you mean {}?", b.name()));
        }
        e
    }
}
