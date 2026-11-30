# 021 — Report skeleton: sections, sources, build and the AI-use declaration

Status: **approved** (2026-11-30, D175): criteria 1 to 22 and open points A to H as recommended; F dropped (the main session fixed the README stack table); I settled by D173 (now, in a side session).

Tool and model: Claude Code. Drafted in a side session with claude-opus-5-5 (D152).

## Goal

`report/` holds a report that builds to a PDF in the ERK template, with one file per section. Every course requirement (R1–R19) has a named place in it and a named source in the repo. A script checks that. The stack table and the AI-use declaration are fed from `docs/planning/ai-log.md` and the commit trailers, so they stay current per session (D85).

No report prose is written under this spec. Each section gets its heading, a comment that says what it will hold and from which files, and a `TODO` marker.

## Why

- D85 asked for the skeleton "from the start of building". Building started on 2026-11-10. `report/` still holds the two template files as copied on 2026-11-09 (D28).
- R17 is graded. The AI log has 29 rows and three model tags by now. Writing the declaration at the end from memory would be error-prone; B8-6 gave that as the reason for D85.
- The report is due Mon 11 Jan 2027 (D3). Results land per spec; the skeleton gives them a place.

## What is there now

Checked on 2026-11-30, read only.

- `report/project_report.tex` and `report/erk.sty`: the course template, unchanged. It builds on this PC: a copy in the scratchpad gave a one-page PDF with `pdflatex` (MiKTeX 25.12, pdfTeX 4.23), exit code 0.
- A defect in the template: in the stack table each `\textbf` lost its `\t` to a tab character. The PDF prints "extbfTool". The course's own example `project/project_report.pdf` shows the same.
- On this PC: `pdflatex`, `bibtex`, `latexmk` 4.88 and `texify` from MiKTeX 25.12. `latexmk` needs Perl; cmd finds Git's `perl.exe` on the path.
- The course states no page limit (checked in `project/project_instructions.pdf`). The example PDF is one page.
- `docs/planning/ai-log.md`: 29 rows, sub-rows such as `5a`, one row out of order (`2a` at the end). Tags: `claude-fable-5-1`, `claude-fable-5-2`, `claude-opus-5-5`. Date cells come in several forms ("2026-11-10 to 11", "2026-11-11 and 2026-11-12").
- Commit trailers: 116 commits, 115 `Produced-by:` lines. The forms vary ("model claude-fable-5-2", "Claude Code, model claude-opus-5-5", with or without a session note). No commit says `Produced-by: user`.
- `docs/planning/decisions.md`: D1–D167. 16 rows note "Claude had recommended", where the user chose another option.
- `README.md`: goals G1–G19 and a stack table. The stack table has no row for `claude-opus-5-5` (in use since 2026-11-25, D152) and none for the web-fetch and review subagents of that model.
- Missing: `docs/demo.md` (D83), `docs/sprint-1.md` (D84), anything in `models/` (D79), a demo tag in git (R18), the lecturer's confirmation of the topic in any file (R2).

## Needs

Nothing from the other specs. The skeleton touches no file under `src/`. It can run in a side session while spec 010 is built (D109), once approved.

## In scope

- The section files, the main file and a `report/README.md`.
- `tools/report_data.py`: reads the AI log, the commit trailers and the decisions file; writes the generated LaTeX parts.
- `tools/check_report.py`: the coverage and format checks, in two modes.
- `tools/build_report.py` (or `latexmk`, open point A): one cmd command builds the PDF.
- Tests for both tools, written from the criteria before the code.
- A CI step for the checks, and for the build if the user chooses it (open point B).
- The template's tab defect fixed (open point C).

## Out of scope

- Report prose. Each section is filled by the session whose work it describes (D85), and in a final pass at step 10 of D82.
- `README.md` changes, unless open point F says so.
- `docs/demo.md`, `docs/sprint-1.md` and the demo tag. They have their own steps (D83, D84, D82 step 10).
- Figures and plots. A figure gets added when a result needs one.

## Requirements to report sections

"Now" says what evidence exists on 2026-11-30. "Missing" says what the section still needs before the final pass.

