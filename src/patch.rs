//! `lancet patch`: apply a unified diff (`git diff` / `diff -u` output) with the
//! same guarantees as `lancet edit`.
//!
//! Every hunk's context and removed lines must match the file exactly — at the
//! stated line, or at the nearest offset where they match uniquely (like `patch`,
//! but never fuzzy). All files are verified before anything is written; writes are
//! locked compare-and-swaps against the content that was verified, and if one of
//! them loses a race the files already written are restored.

use crate::change::{mode_of, FileChange};
use crate::edit::{self, Edit};
use crate::output::{ErrorInfo, Status};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Hunk {
    old_start: usize,
    /// Lines the file must contain (context and removals), without line endings.
    old: Vec<String>,
    /// Lines that replace them (context and additions).
    new: Vec<String>,
    /// `\ No newline at end of file` after the old / new side.
    old_no_eol: bool,
    new_no_eol: bool,
    /// Codex `apply_patch` hunks carry no line numbers: found by their text alone,
    /// after the `@@ anchor` line if one is given, and at the end with `*** End of File`.
    floating: bool,
    anchor: Option<String>,
    at_eof: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FilePatch {
    /// `None` for `/dev/null` (file created / deleted).
    old_path: Option<String>,
    new_path: Option<String>,
    hunks: Vec<Hunk>,
    /// Git `new mode` / `new file mode` (unix permission bits).
    new_mode: Option<u32>,
    /// Codex `*** Delete File:` names the file without its content.
    delete_any: bool,
}

/// What a `diff --git` block says before (or instead of) its `---`/`+++` lines.
#[derive(Default)]
struct GitHeader {
    old_path: Option<String>,
    new_path: Option<String>,
    rename_from: Option<String>,
    rename_to: Option<String>,
    new_mode: Option<u32>,
    created: bool,
    deleted: bool,
}

/// `diff --git a/x b/y` → (x, y), honouring `strip`. Paths with spaces are split at
/// ` b/` when present, which is what git writes for the default prefixes.
fn git_paths(rest: &str, strip: usize) -> (Option<String>, Option<String>) {
    let (a, b) = match rest.find(" b/") {
        Some(i) if rest.starts_with("a/") => (&rest[..i], &rest[i + 1..]),
        _ => match rest.split_once(' ') {
            Some(ab) => ab,
            None => return (None, None),
        },
    };
    (strip_prefix(a, strip), strip_prefix(b, strip))
}

fn strip_prefix(p: &str, strip: usize) -> Option<String> {
    let p = p.split('\t').next().unwrap_or(p).trim_end();
    if p == "/dev/null" {
        return None;
    }
    let mut rest = p;
    for _ in 0..strip {
        match rest.find('/') {
            Some(i) => rest = &rest[i + 1..],
            None => break,
        }
    }
    Some(rest.to_string())
}

fn parse_range(s: &str) -> Option<(usize, usize)> {
    let mut it = s.splitn(2, ',');
    let start = it.next()?.parse().ok()?;
    let len = match it.next() {
        Some(l) => l.parse().ok()?,
        None => 1,
    };
    Some((start, len))
}

/// Parse a unified diff. `strip` is `patch -p`: 1 removes `a/` / `b/`.
fn parse(diff: &str, strip: usize) -> Result<Vec<FilePatch>, String> {
    if diff.trim_start().starts_with("*** Begin Patch") {
        return parse_codex(diff);
    }
    let lines: Vec<&str> = diff.lines().collect();
    let mut files = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let mut git = None;
        if let Some(rest) = lines[i].strip_prefix("diff --git ") {
            let (a, b) = git_paths(rest, strip);
            let mut h = GitHeader {
                old_path: a,
                new_path: b,
                ..Default::default()
            };
            i += 1;
            while i < lines.len()
                && !lines[i].starts_with("diff --git ")
                && !lines[i].starts_with("--- ")
            {
                let l = lines[i];
                let mode = |m: &str| u32::from_str_radix(m.trim(), 8).ok();
                if let Some(x) = l.strip_prefix("rename from ") {
                    h.rename_from = Some(x.to_string());
                } else if let Some(x) = l.strip_prefix("rename to ") {
                    h.rename_to = Some(x.to_string());
                } else if let Some(m) = l.strip_prefix("new file mode ") {
                    (h.created, h.new_mode) = (true, mode(m));
                } else if l.starts_with("deleted file mode ") {
                    h.deleted = true;
                } else if let Some(m) = l.strip_prefix("new mode ") {
                    h.new_mode = mode(m);
                } else if l.starts_with("copy from ") || l.starts_with("copy to ") {
                    return Err(format!("line {}: copies are not supported", i + 1));
                } else if l.starts_with("Binary files ") || l == "GIT binary patch" {
                    return Err(format!(
                        "line {}: binary changes are not supported ({})",
                        i + 1,
                        h.new_path.as_deref().unwrap_or("?")
                    ));
                }
                i += 1;
            }
            if h.rename_from.is_some() {
                h.old_path = h.rename_from.clone();
                h.new_path = h.rename_to.clone();
            }
            if h.created {
                h.old_path = None;
            }
            if h.deleted {
                h.new_path = None;
            }
            if !lines.get(i).is_some_and(|l| l.starts_with("--- ")) {
                // A change with no text hunks: rename, mode change, empty file.
                if h.old_path.is_none() && h.new_path.is_none() {
                    return Err("`diff --git` header names no file".into());
                }
                let fp = FilePatch {
                    old_path: h.old_path,
                    new_path: h.new_path,
                    hunks: Vec::new(),
                    new_mode: h.new_mode,
                    delete_any: false,
                };
                if fp.old_path == fp.new_path && fp.new_mode.is_none() {
                    return Err(format!(
                        "{}: `diff --git` block with no change lancet can apply",
                        fp.new_path.as_deref().unwrap_or("?")
                    ));
                }
                files.push(fp);
                continue;
            }
            git = Some(h);
        }
        let Some(old) = lines[i].strip_prefix("--- ") else {
            i += 1; // text before the first file, `index` lines…
            continue;
        };
        let new = lines
            .get(i + 1)
            .and_then(|l| l.strip_prefix("+++ "))
            .ok_or_else(|| format!("line {}: `---` without `+++`", i + 1))?;
        let mut fp = FilePatch {
            old_path: strip_prefix(old, strip),
            new_path: strip_prefix(new, strip),
            hunks: Vec::new(),
            new_mode: git.as_ref().and_then(|g| g.new_mode),
            delete_any: false,
        };
        i += 2;
        while i < lines.len() && lines[i].starts_with("@@ ") {
            let header = lines[i];
            let inner = header
                .strip_prefix("@@ -")
                .and_then(|h| h.split(" @@").next())
                .ok_or_else(|| format!("line {}: bad hunk header `{header}`", i + 1))?;
            let (o, n) = inner
                .split_once(" +")
                .ok_or_else(|| format!("line {}: bad hunk header `{header}`", i + 1))?;
            let (old_start, old_len) =
                parse_range(o).ok_or_else(|| format!("line {}: bad range `{o}`", i + 1))?;
            let (_, new_len) =
                parse_range(n).ok_or_else(|| format!("line {}: bad range `{n}`", i + 1))?;
            let mut h = Hunk {
                old_start,
                old: Vec::new(),
                new: Vec::new(),
                old_no_eol: false,
                new_no_eol: false,
                floating: false,
                anchor: None,
                at_eof: false,
            };
            i += 1;
            let mut last = ' ';
            while i < lines.len() && (h.old.len() < old_len || h.new.len() < new_len) {
                let l = lines[i];
                let (tag, body) = match l.chars().next() {
                    Some(c @ (' ' | '-' | '+')) => (c, &l[1..]),
                    None => (' ', ""), // an empty context line whose space was stripped
                    Some('\\') => {
                        match last {
                            '-' => h.old_no_eol = true,
                            '+' => h.new_no_eol = true,
                            _ => (h.old_no_eol, h.new_no_eol) = (true, true),
                        }
                        i += 1;
                        continue;
                    }
                    Some(_) => {
                        return Err(format!("line {}: unexpected `{l}` inside a hunk", i + 1))
                    }
                };
                if tag != '+' {
                    h.old.push(body.to_string());
                }
                if tag != '-' {
                    h.new.push(body.to_string());
                }
                last = tag;
                i += 1;
            }
            if h.old.len() != old_len || h.new.len() != new_len {
                return Err(format!(
                    "hunk `{header}`: line counts do not match its header"
                ));
            }
            if lines.get(i).is_some_and(|l| l.starts_with('\\')) {
                match last {
                    '-' => h.old_no_eol = true,
                    '+' => h.new_no_eol = true,
                    _ => (h.old_no_eol, h.new_no_eol) = (true, true),
                }
                i += 1;
            }
            fp.hunks.push(h);
        }
        if fp.hunks.is_empty() && fp.old_path == fp.new_path && fp.new_mode.is_none() {
            return Err(format!(
                "{}: `---`/`+++` with no hunks",
                fp.new_path.as_deref().unwrap_or("?")
            ));
        }
        files.push(fp);
    }
    if files.is_empty() {
        return Err("no file changes found in the patch".into());
    }
    Ok(files)
}

