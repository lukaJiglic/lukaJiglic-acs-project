# Task specs

Every task is one file here (D70). Claude drafts it, the user approves the acceptance criteria, an agent executes it, verification runs, the commit references it.

## Rules

- File name `NNN-short-name.md`. NNN is the next free number, three digits. Numbers are never reused and specs are never deleted.
- The status line at the top is one of: draft, approved, done, dropped. It carries the date of the last change. A spec is "done" only after its changes are committed, which needs the user's read of the diff (D72).
- "Checks" says how each criterion is verified.
- Tests are written from the acceptance criteria before the code (D73).
- An executed spec gets a "Results" section: what was built, the output of the checks, measured numbers, what failed.

## Template

```
# NNN — Title

Status: **draft** (YYYY-MM-DD).

Tool and model: ...

## Goal
## In scope
## Out of scope
## Acceptance criteria
## Checks
## Files expected to change
## Commits
## Open points for the user
## Results
```

## List

| # | Spec | Status |
|---|------|--------|
| 001 | [Repo skeleton](001-repo-skeleton.md) | done 2026-11-10 |
| 002 | [Engine core](002-engine-core.md) | done 2026-11-10 |
| 003 | [Training environment and benchmark](003-training-environment.md) | done 2026-11-11 (GPU-free run added) |
| 004 | [Encoding contract](004-encoding-contract.md) | done 2026-11-11 |
| 005 | [Deal flow A](005-deal-flow-a.md) | done 2026-11-11 |
| 006 | [Encoding, environment, bindings, record](006-bindings-and-environment.md) | done 2026-11-12 |
| 007 | [Model and PPO learner](007-model-and-learner.md) | done 2026-11-11 |
| 008 | [Pipeline smoke run](008-pipeline-smoke-run.md) | done 2026-11-23 |
| 009 | [Deal flow B: announcements and kontra](009-deal-flow-b.md) | done 2026-11-25 (merge `8a65214`) |
| 010 | [Deal flow C: klop, berač, solo brez, valat, radelci](010-deal-flow-c.md) | done 2026-11-30 (engine 0.4.0; odprti berač and barvni valat behind a switch, off) |
| 011 | [Bots and arena](011-bots-and-arena.md) | done 2026-11-30 (crate `tarok-bots`; readings 8 to 11 accepted, D178) |
| 012 | [First full training run](012-first-full-training-run.md) | done 2026-12-03: both transformers ahead of the rule bot at 6,000 updates, G4 met; transformer 12 goes to spec 020 |
| 013 | [Three rulings of 12 November](013-rulings-of-12-nov.md) | done 2026-11-12 |
| 014 | [Longer run on deal flow A](014-longer-run-flow-a.md) | done 2026-11-24 |
| 015 | [Findings of the longer run](015-findings-of-the-longer-run.md) | done 2026-11-24 (`65cc565`) |
| 016 | [Aligned updates: every played deal is trained on](016-aligned-updates.md) | done 2026-11-29 (`6638de1`, `7984c47`, `7b02ae9`) |
| 017 | [Trial: the entropy controller's lower limit at 0.001](017-entropy-floor-trial.md) | done 2026-11-25 (`931d7d4`); 0.01 stays (D153) |
| 018 | [First runs on deal flow B](018-first-runs-on-flow-b.md) | done 2026-11-27 (`41c6f29`, `453885c`) |
| 019 | [App shell and Play against the rule bot](019-app-shell-and-play.md) | done 2026-12-04 (live on Pages; phone run by the user) |
| 020 | [Rust forward pass, golden test and WASM build](020-forward-pass-and-wasm.md) | done 2026-12-05: the forward pass in Rust and WASM, the golden test, the first release `models/tarok-c1` (D186, D187) |
| 021 | [Report skeleton](021-report-skeleton.md) | done 2026-11-30 (`report/`, `tools/report_data.py`, `check_report.py`, `build_report.py`) |
| 022 | [The trained network as a level in the app](022-network-level-in-app.md) | done 2026-12-06 |
| 023 | [The deal record at the end of a deal](023-deal-record-at-the-end.md) | done 2026-12-06 |
| 024 | [The network's signals measured](024-signals-measured.md) | done 2026-12-07 (G8 met, G9 not met) |
| 025 | [The explanation panel, layers 1 and 2](025-explanation-panel.md) | built 2026-12-15 (D284, D305); open: the phone check |
| 026 | [Coached play and review grades](026-coach-and-grades.md) | built 2026-12-15 (D306 to D308); open: criterion 3 on the final agent, the phone check |
| 028 | [Lessons and rule cards](028-lessons-and-rule-cards.md) | approved 2026-12-16 (D319); the six lessons and the rule cards built 2026-12-21, the texts wait for the user |
| 029 | [The adviser: entering a real deal](029-adviser.md) | approved 2026-12-16 (D314); built the same day; open: criterion 17, the timed test with real cards |
| 031 | [35 points plus a card wins](031-35-plus-a-card.md) | done 2026-12-07 (engine 0.5.0) |
| 032 | [The agent's choices before the first card](032-choices-before-the-first-card.md) | done 2026-12-09 (parts 1, 1b, 2 and 3; the fine-tune released as `tarok-c2`, D226) |
| 033 | [The evaluation suite](033-evaluation-suite.md) | approved 2026-12-10 (D255 to D260); redraw, E1, E3, E7, E8 built 2026-12-10; E2 run for `tarok-c2` and `tarok-c1` 2026-12-12 |
| 034 | [The training improvements](034-training-improvements.md) | done 2026-12-10 (built 2026-12-09; the 6 × 256 run loses to `tarok-c2`, not released) |
| 035 | [The app's new look: template C3-B](035-redesign-c3b.md) | built 2026-12-10 (D240, D241) |
| 036 | [The T0 rule toggles and the rules screen SC-07](036-rule-toggles.md) | approved 2026-12-12 (D285, D286); parts 1 to 4 built 2026-12-13; criterion 3 amended (D295); part 5, the check run, done 2026-12-15: no loss against `tarok-c3` under any preset, the probe's condition (criterion 30, third part) missed |
| 037 | [Odprti berač and barvni valat through training, bots and the app](037-odprti-berac-barvni-valat.md) | approved 2026-12-12 (D286); parts 1 and 2 built 2026-12-15; part 4 (the check run) prepared and not run (D304) |
| 038 | [Team play: what its errors cost, and a first run with reward shaping](038-team-play-shaping.md) | approved 2026-12-11 (D270 to D278); parts 1 and 2 built 2026-12-12 (D283); run and evaluation 2026-12-12: success missed, strength up; released as `tarok-c3` (D290); control run (D289) done 2026-12-12, evaluated 2026-12-13: no strength and no lower cost from the shaping shown; Batch 59 answered (D292 to D294): team play paused |
| 039 | [Rare contracts](039-rare-contracts.md) | approved 2026-12-15 (D303); two runs (D309), both stopped by their checks: berač is learned and then lost; part 5, a loss that holds it, is built (D310); its replay test stopped before the new loss was tried, run 3 did not start; Batch 69 asks what next |
| 040 | [The agent's cards: the network proposes, redrawn hands decide](040-search-in-card-play.md) | approved 2026-12-16 (D324); built the same day, part 2 (the king call, D332) too; open: criterion 13, the phone |
| 041 | [Pagat ultimo is written by its player only](041-pagat-ultimo-by-its-player.md) | approved 2026-12-16 (D330); built the same day (engine 0.7.0); P7 settled (D340) |
| 042 | [Learning from the search, one network or several, and the bidding](042-learn-from-the-search.md) | approved (D333); the three runs are done and one network is chosen and in the app as `tarok-c5` (D341); for the search on draws that fit the bids no gain is shown (D342); the final fine-tune is spec 043 |
| 043 | [The bids learn from whole deals](043-bids-from-whole-deals.md) | the run (D344, D346) and three more rounds (D347) done 2026-12-21: criterion 6 missed; the network of round 2 won the match of criterion 4 all the same (D348); released as `tarok-c6`, the app's agent since 2026-12-22 (D350, D351) |
| 044 | [The search draws likely hands, and a network that guesses the hidden cards](044-likely-hands.md) | approved 2026-12-22 (D380 to D383); part 1 built, criteria 4 and 16 to 18 passed, in the app since D384 and in `main` since D388; part 2 built, first stage done, the five long runs started 2026-12-28 (D385) |
| 045 | [The end of a drawn deal](045-the-end-of-a-drawn-deal.md) | in work since 2026-12-28 under D385: a small network that ends the search's drawn deals in place of `rule-v0`; not in the app |
| 046 | [The numbers of the search](046-the-numbers-of-the-search.md) | done 2026-12-31: `models/tarok-c7` is ready; released only on the user's word |
| 047 | [The search before the first card](047-search-before-the-first-card.md) | won its match 2026-12-31 (D398); the checks before a release are open |
| 048 | [Bids for the stronger card play](048-bids-for-the-stronger-cards.md) | in work 2026-12-31 |
| 050 | [Single deals: share, daily deal, what if, import and delete](050-single-deals.md) | done 2026-12-28 |
| 051 | [Puzzles from own mistakes, bidding practice, progress](051-puzzles-and-progress.md) | done 2026-12-28 |
| 052 | [Scoring calculator](052-scoring-calculator.md) | done 2026-12-28 |
| 053 | [The app in English](053-english.md) | done 2026-12-28; the user corrects the texts |
| 054 | [A second weight file for the app's agent](054-second-weight-file.md) | done 2026-12-29 (D405); switched off |
