//! Trigram requirements: a boolean formula over trigram sets that every
//! matching file must satisfy. Derivation is conservative — whenever we are
//! unsure we return `All` (no constraint), so the index can never drop a match.

use super::segment::Segment;
use crate::fold::{case_grams, fold_char, fold_str, trigrams};
use crate::query::{Expr, Matcher};
use regex_syntax::hir::{Class, Hir, HirKind};
use serde::Serialize;
use std::fmt;

/// Intersect up to this many rarest trigrams per literal; intersecting a dozen
/// posting lists in L2 cache takes microseconds and eliminates false positives.
const MAX_GRAMS_PER_LIT: usize = 12;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EvalTrace {
    pub grams_available: usize,
    pub grams_decoded: usize,
    pub index_skipped: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Req {
    All,
    Grams(Vec<u32>),
    And(Vec<Req>),
    Or(Vec<Req>),
}

impl fmt::Display for Req {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Req::All => f.write_str("All"),
            Req::Grams(g) => write!(f, "Grams({})", g.len()),
            Req::And(v) => {
                f.write_str("AND(")?;
                for (i, r) in v.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{r}")?;
                }
                f.write_str(")")
            }
            Req::Or(v) => {
                f.write_str("OR(")?;
                for (i, r) in v.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{r}")?;
                }
                f.write_str(")")
            }
        }
    }
}

impl Req {
    pub fn from_expr(e: &Expr) -> Req {
        let r = match e {
            Expr::Match { m } => from_matcher(m),
            Expr::And { args } => Req::And(args.iter().map(Req::from_expr).collect()),
        };
        r.simplify()
    }

    pub fn is_all(&self) -> bool {
        matches!(self, Req::All)
    }

    fn simplify(self) -> Req {
        match self {
            Req::Grams(g) if g.is_empty() => Req::All,
            Req::And(v) => {
                let mut out = Vec::new();
                for r in v.into_iter().map(Req::simplify) {
                    match r {
                        Req::All => {}
                        Req::And(inner) => out.extend(inner),
                        r => out.push(r),
                    }
                }
                // Narrowest constraints first so `Grams` can short-circuit `Or`.
                out.sort_by_key(|r| match r {
                    Req::Grams(_) => 0,
                    Req::And(_) => 1,
                    Req::Or(_) => 2,
                    Req::All => 3,
                });
                match out.len() {
                    0 => Req::All,
                    1 => out.pop().unwrap(),
                    _ => Req::And(out),
                }
            }
            Req::Or(v) => {
                let mut out = Vec::new();
                for r in v.into_iter().map(Req::simplify) {
                    match r {
                        Req::All => return Req::All,
                        Req::Or(inner) => out.extend(inner),
                        r => out.push(r),
                    }
                }
                match out.len() {
                    0 => Req::All,
                    1 => out.pop().unwrap(),
                    _ => Req::Or(out),
                }
            }
            r => r,
        }
    }

    /// Candidate local doc ids in `seg` (sorted); `None` means "all docs".
    pub fn eval(&self, seg: &Segment) -> Option<Vec<u32>> {
        let mut trace = EvalTrace::default();
        self.eval_with_trace(seg, &mut trace)
    }

    pub fn eval_with_trace(&self, seg: &Segment, trace: &mut EvalTrace) -> Option<Vec<u32>> {
        match self {
            Req::All => None,
            Req::Grams(keys) => {
                let mut ranges = Vec::with_capacity(keys.len());
                for &k in keys {
                    match seg.posting_range(k) {
                        Some(r) => ranges.push((r, seg.peek_count(r))),
                        None => return Some(vec![]),
                    }
                }
                if ranges.is_empty() {
                    return None;
                }
                ranges.sort_by_key(|&(r, count)| (count, r.1));
                trace.grams_available += ranges.len();

                let total = seg.ndocs().max(1);
                if ranges.len() == 1 && ranges[0].1 * 100 > total * 85 {
                    trace.index_skipped = true;
                    return None;
                }

                ranges.truncate(MAX_GRAMS_PER_LIT);
                let mut acc = seg.decode(ranges[0].0);
                trace.grams_decoded += 1;

                for &(range, _) in &ranges[1..] {
                    if acc.is_empty() {
                        break;
                    }
                    seg.intersect_into(&mut acc, range);
                    trace.grams_decoded += 1;
                }
                Some(acc)
            }
            Req::And(v) => {
                let mut acc: Option<Vec<u32>> = None;
                for r in v {
                    if let Some(ids) = r.eval_with_trace(seg, trace) {
                        acc = Some(match acc {
                            None => ids,
                            Some(a) => intersect(&a, &ids),
                        });
                        if acc.as_ref().is_some_and(|a| a.is_empty()) {
                            break;
                        }
                    }
                }
                acc
            }
            Req::Or(v) => {
                let mut acc = Vec::new();
                for r in v {
                    acc = union(&acc, &r.eval_with_trace(seg, trace)?);
                }
                Some(acc)
            }
        }
    }
}

fn intersect(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len().min(b.len()));
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                out.push(a[i]);
                i += 1;
                j += 1;
            }
        }
    }
    out
}

fn union(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        if j >= b.len() || (i < a.len() && a[i] < b[j]) {
            out.push(a[i]);
            i += 1;
        } else if i >= a.len() || b[j] < a[i] {
            out.push(b[j]);
            j += 1;
        } else {
            out.push(a[i]);
            i += 1;
            j += 1;
        }
    }
    out
}

fn grams_of_folded(s: &str) -> Req {
    Req::Grams(trigrams(s.as_bytes()))
}

