//! `lancet rg`: ripgrep's command line, semantics and output on lancet's engine.
//!
//! Same regex engine (Rust `regex`), same ignore rules (`ignore` crate, including
//! `.rgignore`), same `-g`/`-t` machinery, same exit codes. On top of that: the
//! index narrows candidate files (always fresh, as in auto mode), documents and
//! archives are searched through lancet's extractors, and output is sorted by path
//! so it is deterministic.

use crate::content;
use crate::index::Req;
use crate::query::{Expr, Matcher};
use crate::scope::IndexMode;
use crate::walk::{FileFilter, WalkOpts};
use rayon::prelude::*;
use regex::bytes::{Captures, Regex, RegexBuilder};
use serde_json::json;
use std::borrow::Cow;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Sensitive,
    Insensitive,
    /// Insensitive unless a pattern contains an uppercase letter (`-S`).
    Smart,
}

#[derive(Clone, Debug)]
pub struct RgOptions {
    pub patterns: Vec<String>,
    /// Paths to search; empty means the current directory.
    pub paths: Vec<PathBuf>,
    pub fixed_strings: bool,
    pub case: Case,
    pub word: bool,
    pub line_regexp: bool,
    pub invert: bool,
    pub multiline: bool,
    pub multiline_dotall: bool,
    pub only_matching: bool,
    pub count: bool,
    pub count_matches: bool,
    pub files_with_matches: bool,
    pub files_without_match: bool,
    pub quiet: bool,
    pub max_count: Option<u64>,
    pub before: usize,
    pub after: usize,
    pub line_number: bool,
    pub with_filename: Option<bool>,
    pub column: bool,
    pub vimgrep: bool,
    pub json: bool,
    pub null: bool,
    pub color: bool,
    pub replace: Option<String>,
    /// Search binary files as text (`-a`, `-uuu`).
    pub text: bool,
    /// Search inside PDFs, Office files, HWP and archives (lancet's extractors).
    /// Off by default so output matches ripgrep, which treats them as binary.
    pub docs: bool,
    pub globs: Vec<String>,
    pub iglobs: Vec<String>,
    pub types: Vec<String>,
    pub types_not: Vec<String>,
    /// `--type-add NAME:GLOB` definitions, applied before `-t`/`-T`.
    pub type_add: Vec<String>,
    /// `--passthru`: print every line of every searched file (callers also set
    /// `before`/`after` to cover the whole file).
    pub passthru: bool,
    /// `-M`: longer lines are omitted (or cut, with `max_columns_preview`).
    pub max_columns: Option<usize>,
    pub max_columns_preview: bool,
    /// `-b`: byte offset of the line (of the match with `-o`) before the text.
    pub byte_offset: bool,
    /// `--trim`: leading whitespace removed from printed lines.
    pub trim: bool,
    /// `--heading`: the file name on its own line above that file's lines.
    pub heading: bool,
    /// Printed between context groups; `None` = `--no-context-separator`.
    pub context_separator: Option<Vec<u8>>,
    pub field_match_separator: Vec<u8>,
    pub field_context_separator: Vec<u8>,
    /// `--path-separator`: printed in place of `/` in paths.
    pub path_separator: Option<String>,
    /// `--include-zero`: `-c` also prints files with no match.
    pub include_zero: bool,
    /// `--stats`: totals after the results.
    pub stats: bool,
    /// `--sort` / `--sortr`.
    pub sort: Option<(SortBy, bool)>,
    pub glob_case_insensitive: bool,
    pub type_clear: Vec<String>,
    /// `--stop-on-nonmatch`: a file's search ends at the first non-matching line after a match.
    pub stop_on_nonmatch: bool,
    /// `--no-messages`: errors about files and paths are not printed (still exit 2).
    pub no_messages: bool,
    /// `-E`: `None`/`auto` sniffs a UTF-8/UTF-16 BOM; `none` searches raw bytes.
    pub encoding: Option<String>,
    /// `--crlf`: `$` matches before `\r\n`.
    pub crlf: bool,
    /// `--null-data`: lines end at NUL instead of `\n`.
    pub null_data: bool,
    /// `--binary`: binary files in directory searches are searched as named ones are.
    pub binary: bool,
    /// `-z`: search inside `.gz` files.
    pub search_zip: bool,
    /// `--no-unicode`: ASCII-only `\w`, `\d`, `\b` and case folding.
    pub no_unicode: bool,
    /// `--max-bytes`: search at most this many bytes of each file.
    pub max_bytes: Option<u64>,
    pub walk: WalkOpts,
    pub index: IndexMode,
    pub index_dir: Option<PathBuf>,
}

impl RgOptions {
    pub fn new(patterns: Vec<String>) -> Self {
        RgOptions {
            patterns,
            paths: Vec::new(),
            fixed_strings: false,
            case: Case::Sensitive,
            word: false,
            line_regexp: false,
            invert: false,
            multiline: false,
            multiline_dotall: false,
            only_matching: false,
            count: false,
            count_matches: false,
            files_with_matches: false,
            files_without_match: false,
            quiet: false,
            max_count: None,
            before: 0,
            after: 0,
            line_number: true,
            with_filename: None,
            column: false,
            vimgrep: false,
            json: false,
            null: false,
            color: false,
            replace: None,
            text: false,
            docs: false,
            globs: Vec::new(),
            iglobs: Vec::new(),
            types: Vec::new(),
            types_not: Vec::new(),
            type_add: Vec::new(),
            passthru: false,
            max_columns: None,
            max_columns_preview: false,
            byte_offset: false,
            trim: false,
            heading: false,
            context_separator: Some(b"--".to_vec()),
            field_match_separator: b":".to_vec(),
            field_context_separator: b"-".to_vec(),
            path_separator: None,
            include_zero: false,
            stats: false,
            sort: None,
            glob_case_insensitive: false,
            type_clear: Vec::new(),
            stop_on_nonmatch: false,
            no_messages: false,
            encoding: None,
            crlf: false,
            null_data: false,
            binary: false,
            search_zip: false,
            no_unicode: false,
            max_bytes: None,
            walk: WalkOpts::default(),
            index: IndexMode::Auto,
            index_dir: None,
        }
    }
}

/// `--sort` / `--sortr` keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortBy {
    Path,
    Modified,
    Accessed,
    Created,
    None,
}

impl SortBy {
    pub fn parse(s: &str) -> Result<SortBy, String> {
        Ok(match s {
            "path" => SortBy::Path,
            "modified" => SortBy::Modified,
            "accessed" => SortBy::Accessed,
            "created" => SortBy::Created,
            "none" => SortBy::None,
            _ => {
                return Err(format!(
                    "invalid sort key '{s}' (path, modified, accessed, created, none)"
                ))
            }
        })
    }
}

/// What ripgrep's default decoder does: a UTF-8 BOM is dropped, a UTF-16 one
/// transcodes the file; `-E LABEL` transcodes from LABEL; `-E none` keeps raw bytes.
/// Only a file that needs it is copied; the rest stay memory-mapped.
fn decode_buf<'a>(o: &RgOptions, raw: content::SliceContent<'a>) -> content::SliceContent<'a> {
    if o.encoding.as_deref() == Some("none") {
        return raw;
    }
    if let Some((enc, bom)) = encoding_rs::Encoding::for_bom(&raw) {
        if enc == encoding_rs::UTF_8 {
            return raw.strip_prefix_bytes(bom);
        }
        return content::SliceContent::from_owned(
            enc.decode_without_bom_handling(&raw[bom..])
                .0
                .into_owned()
                .into_bytes(),
        );
    }
    match o.encoding.as_deref().filter(|l| *l != "auto") {
        Some(label) => match encoding_rs::Encoding::for_label(label.as_bytes()) {
            Some(enc) if enc != encoding_rs::UTF_8 => content::SliceContent::from_owned(
                enc.decode_without_bom_handling(&raw)
                    .0
                    .into_owned()
                    .into_bytes(),
            ),
            _ => raw,
        },
        None => raw,
    }
}

/// Parse ripgrep-style `--max-filesize` (`NUM[K|M|G]` or `KB`/`KiB` etc., base 1024).
pub fn parse_filesize(s: &str) -> Result<u64, String> {
    let raw = s.trim();
    if raw.is_empty() {
        return Err("empty filesize".into());
    }
    let split = raw.find(|c: char| !c.is_ascii_digit()).unwrap_or(raw.len());
    let (num_str, suf) = raw.split_at(split);
    if num_str.is_empty() {
        return Err(format!("invalid filesize '{s}'"));
    }
    let n: u64 = num_str
        .parse()
        .map_err(|_| format!("invalid filesize '{s}'"))?;
    let mult: u64 = match suf.to_ascii_uppercase().as_str() {
        "" | "B" => 1,
        "K" | "KB" | "KIB" => 1024,
        "M" | "MB" | "MIB" => 1024 * 1024,
        "G" | "GB" | "GIB" => 1024 * 1024 * 1024,
        _ => return Err(format!("unknown filesize suffix in '{s}' (use K, M, or G)")),
    };
    n.checked_mul(mult)
        .ok_or_else(|| format!("filesize '{s}' overflows u64"))
}

