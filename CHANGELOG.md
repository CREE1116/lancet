# Changelog

## Unreleased

### Speed

- **`lancet fd` answers from the index, and stays fresh.** A file added, removed or renamed changes its directory's mtime, so a listing stats the directories the index recorded (5,759 on the Linux tree, not its 87k files), trusts the indexed entries where nothing changed, and lists only the directories that did. Filters that read file metadata (`-S`, `--changed-*`, `-t x`, `-t e`, `-o`), `-L` and changed ignore rules still walk. M4 Pro, `lancet fd util` vs `fd util`: Linux 23 vs 83 ms, kubernetes 15 vs 72 ms, django 8 vs 46 ms. The index records symlinks and other special entries for this; an index from an older lancet walks until its next sync.

## 0.2.19 — 2026-12-09

### Speed

- **On Apple Silicon, lancet runs on the performance cores only** (unless `-j` says otherwise). Work is split evenly, so the efficiency cores finished last and every query waited for them. M4 Pro (8 + 4 cores), Linux tree: a rare literal 88 → 59 ms, `return` 627 → 490 ms; kubernetes 32 → 24 ms, django 13 → 9 ms. Intel Macs and Linux are unchanged.

## 0.2.18 — 2026-12-09

Republishes 0.2.17, whose macOS build never got a runner.

### Release

- **macOS binaries are built on an Intel runner** (both architectures), off the scarce arm64 pool.

## 0.2.17 — 2026-12-09

Tagged but never published; everything here ships in 0.2.18.

### Index

- **Indexing right after a clone or checkout no longer leaves the index slow**: files written in the last 100 ms before a sync are "racy" and re-read by every query; when hundreds are (django: ~1,300 after `git clone`), sync waits out the window and re-reads them once. Search on a just-cloned django: 110 ms → 10 ms; the index takes ~170 ms longer. Freshness is unchanged: nothing is trusted that wasn't re-read after its stamp.

### Release

- **The Apple Silicon binary is built in the x86_64 macOS job**, so a release no longer waits on a scarce macOS arm64 runner.

### Agents

- **`lancet agents uninstall` leaves nothing behind**: it also removes a lancet skill linked in by hand (the link only, never the checkout it points to) and Antigravity's lancet plugin directory once its hook and skill are gone (only if it holds nothing lancet didn't write).

### Library

- **`lancet::cli::fd_main`** runs `fd` alone, as `rg_main` does for `rg`. lancet-fd is built on it.

## 0.2.16 — 2026-12-09

Tagged but never published: its Apple Silicon build never got a runner. Everything here ships in 0.2.17.

### Fixes

