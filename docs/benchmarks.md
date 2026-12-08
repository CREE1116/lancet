# Benchmarks

[한국어](./benchmarks.ko.md) · The README has the summary; these are the full tables.

**Compare like with like.** In its default auto mode lancet re-reads every file changed since indexing, so its results always equal a full scan: compare it with the scanners that give that guarantee (ripgrep, ugrep, git grep, fd, ast-grep). With `--trust-index` it answers from the index alone, like zoekt: compare it with those. The index only decides which files not to open; every candidate is checked by the same code a scan uses.

**8 codebases, 7 languages** ([`bench/suite.py`](../bench/suite.py), full tables in [`bench/results/SUITE.md`](../bench/results/SUITE.md)): every lancet text output, in every mode, was checked byte for byte against ripgrep. AST match sets were cross-checked against ast-grep with documented scope differences (`lancet --lang cpp` also parses `.h` headers, which `ast-grep -l cpp` leaves out; `if` vs `if-else` statement matching).

<!--b:suite_short-->

| Corpus | Files | Index build · size (lancet / zoekt) | Text with a literal: auto / trust vs rg | AST with a literal vs ast-grep | No literal: regex vs rg / AST vs ast-grep |
|---|---:|---|---|---|---|
| Linux v6.12 (C) | 86,680 | 7.8 s · 172 MB / 166 s · 2.8 GB | 1.9–5.0× / 3–184× | 5.9× | 0.73× / 1.05× |
| LLVM 19.1 (C++) | 146,319 | 7.6 s · 152 MB / 111 s · 3.6 GB | 3.9–4.8× / 9–285× | 2.1× | 0.72× / 0.84× |
| rust 1.83 (Rust) | 49,964 | 3.3 s · 33 MB / 10.0 s · 327 MB | 1.2–4.2× / 1–86× | 2.1× | 0.91× / 1.43× |
| kubernetes 1.31 (Go) | 26,232 | 2.5 s · 40 MB / 9.0 s · 537 MB | 2.3–4.9× / 4–69× | 2.2× | 0.88× / 1.22× |
| VS Code 1.95 (TS) | 7,708 | 0.8 s · 18 MB / 5.2 s · 245 MB | 1.7–5.2× / 2–28× | 3.6× | 0.91× / 1.21× |
| Django 5.1 (Python) | 6,815 | 0.5 s · 8 MB / 2.5 s · 95 MB | 2.4–5.5× / 3–30× | 1.7× | 1.25× / 1.18× |
| CPython 3.13 (C/Python) | 4,882 | 0.7 s · 14 MB / 8.1 s · 227 MB | 1.4–5.3× / 2–16× | 2.3× | 0.78× / 1.24× |
| Spring 6.1 (Java) | 10,163 | 0.9 s · 16 MB / 4.1 s · 146 MB | 2.4–4.2× / 4–30× | 5.4× | 1.20× / 1.27× |

<!--/b-->

**No literal to look up** (`\w+\s*=\s*\d{6,}`, `if ($C) { $$$B }`): the index can't narrow anything, so lancet does what the baseline does: regexes run at ripgrep's speed (<!--b:noliteral_regex-->0.72–1.25×<!--/b-->), and literal-free AST patterns parse every file at about ast-grep's speed (<!--b:noliteral_ast-->0.8–1.4×<!--/b-->; on LLVM lancet parses 13,121 more `.h` headers and finds 6,820 more matches).

