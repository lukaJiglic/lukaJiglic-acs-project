# Report

The course report in the ERK template (R10-R18). Spec: `docs/specs/021-report-skeleton.md`.

## Build

From the repository root in cmd:

```
python tools\build_report.py
```

It runs `pdflatex` twice in `report\` and writes `report\project_report.pdf`. It needs `pdflatex` on the path (MiKTeX on the training PC). On an error it prints the first LaTeX error and exits non-zero. The PDF and the build files are not committed (`report/.gitignore`). CI builds the PDF on changes to `report/` and keeps it as an artifact (workflow `report`).

## Regenerate

The files in `report/generated/` are written by a script. Do not edit them by hand.

```
python tools\report_data.py
```

Run it after a change to `docs/planning/ai-log.md`, `docs/planning/decisions.md`, a spec status line or the README goals. Commit the changed files with that change. The files name the commit up to which commits are counted (HEAD when run).

## Check

```
python tools\check_report.py
```

Default mode `--skeleton`: layout, coverage of R1-R19, headings, model tags, goals, lengths, and whether the generated files are current. It runs in CI.

```
python tools\check_report.py --final
```

Adds: no `TODO` left, the demo tag exists in git, no template placeholder, no undefined reference in the build log, and the page count. Build first.

Tests of the tools:

```
python -m unittest discover -s tools/tests -v
```

## Which file fills which section

Each section file starts with `% covers:` (the course requirements), `% holds:` and `% sources:`. A section is filled by the session whose work it describes (D85); the final pass comes at step 10 of D82.

| File | Section | Requirements | Filled from |
|---|---|---|---|
| `project_report.tex` | title, author, e-mail | — | `README.md`; the user types name and e-mail |
| `sections/abstract.tex` | Abstract | R10 | all sections; written last; at most 200 words |
| `sections/introduction.tex` | Introduction | R11, R1, R2 | `docs/planning/plan.md` section 0, D31, `docs/planning/pitch.md`; at most two paragraphs |
| `sections/goals.tex` | Goals and objectives | R12, R3 | `README.md` through `generated/goals.tex` |
| `sections/stack.tex` | Agentic stack used | R13, R7, R19 | `docs/planning/ai-log.md`, the README stack table, `generated/models.tex` |
| `sections/method.tex` | Method | R14, R4, R6, R8, R9 | `CLAUDE.md`, `decisions.md`, `docs/specs/`, `docs/progress.md`, `ai-log.md`, `generated/counts.tex` |
| `sections/results.tex` | Results | R15, R4 | `docs/progress.md`, spec Results, `models/MODEL.md` |
| `sections/limitations.tex` | Limitations and next steps | R16, R3 | `plan.md` section 8, T1-T3, spec Results, `ai-log.md` |
| `sections/ai-use.tex` | AI-use declaration | R17, R19 | `generated/models.tex`, `generated/counts.tex`, `ai-log.md`, `decisions.md` |
| `sections/references.tex` | Bibliography | R18, R5, R7 | `git remote`, the demo tag, `docs/planning/research/` |

## Generated files

| File | Holds | Source |
|---|---|---|
| `generated/models.tex` | one row per model tag: tool, first and last date, AI-log rows, commits | `ai-log.md` model column; `Produced-by:` trailers |
| `generated/counts.tex` | macros `\countDecisions`, `\countSpecsDone`, `\countCommits` and others | `decisions.md`, spec status lines, `ai-log.md`, git log |
| `generated/goals.tex` | G1-G19, grouped | `README.md` |

Two template points: the stack table's header lost each `\t` of `\textbf` to a tab in the course's copy; it is fixed here. `erk.sty` is unchanged.
