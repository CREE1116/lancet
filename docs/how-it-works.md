# How it works

[한국어](./how-it-works.ko.md) · The README has the three-line version. Deeper: [design article](./lancet-design.md), [architecture](./ARCHITECTURE.md).


### 1 · Lightweight document-level trigram index (`LANCET05` LSM)

<p align="center"><img src="assets/index-lifecycle.svg" width="100%" alt="Working tree compared by mtime, size, ctime and inode; new files go to immutable mmap segments with tombstones; small segments are merged by tiered compaction. Linux v6.12: 3.29 s cold build, 406 MB peak RAM, 172 MB index (12.2%), 123 ms no-op sync, 15 segments."></p>

- **Document-level, not positional.** Instead of storing every byte offset (which balloons Zoekt to <!--b:zoekt_x-->2.1–2.8×<!--/b--> the source tree), `LANCET05` stores only file-level trigram postings — **<!--b:idx_pct-->10–30%<!--/b--> of corpus size** (<!--b:foot_size-->9–24×<!--/b--> smaller than Zoekt) and **<!--b:foot_build-->3–19×<!--/b--> faster to build**. Trigrams are case-folded, so one key serves case-insensitive searches; a trigram holding an ASCII capital also gets an exact-case key, so a case-sensitive `PM_RESUME` isn't narrowed by `res`, `sum`, `ume` alone (Linux: 3,283 candidate files → 283).
- **Zero-copy mmap segments & bounded-RAM LSM.** Opening an index reads a 40-byte header on an `mmap`'d segment with zero lookup allocations; line numbers are computed only for matching spans. Changed files append to immutable segments with tombstones and merge via tiered compaction, reusing build buffers to keep a Linux-kernel cold build at **406 MB peak RAM**.

### 2 · Sound candidate filtering & exact re-verification

- **Conservative trigram lower bounds.** Every search pattern (a literal, a regex HIR, the literals of an AST pattern) compiles into a boolean trigram formula (`Req`) that every match must satisfy. Posting lists are intersected rarest-first (skipping ultra-common trigrams present in > 85% of files); the formula is sound, so the index narrows files without ever dropping a match.
- **Full-scan evaluator on every candidate.** Surviving files — plus any file whose `(mtime, size, ctime, inode)` or racy-timestamp window changed since indexing — are checked by the exact same evaluator a full scan uses. Indexed output is **byte-identical to ripgrep** across all 8 corpora.

### 3 · Multi-agent concurrent edits & patch safety

<p align="center"><img src="assets/concurrent-edit.svg" width="100%" alt="Concurrent edits and patch safety protocol: two agents read rev 9f3a, serialize under an exclusive OS file lock checking inode, rev CAS, Tree-sitter syntax gate, and identity-preserving atomic write; winner returns rev_after, loser writes 0 bytes and gets conflict to retry; 0 of 800 updates lost vs 600 of 800 without lock."></p>

- **Optimistic concurrency (`rev` CAS + exclusive lock).** Every `read` returns a `rev` (XXH3-64 of the exact file bytes). `edit --rev --apply`, `ast --rewrite --apply`, and `patch --apply` acquire an exclusive file lock, verify both the `inode` (catching rename-overs) and `rev`, and commit only if nothing changed. Race losers receive `conflict` (exit 2) with **0 bytes written** and retry cleanly; winners return `rev_after` to chain edits without re-reading.
- **Multi-hunk & multi-file atomicity.** `--edits` applies all hunks in one file using their original line coordinates; `patch --apply` pre-verifies every file before writing and rolls back already-written files if a concurrent writer wins mid-apply. That rollback is best effort, not crash-atomic: a crash or power loss in the middle of a multi-file patch can leave some files written.
- **Syntax gate & file identity.** Tree-sitter parses before and after the edit and refuses any change that creates a net increase in syntax errors. Writes follow symlinks (keeping the link), rewrite multiply hard-linked files in place, and preserve permissions, owner, and group where the OS allows. Ordinary writes are crash-safe (temp file, fsync, atomic rename, directory fsync); the in-place rewrite of a hard-linked file is not — a crash mid-write can leave it partial.

### 4 · 3-stage AST literal prefiltering & bounded `$$$`

- **Skip parsing non-matching files and subtrees.** Pattern identifiers (a) prune files via the trigram index, (b) gate Tree-sitter parsing behind a SIMD `memmem` check, and (c) skip every AST subtree that lacks them before matching a precompiled `u16 kind_id` pattern tree.
- **Bounded `$$$` backtracking.** Multi-wildcard captures are memoized with a per-node step budget so pathological patterns on large calls finish in ~0.03 s or fail cleanly with a warning instead of hanging.

**Exactness & platform caveats.** Malformed queries, unknown flags, and unparseable patterns fail with exact diagnostics instead of guessing; `--rewrite`, `edit`, and `patch` never touch disk without `--apply`; `--apply` refuses to combine with `--limit` (no partial rewrites). Freshness checks `mtime`, `size`, `ctime`, `inode`, and the filesystem timestamp-granularity window; on Windows, where Rust's stdlib exposes no `ctime` or `inode`, an edit that preserves byte size *and* restores the old `mtime` requires `lancet index` or `--no-index`.

### What the freshness check can miss

Auto mode (the default) re-reads any file whose `(mtime, size, ctime, inode)` changed since indexing, or that was written within the filesystem's timestamp granularity of the last sync. That catches ordinary edits, `git checkout`/`git stash` (files are rewritten, so mtime and ctime move), and tools that restore the old mtime (`cp -p`, `tar -x`, `rsync -t`), because ctime still changes. It can miss:

- **Windows:** Rust's standard library exposes no ctime or inode there, so an edit that keeps the byte size *and* restores the old mtime looks unchanged.
- **Filesystems without real ctime/inode** (some network, FUSE and FAT mounts report fixed or recycled values): the same case as Windows. If the client and server clocks disagree, the racy-timestamp window can also be too short.
- **`--trust-index`**, by design: it answers from the index without checking the disk.

In those cases run `lancet index` after the change, or use `--no-index`.
