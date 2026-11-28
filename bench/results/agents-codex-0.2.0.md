# Agent A/B with Codex CLI (lancet 0.2.0)

2026-11-28. `bench/agents/run_codex.sh`, tasks in `bench/agents/tasks.txt` (repository at `a043e7f`), Codex CLI 0.151.0, models `gpt-5.6-sol` and `gpt-5.6-luna`, two runs each per side. Each run had an empty HOME and its own CODEX_HOME, so neither side saw the user's skills, MCP servers or global instructions; the lancet side used the 0.2.0 binary, the built-in side couldn't run `lancet`.

| | Correct (graded tasks) | Wall time | Tool calls | Input tokens |
|---|---|---|---|---|
| Built-in (shell, `rg`, `apply_patch`; 2.6 KB guide) | 27/28 | 1,058 s | 121 | 3.05 M |
| lancet (the skill, 3.6 KB) | **28/28** | 1,060 s | 125 | 3.06 M |

Per task (two runs per model, summed):

| Task | Model | Built-in: correct · s · calls | lancet: correct · s · calls |
|---|---|---|---|
| e1 message | luna | 2/2 · 33 · 6 | 2/2 · 35 · 5 |
| e1 message | sol | 2/2 · 41 · 7 | 2/2 · 27 · 3 |
| e2 rename across 6 files | luna | 2/2 · 73 · 8 | 2/2 · 81 · 11 |
| e2 rename across 6 files | sol | 2/2 · 135 · 7 | 2/2 · 169 · 11 |
| e3 local rename | luna | 2/2 · 35 · 6 | 2/2 · 28 · 4 |
| e3 local rename | sol | 2/2 · 36 · 7 | 2/2 · 32 · 6 |
| e4 field rename (same-named fields elsewhere) | luna | 2/2 · 72 · 10 | 2/2 · 73 · 10 |
| e4 field rename (same-named fields elsewhere) | sol | 2/2 · 63 · 8 | 2/2 · 84 · 8 |
| e5 new document | luna | 2/2 · 82 · 9 | 2/2 · 66 · 7 |
| e5 new document | sol | 2/2 · 68 · 8 | 2/2 · 58 · 8 |
| q1 trace a value (not graded) | luna | – · 131 · 16 | – · 166 · 30 |
| q1 trace a value (not graded) | sol | – · 120 · 12 | – · 108 · 11 |
| q2 call sites among same-named things | luna | 1/2 · 71 · 7 | 2/2 · 61 · 5 |
| q2 call sites among same-named things | sol | 2/2 · 60 · 6 | 2/2 · 34 · 2 |
| q3 read a PDF | luna | 2/2 · 19 · 2 | 2/2 · 18 · 2 |
| q3 read a PDF | sol | 2/2 · 19 · 2 | 2/2 · 20 · 2 |

## Reading

- With strong models that already handle `rg` and `apply_patch` well, the two sides are even on time, calls and tokens. The earlier OpenCode run with big-pickle (lancet 37% faster, 58% fewer calls) does not carry over to these models.
- lancet's clearest gain is q2, where same-named methods and locals are a trap: `lancet refs` answered in one call (sol: 34 s vs 60 s), and the built-in side missed a call site once.
- Its clearest loss is e2: the agent first tried `lancet rename` (locals only) on a function used in six files, was refused twice, then did it with `lancet edit --edits`. The skill now says how to rename across files.
- One run per task and model pair is still noisy; read differences under ~20% as noise.

## Codex CLI 0.172.0, gpt-6.1-sol and gpt-6.1-terra

2026-11-29, same setup and tasks, two runs per model and side.

| | Correct (graded tasks) | Wall time | Tool calls | Input tokens |
|---|---|---|---|---|
| Built-in (shell, `rg`, `apply_patch`) | 28/28 | 1,014 s | 102 | 2.64 M |
| lancet | 28/28 | 1,003 s | **92** | 2.70 M |

| Task | Model | Built-in: correct · s · calls | lancet: correct · s · calls |
|---|---|---|---|
| e1 message | sol | 2/2 · 28 · 4 | 2/2 · 26 · 4 |
| e1 message | terra | 2/2 · 42 · 6 | 2/2 · 334 · 4 |
| e2 rename across 6 files | sol | 2/2 · 74 · 10 | 2/2 · 58 · 8 |
| e2 rename across 6 files | terra | 2/2 · 356 · 8 | 2/2 · 39 · 5 |
| e3 local rename | sol | 2/2 · 32 · 8 | 2/2 · 21 · 4 |
| e3 local rename | terra | 2/2 · 46 · 8 | 2/2 · 30 · 4 |
| e4 field rename | sol | 2/2 · 45 · 10 | 2/2 · 44 · 10 |
| e4 field rename | terra | 2/2 · 47 · 9 | 2/2 · 89 · 14 |
| e5 new document | sol | 2/2 · 44 · 6 | 2/2 · 37 · 4 |
| e5 new document | terra | 2/2 · 43 · 5 | 2/2 · 52 · 7 |
| q1 trace a value | sol | – · 53 · 7 | – · 51 · 8 |
| q1 trace a value | terra | – · 75 · 7 | – · 71 · 9 |
| q2 call sites | sol | 2/2 · 51 · 6 | 2/2 · 36 · 5 |
| q2 call sites | terra | 2/2 · 41 · 4 | 2/2 · 83 · 2 |
| q3 read a PDF | sol | 2/2 · 18 · 2 | 2/2 · 16 · 2 |
| q3 read a PDF | terra | 2/2 · 19 · 2 | 2/2 · 16 · 2 |

- Both sides got everything right. lancet used 10% fewer tool calls; total time is the same.
- The two long cells (e1 terra lancet 334 s with 4 calls, e2 terra built-in 356 s with 8 calls) are single runs where the model itself took minutes between few calls, not tool time.
- With the cross-file rename now in the skill, e2 went the other way from the gpt-5.6 runs: lancet 58 s / 8 calls vs 74 s / 10 (sol).
