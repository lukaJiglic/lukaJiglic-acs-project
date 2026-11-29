# Planning state — tarok app (ACS individual project)

This folder holds the full state of planning. A fresh session should read it and continue without the chat history.

## Read in this order

1. `course-requirements.md` — what the course demands. Facts taken from the instructions PDF and the report template.
2. `decisions.md` — what is decided, by whom, and when. Also the givens from the user's brief.
3. `open-questions.md` — the current batch waiting for the user, then the backlog of later batches.
4. `plan.md` — the plan. Every item points at a decision number; the idea pool is kept for the record.
5. `screen-spec.md` — the T0 screens (draft 2). The Figma wireframe built from it: https://www.figma.com/design/XVrAGNVsQuisOd79HYbRBg (overview image in `docs/wireframe/`). `pitch.md` — the one-slide pitch text, draft.
6. `rule-switches.md` — the rule toggles, presets, left-out list and decided defaults.
7. `research/` — research notes. Each file ends with a "Verified vs inferred" section.
8. `ai-log.md` — log of AI use. Needed for the graded AI-use declaration.

Outside this folder: `CLAUDE.md` at the repo root (standing instructions), `docs/build-plan.md` (order of the specs), `docs/specs/` (tasks), `docs/progress.md` (one entry per session), `docs/architecture.md`.

## Rules for any session working on the plan

- Planning only until the user says building starts.
- Ask the user instead of assuming. Every decision goes to the user unless they said otherwise.
- Ask in batches. For each decision give the options, a recommendation and the reason.
- Nothing is locked early. Scope stays open until the user locks it.
- Question each step, including the original idea.
- Bring new ideas, not only the ones already raised.
- For research: say what was checked and what is inferred.
- After each session: update `decisions.md`, `open-questions.md`, `plan.md` and add a row to `ai-log.md`.
- Commands shown to the user must be Windows cmd syntax.
- Prose style: short, direct sentences.
- Commits follow D74: `type(scope): subject`, body, trailers `Produced-by: Claude Code <version>, model <tag>`, `Session: ai-log row N`, and a `Co-Authored-By:` line naming the model in use (Claude Fable 5.2 since D89). Use type `plan` while planning. In use since commit 0d5045d.
- Large multi-file edits: write a Python script to the scratchpad and run it with `python -I`; a heredoc with a long script fails in the Bash tool.
- `project/` (course PDF, template originals) is gitignored and must stay untracked (D28). The report source is in `report/`.

## Status

See the top of `open-questions.md` for where planning stands. As of 2026-11-10: the eight plan batches are answered (D1–D88). The model changed to Claude Fable 5.2 (D89). Batch 9 is answered (D90–D102) and the user said work can begin (D103). C8–C10 are answered (D104–D106). Building has started in the sense of D106: specs first, training as early as possible. Batch 10 is answered (D107–D113): the first run trains every phase; specs 001–003 are approved. Specs 004–007 approved (D117–D120), ten score parts (D121), specs 005 and 007 committed (D122). Open: C11 and Batch 11. `plan.md` is the plan. Two provisional choices (P2, P5 in `decisions.md`) are in use but never explicitly confirmed by the user.

## What a fresh session does next