fn from_matcher(m: &Matcher) -> Req {
    match m {
        Matcher::Lit { text } => grams_of_folded(&fold_str(text)),
        Matcher::Regex { pattern } => match regex_syntax::ParserBuilder::new()
            .multi_line(true)
            .build()
            .parse(pattern)
        {
            Ok(h) => hir_req(&h),
            Err(_) => Req::All,
        },
    }
}

fn hir_req(h: &Hir) -> Req {
    match h.kind() {
        HirKind::Concat(subs) => {
            let mut parts = Vec::new();
            // A run of fixed chars: folded for the folded keys, and the stretches
            // written in exact case (not under `(?i)`) for the exact-case keys.
            let mut run = String::new();
            let mut exact = String::new();
            let mut case = Vec::new();
            for s in subs {
                if let Some(chars) = as_chars(s) {
                    run.push_str(&chars);
                    match as_exact(s) {
                        Some(e) => exact.push_str(&e),
                        None => case_grams(std::mem::take(&mut exact).as_bytes(), &mut case),
                    }
                } else {
                    if !run.is_empty() {
                        case_grams(std::mem::take(&mut exact).as_bytes(), &mut case);
                        parts.push(run_grams(&std::mem::take(&mut run), &mut case));
                    }
                    parts.push(hir_req(s));
                }
            }
            if !run.is_empty() {
                case_grams(exact.as_bytes(), &mut case);
                parts.push(run_grams(&run, &mut case));
            }
            Req::And(parts)
        }
        HirKind::Literal(_) => match as_chars(h) {
            Some(folded) => {
                let mut case = Vec::new();
                if let Some(e) = as_exact(h) {
                    case_grams(e.as_bytes(), &mut case);
                }
                run_grams(&folded, &mut case)
            }
            None => Req::All,
        },
        HirKind::Capture(c) => hir_req(&c.sub),
        HirKind::Repetition(r) if r.min >= 1 => hir_req(&r.sub),
        HirKind::Alternation(alts) => Req::Or(alts.iter().map(hir_req).collect()),
        _ => Req::All,
    }
}

/// Folded trigrams of `folded` plus the exact-case keys in `case` (taken).
fn run_grams(folded: &str, case: &mut Vec<u32>) -> Req {
    let mut keys = trigrams(folded.as_bytes());
    keys.append(case);
    keys.sort_unstable();
    keys.dedup();
    Req::Grams(keys)
}

/// If `h` matches exactly one string with its case as written (a literal, or a
/// one-char class), return it. `(?i)` turns literals into classes, so it yields None.
fn as_exact(h: &Hir) -> Option<String> {
    match h.kind() {
        HirKind::Literal(lit) => std::str::from_utf8(&lit.0).ok().map(str::to_string),
        HirKind::Class(Class::Unicode(cu)) => match cu.ranges() {
            [r] if r.start() == r.end() => Some(r.start().to_string()),
            _ => None,
        },
        HirKind::Capture(c) => as_exact(&c.sub),
        _ => None,
    }
}

/// If `h` always matches exactly one fixed string up to case folding, return
/// that string folded.
fn as_chars(h: &Hir) -> Option<String> {
    match h.kind() {
        HirKind::Literal(lit) => std::str::from_utf8(&lit.0).ok().map(fold_str),
        HirKind::Class(Class::Unicode(cu)) => {
            let mut rep: Option<char> = None;
            let mut n = 0u32;
            for r in cu.ranges() {
                n += r.end() as u32 - r.start() as u32 + 1;
                if n > 4 {
                    return None;
                }
                for c in r.start()..=r.end() {
                    let f = fold_char(c);
                    match rep {
                        None => rep = Some(f),
                        Some(x) if x == f => {}
                        Some(_) => return None,
                    }
                }
            }
            rep.map(|c| c.to_string())
        }
        HirKind::Capture(c) => as_chars(&c.sub),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rx(p: &str) -> Req {
        from_matcher(&Matcher::Regex { pattern: p.into() }).simplify()
    }

    #[test]
    fn alternation_is_or_not_dropped() {
        match rx("autophagy|mitochondria") {
            Req::Or(v) => assert_eq!(v.len(), 2),
            r => panic!("{r:?}"),
        }
        assert!(rx("a|bcd").is_all());
        assert!(rx("(foo)?bar").ne(&Req::All));
        assert!(rx("x*").is_all());
    }

    #[test]
    fn case_insensitive_regex_still_uses_grams() {
        assert_eq!(rx("(?i)hello"), Req::Grams(trigrams(b"hello")));
        // No exact-case keys under (?i), even with capitals in the pattern.
        assert_eq!(rx("(?i)HELLO"), Req::Grams(trigrams(b"hello")));
    }

    #[test]
    fn capitals_add_exact_case_keys() {
        let case = |s: &str| {
            let mut v = Vec::new();
            case_grams(s.as_bytes(), &mut v);
            v
        };
        let mut want = trigrams(b"pm_resume");
        want.extend(case("PM_RESUME"));
        want.sort_unstable();
        assert_eq!(rx("PM_RESUME"), Req::Grams(want));
        // Lowercase patterns are unchanged.
        assert_eq!(rx("spin_lock"), Req::Grams(trigrams(b"spin_lock")));
        // Only the exact stretch gets exact keys: `(?i:x)` breaks it.
        let mut want = trigrams(b"abcxdef");
        want.extend(case("ABC"));
        want.extend(case("DEF"));
        want.sort_unstable();
        want.dedup();
        assert_eq!(rx("ABC(?i:x)DEF"), Req::Grams(want));
    }
}
