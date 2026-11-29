# 벤치마크

[English](./benchmarks.md) · README에는 요약만 있고, 전체 표는 여기 있습니다.

**같은 보장끼리 비교합니다.** 기본값인 auto 모드는 인덱스 뒤에 바뀐 파일을 모두 다시 읽어서 결과가 항상 전체 스캔과 같습니다. 그러니 같은 보장을 주는 스캔 도구(ripgrep, ugrep, git grep, fd, ast-grep)와 비교합니다. `--trust-index`는 zoekt처럼 인덱스만 보고 답하니 그런 도구와 비교합니다. 인덱스는 열지 않아도 되는 파일만 고르고, 남은 후보는 스캔과 같은 코드로 확인합니다.

**코드베이스 8개, 언어 7개**([`bench/suite.py`](../bench/suite.py), 전체 표는 [`bench/results/SUITE.md`](../bench/results/SUITE.md)). 모든 모드의 모든 텍스트 출력을 ripgrep과 바이트 단위로 대조했습니다. AST 매치 집합은 ast-grep과 교차 검증했고, 스캔 범위 차이(`lancet --lang cpp`는 `.h` 헤더도 파싱하지만 `ast-grep -l cpp`는 빼고 봄, `if`와 `if-else` 문 매칭)는 문서에 적었습니다.

| 코퍼스 | 파일 | 인덱스 빌드 · 크기 (lancet / zoekt) | 리터럴 있는 텍스트: auto / trust vs rg | 리터럴 있는 AST vs ast-grep | 리터럴 없음: 정규식 vs rg / AST vs ast-grep |
|---|---:|---|---|---|---|
| Linux v6.12 (C) | 86,680 | 3.3 s · 172 MB / 81 s · 2.8 GB | 5.4~10.3배 / 11~459배 | 5.4배 | 1.00배 / 0.91배 |
| LLVM 19.1 (C++) | 146,319 | 4.3 s · 151 MB / 54 s · 3.6 GB | 7.2~8.9배 / 35~866배 | 2.3배 | 1.02배 / 0.83배 |
| rust 1.83 (Rust) | 49,964 | 1.1 s · 33 MB / 4.4 s · 327 MB | 1.4~9.8배 / 2~281배 | 2.5배 | 1.03배 / 1.01배 |
| kubernetes 1.31 (Go) | 26,232 | 0.9 s · 40 MB / 4.0 s · 537 MB | 3.4~5.7배 / 8~185배 | 2.4배 | 1.03배 / 0.92배 |
| VS Code 1.95 (TS) | 7,708 | 0.3 s · 18 MB / 2.2 s · 245 MB | 1.9~3.8배 / 3~60배 | 3.4배 | 1.03배 / 0.95배 |
| Django 5.1 (Python) | 6,815 | 0.2 s · 8 MB / 1.1 s · 95 MB | 2.3~2.8배 / 10~62배 | 1.5배 | 1.03배 / 0.86배 |
| CPython 3.13 (C/Python) | 4,882 | 0.2 s · 14 MB / 3.5 s · 227 MB | 2.7~5.3배 / 5~29배 | 2.7배 | 1.04배 / 0.81배 |
| Spring 6.1 (Java) | 10,163 | 0.3 s · 16 MB / 1.9 s · 146 MB | 3.0~5.4배 / 6~108배 | 3.0배 | 1.04배 / 1.11배 |

**찾을 리터럴이 없을 때**(`\w+\s*=\s*\d{6,}`, `if ($C) { $$$B }`): 인덱스로 거를 게 없으니 비교 도구와 같은 일을 합니다. 정규식은 ripgrep과 같은 속도(1.00~1.04배)이고, 리터럴 없는 AST 패턴은 모든 파일을 파싱해서 ast-grep과 비슷한 속도(0.8~1.1배)입니다. LLVM에서는 lancet이 `.h` 헤더 13,121개를 더 파싱하고 매치 6,820개를 더 찾습니다.

