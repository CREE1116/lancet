---
nav_title: "벤치마크 & 경쟁 비교"
title: "벤치마크: 같은 조건끼리 비교"
description: "8개 코드베이스 SUITE.md 수치: auto 모드는 ripgrep·fd·ast-grep과, --trust-index는 zoekt와 비교. tgrep·grix·aft·tensor-grep·probe 결과(COMPETITORS.md) 포함."
lede: "auto 모드는 같은 '항상 최신' 보장을 주는 스캔 도구와, --trust-index는 인덱스만 보는 도구와, 실제 저장소 8개에서 비교합니다."
keywords: "벤치마크 suite competitors zoekt tgrep grix aft tensor-grep probe linux llvm rust 최신성"
source: "https://github.com/CREE1116/lancet/blob/main/bench/results/COMPETITORS.md"
---
<!--b:date-->2026-12-07<!--/b-->, <!--b:machine-->GitHub Actions ubuntu-latest (4 vCPU x86_64)<!--/b-->에서 웜 캐시, `hyperfine -N` 5회 중앙값(AST는 3회)으로 쟀습니다. 릴리스마다 [`bench.yml`](https://github.com/CREE1116/lancet/blob/main/.github/workflows/bench.yml)이 벤치를 다시 돌려 이 숫자들을 바꿉니다. 공유 러너는 잡음이 커서 절대 시간보다 배율을 보세요. `auto`, `--trust-index`, `--no-index`의 모든 텍스트 출력을 **`ripgrep 16.0.0`과 바이트 단위로 대조**했습니다.

**같은 보장끼리 비교합니다.** 기본값인 `auto`는 인덱스 뒤에 바뀐 파일을 모두 다시 읽어서 결과가 항상 전체 스캔과 같습니다. 그러니 비교 상대는 ripgrep, git grep, fd, ast-grep입니다. `--trust-index`는 zoekt나 아래의 상주 도구처럼 인덱스만 보고 답합니다. 찾을 리터럴이 없으면 인덱스로 거를 게 없어서, 정규식은 ripgrep과 같은 속도이고 리터럴 없는 AST 패턴은 모든 파일을 파싱해 ast-grep과 비슷한 속도입니다(마지막 열).

![8개 코드베이스에서 lancet과 zoekt의 인덱스 빌드 시간, 디스크 크기, 피크 메모리.](diagram:bench-index-footprint.ko.svg "lancet 인덱스의 빌드 시간, 디스크 크기, 피크 메모리를 zoekt와 비교.")

![LLVM 19.1의 8개 텍스트 쿼리 유형과 8개 코드베이스 AST 검색 성능.](diagram:bench-workload-profile.ko.svg "희귀/흔한 리터럴, -i, -w, 리터럴 정규식, 리터럴 없는 정규식, 0건, -c, AST 포함.")

## 핵심 8개 코드베이스 벤치마크 (SUITE.md) {#suite-table}

<!--b:suite_full-->

| 코퍼스 | 파일 | lancet 인덱스 (빌드 · 디스크 · 피크) | zoekt 인덱스 (빌드 · 디스크 · 피크) | auto vs rg | trust vs rg | 리터럴 AST vs ast-grep | 리터럴 없음: 정규식 vs rg / AST vs ast-grep |
| --- | ---: | --- | --- | --- | --- | --- | --- |
| Linux v6.12 (C) | 86,680 | 6.7 s · 172 MB · 326 MB | 113 s · 2.8 GB · 1013 MB | 1.6~2.7배 | 4~190배 | 5.5배 | 0.95배 / 1.02배 |
| LLVM 19.1 (C++) | 146,319 | 6.0 s · 151 MB · 261 MB | 79 s · 3.6 GB · 1.8 GB | 1.9~2.3배 | 13~299배 | 2.5배 | 0.95배 / 0.86배 |
| rust 1.83 (Rust) | 49,964 | 2.7 s · 33 MB · 213 MB | 7.3 s · 327 MB · 689 MB | 0.9~1.8배 | 2~84배 | 2.0배 | 1.02배 / 1.38배 |
| kubernetes 1.31 (Go) | 26,232 | 2.2 s · 40 MB · 210 MB | 7.1 s · 537 MB · 1.2 GB | 1.5~2.1배 | 4~67배 | 2.1배 | 1.12배 / 1.12배 |
| VS Code 1.95 (TS) | 7,708 | 0.7 s · 18 MB · 129 MB | 3.9 s · 245 MB · 562 MB | 1.2~2.4배 | 2~28배 | 3.4배 | 1.10배 / 1.10배 |
| Django 5.1 (Python) | 6,815 | 0.4 s · 8 MB · 88 MB | 1.8 s · 95 MB · 277 MB | 1.5~2.2배 | 3~27배 | 1.5배 | 1.35배 / 1.19배 |
| CPython 3.13 (C/Py) | 4,882 | 0.6 s · 14 MB · 130 MB | 5.8 s · 227 MB · 506 MB | 1.2~2.3배 | 2~18배 | 2.5배 | 0.84배 / 1.27배 |
| Spring 6.1 (Java) | 10,163 | 0.8 s · 16 MB · 157 MB | 3.0 s · 146 MB · 342 MB | 1.5~2.0배 | 4~24배 | 4.7배 | 1.26배 / 1.19배 |

<!--/b-->

## 에이전트 32개가 한 디렉토리에서 {#concurrency}

모델 없이 프로세스로 흉내 낸 에이전트들이 Django 저장소 하나를 20초 동안 검색하고, 읽고, 고치며, 편집할 때마다 방금 쓴 내용을 검색합니다. GitHub의 4 vCPU Linux 러너에서 잰 값입니다([`bench/concurrency.py`](https://github.com/CREE1116/lancet/blob/main/bench/concurrency.py), [실행 기록](https://github.com/CREE1116/lancet/actions/runs/46720661887)). 작업 비율(희귀 리터럴 검색 40%, 흔한 식별자 개수 15%, 범위 읽기 25%, 편집 20%)은 가정입니다.

| 에이전트 32개 | lancet | `rg` + 단순 읽기·쓰기 |
| --- | ---: | ---: |
| 검색 중앙값 | 483 ms | 974 ms |
| 초당 작업 수 | 58 | 40 |
| 유실된 편집 | **0** / 241 (충돌 190번 감지 후 재시도) | **14** / 164 |
| 방금 쓴 내용을 못 찾은 검색 | 0 | 0 |
| 메모리 사용량 (에이전트 전체) | 114 MiB | 150 MiB |

Linux 커널(파일 6만 개)에서는 에이전트 32개일 때 검색 중앙값이 4.7초, ripgrep은 9.9초입니다. 모든 질의가 여전히 모든 파일의 변경 여부를 확인하므로 어느 쪽이든 코어 4개가 포화됩니다. `--trust-index`는 같은 곳에서 0.3초에 답하지만 인덱스 뒤에 쓴 내용은 전부 놓칩니다.

## 인덱스·에이전트 도구 비교 (COMPETITORS.md) {#competitors}

재현 스크립트: [`bench/competitors_agents.py`](https://github.com/CREE1116/lancet/blob/main/bench/competitors_agents.py) ([전체 원시 표](https://github.com/CREE1116/lancet/blob/main/bench/results/COMPETITORS.md)).

### 수정 직후 0 ms 최신성 & 정확도 (Django .py 20개 수정) {#comp-freshness}

| 도구 / 모드 | 새 토큰 탐지 (0 ms) | 삭제 토큰 잔존 (0 ms) | 20/20 rg 줄 수 일치 |
| --- | --- | --- | --- |
| `lancet rg` (`auto`) | **20 / 20** | 0 / 20 | **20 / 20** |
| `lancet rg --trust-index` | 0 / 20 | 0 / 20 | **20 / 20** |
| `grix` (auto) | **20 / 20** | 0 / 20 | 19 / 20 (LLVM 리터럴 없는 정규식 2줄 누락) |
| `tgrep` (서버리스) | 0 / 20 | 0 / 20 | **20 / 20** |
| `tgrep serve` (상주 데몬) | **20 / 20** | 0 / 20 | **20 / 20** |
| `aft` (상주 stdio + 워처) | 0 / 20 (~1.5 s 대기 필요) | 0 / 20 | 일부 파일 누락 (Rust 49,031 vs 49,964) |

### 같은 조건끼리 정리 {#comp-honest}

> [!NOTE] lancet 0.1.x로 쟀고, 그 뒤로 다시 재지 않았습니다
> - **lancet `auto`와 같은 보장(항상 최신, 데몬 없음):** lancet은 새 파일 20개를 0 ms에 모두 찾았고, `aft` 워처와 서버리스 `tgrep`은 0 ms에 0/20이었습니다.
> - **인덱스만 보는 도구, 상주 도구 vs `--trust-index`:** `grix --no-auto-index`가 Linux 희귀 리터럴에서 앞섰습니다(당시 11.5 ms 대 43.6 ms, 지금 lancet `--trust-index`는 8.0 ms). 상주 `tgrep serve`(Rust, LLVM의 리터럴 있는 정규식)와 상주 `aft`(Rust 희귀 리터럴, 메모리 587~1,260 MB)는 lancet `auto` 모드보다 빨랐습니다. `auto`는 검색마다 디스크를 확인하는 비용을 냅니다.
> - **크기:** lancet 인덱스는 Linux에서 `aft`/`tgrep`의 1/3~1/7, 빌드 피크 메모리는 `grix`의 약 1/3이었고, 리터럴 AST 검색은 Django, Rust, Linux, LLVM에서 가장 빨랐습니다.
