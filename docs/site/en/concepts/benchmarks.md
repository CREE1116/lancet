---
nav_title: "Benchmarks & Competitors"
title: "Benchmarks, Compared Like for Like"
description: "8-codebase SUITE.md numbers: auto mode vs ripgrep, fd and ast-grep; --trust-index vs zoekt; plus COMPETITORS.md results for tgrep, grix, aft, tensor-grep and probe."
lede: "Auto mode against the scanners that share its always-fresh guarantee, --trust-index against index-only tools, on 8 real repositories."
keywords: "benchmarks suite competitors zoekt tgrep grix aft tensor-grep probe linux llvm rust freshness"
source: "https://github.com/CREE1116/lancet/blob/main/bench/results/COMPETITORS.md"
---
Measured <!--b:date-->2026-11-29<!--/b--> on <!--b:machine-->Apple M4 Pro (macOS)<!--/b-->, warm filesystem cache, median of 5 `hyperfine -N` runs (3 for AST). [`bench.yml`](https://github.com/CREE1116/lancet/blob/main/.github/workflows/bench.yml) reruns the suite on every release and rewrites these numbers; shared runners are noisy, so read the ratios rather than the times. Every text output in `auto`, `--trust-index` and `--no-index` was checked **byte for byte against `ripgrep 16.0.0`**.

**Compare like with like.** `auto` (the default) re-reads every file changed since indexing, so its results always equal a full scan: its peers are ripgrep, git grep, fd and ast-grep. `--trust-index` answers from the index alone, like zoekt and the resident tools below. With no literal to look up, the index can't narrow anything: regexes run at ripgrep's speed and literal-free AST patterns parse every file at about ast-grep's speed (last column).

![Index build time, disk size, and peak RAM across 8 codebases: lancet vs zoekt.](diagram:bench-index-footprint.svg "Build time, disk size and peak RAM of lancet's index against zoekt's.")

![Full workload profile across 8 text queries on LLVM 19.1 and AST search across 8 codebases.](diagram:bench-workload-profile.svg "Covers rare/common literals, -i, -w, literal regex, literal-free regex, no-hit, -c, and Tree-sitter AST.")

## Core 8-Codebase Benchmark Suite (SUITE.md) {#suite-table}

<!--b:suite_full-->

| Corpus | Files | lancet index (build · disk · peak) | zoekt index (build · disk · peak) | auto vs rg | trust vs rg | AST with literal vs ast-grep | No literal: regex vs rg / AST vs ast-grep |
| --- | ---: | --- | --- | --- | --- | --- | --- |
| Linux v6.12 (C) | 86,680 | 3.3 s · 172 MB · 406 MB | 81 s · 2.8 GB · 1.2 GB | 5.4–10.3× | 11–459× | 5.4× | 1.00× / 0.91× |
| LLVM 19.1 (C++) | 146,319 | 4.3 s · 151 MB · 323 MB | 54 s · 3.6 GB · 1.2 GB | 7.2–8.9× | 35–866× | 2.3× | 1.02× / 0.83× |
| rust 1.83 (Rust) | 49,964 | 1.1 s · 33 MB · 261 MB | 4.4 s · 327 MB · 774 MB | 1.4–9.8× | 2–281× | 2.5× | 1.03× / 1.01× |
| kubernetes 1.31 (Go) | 26,232 | 0.9 s · 40 MB · 291 MB | 4.0 s · 537 MB · 1009 MB | 3.4–5.7× | 8–185× | 2.4× | 1.03× / 0.92× |
| VS Code 1.95 (TS) | 7,708 | 0.3 s · 18 MB · 175 MB | 2.2 s · 245 MB · 552 MB | 1.9–3.8× | 3–60× | 3.4× | 1.03× / 0.95× |
| Django 5.1 (Python) | 6,815 | 0.2 s · 8 MB · 128 MB | 1.1 s · 95 MB · 290 MB | 2.3–2.8× | 10–62× | 1.5× | 1.03× / 0.86× |
| CPython 3.13 (C/Py) | 4,882 | 0.2 s · 14 MB · 177 MB | 3.5 s · 227 MB · 507 MB | 2.7–5.3× | 5–29× | 2.7× | 1.04× / 0.81× |
| Spring 6.1 (Java) | 10,163 | 0.3 s · 16 MB · 198 MB | 1.9 s · 146 MB · 396 MB | 3.0–5.4× | 6–108× | 3.0× | 1.04× / 1.11× |

<!--/b-->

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
