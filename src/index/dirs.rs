//! `dirs.txt`: what an Auto search needs to know the indexed walk is still the
//! walk it would do now, without walking.
//!
//! A directory's mtime changes whenever an entry is added, removed or renamed in
//! it, so a search stats the indexed files (edits in place) and the directories
//! the indexing walk visited (new, deleted and renamed files), and lists only the
//! directories that changed. What decides *which* files a walk visits — ignore
//! files inside the tree and above it, git's exclude file and global excludes —
//! is recorded too: if any of those changed, the search walks as before.
//!
//! The file is written before the manifest and both carry the same generation,
//! so a crash between the two leaves a pair that doesn't match (and a full walk).

use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

const FILE: &str = "dirs.txt";
/// Version 1 has no `S` lines: which non-regular entries the walk saw is unknown.
const MAGIC_V1: &str = "lancet-dirs 1";
const MAGIC: &str = "lancet-dirs 2";
/// Ignore files the shared walker reads in every directory (`.fdignore` for `lancet fd`).
pub const IGNORE_NAMES: [&str; 4] = [".gitignore", ".ignore", ".rgignore", ".fdignore"];
/// Entries whose appearance in a directory changes what the walk visits below it.
pub const RULE_NAMES: [&str; 5] = [".gitignore", ".ignore", ".rgignore", ".fdignore", ".git"];

/// `(mtime_ns, size, ino)` of a file, or `None` if it didn't exist.
pub type Stamp = Option<(u64, u64, u64)>;

pub struct DirState {
    /// Directories the indexing walk visited, root-relative (`""` is the root), sorted.
    pub dirs: Vec<(String, u64)>,
    /// A directory stamped at or after this may have changed within the same tick.
    pub cutoff_ns: u64,
    /// Files outside the visited directories' entries whose change would change the walk.
    pub watched: Vec<(PathBuf, Stamp)>,
    /// Entries the walk saw that are neither regular files nor directories (symlinks
    /// and the like), root-relative, with fd's kind name. `None`: not recorded.
    pub specials: Option<Vec<(String, String)>>,
}

pub fn stamp(p: &Path) -> Stamp {
    let m = fs::symlink_metadata(p).ok()?;
    Some((
        crate::walk::mtime_ns(&m),
        m.len(),
        crate::walk::change_stamp(&m).1,
    ))
}

/// The files besides each visited directory's own ignore files that decide what a
/// walk of `root` visits: ignore files and `.git` in every directory above it, the
/// repository's exclude file, and git's global excludes and the config naming them.
/// `None` when the walk depends on something not tracked here (a `.git` file, as in
/// worktrees and submodules, points elsewhere).
pub fn watched_paths(root: &Path, visited_ignore_files: &[PathBuf]) -> Option<Vec<PathBuf>> {
    let abs = fs::canonicalize(root).ok()?;
    // Absolute, so a search started from another directory checks the same files.
    let mut out: Vec<PathBuf> = visited_ignore_files
        .iter()
        .map(|p| {
            p.strip_prefix(root)
                .map_or_else(|_| p.clone(), |r| abs.join(r))
        })
        .collect();
    let mut repo = None;
    for (i, dir) in abs.ancestors().enumerate() {
        let git = dir.join(".git");
        if i > 0 {
            out.extend(IGNORE_NAMES.iter().map(|n| dir.join(n)));
            out.push(git.clone());
        }
        if repo.is_none() {
            match fs::symlink_metadata(&git) {
                Ok(m) if m.is_dir() => repo = Some(git),
                Ok(_) => return None,
                Err(_) => {}
            }
        }
    }
    if let Some(git) = repo {
        out.push(git.join("info").join("exclude"));
        out.push(git.join("config"));
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|h| h.join(".config")));
    if let Some(h) = &home {
        out.push(h.join(".gitconfig"));
    }
    if let Some(x) = &xdg {
        out.push(x.join("git").join("config"));
        out.push(x.join("git").join("ignore"));
    }
    if let Some(p) = ignore::gitignore::gitconfig_excludes_path() {
        out.push(p);
    }
    out.sort();
    out.dedup();
    Some(out)
}