/// ripgrep's smart case: does the pattern contain an uppercase *literal*? Parsed
/// like ripgrep does, so classes such as `\W`, `\S` or `\P{Greek}` don't count.
fn has_uppercase_literal(p: &str) -> bool {
    use regex_syntax::ast::{Ast, ClassSet, ClassSetItem};
    fn item(i: &ClassSetItem) -> bool {
        match i {
            ClassSetItem::Literal(l) => l.c.is_uppercase(),
            ClassSetItem::Range(r) => r.start.c.is_uppercase() || r.end.c.is_uppercase(),
            ClassSetItem::Bracketed(b) => set(&b.kind),
            ClassSetItem::Union(u) => u.items.iter().any(item),
            _ => false,
        }
    }
    fn set(s: &ClassSet) -> bool {
        match s {
            ClassSet::Item(i) => item(i),
            ClassSet::BinaryOp(op) => set(&op.lhs) || set(&op.rhs),
        }
    }
    fn ast(a: &Ast) -> bool {
        match a {
            Ast::Literal(l) => l.c.is_uppercase(),
            Ast::ClassBracketed(b) => set(&b.kind),
            Ast::Repetition(r) => ast(&r.ast),
            Ast::Group(g) => ast(&g.ast),
            Ast::Alternation(x) => x.asts.iter().any(ast),
            Ast::Concat(x) => x.asts.iter().any(ast),
            _ => false,
        }
    }
    match regex_syntax::ast::parse::Parser::new().parse(p) {
        Ok(a) => ast(&a),
        Err(_) => p.chars().any(char::is_uppercase),
    }
}

struct Engine {
    /// Line-at-a-time (or whole-buffer with `-U`) matcher.
    re: Regex,
    /// Whole-buffer prefilter: if it finds nothing, no line can match.
    buf_re: Regex,
    /// `-w`: the real match is capture group 1 (boundaries are matched around it).
    word: bool,
    /// Replacement with group numbers shifted for the `-w` wrapper group.
    replace: Option<Vec<u8>>,
    /// `--crlf`: a line's trailing `\r` is not part of what is matched.
    crlf: bool,
    /// `-U` with a pattern that can match a line break: ripgrep searches the
    /// whole file at once rather than line by line.
    whole_file: bool,
}

impl Engine {
    fn new(o: &RgOptions) -> Result<(Engine, String), String> {
        if o.patterns.is_empty() {
            return Err("no pattern given".into());
        }
        let parts: Vec<String> = o
            .patterns
            .iter()
            .map(|p| {
                if o.fixed_strings {
                    regex::escape(p)
                } else {
                    p.clone()
                }
            })
            .collect();
        let mut pat = if parts.len() == 1 {
            parts[0].clone()
        } else {
            parts
                .iter()
                .map(|p| format!("(?:{p})"))
                .collect::<Vec<_>>()
                .join("|")
        };
        // Pure ASCII word literals (`-w spin_lock`) can use `\b` directly instead of
        // the `(?:^|\W)(...)(?:$|\W)` capture wrapper: same semantics, no capture
        // group, and full literal prefiltering. Non-word boundaries (`-w '@x'`) keep
        // the wrapper so adjacent symbols match as in ripgrep.
        let simple_word = o.word
            && !o.line_regexp
            && o.patterns.iter().all(|p| {
                !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            });
        if o.line_regexp {
            pat = format!("^(?:{pat})$");
        } else if simple_word {
            pat = format!(r"\b(?:{pat})\b");
        } else if o.word {
            // ripgrep's word mode: boundaries may be non-word chars, so `-w '@x'` works.
            pat = format!(r"(?:^|\W)({pat})(?:$|\W)");
        }
        let insensitive = match o.case {
            Case::Sensitive => false,
            Case::Insensitive => true,
            Case::Smart => !o.patterns.iter().any(|p| {
                if o.fixed_strings {
                    p.chars().any(char::is_uppercase)
                } else {
                    has_uppercase_literal(p)
                }
            }),
        };
        let mut flags = String::new();
        if insensitive {
            flags.push('i');
        }
        if o.multiline {
            flags.push('m');
            if o.multiline_dotall {
                flags.push('s');
            }
        }
        let full = if flags.is_empty() {
            pat.clone()
        } else {
            format!("(?{flags}){pat}")
        };
        let build = |p: &str| {
            RegexBuilder::new(p)
                .size_limit(1 << 28)
                .crlf(o.crlf)
                .unicode(!o.no_unicode)
                .build()
                .map_err(|e| format!("regex parse error:\n{e}"))
        };
        let re = build(&full)?;
        let buf_re = if o.multiline {
            re.clone()
        } else {
            let m = if insensitive { "(?mi)" } else { "(?m)" };
            build(&format!("{m}{pat}"))?
        };
        let word = o.word && !o.line_regexp && !simple_word;
        let replace = o.replace.as_ref().map(|r| {
            if word {
                shift_group_refs(r).into_bytes()
            } else {
                r.clone().into_bytes()
            }
        });
        Ok((
            Engine {
                re,
                buf_re,
                word,
                replace,
                crlf: o.crlf,
                whole_file: o.multiline
                    && regex_syntax::parse(&full).map_or(true, |h| can_match_newline(&h)),
            },
            full,
        ))
    }

    /// Match spans in `hay` (the user's match, without `-w` boundary characters).
    fn spans(&self, hay: &[u8], out: &mut Vec<(usize, usize)>) {
        out.clear();
        let hay = match hay.strip_suffix(b"\r") {
            Some(h) if self.crlf => h,
            _ => hay,
        };
        if !self.word {
            out.extend(self.re.find_iter(hay).map(|m| (m.start(), m.end())));
            return;
        }
        // Restart at the end of the inner group, not of the whole match, so a
        // boundary character can be shared by two adjacent matches.
        let mut at = 0;
        while at <= hay.len() {
            let Some(c) = self.re.captures_at(hay, at) else {
                break;
            };
            let g = c.get(1).expect("word wrapper group");
            out.push((g.start(), g.end()));
            at = if g.end() > at { g.end() } else { at + 1 };
        }
    }

    /// `text` with every match replaced by the expanded replacement.
    fn replaced(&self, text: &[u8], rep: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(text.len());
        let mut last = 0;
        let push = |c: &Captures<'_>, out: &mut Vec<u8>, last: &mut usize| {
            let g = c.get(if self.word { 1 } else { 0 }).unwrap();
            out.extend_from_slice(&text[*last..g.start()]);
            c.expand(rep, out);
            *last = g.end();
        };
        if self.word {
            let mut at = 0;
            while at <= text.len() {
                let Some(c) = self.re.captures_at(text, at) else {
                    break;
                };
                let end = c.get(1).unwrap().end();
                push(&c, &mut out, &mut last);
                at = if end > at { end } else { at + 1 };
            }
        } else {
            for c in self.re.captures_iter(text) {
                push(&c, &mut out, &mut last);
            }
        }
        out.extend_from_slice(&text[last..]);
        out
    }

    fn expand_one(&self, text: &[u8], span: (usize, usize), rep: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let group = if self.word { 1 } else { 0 };
        let mut at = 0;
        while at <= text.len() {
            let Some(c) = self.re.captures_at(text, at) else {
                break;
            };
            let g = c.get(group).unwrap();
            if (g.start(), g.end()) == span {
                c.expand(rep, &mut out);
                return out;
            }
            at = if g.end() > at { g.end() } else { at + 1 };
        }
        text[span.0..span.1].to_vec()
    }
}

/// `$N`/`${N}` -> `$(N+1)` so user groups still refer to their own groups when the
/// `-w` wrapper adds group 1 in front.
fn shift_group_refs(r: &str) -> String {
    let re = Regex::new(r"\$(\{)?(\d+)(\})?").unwrap();
    let out = re.replace_all(r.as_bytes(), |c: &Captures<'_>| {
        let n: usize = std::str::from_utf8(&c[2]).unwrap().parse().unwrap_or(0);
        match (c.get(1), c.get(3)) {
            (Some(_), Some(_)) => format!("${{{}}}", n + 1).into_bytes(),
            _ => format!("${{{}}}", n + 1).into_bytes(),
        }
    });
    String::from_utf8_lossy(&out).into_owned()
}

/// One searched file's printed output and counts.
struct FileOut {
    /// Matches (not lines) in the file, for `--stats`.
    matches: u64,
    /// Bytes searched, for `--stats`.
    bytes: u64,
    display: String,
    out: Vec<u8>,
    selected: u64,
    has_output_group: bool,
}

struct Ctx<'a> {
    o: &'a RgOptions,
    eng: &'a Engine,
    show_name: bool,
    stop: Option<&'a AtomicBool>,
}

/// The first `--max-bytes` bytes of a file, as ripgrep reads them (zero-copy).
fn head_buf<'a>(o: &RgOptions, c: content::SliceContent<'a>) -> content::SliceContent<'a> {
    match o.max_bytes {
        Some(n) if (c.len() as u64) > n => c.slice_head(n as usize),
        _ => c,
    }
}

