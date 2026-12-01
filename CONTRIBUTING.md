# Contributing to lancet

Thanks for helping. Bug reports with a reproducible command are as valuable as code.

## Build and test

Rust 1.89 or newer.

```bash
cargo build --release
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --release
```

CI runs these on Linux, macOS and Windows, and also checks that `lancet rg` and `lancet fd` print exactly what ripgrep and fd print. If you touch search or file listing, run the same parity checks locally (install ripgrep 16.0.0 and fd 10.5.2):

```bash
python3 bench/rg_parity.py --rg "$(command -v rg)"
python3 bench/fd_parity.py --fd "$(command -v fd)"
```

For `lancet ast`, `bench/ast_parity.py` compares matches with ast-grep.

## Rules the code keeps

- **The default mode never returns stale results.** The index only decides which files not to open. Every hit is verified, and files changed since indexing are re-read. A speedup that weakens this is not accepted; `--trust-index` is the opt-in mode that skips the check.
- **Same flags, same output.** `lancet rg`, `lancet fd` and `lancet ast` follow ripgrep, fd and ast-grep. A difference is a bug unless it is documented.
- **Writes never overwrite another agent's change.** Edits are compare-and-swap on a content hash (`--rev`).

## Performance changes

Show before and after numbers from the same machine, measured with hyperfine, and compare like with like: default mode against rg / fd / ast-grep, `--trust-index` against zoekt. `bench/suite.py` runs the full benchmark on pinned corpora (`--fetch` clones them). `docs/benchmarks.md` explains the method.

## Docs

User docs live in `docs/site/en` and `docs/site/ko`. `python3 scripts/build_docs.py` builds them into `site/`. Please update both languages when you can; if you can only write one, say so in the PR.

## Pull requests

- One topic per PR, with a line under `## Unreleased` in CHANGELOG.md for anything users will notice.
- New behavior comes with a test in `tests/integration.rs` or a unit test next to the code.

## Releasing (maintainers)

1. `python3 scripts/bump_version.py X.Y.Z`, then merge that change as a PR.
2. `git tag -a vX.Y.Z -m "lancet X.Y.Z" && git push origin vX.Y.Z`.

The tag does the rest: `release.yml` builds the archives, publishes the GitHub release with the CHANGELOG section as its notes and signed provenance, updates `Formula/lancet.rb` on main, and publishes to crates.io. `bench.yml` reruns the benchmark and rewrites the numbers in the docs.

By contributing you agree that your contribution is dual-licensed under MIT and Apache-2.0, like the rest of the project.
