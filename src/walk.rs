//! Directory traversal (ripgrep's `ignore` crate: .gitignore, hidden files,
//! no symlink following) plus file-level filters.

use crate::query::{FileType, Filters};
use globset::{Glob, GlobSet, GlobSetBuilder};
use ignore::{WalkBuilder, WalkState};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

#[derive(Clone, Debug, Default)]
pub struct WalkOpts {
    pub hidden: bool,
    pub no_ignore: bool,
    /// 0 = automatic.
    pub threads: usize,
    pub follow: bool,
    pub max_depth: Option<usize>,
    pub max_filesize: Option<u64>,
    /// ripgrep's finer ignore controls (`--ignore-file`, `--no-ignore-vcs`, …).
    pub ignore: IgnoreOpts,
    /// `--one-file-system`: don't cross into other file systems.
    pub one_file_system: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IgnoreOpts {
    /// `--ignore-file`: extra gitignore-format files (applied even with `--no-ignore`).
    pub files: Vec<PathBuf>,
    pub no_vcs: bool,
    pub no_dot: bool,
    pub no_parent: bool,
    pub no_global: bool,
    pub no_exclude: bool,
    pub no_files: bool,
    pub no_require_git: bool,
    /// `--ignore-file-case-insensitive`: ignore-file globs match case-insensitively.
    pub case_insensitive: bool,
}

impl IgnoreOpts {
    pub fn is_default(&self) -> bool {
        *self == IgnoreOpts::default()
    }
}

#[derive(Clone, Debug)]
pub struct FileEntry {
    pub path: PathBuf,
    /// Path relative to the search root, `/`-separated.
    pub rel: String,
    pub size: u64,
    pub mtime_ns: u64,
    /// Status-change time; unlike mtime it cannot be set back by `cp -p`, `tar`,
    /// `rsync -t` or `touch -r`. 0 where the platform has none (Windows).
    pub ctime_ns: u64,
    /// Inode number (0 where unavailable).
    pub ino: u64,
}

pub struct FileFilter {
    types: Vec<FileType>,
    exts: Vec<String>,
    globs: Option<GlobSet>,
    /// `--path '!glob'`: files these match are left out.
    not_globs: Option<GlobSet>,
    /// ripgrep `-g/--iglob` semantics (whitelist / `!` negation / directory globs).
    overrides: Option<ignore::overrides::Override>,
    /// ripgrep `-t/-T` file types (ripgrep's default definitions).
    rg_types: Option<ignore::types::Types>,
    /// `-t` selected a type: like a whitelist glob, it admits hidden files.
    rg_select: bool,
}

impl FileFilter {
    /// A `-g` glob that whitelists files: like ripgrep, it overrides the hidden and
    /// ignore rules, so it can add files the default walk skips.
    pub fn whitelists(&self) -> bool {
        self.rg_select
            || self
                .overrides
                .as_ref()
                .is_some_and(|o| o.num_whitelists() > 0)
    }
}

fn has_glob_meta(s: &str) -> bool {
    s.contains(['*', '?', '[', '{'])
}

/// ripgrep's default file types plus `--type-add NAME:GLOB` (or `NAME:include:A,B`) definitions.
pub fn types_builder(
    type_clear: &[String],
    type_add: &[String],
) -> Result<ignore::types::TypesBuilder, String> {
    let mut b = ignore::types::TypesBuilder::new();
    b.add_defaults();
    for t in type_clear {
        b.clear(t);
    }
    for d in type_add {
        b.add_def(d).map_err(|e| e.to_string())?;
    }
    Ok(b)
}

impl FileFilter {
    pub fn all() -> Self {
        FileFilter {
            types: vec![],
            exts: vec![],
            globs: None,
            not_globs: None,
            overrides: None,
            rg_types: None,
            rg_select: false,
        }
    }