/// Write `dirs.txt` for an index of `root` just synced. `None` for `watched`
/// removes the file instead: such an index is always checked by walking.
pub fn write(
    index_dir: &Path,
    gen: u64,
    cutoff_ns: u64,
    dirs: &[(String, u64)],
    specials: &[(String, &str)],
    watched: Option<&[PathBuf]>,
) -> Result<()> {
    let path = index_dir.join(FILE);
    let Some(watched) = watched else {
        let _ = fs::remove_file(&path);
        return Ok(());
    };
    let mut s = String::with_capacity(64 + dirs.len() * 48);
    use std::fmt::Write;
    let _ = writeln!(s, "{MAGIC}\n{gen}\n{cutoff_ns}");
    for p in watched {
        match stamp(p) {
            Some((m, n, i)) => {
                let _ = writeln!(s, "W {m} {n} {i} {}", p.display());
            }
            None => {
                let _ = writeln!(s, "W - - - {}", p.display());
            }
        }
    }
    for (rel, m) in dirs {
        let _ = writeln!(s, "D {m} {rel}");
    }
    for (rel, kind) in specials {
        let _ = writeln!(s, "S {kind} {rel}");
    }
    let tmp = index_dir.join(format!("{FILE}.tmp"));
    fs::write(&tmp, s)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

/// The state recorded with generation `gen`, if it is there and readable.
pub fn load(index_dir: &Path, gen: u64) -> Option<DirState> {
    let s = fs::read_to_string(index_dir.join(FILE)).ok()?;
    let mut lines = s.lines();
    let v1 = match lines.next()? {
        MAGIC => false,
        MAGIC_V1 => true,
        _ => return None,
    };
    if lines.next()?.parse::<u64>().ok()? != gen {
        return None;
    }
    let cutoff_ns = lines.next()?.parse().ok()?;
    let mut st = DirState {
        dirs: Vec::new(),
        cutoff_ns,
        watched: Vec::new(),
        specials: (!v1).then(Vec::new),
    };
    for line in lines {
        if let Some(rest) = line.strip_prefix("S ") {
            let (kind, rel) = rest.split_once(' ')?;
            st.specials
                .as_mut()?
                .push((rel.to_string(), kind.to_string()));
        } else if let Some(rest) = line.strip_prefix("D ") {
            let (m, rel) = rest.split_once(' ')?;
            st.dirs.push((rel.to_string(), m.parse().ok()?));
        } else {
            let rest = line.strip_prefix("W ")?;
            let mut f = rest.splitn(4, ' ');
            let (m, n, i, p) = (f.next()?, f.next()?, f.next()?, f.next()?);
            let stamp = if m == "-" {
                None
            } else {
                Some((m.parse().ok()?, n.parse().ok()?, i.parse().ok()?))
            };
            st.watched.push((PathBuf::from(p), stamp));
        }
    }
    st.dirs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    Some(st)
}

impl DirState {
    /// An ignore file named one of `names` exists among those the walk depends on.
    pub fn has_rule_file(&self, names: &[&str]) -> bool {
        self.watched.iter().any(|(p, s)| {
            s.is_some() && p.file_name().is_some_and(|n| names.iter().any(|w| n == *w))
        })
    }

    /// Nothing that decides which files the walk visits has changed.
    pub fn rules_unchanged(&self) -> bool {
        self.watched.iter().all(|(p, s)| {
            // git rewrites files inside `.git` all the time; only its presence matters.
            if p.file_name().is_some_and(|n| n == ".git") {
                stamp(p).is_some() == s.is_some()
            } else {
                stamp(p) == *s
            }
        })
    }

    /// `dir` holds an ignore file or `.git` that wasn't recorded: it appeared since
    /// indexing (the directory's mtime changed), and may hide files the index holds.
    pub fn new_rules_in(&self, dir: &Path) -> bool {
        let Ok(dir) = fs::canonicalize(dir) else {
            return false;
        };
        RULE_NAMES.iter().any(|n| {
            let p = dir.join(n);
            p.exists() && !self.is_watched(&p)
        })
    }

    fn is_watched(&self, p: &Path) -> bool {
        self.watched.iter().any(|(w, s)| s.is_some() && w == p)
    }

    pub fn has_dir(&self, rel: &str) -> bool {
        self.dirs
            .binary_search_by(|(d, _)| d.as_str().cmp(rel))
            .is_ok()
    }

    /// The directory may have gained, lost or renamed an entry since indexing.
    pub fn dir_changed(&self, recorded_mtime: u64, now: Option<u64>) -> bool {
        match now {
            Some(m) => m != recorded_mtime || m >= self.cutoff_ns,
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_rejects_another_generation() {
        let d = tempfile::tempdir().unwrap();
        let watched_file = d.path().join("w.gitignore");
        fs::write(&watched_file, "x\n").unwrap();
        let missing = d.path().join("absent");
        let dirs = vec![("".to_string(), 5), ("a b/c".to_string(), 7)];
        write(
            d.path(),
            42,
            100,
            &dirs,
            &[("a b/l".to_string(), "symlink")],
            Some(&[watched_file.clone(), missing]),
        )
        .unwrap();
        assert!(load(d.path(), 41).is_none());
        let st = load(d.path(), 42).unwrap();
        assert_eq!(st.dirs, dirs);
        assert_eq!(
            st.specials,
            Some(vec![("a b/l".to_string(), "symlink".to_string())])
        );
        assert!(st.has_dir("a b/c") && !st.has_dir("a"));
        assert!(st.rules_unchanged());
        fs::write(d.path().join("absent"), "now here").unwrap();
        assert!(!st.rules_unchanged());
        assert!(!st.dir_changed(7, Some(7)));
        assert!(st.dir_changed(7, Some(8)));
        assert!(
            st.dir_changed(100, Some(100)),
            "racy: stamped at the cutoff"
        );
        assert!(st.dir_changed(7, None));
    }
}
