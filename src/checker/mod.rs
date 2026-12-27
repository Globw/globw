//! Semantic analysis: name resolution, checking of the declared types,
//! definite assignment and return checks. Produces the typed program
//! consumed by the compiler.

mod calls;
mod exprs;
mod stmts;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use crate::ast::{Decl, Program, Shape, Stmt, StmtKind};
use crate::errors::{Error, Pos};
use crate::tir::*;

pub(crate) const FLOAT_TO_INT_HINT: &str = "use round(x) to turn a float into an int, or div to divide integers";

pub const BUILTINS: [&str; 8] = ["input", "output", "length", "append", "remove", "transform", "keep", "reduce"];

/// Names of all built-ins, which cannot be used for variables or functions.
pub fn is_builtin_name(name: &str) -> bool {
    BUILTINS.contains(&name) || crate::builtins::lookup(name).is_some()
}

/// Names a program cannot give to its own variables, functions, classes or
/// enums: only the core statements of the language. Any other built-in name
/// can be reused, and the program's own definition then wins, so a function
/// added to the standard library later never breaks a program that already
/// uses its name. (New built-ins go into modules anyway, since Globw 1.0.)
pub fn is_reserved_name(name: &str) -> bool {
    BUILTINS.contains(&name)
}

/// A call written by the module stage as `__b.name`: the built-in `name`, also
/// where the program has a function of that name (a module calling `sum`
/// while the main program defines its own `sum`).
pub(crate) const FORCE_BUILTIN: &str = "__b.";

/// A variable as the checker sees it. For arrays, matrices and lists `ty`
/// is the element type.
#[derive(Debug, Clone)]
pub(crate) struct Var {
    pub(crate) name: String,
    pub(crate) shape: Shape,
    pub(crate) ty: Option<BaseType>,
    /// where the type was first fixed, for conflict messages
    pub(crate) origin: Option<Pos>,
    pub(crate) conflict: Option<Error>,
    pub(crate) is_param: bool,
    /// the whole declared type (lists and dictionaries may nest)
    pub(crate) full: Type,
}

impl Var {
    pub(crate) fn declared(d: &Decl) -> Var {
        Var {
            name: d.name.clone(),
            shape: d.shape.clone(),
            ty: Some(d.ty),
            origin: Some(d.pos),
            conflict: None,
            is_param: false,
            full: d.full,
        }
    }

    pub(crate) fn full_type(&self) -> Type {
        match self.shape {
            Shape::Scalar if matches!(self.full, Type::Object(_) | Type::Func(_) | Type::Tuple(_) | Type::Grid | Type::Enum(_)) => self.full,
            Shape::Scalar => self.ty.map_or(Type::Unknown, Type::Base),
            Shape::Array(_) => Type::Array(self.ty),
            Shape::Matrix(..) => Type::Matrix(self.ty),
            Shape::List | Shape::Dict | Shape::Set => self.full,
        }
    }
}

/// The main program (`sub == None`) or one subprogram, with its variables.
pub(crate) struct Instance {
    pub(crate) sub: Option<usize>,
    pub(crate) locals: Vec<Var>,
    pub(crate) ret: Option<Type>,
    pub(crate) final_index: Option<usize>,
}

pub(crate) struct Checker<'p> {
    pub(crate) prog: &'p Program,
    pub(crate) globals: Vec<Var>,
    pub(crate) instances: Vec<Instance>,
    pub(crate) by_key: HashMap<(usize, Vec<Type>), usize>,
    pub(crate) sub_by_name: HashMap<String, usize>,
    /// set whenever a type, a return type or the set of instances grows
    pub(crate) changed: bool,
    /// true only in the last round: errors are reported and IR is kept
    pub(crate) is_final: bool,
    /// true while checking a never-called subprogram: only structural errors count
    pub(crate) names_only: bool,
    /// true only in a guessing round: operator hints may give types to unknown variables
    pub(crate) hints: bool,
    pub(crate) errors: Vec<Error>,
    pub(crate) current: usize,
    pub(crate) queue: Vec<usize>,
    pub(crate) visited: HashSet<usize>,
    /// definite assignment state of the current instance's locals
    pub(crate) assigned: Vec<bool>,
    pub(crate) final_queue: Vec<usize>,
    /// how many loops enclose the statement being checked (for break and continue)
    pub(crate) loops: usize,
}