> **인덱스·에이전트 검색 도구**(`tgrep`, `grix`, `aft`, `tensor-grep`, `probe`, lancet 0.1.x로 쟀고 그 뒤로 다시 재지 않음, [`bench/results/COMPETITORS.md`](../bench/results/COMPETITORS.md)): 상주 데몬이나 인덱스만 믿는 도구는 인덱싱한 내용으로 답하니, 같은 조건의 비교 상대는 `--trust-index`입니다. 그 측정에서 lancet은 데몬 없이 **편집 직후(0 ms) 20/20 최신성**을 지켰고(`aft` 워처와 `tgrep` 서버리스는 0 ms에서 0/20), 인덱스는 Linux에서 `aft`/`tgrep`의 **1/3~1/7 크기**, 빌드 피크 메모리는 `grix`의 **약 1/3**, `rg`와 매치 수 **20/20 일치**였고, 리터럴 AST 검색은 4개 코퍼스 모두에서 가장 빨랐습니다(Linux `1.7 s`, `ast-grep` `10.7 s`, `aft` `43.0 s`). 그때 `grix --no-auto-index`는 Linux 희귀 리터럴에서 더 빨랐고(`11.5 ms` 대 `43.6 ms`, 지금 lancet `--trust-index`는 8.0 ms), 상주 `tgrep serve`는 리터럴 있는 정규식(Rust, LLVM)에서, 상주 `aft`는 Rust 희귀 리터럴에서 lancet auto 모드보다 빨랐습니다.

<p align="center">
  <img src="assets/bench-index-footprint.ko.svg" width="100%" alt="8개 코드베이스에서 lancet과 zoekt의 인덱스 빌드 시간, 디스크 크기, 피크 메모리 비교: lancet은 4~25배 빠르게 빌드되고 9~25배 작으며 메모리를 2.0~3.8배 적게 씁니다.">
</p>

<p align="center">
  <img src="assets/bench-workload-profile.ko.svg" width="100%" alt="LLVM 19.1의 8개 텍스트 쿼리 유형별 ripgrep 대비 속도 배수와, 8개 코드베이스의 리터럴 있는/없는 AST 검색의 ast-grep 대비 속도.">
</p>

2026-11-29, Apple M4 Pro(macOS, 고사양 모드, 웜 캐시, `hyperfine -N` 5회 중앙값, AST는 3회)에서 ripgrep 16.0.0, fd 10.5.2, ast-grep 0.51.3, ugrep 7.8.5, zoekt로 쟀습니다. 데이터는 [`bench/results/suite-0.2.3.json`](../bench/results/suite-0.2.3.json)이고, 차트는 [`bench/readme_figures.py`](../bench/readme_figures.py)로 다시 만듭니다. 다른 기계, 특히 Linux x86_64에서 재현해 주시면 이슈로 남겨 주세요. [`bench.yml`](../.github/workflows/bench.yml)이 릴리스마다 GitHub의 Linux x86_64 러너에서 같은 벤치를 다시 돌립니다(`python3 bench/suite.py --fetch`가 고정된 코퍼스를 받아 옵니다). 공유 러너는 측정 잡음이 커서 절대 시간보다 배율을 보세요.

<details>
<summary><b>크레이트 소스 코퍼스 (파일 28,352개, 452.6 MiB) — 검색·탐색·AST·문서</b></summary>

[`bench/run_bench.py`](../bench/run_bench.py), [`bench/bench_competitors.py`](../bench/bench_competitors.py), [`bench/official_suite.sh`](../bench/official_suite.sh)로 재현합니다. 콜드 인덱스 빌드 **1.17초** (36.3 MiB, 원본의 8.0%), 변경 없는 동기화 **64.6 ms**.

**텍스트 검색** (`lancet rg` vs `ripgrep 16.0.0`; 2026-11-28 현재 크레이트 소스 트리에서 다시 잼, 파일 29,792개 / 703.5 MiB, 인덱스 2.87초 / 41.2 MiB; 대소문자 무시 파일 목록 `-i -l -F`)

