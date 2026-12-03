//! A rewrite of the bytecode for the interpreter alone (when the JIT is off): it
//! runs the same program in fewer, larger instructions.
//!
//! - jumps to a jump go straight to the final target;
//! - a comparison into a temporary followed by `JumpIfFalse` on it becomes one
//!   compare-and-jump (`JumpUnlessI`, `JumpUnlessIImm`, `JumpUnlessR`,
//!   `JumpUnlessRImm`);
//! - a real constant loaded into a temporary and used once by the next
//!   instruction is folded into it (`AddRImm`, `SubRImm`, `MulRImm`, `DivRImm`).
//!
//! A pair is fused only when its temporary is dead afterwards (a liveness
//! analysis over the function) and its second instruction is not a jump target.
//! Each new instruction keeps the source position of the one that can fail, so
//! errors point at the same line. The JIT never sees this code: it compiles the
//! original, whose shapes it recognises.

use crate::bytecode::{Cmp, Function, Module, Op, Reg};
use crate::errors::Pos;

/// The module with every function rewritten.
pub fn module(m: &Module) -> Module {
    let mut out = m.clone();
    for f in &mut out.functions {
        optimize(f);
    }
    out
}

/// The comparison that holds exactly when `c` does not (integers only).
fn negate(c: Cmp) -> Cmp {
    match c {
        Cmp::Lt => Cmp::GtEq,
        Cmp::GtEq => Cmp::Lt,
        Cmp::Gt => Cmp::LtEq,
        Cmp::LtEq => Cmp::Gt,
        Cmp::Eq => Cmp::NotEq,
        Cmp::NotEq => Cmp::Eq,
    }
}

fn swap_cmp(c: Cmp) -> Cmp {
    match c {
        Cmp::Lt => Cmp::Gt,
        Cmp::Gt => Cmp::Lt,
        Cmp::LtEq => Cmp::GtEq,
        Cmp::GtEq => Cmp::LtEq,
        Cmp::Eq => Cmp::Eq,
        Cmp::NotEq => Cmp::NotEq,
    }
}

/// The code index an instruction may jump to, if any.
fn target(op: &Op) -> Option<u32> {
    match *op {
        Op::Jump(t)
        | Op::JumpIfFalse(_, t)
        | Op::JumpIfTrue(_, t)
        | Op::JumpUnlessI(_, _, _, t)
        | Op::JumpUnlessIImm(_, _, _, t)
        | Op::JumpUnlessR(_, _, _, t)
        | Op::JumpUnlessRImm(_, _, _, t)
        | Op::JumpUnlessElem(_, _, t)
        | Op::PushHandler(t, _) => Some(t),
        Op::ForInit { exit, .. } => Some(exit),
        Op::ForStep { body, .. } => Some(body),
        _ => None,
    }
}

fn set_target(op: &mut Op, to: u32) {
    match op {
        Op::Jump(t)
        | Op::JumpIfFalse(_, t)
        | Op::JumpIfTrue(_, t)
        | Op::JumpUnlessI(_, _, _, t)
        | Op::JumpUnlessIImm(_, _, _, t)
        | Op::JumpUnlessR(_, _, _, t)
        | Op::JumpUnlessRImm(_, _, _, t)
        | Op::JumpUnlessElem(_, _, t)
        | Op::PushHandler(t, _) => *t = to,
        Op::ForInit { exit, .. } => *exit = to,
        Op::ForStep { body, .. } => *body = to,
        _ => {}
    }
}

/// Where control can go after the instruction at `i`.
fn successors(code: &[Op], i: usize, out: &mut Vec<usize>) {
    out.clear();
    let next = i + 1;
    match code[i] {
        Op::Jump(t) => out.push(t as usize),
        Op::Ret(_) | Op::RetNone | Op::Fail(_) => {}
        op => {
            if next < code.len() {
                out.push(next);
            }
            if let Some(t) = target(&op) {
                out.push(t as usize);
            }
        }
    }
}

