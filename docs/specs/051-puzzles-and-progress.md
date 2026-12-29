# 051 — Puzzles from own mistakes, bidding practice, progress

Status: **done** (2026-12-28; approved the same day, D374).

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

Three ways to learn from the deals already played: solve the moments that went wrong, practise the bidding alone, and see whether it gets better.

## Why

- D36: puzzles from key moments, progress tracking and the bidding adviser are T1.
- The grades of spec 026 already find the moments. The lesson mode of spec 028 already asks one decision and compares it.

## Readings (Claude's, to be confirmed)

1. A puzzle is a decision of the user graded "napaka", "groba napaka" or "redka poteza". It is shown from the user's seat, with what was known then.
2. The answer is judged as in coached play. Solved means the agent's move, or a move graded "najboljša" or "dobra".
3. The bidding adviser of D36 has two halves. The advice for a hand of one's own is in the app: Svetovalec shows the agent's bid. The missing half is practice. The spread of results per contract from simulated deals (idea pool) is not built: the network's estimates of bids are old (D351), and simulating it needs new agent code.
4. Progress counts deals against bots, not the adviser's, not what-if deals and not lessons.
5. Grades are stored with the model's SHA-256. This amends spec 026, criterion 24 ("nothing is stored"), because progress over 100 deals would be computed anew at every visit. A new model computes them again.

## Acceptance criteria

### Puzzles ("Uganke")

1. Učenje has "Uganke" with the number of open ones. They come from the stored deals, the largest loss first. Without any, one sentence says where they come from.
2. A puzzle shows the table at that moment: hand, bids, tricks so far, whose lead. It does not show what was played, the grade, another hand or how the deal ended.
3. The answer opens the comparison: own answer, the agent's move, the move of that day, and "Zakaj?".
4. A solved puzzle leaves the list. An unsolved one goes to its end. Both survive a reload. "Igraj od tu" (spec 050) opens the moment as a deal.

### Bidding practice ("Vadba licitiranja")

5. A round is ten hands. Each is a fresh deal in which the bots before the user have bid. The user bids once.
6. After each bid the agent's bid is shown with its shares, and the grade of spec 026. "Zakaj?" opens the panel.
7. The end shows how many of ten were "najboljša" or "dobra", and the hands with another bid. A tap opens each again.
8. Rounds are stored as numbers only. They are in no list of deals.

### Progress ("Napredek")

9. Učenje has "Napredek": deals played, mean entry per deal, mistakes and gross mistakes per deal, per block of ten deals, and by phase (bidding, king and talon, announcements, cards).
10. A chart shows mistakes per deal over the blocks. It has a text form for a screen reader and does not rely on colour. Under 20 deals the text says that the numbers say little yet.
11. Every number equals the sum over the grades of the same deals in Pregledi (test).
12. The grades are computed in the background, the newest first. The table stays usable meanwhile, and a start of a deal stops the computation.

### All parts

13. Tests before the code, look tests as in spec 035, texts in `sl.ts`, all suites green, a separate review pass, CI green.

## Out of scope

- Spaced repetition and the card-counting trainer (T2).
- A built-in set of puzzles.

## Results (2026-12-28, parallel session, claude-opus-5-6)

| Criterion | Result |
|---|---|
| 1 to 4 | `lib/study.ts`, `stores/puzzle.ts`, `views/PuzzlesView.vue` (`#/uganke`); `tests/unit/study-lib.test.ts`, `study.test.ts`, `tests/e2e/study.spec.ts`. |
| 5 to 8 | `LessonDeal::bidding` in `engine-wasm/src/lesson.rs`, `stores/bidding.ts`, `views/BiddingView.vue` (`#/vadba-licitiranja`). |
| 9 to 11 | `lib/study.ts`, `views/ProgressView.vue` (`#/napredek`), `components/ProgressChart.vue`. |
| 12 | `RecordJudge` in `engine-wasm/src/judge.rs`, `stores/grades.ts`, `explain/stored-grades.ts`. |
| 13 | A separate review pass over the Rust part and one over the app part, their findings fixed. Screenshots in `docs/design/app-051/`. Suites: in `docs/progress.md`. |

As built, where the text left it open:

- The grades are computed one decision per request, so the worker answers the table in between. An open evening at a real table stops them as a deal does.
- The stored grades carry the model's SHA-256 and `GRADES_VERSION`. The version goes up when the limits of `judge.ts` or the engine's estimates change under the same model.
- A deal that was entered at a real table gives no puzzles and does not count in "Napredek".
- A puzzle that cannot be laid or judged goes to the end of the list, so the list never stands still.
- The practice deals under the Default rules with the released agent at all seats. Its hands are new in every round.
