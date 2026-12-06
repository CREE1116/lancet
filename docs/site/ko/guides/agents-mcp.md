---
nav_title: "AI 에이전트 · MCP · 스킬"
title: "AI 에이전트, 내장 MCP 서버 & 공식 스킬"
description: "Claude Code, Cursor, Codex, Antigravity, Claude Desktop용 lancet mcp 설정과 skills/lancet 설치."
lede: "CLI 인자를 그대로 받는 `lancet` 도구 하나를 줄바꿈 JSON-RPC stdio로 제공하고(--read-only, --root 지원), 공식 스킬을 설치합니다."
keywords: "mcp server root read-only claude cursor codex antigravity skill agents.md max_output_bytes args stdin"
source: "https://github.com/CREE1116/lancet/blob/main/docs/mcp.md"
---
AI 코딩 에이전트는 셸 CLI, 의존성 없는 내장 stdio **Model Context Protocol(MCP)** 서버(`lancet mcp`), 크로스 에이전트 **공식 스킬**(`skills/lancet/`)로 Lancet을 씁니다. MCP 도구는 CLI와 같은 인자를 받습니다.

## lancet mcp 실행 플래그 {#mcp-flags}

`lancet mcp`는 `stdin`/`stdout` 위에서 줄바꿈 구분 JSON-RPC 2.0(프로토콜 `2025-03-26`, `2024-11-05`)으로 동작하고, 도구 호출마다 `--root` 디렉터리에서 `lancet` CLI를 실행합니다.

| 플래그 | 기본값 | 정확한 동작 |
| --- | --- | --- |
| `--root <DIR>` | 클라이언트의 작업 폴더, 없으면 `.` | 명령을 실행할 디렉터리. 상대 경로의 기준입니다. `--root`를 주지 않으면 클라이언트에게 작업 폴더를 물어(MCP `roots`) 첫 번째 것을 쓰고, roots를 알려 주지 않는 클라이언트에서는 서버가 시작된 디렉터리를 씁니다. chroot/샌드박스가 **아님**: CLI처럼 절대 경로나 `..` 경로도 허용됨 |
| `--read-only` | `false` | 쓰는 명령을 거절: `edit`, `write`, `patch`, `rename`, `index` (`index --status` 제외), 그리고 `--apply`가 들어간 모든 호출 |
| `--trust-index` | `false` | 검색(`rg`, `fd`, `ast`, `refs`)이 인덱스 모드를 직접 정하지 않으면 `--trust-index`를 붙임 |
| `-j, --threads <NUM>` | CPU 코어 수 | 같은 검색들에 `-j NUM`을 붙임(직접 지정하지 않은 경우) |

## `rg`, `fd` 훅 (Claude Code, Codex, Antigravity) {#hook}

lancet을 설치해도 에이전트는 습관대로 `rg`, `fd`를 씁니다. `lancet agents install`은 이 명령을 `lancet rg`, `lancet fd`로 실행하는 훅을 추가합니다. 플래그와 출력이 같아서 에이전트 입장에서는 속도 말고는 달라지는 게 없습니다.

```bash title="Terminal"
lancet agents install            # 찾은 에이전트 모두: ~/.claude, ~/.codex, ~/.gemini/config
lancet agents off                # 명령을 그대로 둠 (훅은 남아 있고 아무것도 안 함)
lancet agents on                 # 다시 켬
lancet agents strict             # Claude Code의 Grep/Glob도 거부하고 lancet을 안내
lancet agents status
lancet agents uninstall
```

- **바꾸는 명령:** `rg`/`fd` 단독 호출, 또는 `head`, `tail`, `wc`, `sort`, `uniq`, `cut`, `grep`, `tr`, `nl`로만 이어지는 파이프.
- **그대로 두는 명령:** 그 외 전부(`&&`, `;`, 리다이렉트, `$변수`, lancet이 지원하지 않는 플래그). 훅이 실패해도 원래 명령이 그대로 실행됩니다.
- **전환 방식:** `on`/`off`/`strict`는 훅이 매번 읽는 상태 파일 하나만 바꿉니다. 에이전트 설정은 건드리지 않으므로 Codex가 훅을 다시 승인하라고 하지 않습니다.
- **Codex:** 새 훅은 `/hooks`에서 승인해야 실행됩니다.
- **Claude Code:** 실행 중인 세션은 재시작해야 훅을 읽습니다.
- **Antigravity:** `lancet` 플러그인(`~/.gemini/config/plugins/lancet/`)으로 설치되고, 다음 대화부터 적용됩니다.