pub fn check(prog: &Program) -> Result<TProgram, Vec<Error>> {
    let mut c = Checker::new(prog);
    c.check_declarations();
    if !c.errors.is_empty() {
        return Err(c.errors);
    }
    // Real types (literals, assignments, returns) settle first. Only then do
    // guesses from how unknown variables are used fill the gaps, one round at
    // a time, and only then does anything still unknown become a string.
    let mut rounds = 0;
    loop {
        loop {
            c.changed = false;
            c.round();
            rounds += 1;
            assert!(rounds < 10_000, "internal error: type inference does not converge");
            if !c.changed {
                break;
            }
        }
        c.hints = true;
        c.changed = false;
        c.round();
        c.hints = false;
        if c.changed {
            continue;
        }
        if !c.default_unknowns() {
            break;
        }
    }
    c.is_final = true;
    let program = c.final_round();
    if c.errors.is_empty() {
        Ok(program)
    } else {
        Err(c.errors)
    }
}

impl<'p> Checker<'p> {
    fn new(prog: &'p Program) -> Checker<'p> {
        let main = Instance {
            sub: None,
            locals: prog.locals.iter().map(Var::declared).collect(),
            ret: None,
            final_index: None,
        };
        Checker {
            prog,
            globals: prog.globals.iter().map(Var::declared).collect(),
            instances: vec![main],
            by_key: HashMap::new(),
            sub_by_name: prog.subprograms.iter().enumerate().map(|(i, s)| (s.name.clone(), i)).collect(),
            changed: false,
            is_final: false,
            names_only: false,
            hints: false,
            errors: Vec::new(),
            current: 0,
            queue: Vec::new(),
            visited: HashSet::new(),
            assigned: Vec::new(),
            final_queue: Vec::new(),
            loops: 0,
        }
    }

    /// Records an error that depends on types (all types are declared, so
    /// these are reported in never-called subprograms too).
    pub(crate) fn report(&mut self, e: Error) {
        self.report_structural(e);
    }

    /// Records an error that does not depend on types. Only the final round
    /// reports; duplicates are dropped and at most 20 errors are kept.
    pub(crate) fn report_structural(&mut self, e: Error) {
        if self.is_final && self.errors.len() < 20 && !self.errors.contains(&e) {
            self.errors.push(e);
        }
    }

    fn check_declarations(&mut self) {
        let prog = self.prog;
        let mut functions = HashSet::new();
        for s in &prog.subprograms {
            if is_reserved_name(&s.name) {
                self.errors.push(Error::new(s.pos, format!("\"{}\" is a built-in name: choose another one", s.name)));
            } else if !functions.insert(s.name.clone()) {
                self.errors.push(Error::new(s.pos, format!("function \"{}\" is defined twice", s.name)));
            }
        }
        let globals: Vec<(&str, Pos)> = prog.globals.iter().map(|d| (d.name.as_str(), d.pos)).collect();
        self.check_names(&globals, &[], &functions);
        let main: Vec<(&str, Pos)> = prog.locals.iter().map(|d| (d.name.as_str(), d.pos)).collect();
        self.check_names(&main, &globals, &functions);
        // local names clash only with the functions of their own file: the
        // functions of module "m" are named "m.f", those of the program just "f"
        let module_of = |name: &str| name.rsplit_once('.').map_or(String::new(), |(m, _)| m.to_string());
        for s in &prog.subprograms {
            let module = module_of(&s.name);
            let own: HashSet<String> = functions
                .iter()
                .filter(|f| module_of(f) == module)
                .map(|f| f.rsplit_once('.').map_or(f.clone(), |(_, n)| n.to_string()))
                .collect();
            let mut names: Vec<(&str, Pos)> = s.params.iter().map(|d| (d.name.as_str(), d.pos)).collect();
            names.extend(s.locals.iter().map(|d| (d.name.as_str(), d.pos)));
            self.check_names(&names, &[], &own);
        }
    }

    fn check_names(&mut self, names: &[(&str, Pos)], globals: &[(&str, Pos)], functions: &HashSet<String>) {
        let mut seen = HashSet::new();
        for &(name, pos) in names {
            let message = if !seen.insert(name) {
                format!("\"{}\" is declared twice", name)
            } else if is_reserved_name(name) {
                format!("\"{}\" is a built-in name: choose another one", name)
            } else if functions.contains(name) {
                format!("\"{}\" is already the name of a function", name)
            } else if globals.iter().any(|(g, _)| *g == name) {
                format!("\"{}\" is already declared as global", name)
            } else {
                continue;
            };
            self.errors.push(Error::new(pos, message));
        }
    }

    /// One inference round: visits the main program and every instance it reaches.
    fn round(&mut self) {
        self.visited.clear();
        self.visited.insert(0);
        self.queue = vec![0];
        while let Some(i) = self.queue.pop() {
            self.visit(i);
        }
    }

    /// Notes that instance `i` is called. In inference rounds it gets queued
    /// for a visit; in the final round it gets its index in the output program.
    pub(crate) fn reach(&mut self, i: usize) -> usize {
        if self.names_only {
            return 0;
        }
        if self.is_final {
            if let Some(k) = self.instances[i].final_index {
                return k;
            }
            let k = self.final_queue.len();
            self.final_queue.push(i);
            self.instances[i].final_index = Some(k);
            return k;
        }
        if self.visited.insert(i) {
            self.queue.push(i);
        }
        0
    }

    pub(crate) fn visit(&mut self, i: usize) -> Vec<TStmt> {
        let prog = self.prog;
        self.current = i;
        self.loops = 0;
        self.assigned = self.instances[i].locals.iter().map(|v| v.is_param || v.shape != Shape::Scalar).collect();
        let body = match self.instances[i].sub {
            None => &prog.body,
            Some(s) => &prog.subprograms[s].body,
        };
        let out = self.block(body);
        if let Some(s) = self.instances[i].sub {
            let sub = &prog.subprograms[s];
            if sub.is_function && !always_returns(&sub.body) {
                self.report_structural(
                    Error::new(sub.pos, format!("function \"{}\" can reach end function without return", sub.name))
                        .with_hint("add return value at the end"),
                );
            }
        }
        out
    }

    /// Gives the string type to everything whose type is still unknown (for
    /// example a variable only ever read with input). Returns true if anything changed.
    fn default_unknowns(&mut self) -> bool {
        let mut changed = false;
        let visited: Vec<usize> = self.visited.iter().copied().collect();
        for i in visited {
            for v in &mut self.instances[i].locals {
                if v.ty.is_none() {
                    v.ty = Some(BaseType::Str);
                    changed = true;
                }
            }
        }
        for v in &mut self.globals {
            if v.ty.is_none() {
                v.ty = Some(BaseType::Str);
                changed = true;
            }
        }
        changed
    }

    fn final_round(&mut self) -> TProgram {
        self.reach(0);
        let mut functions = Vec::new();
        let mut k = 0;
        while k < self.final_queue.len() {
            let i = self.final_queue[k];
            let body = self.visit(i);
            functions.push(self.function(i, body));
            k += 1;
        }
        self.check_uncalled();
        let mut conflicts: Vec<Error> = Vec::new();
        for &i in &self.final_queue {
            conflicts.extend(self.instances[i].locals.iter().filter_map(|v| v.conflict.clone()));
        }
        conflicts.extend(self.globals.iter().filter_map(|v| v.conflict.clone()));
        for e in conflicts {
            self.report(e);
        }
        let mut targets = vec![-1i32; self.prog.subprograms.len()];
        for (k, &i) in self.final_queue.iter().enumerate() {
            if let Some(s) = self.instances[i].sub {
                targets[s] = k as i32;
            }
        }
        crate::tir::set_method_targets(targets);
        self.errors.sort_by_key(|e| (e.pos.line, e.pos.col));
        TProgram { globals: self.globals.iter().map(slot).collect(), functions }
    }

    /// Visits every subprogram that the final round never reached, so that
    /// names are checked even in code that is not called yet.
    fn check_uncalled(&mut self) {
        let prog = self.prog;
        for s in 0..prog.subprograms.len() {
            let reached = self.instances.iter().any(|i| i.sub == Some(s) && i.final_index.is_some());
            if reached {
                continue;
            }
            let inst = self.instance(s);
            self.names_only = true;
            self.visit(inst);
            self.names_only = false;
        }
    }

    fn function(&self, i: usize, body: Vec<TStmt>) -> TFunction {
        let inst = &self.instances[i];
        let (name, n_params, is_function) = match inst.sub {
            None => ("main".to_string(), 0, false),
            Some(s) => {
                let sub = &self.prog.subprograms[s];
                (sub.name.clone(), sub.params.len(), sub.is_function)
            }
        };
        TFunction {
            name,
            n_params,
            locals: inst.locals.iter().map(slot).collect(),
            ret: if is_function { inst.ret } else { None },
            body,
        }
    }

    pub(crate) fn lookup(&self, name: &str) -> Option<Place> {
        if let Some(i) = self.instances[self.current].locals.iter().position(|v| v.name == name) {
            return Some(Place::Local(i as u16));
        }
        self.globals.iter().position(|v| v.name == name).map(|i| Place::Global(i as u16))
    }

    pub(crate) fn var(&self, p: Place) -> &Var {
        match p {
            Place::Local(i) => &self.instances[self.current].locals[i as usize],
            Place::Global(i) => &self.globals[i as usize],
        }
    }

    fn var_mut(&mut self, p: Place) -> &mut Var {
        match p {
            Place::Local(i) => &mut self.instances[self.current].locals[i as usize],
            Place::Global(i) => &mut self.globals[i as usize],
        }
    }

    /// A value of type `t` goes into a variable (or one of its elements).
    /// It must fit the declared type: an int fits a float, nothing else differs.
    pub(crate) fn widen(&mut self, p: Place, t: BaseType, pos: Pos) {
        let v = self.var_mut(p);
        match v.ty {
            None => {
                v.ty = Some(t);
                v.origin = Some(pos);
                self.changed = true;
            }
            Some(declared) if join(declared, t) == Some(declared) => {}
            Some(declared) => {
                let err = conflict_error(v, declared, t, pos);
                self.report(err);
            }
        }
    }

    /// A guess: if `e` is a variable (or an element) whose type is still
    /// unknown, gives it type `t`. Guesses only apply in guessing rounds and
    /// never change a type that is already known.
    pub(crate) fn hint(&mut self, e: &TExpr, t: BaseType) {
        if !self.hints || e.ty != Type::Unknown {
            return;
        }
        match &e.kind {
            TExprKind::Load(p) | TExprKind::Elem(p, _) if self.var(*p).ty.is_none() => self.widen(*p, t, e.pos),
            _ => {}
        }
    }
}

fn conflict_error(v: &Var, declared: BaseType, new: BaseType, pos: Pos) -> Error {
    let message = if v.shape == Shape::Scalar {
        format!("\"{}\" is {}, but here it gets {}", v.name, declared.name(), new.name())
    } else {
        format!("the elements of \"{}\" are {}, but here they get {}", v.name, declared.plural(), new.name())
    };
    let e = Error::new(pos, message);
    if declared == BaseType::Int && new == BaseType::Real {
        e.with_hint(FLOAT_TO_INT_HINT)
    } else {
        e
    }
}

fn slot(v: &Var) -> Slot {
    Slot { name: v.name.clone(), ty: v.full_type(), shape: v.shape.clone(), is_param: v.is_param, pos: v.origin.unwrap_or_default() }
}

/// True if every path through `body` ends in RETURN.
pub(crate) fn always_returns(body: &[Stmt]) -> bool {
    body.iter().any(|s| match &s.kind {
        StmtKind::Return(_) => true,
        StmtKind::If { branches, else_body: Some(e) } => {
            branches.iter().all(|(_, b)| always_returns(b)) && always_returns(e)
        }
        StmtKind::Repeat(b, _) => always_returns(b),
        _ => false,
    })
}
