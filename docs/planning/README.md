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

Outside this folder: `docs/final-agent.md` (the steps from the final agent to the demo), `CLAUDE.md` at the repo root (standing instructions), `docs/build-plan.md` (order of the specs), `docs/specs/` (tasks), `docs/progress.md` (one entry per session), `docs/architecture.md`.

## Rules for any session working on the plan

- Building is on since D103. A spec is built only after the user approved its criteria (D70, D73); since D379 the agent decides this too, open to correction.
- Since D379 (2026-12-28) there are no batches: the agent takes its recommended option, records it as a decision ("decided by agent, open to correction") and sends it as one short line; the user corrects. A merge into `main` and anything irreversible still need the user's word.
- Nothing is locked early. Scope stays open until the user locks it.
- Question each step, including the original idea.
- Bring new ideas, not only the ones already raised.
- For research: say what was checked and what is inferred.
- After each session: update `decisions.md`, `open-questions.md`, `plan.md` and add a row to `ai-log.md`.
- Commands shown to the user must be Windows cmd syntax.
- Prose style: short, direct sentences.
- Commits follow D74: `type(scope): subject`, body, trailers `Produced-by: Claude Code <version>, model <tag>`, `Session: ai-log row N`, and a `Co-Authored-By:` line naming the model in use. The side sessions run on Opus 5.6 (D373). Use type `plan` for planning.
- Large multi-file edits: write a Python script to the scratchpad and run it with `python -I`; a heredoc with a long script fails in the Bash tool.
- `project/` (course PDF, template originals) is gitignored and must stay untracked (D28). The report source is in `report/`.

## Status

Building is in progress. The state of today is item 3 below. The log of each session is `docs/progress.md`; open questions are at the top of `open-questions.md`.

## What a fresh session does next

1. Read `docs/build-plan.md` (outside this folder), draft 2. It orders specs 001–012 up to the first full training run.
2. Check `docs/specs/`: each spec's status line says draft, approved, or done, and approved specs carry a "Results" section once executed. Since D144 (2026-11-24) the agent commits without asking, after the tests and a separate review pass, and reports each commit.
3. **State on 2026-12-31.** The earlier states are in `docs/progress.md`; the order of the work is in `docs/build-plan.md`, section 9.
   - **Agent.** The app ships `tarok-c6` (D350) with the search on likely hands (D384). `tarok-c7` is ready as the fallback and is not released (D396). The agents' session works on until 3 January, 20:00: the search at the talon and the discards is part of the agent (spec 047, D398), new bids are in work (spec 048).
   - **App.** Specs 050 to 053 are in `main` (D403, D404, D406). Spec 054 (a second weight file) and the app's side of spec 047 are on the branch of the app session, switched off until a release brings a belief network. Three older commits go into `main` with the final agent (D409). New features stop on 7 January (D377).
   - **Next.** The best agent at the freeze goes into the app on 4 or 5 January, on the user's word given by 4 January, 20:00. The steps are in `docs/final-agent.md`: the swap, the numbers, the seeds, the report, the tag.
   - **Open for the user.** The phone checks (`docs/manual-tests/phone-checks.md`), 30 deals of two people (`docs/manual-tests/people.md`), the corrections of the lesson texts in both languages, the name and e-mail on the report, the date and form of the lecturer's confirmation (R2), the lists of the AI-use declaration.
   - **How the sessions work.** No batches: the agent decides and reports in one line, the user corrects (D379). Fewer checks: long suites in CI, one review of new code (D397, D408).
4. The hand-in of 18 Nov (proposal, wireframe, pitch) and the confirmation of the topic: the files hold no record of either.
5. The repo is public since 2026-11-24 (D145, R5). The deadlines are in `course-requirements.md`.