/// Unified match-driven single-line scanner for all forward non-context modes
/// (text, `-n`, `-o`, `--vimgrep`, `-c`, `--count-matches`, `-l`, `-q`, `-m`,
/// `--stats`, binary-match): finds matches directly in `data` without building
/// a whole-file `line_table`.
fn scan_single_line(
    cx: &Ctx<'_>,
    data: &[u8],
    term: u8,
    limit: u64,
    binary_offset: Option<usize>,
    fo: &mut FileOut,
) {
    let o = cx.o;
    let emit_lines = !o.quiet
        && !o.files_with_matches
        && !o.files_without_match
        && !o.count
        && !o.count_matches
        && binary_offset.is_none();
    let need_line_no = emit_lines && (o.line_number || o.vimgrep);
    // `-q`, `-l`, `--files-without-match`, and binary match lines only need to
    // know whether at least one line matches (unless `--stats` needs full counts).
    let effective_limit = if !o.stats
        && (o.quiet || o.files_with_matches || o.files_without_match || binary_offset.is_some())
    {
        limit.min(1)
    } else {
        limit
    };
    let mut tmp = Vec::new();
    let mut checked_end = 0usize;
    let mut line_no = 1usize;
    let mut counted_pos = 0usize;
    let mut last_le = None;
    if effective_limit > 0 && !data.is_empty() {
        for m in cx.eng.buf_re.find_iter(data) {
            let last_byte = m.end().saturating_sub(1).max(m.start());
            if last_byte < checked_end {
                continue;
            }
            // A buffer match (e.g. `-w` matching `\n` as `\W`) may span multiple lines;
            // check each touched line from `m.start()` through `last_byte`.
            let mut ls = if m.start() < checked_end {
                checked_end
            } else {
                memchr::memrchr(term, &data[..m.start()]).map_or(0, |p| p + 1)
            };
            while ls <= last_byte && ls < data.len() {
                let le = memchr::memchr(term, &data[ls..]).map_or(data.len(), |p| ls + p);
                checked_end = le.saturating_add(1);
                cx.eng.spans(&data[ls..le], &mut tmp);
                if !tmp.is_empty() {
                    fo.selected += 1;
                    fo.matches += tmp.len() as u64;
                    last_le = Some(le);
                    if emit_lines {
                        if need_line_no {
                            line_no += memchr::memchr_iter(term, &data[counted_pos..ls]).count();
                            counted_pos = ls;
                        }
                        emit_matched_line(
                            &mut fo.out,
                            cx,
                            &fo.display,
                            line_no,
                            ls,
                            le,
                            data,
                            &tmp,
                        );
                        fo.has_output_group = true;
                    }
                    if fo.selected >= effective_limit {
                        break;
                    }
                }
                if le >= data.len() {
                    break;
                }
                ls = le + 1;
            }
            if fo.selected >= effective_limit {
                break;
            }
        }
    }
    if o.max_count.is_some_and(|m| fo.selected >= m) {
        if let Some(le) = last_le {
            fo.bytes = (le + 1).min(data.len()) as u64;
        }
    }
    if fo.selected > 0 {
        if let Some(stop) = cx.stop {
            stop.store(true, Ordering::Relaxed);
        }
    }
    if o.quiet {
        return;
    }
    if o.files_with_matches || o.files_without_match {
        if (fo.selected > 0) == o.files_with_matches {
            emit_path(&mut fo.out, o, &fo.display);
        }
        return;
    }
    if o.count || o.count_matches {
        if fo.selected > 0 || o.include_zero {
            let n = if o.count_matches {
                fo.matches
            } else {
                fo.selected
            };
            emit_count(fo, cx, n);
        }
        return;
    }
    if let Some(off) = binary_offset {
        if fo.selected > 0 {
            if cx.show_name {
                fo.out.extend_from_slice(fo.display.as_bytes());
                fo.out.extend_from_slice(b": ");
            }
            fo.out.extend_from_slice(
                format!("binary file matches (found \"\\0\" byte around offset {off})\n")
                    .as_bytes(),
            );
        }
    }
}

/// Search one file and render its output.
/// `explicit`: named on the command line (searched even if binary, like ripgrep).
fn search_file(
    cx: &Ctx<'_>,
    path: &Path,
    display: &str,
    explicit: bool,
    buf: &mut Vec<u8>,
) -> Option<FileOut> {
    let mut quit = None;
    let mut fo = search_file_inner(cx, path, display, explicit, buf, &mut quit)?;
    let o = cx.o;
    // ripgrep stops at a NUL in a file it found by walking, keeps what it printed,
    // and says so after the file's lines.
    if let Some(nul) = quit {
        if fo.selected > 0 && !(o.quiet || o.files_with_matches || o.json) {
            if cx.show_name || o.heading {
                fo.out.extend_from_slice(fo.display.as_bytes());
                fo.out.extend_from_slice(b": ");
            }
            fo.out.extend_from_slice(
                format!(
                    "WARNING: stopped searching binary file after match (found \"\\0\" byte around offset {nul})\n"
                )
                .as_bytes(),
            );
        }
    }
    Some(fo)
}

/// Where ripgrep's whole-file (`-U`) search stops for a NUL, and the offset it
/// reports: at once (nothing searched) if the first 64 KiB hold a NUL, else at the
/// first line it would print that holds one — every line under `every_line`, else
/// a match's lines and their context — and not at all if no such line holds one.
/// shortcut: before-context lines printed ahead of the stopping line are dropped,
/// and `-v` is treated as printing every line; fix if a parity report shows it.
fn rg_whole_file_quit(
    data: &[u8],
    nul: usize,
    before: usize,
    after: usize,
    every_line: bool,
    re: &Regex,
) -> Option<(usize, usize)> {
    if nul < 64 << 10 {
        return Some((0, nul));
    }
    let line_start = |p: usize| memchr::memrchr(b'\n', &data[..p]).map_or(0, |i| i + 1);
    let line_end = |p: usize| memchr::memchr(b'\n', &data[p..]).map_or(data.len(), |i| p + i + 1);
    if every_line {
        return Some((line_start(nul), nul));
    }
    for m in re.find_iter(data) {
        let mut s = line_start(m.start());
        for _ in 0..before {
            if s == 0 {
                break;
            }
            s = line_start(s - 1);
        }
        let mut e = if m.end() > m.start() && data[m.end() - 1] == b'\n' {
            m.end()
        } else {
            line_end(m.end())
        };
        for _ in 0..after {
            if e < data.len() {
                e = line_end(e);
            }
        }
        if let Some(i) = memchr::memchr(0, &data[s..e]) {
            let at = s + i;
            return Some((line_start(at), at));
        }
    }
    None
}

/// The pattern can match `\n` (grep-regex `non_matching_bytes` lacks it).
fn can_match_newline(h: &regex_syntax::hir::Hir) -> bool {
    use regex_syntax::hir::{Class, HirKind};
    match h.kind() {
        HirKind::Literal(l) => l.0.contains(&b'\n'),
        HirKind::Class(Class::Unicode(c)) => c
            .ranges()
            .iter()
            .any(|r| r.start() <= '\n' && '\n' <= r.end()),
        HirKind::Class(Class::Bytes(c)) => c
            .ranges()
            .iter()
            .any(|r| r.start() <= b'\n' && b'\n' <= r.end()),
        HirKind::Repetition(r) => can_match_newline(&r.sub),
        HirKind::Capture(c) => can_match_newline(&c.sub),
        HirKind::Concat(v) | HirKind::Alternation(v) => v.iter().any(can_match_newline),
        HirKind::Empty | HirKind::Look(_) => false,
    }
}

/// How many bytes of `data` ripgrep searches before it stops at the NUL at `nul`
/// in a file found by walking: it reads 64 KiB buffers (tripled while one line
/// doesn't fit), searches each one's complete lines, carries the rest over, and
/// quits without searching the buffer whose new bytes hold the NUL
/// (grep-searcher `LineBuffer::fill`, `ReadByLine::fill`). With context it also
/// carries over the last `before + 1` lines, or from the end of the last line it
/// printed if that is later (`Core::roll`); `selected` says which lines match.
/// shortcut: `-m` together with context isn't modelled; do it if a parity
/// report shows a difference.
fn rg_quit_prefix(
    data: &[u8],
    nul: usize,
    before: usize,
    after: usize,
    selected: &mut dyn FnMut(&[u8]) -> bool,
) -> usize {
    let mut cap: usize = 64 << 10;
    // `start..searched`: the last buffer's complete lines; `end`: bytes read.
    let (mut start, mut end, mut searched) = (0usize, 0usize, 0usize);
    let mut after_left = 0usize;
    loop {
        let prev = searched;
        loop {
            let free = cap - (end - start);
            if free == 0 {
                cap *= 3;
                continue;
            }
            let read = free.min(data.len() - end);
            if read == 0 {
                return data.len();
            }
            if nul < end + read {
                return searched;
            }
            let new_end = end + read;
            let last = memchr::memrchr(b'\n', &data[end..new_end]).map(|i| end + i + 1);
            end = new_end;
            if let Some(l) = last {
                searched = l;
                break;
            }
        }
        if before == 0 && after == 0 {
            start = searched;
            continue;
        }
        // The end of the last line printed (a match or its after context).
        let mut visited = start;
        let mut ls = prev;
        while ls < searched {
            let le = memchr::memchr(b'\n', &data[ls..searched]).map_or(searched, |i| ls + i + 1);
            if selected(&data[ls..le - 1]) {
                visited = le;
                after_left = after;
            } else if after_left > 0 {
                visited = le;
                after_left -= 1;
            }
            ls = le;
        }
        start = (start + preceding_lines(&data[start..searched], before)).max(visited);
    }
}