- **`lancet rg` on Windows shows paths as ripgrep does**: walked paths use `\` (`src\a.rs`), joined onto the path as typed; `--path-separator` replaces both separators. Other commands still print `/`.

## 0.2.15 — 2026-12-09

### Faster

- **Indexed searches no longer walk the tree to stay fresh.** The index now records the directories its walk entered (with their mtimes) and the files that decide what a walk visits (ignore files in and above the tree, git's exclude file and global excludes). A search stats the indexed files and those directories and lists only directories whose mtime changed, which is where files were added, removed or renamed. Results are the same as before: if an ignore rule changed, or a new ignore file or `.git` appeared, the search walks as it used to. A rare literal on django went from 47 ms to 12 ms, kubernetes 78 → 30 ms, Linux 99 → 81 ms (Apple M4 Pro). Indexes built by older versions keep walking until the next `lancet index`.

### Fixes

- **Binary files met in a directory stop where ripgrep stops.** ripgrep reads a file in 64 KiB buffers and stops at the first buffer holding a NUL, after printing the matches before it and a `WARNING: stopped searching binary file after match` line. lancet used to drop such a file entirely when the NUL came after the first 8 KiB, or print every match in it. It now prints the same lines, warning, `--json` `binary_offset` and `--stats` byte count, with context options and `-U` too. (For a file whose NUL comes after a very long line, ripgrep's own output can vary with the files its thread searched before; lancet matches ripgrep searching that file alone.)

### Library

- **`lancet::cli::run_process_with(main, args)`, `rg_main`, `index_main` and `lancet::VERSION`** let a binary built on the library run one command and link only that command. [lancet-grep](https://github.com/CREE1116/lancet-grep) is built this way: ripgrep on lancet's index in a 3.9 MB binary, sharing the index with lancet.
- The library builds without warnings with `--no-default-features` (with or without `adapters`).

## 0.2.14 — 2026-12-07

### Agents

- **A line-number edit without `--rev` warns after it writes.** `--lines` numbers come from an earlier `read`; without `--rev` nothing checks the file is still the one they came from. The edit still applies (and its diff shows what changed), then says so and points at `--rev`. `--old-string` and `--symbol` edits locate their target fresh and don't warn. (#69)
- **`outline`, `refs` and `--symbol` see constants in more languages** (#71): Kotlin `val` / `const val`, Swift `let` / `var` at file level; Ruby constants (file, class or module level); Java `static final` and C# `const` / `static readonly` fields; PHP `const`; Lua globals and file-level `local`s; C and C++ `#define`s with a value and file-level variables, inside include guards too. Zig no longer lists a function's local `const`s.
- **Rename a function or type across files: `refs NAME --rename-to NEW`** (#68). It previews a diff of every definition and use `refs` shows; `--apply` writes all the files or none. It refuses a name already declared, a name nothing declares (use `rename FILE:LINE` for locals), and uses inside Rust macros in a file that also has a local of that name (`refs` now marks those `[ref?]`). It warns when the name has several declarations. Comments and strings are left alone.
- **`--no-tests` on `refs` and `ast`** (#70) leaves out test files (`tests/`, `__tests__/`, `spec/`, `*_test.go`, `test_*.py`, `*.test.ts`, `XTest.java`...) and in-file tests: Rust `#[test]` functions and `#[cfg(test)]` modules, Python `test_*` functions and `Test*` classes, JS/TS `describe` / `it` / `test` blocks.
- **`outline` lists static members** (#71): Swift `static` / `class` properties and Kotlin `object` / `companion object` properties. Several declarations on one line (`class K { fun m() {} }`) each show their own text instead of the whole line.

### Fixes

- **serde_json 1.0.157** (RUSTSEC-2026-0649, RUSTSEC-2026-0650). lancet parses JSON from `--edits -` and MCP requests.
- **`--path '!GLOB'` on `refs`, `ast` and `outline` excludes instead of matching nothing.** A `!` pattern was taken literally, so `--path '!tests/**'` (which the 0.2.13 skill suggests) returned no results.

## 0.2.13 — 2026-12-07

### Agents

- **A refused edit prints no diff.** When `edit --edits`, `patch` or `write` refuses, nothing is written, so lancet now says why and prints nothing else. Before, a batch that failed on its second file printed the first file's diff, which read like a partial write.
- **A preview says it is one, first.** Without `--apply`, `edit`, `write` and `patch` start with `dry-run, nothing written` before the diff. The hint offers `--rev` ("add --rev R to refuse if the file changes first") instead of demanding it: an `--old-string` edit is anchored by its text.
- **Creating a file prints a summary** (`created new.md (40 lines, rev …)`), not the whole content back as a diff.
- **`--symbol Class.method`.** `read` and `edit` take `Config.__init__`, `Foo::new` (a Rust `impl` type), `Config.Load` (a Go receiver) or `Outer#name`. A name that matches several declarations is refused with the list (`Config.__init__ (L2), Other.__init__ (L6)`) instead of taking the first; a name that matches none lists similar ones.
- **`outline` and `refs` see top-level constants and variables:** `export const` / `let` / `var` in JS and TS, package-level `const` / `var` in Go, module-level assignments in Python. Locals inside functions stay out.
- **`refs` on a name nothing declares labels each use** `[local]` (a local variable or parameter) or `[field]` (an attribute, property or key), with a note, instead of listing them all as uses of one symbol.
- **Reading an image points at the agent's own image tool** (or `--ocr`), not at the MCP server.
- The skill notes how to narrow big results (`--path '!tests/**'`, `--limit`, `outline --budget-tokens`) and recommends `--rev` wherever line numbers come from an earlier read.

## 0.2.12 — 2026-12-07

### Agents

- **`lancet rg` prints exactly what ripgrep prints again, in every harness.** 0.2.9 cut `rg` at 200 lines and `read` at ~6k tokens when stdout went straight into Claude Code; that broke the drop-in promise (an agent's own `rg`, rewritten by the hook, no longer matched ripgrep) and wasn't measured. Harnesses already trim long output, and agents narrow `rg` with `-l`, `-m` or `| head`. `read` keeps its own limit: 2000 lines unless you give a range, with where to continue. `LANCET_FULL_OUTPUT` is gone.
- **Skill and agent instructions lead with the loop:** `outline` before opening a long file, `read --symbol` for one declaration, one `--apply` per change. The MCP server is described as what it is: for clients without a shell.
- **The MCP server is back to one `lancet` tool.** 0.2.9 added typed `read`/`outline`/`search`/`edit`/`write` tools; they are gone again. Agents with a shell use the CLI and the skill; MCP stays a thin layer for clients without one, and its schema stays small.
- **Edits with awkward code need no escaping.** The skill and the agent instructions show how to send code with quotes, `$`, backticks or several lines through a quoted heredoc (`--lines … --with-file -`, or a Codex patch), so agents stop falling back to their built-in edit tool for it.
- **One skill for Codex and Antigravity.** Antigravity also loads `~/.agents/skills`, where Codex's skill lives, so with that copy present the plugin carries none (and lancet's old copy in the plugin is removed). The agent sees the lancet skill once.

### Docs

- Parity counts match CI again (ripgrep 167, fd 132: 299 in all), and the fd notes list the one intentional difference (`lancet fd DIR`).

## 0.2.11 — 2026-12-07

### Fixes

- The crate on crates.io builds again: 0.2.10's package left out the Antigravity plugin logo, so `cargo install lancet` stayed on 0.2.9. CI now builds the package on every pull request.

## 0.2.10 — 2026-12-07

### Agents

- **The skill stays current after an upgrade.** `lancet agents install` stamps the skill it writes; the hook replaces it with the new binary's copy when nobody changed it since (an edited or symlinked skill is left alone). Skills installed before this have no stamp: run `lancet agents install` once.
- **No duplicate skills.** Codex reads user skills from `~/.agents/skills`, so that is where the skill goes now; a copy lancet left in the legacy `~/.codex/skills` (Codex lists both) is removed, as is one in Antigravity's global `~/.gemini/config/skills` beside the plugin's. A copy you changed is kept, with a note.
- **Antigravity plugin shows lancet properly:** current version, display name, description and the lancet logo, kept up to date by the hook. Other fields in `plugin.json` are kept.
- The skill mentions the typed MCP tools and how to see output past the agent cap.

## 0.2.9 — 2026-12-07

### Security

- **calamine 0.39** (RUSTSEC-2026-0628): a crafted `.xls`, `.xlsb` or `.ods` could make `lancet read` panic or allocate without bound. `pin-project-lite` moves off a yanked release.

### Agents

- **Output sized for an agent's context.** When lancet's stdout goes straight into Claude Code (`CLAUDECODE` set, stdout a regular file, not piped on), `lancet rg` prints the first 200 lines and says on stderr how many there were and how to narrow or page, and `lancet read` stops at about 6,000 tokens with where to resume. Claude Code cuts long output in the middle on its own; this cuts at a line and says so. Piped, redirected to a terminal or run anywhere else, output is unchanged; `LANCET_FULL_OUTPUT=1` turns it off.
- **Typed MCP tools.** Beside `lancet`, the MCP server offers `read`, `outline`, `search`, `edit` and `write` with plain JSON fields (`old_string`, `new_string`, …), so code with quotes, `$` or backslashes passes untouched. `edit` and `write` apply in one call and print the diff.
- `lancet fd src/ui` lists that directory (as `fd . src/ui`) instead of refusing a pattern with a `/`, when the argument is an existing directory. This is the one place `lancet fd` knowingly differs from fd, which exits 1 there.

### Docs

- The agent instructions said "preview first, then `--apply`", which cost agents a second call for every edit. `--apply` writes atomically and prints the diff it wrote; a preview is only worth it for broad changes.

- README and landing page lead with the case lancet is built for: many agents working one repository at once. Search (a drop-in for `rg` and `fd`, fresh by default) comes first, then transactional edits and refused mistakes; an "Under load" section shows the 32-agent simulation. The install section says how downloads are verified. The logo is in the README.
- The landing page's benchmark chart and Korean stats are now rewritten from each release benchmark too.

## 0.2.8 — 2026-12-02

### Performance

- **AST block patterns are faster than ast-grep on Linux again.** Patterns such as `if ($C) { $$$B }` prune the walk with 2-byte literals and borrow captures while matching (#39). Linux release binaries are now built with clang: gcc 15 compiled tree-sitter's generated lexers about 1.6× slower (#40). On musl, tree-sitter's C allocations now go through mimalloc, so the static builds no longer slow down with many threads. Output is unchanged.

### Security

- **zip 9 and quick-xml 0.41.** `cargo audit` flagged 8 advisories in zip 4.6.1 and quick-xml 0.38.4. lancet reads archive entries in memory and builds zip without AES, so the zip advisories (extraction, symlinks, AES) didn't apply; a crafted `.docx`/`.xlsx` could make quick-xml slow. A weekly RustSec check and Dependabot now watch the dependencies.
- Release archives carry signed build provenance: `gh attestation verify <archive> --repo CREE1116/lancet`.

### Docs

- How to uninstall lancet: binary, hooks, state file, indexes and a hand-added skill.

## 0.2.7 — 2026-12-01

### Fixed

- **`lancet mcp` runs in the client's workspace.** Without `--root`, the server asks the client for its workspace (MCP `roots/list`, and again on `roots/list_changed`) and uses the first root. Clients that start servers elsewhere, such as Antigravity (which starts plugin servers in the plugin folder), no longer resolve relative paths against that folder. With `--root`, or with a client that reports no roots, nothing changes.

## 0.2.6 — 2026-12-01

### Agents

- **`lancet agents` supports Antigravity.** `lancet agents install --agent antigravity` adds a `lancet` plugin under `~/.gemini/config/plugins/` whose `PreToolUse` hook rewrites `run_command` the same way (checked end to end with agy 1.2.12). Commands it leaves alone print nothing, so Antigravity's own permission flow is unchanged.

## 0.2.5 — 2026-12-01

### Agents

- **`lancet agents`: agents use lancet without being told to.** `lancet agents install` adds a hook to Claude Code and Codex that runs the agent's own `rg` / `fd` commands as `lancet rg` / `lancet fd` (same flags and output). It only rewrites plain calls, optionally piped into read-only filters. Anything else, and any hook failure, runs unchanged. `lancet agents on|off|strict` switches every agent at once through a state file, without editing agent configs; `strict` also refuses Claude Code's Grep and Glob with a pointer to lancet. The skill takes `/lancet on|off`.
- `docs/agent-setup.md`: instructions an agent can follow to set lancet up for itself, including agents without a hook adapter yet.

### Project

- Issue and PR templates, CONTRIBUTING, SECURITY (private vulnerability reporting) and CODE_OF_CONDUCT.
- `bench.yml` now starts on a `v*` tag push: the release event it waited for is created with `GITHUB_TOKEN`, which never triggers other workflows, so 0.2.4 ran no benchmark.

## 0.2.4 — 2026-12-01

### Faster

- **AST auto mode overlaps the freshness walk with parsing:** files the index can't rule out are parsed on the walker's threads as they are found, instead of after the whole tree has been stat'ed. Auto mode is no longer slower than `--no-index` when a literal is in many files (Django `self.assertEqual`: 25% of files). Literal AST, auto: 2–20% faster on 6 of 8 corpora, unchanged on Linux and LLVM. `--no-index` with a literal takes the same single-phase path.

### Changed

- **No silent slowdown after an upgrade:** a search that finds an index from an older lancet rebuilds it in place once (under a lock, so parallel searches don't all rebuild) and says so on stderr. Before, every search quietly fell back to a full scan until you ran `lancet index`. An index from a newer lancet is left alone.
- The index records whether it was built with `--ocr`, so that rebuild keeps OCR text from images and scanned PDFs.

### Benchmarks

- `bench.yml` reruns `bench/suite.py` on a GitHub-hosted Linux x86_64 runner on every release (or by hand, choosing corpora) and posts the tables in the run summary. `bench/suite.py --fetch` clones the pinned corpora.

## 0.2.3 — 2026-11-30

### Faster

- **Literal-free regexes at ripgrep's speed again:** a regex with nothing for the index to narrow goes straight to the single-phase scan, and the whole-buffer prefilter uses `find` (regex-automata's `is_match` fell back to the PikeVM). Linux v6.12: 1,781 ms in 0.2.2 → 949 ms (ripgrep 949 ms).
- **Case-sensitive literals narrow far better (index format `LANCET05`):** trigrams holding an ASCII capital also get an exact-case key, so `PM_RESUME` is no longer narrowed by `res`, `sum`, `ume` alone. Linux: `--trust-index` 41 → 8 ms, auto 134 → 101 ms; the index is about 30% larger. Existing indexes are rebuilt by the next `lancet index` (searches fall back to a scan with a warning until then).
- **AST without literals at ast-grep's speed:** parsing runs on the walker's threads, and every per-file loop (`ast`, `outline`, `refs`, indexing) hands out one file per job, so a cluster of big files no longer leaves one thread working alone. VS Code: 1,002 → 651 ms (ast-grep 655 ms).
- **`lancet fd` at fd's speed:** fewer allocations per entry; Linux `fd -e c` 83.9 → 77 ms (fd 77 ms).

### Fixed

- `lancet fd` read ripgrep's `.rgignore` as well as `.fdignore`; it now reads only `.fdignore`, as fd does.
- `lancet rename --help` listed 5 languages; it supports all 17.

## 0.2.2 — 2026-11-29

### Faster

- **Single-phase unindexed `rg` (`run_direct_scan`):** Searches directly on parallel walker threads and sorts only matching files afterwards — 2.1×–2.3× faster than `rg --sort path`, matching or beating unsorted `rg 16.0` (96%–116% on Linux v6.12) while cutting unindexed peak RAM by 42% (150 → 87 MiB) and keeping 167/167 byte-for-byte ripgrep parity.
- **Parallel in-flight Auto freshness + O(1) bitset:** Auto-mode indexed searches validate files directly on parallel walker threads via zero-copy `rel_path_cow` and compact per-segment bitsets, cutting Linux v6.12 Auto search time by 10%–12% and peak RAM by 45% (54.8 → 30.2 MiB).
- **Zero-allocation streaming posting intersection:** `Segment::intersect_into` decodes postings in-place from mmap with early exit past `acc.last()`.

### Languages, refactoring & agent DX

- **100% programming-language `rename` & lexical scope coverage (17/17):** Expanded `lancet rename` and `lancet refs` local-shadow filtering from 5 to all 17 supported programming languages by adding **C, C++, Java, C#, Kotlin, Zig, Scala, Swift, Ruby, PHP, Bash, and Lua**.
- **Compact diff omission (`-q` / `--quiet`):** Added `-q` / `--quiet` across `edit`, `write`, `patch`, `rename`, and `ast --rewrite` to omit large unified diff bodies from stdout and `--json` while returning compact summaries and new `rev` hashes.
- **Selective token-budgeted outline (`lancet outline --budget-tokens N`):** Drops empty files first and round-robin allocates top-level types and functions across non-test files before nested/test items.
- **Shell completions on install:** Added `lancet completions <bash|zsh|fish|elvish|powershell>` and wired automatic completion installation into both `Formula/lancet.rb` (Homebrew) and `install.sh`.

## 0.2.1 — 2026-11-29

### Faster

- **In-process MCP execution:** `lancet mcp` dispatches CLI commands directly in-process instead of spawning a subprocess per tool call (33× faster: 50 consecutive `read` calls drop from 122.5 ms to 3.7 ms).
- **Unindexed `rg` parity with ripgrep:** unified match-driven scanner, deferred tail binary-NUL checks, zero-copy UTF-8 BOM/`--max-bytes` slicing, 2,048-file chunked streaming with `BrokenPipe` early stop (`head` 5.3× faster, -46% RAM), and streamed parallel early exit for `rg -q` (217× faster on Linux v6.12).

### Languages & diagnostics

- **27 AST languages (up from 24):** added Tree-sitter support for **SQL** (`.sql`), **Protobuf** (`.proto`), and **Nix** (`.nix`) across `ast`, `outline`, `refs`, `read --symbol`, and syntax-error guards.
- **Actionable mismatch hints:** both `lancet edit` (multi-line `--old-string`) and `lancet patch` (unified diff hunks & Codex `*** Begin Patch` chunks) now pinpoint missing `@@` anchors and the exact line where the hunk diverges from the file.

### Safety & MCP fixes

- `lancet mcp --read-only` and flag injection (`--trust-index`, `-j`) now respect `--` argument separators so patterns like `rg -- --apply` are never misclassified as write operations.
- `change::commit` now uses locked CAS deletion and canonical-path deduplication so symlinks or relative aliases to the same file cannot bypass the duplicate-target guard.

## 0.2.0 — 2026-11-28

lancet's goal is now one thing: replace the tools agents and people use to find, read and change files (ripgrep, fd, the built-in Read/Grep/Glob/Edit/Write tools, ast-grep, apply_patch) with one binary that takes the same arguments. This release removes what didn't serve that goal and rebuilds the internals around it. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the rules and the decisions.

### Breaking changes

| Removed or changed | Use instead |
|---|---|
| The query language (`lancet '…'`): `near()`, `before()`, `fuzzy()`, `in function`, pipes | `lancet rg` for text, `lancet ast` for structure |
| `lancet batch`, `lancet parse`, `lancet explain` | separate `lancet rg` calls (the index is shared anyway) |
| `lancet status` | `lancet index --status` |
| `ast --apply` wrote each file on its own | it writes every rewritten file or none, and refuses rewrites that add syntax errors (`--allow-syntax-errors` overrides) |
| `rename` accepted files containing NUL bytes | refused like in `edit` |
| `lancet fd` had its own syntax: substring patterns, a first argument that was a directory became a path, `-p` meant `--pattern`, `-r`, `--limit`, `--min-size` / `--max-size`, exit 1 when nothing matched | fd's syntax: a regex matched against names (`-g` for globs), paths after the pattern (`lancet fd . src`), `-p` is `--full-path`, `--max-results`, `-S +100ki`, and fd's exit codes (0 even when nothing matched) |

The MCP server's `--read-only` refuses `write` too. The docs site page `reference/lql-and-ast` is now `reference/ast-patterns`.

### The built-in tools' syntax

- `edit --old-string / --new-string / --replace-all / --expected-replacements N`, and the same keys in `--edits` JSON.
- `read --offset N --limit M`; without a range, `read` stops at 2,000 lines and cuts lines over 2,000 characters, like the built-in Read tools.
- `lancet write FILE` creates a file, or replaces one you have read (`--rev`).
- `patch` takes Codex `*** Begin Patch` envelopes as well as unified diffs.
- `read` of an image reports what it is; over MCP the image itself is returned.
- `outline`, `refs` and `ast` take several paths, like `rg`, `fd` and `read`.

### fd parity

- `lancet fd` takes fd 10.5's command line: smart case, `-g` / `-F` / `--exact` / `--and` / `-p`, every `-t` kind, `-e`, `-S`, `--changed-within` / `--changed-before` (durations, dates, `@timestamp`), `-o`, depth, `-E`, `--prune`, `--ignore-contain`, `.fdignore`, `--format`, `-0`, `-a`, `--path-separator`, `--strip-cwd-prefix`, `-C`, `--search-path`, `--max-results`, `-q`. 133 cases are compared with fd 10.5.2 in CI (`docs/fd-parity.md`). `-l`, `-x` and `-X` are refused (use `xargs -0`); lancet keeps `--tree`, `--dirs`, `--type-class`, `--json` and `--trust-index`.
- A Glob-tool pattern such as `src/**/*.ts` gets the fd spelling in the error (`lancet fd -g '*.ts' src`).

### ast-grep

- Rust `match $X { $$$A }` patterns work (they couldn't be parsed).
- A rewrite never deletes a comment: patterns skip comments, so a match holding a comment the template doesn't carry over is left alone (warning; `--apply` refuses).
- Measured against ast-grep 0.51.3 on 34 patterns in six languages: 89.7% of matches agree; every difference is listed in `docs/ast-grep-parity.md`.

### ripgrep parity

- `lancet rg` accepts every ripgrep 16.0 flag it can honour, including `--in`, `--in0`, `--max-bytes` and `--no-pre`. 167 cases are compared with ripgrep 16.0.0 byte for byte in CI.

### Found by comparing with ripgrep and fd on Linux and LLVM

- `rg -U -c` / `-U -m` counted lines instead of match blocks (double ripgrep's count for two-line matches).
- `rg --json` wrote keys in sorted order, `bytes_printed: 0`, a short summary, lossy text for non-UTF-8 lines (ripgrep writes `{"bytes": base64}`), and whole-file `bytes_searched` after `-m` stopped early; it now matches ripgrep event for event.
- The last of `--json` / `-c` / `--count-matches` / `-l` / `--files-without-match` decides the output, as in ripgrep; `--json -q` prints the summary.
- `rg --files-without-match` exited 0 when it printed nothing; it now exits 1, as ripgrep does.
- `rg -t TYPE` admits hidden files of that type, as ripgrep does (types apply in the walker).
- C++ headers named `.h` (LLVM's) are parsed as C++ when they contain `namespace`, `template`, access specifiers or `class X : public Y`, so `outline`, `refs` and syntax checks see classes; C headers stay C.

### Safety

- Every write command (`edit`, `write`, `patch`, `rename`, `ast --rewrite`) reads and writes through one core: documents, binaries and non-UTF-8 files are refused, writes are compare-and-swap, multi-file changes are all or nothing with rollback, and changes that add syntax errors are refused.
- Trust mode no longer answers for files outside the index's scope (hidden or ignored files the index was built without).
- Printed diffs are exact for big files (Myers), keep CRLF and mark a missing final newline, and apply back with `lancet patch` and `patch(1)`.

### Faster

- `refs` parses each file once instead of four times (Go 201 → 115 ms, Rust 734 → 639 ms on the benchmark corpora).
- `refs --rank` no longer does quadratic work: `refs --rank '*'` on all of Linux went from over 27 minutes to 26 s.
- `refs` leaves out other types' members and same-named locals (`refs rev` on lancet: 118 → 23 hits, every real call site kept).

### MCP

- One `lancet` tool that takes the command line, instead of 11 hand-written tools: every CLI feature is available over MCP as it ships.

### Internals

One file planner for `rg`, `refs` and `ast`; language data in one table (129 language branches → 2); one tree-sitter parser per thread; one write core; one command list for the help, MCP and the skill; `main.rs` split per command.
