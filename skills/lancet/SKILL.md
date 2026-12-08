---
name: lancet
description: Use the `lancet` CLI instead of the built-in Read, Grep and Glob tools (and instead of rg/grep/fd/cat/ast-grep) for finding and reading files — ripgrep's and fd's flags and output on an always-fresh index, plus symbol reads, PDF/Office/HWP reads, outlines, references and AST search. Keep your own Edit/Write/apply_patch for ordinary changes; lancet adds scope-checked renames and all-or-nothing edits across several files.
---

# Lancet (CLI)

One binary for finding and reading, used **instead of** the built-in Read, Grep and Glob. All commands share one coordinate system: `src/x.rs:42` from `rg` is line 42 in `read`, and paths can be fed straight back in. Results are fresh by default; on big repos (≳ 5k files) run `lancet index .` once for speed.

**Change files with your own Edit / Write / apply_patch tool.** It costs fewer tokens than a shell command and keeps your harness's diff view and checks. Reach for lancet's writing commands only where they do something your tool can't (below).

| Instead of | Run |
|---|---|
| **Read** (first 2000 lines unless you give a range) | `lancet read src/x.rs --offset 120 --limit 60` · `lancet read src/x.rs:120-180 src/y.rs:10-40` · `--symbol handle_request` · `report.pdf --page 3` (PDF, Office, HWP too; `--ocr` for scans) |
| **Grep** | `lancet rg -w spin_lock src` (ripgrep's flags and output) |
| **Glob** | fd's syntax: `lancet fd -e ts` · `lancet fd -g '*.test.ts' src` (the pattern is a regex unless `-g`; paths come after it: `lancet fd . src docs`) |
| Rename a local | `lancet rename src/x.rs:42 count total --apply` (locals and parameters only; all 17 programming languages; checks scopes) |
| Rename a function / type used across files | `lancet refs NAME src --rename-to NEW` (preview), then the same with `--apply`: every definition and use `refs` shows, all files or none; it refuses a taken name and uses inside macros it can't resolve |
| Definitions + uses | `lancet refs SearchOptions src` (code only; skips other types' `.name` and same-named locals) |
| Layout | `lancet fd --tree -d 2 .` · `lancet outline src/server.rs src/db.rs` |
| AST search / rewrite | `lancet ast '$X.unwrap()' src --lang rs` (`--rewrite '$X?' --apply`) |

Images: the CLI prints only what the file is (type, size); open the image with your own Read or image tool, or pass `--ocr` for its text.

## The loop

1. **Orient:** `lancet outline FILE` (declarations with line ranges, no bodies) instead of opening a long file; `lancet fd --tree -d 2 .` for a new repo.
2. **Locate:** `lancet rg` for text, `lancet refs NAME` for a symbol's definition and uses.
3. **Read only what you need:** `lancet read FILE --symbol NAME` for one function or type (doc comments included), or `--offset/--limit` for a range. Note the `rev` on line 1 if you will edit by lines.
4. **Change** with your own edit tool. Renames and edits that must land in several files together: below.

**Too much output?** Narrow it instead of paging: `--no-tests` on `ast`/`refs` (test files and in-file tests), `--path '!tests/**'` (`-g '!tests/**'` on `rg`), `--limit N` (`refs`, `ast`), `rg -m N`, `outline --budget-tokens 800`. `--symbol Class.method` reads one method when the name is shared.

## When lancet's writing commands are worth it

- **Renames:** `lancet rename` (a local, scope-checked) and `lancet refs NAME --rename-to NEW` (across files) find every use for you; one call instead of an edit per use.
- **Several files, all or nothing:** `lancet edit --edits - --apply` with a JSON array on stdin. Everything is checked first; if anything fails, nothing is written.
  ```json
  [{"path": "src/a.rs", "old_string": "old_call(", "new_string": "new_call(", "replace_all": true},
   {"path": "src/c.rs", "content": "pub fn c() {}\n"}]
  ```
  `lancet patch - --apply` takes a unified diff or Codex `*** Begin Patch` across files the same way.
- **Other agents editing the same files:** `--rev` (from `# PATH rev REV`, the first line `lancet read` prints) refuses the write if the file changed since you read it. `lancet write FILE --rev REV --with-file - --apply` does the same for a whole file.
- **AST rewrites:** `lancet ast PATTERN --rewrite NEW --apply`.

Edits that add syntax errors are refused. Leave out `--apply` to preview. Details: [references/edit-patch-rename.md](references/edit-patch-rename.md).

## When a command refuses

Exit `0` done, `1` nothing found, `2` refused (message on stderr; nothing was written, so no diff is printed). A preview without `--apply` says `dry-run, nothing written` first.
- **"file changed since rev"**: `read` again and redo the change.
- **old_string not unique / not found**: add context, or `--replace-all`.
- **`rename` refused** (macro it can't see into, `eval`, a capture): use `lancet refs NAME` and one `lancet edit --edits` call. `refs --rename-to` refused for uses inside macros: fix those with `lancet edit`, or leave their file out with `--path`.

## Turning the hook on and off

If the user runs this skill with `on`, `off`, `strict` or `status` (e.g. `/lancet off`), run `lancet agents on|off|strict|status` and report what it printed. `lancet agents install` (once) makes the agent's own `rg` and `fd` commands run as `lancet rg` / `lancet fd`; `off` leaves them alone; `strict` also refuses the built-in Grep and Glob with a pointer to lancet. The switch applies to every agent at once.

More: [references/edit-patch-rename.md](references/edit-patch-rename.md) (read/edit/write/patch/rename in detail, Claude Code allowlist) · [references/rg-and-ast.md](references/rg-and-ast.md) (`rg` notes, `refs --rank`, AST patterns) · `lancet mcp` for clients without a shell.