1. Read `docs/build-plan.md` (outside this folder), draft 2. It orders specs 001–012 up to the first full training run.
2. Check `docs/specs/`: each spec's status line says draft, approved, or done, and approved specs carry a "Results" section once executed. Execute only approved specs (D70, D73). Since D144 (2026-11-24) the agent commits without asking, after the tests and a separate review pass, and reports each commit.
3. As of 2026-11-23: specs 001–008 and 013 are done. Spec 014 (a longer run on deal flow A: both networks, 2,000 updates each; D138) is in execution in the `train-env` session; it waits for a free GPU and then needs about seven hours. When it reports: verify the numbers from the run files, write the run log into `docs/progress.md`, ask the user to read the two configs, commit. On 2026-11-24 at 00:04 the GPU was free and the run started. Spec 009 (flow B) is drafted on the same day; it waits for the user's approval of its criteria and for Batch 13, and its execution must not touch an engine source file before the run of spec 014 and its evaluations are finished (the stale-module check). The run ended on 2026-11-24 at 08:12; spec 014 is committed (D139). The user ordered an analysis, fixes of the problems found and to go on (D140). The analysis is at the top of spec 015; spec 015 (GPU reading, transformer memory, a checkpoint as opponent in the evaluation) is in execution in the `train-env` session. When it reports: verify, review pass, the user's read of the diff, three commits. Later on 2026-11-24 the user answered Batches 13 and 14 (D141, D142), approved spec 009 (D143), dropped the question before every commit (D144) and had the repo made public (D145). Spec 009 is in execution in the `engine-core` session on the branch `spec-009` (worktree `.worktrees/spec-009`); the binding module is not rebuilt before the GPU work of spec 015 is finished. After both: merge `spec-009`, then spec 016 (the trainer's side of the aligned updates; D142, B14-1) and spec 017 (the trial of the lower entropy limit; B14-2). Both are approved (D146). Order of the GPU work: spec 015, then spec 017 on the installed engine 0.2.0, then the rebuild of the binding for spec 009 and the merge of `spec-009`, then spec 016. Batch 16 is answered too (D147): a fifth case of the public partner goes into spec 009 on the branch. The review pass over spec 009 found no rule defect (progress entry of 2026-11-24); Batch 17 is answered (D148): three more such cases and a guard by engine version go into spec 009, and spec 018 (first runs on flow B; approved, D149) comes before the measurement of spec 016. Order of the GPU work: 015, 017, the rebuild and merge of 009, 018, 016. Spec 015 is done (`65cc565`, 2026-11-24, CI green); spec 017 is in execution in the `train-env` session; Batch 19 is answered (D150): the `engine-core` session builds "a seat shown as an opponent" on the branch before the merge, and the trial's transformer run uses the limit of 5,000 MiB. After spec 009 the engine plays the round of announcements in every deal; there is no switch back to flow A, which is why Batch 15 asks whether spec 017 runs before the binding is rebuilt. Both side sessions stopped at the usage limit on 2026-11-24 and were restarted; their state is in the progress entry of that afternoon. Models since 2026-11-25 (D152, D154): the work and the normal reviews run on Opus 5.5; a Fable 5.2 agent only when the user asks. Spec 017 is done (`931d7d4`): no difference shown; the limit stays 0.01 (D153). Spec 009 is merged (`8a65214`, 2026-11-25): every deal now has the round of announcements; the shared `.venv` is rebuilt to the engine 0.3.0 next, then spec 018 and spec 016. On 2026-11-25: Batch 20 is answered (D151: a standing rule for the public sides, built on the branch); the runs of spec 017 have ended and its Results are being written; the binding is rebuilt for spec 009 only after spec 017 is verified, because a repeated evaluation needs the engine 0.2.0. Open with the user: C13, C16, the open points A, B and D of spec 014; later C14. Next in the build plan: specs 009 (flow B), 010 (flow C), 011 (bots and arena); D135 (replay names both engine versions) is built with spec 009. On 2026-11-27 spec 018 is done (`41c6f29`, `453885c`): both networks learn on flow B and drop the valat by themselves; the transformer fits after D155 (the acting cache is freed during the update step). Next: spec 016, then 010, 011, 012. On 2026-11-29 spec 016 is done (`6638de1`, `7984c47`, `7b02ae9`): later runs of both networks use `collection = "aligned"` (D159), and runs are compared by the paired half difference (D158, amends D153). Next: specs 010, 011, 012. Later on 2026-11-29 spec 010 is drafted and approved (D167) with the answers of Batch 23 (D160–D166). Its criteria 46 to 61 wait for the user's approval: odprti berač and barvni valat (built pinned off, D165) and the training check (D166). It is built on `main` in the main session.
4. Still owed for Wed 18 Nov: the proposal text (format unknown; ask), corrections to the wireframe (frames A-3 and A-5 need the D104 step) and to `pitch.md`.
5. User-only actions: confirm the topic with the lecturer on Mon 16 Nov (R2); the repo is public since 2026-11-24 (D145, R5); share the Figma file with the lecturer.
