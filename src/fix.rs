//! `gw fix`: rewrites a program written for the old standard library (before
//! 0.1.8) with the new names. `circle.circumference(r)` becomes
//! `geom.circle_circumference(r)`, `furlong.si(x)` becomes
//! `units.convert(x, "furlong", "metre")`, and the import lines follow. Strings
//! and comments are never touched; what cannot be rewritten is reported.

use globw::builtins::{is_builtin_module, moved_function, moved_module};
use std::collections::HashMap;

pub struct Fixed {
    pub text: String,
    pub changes: usize,
    /// (line, message), 1-based lines
    pub warnings: Vec<(usize, String)>,
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The index just past the string literal starting at `i` (a `"`), with its
/// escapes and `${ ... }` parts (which may hold strings of their own).
fn skip_string(b: &[u8], mut i: usize) -> usize {
    i += 1;
    while i < b.len() {
        match b[i] {
            b'\n' => return i,
            b'\\' => i += 2,
            b'"' => return i + 1,
            b'$' if b.get(i + 1) == Some(&b'{') => {
                i += 2;
                let mut depth = 1;
                while i < b.len() && depth > 0 {
                    match b[i] {
                        b'"' => {
                            i = skip_string(b, i);
                            continue;
                        }
                        b'{' => depth += 1,
                        b'}' => depth -= 1,
                        b'\n' => return i,
                        _ => {}
                    }
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    i
}

/// The index just past the comment or string at `i`, if one starts there.
fn skip_text(b: &[u8], i: usize) -> Option<usize> {
    match b[i] {
        b'"' => Some(skip_string(b, i)),
        b'\'' => Some(b[i..].iter().position(|&c| c == b'\n').map_or(b.len(), |p| i + p)),
        _ => None,
    }
}

/// The arguments of the call whose `(` is at `open`, as text, and the index
/// just past its `)`; None when the parentheses are not closed on the line.
fn call_args(src: &str, open: usize) -> Option<(Vec<(usize, usize)>, usize)> {
    let b = src.as_bytes();
    let (mut i, mut depth, mut start) = (open + 1, 0i32, open + 1);
    let mut args = Vec::new();
    while i < b.len() {
        if let Some(end) = skip_text(b, i) {
            if b[i] == b'\'' {
                return None; // a comment before the call closes
            }
            i = end;
            continue;
        }
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' if depth == 0 => {
                if src[start..i].trim().is_empty() && args.is_empty() {
                    return Some((args, i + 1));
                }
                args.push((start, i));
                return Some((args, i + 1));
            }
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                args.push((start, i));
                start = i + 1;
            }
            b'\n' => return None,
            _ => {}
        }
        i += 1;
    }
    None
}

/// `x` and `y` in a template like `power(x, y)` replaced by the arguments.
fn fill(template: &str, args: &[String]) -> String {
    let b = template.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if let Some(end) = skip_text(b, i) {
            out.push_str(&template[i..end]);
            i = end;
            continue;
        }
        let alone = |k: usize| (k == 0 || !is_ident(b[k - 1])) && (k + 1 >= b.len() || !is_ident(b[k + 1]));
        match b[i] {
            b'x' if alone(i) => out.push_str(args.first().map_or("x", String::as_str)),
            b'y' if alone(i) => out.push_str(args.get(1).map_or("y", String::as_str)),
            c => out.push(c as char),
        }
        i += 1;
    }
    out
}

/// How many of `x`, `y` a template uses.
fn template_arity(template: &str) -> usize {
    let probe = fill(template, &["\u{1}".to_string(), "\u{2}".to_string()]);
    if probe.contains('\u{2}') {
        2
    } else if probe.contains('\u{1}') {
        1
    } else {
        0
    }
}

/// Wraps `e` in parentheses unless it is a name, a number or a call.
fn atom(e: &str) -> String {
    let simple = e.bytes().all(|c| is_ident(c) || c == b'.') || {
        // f(...) or m.f(...) as a whole
        let open = e.find('(');
        open.is_some_and(|o| {
            e[..o].bytes().all(|c| is_ident(c) || c == b'.') && call_args(e, o).is_some_and(|(_, end)| end == e.len())
        })
    };
    if simple { e.to_string() } else { format!("({})", e) }
}

/// The two unit names of a hint `units.convert(x, "a", "b")`.
fn unit_pair(hint: &str) -> Option<(&str, &str)> {
    let rest = hint.strip_prefix("units.convert(x, \"")?;
    let (a, rest) = rest.split_once("\", \"")?;
    let b = rest.strip_suffix("\")")?;
    Some((a, b))
}

/// What the old call `module.function` becomes: a template in x and y plus the
/// module it needs, or an error message.
fn rewrite_of(module: &str, function: &str) -> Option<Result<String, String>> {
    let key = format!("{}.{}", module, function);
    if let Some(new) = moved_function(&key) {
        return Some(if new.is_empty() {
            Err(format!("{} was removed from the standard library: rewrite it by hand", key))
        } else if new.contains('(') {
            Ok(new.to_string())
        } else {
            Ok(format!("{}(\u{0})", new)) // \0 = all the arguments as written
        });
    }
    let hint = moved_module(module)?;
    if let Some((a, b)) = unit_pair(hint) {
        return Some(match function {
            "si" => Ok(format!("units.convert(x, \"{}\", \"{}\")", a, b)),
            "inv" => Ok(format!("units.convert(x, \"{}\", \"{}\")", b, a)),
            _ => Err(format!("{}: the old module {} had only si and inv", key, module)),
        });
    }
    if hint.starts_with("constants.value(") {
        return Some(match function {
            "value" => Ok(hint.to_string()),
            "si" => Ok(format!("(\u{3} * {})", hint)),
            "inv" => Ok(format!("(\u{3} / {})", hint)),
            _ => Err(format!("{}: the old module {} had no such function", key, module)),
        });
    }
    if hint.is_empty() {
        return Some(Err(format!("the module {} was removed from the standard library: rewrite {} by hand", module, key)));
    }
    if !is_builtin_module(module) {
        return Some(Err(format!("{} was not in the old standard library ({})", key, hint)));
    }
    None
}

/// The modules a rewritten call needs imported.
fn modules_in(text: &str, into: &mut Vec<String>) {
    for m in ["units", "constants"] {
        if text.contains(&format!("{}.", m)) && !into.iter().any(|x| x == m) {
            into.push(m.to_string());
        }
    }
    if let Some((m, _)) = text.split_once('(').and_then(|(head, _)| head.rsplit_once('.')) {
        let m = m.trim_start_matches('(');
        if !m.is_empty() && m.bytes().all(is_ident) && !into.iter().any(|x| x == m) {
            into.push(m.to_string());
        }
    }
}

struct State<'a> {
    qualifiers: &'a HashMap<String, String>,
    changes: usize,
    warnings: Vec<(usize, String)>,
    needed: Vec<String>,
    /// modules whose calls could not all be rewritten: their import stays
    unresolved: Vec<String>,
    /// the line where `src` starts, for warnings
    line0: usize,
}

