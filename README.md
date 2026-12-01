<div align="center">

<img src="docs/assets/logo.svg" width="88" height="88" alt="">

# Lancet

**Search with an index that never goes stale. Edit files the way a database commits rows.**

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

Lancet is one Rust binary for AI coding agents and the people working beside them. It replaces the `rg` + `fd` + `ast-grep` + `cat` + `sed` + `patch` chain with the same arguments and the same output, and adds three things that chain can't give you:

**1. A dial between a full scan and an index, set to the middle.**

| ◀ full scan · `--no-index` | **auto** (default) | index only · `--trust-index` ▶ |
|---|---|---|
| Like ripgrep: reads every file, always right | The index skips files that can't match; files changed since indexing are re-read, so the output is byte-identical to ripgrep's | Like zoekt: fastest, but stale right after an edit |

One command, one output format; move to either end with a flag when you need to. Stale results are never the default: skipping the freshness check is a choice you make by name.

**2. Edits that commit like database transactions.** `read` gives every file a `rev` (a hash of its bytes). `edit`, `write`, `patch`, `rename` and `ast --apply` write only if the file still has that rev, under a file lock: optimistic concurrency, so two agents can't silently overwrite each other (the loser gets `conflict` and retries). A change to several files lands in all of them or none, with rollback. Nothing is written until `--apply`; before that you get the diff.

**3. Mistakes are refused, not written.** An `--old-string` that matches twice is refused instead of guessed. A change that adds a syntax error is refused. `rename` re-resolves scopes in 17 languages and leaves comments and strings alone, and an AST rewrite never deletes a comment. Several edits to one file all use its original line numbers, so the second edit can't land on a shifted line. Documents and binaries are read-only.

It all works on source code, PDFs, spreadsheets, Korean HWP documents and archives alike, on one set of line numbers.

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/CREE1116/lancet/main/install.sh | sh     # macOS / Linux
irm https://raw.githubusercontent.com/CREE1116/lancet/main/install.ps1 | iex         # Windows
brew tap CREE1116/lancet https://github.com/CREE1116/lancet && brew install lancet   # Homebrew
```

The full binary is ~40 MB (every grammar and document adapter); more options, including cargo and a 4 MB text-only build, are in the [installation guide](https://cree1116.github.io/lancet/docs/), along with [how to uninstall](https://cree1116.github.io/lancet/docs/#uninstall).

## A minute with lancet

```bash
lancet index .                                    # optional: build the index once; it keeps itself fresh
lancet fd -e rs                                   # fd's flags and output
lancet rg -w retries src                          # ripgrep's flags and output, from the index
lancet read src/net.rs --symbol retry_limit       # one function, with its rev
lancet refs retry_limit src                       # definition and every use
lancet ast '$X.unwrap()' src --lang rs --rewrite '$X?'           # structural rewrite, dry run
lancet edit src/net.rs --old-string 'retries = 3' --new-string 'retries = 5' --rev <REV> --apply
git diff | lancet patch --apply                   # all files or none
```

Every write is a diff until `--apply` (`-q` for just the summary and new rev). [Try these in the browser](https://cree1116.github.io/lancet/#try) on a small project — the outputs there are recorded from the real binary.

## Why lancet

Agents chain tools, and the failures happen *between* them. Each number below is reproduced by a script in this repository ([`bench/failure_modes.py`](./bench/failure_modes.py), [`bench/suite.py`](./bench/suite.py), CI parity jobs), and each says what it compares. Timings come from the latest release benchmark on <!--b:machine-->GitHub Actions ubuntu-latest (4 vCPU x86_64)<!--/b--> ([`bench.yml`](./.github/workflows/bench.yml)), rewritten on every release.

| | What was compared |
|---|---|
| **0 / 800 updates lost** | Four agents doing read → change → write back on the same files. With no lock or version check, 600 of 800 updates were lost. The same workflow with lancet's `--rev` check lost none: the loser gets `conflict` and retries. |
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
