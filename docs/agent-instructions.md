# Agent Search, Inspection & Refactoring Rules (`lancet`)

Use the `lancet` CLI instead of `rg`, `fd`, `ast-grep`, `cat`, `sed`, `patch`, and built-in file tools. All commands share one `.lancet` trigram index (fresh by default), `.gitignore` rules, 1-based line coordinates, and `rev` content revisions, so a `path:line` from one command is valid in the next.

## Core Loop

1. **Orient:** `lancet outline FILE` (declarations and line ranges, no bodies) before opening a long file.
2. **Locate:** `lancet rg` for text, `lancet refs NAME` for a symbol's definition and uses.
3. **Read only what you need:** `lancet read FILE --symbol NAME` (or `Class.method`) for one declaration, or `--offset N --limit M`. Narrow big results with `--no-tests`, `--path '!tests/**'`, `--limit N` or `outline --budget-tokens N`.
4. **Change in one call:** `lancet edit … --apply`; the printed diff is the result.

## Quick Reference

| Task | Command |
|---|---|
| Map layout | `lancet fd --tree -d 2 .` · `lancet outline src/rg.rs docs/spec.md` |
| Find files | `lancet fd -e rs src` · `lancet fd -g '*.test.ts' src` (`--changed-within 7d`) |
| Search text | `lancet rg -w plan_targets src` (ripgrep flags; add `--docs` for PDF/Office/HWP/archives) |
| Read slice / symbol | `lancet read src/rg.rs --offset 100 --limit 60` · `src/rg.rs:100-160` · `--symbol run` · `paper.pdf --page 2:3` |
| Definitions & uses | `lancet refs SearchOptions src` · `lancet refs --rank '*Service' --kind class . --limit 10` |
| AST search / rewrite | `lancet ast '$X.unwrap()' src --lang rs` (`--rewrite '$X?' --apply`; 27 languages) |
| Edit exact text / lines | `lancet edit src/x.rs --old-string 'retries = 3' --new-string 'retries = 5' --apply` (`--replace-all`) |
| Edit multiple files | `lancet edit --edits - --apply` (JSON array on stdin, all-or-nothing) |
| Create / replace file | `lancet write docs/new.md --with-file - --apply <<'EOF' ... EOF` (existing file needs `--rev`) |
| Apply patch | `lancet patch - --apply` (unified diff or Codex `*** Begin Patch`, all-or-nothing) |
| Rename local variable | `lancet rename src/x.rs:42 old_name new_name --apply` (all 17 programming languages) |
| Rename across files | `lancet refs OldName src --rename-to NewName` (preview; `--apply` writes all files or none) |
| Build index (large repos) | `lancet index .` (optional; `lancet index --status` to inspect) |

## Safety & Editing Rules

- **Apply in one call:** pass `--apply` straight away; it writes atomically and prints exactly what changed, so the printed diff is your check (no re-read needed). Leave `--apply` out only to preview a broad change such as `ast --rewrite` or a large `--edits` batch. Add `-q` to print only the summary and the new `rev`.
- **Code with quotes, `$`, backticks or several lines:** don't quote it into `--old-string`. Send it through a quoted heredoc, which the shell passes byte for byte: `lancet edit FILE --lines A:B --rev REV --with-file - --apply <<'EOF'` … `EOF`, or a Codex patch with `lancet patch - --apply <<'EOF'`.
- **Compare-and-swap (`--rev`):** `lancet read` prints `# PATH rev REV` on line 1. Pass `--rev <REV>` for `--lines`/`--symbol` edits, overwriting via `write`, or whenever multiple agents touch the same repo. On `conflict` (exit 2), re-read the file, re-apply your change, and retry with the new `rev`.
- **Multi-file & multi-hunk atomicity:** Put multiple edits in one `lancet edit --edits - --apply` JSON array (keys: `path`, `rev`, `old_string`/`lines`/`symbol`, `new_string`/`delete`/`insert_before`/`insert_after`, `replace_all`, or `content`). All hunks resolve against original coordinates and commit all-or-nothing.
- **Syntax gate:** Changes that add Tree-sitter syntax errors are refused (`--allow-syntax-errors` overrides). PDFs, Office files, HWP, and archives are read-only.
- **Scope-checked local renames:** `lancet rename` refuses top-level/exported symbols, macros, or shadowing captures. For a function or type used across files, `lancet refs NAME --rename-to NEW --apply` renames every site `refs` shows (it refuses a name already declared and uses inside macros it can't resolve).
- **Exit codes:** `0` done, `1` nothing found, `2` refused or error (stderr explains why).

## Skill & MCP

- **Skill and hook (agents with a shell):** `lancet agents install` puts the skill where Claude Code (`~/.claude/skills/`), Codex (`~/.agents/skills/`) and Antigravity load it, and makes their own `rg` / `fd` run as lancet. Or copy [`../skills/lancet/`](../skills/lancet/) there yourself (`~/.codex/skills/` is legacy and lists it twice).
- **MCP server (clients without a shell only):** `lancet mcp --root .` exposes one `lancet` tool taking CLI `args` (plus optional `stdin`); `--read-only` refuses writes. See [`./mcp.md`](./mcp.md).