impl State<'_> {
    /// `src` with every old call rewritten (arguments first).
    fn rewrite(&mut self, src: &str, line0: usize) -> String {
        let saved = self.line0;
        self.line0 = line0;
        let b = src.as_bytes();
        let mut out = String::with_capacity(src.len());
        let mut i = 0;
        while i < b.len() {
            if let Some(end) = skip_text(b, i) {
                out.push_str(&src[i..end]);
                i = end;
                continue;
            }
            if is_ident(b[i]) && (i == 0 || !(is_ident(b[i - 1]) || b[i - 1] == b'.')) {
                if let Some((replacement, next)) = self.call_at(src, i) {
                    out.push_str(&replacement);
                    i = next;
                    continue;
                }
                let mut j = i;
                while j < b.len() && is_ident(b[j]) {
                    j += 1;
                }
                out.push_str(&src[i..j]);
                i = j;
                continue;
            }
            let c = src[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
        self.line0 = saved;
        out
    }

    fn line_of(&self, src: &str, at: usize) -> usize {
        self.line0 + src[..at].matches('\n').count()
    }

    /// An old call `q.f(...)` starting at `i`: its new text and where it ends.
    fn call_at(&mut self, src: &str, i: usize) -> Option<(String, usize)> {
        let b = src.as_bytes();
        let mut j = i;
        while j < b.len() && is_ident(b[j]) {
            j += 1;
        }
        let q = &src[i..j];
        let module = self.qualifiers.get(q)?.clone();
        if b.get(j) != Some(&b'.') {
            return None;
        }
        let mut k = j + 1;
        while k < b.len() && is_ident(b[k]) {
            k += 1;
        }
        if k == j + 1 || (k < b.len() && b[k] == b'.') {
            return None;
        }
        let function = &src[j + 1..k];
        let mut open = k;
        while open < b.len() && b[open] == b' ' {
            open += 1;
        }
        if b.get(open) != Some(&b'(') {
            return None;
        }
        let line = self.line_of(src, i);
        let rule = rewrite_of(&module, function)?;
        let template = match rule {
            Ok(t) => t,
            Err(msg) => {
                self.warnings.push((line, msg));
                if !self.unresolved.contains(&module) {
                    self.unresolved.push(module);
                }
                return None;
            }
        };
        let Some((spans, end)) = call_args(src, open) else {
            self.warnings.push((line, format!("{}.{}: the call is not closed on its line, rewrite it by hand", q, function)));
            if !self.unresolved.contains(&module) {
                self.unresolved.push(module);
            }
            return None;
        };
        let args: Vec<String> = spans
            .iter()
            .map(|&(s, e)| {
                let a = &src[s..e];
                let inner = self.rewrite(a, self.line_of(src, s));
                inner.trim().to_string()
            })
            .collect();
        let text = if template.contains('\u{0}') {
            let all = spans.iter().zip(&args).map(|(&(s, e), a)| {
                // keep the spacing written around each argument
                let raw = &src[s..e];
                let lead = &raw[..raw.len() - raw.trim_start().len()];
                let trail = &raw[raw.trim_end().len()..];
                format!("{}{}{}", lead, a, trail)
            });
            template.replace('\u{0}', &all.collect::<Vec<_>>().join(","))
        } else if template.contains('\u{3}') {
            if args.len() != 1 {
                self.warnings.push((line, format!("{}.{} takes one value, here it gets {}", q, function, args.len())));
                return None;
            }
            template.replace('\u{3}', &atom(&args[0]))
        } else {
            let arity = template_arity(&template);
            if args.len() != arity {
                self.warnings.push((line, format!("{}.{} takes {} value(s), here it gets {}", q, function, arity, args.len())));
                return None;
            }
            // `10 / light.speed()` must stay one value: a template with an operator is wrapped
            atom(&fill(&template, &args))
        };
        modules_in(&template.replace(['\u{0}', '\u{3}'], ""), &mut self.needed);
        self.changes += 1;
        Some((text, end))
    }
}

/// One module of an import line: its name and alias.
struct Entry {
    module: String,
    alias: Option<String>,
}

/// An `import a, b as c` line (`lazy` allowed): its indent, lazy flag, entries
/// and trailing comment. None for any other line, `from` imports included.
fn parse_import(line: &str) -> Option<(String, bool, Vec<Entry>, String)> {
    let indent = &line[..line.len() - line.trim_start().len()];
    let mut rest = line.trim_start();
    let lazy = rest.starts_with("lazy ");
    if lazy {
        rest = rest[5..].trim_start();
    }
    rest = rest.strip_prefix("import ")?;
    let (code, comment) = match rest.find('\'') {
        Some(p) => (&rest[..p], &rest[p..]),
        None => (rest, ""),
    };
    let mut entries = Vec::new();
    for part in code.split(',') {
        let words: Vec<&str> = part.split_whitespace().collect();
        match words.as_slice() {
            [m] => entries.push(Entry { module: m.to_string(), alias: None }),
            [m, "as", a] => entries.push(Entry { module: m.to_string(), alias: Some(a.to_string()) }),
            _ => return None,
        }
    }
    Some((indent.to_string(), lazy, entries, comment.to_string()))
}

/// Whether an import of `module` is one `gw fix` should drop once its calls
/// are rewritten: a module of the old standard library that is not a module
/// today (and no file of the program's own has that name).
fn is_old(module: &str, own_file: &dyn Fn(&str) -> bool) -> bool {
    moved_module(module).is_some() && !is_builtin_module(module) && !own_file(module)
}

/// Rewrites `src`. `own_file(m)` says whether the program has its own module
/// file `m.gw` (next to it or in libs/), which then keeps its name.
pub fn fix_source(src: &str, own_file: &dyn Fn(&str) -> bool) -> Fixed {
    let lines: Vec<&str> = src.split('\n').collect();
    let mut qualifiers = HashMap::new();
    let mut warnings = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        if let Some((_, _, entries, _)) = parse_import(line) {
            for e in entries {
                if !own_file(&e.module) {
                    qualifiers.insert(e.alias.clone().unwrap_or_else(|| e.module.clone()), e.module.clone());
                }
            }
        } else {
            let t = line.trim_start();
            let t = t.strip_prefix("lazy ").unwrap_or(t);
            if let Some(rest) = t.strip_prefix("from ") {
                let m = rest.split_whitespace().next().unwrap_or("");
                if is_old(m, own_file) {
                    warnings.push((n + 1, format!("from {} import ...: rewrite it by hand ({})", m, moved_module(m).unwrap_or(""))));
                }
            }
        }
    }
    let mut st =
        State { qualifiers: &qualifiers, changes: 0, warnings, needed: Vec::new(), unresolved: Vec::new(), line0: 1 };
    let body = st.rewrite(src, 1);
    // the import lines: old modules out, the new ones in (once)
    let mut out: Vec<String> = body.split('\n').map(str::to_string).collect();
    let mut imported: Vec<String> = Vec::new();
    let mut first_import = None;
    let mut last_import = None;
    let mut removed: Vec<usize> = Vec::new();
    for (n, line) in out.iter_mut().enumerate() {
        let Some((indent, lazy, entries, comment)) = parse_import(line) else { continue };
        first_import.get_or_insert(n);
        last_import = Some(n);
        let before = entries.len();
        let kept: Vec<Entry> = entries
            .into_iter()
            .filter(|e| !(is_old(&e.module, own_file) && !st.unresolved.contains(&e.module)))
            .collect();
        imported.extend(kept.iter().filter(|e| e.alias.is_none()).map(|e| e.module.clone()));
        if kept.len() == before {
            continue;
        }
        st.changes += before - kept.len();
        if kept.is_empty() {
            removed.push(n);
        } else {
            let list: Vec<String> =
                kept.iter().map(|e| e.alias.as_ref().map_or(e.module.clone(), |a| format!("{} as {}", e.module, a))).collect();
            *line = format!("{}{}import {}{}{}", indent, if lazy { "lazy " } else { "" }, list.join(", "), if comment.is_empty() { "" } else { " " }, comment);
        }
    }
    let new: Vec<String> = st.needed.iter().filter(|m| !imported.contains(m)).cloned().collect();
    let new_line = (!new.is_empty()).then(|| format!("import {}", new.join(", ")));
    if let Some(l) = &new_line {
        // where the first old import was, else after the last import, else at the top
        let at = removed.first().copied().or(last_import.map(|n| n + 1)).unwrap_or(0);
        if removed.first() == Some(&at) {
            out[at] = l.clone();
            removed.remove(0);
        } else {
            out.insert(at, l.clone());
            for r in removed.iter_mut() {
                if *r >= at {
                    *r += 1;
                }
            }
        }
    }
    let _ = first_import;
    for r in removed.into_iter().rev() {
        out.remove(r);
    }
    let mut warnings = st.warnings;
    warnings.sort();
    warnings.dedup();
    Fixed { text: out.join("\n"), changes: st.changes, warnings }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fix(src: &str) -> Fixed {
        fix_source(src, &|_| false)
    }

    #[test]
    fn renames_and_imports() {
        let f = fix("import circle\nvariables:\n    r as float\nr = 2\noutput(circle.circumference(r))\n");
        assert_eq!(f.text, "import geom\nvariables:\n    r as float\nr = 2\noutput(geom.circle_circumference(r))\n");
    }

    #[test]
    fn units_constants_and_templates() {
        let f = fix("import furlong, gravitymoon, phi, pow\noutput(furlong.si(1 + 2), furlong.inv(x), 10 / gravitymoon.si(a + b), phi.value(), pow.of(2, 3))\n");
        assert_eq!(
            f.text,
            "import units, constants\noutput(units.convert(1 + 2, \"furlong\", \"metre\"), units.convert(x, \"metre\", \"furlong\"), 10 / ((a + b) * constants.value(\"gravity_moon\")), constants.value(\"golden_ratio\"), power(2, 3))\n"
        );
    }

    #[test]
    fn strings_comments_aliases_and_nesting() {
        let f = fix("import circle as c, furlong\noutput(\"circle.area(1)\") ' circle.area(2)\noutput(c.area(furlong.si(2)))\n");
        assert_eq!(f.text, "import units, geom\noutput(\"circle.area(1)\") ' circle.area(2)\noutput(geom.circle_area(units.convert(2, \"furlong\", \"metre\")))\n");
    }

    #[test]
    fn templates_with_operators_stay_one_value() {
        let f = fix("import light\noutput(10 / light.speed())\n");
        assert_eq!(f.text, "import constants\noutput(10 / (constants.value(\"speed_of_light\") / 1000))\n");
    }

    #[test]
    fn removed_functions_are_reported_and_kept() {
        let f = fix("import spongebob\noutput(spongebob.mock(\"a\"))\n");
        assert_eq!(f.text, "import spongebob\noutput(spongebob.mock(\"a\"))\n");
        assert_eq!(f.warnings.len(), 1);
        assert_eq!(f.warnings[0].0, 2);
    }

    #[test]
    fn own_modules_and_current_modules_are_left_alone() {
        let f = fix_source("import circle, stats\noutput(circle.area(1), stats.mean(v))\n", &|m| m == "circle");
        assert_eq!(f.changes, 0);
        let f = fix("import db\noutput(db.gain_to_db(2.0), db.open(\"x\"))\n");
        assert_eq!(f.text, "import db\nimport music\noutput(music.gain_to_db(2.0), db.open(\"x\"))\n");
    }
}
