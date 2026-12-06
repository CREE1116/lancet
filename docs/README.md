# Lancet Documentation

**Official Documentation Website:** [English Docs](https://cree1116.github.io/lancet/docs/) · [한국어 공식 문서](https://cree1116.github.io/lancet/ko/docs/)

This directory contains the source Markdown guides and SVG diagrams for **Lancet**. The official documentation website is auto-built from [`docs/site/`](./site/nav.json) via `python3 scripts/build_docs.py` in CI. For the full structured documentation with interactive search, side-by-side migration tables, recipes, JSON schemas, and troubleshooting, visit the live documentation site above.

## Guides & References

| Document | Topic |
|---|---|
| [`rg-parity.md`](./rg-parity.md) | `lancet rg` flag compatibility matrix, intentional differences, and `--docs` / `--passthru` / `--type-add` |
| [`fd-parity.md`](./fd-parity.md) | `lancet fd` compatibility matrix against fd 10.5 (132 CI cases) and lancet additions |
| [`ast-grep-parity.md`](./ast-grep-parity.md) | Measured match comparison against ast-grep across 6 languages and comment-safety rules |
| [`mcp.md`](./mcp.md) | Built-in `lancet mcp` stdio server setup (single `lancet` tool), client configs, and skill installation |
| [`agent-instructions.md`](./agent-instructions.md) | Drop-in agent workflow rules (`fd`, `outline`, `read`, `refs`, `ast`, `edit`, `patch`, `rename`, `mcp`) |
| [`benchmarks.md`](./benchmarks.md) ([한국어](./benchmarks.ko.md)) | Full benchmark tables across 8 codebases (338k files) and competitor comparisons |
| [`how-it-works.md`](./how-it-works.md) ([한국어](./how-it-works.ko.md)) | Trigram index layout, LSM compaction, daemonless freshness, and AST prefiltering |
| [`why-one-tool.md`](./why-one-tool.md) ([한국어](./why-one-tool.ko.md)) | Design rationale, failure-mode prevention, and honest tradeoffs vs existing tools |
| [`ARCHITECTURE.md`](./ARCHITECTURE.md) ([한국어](./ARCHITECTURE.ko.md)) | Product principles, architecture rules, and module boundaries |

## Agent Skill Package & Benchmarks

- Official Cross-Agent Skill: [`../skills/lancet/SKILL.md`](../skills/lancet/SKILL.md) (with [`references/`](../skills/lancet/references/))
- 8-Codebase Core Suite: [`../bench/results/SUITE.md`](../bench/results/SUITE.md)
- Indexed-Search & Agent Competitor Benchmark: [`../bench/results/COMPETITORS.md`](../bench/results/COMPETITORS.md)
- Reproducible Failure-Mode Harness: [`../bench/failure_modes.py`](../bench/failure_modes.py)