    /// ripgrep-style filter: `globs`/`iglobs` as `-g`/`--iglob` (relative to `root`),
    /// `select`/`negate` as `-t`/`-T` over ripgrep's default type definitions.
    pub fn rg(
        root: &Path,
        globs: &[String],
        iglobs: &[String],
        type_clear: &[String],
        type_add: &[String],
        select: &[String],
        negate: &[String],
    ) -> Result<Self, String> {
        let overrides = if globs.is_empty() && iglobs.is_empty() {
            None
        } else {
            let mut b = ignore::overrides::OverrideBuilder::new(root);
            for g in globs {
                b.add(g).map_err(|e| e.to_string())?;
            }
            b.case_insensitive(true).map_err(|e| e.to_string())?;
            for g in iglobs {
                b.add(g).map_err(|e| e.to_string())?;
            }
            Some(b.build().map_err(|e| e.to_string())?)
        };
        let rg_types = if select.is_empty() && negate.is_empty() {
            None
        } else {
            let mut b = types_builder(type_clear, type_add)?;
            for t in select {
                b.select(t);
            }
            for t in negate {
                b.negate(t);
            }
            Some(b.build().map_err(|e| e.to_string())?)
        };
        Ok(FileFilter {
            overrides,
            rg_types,
            rg_select: !select.is_empty(),
            ..FileFilter::all()
        })
    }

    pub fn new(f: &Filters) -> Result<Self, String> {
        // `--path GLOB` keeps matching files, `--path '!GLOB'` drops them; a plain
        // path (no glob characters) also covers everything below it.
        let set = |pats: Vec<&str>| -> Result<Option<GlobSet>, String> {
            if pats.is_empty() {
                return Ok(None);
            }
            let mut b = GlobSetBuilder::new();
            for p in pats {
                let p = p.trim_start_matches("./");
                b.add(Glob::new(p).map_err(|e| e.to_string())?);
                if !has_glob_meta(p) || p.ends_with('/') {
                    b.add(
                        Glob::new(&format!("{}/**", p.trim_end_matches('/')))
                            .map_err(|e| e.to_string())?,
                    );
                }
            }
            Ok(Some(b.build().map_err(|e| e.to_string())?))
        };
        let (not, yes): (Vec<&str>, Vec<&str>) = f
            .paths
            .iter()
            .map(String::as_str)
            .partition(|p| p.starts_with('!'));
        let globs = set(yes)?;
        let not_globs = set(not.into_iter().map(|p| &p[1..]).collect())?;
        Ok(FileFilter {
            types: f.types.clone(),
            exts: f.exts.clone(),
            globs,
            not_globs,
            overrides: None,
            rg_types: None,
            rg_select: false,
        })
    }

    /// Attach walker-level overrides and type filters (matching ripgrep's walker).
    pub fn apply_to(&self, b: &mut WalkBuilder) {
        if let Some(ov) = &self.overrides {
            b.overrides(ov.clone());
        }
        if let Some(t) = &self.rg_types {
            b.types(t.clone());
        }
    }

