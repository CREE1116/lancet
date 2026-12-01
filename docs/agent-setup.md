# Set up lancet for yourself (instructions for coding agents)

You are a coding agent, and your user wants you to use lancet. Follow these steps in order. Run only the commands for your own agent. When you are done, tell the user exactly which files you changed.

The user can start this with one line:

> Read https://github.com/CREE1116/lancet/blob/main/docs/agent-setup.md and set lancet up for yourself.

## 1. Check lancet

Your shell may not have the user's full `PATH` (agents started from a GUI often miss `/opt/homebrew/bin` and `~/.cargo/bin`), so look in the usual places before deciding lancet is missing:

```bash
command -v lancet; ls /opt/homebrew/bin/lancet /usr/local/bin/lancet ~/.local/bin/lancet ~/.cargo/bin/lancet 2>/dev/null
brew list --versions lancet 2>/dev/null
```

Use the copy you find (by its full path if it isn't on your `PATH`) and check it:

```bash
lancet --version
lancet agents --help
```

You need lancet 0.2.5 or newer (0.2.6 or newer for Antigravity).
- **Found, but too old:** update it the way it was installed. Use `brew upgrade lancet` if `brew list` shows it; otherwise rerun the installer below. Don't install a second copy: an older one earlier on `PATH` hides the new one.
- **Not found anywhere:** ask the user before installing it, then use one of the commands below. On macOS or Linux, prefer Homebrew when `brew` exists.

```bash
brew tap CREE1116/lancet https://github.com/CREE1116/lancet && brew install lancet
```

```bash
curl -fsSL https://raw.githubusercontent.com/CREE1116/lancet/main/install.sh | sh
```

On Windows: `irm https://raw.githubusercontent.com/CREE1116/lancet/main/install.ps1 | iex`

## 2. Find your section

| You are | Go to |
|---|---|
| Claude Code | [3a](#3a-claude-code-codex-cli-or-antigravity-hook) |
| Codex CLI | [3a](#3a-claude-code-codex-cli-or-antigravity-hook) |
| Antigravity | [3a](#3a-claude-code-codex-cli-or-antigravity-hook) |
| Gemini CLI, Cursor, Windsurf, or any other agent with a shell | [3b](#3b-other-agents-with-a-shell-skill-and-instructions) |
| A client without a shell (Claude Desktop, other chat apps) | [3c](#3c-no-shell-mcp) |

## 3a. Claude Code, Codex CLI or Antigravity: hook

```bash
lancet agents install --agent claude-code
```

```bash
lancet agents install --agent codex
```

```bash
lancet agents install --agent antigravity
```

This adds one hook to `~/.claude/settings.json`, `~/.codex/hooks.json` or, for Antigravity, a `lancet` plugin in `~/.gemini/config/plugins/lancet/` (`hooks.json`, `plugin.json`), and installs the lancet skill next to it. If a lancet skill is already there as a symlink, the command leaves it alone.

From then on, when you run `rg …` or `fd …` in your shell, the hook runs it as `lancet rg …` or `lancet fd …`. The flags and output are the same, so nothing else about how you work changes. The hook only rewrites a command that is a plain `rg`/`fd` call, optionally piped into `head`, `tail`, `wc`, `sort`, `uniq`, `cut`, `grep`, `tr` or `nl`. Anything else (`&&`, `;`, redirections, `$VAR`, flags lancet doesn't support) runs unchanged. If the hook fails for any reason, your command runs unchanged too.

Then tell the user:
- **Claude Code:** the hook loads when a session starts, so restart Claude Code.
- **Codex:** Codex runs a new hook only after the user trusts it. Ask them to open Codex and approve it in `/hooks`.
- **Antigravity:** the plugin loads with the next conversation. Antigravity adds a note to the tool result whenever the hook rewrote a command.

## 3b. Other agents with a shell: skill and instructions

lancet doesn't install hooks for these agents yet, so it depends on you choosing lancet.

1. Install the skill if your agent supports skills. Copy the [`skills/lancet/`](../skills/lancet/) folder from the lancet repository into your skills directory:
   - Gemini CLI: `~/.gemini/config/skills/lancet`
   - Agents that read `.agents/skills`: `.agents/skills/lancet` in the project
2. Add these two lines to the instructions file you read every session (`AGENTS.md`, `GEMINI.md`, `.cursor/rules`, …). Create the file only if the user agrees.

   ```text
   Use the lancet CLI instead of rg/fd/ast-grep/cat/sed and the built-in file tools: `lancet rg`, `lancet fd`, `lancet read`, `lancet edit`, `lancet ast` take the same arguments as the tools they replace.
   Results are always fresh; on a large repo run `lancet index .` once for speed.
   ```

   The full version is [docs/agent-instructions.md](./agent-instructions.md).

## 3c. No shell: MCP

Register `lancet mcp --root <project>` as an MCP server. Client-specific configs are in [docs/mcp.md](./mcp.md).

## Turning it on and off

These apply to every agent with the hook, immediately. Nothing needs to be re-installed or re-approved.

```bash
lancet agents off
```

```bash
lancet agents on
```

```bash
lancet agents strict
```

```bash
lancet agents status
```

`off` leaves your commands alone. `strict` also refuses Claude Code's built-in Grep and Glob, with a message pointing to `lancet rg` / `lancet fd`. With the skill installed, the user can also say `/lancet off`, `/lancet on`, and so on.

To remove everything `install` added:

```bash
lancet agents uninstall
```

If you set yourself up through step 3b instead, undo it by hand: delete the `lancet` skill folder you copied and the two lines you added to your instructions file.