/// Where the line `count` lines before the last line of `buf` starts
/// (grep-searcher `lines::preceding`).
fn preceding_lines(buf: &[u8], mut count: usize) -> usize {
    let mut pos = buf.len();
    if pos == 0 {
        return 0;
    }
    if buf[pos - 1] == b'\n' {
        pos -= 1;
    }
    loop {
        match memchr::memrchr(b'\n', &buf[..pos]) {
            None => return 0,
            Some(i) if count == 0 => return i + 1,
            Some(0) => return 0,
            Some(i) => {
                count -= 1;
                pos = i;
            }
        }
    }
}

fn search_file_inner(
    cx: &Ctx<'_>,
    path: &Path,
    display: &str,
    explicit: bool,
    buf: &mut Vec<u8>,
    quit: &mut Option<usize>,
) -> Option<FileOut> {
    if cx.stop.is_some_and(|s| s.load(Ordering::Relaxed)) {
        return None;
    }
    let o = cx.o;
    // `--passthru` prints every line, so ripgrep carries no context over.
    let (ctx_before, ctx_after) = if o.passthru {
        (0, 0)
    } else {
        (o.before, o.after)
    };
    // Where ripgrep stops for the NUL at `n`, and the offset it reports.
    let quit_prefix = |d: &[u8], n: usize| {
        if cx.eng.whole_file {
            let every_line = o.passthru || o.invert;
            return rg_whole_file_quit(d, n, ctx_before, ctx_after, every_line, &cx.eng.buf_re);
        }
        let mut t = Vec::new();
        let lim = rg_quit_prefix(d, n, ctx_before, ctx_after, &mut |l| {
            cx.eng.spans(l, &mut t);
            t.is_empty() == o.invert
        });
        Some((lim, n))
    };
    let gz = o.search_zip
        && path.extension().is_some_and(|e| e == "gz")
        && !path.to_string_lossy().ends_with(".tar.gz");
    let mut binary_offset = None;
    let mut defer_late_nul = false;
    let data = if (o.docs && crate::adapters::is_adapted_path(path, false)) || gz {
        // --docs: the text lancet's extractors see (PDF, Office, HWP, archives);
        // -z: the decompressed bytes of a .gz.
        head_buf(
            o,
            content::SliceContent::from_content(content::load_searchable(path, false).ok()??),
        )
    } else {
        // Raw bytes, as ripgrep sees them — PDFs and Office files included —
        // after ripgrep's BOM sniffing / `-E` transcoding.
        let raw = decode_buf(o, head_buf(o, content::read_into(path, buf).ok()?));
        if !o.text && !o.null_data {
            if explicit || o.binary {
                let binary = if explicit {
                    content::is_binary(&raw)
                } else {
                    memchr::memchr(0, &raw).is_some()
                };
                if binary {
                    // Named (or `--binary`) binary files are searched with NULs as line
                    // breaks, and text output becomes one "binary file matches" line.
                    binary_offset = memchr::memchr(0, &raw);
                    content::SliceContent::from_owned(
                        raw.iter()
                            .map(|&b| if b == 0 { b'\n' } else { b })
                            .collect(),
                    )
                } else {
                    raw
                }
            } else {
                // A NUL makes ripgrep stop (`rg_quit_prefix`). For files that produce
                // no output without a match, the NUL scan past the first 8 KiB waits
                // until the prefilter has found one, avoiding a 2nd full-file pass.
                let simple = !o.invert
                    && !o.passthru
                    && !o.files_without_match
                    && !o.include_zero
                    && !o.stats
                    && !o.json;
                let nul = if content::is_binary(&raw) || !simple || raw.len() <= 8192 {
                    memchr::memchr(0, &raw)
                } else {
                    defer_late_nul = true;
                    None
                };
                match nul.and_then(|n| quit_prefix(&raw, n)) {
                    Some((lim, at)) => {
                        // Counts and `--files-without-match` leave such a file out.
                        if o.count || o.count_matches || o.files_without_match || lim == 0 {
                            return None;
                        }
                        *quit = Some(at);
                        content::SliceContent::from_owned(raw[..lim].to_vec())
                    }
                    None => raw,
                }
            }
        } else {
            raw
        }
    };
    let data: &[u8] = &data;

    // Prefilter: no match anywhere in the buffer means no matching line.
    // `find`, not `is_match`: when regex's reverse-inner strategy bails out to avoid
    // quadratic work, `is_match` falls back to the PikeVM but `find` to the lazy DFA
    // (regex-automata 0.4: `\w+\s*=\s*\d{6,}` on Linux, 1.43 s -> see bench).
    let any = cx.eng.buf_re.find(data).is_some();
    if !any && !o.invert && !o.passthru {
        if !o.files_without_match && !o.include_zero && !o.stats && !o.json {
            return None;
        }
        let display = match &o.path_separator {
            Some(sep) => with_separator(display, sep),
            None => display.to_string(),
        };
        let mut fo = FileOut {
            matches: 0,
            bytes: data.len() as u64,
            display,
            out: Vec::new(),
            selected: 0,
            has_output_group: false,
        };
        if o.files_without_match {
            emit_path(&mut fo.out, o, &fo.display);
        }
        if (o.count || o.count_matches) && o.include_zero && !o.quiet {
            emit_count(&mut fo, cx, 0);
        }
        return Some(fo);
    }
    let late_nul = if defer_late_nul {
        memchr::memchr(0, &data[8192..]).map(|i| 8192 + i)
    } else {
        None
    };
    let data: &[u8] = match late_nul.and_then(|n| quit_prefix(data, n)) {
        Some((lim, at)) => {
            if o.count || o.count_matches || lim == 0 || cx.eng.buf_re.find(&data[..lim]).is_none()
            {
                return None;
            }
            *quit = Some(at);
            &data[..lim]
        }
        None => data,
    };

    let display = match &o.path_separator {
        Some(sep) => with_separator(display, sep),
        None => display.to_string(),
    };
    let mut fo = FileOut {
        matches: 0,
        bytes: data.len() as u64,
        display,
        out: Vec::new(),
        selected: 0,
        has_output_group: false,
    };

    let term = if o.null_data { 0 } else { b'\n' };
    let limit = o.max_count.unwrap_or(u64::MAX);

    // Single-line forward search without context or JSON: scan matches directly
    // without building a whole-file `line_table`.
    let needs_line_table = o.multiline
        || o.invert
        || o.passthru
        || o.stop_on_nonmatch
        || o.json
        || ((o.before > 0 || o.after > 0)
            && !o.quiet
            && !o.files_with_matches
            && !o.files_without_match
            && !o.count
            && !o.count_matches);
    if !needs_line_table {
        scan_single_line(cx, data, term, limit, binary_offset, &mut fo);
        return Some(fo);
    }

    let lines = line_table(data, term);
    let mut sel: Vec<(usize, Vec<(usize, usize)>)> = Vec::new();
    let mut matches_total: u64 = 0;
    // What `-c` counts when it isn't lines (multiline blocks).
    let mut count_units: Option<u64> = None;
    if o.multiline {
        let mut spans = Vec::new();
        cx.eng.spans(data, &mut spans);
        matches_total = spans.len() as u64;
        // As ripgrep: a match is reported as the block of lines it covers, and
        // matches sharing a line join one block. `-c` and `-m` count blocks.
        let mut blocks: Vec<(usize, usize)> = Vec::new();
        for &(s, e) in spans.iter().filter(|_| !lines.is_empty()) {
            let first = line_of(&lines, s);
            let last = line_of(&lines, e.saturating_sub(1).max(s));
            match blocks.last_mut() {
                Some(b) if first <= b.1 => b.1 = b.1.max(last),
                _ => blocks.push((first, last)),
            }
        }
        if !o.invert {
            blocks.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
            count_units = Some(blocks.len() as u64);
        }
        // Lines touched by a match (a zero-width match touches its own line).
        let mut hit = vec![false; lines.len()];
        for &(first, last) in &blocks {
            for h in &mut hit[first..=last] {
                *h = true;
            }
        }
        for (i, &(ls, le)) in lines.iter().enumerate() {
            if hit[i] != o.invert {
                let per: Vec<(usize, usize)> = spans
                    .iter()
                    .filter(|&&(s, e)| s < le.max(ls + 1) && e.max(s + 1) > ls)
                    .map(|&(s, e)| (s.max(ls) - ls, e.min(le).max(s.max(ls)) - ls))
                    .collect();
                sel.push((i, if o.invert { Vec::new() } else { per }));
                if o.invert && sel.len() as u64 >= limit {
                    break;
                }
            }
        }
    } else {
        // A match within a line is also a match of the whole buffer at the same
        // offset, so lines no buffer match touches cannot match: only the touched
        // lines are re-checked one by one (and under `-v` the rest are selected as is).
        let mut touched = vec![false; lines.len()];
        if any && !lines.is_empty() {
            for m in cx.eng.buf_re.find_iter(data) {
                let first = line_of(&lines, m.start());
                let last = line_of(&lines, m.end().saturating_sub(1).max(m.start()));
                for t in &mut touched[first..=last] {
                    *t = true;
                }
            }
        }
        let mut tmp = Vec::new();
        for (i, &(s, e)) in lines.iter().enumerate() {
            if touched[i] {
                cx.eng.spans(&data[s..e], &mut tmp);
            } else {
                tmp.clear();
            }
            if o.stop_on_nonmatch && !sel.is_empty() && tmp.is_empty() != o.invert {
                break;
            }
            if tmp.is_empty() == o.invert {
                matches_total += tmp.len() as u64;
                sel.push((i, if o.invert { Vec::new() } else { tmp.clone() }));
                if sel.len() as u64 >= limit {
                    break;
                }
            }
        }
    }
    fo.selected = sel.len() as u64;
    fo.matches = matches_total;
    // Stopped by -m: ripgrep reads no further than the last line it reports
    // (trailing context isn't counted), and counts only that in bytes searched.
    if o.max_count.is_some_and(|m| fo.selected >= m) && !o.invert {
        if let Some(&(last, _)) = sel.last() {
            let stop = last.min(lines.len().saturating_sub(1));
            fo.bytes = ((lines[stop].1 + 1).min(data.len())) as u64;
        }
    }

    if o.quiet {
        return Some(fo);
    }
    if o.files_with_matches || o.files_without_match {
        if (fo.selected > 0) == o.files_with_matches {
            emit_path(&mut fo.out, o, &fo.display);
        }
        return Some(fo);
    }
    if o.count || o.count_matches {
        if fo.selected > 0 || o.include_zero {
            let n = if o.count_matches && !o.invert {
                matches_total
            } else {
                count_units.unwrap_or(fo.selected)
            };
            emit_count(&mut fo, cx, n);
        }
        return Some(fo);
    }
    if sel.is_empty() && (!o.passthru || lines.is_empty()) {
        return Some(fo);
    }
    if o.json {
        render_json(
            &mut fo,
            o,
            cx.eng,
            data,
            &lines,
            &sel,
            matches_total,
            binary_offset.or(*quit),
        );
        return Some(fo);
    }
    if let Some(off) = binary_offset {
        if !sel.is_empty() {
            if cx.show_name {
                fo.out.extend_from_slice(fo.display.as_bytes());
                fo.out.extend_from_slice(b": ");
            }
            fo.out.extend_from_slice(
                format!("binary file matches (found \"\\0\" byte around offset {off})\n")
                    .as_bytes(),
            );
        }
        return Some(fo);
    }

    if sel.is_empty() {
        // --passthru: a file without matches is printed whole, as context.
        for c in 0..lines.len() {
            emit_text_line(&mut fo.out, cx, &fo.display, c, &lines, data, b'-', None);
        }
        fo.has_output_group = !lines.is_empty();
        return Some(fo);
    }

    // Text output with context groups.
    let mut printed_upto: Option<usize> = None; // last printed line index
    for (k, (i, spans)) in sel.iter().enumerate() {
        let start = i.saturating_sub(o.before);
        let context = o.before > 0 || o.after > 0;
        let from = match printed_upto {
            Some(p) if p + 1 >= start => p + 1,
            Some(_) => {
                if let (true, Some(sep)) = (context, &o.context_separator) {
                    fo.out.extend_from_slice(sep);
                    fo.out.push(b'\n');
                }
                start
            }
            None => start,
        };
        for c in from..*i {
            emit_text_line(&mut fo.out, cx, &fo.display, c, &lines, data, b'-', None);
        }
        let (ls, le) = lines[*i];
        emit_matched_line(&mut fo.out, cx, &fo.display, *i + 1, ls, le, data, spans);
        let mut last = *i;
        // After-context, stopping before the next selected line.
        let next_sel = sel.get(k + 1).map(|(n, _)| *n);
        let mut tmp = Vec::new();
        for c in (*i + 1)..=(*i + o.after).min(lines.len().saturating_sub(1)) {
            if Some(c) == next_sel {
                break;
            }
            // Past `-m`, ripgrep still marks matching lines in the trailing context as matches.
            let (cs, ce) = lines[c];
            cx.eng.spans(&data[cs..ce], &mut tmp);
            // …but not under --passthru, where everything past `-m` is plain context.
            let sep = if !o.invert && !tmp.is_empty() && !o.multiline && !o.passthru {
                b':'
            } else {
                b'-'
            };
            let col = tmp
                .first()
                .map(|s| s.0 + 1)
                .filter(|_| o.column && sep == b':');
            emit_text_line(&mut fo.out, cx, &fo.display, c, &lines, data, sep, col);
            last = c;
        }
        printed_upto = Some(last);
    }
    fo.has_output_group = true;
    Some(fo)
}