/// The registers an instruction reads and writes. `None` for the reads means
/// "it may read any register": calls, built-ins and everything not listed, so
/// the analysis stays on the safe side for them.
fn reads_writes(op: &Op, r: &mut Vec<Reg>, w: &mut Vec<Reg>) -> bool {
    r.clear();
    w.clear();
    match *op {
        Op::LoadInt(d, _) | Op::LoadReal(d, _) | Op::LoadBool(d, _) | Op::LoadStr(d, _) | Op::LoadNull(d) | Op::LoadFunc(d, _) => w.push(d),
        Op::Move(d, s) | Op::NegI(d, s) | Op::NegR(d, s) | Op::Not(d, s) | Op::ToReal(d, s) | Op::ToStr(d, s) | Op::Length(d, s) | Op::IsNull(d, s) => {
            r.push(s);
            w.push(d)
        }
        Op::AddI(d, a, b)
        | Op::SubI(d, a, b)
        | Op::MulI(d, a, b)
        | Op::DivI(d, a, b)
        | Op::ModI(d, a, b)
        | Op::AddR(d, a, b)
        | Op::SubR(d, a, b)
        | Op::MulR(d, a, b)
        | Op::DivR(d, a, b)
        | Op::Concat(d, a, b)
        | Op::CmpI(_, d, a, b)
        | Op::CmpR(_, d, a, b)
        | Op::CmpS(_, d, a, b)
        | Op::CmpB(_, d, a, b) => {
            r.extend([a, b]);
            w.push(d)
        }
        Op::AddIImm(d, a, _)
        | Op::SubIImm(d, a, _)
        | Op::MulIImm(d, a, _)
        | Op::DivIImm(d, a, _)
        | Op::ModIImm(d, a, _)
        | Op::CmpIImm(_, d, a, _)
        | Op::AddRImm(d, a, _)
        | Op::SubRImm(d, a, _)
        | Op::MulRImm(d, a, _)
        | Op::DivRImm(d, a, _) => {
            r.push(a);
            w.push(d)
        }
        Op::Jump(_) | Op::PopHandler | Op::PrintLn | Op::RetNone => {}
        Op::JumpIfFalse(c, _) | Op::JumpIfTrue(c, _) | Op::Ret(c) | Op::Print(c) | Op::Fail(c) => r.push(c),
        Op::JumpUnlessI(_, a, b, _) | Op::JumpUnlessR(_, a, b, _) => r.extend([a, b]),
        Op::JumpUnlessIImm(_, a, _, _) | Op::JumpUnlessRImm(_, a, _, _) => r.push(a),
        Op::GetElem(d, c, i) => {
            r.extend([c, i]);
            w.push(d)
        }
        Op::SetElem(c, i, s) => r.extend([c, i, s]),
        Op::SetElemB(c, i, _) | Op::JumpUnlessElem(c, i, _) => r.extend([c, i]),
        Op::RetIfIImm(_, a, _, s) => r.extend([a, s]),
        Op::CallAddImm { arg, a, dst, .. } => {
            r.push(a);
            w.extend([arg, dst])
        }
        Op::RetAddI(d, a, b) => {
            r.extend([a, b]);
            w.push(d)
        }
        // a call reads its arguments and writes its result: the callee has
        // registers of its own and cannot see the caller's
        Op::Call { first, argc, dst, .. } => {
            r.extend(first..first + argc);
            w.push(dst)
        }
        Op::MulAddR(d, a, b, c) | Op::MulSubR(d, a, b, c) | Op::SubMulR(d, a, b, c) => {
            r.extend([a, b, c]);
            w.push(d)
        }
        Op::ForInit { var, end, step, .. } => r.extend([var, end, step]),
        Op::ForStep { var, end, step, .. } => {
            r.extend([var, end, step]);
            w.push(var)
        }
        _ => return false,
    }
    true
}

