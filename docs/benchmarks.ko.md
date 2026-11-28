# 벤치마크

[English](./benchmarks.md) · README에는 요약만 있고, 전체 표는 여기 있습니다. 0.2.0 재확인은 본문 끝에 있습니다.


**코드베이스 8개, 언어 7개**([`bench/suite.py`](../bench/suite.py), 전체 표는 [`bench/results/SUITE.md`](../bench/results/SUITE.md)). lancet의 모든 텍스트 출력을 ripgrep과 바이트 단위로 대조했고, AST 매치 집합은 ast-grep과 교차 검증하되 스캔 범위 차이(`.h` 헤더 포함 여부 등)와 문장 매칭 차이(`if` vs `if-else`)는 문서에 명시했습니다.

| 코퍼스 | 파일 | 인덱스 빌드 · 크기 (lancet / zoekt) | 텍스트: auto / trust vs rg | 리터럴 AST vs ast-grep |
|---|---:|---|---|---|
| Linux v6.12 (C) | 86,680 | 3.3 s · 134 MB / 82 s · 2.9 GB | 5.8~7.5배 / 13~403배 | 4.0배 |
| LLVM 19.1 (C++) | 146,319 | 4.7 s · 122 MB / 53 s · 3.7 GB | 6.1~8.0배 / 34~786배 | 2.3배 |
| rust 1.83 (Rust) | 49,964 | 1.2 s · 29 MB / 4.9 s · 327 MB | 1.5~9.6배 / 2~273배 | 1.8배 |
| kubernetes 1.31 (Go) | 26,232 | 1.0 s · 30 MB / 4.1 s · 537 MB | 3.5~5.8배 / 9~210배 | 1.9배 |
| VS Code 1.95 (TS) | 7,708 | 0.4 s · 12 MB / 2.4 s · 245 MB | 2.1~3.9배 / 4~63배 | 2.7배 |
| Django 5.1 (Python) | 6,815 | 0.2 s · 7 MB / 1.2 s · 95 MB | 2.4~2.9배 / 10~60배 | 1.4배 |
| CPython 3.13 (C/Python) | 4,882 | 0.3 s · 10 MB / 3.7 s · 227 MB | 3.0~5.4배 / 5~30배 | 2.6배 |
| Spring 6.1 (Java) | 10,163 | 0.3 s · 12 MB / 1.9 s · 146 MB | 2.9~5.3배 / 6~95배 | 3.1배 |

lancet이 **이기지 못하는** 곳: 리터럴 없는 정규식(인덱스가 걸러 줄 게 없어 ripgrep과 같거나 최대 1.4배 느림)과 리터럴 없는 구조 AST 패턴(ast-grep 속도의 0.6~1.0배). 자세한 내용은 [docs/why-one-tool.ko.md 7절](./why-one-tool.ko.md#7-lancet이-이기지-못하는-곳).

> **에이전트·인덱스 경쟁 도구(`tgrep`, `grix`, `aft`, `tensor-grep`, `probe`) 비교 — [`bench/results/COMPETITORS.md`](../bench/results/COMPETITORS.md):**
> 상주 프로세스 없이도 **편집 직후(0 ms) 20/20 신선도**를 지키고(`aft` 워처 지연·`tgrep` 서버리스는 `0/20`), 인덱스는 `aft`/`tgrep` 대비 **1/3~1/7 크기**(Linux 기준 `141.8 MB` vs `368.5 MB`/`955.2 MB`), 빌드 피크 메모리는 `grix`의 **약 1/3**(`353.5 MB` vs `1,001.6 MB`; LLVM `272.0 MB` vs `893.6 MB`)이며, `rg` 매치 수 일치 **20/20**과 4개 코퍼스 전부에서 가장 빠른 리터럴 AST 검색(Linux `1.7 s` vs `ast-grep` `10.7 s` / `aft` `43.0 s`)을 단일 바이너리에서 제공합니다. 다만 **모든 항목에서 1등은 아닙니다**: 상주 `tgrep serve`는 Rust/LLVM `regex with literal`(`119.2 ms`/`19.9 ms` vs `lancet auto` `508.7 ms`/`295.8 ms`)에서, `grix --no-auto-index`는 Linux 희귀 리터럴(`11.5 ms` vs `--trust-index` `43.6 ms`)에서, 상주 `aft`는 Rust 희귀 리터럴(`8.5 ms` vs `lancet auto` `73.5 ms`)에서 더 빠릅니다. (`Apple Silicon macOS arm64` 단일 머신 측정치이며 Linux x86_64 재현 검증은 열려 있습니다.)

<p align="center">
  <img src="assets/bench-index-footprint.ko.svg" width="100%" alt="8개 코드베이스에서 lancet과 zoekt의 인덱스 빌드 시간, 디스크 크기, 피크 메모리 비교: lancet은 4~25배 빠르게 빌드되고 9~30배 작으며 메모리를 3.2~5.0배 적게 씁니다.">
</p>

<p align="center">
  <img src="assets/bench-workload-profile.ko.svg" width="100%" alt="LLVM 19.1의 8개 텍스트 쿼리 유형별 ripgrep 대비 속도 배수 및 8개 코드베이스의 리터럴 포함/미포함 AST 검색의 ast-grep 대비 속도 비교.">
</p>

위 차트들은 Apple M4 Pro(웜 캐시, `hyperfine` 5회 중앙값)에서 측정한 [`bench/results/suite-final.json`](../bench/results/suite-final.json)과 [`bench/results/failure_modes.json`](../bench/results/failure_modes.json) 데이터를 바탕으로 [`bench/readme_figures.py`](../bench/readme_figures.py)로 생성했습니다. 인덱스 없는 `--no-index` / `scan` 모드에서는 텍스트 검색이 ripgrep과 같은 속도이며, 위 배수는 인덱스에서 나옵니다.

**0.2.0에서 다시 확인 (2026-11-29):** 0.2.0 빌드로 전체 스위트를 다시 돌렸습니다([`bench/results/suite-0.2.0.json`](../bench/results/suite-0.2.0.json)). 8개 코드베이스의 모든 쿼리에서 lancet의 모든 모드(auto, `--trust-index`, `--no-index`)가 ripgrep과 똑같이 출력했고, 희귀 리터럴의 ripgrep 대비 배수도 차트와 측정 잡음 범위 안에서 같았습니다(예: auto 모드 Linux 7.3배 → 7.1배, LLVM 7.7배 → 8.0배). 그 측정 중에는 기계가 더 바빴기 때문에 차트는 조용할 때 잰 값을 유지합니다. 인덱스 빌드 시간은 따로 번갈아 다시 쟀고 그대로입니다(Linux: 0.1.5와 0.2.0 모두 2.5초).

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