| R | What the course asks | Section | Evidence in the repo | Now | Missing |
|---|---|---|---|---|---|
| R1 | One topic | 1 Introduction | `docs/planning/plan.md` §0, D1, D13 | done | — |
| R2 | Topic from the Moodle list or approved | 1 Introduction | none in the files | — | the date and form of the lecturer's confirmation (user action) |
| R3 | Small, agent-buildable, demoable in 10 min | 2 Goals; 6 Limitations | tiers D42, D80; `docs/planning/plan.md` §8 (D86); D83 | planned | `docs/demo.md` |
| R4 | Process and results graded, not polish | 4 Method; 5 Results | D81; spec Results sections with failures | in use | — |
| R5 | Repo `<username>-acs-project`, accessible | Bibliography | `git remote` (`lukaJiglic/lukaJiglic-acs-project`), public since 2026-11-24 (D145) | done | — |
| R6 | Repo live from 23 Nov | 4 Method | first commit 2026-11-09 (`c981ac1`); first push date | done | the date of the first push, from GitHub |
| R7 | README: what, goals, stack, install/run/demo | 3 Stack (points to it); Bibliography | `README.md` | partial | Opus 5.5 rows in the stack table; the demo section |
| R8 | `src/` code, `docs/` screenshots and architecture | 4 Method | `docs/architecture.md`, D56 | partial | screenshots in `docs/` |
| R9 | Commit history graded | 4 Method | `git log`; `tools/check_trailers.py`; D74 | in use | — |
| R10 | Abstract ≤ 200 words, with one result | Abstract | the best measured result in `docs/progress.md` | — | a result to name (written last) |
| R11 | Introduction: problem and user, ≤ 2 paragraphs | 1 Introduction | `plan.md` §0, D31, `docs/planning/pitch.md` | planned | — |
| R12 | Goals numbered, testable | 2 Goals | `README.md` G1–G19 (D65, frozen D69) | done | — |
| R13 | Stack table: tool, pinned tag, what it did | 3 Stack | `ai-log.md` tool and model columns; `README.md` stack table | in use | the Opus 5.5 rows |
| R14 | Method: split, state files, verification, commit log | 4 Method | `CLAUDE.md`; D70–D79, D109, D72, D144, D152, D154; `docs/specs/`; `docs/progress.md`; review sub-rows of `ai-log.md` | in use | — |
| R15 | Results: what works, how known, failures | 5 Results | `docs/progress.md` run logs; spec Results; test counts; CI runs; `models/MODEL.md` | partial | G2, G4–G18 measured; a released model |
| R16 | Limitations and next steps, product and process | 6 Limitations | `plan.md` §8; T1–T3 lists; failed or open items in spec Results; process slips in `ai-log.md` | partial | the final list |
| R17 | AI-use declaration | 7 AI-use declaration | `ai-log.md`; commit trailers; `decisions.md` "Who" column | in use | the reading of "auto-generated at release" (open point E) |
| R18 | Bibliography entry for the repo with the demo branch or tag | Bibliography | `git remote` | partial | the demo tag (D82 step 10) |
| R19 | Everything declared, local models too | 3 Stack; 7 Declaration | `ai-log.md` notes (Figma connector, environment), D76 | in use | a sentence that no local model was used, if that stays true |
| R20 | Optional ERK 2027 submission | — | — | — | no action |

## The sections

Order and headings as in the template. Each file starts with `% covers: R…` and a `% holds:` comment, then `TODO`.

| File in `report/sections/` | Heading | Holds | Filled from |
|---|---|---|---|
| (main file) | title, author, affiliation, email | the title "Tarok trener" and a subtitle; the user's name and student e-mail | `README.md`; the user types name and e-mail |
| `abstract.tex` | Abstract | what the software does, for whom, what the agents did, one result. ≤ 200 words | all sections; written last |
| `introduction.tex` | Introduction | the problem (learning tarok without a partner who explains), the user (D31), why a trained agent | `plan.md` §0, D31, `pitch.md` |
| `goals.tex` | Goals and objectives | G1–G19, one line each, grouped as in the README | `README.md`, through `generated/goals.tex` (open point D) |
| `stack.tex` | Agentic stack used | the stack table: tool, pinned tag, dates, what it did | `ai-log.md`; dates from `generated/models.tex` |
| `method.tex` | Method | the planning batches and decision log; specs and acceptance criteria approved before code; parallel sessions; state files; the verification steps and review passes; the commit convention and its check; counts of decisions, specs, reviews, commits | `CLAUDE.md`, `decisions.md`, `docs/specs/`, `docs/progress.md`, `ai-log.md`, `generated/counts.tex` |
| `results.tex` | Results | a goals table with measured value and status; test counts; CI; training runs and their evaluations; what failed | `docs/progress.md`, spec Results, `models/MODEL.md` |
| `limitations.tex` | Limitations and next steps | what the version does not do; the next steps; what to change in the process | `plan.md` §8, T1–T3, spec Results, `ai-log.md` |
| `ai-use.tex` | AI-use declaration | per model: tag, tool version, dates, roles; agents' work against the user's work; subagents whose model was not confirmed; what was produced by defaults (open point E); no local model | `generated/models.tex`, `generated/counts.tex`, `ai-log.md`, `decisions.md` |
| `references.tex` | (bibliography) | the repo with its demo tag; the rule sources and methods the report cites | `git remote`, `docs/planning/research/` |