/// Live registers after each instruction, as bit sets.
fn live_out(code: &[Op], n_regs: usize) -> Vec<Vec<u64>> {
    let words = n_regs.div_ceil(64).max(1);
    let all = vec![u64::MAX; words];
    let mut live_in = vec![vec![0u64; words]; code.len()];
    let mut out = vec![vec![0u64; words]; code.len()];
    let (mut r, mut w, mut succ) = (Vec::new(), Vec::new(), Vec::new());
    let mut changed = true;
    while changed {
        changed = false;
        for i in (0..code.len()).rev() {
            successors(code, i, &mut succ);
            let mut o = vec![0u64; words];
            for &s in &succ {
                for k in 0..words {
                    o[k] |= live_in[s][k];
                }
            }
            let inn = if reads_writes(&code[i], &mut r, &mut w) {
                let mut v = o.clone();
                for &d in &w {
                    v[d as usize / 64] &= !(1u64 << (d % 64));
                }
                for &s in &r {
                    v[s as usize / 64] |= 1u64 << (s % 64);
                }
                v
            } else {
                all.clone()
            };
            if inn != live_in[i] {
                live_in[i] = inn;
                changed = true;
            }
            out[i] = o;
        }
    }
    out
}

/// True when every register named by an instruction whose registers are known
/// (see `reads_writes`) is below its function's register count: the condition
/// for the interpreter's fast path, which reads them without bounds checks.
pub fn registers_in_range(m: &Module) -> bool {
    let (mut r, mut w) = (Vec::new(), Vec::new());
    m.functions.iter().all(|f| {
        f.code.iter().all(|op| {
            !reads_writes(op, &mut r, &mut w) || r.iter().chain(w.iter()).all(|&x| x < f.n_regs)
        })
    })
}

fn is_live(set: &[u64], r: Reg) -> bool {
    set[r as usize / 64] & (1u64 << (r % 64)) != 0
}

/// Sends a jump that lands on an unconditional jump (or, for `JumpIfFalse r`, on
/// another `JumpIfFalse r`, which jumps too) straight to where it ends up.
fn thread_jumps(code: &mut [Op]) {
    for i in 0..code.len() {
        let Some(mut t) = target(&code[i]) else { continue };
        if matches!(code[i], Op::PushHandler(..) | Op::ForInit { .. } | Op::ForStep { .. }) {
            continue;
        }
        let cond = if let Op::JumpIfFalse(c, _) = code[i] { Some(c) } else { None };
        for _ in 0..8 {
            match code.get(t as usize) {
                Some(&Op::Jump(u)) if u != t => t = u,
                Some(&Op::JumpIfFalse(c, u)) if Some(c) == cond && u != t => t = u,
                _ => break,
            }
        }
        set_target(&mut code[i], t);
    }
}