#[allow(clippy::too_many_arguments)]
fn emit_matched_line(
    out: &mut Vec<u8>,
    cx: &Ctx<'_>,
    display: &str,
    line_no: usize,
    ls: usize,
    le: usize,
    data: &[u8],
    spans: &[(usize, usize)],
) {
    let o = cx.o;
    let text = &data[ls..le];
    if o.vimgrep || o.only_matching {
        for &(s, e) in spans {
            if s == e && o.only_matching {
                continue;
            }
            let col = Some(s + 1);
            let shown: Cow<'_, [u8]> = if o.only_matching {
                match &cx.eng.replace {
                    Some(r) => Cow::Owned(cx.eng.expand_one(text, (s, e), r)),
                    None => Cow::Borrowed(&text[s..e]),
                }
            } else {
                render_replace(cx, text)
            };
            let hl_one = [(0, shown.len())];
            let hl = if o.only_matching {
                Some(&hl_one[..])
            } else if o.replace.is_none() {
                Some(spans)
            } else {
                None
            };
            emit(
                out,
                cx,
                display,
                line_no,
                b':',
                col.filter(|_| o.column || o.vimgrep),
                if o.only_matching { ls + s } else { ls },
                le < data.len(),
                &shown,
                hl,
            );
        }
        if spans.is_empty() && !o.only_matching {
            emit(
                out,
                cx,
                display,
                line_no,
                b':',
                None,
                ls,
                le < data.len(),
                &render_replace(cx, text),
                None,
            );
        }
    } else {
        let col = spans.first().map(|s| s.0 + 1).filter(|_| o.column);
        let hl = (!o.invert && o.replace.is_none()).then_some(spans);
        emit(
            out,
            cx,
            display,
            line_no,
            b':',
            col,
            ls,
            le < data.len(),
            &render_replace(cx, text),
            hl,
        );
    }
}

