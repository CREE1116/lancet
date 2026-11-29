---
nav_title: "벤치마크 & 경쟁 비교"
title: "벤치마크: 같은 조건끼리 비교"
description: "8개 코드베이스 SUITE.md 수치: auto 모드는 ripgrep·fd·ast-grep과, --trust-index는 zoekt와 비교. tgrep·grix·aft·tensor-grep·probe 결과(COMPETITORS.md) 포함."
lede: "auto 모드는 같은 '항상 최신' 보장을 주는 스캔 도구와, --trust-index는 인덱스만 보는 도구와, 실제 저장소 8개에서 비교합니다."
keywords: "벤치마크 suite competitors zoekt tgrep grix aft tensor-grep probe linux llvm rust 최신성"
source: "https://github.com/CREE1116/lancet/blob/main/bench/results/COMPETITORS.md"
---
2026-11-29, Apple M4 Pro(arm64 macOS, 고사양 모드), 웜 캐시, `hyperfine -N` 5회 중앙값(AST는 3회)으로 쟀습니다. 데이터는 [`suite-0.2.3.json`](https://github.com/CREE1116/lancet/blob/main/bench/results/suite-0.2.3.json)입니다. `auto`, `--trust-index`, `--no-index`의 모든 텍스트 출력을 **`ripgrep 16.0.0`과 바이트 단위로 대조**했습니다.

**같은 보장끼리 비교합니다.** 기본값인 `auto`는 인덱스 뒤에 바뀐 파일을 모두 다시 읽어서 결과가 항상 전체 스캔과 같습니다. 그러니 비교 상대는 ripgrep, git grep, fd, ast-grep입니다. `--trust-index`는 zoekt나 아래의 상주 도구처럼 인덱스만 보고 답합니다. 찾을 리터럴이 없으면 인덱스로 거를 게 없어서, 정규식은 ripgrep과 같은 속도이고 리터럴 없는 AST 패턴은 모든 파일을 파싱해 ast-grep과 비슷한 속도입니다(마지막 열).

![8개 코드베이스에서 lancet과 zoekt의 인덱스 빌드 시간, 디스크 크기, 피크 메모리.](diagram:bench-index-footprint.ko.svg "zoekt보다 인덱스 빌드 4~25배 빠르고, 디스크 9~25배 작고, 피크 메모리 2.0~3.8배 적음.")

![LLVM 19.1의 8개 텍스트 쿼리 유형과 8개 코드베이스 AST 검색 성능.](diagram:bench-workload-profile.ko.svg "희귀/흔한 리터럴, -i, -w, 리터럴 정규식, 리터럴 없는 정규식, 0건, -c, AST 포함.")

## 핵심 8개 코드베이스 벤치마크 (SUITE.md) {#suite-table}

| 코퍼스 | 파일 | lancet 인덱스 (빌드 · 디스크 · 피크) | zoekt 인덱스 (빌드 · 디스크 · 피크) | auto vs rg | trust vs rg | 리터럴 AST vs ast-grep | 리터럴 없음: 정규식 vs rg / AST vs ast-grep |
| --- | ---: | --- | --- | --- | --- | --- | --- |
| Linux v6.12 (C) | 86,680 | 3.3 s · 172 MB · 406 MB | 81 s · 2.8 GB · 1.2 GB | 5.4–10.3× | 11–459× | 5.4× | 1.00× / 0.91× |
| LLVM 19.1 (C++) | 146,319 | 4.3 s · 151 MB · 323 MB | 54 s · 3.6 GB · 1.2 GB | 7.2–8.9× | 35–866× | 2.3× | 1.02× / 0.83× |
| rust 1.83 (Rust) | 49,964 | 1.1 s · 33 MB · 261 MB | 4.4 s · 327 MB · 774 MB | 1.4–9.8× | 2–281× | 2.5× | 1.03× / 1.01× |
| kubernetes 1.31 (Go) | 26,232 | 0.9 s · 40 MB · 291 MB | 4.0 s · 537 MB · 1009 MB | 3.4–5.7× | 8–185× | 2.4× | 1.03× / 0.92× |
| VS Code 1.95 (TS) | 7,708 | 0.3 s · 18 MB · 175 MB | 2.2 s · 245 MB · 552 MB | 1.9–3.8× | 3–60× | 3.4× | 1.03× / 0.95× |
| Django 5.1 (Python) | 6,815 | 0.2 s · 8 MB · 128 MB | 1.1 s · 95 MB · 290 MB | 2.3–2.8× | 10–62× | 1.5× | 1.03× / 0.86× |
| CPython 3.13 (C/Py) | 4,882 | 0.2 s · 14 MB · 177 MB | 3.5 s · 227 MB · 507 MB | 2.7–5.3× | 5–29× | 2.7× | 1.04× / 0.81× |
| Spring 6.1 (Java) | 10,163 | 0.3 s · 16 MB · 198 MB | 1.9 s · 146 MB · 396 MB | 3.0–5.4× | 6–108× | 3.0× | 1.04× / 1.11× |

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