    pub fn accepts(&self, rel: &str) -> bool {
        let p = Path::new(rel);
        if !self.types.is_empty() && !self.types.contains(&FileType::from_path(p)) {
            return false;
        }
        if !self.exts.is_empty() {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !self.exts.contains(&ext) {
                return false;
            }
        }
        if let Some(g) = &self.globs {
            if !g.is_match(rel) {
                return false;
            }
        }
        if self.not_globs.as_ref().is_some_and(|g| g.is_match(rel)) {
            return false;
        }
        if let Some(ov) = &self.overrides {
            if ov.matched(p, false).is_ignore() {
                return false;
            }
            // Directory globs (`!target/`) exclude everything below, as in a walk.
            let mut a = p.parent();
            while let Some(d) = a.filter(|d| !d.as_os_str().is_empty()) {
                if ov.matched(d, true).is_ignore() {
                    return false;
                }
                a = d.parent();
            }
        }
        if let Some(t) = &self.rg_types {
            if t.matched(p, false).is_ignore() {
                return false;
            }
        }
        true
    }
}

/// `Some(message)` when a search root doesn't exist: an error, not "no results"
/// (a typo in a path must not look like an empty search).
pub fn missing_root(root: &Path) -> Option<String> {
    (!root.exists()).then(|| format!("{}: No such file or directory", root.display()))
}

/// How a path relative to the search root is shown to the caller: joined onto the
/// root they gave (as `rg` and `fd` do), so every command's output can be passed
/// straight to `read`, `edit` or `rename` from the same directory.
pub fn display_path(root: &Path, rel: &str) -> String {
    let given = root.to_string_lossy().replace('\\', "/");
    if root.is_file() {
        return given;
    }
    let base = given.trim_end_matches('/');
    match (base, rel) {
        ("" | ".", _) if !given.starts_with('/') => rel.to_string(),
        (_, "") => given,
        ("", _) => format!("/{rel}"),
        _ => format!("{base}/{rel}"),
    }
}

/// Re-points the `--- a/…` / `+++ b/…` headers of a unified diff made from a
/// root-relative path at the caller's path (see [`display_path`]).
pub fn display_diff(root: &Path, rel: &str, diff: &str) -> String {
    let shown = display_path(root, rel);
    if shown == rel {
        return diff.to_string();
    }
    let mut out = String::with_capacity(diff.len() + 2 * shown.len());
    for (i, line) in diff.split_inclusive('\n').enumerate() {
        match (i, line.strip_prefix("--- a/"), line.strip_prefix("+++ b/")) {
            (0, Some(_), _) => out.push_str(&format!("--- a/{shown}\n")),
            (1, _, Some(_)) => out.push_str(&format!("+++ b/{shown}\n")),
            _ => out.push_str(line),
        }
    }
    out
}

pub fn rel_path(root: &Path, path: &Path) -> String {
    rel_path_cow(root, path).into_owned()
}

/// Borrow `path` relative to `root` without allocating on Unix UTF-8 paths.
pub fn rel_path_cow<'a>(root: &Path, path: &'a Path) -> std::borrow::Cow<'a, str> {
    use std::borrow::Cow;
    let sub = match path.strip_prefix(root) {
        Ok(r) if !r.as_os_str().is_empty() => r,
        _ => match path.file_name() {
            Some(n) => Path::new(n),
            None => return Cow::Borrowed(""),
        },
    };
    #[cfg(not(windows))]
    if let Some(s) = sub.to_str() {
        return Cow::Borrowed(s);
    }
    match sub.to_string_lossy() {
        Cow::Borrowed(s) if !s.contains('\\') => Cow::Borrowed(s),
        other => Cow::Owned(other.replace('\\', "/")),
    }
}

/// `(ctime_ns, inode)`; zeros on platforms without them.
pub fn change_stamp(m: &std::fs::Metadata) -> (u64, u64) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let ct = (m.ctime().max(0) as u64)
            .saturating_mul(1_000_000_000)
            .saturating_add(m.ctime_nsec().max(0) as u64);
        (ct, m.ino())
    }
    #[cfg(not(unix))]
    {
        let _ = m;
        (0, 0)
    }
}

pub fn mtime_ns(m: &std::fs::Metadata) -> u64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

struct Flush<'a> {
    out: &'a Mutex<Vec<FileEntry>>,
    buf: Vec<FileEntry>,
}

impl Drop for Flush<'_> {
    fn drop(&mut self) {
        if let Ok(mut o) = self.out.lock() {
            o.append(&mut self.buf);
        }
    }
}

/// Walk `root`, returning accepted files sorted by relative path.
/// The walker every command shares: hidden files, ignore rules (ripgrep's
/// `.rgignore` included), symlinks, depth and size limits from `opts`, and the
/// index directory left out.
pub fn builder(root: &Path, opts: &WalkOpts) -> WalkBuilder {
    builder_with(root, opts, ".rgignore")
}

/// [`builder`] with another tool's ignore file in place of `.rgignore`
/// (`lancet fd` reads `.fdignore`, as fd does, and not `.rgignore`).
pub fn builder_with(root: &Path, opts: &WalkOpts, custom_ignore: &str) -> WalkBuilder {
    let mut b = WalkBuilder::new(root);
    let ig = !opts.no_ignore;
    let io = &opts.ignore;
    b.hidden(!opts.hidden)
        .ignore(ig && !io.no_dot)
        .git_ignore(ig && !io.no_vcs)
        .git_global(ig && !io.no_vcs && !io.no_global)
        .git_exclude(ig && !io.no_vcs && !io.no_exclude)
        .parents(ig && !io.no_parent)
        .require_git(!io.no_require_git)
        .ignore_case_insensitive(io.case_insensitive)
        .same_file_system(opts.one_file_system)
        .follow_links(opts.follow)
        .max_depth(opts.max_depth)
        .max_filesize(opts.max_filesize)
        .threads(opts.threads)
        .filter_entry(|e| e.file_name() != crate::index::DIR_NAME);
    if ig && !io.no_dot {
        b.add_custom_ignore_filename(custom_ignore);
    }
    if !io.no_files {
        for f in &io.files {
            if let Some(e) = b.add_ignore(f) {
                eprintln!("lancet: {}: {e}", f.display());
            }
        }
    }
    b
}