> **Indexed and agent search tools** (`tgrep`, `grix`, `aft`, `tensor-grep`, `probe`; measured with lancet 0.1.x and not re-run since, [`bench/results/COMPETITORS.md`](../bench/results/COMPETITORS.md)): a resident daemon or a trust-only index answers from what it indexed, so the like-for-like comparison is with `--trust-index`. In that run lancet kept **20/20 immediate (0 ms) post-edit freshness** without a daemon (`aft`'s watcher and `tgrep` serverless: 0/20 at 0 ms), a **1/3–1/7 smaller index** than `aft` / `tgrep` on Linux, **~1/3 of `grix`'s peak build RAM**, **20/20 `rg` match-count parity**, and led literal AST search on all 4 corpora (`1.7 s` vs `10.7 s` `ast-grep` / `43.0 s` `aft` on Linux). `grix --no-auto-index` was faster on Linux rare literal then (`11.5 ms` vs `43.6 ms`; lancet `--trust-index` now takes 8.0 ms), resident `tgrep serve` on regex with literal (Rust, LLVM) and resident `aft` on Rust rare literal, each against lancet's auto mode.

<p align="center">
  <img src="assets/bench-index-footprint.svg" width="100%" alt="Index build time, disk footprint, and peak build RAM across 8 codebases: lancet against zoekt.">
</p>

<p align="center">
  <img src="assets/bench-workload-profile.svg" width="100%" alt="Full workload profile: all 8 text query types on LLVM 19.1 against ripgrep, and literal and literal-free AST patterns across all 8 codebases against ast-grep.">
</p>

Measured <!--b:date-->2026-12-08<!--/b--> on <!--b:machine-->GitHub Actions ubuntu-latest (4 vCPU x86_64)<!--/b--> (warm cache, median of 5 `hyperfine -N` runs; 3 for AST). [`bench.yml`](../.github/workflows/bench.yml) reruns the suite on every release and [`bench/publish.py`](../bench/publish.py) rewrites these numbers from it; shared runners are noisy, so read the ratios rather than the times.

## 32 agents on one directory

Simulated agents (processes, no model) search, read and edit one Django checkout for 20 s on GitHub's 4-vCPU Linux runner, and after each edit search for what they just wrote ([`bench/concurrency.py`](https://github.com/CREE1116/lancet/blob/main/bench/concurrency.py), [run](https://github.com/CREE1116/lancet/actions/runs/46720661887)). The op mix (40% rare-literal search, 15% common-identifier count, 25% range read, 20% edit) is an assumption.

| 32 agents | lancet | `rg` + plain read/write |
| --- | ---: | ---: |
| Search, median | 483 ms | 974 ms |
| Operations per second | 58 | 40 |
| Edits lost | **0** of 241 (190 conflicts caught and retried) | **14** of 164 |
| Searches missing a write made a moment ago | 0 | 0 |
| Memory in use, all agents | 114 MiB | 150 MiB |

On the Linux kernel tree (60k files) the median search at 32 agents is 4.7 s against ripgrep's 9.9 s: four cores are saturated either way, since every query still checks every file for changes. `--trust-index` answers in 0.3 s there but misses every write made since indexing.

<details>
<summary><b>Crate-source corpus (28,352 files, 452.6 MiB) — search, discovery, AST, documents</b></summary>

Reproducible via [`bench/run_bench.py`](../bench/run_bench.py), [`bench/bench_competitors.py`](../bench/bench_competitors.py), and [`bench/official_suite.sh`](../bench/official_suite.sh). Cold index build **1.17 s** (36.3 MiB, 8.0% of corpus); no-op sync **64.6 ms**.

**Text search** (`lancet rg` vs `ripgrep 16.0.0`; re-measured 2026-11-28 on the current crate-source tree, 29,792 files / 703.5 MiB, index 2.87 s / 41.2 MiB; case-insensitive file lists, `-i -l -F`)

| Query | `rg` | lancet `--no-index` | lancet auto | lancet `--trust-index` |
|---|---:|---:|---:|---:|
| Rare literal (`ThreadPoolBuilder`, 32 files) | 432.0 ms | 487.3 ms | **77.6 ms (5.6×)** | **6.8 ms (63.5×)** |
| Medium literal (`unwrap_or_else`, 590 files) | 439.9 ms | 492.8 ms | **89.2 ms (4.9×)** | **19.4 ms (22.7×)** |
| Anchored regex (`pub unsafe fn \w+\(`, 1,452 files) | 438.9 ms | 491.3 ms | **105.2 ms (4.2×)** | **38.2 ms (11.5×)** |

Without the index, `lancet rg` runs within a few percent of ripgrep (-1%..+5% when the two are run interleaved; `bench/results/baseline-step1.md`); every mode prints the same files as ripgrep.


**File discovery** (`lancet fd` vs `fd 10.5.2`, `rg --files`, `find`; 2026-11-28, crates source tree with 29,984 files, the same arguments for `fd` and `lancet fd`, run interleaved, median of 9, on a busy machine — compare within a row)

| Workload | `find` | `rg --files` | `fd` | lancet fd | lancet fd `--trust-index` |
|---|---:|---:|---:|---:|---:|
| All files (`--no-ignore -t f .`, 29,984) | 440.8 ms | 84.4 ms | 86.4 ms | 112.4 ms | **51.6 ms (1.7×)** |
| Extension + name (`-e toml Cargo`, 630) | — | — | 81.5 ms | **79.7 ms** | **22.2 ms (3.7×)** |
| Size filter (`-S +100ki`, 818) | 379.8 ms | — | 135.0 ms | 162.4 ms | **23.7 ms (5.7×)** |

**Structural search** (`lancet ast` vs `ast-grep 0.51.3`)

| Rust pattern | `ast-grep` | lancet scan | lancet auto | lancet `--trust-index` |
|---|---:|---:|---:|---:|
| `std::mem::transmute($X)` (19 hits) | 1,764.7 ms | **251.1 ms (7.0×)** | **176.6 ms (10.0×)** | **95.3 ms (18.5×)** |
| `$X.unwrap_or_else($F)` (963 hits) | 1,649.2 ms | **268.6 ms (6.1×)** | **245.7 ms (6.7×)** | **153.0 ms (10.8×)** |
| `unreachable!($$$ARGS)` (1,893 hits) | 1,782.2 ms | **484.8 ms (3.7×)** | **526.7 ms (3.4×)** | **343.3 ms (5.2×)** |
| `ThreadPoolBuilder::new()` (75 hits) | 1,716.7 ms | **241.5 ms (7.1×)** | **65.2 ms (26.3×)** | **13.9 ms (123.5×)** |

**Documents & archives** (`lancet` vs `ripgrep-all 0.10.10`, 120 mixed files)

| Format & query | `rga` cold | `rga` cached | lancet scan | lancet auto | lancet `--trust-index` |
|---|---:|---:|---:|---:|---:|
| PDF (`QUARTERLY_REVENUE_ANOMALY`) | 263.5 ms | 67.3 ms | **10.6 ms** | **6.9 ms** | **3.4 ms** |
| DOCX (`SLA_INDEMNITY_CLAUSE`) | 262.0 ms | 67.5 ms | **10.7 ms** | **7.6 ms** | **4.1 ms** |
| XLSX (`H100_CLUSTER_CAPEX`) | *0 hits* | *0 hits* | **11.3 ms** | **7.5 ms** | **3.6 ms** |
| ZIP logs (`RAFT_QUORUM_STALL`) | 274.8 ms | 67.3 ms | **12.2 ms** | **7.1 ms** | **3.5 ms** |
| HWPX (`국가클라우드보안인증검토`) | *0 hits* | *0 hits* | **11.2 ms** | **8.1 ms** | **3.7 ms** |

</details>
