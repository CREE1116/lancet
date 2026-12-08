<div align="center">

<img src="docs/assets/logo.svg" width="88" height="88" alt="">

# Lancet (란셋)

**대규모 에이전트 작업을 위한 빠르고 안전한 도구.**

[![CI](https://github.com/CREE1116/lancet/actions/workflows/ci.yml/badge.svg)](https://github.com/CREE1116/lancet/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#라이선스)
[![Claude Code: hook](https://img.shields.io/badge/Claude%20Code-hook-cc785c.svg)](./docs/agent-setup.md)
[![Codex: hook](https://img.shields.io/badge/Codex-hook-555.svg)](./docs/agent-setup.md)
[![Antigravity: hook](https://img.shields.io/badge/Antigravity-hook-4285f4.svg)](./docs/agent-setup.md)

[웹사이트·체험 데모](https://cree1116.github.io/lancet/ko/) · [공식 문서](https://cree1116.github.io/lancet/ko/docs/) · [English](./README.md) · [벤치마크](./docs/benchmarks.ko.md) · [작동 원리](./docs/how-it-works.ko.md) · [왜 도구 하나인가](./docs/why-one-tool.ko.md)

</div>

> **빠른 검색만 필요하다면?** lancet은 파일을 찾고, 읽고, *고치는* 일까지 하는 하나의 도구입니다. Claude Code, Codex, Antigravity에 붙이면 편집도 lancet이 맡는데, 셸을 거치는 편집은 에이전트의 자체 편집 도구보다 토큰을 더 쓸 수 있습니다. 속도만 원한다면 같은 엔진과 같은 인덱스를 쓰는 단일 도구를 쓰세요.
>
> - [**lancet-grep**](https://github.com/CREE1116/lancet-grep): ripgrep과 바이트 단위로 같은 출력을 항상 최신인 인덱스로
> - lancet-fd, lancet-cat: 준비 중

<p align="center">
  <img src="docs/assets/bench-suite.ko.svg" width="100%" alt="8개 코드베이스·7개 언어에서 항상 최신인 auto 모드와 --trust-index로 한 lancet의 희귀 리터럴 검색 시간을 ripgrep과 비교한 차트. 출력은 ripgrep과 바이트 단위로 같습니다.">
</p>

기존 도구는 하나를 포기합니다. 전수조사는 최신이지만 느리고, 인덱스는 빠르지만 낡고, 단순 덮어쓰기는 편집을 잃습니다. 에이전트 하나일 땐 괜찮지만, 수십 개가 한 디렉토리를 다루면 이 문제가 한꺼번에 터지고, 도구는 그래도 종료 코드 0을 냅니다. lancet은 아무것도 포기하지 않습니다.

| 에이전트 수십 개가 동시에 쓸 때 | 전수조사 (`rg`, `fd`) | 인덱스 (zoekt) | **lancet** |
|---|---|---|---|
| 큰 저장소에서 속도 | 느림 (매번 전부 읽음) | 빠름 | 빠름 |
| 방금 고친 내용 검색 | ✓ | ✗ (재인덱싱 전까지) | ✓ (기본값) |
| 인덱스 크기 | 없음 | 원본의 <!--b:zoekt_x-->2.1~2.8배<!--/b--> | 원본의 <!--b:idx_pct-->10~30%<!--/b--> |
| 동시 편집 | 유실 (`sed`, 단순 덮어쓰기) | — | 유실 없음 (버전 확인, 일괄 적용) |

**필요하면 어느 쪽으로든.** 같은 명령, 같은 출력에 플래그만 바꾸면 됩니다.

<p align="center"><code>--no-index</code> (rg처럼) &nbsp;◀── <b>auto</b>, 기본값 ──▶&nbsp; <code>--trust-index</code> (zoekt처럼)</p>

정확해야 할 땐 최신으로, 속도가 우선일 땐 인덱스만으로 답합니다. 낡은 결과가 기본값이 되는 일은 없습니다.

**같은 바이너리 안에 함께 있는 것:**

- **그대로 대체.** `lancet rg`와 `lancet fd`는 ripgrep, fd와 같은 플래그를 받고 같은 출력을 냅니다(CI에서 299개 케이스로 확인). `lancet agents install`을 하면 Claude Code, Codex, Antigravity가 자기 `rg`/`fd`를 lancet으로 실행합니다.
- **트랜잭션처럼 커밋되는 편집.** `read`가 파일마다 `rev`를 알려 주고, `edit`, `write`, `patch`, `rename`, `ast --apply`는 잠금 아래에서 파일이 아직 그 rev일 때만 쓰며, 여러 파일 변경은 전부 적용되거나 하나도 적용되지 않습니다. Claude Code의 Edit도 자기가 읽은 뒤 바뀐 파일에는 쓰지 않는데, lancet은 이 확인을 에이전트와 도구 사이에서도 지킵니다.
- **실수는 쓰기 전에 거부.** 애매한 `--old-string`, 새 구문 오류, 밀린 줄에 떨어지는 두 번째 편집, 문서나 바이너리에 쓰기. `rename`은 17개 언어에서 스코프를 다시 해석하고 주석과 문자열은 건드리지 않습니다.
- **문서도 같은 줄 번호로.** PDF, 엑셀, 한글(HWP) 문서, 압축 파일.

## 부하 아래에서

에이전트 32개(모델 없이 프로세스로 흉내 냄)가 Django 저장소 하나를 20초 동안 동시에 검색하고, 읽고, 고쳤습니다. GitHub의 4 vCPU Linux 러너에서 [`bench/concurrency.py`](./bench/concurrency.py)로 쟀고([실행 46720661887](https://github.com/CREE1116/lancet/actions/runs/46720661887)), 에이전트는 편집할 때마다 방금 쓴 내용을 검색해 봅니다.

| 에이전트 32개, 디렉토리 하나 | lancet | `rg` + 그냥 읽고 쓰기 |
|---|---:|---:|
| 검색 중앙값 | 483 ms | 974 ms |
| 초당 작업 수 | 58 | 40 |
| 유실된 편집 | **0** / 241 (충돌 190번 감지 후 재시도) | **14** / 164 |
| 방금 쓴 내용을 못 찾은 검색 | 0 | 0 |
| 메모리 사용량 (에이전트 전체) | 114 MiB | 150 MiB |

Linux 커널(파일 6만 개)에서는 에이전트 32개일 때 검색 중앙값이 4.7초, ripgrep은 9.9초입니다. 어느 쪽이든 코어 4개가 포화되고, 모든 질의가 여전히 모든 파일의 변경 여부를 확인합니다. `--trust-index`는 같은 곳에서 0.3초에 답하지만 인덱스 뒤에 쓴 내용은 전부 놓칩니다. 작업 비율(희귀 리터럴 검색 40%, 흔한 식별자 개수 15%, 범위 읽기 25%, 편집 20%)은 가정이며 스크립트에 적어 두었습니다.

## 설치

```bash
curl -fsSL https://raw.githubusercontent.com/CREE1116/lancet/main/install.sh | sh     # macOS / Linux
irm https://raw.githubusercontent.com/CREE1116/lancet/main/install.ps1 | iex         # Windows
brew tap CREE1116/lancet https://github.com/CREE1116/lancet && brew install lancet   # Homebrew
```

설치 스크립트는 설치 전에 압축 파일의 SHA-256을 검증하고, 릴리스 파일마다 서명된 빌드 출처 증명이 붙습니다(`gh attestation verify <파일> --repo CREE1116/lancet`). crates.io에도 있습니다: `cargo install lancet`. 전체 바이너리는 모든 문법과 문서 어댑터를 넣어 약 40 MB입니다. cargo, 4 MB짜리 텍스트 전용 빌드 같은 다른 방법은 [설치 안내](https://cree1116.github.io/lancet/ko/docs/)에 있고, [제거 방법](https://cree1116.github.io/lancet/ko/docs/#uninstall)도 거기 있습니다.

## 1분 사용법

```bash
lancet index .                                    # 선택: 다시 돌리지 않아도 결과는 항상 최신
lancet fd -e rs                                   # fd의 플래그와 출력
lancet rg -w retries src                          # ripgrep의 플래그와 출력, 인덱스로
lancet read src/net.rs --symbol retry_limit       # 함수 하나와 그 rev
lancet refs retry_limit src                       # 정의와 모든 사용처
lancet ast '$X.unwrap()' src --lang rs --rewrite '$X?'           # 구조적 리라이트, 미리보기
lancet edit src/net.rs --old-string 'retries = 3' --new-string 'retries = 5' --rev <REV> --apply
git diff | lancet patch --apply                   # 모든 파일에 적용하거나 하나도 안 하거나
```

큰 변경(브랜치 전환, 대규모 리팩터) 뒤에는 `lancet index .`를 다시 돌리면 검색이 계속 빠릅니다. 결과는 어느 쪽이든 정확합니다. 모든 쓰기는 `--apply` 전까지 diff만 보여 줍니다(`-q`면 요약과 새 rev만). 작은 예제 프로젝트에서 [브라우저로 직접 실행해 보세요](https://cree1116.github.io/lancet/ko/#try). 출력은 실제 바이너리로 녹화한 것입니다.

## 왜 lancet인가

에이전트는 도구를 이어 붙여 일하고, 문제는 도구 *사이*에서 터집니다. 아래 숫자는 모두 이 저장소의 스크립트로 다시 잴 수 있고([`bench/failure_modes.py`](./bench/failure_modes.py), [`bench/suite.py`](./bench/suite.py), CI 호환성 작업), 각각 무엇을 비교했는지 적었습니다. 시간은 <!--b:machine-->GitHub Actions ubuntu-latest (4 vCPU x86_64)<!--/b-->에서 돈 최신 릴리스 벤치마크([`bench.yml`](./.github/workflows/bench.yml)) 결과이고, 릴리스마다 새로 바뀝니다.

| | 무엇을 비교했나 |
|---|---|
| **유실 0 / 800** | 에이전트 4개가 같은 파일을 읽고-고치고-다시 씀. 버전 확인 없이 그냥 읽고 다시 쓰면(`sed`, 스크립트, 많은 도구가 이렇게 함) 업데이트 800개 중 600개가 사라졌고, 같은 흐름에 lancet의 `--rev` 확인을 넣으면 0개. 진 쪽은 `conflict`를 받고 다시 시도합니다. |
| **호환 299 / 299** | CI에서 `lancet rg`·`lancet fd`를 ripgrep 16, fd 10.5와 대조(167 + 132개): 출력과 종료 코드가 같습니다. 모델이 이미 아는 플래그가 그대로 통합니다. |
| **ripgrep보다 <!--b:rare_auto_head-->4~5배<!--/b-->** | Linux와 LLVM에서 희귀 리터럴 검색, 기본 auto 모드 기준(<!--b:rare_auto_linux-->4.0배<!--/b-->, <!--b:rare_auto_llvm-->4.7배<!--/b-->). auto 모드는 인덱스 뒤에 바뀐 파일을 모두 다시 읽어서 결과가 전체 스캔과 같습니다. 같은 검색을 그 확인을 건너뛰는 `--trust-index`로 하면 <!--b:rare_trust_linux-->13배<!--/b-->, <!--b:rare_trust_llvm-->49배<!--/b-->(결과가 없는 리터럴은 <!--b:nohit_trust_linux-->184배<!--/b-->, <!--b:nohit_trust_llvm-->285배<!--/b-->). 찾을 리터럴이 없는 정규식은 ripgrep과 같은 속도입니다. |
| **정확한 줄 40 / 40** | `.docx`를 `rga`로 검색하고 그 줄을 `pandoc`으로 읽으면 40번 중 0번 맞았습니다. 두 도구가 텍스트를 다르게 뽑기 때문입니다. lancet은 검색과 읽기가 같은 추출 결과를 씁니다. |

다중 에이전트 프로토콜, 파일 정체성, 받아들인 비판까지 담은 전체 설명: **[docs/why-one-tool.ko.md](./docs/why-one-tool.ko.md)**.

## 세 줄로 보는 작동 원리

- **인덱스는 열지 않아도 되는 파일만 고릅니다.** 후보 파일은 전체 스캔과 같은 코드로 검사하므로 결과가 스캔과 똑같습니다. 인덱스 뒤에 바뀐 파일은 `(mtime, size, ctime, inode)`로 찾아 다시 읽습니다. 감시 데몬은 없습니다. ([이 확인이 놓칠 수 있는 경우](./docs/how-it-works.ko.md#최신-확인이-놓칠-수-있는-경우))
- **좌표계가 하나입니다.** 42번째 줄의 검색 결과는 `read`와 `edit`에서도 42번째 줄입니다. PDF, 엑셀, `archive.zip!entry` 안에서도 그렇습니다. `read --symbol`, `outline`, `refs`, `ast`는 같은 Tree-sitter 범위를 씁니다.
- **쓰기 경로가 하나입니다.** 파일을 쓰는 모든 명령이 같은 코어를 지납니다: rev 확인, 잠금, 구문 검사, 전부 아니면 전무 커밋.

인덱스 형식, 컴팩션, AST 사전 필터, 전체 벤치마크 표: [docs/how-it-works.ko.md](./docs/how-it-works.ko.md), [docs/benchmarks.ko.md](./docs/benchmarks.ko.md).

## 명령어

| 명령 | 하는 일 |
|---|---|
| `lancet rg` | lancet 인덱스와 문서 추출기 위에서 ripgrep의 플래그와 출력 ([대조표](./docs/rg-parity.md)) |
| `lancet fd` | fd의 플래그·출력·종료 코드, 그리고 `--tree`, `--type-class` ([대조표](./docs/fd-parity.md)) |
| `lancet ast` | 27개 언어의 Tree-sitter 검색과 `--rewrite` ([ast-grep과의 차이](./docs/ast-grep-parity.md)) |
| `lancet read` | 줄 범위, `--symbol`, PDF 페이지, 스프레드시트 셀, 압축 파일 항목, 토큰 예산 |
| `lancet edit` / `write` | 줄, 심볼, 정확한 텍스트, 여러 hunk를 한 번에 고침. `--rev`로 보호 |
| `lancet patch` | `git diff` / `diff -u`를 여러 파일에 전부 적용하거나 하나도 안 함 |
| `lancet refs` / `outline` | 정의와 사용처(주석·문자열 제외, 어휘 기반이라 다른 스코프의 같은 이름도 나옴), 선언 골격(`--budget-tokens`로 토큰 예산에 맞춤) |
| `lancet rename` | 스코프를 해석해 지역 변수 이름 바꾸기 (17개 언어: Rust, Python, JS/TS, Go, C/C++, Java, C#, Kotlin, Swift, Ruby, PHP 등) |
| `lancet index` | 인덱스 만들기·갱신 |
| `lancet mcp` | 셸이 없는 클라이언트를 위한 MCP 서버 |
| `lancet completions` | 셸 자동 완성(설치 스크립트가 알아서 설치) |
| `lancet agents` | Claude Code, Codex, Antigravity의 `rg`, `fd`를 lancet으로 실행하는 훅. `on` / `off` / `strict`로 전환 |

문서와 압축 파일: PDF, DOCX, PPTX, ODT, HWP, HWPX, EPUB, XLSX/XLS/ODS, ZIP, TAR, GZ — 크기 상한을 두고 프로세스 안에서 추출합니다.

## 에이전트와 함께 쓰기

- **에이전트가 스스로 설치:** 에이전트에게 [docs/agent-setup.md](./docs/agent-setup.md)를 읽고 따르라고 하면 됩니다.
- **훅 (Claude Code, Codex, Antigravity):** `lancet agents install`을 실행하면 에이전트가 직접 치는 `rg`, `fd`가 lancet으로 실행됩니다. 출력은 같습니다. `lancet agents off` / `on`으로 모든 에이전트에 한 번에 켜고 끕니다.
- **스킬:** [`skills/lancet/`](./skills/lancet/)을 `~/.claude/skills/`(Claude Code), `~/.agents/skills/`(Codex)에 복사. `lancet agents install`이 대신 해 줍니다
- **AGENTS.md / CLAUDE.md:** [docs/agent-instructions.md](./docs/agent-instructions.md)를 붙여 넣기
- **셸이 없을 때만 (Claude Desktop 등 채팅 앱):** `lancet mcp`를 MCP 서버로 등록합니다([설정](./docs/mcp.md)). 명령을 실행할 수 있는 에이전트에는 필요 없습니다.

## 라이선스

[Apache License 2.0](./LICENSE-APACHE) 또는 [MIT](./LICENSE-MIT) 중 원하는 것을 선택해 사용할 수 있습니다.
