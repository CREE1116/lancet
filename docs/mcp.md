# Lancet MCP Server & Official Agent Skill

Lancet ships a cross-agent Skill package ([`skills/lancet/SKILL.md`](../skills/lancet/SKILL.md)) for agents that have a shell, and a built-in Model Context Protocol (MCP) stdio server (`lancet mcp`) for clients that don't. The server's `lancet` tool takes the same arguments as the CLI; `read`, `outline`, `search`, `edit` and `write` are the common calls with plain JSON fields.

---

## 1. Quick Setup: `lancet mcp`

`lancet mcp` speaks newline-delimited JSON-RPC 2.0 over `stdin`/`stdout` (MCP revisions `2025-03-26` and `2024-11-05`) and runs each tool call as the `lancet` CLI in the `--root` directory.

### Flags

| Flag | Default | Description |
|---|---|---|
| `--root <DIR>` | the client's workspace, else `.` | Directory commands run in, so relative paths resolve against it. Without `--root`, lancet asks the client for its workspace (MCP `roots`) and uses the first one; clients that don't report roots get the directory the server was started in. Not a chroot/sandbox: absolute or `..` paths work like the CLI |
| `--read-only` | `false` | Refuses commands that write: `edit`, `write`, `patch`, `rename`, `index` (except `index --status`), and anything with `--apply` |
| `--trust-index` | `false` | Adds `--trust-index` to searches (`rg`, `fd`, `ast`, `refs`) that don't pick an index mode themselves |
| `-j`, `--threads <NUM>` | CPU count | Adds `-j NUM` to those searches unless they set it |

---

## 2. Client Configurations

Ready-to-copy JSON snippets are also in [`skills/lancet/references/mcp-config.json`](../skills/lancet/references/mcp-config.json).

### Claude Code

```bash
claude mcp add --transport stdio lancet -- lancet mcp --root .
```

Or read-only:

```bash
claude mcp add --transport stdio lancet -- lancet mcp --root . --read-only
```

### Cursor (`.cursor/mcp.json` or `~/.cursor/mcp.json`)

```json
{
  "mcpServers": {
    "lancet": {
      "command": "lancet",
      "args": ["mcp", "--root", "."]
    }
  }
}
```

### Claude Desktop / Windsurf / Antigravity (`mcp_config.json`)

Clients that report MCP roots (Antigravity, for one) need no `--root`. For a desktop client that reports none and launches without your repository as its working directory, pass an absolute `--root`:

```json
{
  "mcpServers": {
    "lancet": {
      "command": "lancet",
      "args": ["mcp", "--root", "/path/to/your/repo"]
    }
  }
}
```

### OpenAI Codex (`~/.codex/config.toml`)

```toml
[mcp_servers.lancet]
command = "lancet"
args = ["mcp", "--root", "."]
```

---

## 3. The `lancet` Tool

One tool. Its arguments are the command line, so every CLI feature works over MCP as soon as it ships and the schema stays small (about 2.4 KB; the earlier 11-tool server was 12.5 KB).

| Field | Type | Meaning |
|---|---|---|
| `args` | string array (required) | Arguments after `lancet`, one per element. No shell: no quoting, globbing, pipes or `&&`. |
| `stdin` | string | Text for a `-` argument: hunks for `edit --edits -`, a diff for `patch -`, text for `--with-file -`. |
| `max_output_bytes` | integer | Output cap (default `131072`, clamped to `256..=4194304`). |

```json
{"name": "lancet", "arguments": {"args": ["rg", "-w", "spin_lock", "src"]}}
{"name": "lancet", "arguments": {"args": ["read", "src/x.rs", "--symbol", "handle"]}}
{"name": "lancet", "arguments": {"args": ["edit", "--edits", "-", "--apply"],
  "stdin": "[{\"path\": \"src/a.rs\", \"rev\": \"7b47…\", \"find\": \"old(\", \"with\": \"new(\"}]"}}
```

The result text is the command's stdout, then stderr, then `[exit N]` for a non-zero exit. `isError` is `true` only for exit `2` (refused or invalid); exit `1` means nothing was found. Writes are previews until `--apply`, exactly as on the command line.

### Typed tools

The calls agents make most, with plain JSON fields, so code with quotes, `$` or backslashes never needs escaping. Each one runs as the `lancet` call shown and returns the same text. A `--read-only` server leaves out `edit` and `write`.

| Tool | Fields | Runs |
|---|---|---|
| `read` | `path`, `offset`, `limit`, `symbol` | `read PATH --offset … --limit … --symbol …` |
| `outline` | `path` | `outline PATH` |
| `search` | `pattern`, `paths`, `glob`, `ignore_case`, `context`, `files_only` | `rg -n --regexp PATTERN PATHS…` |
| `edit` | `path`, `old_string`, `new_string`, `replace_all`, `rev` | `edit PATH --old-string … --new-string … --apply` (writes at once and prints the diff) |
| `write` | `path`, `content`, `rev` | `write PATH --with-file - --apply` |

```json
{"name": "edit", "arguments": {"path": "src/x.rs", "rev": "7b47…",
  "old_string": "let s = \"it's $HOME\";", "new_string": "let s = home();"}}
```

---

## 4. Installing the Official Agent Skill

Install [`skills/lancet`](../skills/lancet) (including `SKILL.md` and `references/` covering `rg` notes, 27 AST languages, `edit`/`patch`/`rename` schemas, and MCP configs) into whichever agent harness you use:

```bash
# Project-local (universal .agents convention)
mkdir -p .agents/skills && ln -s "$(pwd)/skills/lancet" .agents/skills/lancet

# Claude Code (personal)
mkdir -p ~/.claude/skills && cp -R skills/lancet ~/.claude/skills/lancet

# Codex (personal)
mkdir -p ~/.agents/skills && cp -R skills/lancet ~/.agents/skills/lancet

# Antigravity (personal)
mkdir -p ~/.gemini/config/skills && cp -R skills/lancet ~/.gemini/config/skills/lancet
```