#[derive(Clone, Debug, Serialize)]
pub struct PatchFileResult {
    pub path: String,
    /// `modify`, `create`, `delete`, `rename` or `mode`.
    pub action: &'static str,
    /// For `rename`: the path the file had before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    pub hunks: usize,
    /// Per hunk: lines it was found away from its header's position (0 = exact).
    pub offsets: Vec<isize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rev: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rev_after: Option<String>,
    pub diff: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct PatchResponse {
    pub status: Status,
    pub mode: &'static str,
    pub applied: bool,
    pub files: Vec<PatchFileResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorInfo>,
    pub elapsed_ms: f64,
}

#[derive(Clone, Debug)]
pub struct PatchOptions {
    pub patch: String,
    /// Paths in the patch are relative to this directory.
    pub root: PathBuf,
    /// `patch -p` (default 1: strip `a/` and `b/`).
    pub strip: usize,
    pub apply: bool,
    pub allow_syntax_errors: bool,
}

impl PatchOptions {
    pub fn new(patch: impl Into<String>, root: impl Into<PathBuf>) -> Self {
        PatchOptions {
            patch: patch.into(),
            root: root.into(),
            strip: 1,
            apply: false,
            allow_syntax_errors: false,
        }
    }
}

/// A verified change, ready to write.
struct Planned {
    /// Shown to the caller; `None` for the removal half of a rename.
    result: Option<PatchFileResult>,
    change: FileChange,
}

pub fn apply_patch(o: &PatchOptions) -> PatchResponse {
    let t0 = Instant::now();
    let mut r = PatchResponse {
        status: Status::Complete,
        mode: if o.apply { "applied" } else { "dry-run" },
        applied: false,
        files: Vec::new(),
        error: None,
        elapsed_ms: 0.0,
    };
    let fail = |mut r: PatchResponse, status: Status, msg: String| {
        r.status = status;
        r.error = Some(ErrorInfo {
            message: msg,
            pos: None,
        });
        r.elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        r
    };
    let files = match parse(&o.patch, o.strip) {
        Ok(f) => f,
        Err(e) => return fail(r, Status::InvalidQuery, format!("invalid patch: {e}")),
    };

    // 1. Verify every file before touching any.
    let mut plans = Vec::with_capacity(files.len());
    for fp in &files {
        match plan_file(o, fp) {
            Ok(p) => plans.extend(p),
            Err((status, msg)) => return fail(r, status, msg),
        }
    }
    // Two changes to one path (or a rename onto a path the patch also touches) would
    // verify against stale content; refuse rather than guess an order.
    let mut seen = std::collections::HashSet::new();
    if let Some(p) = plans.iter().find(|p| !seen.insert(p.change.rel.clone())) {
        return fail(
            r,
            Status::InvalidQuery,
            format!("invalid patch: {} is changed more than once", p.change.rel),
        );
    }
    r.files = plans.iter().filter_map(|p| p.result.clone()).collect();
    if !o.apply {
        r.elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        return r;
    }

    // 2. Write all or nothing.
    let set: Vec<FileChange> = plans.into_iter().map(|p| p.change).collect();
    if let Err(e) = crate::change::commit(&set) {
        return fail(r, e.status, e.message);
    }
    r.applied = true;
    r.elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    r
}

fn plan_file(o: &PatchOptions, fp: &FilePatch) -> Result<Vec<Planned>, (Status, String)> {
    let invalid = |m: String| (Status::InvalidQuery, m);
    let check = |rel: &String| -> Result<PathBuf, (Status, String)> {
        if Path::new(rel).is_absolute() || rel.split('/').any(|c| c == "..") {
            return Err(invalid(format!("{rel}: paths must stay inside the root")));
        }
        let path = o.root.join(rel);
        if crate::adapters::is_adapted_path(&path, false) {
            return Err((
                Status::Unsupported,
                format!("{rel}: documents and archives are read-only"),
            ));
        }
        Ok(path)
    };
    let new_target = fp.new_path.as_ref().map(&check).transpose()?;
    let old_target = fp.old_path.as_ref().map(&check).transpose()?;
    // Git spells a regular file's mode in full (100755); keep the permission bits.
    let want_mode = fp.new_mode.map(|m| m & 0o7777);

    let Some(path) = old_target else {
        // Creation: the patch is the whole file (an empty file has no hunk).
        let (rel, path) = (fp.new_path.clone().unwrap(), new_target.unwrap());
        if path.exists() {
            return Err((Status::Conflict, format!("{rel}: already exists")));
        }
        if fp.hunks.len() > 1 {
            return Err(invalid(format!("{rel}: a new file must be one hunk")));
        }
        let new = fp.hunks.first().map_or(String::new(), |h| {
            let mut new = h.new.join("\n");
            if !h.new.is_empty() && !h.new_no_eol {
                new.push('\n');
            }
            new
        });
        return Ok(vec![Planned {
            result: Some(PatchFileResult {
                path: rel.clone(),
                action: "create",
                from: None,
                hunks: fp.hunks.len(),
                offsets: vec![0; fp.hunks.len()],
                rev: None,
                rev_after: Some(edit::rev(new.as_bytes())),
                diff: edit::unified_diff(&rel, "", &new),
            }),
            change: FileChange {
                path,
                rel,
                old: None,
                new: Some(new),
                mode: want_mode,
                old_mode: None,
            },
        }]);
    };
    let rel = fp.old_path.clone().unwrap();

    let crate::change::Text { src, rev } =
        crate::change::load(&path).map_err(|e| (e.status, format!("{rel}: {}", e.message)))?;
    let old_mode = mode_of(&path);
    let lines: Vec<&str> = src.lines().collect();
    let starts = crate::change::line_starts(&src);
    let eol = crate::change::eol(&src);
    let strip_cr = |l: &str| l.strip_suffix('\r').unwrap_or(l).to_string();
    let file_lines: Vec<String> = lines.iter().map(|l| strip_cr(l)).collect();

    let Some(new_path) = new_target else {
        // Deletion: the old side must be the whole file (an empty file has no hunk).
        let whole = match fp.hunks.as_slice() {
            [] => src.is_empty() || fp.delete_any,
            [h] => h.old == file_lines,
            _ => false,
        };
        if !whole {
            return Err((
                Status::Conflict,
                format!("{rel}: file differs from the patch; not deleted"),
            ));
        }
        return Ok(vec![Planned {
            result: Some(PatchFileResult {
                path: rel.clone(),
                action: "delete",
                from: None,
                hunks: fp.hunks.len(),
                offsets: vec![0; fp.hunks.len()],
                rev: Some(rev),
                rev_after: None,
                diff: edit::unified_diff(&rel, &src, ""),
            }),
            change: FileChange {
                path,
                rel,
                old: Some(src),
                new: None,
                mode: None,
                old_mode,
            },
        }]);
    };
    let new_rel = fp.new_path.clone().unwrap();

    let mut edits = Vec::with_capacity(fp.hunks.len());
    let mut offsets = Vec::with_capacity(fp.hunks.len());
    let mut min_line = 0usize; // hunks apply in order and may not overlap
    for (n, h) in fp.hunks.iter().enumerate() {
        let want = h.old_start.saturating_sub(1);
        let found = if h.floating {
            locate_floating(&file_lines, h, min_line)
        } else {
            locate(&file_lines, &h.old, want, min_line)
        };
        if h.floating {
            match found {
                Located::At(_) => {}
                Located::Missing => {
                    let hint = mismatch_hint(&file_lines, h, want, min_line);
                    return Err((
                        Status::Conflict,
                        format!(
                            "{rel}: chunk {} does not match the file{}; nothing applied{hint}",
                            n + 1,
                            h.anchor.as_ref().map(|a| format!(" after `@@ {a}`")).unwrap_or_default()
                        ),
                    ))
                }
                Located::Ambiguous(a, b) => {
                    return Err((
                        Status::Conflict,
                        format!(
                            "{rel}: chunk {} matches at lines {} and {}; nothing applied (add context lines or an `@@` anchor so it matches once)",
                            n + 1,
                            a + 1,
                            b + 1
                        ),
                    ))
                }
            }
        }
        let at = match found {
            Located::At(at) => at,
            Located::Missing => {
                let hint = mismatch_hint(&file_lines, h, want, min_line);
                return Err((
                    Status::Conflict,
                    format!(
                        "{rel}: hunk {} (@@ -{} @@) does not match the file; nothing applied{hint}",
                        n + 1,
                        h.old_start
                    ),
                ))
            }
            Located::Ambiguous(a, b) => {
                return Err((
                    Status::Conflict,
                    format!(
                        "{rel}: hunk {} (@@ -{} @@) matches equally well at lines {} and {}; nothing applied (regenerate the diff against the current file)",
                        n + 1,
                        h.old_start,
                        a + 1,
                        b + 1
                    ),
                ))
            }
        };
        // Codex chunks have no line number to be off from.
        offsets.push(if h.floating {
            0
        } else {
            at as isize - want as isize
        });
        min_line = at + h.old.len();
        let s = starts.get(at).copied().unwrap_or(src.len());
        let e = starts.get(at + h.old.len()).copied().unwrap_or(src.len());
        let mut rep: String = h.new.iter().map(|l| format!("{l}{eol}")).collect();
        // At the end of the file: the new side's "\ No newline" wins; a marker on the
        // old side only means the patch adds the newline; otherwise keep the file's.
        if !h.new.is_empty() && e == src.len() {
            let keep_eol = if h.new_no_eol {
                false
            } else if h.old_no_eol {
                true
            } else {
                src.ends_with('\n')
            };
            if !keep_eol {
                rep.truncate(rep.len() - eol.len());
            }
        }
        edits.push(Edit {
            start: s,
            end: e,
            replacement: rep,
        });
    }
    let new = edit::plan(&src, &edits).new_src;
    if !o.allow_syntax_errors && !edits.is_empty() {
        if let Some((b0, b1)) = crate::change::added_syntax_errors(&path, &src, &new_path, &new) {
            return Err(invalid(format!(
                "{new_rel}: patch would add {} syntax error(s) ({b0} -> {b1}); nothing applied (pass --allow-syntax-errors to write anyway)",
                b1 - b0
            )));
        }
    }
    let mode_note = match (old_mode, want_mode) {
        (Some(a), Some(b)) if a != b => format!("mode {a:o} -> {b:o} {new_rel}\n"),
        _ => String::new(),
    };

    if new_rel == rel {
        let action = if edits.is_empty() { "mode" } else { "modify" };
        return Ok(vec![Planned {
            result: Some(PatchFileResult {
                path: rel.clone(),
                action,
                from: None,
                hunks: fp.hunks.len(),
                offsets,
                rev: Some(rev),
                rev_after: Some(edit::rev(new.as_bytes())),
                diff: mode_note + &edit::unified_diff(&rel, &src, &new),
            }),
            change: FileChange {
                path,
                rel,
                old: Some(src),
                new: Some(new),
                mode: want_mode,
                old_mode,
            },
        }]);
    }

    // Rename: create the new path (create_new, so an existing file is never
    // overwritten), then remove the old one if it is still what we verified.
    if new_path.exists() {
        return Err((
            Status::Conflict,
            format!("{rel} -> {new_rel}: {new_rel} already exists"),
        ));
    }
    let diff = format!("rename {rel} -> {new_rel}\n{mode_note}")
        + &edit::unified_diff(&new_rel, &src, &new);
    Ok(vec![
        Planned {
            result: Some(PatchFileResult {
                path: new_rel.clone(),
                action: "rename",
                from: Some(rel.clone()),
                hunks: fp.hunks.len(),
                offsets,
                rev: Some(rev.clone()),
                rev_after: Some(edit::rev(new.as_bytes())),
                diff,
            }),
            change: FileChange {
                path: new_path,
                rel: new_rel,
                old: None,
                new: Some(new),
                mode: want_mode.or(old_mode),
                old_mode: None,
            },
        },
        Planned {
            result: None,
            change: FileChange {
                path,
                rel,
                old: Some(src),
                new: None,
                mode: None,
                old_mode,
            },
        },
    ])
}

#[derive(Debug, PartialEq, Eq)]
enum Located {
    At(usize),
    Missing,
    /// Two matches at the same distance from the stated line: refuse, don't guess.
    Ambiguous(usize, usize),
}

/// Where `old` occurs in `file` at or after `min`: the stated position if it
/// matches, else the nearest match — unless the nearest distance has two.
fn locate(file: &[String], old: &[String], want: usize, min: usize) -> Located {
    let fits =
        |at: usize| at >= min && at + old.len() <= file.len() && file[at..at + old.len()] == *old;
    if old.is_empty() {
        // Pure insertion: trust the header position.
        let at = want.max(min);
        return if at <= file.len() {
            Located::At(at)
        } else {
            Located::Missing
        };
    }
    if fits(want) {
        return Located::At(want);
    }
    for d in 1..=file.len() {
        let before = want.checked_sub(d).filter(|&a| fits(a));
        let after = Some(want + d).filter(|&a| fits(a));
        match (before, after) {
            (Some(a), Some(b)) => return Located::Ambiguous(a, b),
            (Some(a), None) | (None, Some(a)) => return Located::At(a),
            (None, None) => {}
        }
    }
    Located::Missing
}

/// Where a Codex chunk applies: the only place at or after `min` (and after its
/// anchor line) where its old lines occur — never the first of several, and never
/// a whitespace-fuzzy match. A chunk with no old lines appends to the file.
fn locate_floating(file: &[String], h: &Hunk, min: usize) -> Located {
    let mut from = min;
    if let Some(a) = &h.anchor {
        match (from..file.len()).find(|&i| file[i].trim() == a.trim()) {
            Some(i) => from = i + 1,
            None => return Located::Missing,
        }
    }
    if h.old.is_empty() {
        return Located::At(file.len());
    }
    let n = h.old.len();
    let mut hits = (from..=file.len().saturating_sub(n))
        .filter(|&p| p + n <= file.len() && file[p..p + n] == *h.old)
        .filter(|&p| !h.at_eof || p + n == file.len());
    match (hits.next(), hits.next()) {
        (Some(p), None) => Located::At(p),
        (Some(a), Some(b)) => Located::Ambiguous(a, b),
        (None, _) => Located::Missing,
    }
}

/// Pinpoint why a hunk or Codex chunk failed to match `file`: missing anchor,
/// or the nearest candidate line and the first line inside the hunk that differs.
fn mismatch_hint(file: &[String], h: &Hunk, want: usize, min: usize) -> String {
    let mut from = min;
    if h.floating {
        if let Some(a) = &h.anchor {
            match (from..file.len()).find(|&i| file[i].trim() == a.trim()) {
                Some(i) => from = i + 1,
                None => {
                    return if min > 0 {
                        format!(" (anchor `{}` not found after line {min})", clip(a, 60))
                    } else {
                        format!(" (anchor `{}` not found in file)", clip(a, 60))
                    };
                }
            }
        }
    }
    if h.old.is_empty() || file.is_empty() || from >= file.len() {
        return String::new();
    }
    let (lead_idx, lead_trim) = h
        .old
        .iter()
        .enumerate()
        .find(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| (i, l.trim()))
        .unwrap_or((0, h.old[0].trim()));

    let mut best: Option<(usize, usize)> = None; // (score, start_line)
    for i in from..file.len() {
        if file[i].trim() != lead_trim {
            continue;
        }
        let Some(at) = i.checked_sub(lead_idx) else {
            continue;
        };
        if at < from {
            continue;
        }
        let mut score = 0usize;
        for (k, expected) in h.old.iter().enumerate() {
            let Some(actual) = file.get(at + k) else {
                break;
            };
            if actual == expected {
                score += 2;
            } else if actual.trim() == expected.trim() {
                score += 1;
            }
        }
        let better = match best {
            None => true,
            Some((bs, bat)) => {
                score > bs || (score == bs && !h.floating && at.abs_diff(want) < bat.abs_diff(want))
            }
        };
        if better {
            best = Some((score, at));
        }
    }

    let best_at = best
        .map(|(_, at)| at)
        .or((!h.floating && want >= from && want < file.len()).then_some(want));
    let Some(at) = best_at else {
        return String::new();
    };
    for (k, expected) in h.old.iter().enumerate() {
        match file.get(at + k) {
            Some(actual) if actual == expected => {}
            Some(actual) => {
                return format!(
                    " (nearest match at line {}: hunk line {} expected `{}` but file line {} has `{}`)",
                    at + 1,
                    k + 1,
                    clip(expected, 60),
                    at + k + 1,
                    clip(actual, 60),
                );
            }
            None => {
                return format!(
                    " (nearest match at line {}: hunk extends past end of file at line {})",
                    at + 1,
                    file.len(),
                );
            }
        }
    }
    if h.floating && h.at_eof && at + h.old.len() != file.len() {
        return format!(
            " (matched at line {} but `*** End of File` requires it to end at line {})",
            at + 1,
            file.len(),
        );
    }
    String::new()
}

fn clip(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i >= max_chars {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

/// Codex's `apply_patch` envelope:
/// `*** Begin Patch` / `*** Add File: P` (`+` lines) / `*** Delete File: P` /
/// `*** Update File: P` [`*** Move to: Q`] with `@@ [anchor]` chunks of ` `/`-`/`+`
/// lines [`*** End of File`] / `*** End Patch`. Paths are used as written.
fn parse_codex(text: &str) -> Result<Vec<FilePatch>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut i = lines
        .iter()
        .position(|l| l.trim() == "*** Begin Patch")
        .ok_or("missing `*** Begin Patch`")?
        + 1;
    let mut files = Vec::new();
    let new_hunk = |anchor: Option<String>| Hunk {
        old_start: 0,
        old: Vec::new(),
        new: Vec::new(),
        old_no_eol: false,
        new_no_eol: false,
        floating: true,
        anchor,
        at_eof: false,
    };
    loop {
        let Some(&line) = lines.get(i) else {
            return Err("missing `*** End Patch`".into());
        };
        let l = line.trim_end();
        if l == "*** End Patch" {
            break;
        }
        if let Some(p) = l.strip_prefix("*** Add File: ") {
            let mut h = new_hunk(None);
            i += 1;
            while let Some(body) = lines.get(i).and_then(|x| x.strip_prefix('+')) {
                h.new.push(body.to_string());
                i += 1;
            }
            files.push(FilePatch {
                old_path: None,
                new_path: Some(p.trim().to_string()),
                hunks: vec![h],
                new_mode: None,
                delete_any: false,
            });
        } else if let Some(p) = l.strip_prefix("*** Delete File: ") {
            files.push(FilePatch {
                old_path: Some(p.trim().to_string()),
                new_path: None,
                hunks: Vec::new(),
                new_mode: None,
                delete_any: true,
            });
            i += 1;
        } else if let Some(p) = l.strip_prefix("*** Update File: ") {
            let old = p.trim().to_string();
            i += 1;
            let mut new_path = old.clone();
            if let Some(q) = lines
                .get(i)
                .and_then(|x| x.trim_end().strip_prefix("*** Move to: "))
            {
                new_path = q.trim().to_string();
                i += 1;
            }
            let mut hunks: Vec<Hunk> = Vec::new();
            let mut cur: Option<Hunk> = None;
            while let Some(&raw) = lines.get(i) {
                let t = raw.trim_end();
                if t == "*** End of File" {
                    if let Some(h) = cur.as_mut() {
                        h.at_eof = true;
                    }
                    i += 1;
                    continue;
                }
                if t.starts_with("*** ") {
                    break;
                }
                if let Some(rest) = t.strip_prefix("@@") {
                    hunks.extend(
                        cur.take()
                            .filter(|h| !h.old.is_empty() || !h.new.is_empty()),
                    );
                    let a = rest.trim();
                    cur = Some(new_hunk((!a.is_empty()).then(|| a.to_string())));
                    i += 1;
                    continue;
                }
                let h = cur.get_or_insert_with(|| new_hunk(None));
                match raw.chars().next() {
                    Some('+') => h.new.push(raw[1..].to_string()),
                    Some('-') => h.old.push(raw[1..].to_string()),
                    Some(' ') => {
                        h.old.push(raw[1..].to_string());
                        h.new.push(raw[1..].to_string());
                    }
                    None => {
                        h.old.push(String::new());
                        h.new.push(String::new());
                    }
                    Some(_) => {
                        return Err(format!(
                            "line {}: unexpected `{raw}` in an update chunk",
                            i + 1
                        ))
                    }
                }
                i += 1;
            }
            hunks.extend(
                cur.take()
                    .filter(|h| !h.old.is_empty() || !h.new.is_empty()),
            );
            if hunks.is_empty() && new_path == old {
                return Err(format!("{old}: `*** Update File` with no changes"));
            }
            files.push(FilePatch {
                old_path: Some(old),
                new_path: Some(new_path),
                hunks,
                new_mode: None,
                delete_any: false,
            });
        } else if l.is_empty() {
            i += 1;
        } else {
            return Err(format!(
                "line {}: expected a `*** Add/Update/Delete File:` header, found `{l}`",
                i + 1
            ));
        }
    }
    if files.is_empty() {
        return Err("no file changes found in the patch".into());
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_git_diff_with_no_newline_markers() {
        let d = "diff --git a/x.rs b/x.rs\nindex 1..2 100644\n--- a/x.rs\n+++ b/x.rs\n@@ -1,2 +1,2 @@\n a\n-b\n\\ No newline at end of file\n+c\n\\ No newline at end of file\n";
        let f = parse(d, 1).unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].new_path.as_deref(), Some("x.rs"));
        let h = &f[0].hunks[0];
        assert_eq!(
            (h.old.clone(), h.new.clone()),
            (vec!["a".into(), "b".into()], vec!["a".into(), "c".into()])
        );
        assert!(h.old_no_eol && h.new_no_eol);
    }

    #[test]
    fn locate_prefers_stated_line_then_nearest() {
        let f: Vec<String> = ["x", "a", "b", "y", "a", "b"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let old: Vec<String> = vec!["a".into(), "b".into()];
        assert_eq!(locate(&f, &old, 4, 0), Located::At(4));
        assert_eq!(locate(&f, &old, 3, 0), Located::At(4)); // distance 1 after beats 2 before
        assert_eq!(locate(&f, &old, 3, 5), Located::Missing);
        // Equidistant copies: refuse instead of picking one.
        let g: Vec<String> = ["a", "b", "x", "x", "a", "b"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(locate(&g, &old, 2, 0), Located::Ambiguous(0, 4));
    }

    #[test]
    fn mismatch_hint_pinpoints_diverging_line_and_missing_anchor() {
        let file: Vec<String> = ["fn main() {", "    let a = 1;", "    let b = 2;", "}"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let h = Hunk {
            old_start: 1,
            old: vec![
                "fn main() {".into(),
                "    let a = 1;".into(),
                "    let b = 999;".into(),
            ],
            new: vec![],
            old_no_eol: false,
            new_no_eol: false,
            floating: false,
            anchor: None,
            at_eof: false,
        };
        let hint = mismatch_hint(&file, &h, 0, 0);
        assert!(
            hint.contains("nearest match at line 1")
                && hint.contains("hunk line 3 expected `    let b = 999;`")
                && hint.contains("file line 3 has `    let b = 2;`"),
            "got: {hint}"
        );

        let h_anchor = Hunk {
            floating: true,
            anchor: Some("fn nonexistent()".into()),
            ..h
        };
        let ahint = mismatch_hint(&file, &h_anchor, 0, 0);
        assert!(
            ahint.contains("anchor `fn nonexistent()` not found in file"),
            "got: {ahint}"
        );
    }
}