| 쿼리 | `rg` | lancet `--no-index` | lancet auto | lancet `--trust-index` |
|---|---:|---:|---:|---:|
| 희귀 리터럴 (`ThreadPoolBuilder`, 파일 32개) | 432.0 ms | 487.3 ms | **77.6 ms (5.6×)** | **6.8 ms (63.5×)** |
| 일반 리터럴 (`unwrap_or_else`, 파일 590개) | 439.9 ms | 492.8 ms | **89.2 ms (4.9×)** | **19.4 ms (22.7×)** |
| 정규식 (`pub unsafe fn \w+\(`, 파일 1,452개) | 438.9 ms | 491.3 ms | **105.2 ms (4.2×)** | **38.2 ms (11.5×)** |

인덱스 없이는 ripgrep과 몇 퍼센트 차이로 비슷합니다(번갈아 재면 -1%~+5%, `bench/results/baseline-step1.md`). 모든 모드가 ripgrep과 같은 파일을 출력합니다.

**파일 탐색** (`lancet fd` vs `fd 10.5.2`, `rg --files`, `find`. 2026-11-28, 크레이트 소스 트리 파일 29,984개, `fd`와 `lancet fd`에 같은 인자, 번갈아 9번 잰 중앙값. 바쁜 기계에서 쟀으므로 같은 줄 안에서 비교하세요)

| 작업 | `find` | `rg --files` | `fd` | lancet fd | lancet fd `--trust-index` |
|---|---:|---:|---:|---:|---:|
| 전체 파일 목록 (`--no-ignore -t f .`, 29,984) | 440.8 ms | 84.4 ms | 86.4 ms | 112.4 ms | **51.6 ms (1.7×)** |
| 확장자 + 이름 (`-e toml Cargo`, 630) | — | — | 81.5 ms | **79.7 ms** | **22.2 ms (3.7×)** |
| 크기 필터 (`-S +100ki`, 818) | 379.8 ms | — | 135.0 ms | 162.4 ms | **23.7 ms (5.7×)** |

**구조 검색** (`lancet ast` vs `ast-grep 0.51.3`)

| Rust 패턴 | `ast-grep` | lancet scan | lancet auto | lancet `--trust-index` |
|---|---:|---:|---:|---:|
| `std::mem::transmute($X)` (19건) | 1,764.7 ms | **251.1 ms (7.0×)** | **176.6 ms (10.0×)** | **95.3 ms (18.5×)** |
| `$X.unwrap_or_else($F)` (963건) | 1,649.2 ms | **268.6 ms (6.1×)** | **245.7 ms (6.7×)** | **153.0 ms (10.8×)** |
| `unreachable!($$$ARGS)` (1,893건) | 1,782.2 ms | **484.8 ms (3.7×)** | **526.7 ms (3.4×)** | **343.3 ms (5.2×)** |
| `ThreadPoolBuilder::new()` (75건) | 1,716.7 ms | **241.5 ms (7.1×)** | **65.2 ms (26.3×)** | **13.9 ms (123.5×)** |

**문서·압축 파일** (`lancet` vs `ripgrep-all 0.10.10`, 혼합 파일 120개)

| 형식·쿼리 | `rga` 콜드 | `rga` 캐시 | lancet scan | lancet auto | lancet `--trust-index` |
|---|---:|---:|---:|---:|---:|
| PDF (`QUARTERLY_REVENUE_ANOMALY`) | 263.5 ms | 67.3 ms | **10.6 ms** | **6.9 ms** | **3.4 ms** |
| DOCX (`SLA_INDEMNITY_CLAUSE`) | 262.0 ms | 67.5 ms | **10.7 ms** | **7.6 ms** | **4.1 ms** |
| XLSX (`H100_CLUSTER_CAPEX`) | *0건* | *0건* | **11.3 ms** | **7.5 ms** | **3.6 ms** |
| ZIP 로그 (`RAFT_QUORUM_STALL`) | 274.8 ms | 67.3 ms | **12.2 ms** | **7.1 ms** | **3.5 ms** |
| HWPX (`국가클라우드보안인증검토`) | *0건* | *0건* | **11.2 ms** | **8.1 ms** | **3.7 ms** |

</details>
