<div align="center">

<img src="docs/assets/logo.svg" width="88" height="88" alt="">

# Lancet

**Fast, safe file tools for many agents working one repository at once.**

[![CI](https://github.com/CREE1116/lancet/actions/workflows/ci.yml/badge.svg)](https://github.com/CREE1116/lancet/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Claude Code: hook](https://img.shields.io/badge/Claude%20Code-hook-cc785c.svg)](./docs/agent-setup.md)
[![Codex: hook](https://img.shields.io/badge/Codex-hook-555.svg)](./docs/agent-setup.md)
[![Antigravity: hook](https://img.shields.io/badge/Antigravity-hook-4285f4.svg)](./docs/agent-setup.md)
[![CREE1116/lancet MCP server](https://glama.ai/mcp/servers/CREE1116/lancet/badges/score.svg)](https://glama.ai/mcp/servers/CREE1116/lancet)

[Website & live demo](https://cree1116.github.io/lancet/) · [Docs](https://cree1116.github.io/lancet/docs/) · [한국어](./README.ko.md) · [Benchmarks](./docs/benchmarks.md) · [How it works](./docs/how-it-works.md) · [Why one tool](./docs/why-one-tool.md)

</div>

<p align="center">
  <img src="docs/assets/bench-suite.svg" width="100%" alt="Rare-literal search time across 8 codebases and 7 languages: lancet in always-fresh auto mode and with --trust-index against ripgrep, with output byte-identical to ripgrep.">
</p>

One agent and one person rarely hurt a repository. Dozens of agents on the same directory do: every search rescans the disk, every resident tool holds its own memory, edits overwrite each other, and an index goes stale between one agent's write and another's search. Existing tools don't warn when that happens; they return a wrong answer with exit code 0.

Lancet is one Rust binary built for that load. Start with search, then let the same guarantees cover reading and editing.

**Search: a drop-in for `rg` and `fd`, fresh by default.** `lancet rg` and `lancet fd` take ripgrep's and fd's flags and print the same output (300 parity cases in CI). Every agent shares one on-disk index, with no daemon: it skips files that can't match, and files changed since indexing are re-read, so the default answer is byte-identical to ripgrep's.

| ◀ full scan · `--no-index` | **auto** (default) | index only · `--trust-index` ▶ |
|---|---|---|
| Like ripgrep: reads every file | The index skips files that can't match; files changed since indexing are re-read, so the output equals ripgrep's | Like zoekt: fastest, but stale right after an edit |

Skipping the freshness check is a choice you make by name. `lancet agents install` makes Claude Code, Codex and Antigravity run their own `rg` / `fd` commands through lancet, so agents use it without being told.

**Editing: changes commit like database transactions.** `read` gives every file a `rev` (a hash of its bytes); `edit`, `write`, `patch`, `rename` and `ast --apply` write only if the file still has it, under a file lock. Claude Code's Edit tool already refuses a write after its own stale read; lancet makes that check hold across agents and tools, and makes a change to several files land in all of them or none, with rollback. Nothing is written until `--apply`.

**Mistakes are refused, not written.** An `--old-string` that matches twice, a change that adds a syntax error, a second edit landing on a shifted line, a write to a document or binary: each is refused with the reason, before anything changes. `rename` re-resolves scopes in 17 languages and leaves comments and strings alone.

The same commands read PDFs, spreadsheets, Korean HWP documents and archives on the same line numbers.

## Under load

32 simulated agents (processes, no model) searching, reading and editing one Django checkout for 20 s on GitHub's 4-vCPU Linux runner ([`bench/concurrency.py`](./bench/concurrency.py), [run 46720661887](https://github.com/CREE1116/lancet/actions/runs/46720661887)). After each edit an agent searches for what it just wrote.

| 32 agents, one directory | lancet | `rg` + plain read/write |
|---|---:|---:|
| Search, median | 483 ms | 974 ms |
| Operations per second | 58 | 40 |
| Edits lost | **0** of 241 (190 conflicts caught and retried) | **14** of 164 |
| Searches missing a write made a moment ago | 0 | 0 |
| Memory in use, all agents | 114 MiB | 150 MiB |

On the Linux kernel tree (60k files) the median search is 4.7 s against ripgrep's 9.9 s at 32 agents: four cores are saturated either way, and every query still checks every file for changes. `--trust-index` answers in 0.3 s there but misses every write made since indexing. The op mix (40% rare-literal search, 15% common-identifier count, 25% range read, 20% edit) is an assumption, stated in the script.

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/CREE1116/lancet/main/install.sh | sh     # macOS / Linux
irm https://raw.githubusercontent.com/CREE1116/lancet/main/install.ps1 | iex         # Windows
brew tap CREE1116/lancet https://github.com/CREE1116/lancet && brew install lancet   # Homebrew
```

The install scripts verify the archive's SHA-256 before installing, and every release archive carries signed build provenance (`gh attestation verify <archive> --repo CREE1116/lancet`). Also on crates.io: `cargo install lancet`. The full binary is ~40 MB (every grammar and document adapter); more options, including cargo and a 4 MB text-only build, are in the [installation guide](https://cree1116.github.io/lancet/docs/), along with [how to uninstall](https://cree1116.github.io/lancet/docs/#uninstall).

## A minute with lancet

```bash
lancet index .                                    # optional; results stay current without re-running it
lancet fd -e rs                                   # fd's flags and output
lancet rg -w retries src                          # ripgrep's flags and output, from the index
lancet read src/net.rs --symbol retry_limit       # one function, with its rev
lancet refs retry_limit src                       # definition and every use
lancet ast '$X.unwrap()' src --lang rs --rewrite '$X?'           # structural rewrite, dry run
lancet edit src/net.rs --old-string 'retries = 3' --new-string 'retries = 5' --rev <REV> --apply
git diff | lancet patch --apply                   # all files or none
```

After large changes (a branch switch, a big refactor) run `lancet index .` again to keep searches fast; results are correct either way. Every write is a diff until `--apply` (`-q` for just the summary and new rev). [Try these in the browser](https://cree1116.github.io/lancet/#try) on a small project — the outputs there are recorded from the real binary.

## Why lancet

Agents chain tools, and the failures happen *between* them. Each number below is reproduced by a script in this repository ([`bench/failure_modes.py`](./bench/failure_modes.py), [`bench/suite.py`](./bench/suite.py), CI parity jobs), and each says what it compares. Timings come from the latest release benchmark on <!--b:machine-->GitHub Actions ubuntu-latest (4 vCPU x86_64)<!--/b--> ([`bench.yml`](./.github/workflows/bench.yml)), rewritten on every release.

| | What was compared |
|---|---|
| **0 / 800 updates lost** | Four agents doing read → change → write back on the same files. With a plain read and write-back and no version check (as `sed`, scripts and many tools do), 600 of 800 updates were lost. The same workflow with lancet's `--rev` check lost none: the loser gets `conflict` and retries. |
| **300 / 300 parity cases** | `lancet rg` and `lancet fd` against ripgrep 16 and fd 10.5 in CI (167 + 133 cases): same output, same exit codes. The flags a model already knows just work. |
| **<!--b:rare_auto_head-->2×<!--/b--> faster than ripgrep** | Rare-literal searches on Linux and LLVM in the default auto mode (<!--b:rare_auto_linux-->2.1×<!--/b--> and <!--b:rare_auto_llvm-->2.1×<!--/b-->), which still re-reads every file changed since indexing, so results equal a full scan. The same search with `--trust-index`, which skips that check: <!--b:rare_trust_linux-->16×<!--/b--> and <!--b:rare_trust_llvm-->68×<!--/b--> (<!--b:nohit_trust_linux-->143×<!--/b--> and <!--b:nohit_trust_llvm-->245×<!--/b--> for a literal with no hits). A regex with no literal to look up runs at ripgrep's speed. |
| **40 / 40 reads on the right line** | Searching a `.docx` with `rga`, then reading the hit's line with `pandoc`: 0 of 40 reads held the hit, because the two tools extract text differently. lancet's search and read share one extraction. |

The full case, with the multi-agent protocol, file identity and the critiques we took seriously: **[docs/why-one-tool.md](./docs/why-one-tool.md)**.

## How it works, in three lines

- **The index only decides which files not to open.** Every candidate is checked by the same code a full scan uses. Files edited since indexing are found by `(mtime, size, ctime, inode)` and re-read, with no watcher daemon. ([What that check can miss](./docs/how-it-works.md#what-the-freshness-check-can-miss).)
- **One coordinate system.** A hit on line 42 is line 42 in `read` and `edit`, even inside a PDF, spreadsheet or `archive.zip!entry`. `read --symbol`, `outline`, `refs` and `ast` share the same Tree-sitter spans.
- **One write path.** Every command that writes goes through the same core: revision check, lock, syntax check, all-or-nothing commit.

Index format, compaction, AST prefiltering and the full benchmark tables: [docs/how-it-works.md](./docs/how-it-works.md) and [docs/benchmarks.md](./docs/benchmarks.md).

## Commands

| Command | What it does |
|---|---|
| `lancet rg` | ripgrep's flags and output on lancet's index and document extractors ([parity](./docs/rg-parity.md)) |
| `lancet fd` | fd's flags, output and exit codes, plus `--tree` and `--type-class` ([parity](./docs/fd-parity.md)) |
| `lancet ast` | Tree-sitter search and `--rewrite` in 27 languages ([vs ast-grep](./docs/ast-grep-parity.md)) |
| `lancet read` | Line ranges, `--symbol`, PDF pages, spreadsheet cells, archive entries, token budgets |
| `lancet edit` / `write` | Change lines, a symbol, exact text or many hunks at once; guarded by `--rev` |
| `lancet patch` | Apply `git diff` / `diff -u` across files, all or nothing |
| `lancet refs` / `outline` | Definitions and uses (comments and strings skipped; lexical, so same-named symbols in other scopes are listed too); declaration skeletons, fitted to a token budget with `--budget-tokens` |
| `lancet rename` | Rename a local variable with scope resolution (17 languages: Rust, Python, JS/TS, Go, C/C++, Java, C#, Kotlin, Swift, Ruby, PHP and more) |
| `lancet index` | Build or update the index |
| `lancet mcp` | MCP server for clients without a shell |
| `lancet completions` | Shell completions (the installers set them up) |
| `lancet agents` | Hook Claude Code, Codex and Antigravity so their `rg` / `fd` run as lancet; `on` / `off` / `strict` |

Documents and archives: PDF, DOCX, PPTX, ODT, HWP, HWPX, EPUB, XLSX/XLS/ODS, ZIP, TAR, GZ — extracted in-process with size caps.

## Using lancet with agents

- **Let the agent set itself up:** tell it to read [docs/agent-setup.md](./docs/agent-setup.md) and follow it.
- **Hook (Claude Code, Codex, Antigravity):** `lancet agents install` makes the agent's own `rg` and `fd` commands run as lancet, with the same output. `lancet agents off` / `on` switch it for every agent at once.
- **Skill:** copy [`skills/lancet/`](./skills/lancet/) to `~/.claude/skills/`, `~/.codex/skills/` or `.agents/skills/`
- **AGENTS.md / CLAUDE.md:** paste [docs/agent-instructions.md](./docs/agent-instructions.md)
- **No shell (Claude Desktop and other chat apps):** register `lancet mcp` as an MCP server ([configs](./docs/mcp.md)). Agents that can run commands don't need it.

## License

Dual-licensed under either of [Apache License 2.0](./LICENSE-APACHE) or [MIT](./LICENSE-MIT), at your option.
