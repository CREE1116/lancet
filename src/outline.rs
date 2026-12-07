//! Document table-of-contents and source code declaration skeleton (`lancet outline`).

use crate::adapters;
use crate::code;
use crate::content;
use crate::output::{ErrorInfo, Status};
use crate::query::{FileType, Filters};
use crate::walk::{rel_path, FileFilter, WalkOpts};
use ignore::WalkBuilder;
use rayon::prelude::*;
use serde::Serialize;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct OutlineOptions {
    pub path: PathBuf,
    pub max_depth: Option<usize>,
    pub exts: Vec<String>,
    pub limit: Option<usize>,
    pub walk: WalkOpts,
    pub ocr: bool,
}

impl OutlineOptions {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        OutlineOptions {
            path: path.into(),
            max_depth: None,
            exts: Vec::new(),
            limit: None,
            walk: WalkOpts::default(),
            ocr: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OutlineItem {
    pub kind: String,
    pub name: String,
    pub depth: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FileOutline {
    pub path: String,
    pub file_type: FileType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_lines: Option<usize>,
    pub items: Vec<OutlineItem>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub omitted_items: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct OutlineResponse {
    pub status: Status,
    pub files: Vec<FileOutline>,
    pub total_items: usize,
    pub truncated: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub omitted_files: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorInfo>,
    pub elapsed_ms: f64,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

impl OutlineResponse {
    /// One response for several paths (`lancet outline a.rs b.rs`), in argument order.
    pub fn merge(mut rs: Vec<OutlineResponse>) -> OutlineResponse {
        if rs.len() == 1 {
            return rs.pop().unwrap();
        }
        let errors: Vec<String> = rs
            .iter()
            .filter_map(|r| r.error.as_ref().map(|e| e.message.clone()))
            .collect();
        let files: Vec<FileOutline> = rs
            .iter_mut()
            .flat_map(|r| std::mem::take(&mut r.files))
            .collect();
        let status = match rs.iter().find(|r| r.error.is_some()) {
            Some(r) => r.status,
            None if files.is_empty() => Status::Empty,
            None => Status::Complete,
        };
        OutlineResponse {
            status,
            total_items: rs.iter().map(|r| r.total_items).sum(),
            truncated: rs.iter().any(|r| r.truncated),
            omitted_files: rs.iter().map(|r| r.omitted_files).sum(),
            error: (!errors.is_empty()).then(|| ErrorInfo {
                message: errors.join("; "),
                pos: None,
            }),
            elapsed_ms: rs.iter().map(|r| r.elapsed_ms).sum(),
            files,
        }
    }

    /// Selectively prune lower-priority items and files so the rendered outline
    /// fits within `budget_tokens` (~4 bytes/token). Preserves top-level types
    /// and functions across files via round-robin allocation before test/nested
    /// items, and records omitted counts.
    pub fn apply_budget(&mut self, budget_tokens: usize) {
        let budget_bytes = budget_tokens.saturating_mul(4);
        if budget_bytes == 0 || self.files.is_empty() {
            return;
        }
        let total_est: usize = self
            .files
            .iter()
            .map(|f| {
                header_bytes(f)
                    + if f.items.is_empty() {
                        42
                    } else {
                        f.items.iter().map(item_bytes).sum::<usize>()
                    }
            })
            .sum();
        if total_est <= budget_bytes {
            return;
        }

        // 1. Drop empty files first when over budget.
        let before_files = self.files.len();
        self.files.retain(|f| !f.items.is_empty());
        self.omitted_files += before_files - self.files.len();
        if self.files.is_empty() {
            self.truncated = true;
            self.total_items = 0;
            return;
        }

        // 2. Rank files: non-test files with more top-level type/fn declarations first.
        let mut file_order: Vec<usize> = (0..self.files.len()).collect();
        file_order.sort_by_key(|&fi| {
            let f = &self.files[fi];
            let is_test = code::is_test_path(&f.path);
            let top_priority = f.items.iter().filter(|it| item_tier(it) <= 1).count();
            (is_test, std::cmp::Reverse(top_priority), fi)
        });

        // Reserve space for the footer note if we end up omitting anything.
        let mut remaining = budget_bytes.saturating_sub(96);
        let mut chosen_files: Vec<bool> = vec![false; self.files.len()];
        let mut active_files: Vec<usize> = Vec::new();

        // Ensure each selected file has room for its header + at least its top item.
        for &fi in &file_order {
            let f = &self.files[fi];
            let min_cost = header_bytes(f)
                + f.items
                    .iter()
                    .min_by_key(|it| item_tier(it))
                    .map(item_bytes)
                    .unwrap_or(0)
                + 48; // room for potential omitted-items line
            if min_cost <= remaining || active_files.is_empty() {
                chosen_files[fi] = true;
                active_files.push(fi);
                remaining = remaining.saturating_sub(header_bytes(f));
            }
        }

        // 3. Per selected file, order items by (tier, original index) and allocate
        //    round-robin so one huge file cannot starve the rest of the repo.
        let queues: Vec<Vec<usize>> = active_files
            .iter()
            .map(|&fi| {
                let mut idxs: Vec<usize> = (0..self.files[fi].items.len()).collect();
                idxs.sort_by_key(|&ii| (item_tier(&self.files[fi].items[ii]), ii));
                idxs
            })
            .collect();
        let mut cursors: Vec<usize> = vec![0; active_files.len()];
        let mut kept: Vec<Vec<usize>> = vec![Vec::new(); active_files.len()];

        loop {
            let mut progressed = false;
            for pos in 0..active_files.len() {
                let fi = active_files[pos];
                while cursors[pos] < queues[pos].len() {
                    let ii = queues[pos][cursors[pos]];
                    cursors[pos] += 1;
                    let cost = item_bytes(&self.files[fi].items[ii]);
                    if cost <= remaining || kept[pos].is_empty() {
                        remaining = remaining.saturating_sub(cost);
                        kept[pos].push(ii);
                        progressed = true;
                        break;
                    }
                }
            }
            if !progressed {
                break;
            }
        }

        // 4. Rebuild `self.files` in original path order, restoring line order per file.
        let mut keep_map: Vec<Option<Vec<usize>>> = vec![None; self.files.len()];
        for (pos, &fi) in active_files.iter().enumerate() {
            let mut ks = std::mem::take(&mut kept[pos]);
            ks.sort_unstable();
            keep_map[fi] = Some(ks);
        }
        let mut new_files = Vec::with_capacity(active_files.len());
        let mut new_total = 0usize;
        for (fi, mut f) in self.files.drain(..).enumerate() {
            if let Some(ks) = keep_map[fi].take() {
                let orig = f.items.len();
                let mut picked = Vec::with_capacity(ks.len());
                let mut items = std::mem::take(&mut f.items);
                let mut mask = vec![false; orig];
                for idx in ks {
                    mask[idx] = true;
                }
                for (idx, it) in items.drain(..).enumerate() {
                    if mask[idx] {
                        picked.push(it);
                    }
                }
                f.omitted_items += orig - picked.len();
                new_total += picked.len();
                f.items = picked;
                new_files.push(f);
            } else {
                self.omitted_files += 1;
            }
        }
        self.files = new_files;
        self.total_items = new_total;
        self.truncated = true;
    }

    fn failure(status: Status, message: String, elapsed_ms: f64) -> Self {
        OutlineResponse {
            status,
            files: Vec::new(),
            total_items: 0,
            truncated: false,
            omitted_files: 0,
            error: Some(ErrorInfo { message, pos: None }),
            elapsed_ms,
        }
    }
}

fn header_bytes(f: &FileOutline) -> usize {
    f.path.len() + 24
}

fn item_bytes(it: &OutlineItem) -> usize {
    let body = it
        .signature
        .as_ref()
        .map(|s| s.len())
        .unwrap_or_else(|| it.name.len() + it.detail.as_ref().map_or(0, |d| d.len() + 4));
    it.depth * 2 + 16 + body + 12
}

fn item_tier(it: &OutlineItem) -> u8 {
    let is_test_name = it.name.starts_with("test_") || it.name.ends_with("_test");
    if is_test_name {
        return 3;
    }
    match it.kind.as_str() {
        "struct" | "class" | "interface" | "trait" | "enum" | "service" | "message" | "record"
        | "object" | "module" | "namespace" | "table" | "impl" => 0,
        "function" | "method" | "rpc" | "heading" | "view" if it.depth == 0 => 1,
        "function" | "method" | "rpc" | "heading" => 2,
        _ => 3,
    }
}

fn byte_to_line(line_starts: &[usize], byte_off: usize) -> usize {
    match line_starts.binary_search(&byte_off) {
        Ok(idx) => idx + 1,
        Err(idx) => idx.max(1),
    }
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars).collect();
        out.push_str("...");
        out
    }
}

fn extract_code_outline(path: &Path, bytes: &[u8]) -> Option<FileOutline> {
    if !code::ENABLED || !code::supports_path(path) {
        return None;
    }
    let spans = code::extract_symbols(path, bytes)?;
    let mut line_starts = vec![0usize];
    for pos in memchr::memchr_iter(b'\n', bytes) {
        line_starts.push(pos + 1);
    }
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text.lines().collect();

    let mut items = Vec::with_capacity(spans.len());
    for (idx, sp) in spans.iter().enumerate() {
        let Some(name) = &sp.name else { continue };
        let depth = spans
            .iter()
            .enumerate()
            .filter(|&(j, other)| {
                j != idx
                    && other.start <= sp.start
                    && sp.end <= other.end
                    && (other.start, other.end) != (sp.start, sp.end)
            })
            .count();
        let sl = byte_to_line(&line_starts, sp.start);
        let el = byte_to_line(&line_starts, sp.end.saturating_sub(1).max(sp.start));
        let decl_line = byte_to_line(&line_starts, sp.name_start);
        // Several declarations on one line (`class K { fun m() {} }`): each
        // shows only its own text, not the whole line again.
        let shares_line = sl == decl_line
            && spans.iter().any(|o| {
                (o.start, o.end) != (sp.start, sp.end)
                    && o.name.is_some()
                    && byte_to_line(&line_starts, o.name_start) == decl_line
            });
        let sig = if shares_line {
            let line_end = line_starts.get(decl_line).map_or(bytes.len(), |e| e - 1);
            let own = String::from_utf8_lossy(&bytes[sp.start..sp.end.min(line_end)]);
            Some(truncate_chars(own.trim().trim_end_matches('{').trim(), 120))
        } else {
            lines.get(decl_line.saturating_sub(1)).map(|l| {
                let cleaned = l.trim().trim_end_matches('{').trim();
                truncate_chars(cleaned, 120)
            })
        };
        items.push(OutlineItem {
            kind: sp.kind.to_string(),
            name: name.clone(),
            depth,
            start_line: Some(sl),
            end_line: Some(el),
            signature: sig,
            detail: None,
        });
    }

    Some(FileOutline {
        path: String::new(),
        file_type: FileType::Code,
        total_lines: Some(lines.len()),
        items,
        omitted_items: 0,
    })
}

fn extract_markdown_outline(bytes: &[u8]) -> FileOutline {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text.lines().collect();
    let mut items = Vec::new();
    let mut in_fence = false;

    for (idx, &raw) in lines.iter().enumerate() {
        let trimmed = raw.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) {
            let rest = &trimmed[hashes..];
            if rest.starts_with(' ') || rest.starts_with('\t') {
                let title = rest.trim().trim_end_matches('#').trim();
                if !title.is_empty() {
                    items.push(OutlineItem {
                        kind: format!("h{hashes}"),
                        name: truncate_chars(title, 120),
                        depth: hashes - 1,
                        start_line: Some(idx + 1),
                        end_line: None,
                        signature: None,
                        detail: None,
                    });
                }
            }
        }
    }

    FileOutline {
        path: String::new(),
        file_type: FileType::Document,
        total_lines: Some(lines.len()),
        items,
        omitted_items: 0,
    }
}

fn extract_single_file(path: &Path, rel: String, ocr: bool) -> Option<FileOutline> {
    if let Some(meta_items) = adapters::inspect_container(path) {
        let ft = FileType::from_path(path);
        let items = meta_items
            .into_iter()
            .map(|m| OutlineItem {
                kind: m.kind.to_string(),
                name: m.name,
                depth: 0,
                start_line: None,
                end_line: None,
                signature: None,
                detail: m.detail,
            })
            .collect();
        return Some(FileOutline {
            path: rel,
            file_type: ft,
            total_lines: None,
            items,
            omitted_items: 0,
        });
    }

    let data = content::load_searchable(path, ocr).ok()??;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if matches!(ext.as_str(), "md" | "markdown" | "mdx") {
        let mut fo = extract_markdown_outline(&data);
        fo.path = rel;
        return Some(fo);
    }

    if let Some(mut fo) = extract_code_outline(path, &data) {
        fo.path = rel;
        return Some(fo);
    }

    // Adapted documents (PDF, PPTX, DOCX, HWP, HWPX, EPUB) or plain text with headings/markers.
    let text = String::from_utf8_lossy(&data);
    let lines: Vec<&str> = text.lines().collect();
    let mut items = Vec::new();
    for (idx, &ln) in lines.iter().enumerate() {
        let t = ln.trim();
        if (t.starts_with("[Page ") || t.starts_with("[Slide ")) && t.ends_with(']') {
            let preview = lines[(idx + 1)..lines.len().min(idx + 5)]
                .iter()
                .map(|s| s.trim())
                .find(|s| !s.is_empty())
                .map(|s| truncate_chars(s, 90));
            items.push(OutlineItem {
                kind: if t.starts_with("[Page") {
                    "page".into()
                } else {
                    "slide".into()
                },
                name: t.trim_matches(['[', ']']).to_string(),
                depth: 0,
                start_line: Some(idx + 1),
                end_line: None,
                signature: None,
                detail: preview,
            });
        }
    }

    // For generic documents without [Page]/[Slide] markers, surface concise numbered/section headings.
    if items.is_empty() && FileType::from_path(path) == FileType::Document {
        for (idx, &ln) in lines.iter().enumerate() {
            let t = ln.trim();
            if t.is_empty() || t.chars().count() > 80 {
                continue;
            }
            let looks_heading = t.starts_with('#')
                || t.starts_with("제")
                || (t.chars().next().is_some_and(|c| c.is_ascii_digit())
                    && (t.contains(". ") || t.contains("장 ") || t.contains("절 ")));
            if looks_heading {
                items.push(OutlineItem {
                    kind: "section".into(),
                    name: truncate_chars(t, 90),
                    depth: 0,
                    start_line: Some(idx + 1),
                    end_line: None,
                    signature: None,
                    detail: None,
                });
                if items.len() >= 50 {
                    break;
                }
            }
        }
    }

    Some(FileOutline {
        path: rel,
        file_type: FileType::from_path(path),
        total_lines: Some(lines.len()),
        items,
        omitted_items: 0,
    })
}

pub fn build_outline(opts: &OutlineOptions) -> OutlineResponse {
    let mut r = build_outline_raw(opts);
    for f in &mut r.files {
        f.path = crate::walk::display_path(&opts.path, &f.path);
    }
    r
}

fn build_outline_raw(opts: &OutlineOptions) -> OutlineResponse {
    let t0 = Instant::now();
    if !opts.path.exists() {
        return OutlineResponse::failure(
            Status::InvalidQuery,
            format!("path not found: `{}`", opts.path.display()),
            ms(t0),
        );
    }

    let targets: Vec<(PathBuf, String)> = if opts.path.is_file() {
        let rel = opts.path.to_string_lossy().into_owned();
        vec![(opts.path.clone(), rel)]
    } else {
        let filters = Filters {
            exts: opts
                .exts
                .iter()
                .map(|e| e.trim_start_matches('.').to_ascii_lowercase())
                .filter(|e| !e.is_empty())
                .collect(),
            ..Filters::default()
        };
        let ff = match FileFilter::new(&filters) {
            Ok(f) => f,
            Err(e) => return OutlineResponse::failure(Status::InvalidQuery, e, ms(t0)),
        };

        let mut b = WalkBuilder::new(&opts.path);
        let ig = !opts.walk.no_ignore;
        b.hidden(!opts.walk.hidden)
            .ignore(ig)
            .git_ignore(ig)
            .git_global(ig)
            .git_exclude(ig)
            .parents(ig)
            .max_depth(opts.max_depth)
            .filter_entry(|e| e.file_name() != crate::index::DIR_NAME);

        let mut list = Vec::new();
        for res in b.build() {
            let Ok(ent) = res else { continue };
            if !ent.file_type().is_some_and(|t| t.is_file()) {
                continue;
            }
            let rel = rel_path(&opts.path, ent.path());
            if ff.accepts(&rel) {
                list.push((ent.path().to_path_buf(), rel));
            }
        }
        list.sort_by(|a, b| a.1.cmp(&b.1));
        list
    };

    let mut files: Vec<FileOutline> = targets
        .par_iter()
        .with_max_len(1) // one file per job: big files cluster in path order
        .filter_map(|(p, rel)| extract_single_file(p, rel.clone(), opts.ocr))
        .filter(|fo| opts.path.is_file() || !fo.items.is_empty())
        .collect();

    let mut truncated = false;
    if let Some(lim) = opts.limit {
        if files.len() > lim {
            files.truncate(lim);
            truncated = true;
        }
    }

    let total_items: usize = files.iter().map(|f| f.items.len()).sum();
    OutlineResponse {
        status: if files.is_empty()
            || (opts.path.is_file() && total_items == 0 && files[0].total_lines == Some(0))
        {
            Status::Empty
        } else {
            Status::Complete
        },
        files,
        total_items,
        truncated,
        omitted_files: 0,
        error: None,
        elapsed_ms: ms(t0),
    }
}

pub fn print_outline_human(resp: &OutlineResponse, w: &mut impl Write) -> io::Result<()> {
    if let Some(err) = &resp.error {
        eprintln!("error: {}", err.message);
        return Ok(());
    }
    for (fi, f) in resp.files.iter().enumerate() {
        if fi > 0 {
            writeln!(w)?;
        }
        let lines_note = f
            .total_lines
            .map(|n| format!(" ({n} lines)"))
            .unwrap_or_default();
        writeln!(w, "{} [{}]{}", f.path, f.file_type.name(), lines_note)?;
        if f.items.is_empty() {
            writeln!(w, "  (no structural outline items detected)")?;
            continue;
        }
        for it in &f.items {
            let indent = "  ".repeat(it.depth + 1);
            let loc = match (it.start_line, it.end_line) {
                (Some(s), Some(e)) if e > s => format!(" [L{s}-L{e}]"),
                (Some(s), _) => format!(" [L{s}]"),
                _ => String::new(),
            };
            if let Some(sig) = &it.signature {
                writeln!(w, "{indent}{:<9} {sig}{loc}", it.kind)?;
            } else if let Some(det) = &it.detail {
                writeln!(w, "{indent}{:<9} {}{loc} — {det}", it.kind, it.name)?;
            } else {
                writeln!(w, "{indent}{:<9} {}{loc}", it.kind, it.name)?;
            }
        }
        if f.omitted_items > 0 {
            writeln!(
                w,
                "  ... (+{} more items omitted by --budget-tokens)",
                f.omitted_items
            )?;
        }
    }
    if resp.omitted_files > 0 {
        writeln!(
            w,
            "\n... (+{} more files omitted by --budget-tokens; narrow PATH or raise --budget-tokens)",
            resp.omitted_files
        )?;
    }
    Ok(())
}

fn ms(t0: Instant) -> f64 {
    t0.elapsed().as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_item(kind: &str, name: &str, depth: usize) -> OutlineItem {
        OutlineItem {
            kind: kind.into(),
            name: name.into(),
            depth,
            start_line: Some(1),
            end_line: Some(10),
            signature: Some(format!("{kind} {name}()")),
            detail: None,
        }
    }

    #[test]
    fn budget_tokens_prefers_types_and_non_test_files() {
        let mut resp = OutlineResponse {
            status: Status::Complete,
            files: vec![
                FileOutline {
                    path: "tests/big_test.rs".into(),
                    file_type: FileType::Code,
                    total_lines: Some(200),
                    items: (0..10)
                        .map(|i| make_item("function", &format!("test_case_{i}"), 0))
                        .collect(),
                    omitted_items: 0,
                },
                FileOutline {
                    path: "src/core.rs".into(),
                    file_type: FileType::Code,
                    total_lines: Some(100),
                    items: vec![
                        make_item("struct", "Engine", 0),
                        make_item("function", "run", 0),
                        make_item("function", "test_internal", 0),
                        make_item("key", "detail_a", 1),
                    ],
                    omitted_items: 0,
                },
                FileOutline {
                    path: "src/empty.rs".into(),
                    file_type: FileType::Code,
                    total_lines: Some(5),
                    items: vec![],
                    omitted_items: 0,
                },
            ],
            total_items: 14,
            truncated: false,
            omitted_files: 0,
            error: None,
            elapsed_ms: 0.0,
        };

        resp.apply_budget(55);
        assert!(resp.truncated);
        // Empty file dropped; src/core.rs preserved with its top-level struct/fn first.
        let core = resp
            .files
            .iter()
            .find(|f| f.path == "src/core.rs")
            .expect("core.rs should be kept");
        assert!(core.items.iter().any(|i| i.name == "Engine"));
        assert!(resp.omitted_files >= 1);
    }
}