fn render_replace<'a>(cx: &Ctx<'_>, text: &'a [u8]) -> Cow<'a, [u8]> {
    match &cx.eng.replace {
        Some(r) => Cow::Owned(cx.eng.replaced(text, r)),
        None => Cow::Borrowed(text),
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_text_line(
    buf: &mut Vec<u8>,
    cx: &Ctx<'_>,
    display: &str,
    i: usize,
    lines: &[(usize, usize)],
    data: &[u8],
    sep: u8,
    col: Option<usize>,
) {
    let (s, e) = lines[i];
    emit(
        buf,
        cx,
        display,
        i + 1,
        sep,
        col,
        s,
        e < data.len(),
        &data[s..e],
        None,
    );
}

/// `path:count` (or `count` alone) for `-c` / `--count-matches`.
fn emit_count(fo: &mut FileOut, cx: &Ctx<'_>, n: u64) {
    let o = cx.o;
    if cx.show_name {
        if o.color && !o.null {
            fo.out.extend_from_slice(b"\x1b[35m");
            fo.out.extend_from_slice(fo.display.as_bytes());
            fo.out.extend_from_slice(b"\x1b[0m");
        } else {
            fo.out.extend_from_slice(fo.display.as_bytes());
        }
        if o.null {
            fo.out.push(0);
        } else {
            fo.out.extend_from_slice(&o.field_match_separator);
        }
    }
    fo.out
        .extend_from_slice(format!("{n}{}", if o.crlf { "\r\n" } else { "\n" }).as_bytes());
}

/// One output line. `sep` is `:` for a matching line and `-` for context (the
/// `--field-*-separator`s replace them); `off` is the byte offset for `-b`.
#[allow(clippy::too_many_arguments)]
fn emit(
    buf: &mut Vec<u8>,
    cx: &Ctx<'_>,
    display: &str,
    line_no: usize,
    sep: u8,
    col: Option<usize>,
    off: usize,
    eol: bool,
    text: &[u8],
    hl_spans: Option<&[(usize, usize)]>,
) {
    let o = cx.o;
    let use_color = o.color && !o.vimgrep && !o.null;
    let is_match = sep == b':';
    let field: &[u8] = if o.vimgrep {
        b":"
    } else if is_match {
        &o.field_match_separator
    } else {
        &o.field_context_separator
    };
    if cx.show_name || o.vimgrep {
        if use_color {
            buf.extend_from_slice(b"\x1b[35m");
            buf.extend_from_slice(display.as_bytes());
            buf.extend_from_slice(b"\x1b[0m");
        } else {
            buf.extend_from_slice(display.as_bytes());
        }
        if o.null {
            buf.push(0);
        } else {
            buf.extend_from_slice(field);
        }
    }
    if o.line_number || o.vimgrep {
        if use_color {
            buf.extend_from_slice(b"\x1b[32m");
            buf.extend_from_slice(line_no.to_string().as_bytes());
            buf.extend_from_slice(b"\x1b[0m");
        } else {
            buf.extend_from_slice(line_no.to_string().as_bytes());
        }
        buf.extend_from_slice(field);
    }
    if let Some(c) = col {
        buf.extend_from_slice(c.to_string().as_bytes());
        buf.extend_from_slice(field);
    }
    if o.byte_offset {
        buf.extend_from_slice(off.to_string().as_bytes());
        buf.extend_from_slice(field);
    }
    // A line keeps its own terminator; one that had none gets ripgrep's (CRLF with --crlf).
    let term: &[u8] = match (eol, o.null_data, o.crlf) {
        (_, true, _) => b"\0",
        (true, _, _) | (false, false, false) => b"\n",
        (false, false, true) => b"\r\n",
    };
    // --trim: leading whitespace goes, and highlight spans move with the text.
    let cut = if o.trim {
        text.iter().take_while(|b| b.is_ascii_whitespace()).count()
    } else {
        0
    };
    let text = &text[cut..];
    // ripgrep measures a line with its terminator.
    if let Some(max) = o.max_columns.filter(|&m| text.len() + eol as usize > m) {
        if o.max_columns_preview {
            let mut end = max;
            while end > 0 && end < text.len() && (text[end] & 0xc0) == 0x80 {
                end -= 1;
            }
            buf.extend_from_slice(&text[..end]);
            buf.extend_from_slice(b" [... omitted end of long line]");
        } else if is_match {
            buf.extend_from_slice(b"[Omitted long matching line]");
        } else {
            buf.extend_from_slice(b"[Omitted long context line]");
        }
        buf.extend_from_slice(term);
        return;
    }
    if use_color {
        if let Some(spans) = hl_spans.filter(|s| !s.is_empty()) {
            let mut pos = 0;
            for &(s, e) in spans {
                let s = s.saturating_sub(cut).min(text.len());
                let e = e.saturating_sub(cut).min(text.len());
                if s >= pos && e > s {
                    buf.extend_from_slice(&text[pos..s]);
                    buf.extend_from_slice(b"\x1b[1;31m");
                    buf.extend_from_slice(&text[s..e]);
                    buf.extend_from_slice(b"\x1b[0m");
                    pos = e;
                }
            }
            buf.extend_from_slice(&text[pos..]);
            buf.extend_from_slice(term);
            return;
        }
    }
    buf.extend_from_slice(text);
    buf.extend_from_slice(term);
}

fn emit_path(buf: &mut Vec<u8>, o: &RgOptions, display: &str) {
    if o.color && !o.null {
        buf.extend_from_slice(b"\x1b[35m");
        buf.extend_from_slice(display.as_bytes());
        buf.extend_from_slice(b"\x1b[0m");
    } else {
        buf.extend_from_slice(display.as_bytes());
    }
    buf.extend_from_slice(match (o.null, o.crlf) {
        (true, _) => b"\0",
        (false, true) => b"\r\n",
        (false, false) => b"\n",
    });
}

/// `(start, end)` of each line, `end` excluding the terminator (`\n`, or NUL with `--null-data`).
fn line_table(data: &[u8], term: u8) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    let mut s = 0;
    for nl in memchr::memchr_iter(term, data) {
        v.push((s, nl));
        s = nl + 1;
    }
    if s < data.len() {
        v.push((s, data.len()));
    }
    v
}

fn line_of(lines: &[(usize, usize)], off: usize) -> usize {
    lines
        .partition_point(|&(s, _)| s <= off)
        .saturating_sub(1)
        .min(lines.len().saturating_sub(1))
}

#[allow(clippy::too_many_arguments)]
fn render_json(
    fo: &mut FileOut,
    o: &RgOptions,
    eng: &Engine,
    data: &[u8],
    lines: &[(usize, usize)],
    sel: &[(usize, Vec<(usize, usize)>)],
    matches_total: u64,
    binary_offset: Option<usize>,
) {
    let path = json!({ "text": fo.display });
    // ripgrep's per-file `bytes_printed`: the begin and line events written for it.
    let printed_from = fo.out.len();
    let w = |v: serde_json::Value, out: &mut Vec<u8>| {
        out.extend_from_slice(v.to_string().as_bytes());
        out.push(b'\n');
    };
    w(
        json!({"type": "begin", "data": {"path": path}}),
        &mut fo.out,
    );
    let mut emitted = std::collections::BTreeSet::new();
    // ripgrep's "arbitrary data": text when it is UTF-8, else base64 bytes.
    let arb = |b: &[u8]| match std::str::from_utf8(b) {
        Ok(t) => json!({ "text": t }),
        Err(_) => json!({ "bytes": crate::output::base64(b) }),
    };
    let line_ev = |i: usize, kind: &str, subs: &[(usize, usize)]| {
        let (s, e) = lines[i];
        let text = &data[s..e];
        let full = &data[s..(e + 1).min(data.len())];
        let submatches: Vec<_> = subs
            .iter()
            .map(|&(a, b)| {
                let m = match &eng.replace {
                    Some(r) => arb(&eng.expand_one(text, (a, b), r)),
                    None => arb(&text[a..b]),
                };
                json!({"match": m, "start": a, "end": b})
            })
            .collect();
        json!({"type": kind, "data": {
            "path": {"text": fo.display}, "lines": arb(full),
            "line_number": i + 1, "absolute_offset": s, "submatches": submatches}})
    };
    let ctx_ev = |c: usize| {
        if o.invert {
            let (cs, ce) = lines[c];
            let mut sp = Vec::new();
            eng.spans(&data[cs..ce], &mut sp);
            line_ev(c, "context", &sp)
        } else {
            line_ev(c, "context", &[])
        }
    };
    let mut evs = Vec::new();
    if sel.is_empty() {
        // --passthru: every line of a file without matches is context.
        for c in 0..lines.len() {
            evs.push(ctx_ev(c));
        }
    }
    let mut next = 0; // lines before this were emitted already (keeps --passthru linear)
    for (k, (i, spans)) in sel.iter().enumerate() {
        for c in i.saturating_sub(o.before).max(next)..*i {
            if emitted.insert(c) {
                evs.push(ctx_ev(c));
            }
        }
        emitted.insert(*i);
        evs.push(line_ev(*i, "match", spans));
        next = *i + 1;
        let next_sel = sel.get(k + 1).map(|(n, _)| *n);
        let mut sp = Vec::new();
        let last = (*i + o.after).min(lines.len().saturating_sub(1));
        for (c, &(cs, ce)) in lines.iter().enumerate().take(last + 1).skip(*i + 1) {
            if Some(c) == next_sel {
                break;
            }
            if !emitted.insert(c) {
                continue;
            }
            // Past `-m`, ripgrep reports matching lines in the trailing context as
            // matches (as the text output does) — except under --passthru.
            if !o.invert && !o.multiline && !o.passthru {
                eng.spans(&data[cs..ce], &mut sp);
                if !sp.is_empty() {
                    evs.push(line_ev(c, "match", &sp));
                    continue;
                }
            }
            evs.push(ctx_ev(c));
        }
    }
    for e in evs {
        w(e, &mut fo.out);
    }
    let printed = fo.out.len() - printed_from;
    w(
        json!({"type": "end", "data": {"path": path, "binary_offset": binary_offset, "stats": {
            "elapsed": {"secs": 0, "nanos": 0, "human": "0s"},
            "searches": 1, "searches_with_match": 1,
            "bytes_searched": fo.bytes, "bytes_printed": printed,
            "matched_lines": fo.selected, "matches": matches_total}}}),
        &mut fo.out,
    );
}

/// Every file `lancet rg` would search, as `(path, display)`, sorted by display.
/// `(path, display, explicitly named)` triples.
type TargetList = Vec<crate::scope::Candidate>;

/// Files to search, whether file names are shown, and the paths that don't exist
/// (reported, like ripgrep, without stopping the search of the others).
/// The files `rg` would search, in output order: path order (ripgrep's
/// `--sort path`), then `--sort`/`--sortr` by time. Warnings go to stderr.
fn targets(o: &RgOptions, req: &Req) -> Result<(TargetList, bool, Vec<String>), String> {
    let (globs, iglobs) = if o.glob_case_insensitive {
        (Vec::new(), [o.globs.clone(), o.iglobs.clone()].concat())
    } else {
        (o.globs.clone(), o.iglobs.clone())
    };
    let filter = |root: &Path| {
        FileFilter::rg(
            root,
            &globs,
            &iglobs,
            &o.type_clear,
            &o.type_add,
            &o.types,
            &o.types_not,
        )
    };
    let p = crate::scope::plan(
        &crate::scope::Request {
            roots: &o.paths,
            walk: &o.walk,
            // -a searches binary files, which the index leaves out.
            index: if o.text { IndexMode::Off } else { o.index },
            index_dir: o.index_dir.as_deref(),
            shown: crate::scope::Shown::AsGiven,
        },
        req,
        &filter,
    )?;
    for w in &p.summary.warnings {
        eprintln!("lancet rg: {w}");
    }
    let mut out: TargetList = p.files;
    if let Some((by, reverse)) = o.sort {
        if matches!(by, SortBy::Modified | SortBy::Accessed | SortBy::Created) {
            let time = |p: &Path| {
                std::fs::metadata(p).ok().and_then(|m| match by {
                    SortBy::Modified => m.modified().ok(),
                    SortBy::Accessed => m.accessed().ok(),
                    SortBy::Created => m.created().ok(),
                    SortBy::Path | SortBy::None => None,
                })
            };
            // Stable: equal times keep path order.
            out.sort_by_cached_key(|t| time(t.path()));
        }
        if reverse {
            out.reverse();
        }
    }
    Ok((
        out,
        o.paths.len() > 1 || p.summary.any_dir,
        p.summary.missing,
    ))
}

fn report_missing(o: &RgOptions, missing: &[String]) {
    if !o.no_messages {
        for m in missing {
            eprintln!("rg: {m}");
        }
    }
}

/// `--path-separator`: replaces the separator paths are shown with (`\\` too on Windows).
fn with_separator(shown: &str, sep: &str) -> String {
    if cfg!(windows) {
        shown.replace(['/', '\\'], sep)
    } else {
        shown.replace('/', sep)
    }
}

/// `lancet rg --files`: the files that would be searched.
/// `Err("")` means errors were already reported on stderr (exit 2).
pub fn list_files(o: &RgOptions, w: &mut dyn Write) -> Result<bool, String> {
    let (ts, _, missing) = targets(o, &Req::All)?;
    report_missing(o, &missing);
    for c in &ts {
        let d: Cow<'_, str> = match &o.path_separator {
            Some(sep) => Cow::Owned(with_separator(&c.shown, sep)),
            None => Cow::Borrowed(&c.shown),
        };
        let _ = w.write_all(d.as_bytes());
        let _ = w.write_all(if o.null { b"\0" } else { b"\n" });
    }
    if !missing.is_empty() {
        return Err(String::new());
    }
    Ok(!ts.is_empty())
}