Gemini CLI, Cursor 등은 아직 훅 어댑터가 없어 스킬과 `AGENTS.md` 안내로 씁니다. [`docs/agent-setup.md`](https://github.com/CREE1116/lancet/blob/main/docs/agent-setup.md)를 에이전트에게 주면 스스로 설치합니다.

## 클라이언트별 설정 {#client-configs}

전체 템플릿: [`skills/lancet/references/mcp-config.json`](https://github.com/CREE1116/lancet/blob/main/skills/lancet/references/mcp-config.json).

### Claude Code {#claude-code}

```bash title="터미널"
# 읽기 + 잠금 CAS 쓰기
claude mcp add --transport stdio lancet -- lancet mcp --root .

# 읽기 전용 탐색 서버
claude mcp add --transport stdio lancet -- lancet mcp --root . --read-only
```

### Cursor (.cursor/mcp.json 또는 ~/.cursor/mcp.json) {#cursor}

```json title="JSON"
{
  "mcpServers": {
    "lancet": {
      "command": "lancet",
      "args": ["mcp", "--root", "."]
    }
  }
}
```

### Claude Desktop / Windsurf / Antigravity {#desktop-agy}

MCP roots를 알려 주는 클라이언트(예: Antigravity)는 `--root`가 필요 없습니다. roots를 알려 주지 않고 저장소 밖에서 실행하는 데스크톱 클라이언트라면 `--root`에 절대 경로를 넘기세요:

```json title="JSON"
{
  "mcpServers": {
    "lancet": {
      "command": "lancet",
      "args": ["mcp", "--root", "/abs/path/to/your/repo"]
    }
  }
}
```

### OpenAI Codex (~/.codex/config.toml) {#codex}

```toml title="TOML"
[mcp_servers.lancet]
command = "lancet"
args = ["mcp", "--root", "."]
```

## 공식 에이전트 스킬 설치 {#skill-install}

[`skills/lancet/`](https://github.com/CREE1116/lancet/tree/main/skills/lancet)는 `SKILL.md`와 `rg`·AST 패턴·27개 AST 언어·edit/patch/rename CAS 규칙·MCP 설정용 `references/` 문서를 포함합니다.

```bash title="터미널"
# 프로젝트 로컬 (.agents 공통 규약)
mkdir -p .agents/skills && ln -s "$(pwd)/skills/lancet" .agents/skills/lancet

# 개인 전역 설치 (Claude Code / Codex / Antigravity)
mkdir -p ~/.claude/skills && cp -R skills/lancet ~/.claude/skills/lancet
mkdir -p ~/.agents/skills  && cp -R skills/lancet ~/.agents/skills/lancet
mkdir -p ~/.gemini/config/skills && cp -R skills/lancet ~/.gemini/config/skills/lancet
```

## `lancet` 도구 {#mcp-tool}

서버는 **도구 하나**, `lancet`만 제공합니다. 인자는 명령줄 그대로입니다. `{"args": ["rg", "-w", "spin_lock", "src"]}`는 `lancet rg -w spin_lock src`와 똑같이(같은 바이너리, 플래그, 출력, 종료 코드) `--root` 디렉터리에서 실행됩니다. CLI에 생긴 기능은 MCP에서도 바로 쓸 수 있고, 스키마 전체가 약 2.4 KB입니다(예전 11개 도구 서버는 12.5 KB).

| 필드 | 타입 | 의미 |
| --- | --- | --- |
| `args` | 문자열 배열 (필수) | `lancet` 뒤의 인자, 원소 하나에 인자 하나. 셸을 거치지 않으므로 따옴표, glob, 파이프, `&&`는 쓰지 않습니다(`["'\"OOM\" in line'"]`이 아니라 `["\"OOM\" in line", "src"]`). |
| `stdin` | 문자열 | `-` 인자에 넘길 내용: `edit --edits -`의 hunk, `patch -`의 diff, `--with-file -`의 텍스트. |
| `max_output_bytes` | 정수 | 출력 상한. 기본 `131072`, 허용 범위 `256..=4194304`. 넘치면 잘리고 `truncated`가 표시됩니다. |

결과는 명령의 stdout, 그 뒤에 stderr, 종료 코드가 `0`이 아니면 `[exit N]` 순서입니다. `isError`는 종료 코드 `2`(거절·잘못된 입력)일 때만 `true`이고, `1`은 "결과 없음"이라 오류가 아닙니다.

```json title="tools/call"
{"name": "lancet", "arguments": {"args": ["edit", "--edits", "-", "--apply"],
  "stdin": "[{\"path\": \"src/a.rs\", \"rev\": \"7b47…\", \"find\": \"old(\", \"with\": \"new(\"}]"}}
```

```bash title="AGENTS.md / CLAUDE.md 규칙 예시"
rg/fd/ast-grep/cat/sed 대신 lancet(CLI, 또는 같은 인자를 받는 MCP `lancet` 도구)을 우선 사용합니다.
fd/outline/refs --rank로 구조를 잡고 rg/refs/ast로 찾은 뒤, read에서 rev를 확인해 edit/patch/rename --rev --apply로 수정합니다.
```