fn optimize(f: &mut Function) {
    if f.code.is_empty() {
        return;
    }
    thread_jumps(&mut f.code);
    // a try block can jump to its catch from any instruction: keep those
    // functions as they are, past the jump threading
    if f.code.iter().any(|op| matches!(op, Op::PushHandler(..))) {
        return;
    }
    let code = &f.code;
    let live = live_out(code, f.n_regs as usize);
    let mut is_target = vec![false; code.len() + 1];
    for op in code {
        if let Some(t) = target(op) {
            is_target[t as usize] = true;
        }
    }
    // a temporary written at `i` and read only by the next instruction
    let dead_after = |r: Reg, at: usize| !is_live(&live[at], r);

    let mut new_code = Vec::with_capacity(code.len());
    let mut new_pos = Vec::with_capacity(code.len());
    let mut map = vec![0u32; code.len() + 1];
    let mut i = 0;
    while i < code.len() {
        map[i] = new_code.len() as u32;
        let next = code.get(i + 1).copied();
        let next_free = i + 1 < code.len() && !is_target[i + 1];
        let next2 = code.get(i + 2).copied();
        let next2_free = i + 2 < code.len() && !is_target[i + 2];
        // a jump to the next instruction does nothing
        if let Op::Jump(t) = code[i] {
            if t as usize == i + 1 {
                i += 1;
                continue;
            }
        }
        let mut fused: Option<(Op, usize)> = None; // the new instruction, ops consumed
        match (code[i], next) {
            // a comparison only tested by the jump after it
            (Op::CmpI(c, t, a, b), Some(Op::JumpIfFalse(t2, l))) if next_free && t == t2 && dead_after(t, i + 1) => {
                fused = Some((Op::JumpUnlessI(c, a, b, l), 2));
            }
            (Op::CmpIImm(c, t, a, n), Some(Op::JumpIfFalse(t2, l))) if next_free && t == t2 && dead_after(t, i + 1) => {
                fused = Some((Op::JumpUnlessIImm(c, a, n, l), 2));
            }
            (Op::CmpR(c, t, a, b), Some(Op::JumpIfFalse(t2, l))) if next_free && t == t2 && dead_after(t, i + 1) => {
                fused = Some((Op::JumpUnlessR(c, a, b, l), 2));
            }
            // an element only tested by the jump after it
            (Op::GetElem(t, c, x), Some(Op::JumpIfFalse(t2, l))) if next_free && t == t2 && t != c && t != x && dead_after(t, i + 1) => {
                fused = Some((Op::JumpUnlessElem(c, x, l), 2));
            }
            // a product used once, by the sum or difference after it
            (Op::MulR(t, a, b), Some(Op::AddR(d, x, y))) if next_free && (x == t) != (y == t) && t != a && t != b && (d == t || dead_after(t, i + 1)) => {
                let c = if x == t { y } else { x };
                fused = Some((Op::MulAddR(d, a, b, c), 2));
            }
            (Op::MulR(t, a, b), Some(Op::SubR(d, x, y))) if next_free && (x == t) != (y == t) && t != a && t != b && (d == t || dead_after(t, i + 1)) => {
                fused = Some((if x == t { Op::MulSubR(d, a, b, y) } else { Op::SubMulR(d, a, b, x) }, 2));
            }
            // a constant bool stored into an element
            (Op::LoadBool(t, b), Some(Op::SetElem(c, x, s))) if next_free && s == t && t != c && t != x && dead_after(t, i + 1) => {
                fused = Some((Op::SetElemB(c, x, b), 2));
            }
            // a real constant used once, by the next instruction
            (Op::LoadReal(k, x), Some(op)) if next_free => {
                let imm = |d: Reg, a: Reg, b: Reg, commutes: bool| -> Option<(Reg, Reg)> {
                    if a == b || !(d == k || dead_after(k, i + 1)) {
                        return None;
                    }
                    if b == k {
                        Some((d, a))
                    } else if a == k && commutes {
                        Some((d, b))
                    } else {
                        None
                    }
                };
                fused = match op {
                    Op::AddR(d, a, b) => imm(d, a, b, true).map(|(d, a)| (Op::AddRImm(d, a, x), 2)),
                    Op::MulR(d, a, b) => imm(d, a, b, true).map(|(d, a)| (Op::MulRImm(d, a, x), 2)),
                    Op::SubR(d, a, b) => imm(d, a, b, false).map(|(d, a)| (Op::SubRImm(d, a, x), 2)),
                    Op::DivR(d, a, b) if x != 0.0 => imm(d, a, b, false).map(|(d, a)| (Op::DivRImm(d, a, x), 2)),
                    // constant, comparison, jump: one compare-with-constant-and-jump
                    Op::CmpR(c, t, a, b) if next2_free && a != b && (a == k || b == k) => match next2 {
                        Some(Op::JumpIfFalse(t2, l)) if t2 == t && dead_after(t, i + 2) && (t == k || dead_after(k, i + 2)) => {
                            let (c, a) = if b == k { (c, a) } else { (swap_cmp(c), b) };
                            Some((Op::JumpUnlessRImm(c, a, x, l), 3))
                        }
                        _ => None,
                    },
                    _ => None,
                };
            }
            _ => {}
        }
        match fused {
            Some((op, n)) => {
                // the position of the instruction that can fail (or of the jump)
                new_code.push(op);
                new_pos.push(f.positions[i + n - 1]);
                for k in 1..n {
                    map[i + k] = map[i];
                }
                i += n;
            }
            None => {
                new_code.push(code[i]);
                new_pos.push(f.positions[i]);
                i += 1;
            }
        }
    }
    map[code.len()] = new_code.len() as u32;
    for op in &mut new_code {
        if let Some(t) = target(op) {
            set_target(op, map[t as usize]);
        }
    }
    // a loop that jumps back to its integer test, and leaves to just after that
    // jump: test at the bottom instead (the opposite comparison, back to the body),
    // one jump less a turn. Exact for integers; reals are left alone (NaN).
    for j in 0..new_code.len() {
        if let Op::Jump(t) = new_code[j] {
            let t = t as usize;
            if t < j {
                new_code[j] = match new_code[t] {
                    Op::JumpUnlessI(c, a, b, e) if e as usize == j + 1 => Op::JumpUnlessI(negate(c), a, b, t as u32 + 1),
                    Op::JumpUnlessIImm(c, a, n, e) if e as usize == j + 1 => Op::JumpUnlessIImm(negate(c), a, n, t as u32 + 1),
                    other => {
                        let _ = other;
                        continue;
                    }
                };
            }
        }
    }
    let (code, positions) = fuse_returns(new_code, new_pos);
    f.code = code;
    f.positions = positions;
}