## The generated parts

`python tools\report_data.py` writes `report/generated/`. The files are committed, so the report builds without Python. Standard library only, like the other tools.

- `models.tex`: one row per model tag found in the AI log's model column. Columns: tag, tool and version, first date, last date, the AI-log rows, the number of commits whose `Produced-by:` names that tag. A row whose cell says the model was not confirmed is marked.
- `counts.tex`: LaTeX macros with counts: decisions, decisions where the user chose against the recommendation, specs by status, AI-log rows, review sub-rows, commits, commits with a trailer.
- `goals.tex`: G1–G19 from `README.md`, if open point D says so.

Each generated file starts with a line that says it is generated and by which command.

## The AI-use declaration

Built from three sources:

1. `docs/planning/ai-log.md`: tool and version, model tag, dates, what the AI did, what the user did. Sub-rows are subagents and parallel sessions.
2. The commit trailers: which model produced which commit (D74). The check `tools/check_trailers.py` already covers their presence.
3. `docs/planning/decisions.md`: who decided each item. Every D row names "User"; the rows where the user chose against Claude's recommendation are counted.

The declaration states: each model with its exact tag and date range; the tool version; what the agents produced (all code, specs, research notes, planning text, the wireframe scripts); what the user produced (the brief, every decision, the corrections listed in the log, the user-only actions); subagents whose model was inherited and not confirmed (rows 1a, 2a); what open point E settles about defaults. The full log is cited by its path in the repo.

## Build

On the training PC, from the repo root in cmd:

```
python tools\build_report.py
```