/// Walk `root` in parallel, invoking `visit(state, entry, rel, is_sym)` on every
/// accepted file. Return `WalkState::Quit` from `visit` to stop early.
pub fn visit_files<S: Send, Init, Visit>(
    root: &Path,
    opts: &WalkOpts,
    filter: &FileFilter,
    init: Init,
    visit: Visit,
) where
    Init: Fn() -> S + Sync,
    Visit: Fn(&mut S, &ignore::DirEntry, &str, bool) -> WalkState + Sync,
{
    visit_files_and_dirs(root, opts, filter, init, visit, |_, _, _| {}, |_, _, _| {});
}

/// [`visit_files`], also calling `on_dir(state, entry, rel)` for every directory
/// the walk enters (`rel` is `""` for `root` itself) and `on_other` for every entry
/// that is neither (a symlink not followed, a socket, ...).
#[allow(clippy::too_many_arguments)]
pub fn visit_files_and_dirs<S: Send, Init, Visit, OnDir, OnOther>(
    root: &Path,
    opts: &WalkOpts,
    filter: &FileFilter,
    init: Init,
    visit: Visit,
    on_dir: OnDir,
    on_other: OnOther,
) where
    Init: Fn() -> S + Sync,
    Visit: Fn(&mut S, &ignore::DirEntry, &str, bool) -> WalkState + Sync,
    OnDir: Fn(&mut S, &ignore::DirEntry, &str) + Sync,
    OnOther: Fn(&mut S, &ignore::DirEntry, &str) + Sync,
{
    let mut b = builder(root, opts);
    filter.apply_to(&mut b);
    let init = &init;
    let visit = &visit;
    let on_dir = &on_dir;
    let on_other = &on_other;
    b.build_parallel().run(|| {
        let mut state = init();
        Box::new(move |res| {
            let Ok(ent) = res else {
                return WalkState::Continue;
            };
            if ent.file_type().is_some_and(|t| t.is_dir()) {
                let rel = if ent.depth() == 0 {
                    std::borrow::Cow::Borrowed("")
                } else {
                    rel_path_cow(root, ent.path())
                };
                on_dir(&mut state, &ent, rel.as_ref());
                return WalkState::Continue;
            }
            let is_sym = ent.file_type().is_some_and(|t| t.is_symlink());
            let is_file = ent.file_type().is_some_and(|t| t.is_file())
                || (opts.follow
                    && is_sym
                    && std::fs::metadata(ent.path()).is_ok_and(|m| {
                        m.is_file() && opts.max_filesize.is_none_or(|max| m.len() <= max)
                    }));
            if !is_file {
                if ent.depth() > 0 {
                    on_other(&mut state, &ent, rel_path_cow(root, ent.path()).as_ref());
                }
                return WalkState::Continue;
            }
            let rel = rel_path_cow(root, ent.path());
            if !filter.accepts(rel.as_ref()) {
                return WalkState::Continue;
            }
            visit(&mut state, &ent, rel.as_ref(), is_sym)
        })
    });
}

/// Walk `root` and return accepted files without sorting (callers that sort by
/// their own display order avoid paying for two sorts).
pub fn walk_unsorted(
    root: &Path,
    opts: &WalkOpts,
    filter: &FileFilter,
    need_meta: bool,
) -> Vec<FileEntry> {
    let out: Mutex<Vec<FileEntry>> = Mutex::new(Vec::new());
    visit_files(
        root,
        opts,
        filter,
        || Flush {
            out: &out,
            buf: Vec::new(),
        },
        |g, ent, rel, is_sym| {
            let (size, mtime, (ctime, ino)) = if need_meta {
                let meta = if opts.follow && is_sym {
                    std::fs::metadata(ent.path())
                } else {
                    ent.metadata().map_err(std::io::Error::other)
                };
                match meta {
                    Ok(m) => (m.len(), mtime_ns(&m), change_stamp(&m)),
                    Err(_) => return WalkState::Continue,
                }
            } else {
                (0, 0, (0, 0))
            };
            g.buf.push(FileEntry {
                path: ent.path().to_path_buf(),
                rel: rel.to_string(),
                size,
                mtime_ns: mtime,
                ctime_ns: ctime,
                ino,
            });
            WalkState::Continue
        },
    );
    out.into_inner().unwrap()
}