/// Run a search; `Ok(true)` if anything matched (exit 0), `Ok(false)` if not (exit 1).
/// `Err("")` means errors were already reported on stderr (exit 2).
pub fn run(o: &RgOptions, w: &mut dyn Write) -> Result<bool, String> {
    let t0 = std::time::Instant::now();
    let (eng, full) = Engine::new(o)?;
    // Inverted / files-without-match searches need every file; otherwise the regex's
    // required trigrams narrow the candidates (verified by the regex itself).
    // --stats and --include-zero report every file ripgrep would search, so the
    // index doesn't narrow them.
    let req = if o.invert || o.files_without_match || o.passthru || o.stats || o.include_zero {
        Req::All
    } else {
        Req::from_expr(&Expr::Match {
            m: Matcher::Regex { pattern: full },
        })
    };
    // Single-phase parallel walk+search when no index is used: searches directly on
    // the walker threads and sorts only matching files afterwards, avoiding 80k+
    // FileEntry/Candidate allocations and full-tree sorting while preserving
    // deterministic path-sorted output (and instant quit for `-q`).
    let direct_ok = !o.stats
        && !o.json
        && !o.files_without_match
        && !o.invert
        && !o.passthru
        && !o.include_zero
        && o.index != IndexMode::Trust
        && !matches!(
            o.sort,
            Some((SortBy::Modified | SortBy::Accessed | SortBy::Created, _))
        );
    if direct_ok {
        let no_index = o.index == IndexMode::Off
            || o.text
            || matches!(req, Req::All)
            || !o.walk.ignore.is_default()
            || o.walk.one_file_system
            || {
                let dot = [PathBuf::from(".")];
                let roots = if o.paths.is_empty() {
                    &dot[..]
                } else {
                    &o.paths
                };
                roots.iter().all(|p| {
                    !p.is_dir()
                        || crate::index::discover(p, o.index_dir.as_deref())
                            .ok()
                            .flatten()
                            .is_none()
                })
            };
        if no_index {
            return run_direct_scan(o, &eng, w);
        }
    }
    let (ts, dir_search, missing) = targets(o, &req)?;
    report_missing(o, &missing);
    let show_name = o.with_filename.unwrap_or(dir_search);
    // --heading: names go on their own line above each file's lines.
    let heading = o.heading
        && show_name
        && !(o.count || o.count_matches || o.files_with_matches || o.files_without_match)
        && !(o.json || o.quiet || o.vimgrep);
    let stop = AtomicBool::new(false);
    let cx = Ctx {
        o,
        eng: &eng,
        show_name: show_name && !heading,
        stop: if o.quiet && !o.stats && !o.json && !o.files_without_match {
            Some(&stop)
        } else {
            None
        },
    };
    // Search in deterministic chunks and stream each chunk to `w` so peak memory
    // stays bounded on large outputs and closed pipes (`| head`) stop early.
    // Reuse one buffer per worker thread across chunks via thread_local.
    const CHUNK: usize = 2048;
    thread_local! {
        static READ_BUF: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let searched = ts.len();
    let mut any = false;
    let mut first_group = true;
    let (mut matched_lines, mut searches_with_match) = (0u64, 0u64);
    let (mut total_matches, mut total_bytes) = (0u64, 0u64);
    let mut json_printed = 0usize;
    let mut printed = 0u64;
    let mut w = CountingWriter {
        inner: w,
        n: &mut printed,
    };
    let w = &mut w;
    let mut broken_pipe = false;
    for chunk in ts.chunks(CHUNK) {
        if cx.stop.is_some_and(|s| s.load(Ordering::Relaxed)) {
            break;
        }
        let results: Vec<FileOut> = chunk
            .par_iter()
            .with_max_len(1) // one file per job: big files cluster in path order
            .filter_map(|c| {
                READ_BUF.with(|cell| {
                    let mut buf = cell.borrow_mut();
                    let res = search_file(&cx, c.path(), &c.shown, c.explicit, &mut buf);
                    if buf.capacity() > 256 * 1024 {
                        buf.clear();
                        buf.shrink_to(256 * 1024);
                    }
                    res
                })
            })
            .collect();
        let mut wrote_in_chunk = false;
        for r in &results {
            total_matches += r.matches;
            total_bytes += r.bytes;
            if r.selected > 0 {
                searches_with_match += 1;
                matched_lines += r.selected;
            }
            // Success means something was found; with --files-without-match, that a
            // file without a match was (as in ripgrep).
            any |= (r.selected > 0) != o.files_without_match;
            if r.out.is_empty() {
                continue;
            }
            if o.json {
                json_printed += r
                    .out
                    .split(|&b| b == b'\n')
                    .filter(|l| !l.is_empty() && !l.starts_with(br#"{"type":"end""#))
                    .map(|l| l.len() + 1)
                    .sum::<usize>();
            }
            let write_err = write_file_out(w, o, heading, &mut first_group, r);
            wrote_in_chunk = true;
            if let Some(e) = write_err {
                if e.kind() == std::io::ErrorKind::BrokenPipe {
                    broken_pipe = true;
                    break;
                }
            }
        }
        if broken_pipe {
            break;
        }
        if wrote_in_chunk {
            if let Err(e) = w.flush() {
                if e.kind() == std::io::ErrorKind::BrokenPipe {
                    broken_pipe = true;
                    break;
                }
            }
        }
    }
    let searched_at = t0.elapsed();
    if o.json && !broken_pipe {
        // ripgrep writes the summary (with -q, only the summary) with its keys sorted; its bytes_printed is the
        // sum of the files' (begin, match and context events, not `end`).
        let zero = json!({"human": "0s", "nanos": 0, "secs": 0});
        let summary = json!({"data": {
            "elapsed_total": zero,
            "stats": {"bytes_printed": json_printed,
                      "bytes_searched": total_bytes,
                      "elapsed": zero,
                      "matched_lines": matched_lines,
                      "matches": total_matches,
                      "searches": searched,
                      "searches_with_match": searches_with_match}},
            "type": "summary"});
        let _ = writeln!(w, "{summary}");
    }
    if o.stats && !o.json && !broken_pipe {
        let matches = total_matches;
        let bytes = total_bytes;
        // ripgrep's "bytes printed" counts matching/context lines, not -c / -l output.
        let printed = if o.count || o.count_matches || o.files_with_matches || o.files_without_match
        {
            0
        } else {
            *w.n
        };
        let total = t0.elapsed();
        let text = format!(
            "\n{matches} matches\n{matched_lines} matched lines\n{searches_with_match} files contained matches\n{} files searched\n{} bytes printed\n{bytes} bytes searched\n{:.6} seconds spent searching\n{:.6} seconds total\n",
            searched,
            printed,
            searched_at.as_secs_f64(),
            total.as_secs_f64()
        );
        let _ = w.write_all(text.as_bytes());
    }
    if !missing.is_empty() {
        return Err(String::new());
    }
    Ok(any)
}

fn write_file_out(
    w: &mut dyn Write,
    o: &RgOptions,
    heading: bool,
    first_group: &mut bool,
    r: &FileOut,
) -> Option<std::io::Error> {
    let mut write_err = None;
    if heading {
        if !*first_group {
            write_err = w.write_all(b"\n").err();
        }
        *first_group = false;
        if write_err.is_none() {
            let hdr = if o.color {
                format!("\x1b[35m{}\x1b[0m\n", r.display)
            } else {
                format!("{}\n", r.display)
            };
            write_err = w.write_all(hdr.as_bytes()).err();
        }
    } else if r.has_output_group && (o.before > 0 || o.after > 0) && !o.json && !o.passthru {
        // --passthru prints whole files, which ripgrep never separates with `--`.
        if let (false, Some(sep)) = (*first_group, &o.context_separator) {
            write_err = w.write_all(sep).and_then(|_| w.write_all(b"\n")).err();
        }
        *first_group = false;
    }
    if write_err.is_none() {
        write_err = w.write_all(&r.out).err();
    }
    write_err
}

/// Single-phase parallel walk+search when no index is used: searches each file
/// directly on the walker threads (quitting immediately under `-q`), then sorts
/// only the matching files in deterministic path order before emitting output.
fn run_direct_scan(o: &RgOptions, eng: &Engine, w: &mut dyn Write) -> Result<bool, String> {
    let dot = [PathBuf::from(".")];
    let implicit = o.paths.is_empty();
    let roots = if implicit { &dot[..] } else { &o.paths };
    let (globs, iglobs) = if o.glob_case_insensitive {
        (Vec::new(), [o.globs.clone(), o.iglobs.clone()].concat())
    } else {
        (o.globs.clone(), o.iglobs.clone())
    };
    let dir_search = o.paths.len() > 1 || roots.iter().any(|p| p.is_dir());
    let show_name = o.with_filename.unwrap_or(dir_search);
    let heading = o.heading
        && show_name
        && !(o.count || o.count_matches || o.files_with_matches)
        && !(o.quiet || o.vimgrep);
    let is_quiet = o.quiet && o.max_count != Some(0);
    let stop = AtomicBool::new(false);
    let cx = Ctx {
        o,
        eng,
        show_name: show_name && !heading,
        stop: if is_quiet { Some(&stop) } else { None },
    };
    let mut missing = Vec::new();
    let mut buf = Vec::new();
    let mut all_hits: Vec<(String, FileOut)> = Vec::new();
    for root in roots {
        if root.is_file() {
            if !stop.load(Ordering::Relaxed)
                && o.walk
                    .max_filesize
                    .is_none_or(|max| root.metadata().is_ok_and(|m| m.len() <= max))
            {
                let shown = root.to_string_lossy().replace('\\', "/");
                if let Some(fo) = search_file(&cx, root, &shown, true, &mut buf) {
                    if fo.selected > 0 {
                        if is_quiet {
                            stop.store(true, Ordering::Relaxed);
                        } else {
                            all_hits.push((shown, fo));
                        }
                    }
                }
            }
            continue;
        }
        if !root.is_dir() {
            missing.push(format!(
                "{}: No such file or directory (os error 2)",
                root.display()
            ));
            continue;
        }
        if stop.load(Ordering::Relaxed) {
            continue;
        }
        let filter = FileFilter::rg(
            root,
            &globs,
            &iglobs,
            &o.type_clear,
            &o.type_add,
            &o.types,
            &o.types_not,
        )?;
        let base_str = root.to_string_lossy().replace('\\', "/");
        let base = base_str.trim_end_matches('/');
        let shared: std::sync::Mutex<Vec<(String, FileOut)>> = std::sync::Mutex::new(Vec::new());
        struct Worker<'a> {
            shared: &'a std::sync::Mutex<Vec<(String, FileOut)>>,
            hits: Vec<(String, FileOut)>,
            read_buf: Vec<u8>,
            shown_buf: String,
            shown_base: usize,
        }
        impl Drop for Worker<'_> {
            fn drop(&mut self) {
                if !self.hits.is_empty() {
                    if let Ok(mut g) = self.shared.lock() {
                        g.append(&mut self.hits);
                    }
                }
            }
        }
        crate::walk::visit_files(
            root,
            &o.walk,
            &filter,
            || {
                let shown_buf = if implicit {
                    String::new()
                } else {
                    let mut s = String::with_capacity(base.len() + 64);
                    s.push_str(base);
                    s.push('/');
                    s
                };
                let shown_base = shown_buf.len();
                Worker {
                    shared: &shared,
                    hits: Vec::new(),
                    read_buf: Vec::new(),
                    shown_buf,
                    shown_base,
                }
            },
            |wk, ent, rel, _is_sym| {
                if stop.load(Ordering::Relaxed) {
                    return ignore::WalkState::Quit;
                }
                let native;
                let shown: &str = if cfg!(windows) {
                    native = crate::scope::shown_as_given(root, implicit, rel);
                    &native
                } else if implicit {
                    rel
                } else {
                    wk.shown_buf.truncate(wk.shown_base);
                    wk.shown_buf.push_str(rel);
                    &wk.shown_buf
                };
                if let Some(fo) = search_file(&cx, ent.path(), shown, false, &mut wk.read_buf) {
                    if fo.selected > 0 {
                        if is_quiet {
                            stop.store(true, Ordering::Relaxed);
                            return ignore::WalkState::Quit;
                        }
                        wk.hits.push((shown.to_string(), fo));
                    }
                }
                if wk.read_buf.capacity() > 256 * 1024 {
                    wk.read_buf.clear();
                    wk.read_buf.shrink_to(256 * 1024);
                }
                ignore::WalkState::Continue
            },
        );
        if !is_quiet {
            let mut root_hits = shared.into_inner().unwrap();
            root_hits.sort_unstable_by(|a, b| {
                crate::scope::cmp_path_components(a.0.as_bytes(), b.0.as_bytes())
            });
            all_hits.extend(root_hits);
        }
    }
    report_missing(o, &missing);
    if is_quiet {
        if !missing.is_empty() {
            return Err(String::new());
        }
        return Ok(stop.load(Ordering::Relaxed));
    }
    if roots.len() > 1 {
        let mut seen = std::collections::HashSet::with_capacity(all_hits.len());
        all_hits.retain(|(s, _)| seen.insert(s.clone()));
    }
    if matches!(o.sort, Some((_, true))) {
        all_hits.reverse();
    }
    let any = !all_hits.is_empty();
    let mut first_group = true;
    for (_, r) in &all_hits {
        if r.out.is_empty() {
            continue;
        }
        if let Some(e) = write_file_out(w, o, heading, &mut first_group, r) {
            if e.kind() == std::io::ErrorKind::BrokenPipe {
                break;
            }
        }
    }
    let _ = w.flush();
    if !missing.is_empty() {
        return Err(String::new());
    }
    Ok(any)
}

/// Counts what is written, for `--stats`' "bytes printed".
struct CountingWriter<'a> {
    inner: &'a mut dyn Write,
    n: &'a mut u64,
}

