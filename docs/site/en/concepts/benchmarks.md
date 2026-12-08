---
nav_title: "Benchmarks & Competitors"
title: "Benchmarks, Compared Like for Like"
description: "8-codebase SUITE.md numbers: auto mode vs ripgrep, fd and ast-grep; --trust-index vs zoekt; plus COMPETITORS.md results for tgrep, grix, aft, tensor-grep and probe."
lede: "Auto mode against the scanners that share its always-fresh guarantee, --trust-index against index-only tools, on 8 real repositories."
keywords: "benchmarks suite competitors zoekt tgrep grix aft tensor-grep probe linux llvm rust freshness"
source: "https://github.com/CREE1116/lancet/blob/main/bench/results/COMPETITORS.md"
---
Measured <!--b:date-->2026-12-08<!--/b--> on <!--b:machine-->GitHub Actions ubuntu-latest (4 vCPU x86_64)<!--/b-->, warm filesystem cache, median of 5 `hyperfine -N` runs (3 for AST). [`bench.yml`](https://github.com/CREE1116/lancet/blob/main/.github/workflows/bench.yml) reruns the suite on every release and rewrites these numbers; shared runners are noisy, so read the ratios rather than the times. Every text output in `auto`, `--trust-index` and `--no-index` was checked **byte for byte against `ripgrep 16.0.0`**.

**Compare like with like.** `auto` (the default) re-reads every file changed since indexing, so its results always equal a full scan: its peers are ripgrep, git grep, fd and ast-grep. `--trust-index` answers from the index alone, like zoekt and the resident tools below. With no literal to look up, the index can't narrow anything: regexes run at ripgrep's speed and literal-free AST patterns parse every file at about ast-grep's speed (last column).

![Index build time, disk size, and peak RAM across 8 codebases: lancet vs zoekt.](diagram:bench-index-footprint.svg "Build time, disk size and peak RAM of lancet's index against zoekt's.")

![Full workload profile across 8 text queries on LLVM 19.1 and AST search across 8 codebases.](diagram:bench-workload-profile.svg "Covers rare/common literals, -i, -w, literal regex, literal-free regex, no-hit, -c, and Tree-sitter AST.")

## Core 8-Codebase Benchmark Suite (SUITE.md) {#suite-table}

<!--b:suite_full-->

| Corpus | Files | lancet index (build · disk · peak) | zoekt index (build · disk · peak) | auto vs rg | trust vs rg | AST with literal vs ast-grep | No literal: regex vs rg / AST vs ast-grep |
| --- | ---: | --- | --- | --- | --- | --- | --- |
| Linux v6.12 (C) | 86,680 | 7.8 s · 172 MB · 326 MB | 166 s · 2.8 GB · 1.2 GB | 1.9–5.0× | 3–184× | 5.9× | 0.73× / 1.05× |
| LLVM 19.1 (C++) | 146,319 | 7.6 s · 152 MB · 263 MB | 111 s · 3.6 GB · 1.8 GB | 3.9–4.8× | 9–285× | 2.1× | 0.72× / 0.84× |
| rust 1.83 (Rust) | 49,964 | 3.3 s · 33 MB · 213 MB | 10.0 s · 327 MB · 784 MB | 1.2–4.2× | 1–86× | 2.1× | 0.91× / 1.43× |
| kubernetes 1.31 (Go) | 26,232 | 2.5 s · 40 MB · 211 MB | 9.0 s · 537 MB · 1.1 GB | 2.3–4.9× | 4–69× | 2.2× | 0.88× / 1.22× |
| VS Code 1.95 (TS) | 7,708 | 0.8 s · 18 MB · 130 MB | 5.2 s · 245 MB · 525 MB | 1.7–5.2× | 2–28× | 3.6× | 0.91× / 1.21× |
| Django 5.1 (Python) | 6,815 | 0.5 s · 8 MB · 89 MB | 2.5 s · 95 MB · 266 MB | 2.4–5.5× | 3–30× | 1.7× | 1.25× / 1.18× |
| CPython 3.13 (C/Py) | 4,882 | 0.7 s · 14 MB · 129 MB | 8.1 s · 227 MB · 499 MB | 1.4–5.3× | 2–16× | 2.3× | 0.78× / 1.24× |
| Spring 6.1 (Java) | 10,163 | 0.9 s · 16 MB · 157 MB | 4.1 s · 146 MB · 332 MB | 2.4–4.2× | 4–30× | 5.4× | 1.20× / 1.27× |

<!--/b-->

## 32 Agents on One Directory {#concurrency}

Simulated agents (processes, no model) search, read and edit one Django checkout for 20 s on GitHub's 4-vCPU Linux runner, and after each edit search for what they just wrote ([`bench/concurrency.py`](https://github.com/CREE1116/lancet/blob/main/bench/concurrency.py), [run](https://github.com/CREE1116/lancet/actions/runs/46720661887)). The op mix (40% rare-literal search, 15% common-identifier count, 25% range read, 20% edit) is an assumption.

| 32 agents | lancet | `rg` + plain read/write |
| --- | ---: | ---: |
| Search, median | 483 ms | 974 ms |
| Operations per second | 58 | 40 |
| Edits lost | **0** of 241 (190 conflicts caught and retried) | **14** of 164 |
| Searches missing a write made a moment ago | 0 | 0 |
| Memory in use, all agents | 114 MiB | 150 MiB |

On the Linux kernel tree (60k files) the median search at 32 agents is 4.7 s against ripgrep's 9.9 s: four cores are saturated either way, since every query still checks every file for changes. `--trust-index` answers in 0.3 s there but misses every write made since indexing.

## Indexed & Agent Tool Comparison (COMPETITORS.md) {#competitors}

Reproducible harness: [`bench/competitors_agents.py`](https://github.com/CREE1116/lancet/blob/main/bench/competitors_agents.py) ([full raw tables](https://github.com/CREE1116/lancet/blob/main/bench/results/COMPETITORS.md)).

### Post-Edit 0 ms Freshness & Parity (20 edited .py files in Django) {#comp-freshness}

| Tool / Mode | Finds New (0 ms) | Finds Deleted (0 ms) | 20/20 rg Match-Count Parity |
| --- | --- | --- | --- |
| `lancet rg` (`auto`) | **20 / 20** | 0 / 20 | **20 / 20** |
| `lancet rg --trust-index` | 0 / 20 | 0 / 20 | **20 / 20** |
| `grix` (auto) | **20 / 20** | 0 / 20 | 19 / 20 (missed 2 lines on LLVM no-lit regex) |
| `tgrep` (serverless) | 0 / 20 | 0 / 20 | **20 / 20** |
| `tgrep serve` (daemon) | **20 / 20** | 0 / 20 | **20 / 20** |
| `aft` (resident stdio + watcher) | 0 / 20 (needs ~1.5 s settle) | 0 / 20 | Under-indexed (~49,031 vs 49,964 files on Rust) |

### Like-for-like summary {#comp-honest}

> [!NOTE] Measured with lancet 0.1.x; not re-run since
> - **Same guarantee as lancet `auto` (always fresh, no daemon):** lancet found 20/20 new files at 0 ms; `aft`'s watcher and serverless `tgrep` found 0/20 at 0 ms.
> - **Index-only or resident tools vs `--trust-index`:** `grix --no-auto-index` led Linux rare literal (11.5 ms vs 43.6 ms then; lancet `--trust-index` now takes 8.0 ms). Resident `tgrep serve` (regex with literal on Rust and LLVM) and resident `aft` (Rust rare literal, 587–1,260 MB RAM) were faster than lancet's `auto` mode, which pays for checking the disk on every search.
> - **Footprint:** lancet's index was 1/3–1/7 the size of `aft`'s / `tgrep`'s on Linux, and its peak build RAM about 1/3 of `grix`'s; it led literal AST search on Django, Rust, Linux and LLVM.