It runs `pdflatex -interaction=nonstopmode -halt-on-error` in `report/` twice (for the references), then reads the log. Output: `report/project_report.pdf`. Build files (`*.aux`, `*.log`, `*.out`, the PDF) are not committed (open point G). If the user picks `latexmk` (open point A), the command is `latexmk -pdf project_report.tex` run in `report\`.

## Acceptance criteria

**Layout**
1. `report/project_report.tex` keeps the template's preamble and title block, and `\input`s the section files of the table above in that order. `report/erk.sty` is unchanged.
2. Each section file starts with `% covers:` naming its requirements, a `% holds:` comment and the sources, as in the table. Until filled it holds a `TODO` marker and no prose.
3. The template's tab defect is fixed: no file in `report/` holds a tab character; the stack table's header prints "Tool", "Model (pinned tag)", "What it did".
4. `report/README.md` says how to build, how to regenerate, and which file fills which section.

**Generated parts**
5. `tools/report_data.py` reads every row of `ai-log.md`, sub-rows and out-of-order rows too. Test: the real date forms of the log ("2026-11-10 to 11", "2026-11-11 and 2026-11-12", "2026-11-26 to 29") give the right first and last dates.
6. `models.tex` has one row per backticked model tag in the log's model column, with the first and last date of use and the AI-log rows. Rows marked "not independently confirmed" are flagged.
7. Commit counts per tag are read from the `Produced-by:` trailers in every form found in the history. Test: the forms listed under "What is there now" each give the right tag; a commit without a trailer is counted apart.
8. `counts.tex` holds the counts named above. Each count has a test on a small fixture.
9. Running `report_data.py` twice on the same sources gives the same files byte for byte. So criterion 15 can compare by content.

**The coverage check** (`python tools\check_report.py`, default mode `--skeleton`)
10. Every requirement R1–R19 is named in at least one `% covers:` line. R10–R18 each appear in the section the template gives them. A missing one fails with its R number.
11. The section headings are the template's, in its order.
12. Every model tag in the AI log appears in the stack table of `stack.tex` and in `models.tex`. A tag missing in either fails with its name.
13. The goal ids in the goals section are G1–G19 of `README.md`, the same set in the same order.
14. The abstract has at most 200 words, counted after LaTeX commands are stripped. The introduction has at most two paragraphs.
15. The generated files are current: the check re-runs the generator into a temp folder and compares.
16. The bibliography has an entry with the repo's URL from `git remote`.
17. `--final` mode adds: no `TODO` left; the demo tag named in the bibliography exists in git; no `[PLACEHOLDER]` text of the template left; the build log has no undefined reference or citation; the page count is at most the limit of open point H.

**Build**
18. `python tools\build_report.py` exits 0 on this PC and writes `report/project_report.pdf`. It exits non-zero and prints the first LaTeX error when the build fails.
19. If open point B is (a): a CI job builds the report on every push that changes `report/` or the two tools, and keeps the PDF as a workflow artifact.

**Quality gates**
20. Tests for both tools in `tools/tests/`, written from criteria 5 to 17 before the code. They run in the `ci` workflow's repo-checks job, with `check_report.py --skeleton`.
21. Check of the tests: at least eight wrong changes, put in one at a time, each fail a numbered test. Among them: a requirement dropped from `% covers:`; a model tag dropped from the stack table; a sub-row skipped by the parser; a date range read from the first date only; a 201-word abstract; a stale generated file; a goal id out of order; a trailer form not recognised. The list goes in the Results.
22. `python tools/check_skeleton.py` and `python tools/check_trailers.py` still pass. No file under `src/` changes.

## Checks

- Criteria 5 to 17: `tools/tests/test_report_data.py` and `tools/tests/test_check_report.py`, with small fixtures, written before the code.
- Criterion 18: the build run on this PC; the log tail goes in the Results.
- Criterion 21: the list of wrong changes with the test each one failed.
- A separate review pass over the diff (D72 step 4), Opus (D154).

## Files expected to change

`report/project_report.tex`, `report/sections/*.tex` (new), `report/generated/*.tex` (new), `report/README.md` (new), `report/.gitignore` (new), `tools/report_data.py`, `tools/check_report.py`, `tools/build_report.py` (new), `tools/tests/` (new), `.github/workflows/ci.yml`, and a CI workflow for the build if open point B is (a). `docs/architecture.md` gets a short note on the report tools.

## Commits

1. `test(report): tests for the report data and the coverage check (spec 021)`
2. `feat(report): the report skeleton, the generated parts and the checks (spec 021)`
3. `chore(ci): the report checks and build in CI (spec 021)`

## Open points for the user

| # | Question | Options | Recommendation | Reason |
|---|---|---|---|---|
| A | How the PDF is built | (a) `tools/build_report.py`: runs `pdflatex` twice and reads the log. (b) `latexmk -pdf` in `report\`. (c) `pdflatex` by hand, twice. | (a) | One cmd command, the same in CI and on the PC, and no Perl needed. It also reads the log for criterion 17. `latexmk` works here but depends on Git's Perl being on the path. |
| B | The build in CI | (a) A CI job builds the PDF on changes to `report/` and keeps it as an artifact. (b) Only the checks in CI; the build on this PC only. | (a) | CI green is a gate (D72 step 5). A build that breaks shows up the day it breaks, not on 11 Jan. Cost: a TeX install per run, only when `report/` changes; about two minutes, estimated, not measured. |
| C | The template's tab defect (`\textbf` printed as "extbf") | (a) Fix it in `report/project_report.tex`. (b) Leave the template as given. | (a) | It is a copy defect, not a style rule: the course's own example PDF shows the broken header. `erk.sty` stays unchanged. |
| D | Goals in the report | (a) Generated from `README.md` into `generated/goals.tex`. (b) Written by hand in `goals.tex`. | (a) | One source for the goals (D87). Criterion 13 then holds by construction. The goals are frozen (D69), so the text will not drift. |
| E | What "auto-generated at release (model defaults)" in R17 means | (a) Claude's reading: what ran on a default the user did not set. Subagents on the parent's model (rows 1a, 2a), the `Co-Authored-By` lines the tool adds, lock files and other tool output, settings left at default. Listed in the declaration. (b) Ask the lecturer first and write it after the answer. | (a), and the user asks the lecturer on 14 Dec | The section is graded and the course gives no definition. A listed reading can be fixed after the answer. The lecturer is on leave until 13 Dec. |
| F | `README.md`'s stack table lacks the Opus 5.5 rows | (a) Fix it in this spec; criterion 12 also checks the README. (b) Leave it to the main session, outside this spec. | (b) | The README is outside the report. The main session owns it and is the one that switched model. Criterion 12 checks only the report, and the gap is reported to the main session. |
| G | Is the built PDF committed? | (a) No. Build files are ignored; CI keeps the PDF as an artifact; the PDF at the demo tag is attached to a GitHub release. (b) Yes, committed with each change. | (a) | A PDF in git is a binary that changes with every edit and bloats the history the course grades (R9). |
| H | Page limit for `--final` | (a) No hard limit; the check reports the count. (b) A limit the user sets, e.g. 6 pages. (c) Ask the lecturer. | (a), and ask the lecturer on 14 Dec | The course states no limit. ERK proceedings papers are short (inferred, not checked). A check with a made-up limit would fail for no reason. |
| I | When this spec runs | (a) Now, in a side session: it touches no file of spec 010. (b) After spec 010, in the main session. | (a) | D85 asked for the skeleton from the start of building, and it is three weeks late. Each later session can then write into its section. |

## Results

Not executed.