impl Write for CountingWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let k = self.inner.write(buf)?;
        *self.n += k as u64;
        Ok(k)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_quit_helpers_follow_ripgrep() {
        // grep-searcher `lines::preceding` doc examples.
        assert_eq!(preceding_lines(b"abc\nxyz\n", 0), 4);
        assert_eq!(preceding_lines(b"abc\nxyz\n", 1), 0);
        assert_eq!(preceding_lines(b"", 3), 0);
        let nl = |p: &str| can_match_newline(&regex_syntax::parse(p).unwrap());
        assert!(nl(r"a\nb") && nl(r"\s") && nl("[^a]") && nl("(?s)."));
        assert!(!nl("needle") && !nl(".") && !nl(r"\w+$"));
        // A NUL in the first buffer: nothing searched; later: the lines before
        // the buffer that read it.
        let mut none = |_: &[u8]| false;
        assert_eq!(rg_quit_prefix(b"a\n\0", 2, 0, 0, &mut none), 0);
        let mut data = b"x\n".repeat(40_000);
        data.push(0);
        assert_eq!(rg_quit_prefix(&data, 80_000, 0, 0, &mut none), 65_536);
    }

    #[test]
    fn smart_case_ignores_escapes() {
        assert!(!has_uppercase_literal(r"\W+foo\S"));
        assert!(has_uppercase_literal("Foo"));
        assert!(!has_uppercase_literal(r"\P{Greek}x"));
        assert!(has_uppercase_literal("[A-Z]x"));
        assert!(!has_uppercase_literal(r"(?i)\w+\b"));
    }

    #[test]
    fn word_mode_shares_boundaries_and_allows_symbol_edges() {
        let mut o = RgOptions::new(vec!["foo".into()]);
        o.word = true;
        let (e, _) = Engine::new(&o).unwrap();
        let mut v = Vec::new();
        e.spans(b"foo foo,foo foobar", &mut v);
        assert_eq!(v, vec![(0, 3), (4, 7), (8, 11)]);
        let mut o = RgOptions::new(vec!["@x".into()]);
        o.word = true;
        let (e, _) = Engine::new(&o).unwrap();
        e.spans(b"a @x b", &mut v);
        assert_eq!(v, vec![(2, 4)]);
    }

    #[test]
    fn replace_shifts_groups_under_word_mode() {
        assert_eq!(shift_group_refs("<$1|${2}|$0>"), "<${2}|${3}|${1}>");
    }

    #[test]
    fn parse_filesize_supports_suffixes_and_rejects_invalid() {
        assert_eq!(parse_filesize("100").unwrap(), 100);
        assert_eq!(parse_filesize("1K").unwrap(), 1024);
        assert_eq!(parse_filesize("2m").unwrap(), 2 * 1024 * 1024);
        assert_eq!(parse_filesize("1GiB").unwrap(), 1024 * 1024 * 1024);
        assert!(parse_filesize("").is_err());
        assert!(parse_filesize("10X").is_err());
        assert!(parse_filesize("abc").is_err());
    }
}