/// What the index records about one walk: its files (sorted, with metadata), the
/// directories it entered with their mtimes, and the ignore files found in them.
pub struct WalkRecord {
    pub files: Vec<FileEntry>,
    pub dirs: Vec<(String, u64)>,
    pub ignore_files: Vec<PathBuf>,
    /// Entries that are neither regular files nor directories, with fd's kind name.
    pub specials: Vec<(String, &'static str)>,
}

pub fn walk_recorded(root: &Path, opts: &WalkOpts) -> WalkRecord {
    struct Sink<'a> {
        out: &'a Mutex<WalkRecord>,
        rec: WalkRecord,
    }
    impl Drop for Sink<'_> {
        fn drop(&mut self) {
            if let Ok(mut o) = self.out.lock() {
                o.files.append(&mut self.rec.files);
                o.dirs.append(&mut self.rec.dirs);
                o.ignore_files.append(&mut self.rec.ignore_files);
                o.specials.append(&mut self.rec.specials);
            }
        }
    }
    let empty = || WalkRecord {
        files: Vec::new(),
        dirs: Vec::new(),
        ignore_files: Vec::new(),
        specials: Vec::new(),
    };
    let out = Mutex::new(empty());
    visit_files_and_dirs(
        root,
        opts,
        &FileFilter::all(),
        || Sink {
            out: &out,
            rec: empty(),
        },
        |g, ent, rel, is_sym| {
            let meta = if opts.follow && is_sym {
                std::fs::metadata(ent.path())
            } else {
                ent.metadata().map_err(std::io::Error::other)
            };
            if let Ok(m) = meta {
                let (ctime, ino) = change_stamp(&m);
                g.rec.files.push(FileEntry {
                    path: ent.path().to_path_buf(),
                    rel: rel.to_string(),
                    size: m.len(),
                    mtime_ns: mtime_ns(&m),
                    ctime_ns: ctime,
                    ino,
                });
            }
            WalkState::Continue
        },
        |g, ent, rel| {
            let Ok(m) = std::fs::metadata(ent.path()) else {
                return;
            };
            g.rec.dirs.push((rel.to_string(), mtime_ns(&m)));
            for name in crate::index::dirs::RULE_NAMES {
                let p = ent.path().join(name);
                if p.exists() {
                    g.rec.ignore_files.push(p);
                }
            }
        },
        |g, ent, rel| {
            if let Some(ft) = ent.file_type() {
                g.rec.specials.push((rel.to_string(), kind_name(&ft)));
            }
        },
    );
    let mut rec = out.into_inner().unwrap();
    rec.files.sort_unstable_by(|a, b| a.rel.cmp(&b.rel));
    rec.specials.sort_unstable();
    rec
}

/// A kind name read back from the index, as the `&'static str` [`kind_name`] gives.
pub fn kind_name_str(kind: &str) -> &'static str {
    ["socket", "pipe", "block", "char", "symlink", "dir"]
        .into_iter()
        .find(|k| *k == kind)
        .unwrap_or("file")
}

/// fd's name for an entry's kind.
pub fn kind_name(ft: &std::fs::FileType) -> &'static str {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileTypeExt;
        if ft.is_socket() {
            return "socket";
        }
        if ft.is_fifo() {
            return "pipe";
        }
        if ft.is_block_device() {
            return "block";
        }
        if ft.is_char_device() {
            return "char";
        }
    }
    if ft.is_symlink() {
        "symlink"
    } else if ft.is_dir() {
        "dir"
    } else {
        "file"
    }
}

pub fn walk(root: &Path, opts: &WalkOpts, filter: &FileFilter, need_meta: bool) -> Vec<FileEntry> {
    let mut v = walk_unsorted(root, opts, filter, need_meta);
    v.sort_unstable_by(|a, b| a.rel.cmp(&b.rel));
    v
}