/// Returns fused with what comes before them: a test that returns
/// (`if(n < 2) return n`) and a return of a sum (`return a + b`). Run last, on
/// the rewritten code.
fn fuse_returns(code: Vec<Op>, pos: Vec<Pos>) -> (Vec<Op>, Vec<Pos>) {
    let mut is_target = vec![false; code.len() + 1];
    for op in &code {
        if let Some(t) = target(op) {
            is_target[t as usize] = true;
        }
    }
    let mut out = Vec::with_capacity(code.len());
    let mut out_pos = Vec::with_capacity(code.len());
    let mut map = vec![0u32; code.len() + 1];
    let mut i = 0;
    while i < code.len() {
        map[i] = out.len() as u32;
        let next_free = i + 1 < code.len() && !is_target[i + 1];
        let fused = match (code[i], code.get(i + 1).copied()) {
            // the jump skips just the return: return when the test holds
            (Op::JumpUnlessIImm(c, a, n, t), Some(Op::Ret(s))) if next_free && t as usize == i + 2 => Some(Op::RetIfIImm(c, a, n, s)),
            (Op::AddI(d, a, b), Some(Op::Ret(s))) if next_free && s == d => Some(Op::RetAddI(d, a, b)),
            // an argument computed just before a one-argument call
            (Op::AddIImm(t, a, k) | Op::SubIImm(t, a, k), Some(Op::Call { func, first, argc: 1, dst }))
                if next_free && first == t && t != a && func <= u16::MAX as u32 =>
            {
                let k = if matches!(code[i], Op::SubIImm(..)) { k.checked_neg() } else { Some(k) };
                match k.and_then(|k| i32::try_from(k).ok()) {
                    Some(k) => Some(Op::CallAddImm { func: func as u16, arg: t, a, k, dst }),
                    None => None,
                }
            }
            _ => None,
        };
        match fused {
            Some(op) => {
                // a return of a sum fails on the sum (an overflow); a call with its
                // argument, on the call (too deep, the usual failure: an overflow
                // in the argument is then shown at the call, on the same line)
                out.push(op);
                out_pos.push(if matches!(op, Op::CallAddImm { .. }) { pos[i + 1] } else { pos[i] });
                map[i + 1] = map[i];
                i += 2;
            }
            None => {
                out.push(code[i]);
                out_pos.push(pos[i]);
                i += 1;
            }
        }
    }
    map[code.len()] = out.len() as u32;
    for op in &mut out {
        if let Some(t) = target(op) {
            set_target(op, map[t as usize]);
        }
    }
    (out, out_pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs a program the way `gw` does (rewritten, on the fast path).
    fn run(src: &str) -> Result<String, crate::Error> {
        let m = crate::compile(src).expect("compiles");
        let mut out = Vec::new();
        crate::vm::run(&m, &mut std::io::empty(), &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }

    fn fails(src: &str) -> (u32, String) {
        let e = run(src).expect_err("fails");
        (e.pos.line, e.message)
    }

    #[test]
    fn fuses_and_keeps_results() {
        let src = "variables:\n    i, n as int\n    x, y as float\nx = 0.5\nn = 0\nfor(i from 1 to 100)\n    y = x * 2.0 + 1.5\n    if(i < 50 and y <= 2.6)\n        n = n + 1\n    end if\n    if(not(y > 10.0) or i == 3)\n        n = n + 2\n    end if\n    x = x + 0.01\nend loop\noutput(n)\n";
        let m = crate::compile(src).unwrap();
        let opt = module(&m);
        assert!(opt.functions[0].code.len() < m.functions[0].code.len(), "{:?}", opt.functions[0].code);
        assert!(opt.functions[0].code.iter().any(|op| matches!(op, Op::MulRImm(..) | Op::AddRImm(..))));
        // worked out by hand (and in Python)
        assert_eq!(run(src).unwrap().trim(), "206");
    }

    #[test]
    fn arrays_loops_and_calls_on_the_fast_path() {
        // the sieve: SetElemB, JumpUnlessElem, a rotated while loop
        let sieve = "variables:\n    p as bool[100]\n    i, j, c as int\nfor(i from 2 to 100)\n    p[i] = true\nend loop\np[1] = false\nfor(i from 2 to 100)\n    if(p[i])\n        j = i * i\n        while(j <= 100)\n            p[j] = false\n            j = j + i\n        end loop\n    end if\nend loop\nc = 0\nfor(i from 1 to 100)\n    if(p[i])\n        c = c + 1\n    end if\nend loop\noutput(c)\n";
        assert_eq!(run(sieve).unwrap().trim(), "25");
        let fib = "function fib(n as int) as int\n    if(n < 2)\n        return n\n    end if\n    return fib(n - 1) + fib(n - 2)\nend function\noutput(fib(20))\n";
        assert_eq!(run(fib).unwrap().trim(), "6765");
    }

    #[test]
    fn errors_on_the_fast_path_keep_their_line_and_message() {
        // integer overflow in a loop
        let (line, msg) = fails("variables:\n    i, x as int\nx = 1\nfor(i from 1 to 100)\n    x = x * 1000\nend loop\n");
        assert_eq!(line, 5, "{}", msg);
        assert!(msg.contains("exceeds the integer limits"), "{}", msg);
        // a real divided by zero
        let (line, msg) = fails("variables:\n    a, b as float\na = 1.0\nb = 0.0\na = a / b\n");
        assert_eq!((line, msg.as_str()), (5, "division by zero"));
        // an index past the end, written and tested
        let (line, msg) = fails("variables:\n    p as bool[3]\n    i as int\nfor(i from 1 to 4)\n    p[i] = true\nend loop\n");
        assert_eq!(line, 5, "{}", msg);
        assert!(msg.contains("index 4 is out of range"), "{}", msg);
        let (line, msg) = fails("variables:\n    p as bool[3]\n    i, c as int\nc = 0\nfor(i from 1 to 3)\n    if(p[i])\n        c = c + 1\n    end if\nend loop\n");
        assert_eq!(line, 6, "{}", msg);
        assert!(msg.contains("no value yet"), "{}", msg);
        // a recursion that never ends
        let (_, msg) = fails("function f(n as int) as int\n    return f(n + 1) + 1\nend function\noutput(f(1))\n");
        assert!(msg.contains("too many nested calls"), "{}", msg);
    }
}
