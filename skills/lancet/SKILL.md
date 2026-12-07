---
name: lancet
description: Use the `lancet` CLI instead of the built-in Read, Grep, Glob, Edit and Write tools (and instead of rg/grep/fd/cat/sed/ast-grep) for reading, searching and changing files — it takes the same arguments (old_string/new_string/replace_all, offset/limit, globs, ripgrep flags, Codex patches) and adds symbol reads, PDF/Office/HWP reads, references, AST rewrites, safe local renames, and edits to several files at once that never overwrite another agent's change.
---

# Lancet (CLI)

One binary for find → read → change, used **instead of** the built-in file tools. All commands share one coordinate system: `src/x.rs:42` from `rg` is line 42 in `read`, `edit` and `rename`, and paths can be fed straight back in. Results are fresh by default; on big repos (≳ 5k files) run `lancet index .` once for speed. Edits are all-or-nothing and, with `--rev`, never overwrite a change another agent made since you read the file.

| Instead of | Run |
|---|---|
| **Read** (first 2000 lines unless you give a range) | `lancet read src/x.rs --offset 120 --limit 60` · `lancet read src/x.rs:120-180 src/y.rs:10-40` · `--symbol handle_request` · `report.pdf --page 3` (PDF, Office, HWP too; `--ocr` for scans) |
| **Grep** | `lancet rg -w spin_lock src` (ripgrep's flags and output) |
| **Glob** | fd's syntax: `lancet fd -e ts` · `lancet fd -g '*.test.ts' src` (the pattern is a regex unless `-g`; paths come after it: `lancet fd . src docs`) |
| **Edit** | `lancet edit src/x.rs --old-string 'retries = 3' --new-string 'retries = 5' --apply` (`--replace-all`) |
| **Write** | `lancet write docs/new.md --with-file - --apply <<'EOF' … EOF` |
| apply_patch | `lancet patch - --apply` (unified diff or Codex `*** Begin Patch`) |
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
4. **Change in one call:** `lancet edit … --apply` (below). The printed diff is the result.

**Too much output?** Narrow it instead of paging: `--no-tests` on `ast`/`refs` (test files and in-file tests), `--path '!tests/**'` (`-g '!tests/**'` on `rg`), `--limit N` (`refs`, `ast`), `rg -m N`, `outline --budget-tokens 800`. `--symbol Class.method` reads one method when the name is shared.

## Editing

- **Edit straight from what you saw.** An `rg` hit or a `read` already shows the text: pass it as `--old-string`. It must occur exactly once (the error lists where it does: add context, or `--replace-all`), so it can't hit the wrong place.
- **Code with quotes, `$`, backticks or several lines: don't put it in `--old-string`.** Send it on stdin through a quoted heredoc (`<<'EOF'`), which the shell passes byte for byte:
  ```bash
  lancet edit src/x.rs --lines 40:52 --rev REV --with-file - --apply <<'EOF'
      let s = "it's $HOME `cmd`\n";
  EOF
  lancet patch - --apply <<'EOF'
  *** Begin Patch
  *** Update File: src/x.rs
  @@
  -    let t = 'c';
  +    let t = r#"say "hi""#;
  *** End Patch
  EOF
  ```
  `--lines` uses the numbers `read` printed (`--rev` refuses if the file changed); a patch anchors on its context lines and can change several files at once.
- **The printed diff is the check.** `--apply` prints exactly what changed; you don't need to re-read or re-grep. Leave out `--apply` to preview. For a large change, `-q` prints just the summary and the new rev.
- **Several files in one call:** `lancet edit --edits - --apply` with a JSON array on stdin. Everything is checked first; if anything fails, nothing is written.
  ```json
  [{"path": "src/a.rs", "old_string": "old_call(", "new_string": "new_call(", "replace_all": true},
   {"path": "src/b.rs", "lines": "40", "insert_after": "    log::info!(\"done\");"},
   {"path": "src/c.rs", "content": "pub fn c() {}\n"}]
  ```
- **`--rev`** (from `# PATH rev REV`, the first line `read` prints): the write is refused if the file changed since. Use it with `--lines`/`--symbol` edits (the line numbers come from that read), `write` over an existing file, and whenever other agents edit the same files; `--old-string` edits are anchored by their text and don't need it.
- `--symbol NAME` spans include doc comments and attributes: keep them in the replacement.
- Edits that add syntax errors are refused: fix the replacement.

## When a command refuses

Exit `0` done, `1` nothing found, `2` refused (message on stderr; nothing was written, so no diff is printed). A preview without `--apply` says `dry-run, nothing written` first.
- **"file changed since rev"**: `read` again and redo the change.
- **old_string not unique / not found**: add context, or `--replace-all`.
- **`rename` refused** (macro it can't see into, `eval`, a capture): use `lancet refs NAME` and one `lancet edit --edits` call. `refs --rename-to` refused for uses inside macros: fix those with `lancet edit`, or leave their file out with `--path`.

## Turning the hook on and off

If the user runs this skill with `on`, `off`, `strict` or `status` (e.g. `/lancet off`), run `lancet agents on|off|strict|status` and report what it printed. `lancet agents install` (once) makes the agent's own `rg` and `fd` commands run as `lancet rg` / `lancet fd`; `off` leaves them alone; `strict` also refuses the built-in Grep and Glob with a pointer to lancet. The switch applies to every agent at once.

More: [references/edit-patch-rename.md](references/edit-patch-rename.md) (read/edit/write/patch/rename in detail, Claude Code allowlist) · [references/rg-and-ast.md](references/rg-and-ast.md) (`rg` notes, `refs --rank`, AST patterns) · `lancet mcp` for clients without a shell.
