# Progress log

One entry per session (D71). Newest first. Measurements are numbers that were actually measured; estimates are marked as such.

## Entry format

```
## YYYY-MM-DD — session N (tool, model)
**Done:** what was finished.
**Measurements:** numbers measured this session, with how.
**Broken:** what does not work or was dropped.
**Next:** the next step.
```

## 2026-12-31 — the agent's search comes with its second file (parallel session of session 3, Claude Code 2.1.358, claude-opus-5-6; ai-log row 12q)

**Done:** The agents' branch is merged into the app's twice. The new search (`exact-0.67-128-2`) works only with the belief network's file, which the app does not ship, so today's agent plays as before. `models/tarok-c7` is in the folder and not in the app.

**Broken:** Two tests of spec 054 were too weak: most of their deals were berač or valat, where the belief network has little or no say, and the test of a second file that does not come could not fail. Both now use deals that the network changes.

**Rehearsal:** `tarok-c7` was put into a copy of the app. The golden files, the six lessons, the module's crate and both demo seeds pass. It was stopped before the unit and browser tests ended (D408); CI runs them at the release. The report now takes goal G9 from `docs/eval/g9-NAME.json` for an agent with a belief network.

**Spec 047 in the app:** With a belief network the hint, the panel, the coach and the grades use the agent's search at the talon and the discards, as the bots do. A new sentence (T12) says when it left the network's move. These moves are graded by the dealt hands, as cards are. The coach's limits were not measured for them. Nothing changes for today's agent. Time of the hint with `tarok-c7` at the talon and the discards, on a PC full of other work, so an upper bound only: median 75 ms, p95 369 ms (54 decisions of 60 deals; cards in the same run 50 and 319 ms). It is measured again on a quiet PC at the release (`scripts/time-play.mjs`).

**Next:** The best agent at the freeze goes into the app on 4 or 5 January, on the user's word.

## 2026-12-31 — spec 047: the agent searches at the talon and the discards (side session, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12p)

**Done:** The search before the first card won its match and is part of the agent (D398), only with a belief network. `agent_ahead` gives its numbers to the app. The bid labels of spec 048 are being made by this agent.

**Measurements:** `ahead-td-256-1` against `tarok-c7` as it was: +0.24 points per seat and deal (0.02 to 0.46, 9,000 deals x 8). The king call lost in the screening (-1.0) and the kontras lost in a short look, so both stay with the network.

**Broken:** nothing known. The time of the new search on a phone is not measured yet.

**Next:** the wide belief network (spec 044) when its training ends, then the new bids (spec 048).

## 2026-12-31 — spec 046: tarok-c7 is ready for the user's word (side session, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12p)

**Done:** After a pause (29 December, 14:35, to 31 December, 10:23) the last checks before a release ran. `models/tarok-c7` is put together: the playing network of `tarok-c6`, a belief network of 3.3 MB and the exact draws. `agent_card` takes the new search only when the model has a belief network, so the app plays as before until it ships the file.

**Measurements:** Težko against `rule-v0`: +9.45 points per deal (9.19 to 9.71); `tarok-c6` +8.71 on the same deals. Against today's app +0.73 points per seat and deal (0.41 to 1.06). With `rule-v0` on the other side: defence better by 2.90, declarer's side by 1.51. 16 of 20 test hands pass, as before.

**Broken:** The lowest limit of the coach (6 points) missed its bar on even fresh hands (2.61, the bar is 3) and passed on hands dealt from the guess (3.48). It stays; the user may correct it.

**G9 with the belief network** (`docs/eval/g9-tarok-c7.json`, 5,000 deals of `signals.py`): the Brier score over every decision that G9 counts is 9.2% better than an even guess (9.1 to 9.3), so G9 stays not met. Where the search uses the guess, in the card play, it is 14.0% (13.9 to 14.2); the head of `tarok-c6` has 8.1% on the same cards. The head alone gives the number of `signals.json` again, 6.4%. The comparison of the hidden cards with the record was added after this run and ran on 40 deals only; the run was not made again (D397).

**Next:** 150,000 deals with more kinds of players (D395, running), then the wide run of spec 044 on them.

## 2026-12-29 — the app is ready for the next search (parallel session of session 3, Claude Code 2.1.358, claude-opus-5-6; ai-log row 12q)

**Done:** The branch of the agents session (`285052e`) is merged into the app's branch. "Zakaj?" has a sentence for hands dealt straight from the guess, and a golden test plays 16 deals with a belief network of 8 bits a weight, native and in WASM. Today's agent plays and speaks as before.

**Broken:** Nothing known.

**Next:** The release checks of the agents session, then the user's word. Then the steps of `docs/final-agent.md`.

## 2026-12-29 — the module is built for speed, and the times of the next search (parallel session of session 3, Claude Code 2.1.358, claude-opus-5-6; ai-log row 12q)

**Done:** The engine module is compiled for speed in place of size (D407). The candidates for the next search were timed in the module for the agents session (table at the end of `docs/specs/054-second-weight-file.md`).

**Measurements:** On a quiet PC under Node: a card of today's agent median 11.1 to 12.5 ms before and 7.8 to 8.2 after, p95 34 to 41 and 22 to 25; the module 39 kB larger, gzipped. App suite: 785 passed, 2 skipped.

**Broken:** Nothing known. The draws from the guess (`exact-…`, spec 046) report no pool, so "Zakaj?" would use the sentence of the even draws. They need a mark of their own before a release.

**Next:** The agents session picks the search and the network. Then the new sentence, and the steps of `docs/final-agent.md`.

## 2026-12-29 — the third merge, and the games of people (parallel session of session 3, Claude Code 2.1.358, claude-opus-5-6; ai-log row 12q)

**Done:** The third merge is in `main` and published (D406): "Začni" stays in its place when the agent has loaded (247 px before, 0 now, checked on the public page). For goal G18 there are instructions for the two people (`docs/manual-tests/people.md`) and `tools/human_games.py`, which gives their points per deal with the standard error. `user_games` gives only the cost of single moves.

**Broken:** Nothing known. The review of the tool found that deals with a hint were mixed into the main number and that cards seen at another level still counted; both corrected.

**Next:** Done the same day, see the entry above.

## 2026-12-29 — spec 054: a second weight file, switched off (parallel session of session 3, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12q)

**Done:** The app can load a belief network beside the playing one, if a release brings it (D405). Today none is named, and nothing changes. If the file does not come, the agent plays without it, and a session stored with it stays open for the next start. "Zakaj?" asks the belief network only before the agent's full choice (`src/bots/src/one_decision.rs`, agreed with the agents session).

**Measurements:** With a trained network of 2.5 MB in a trial build, taken out again: 12.07 MB of 15; eight browser tests in both browsers, among them a deal offline. At 100% load of the PC, so as ratios: a card median 19 ms without and 31 ms with it; the cards of "Zakaj?" 71 and 76 ms (321 before the change).

**Broken:** Nothing known. The review found that one failed download would have closed the user's session; corrected before it could happen.

**Next:** The match of the agents session, then the user's word on the release.

## 2026-12-29 — a tap on "Začni" that was lost (parallel session of session 3, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12q)

**Done:** A browser test hung once in CI. It was a fault of the app: when the agent had loaded, its three steps appeared above "Začni" and pushed the button 247 points down. A tap in that moment was lost or fell on a step. The steps now stand there from the start, disabled until the agent is there. The notes about the model on coached play and "Igra dneva" stand below their button and keep their line. At the table the row of "Namig" has its height from the start, and in "Svetovalec" the note keeps its line until the next entry. A test holds nine pages still while the agent loads, also scrolled to their end, and one the hand at the table. CI keeps the page of a failed browser test.

**Measurements:** The start alone, in WebKit: 8 of 940 starts lost before the change. After it, the new tests and the browser tests of the touched pages pass in both browsers (100).

**Broken:** Nothing known.

## 2026-12-29 — ready for the final agent (parallel session of session 3, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12q)

**Done:** `docs/final-agent.md` lists every step from the release to the demo, with who does it and what shows that it is done. `tools/change_agent.py` writes a new release into the 37 files of code, lessons and tests that name the agent. The report takes the agent's numbers from the shipped folder and the counts of the goals from `docs/goals.md`; a number that no longer fits its sentence becomes a TODO. The scan for the demo seeds is part of the repository (`src/app/engine-wasm/tests/demo_seeds.rs`).

**Measurements:** The tool was tried on `tarok-c5` and undone: the level lines it wrote are those of the release of 2026-12-20, and the tests of the shipped model passed. The scan of 300 and 600 seeds takes 5 s and still lists the demo seeds 92 and 18. 151 tests of the tools pass. The report has 5 pages, with the goals and their reasons and a figure of the app.

**Broken:** Nothing known.

**"Zakaj?" on a quiet PC (01:35, load 1 to 2%):** p95 of 184 decisions 89 ms for the cards and 371 to 415 ms with the counterfactual; times 4 at most 1.7 s, limit 2 s. Criterion 9 of spec 027 is met. The king call takes 0.3 s in place of 0.9 s.

**Next:** The final agent; the phone checks of the user.

## 2026-12-29 — specs 044 and 046: the new guess wins points in play (side session, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12p)

**Done:** After the pause of 28 December both runs went on at 01:40. The comparison in play of [spec 044](specs/044-likely-hands.md) is finished. The match of criterion 16 started at 04:21, in ten parts, so a stop costs one part at most.

**Measurements:** `one_step`, 8,000 new deals, points per seat and deal against today's search. The same search with the belief network ("cards", seed 44): +0.60 (+0.26 to +0.95). With a pool of 8,192 draws and 512 of them taken: +0.72 (+0.26 to +1.18). The difference between the two is not shown. All bot tests pass on the branch with `main` taken in.

**Broken:** nothing known.

**The match of criterion 16: passed** (16,000 deals x 8 seatings, cut from 20,000 before any look). The search with the belief network against today's search: +0.36 points per seat and deal (0.21 to 0.50).

**The match of spec 046: passed at the first look** (4,000 deals x 8 seatings). The exact draws with the larger network, packed to 3.3 MB, against today's app: +0.73 points per seat and deal (0.41 to 1.06, 2.29 standard errors).

**Next (D394, what makes the agents stronger goes first):** the checks a release needs, and the user's word; then 60,000 wide deals and a short run on them. The finisher only if time is left.

**The larger belief network (10:06):** 0.219 bits saved per hidden card on 10,000 held-back deals, against 0.181 of the smaller one. Hypothesis: 0.01 to 0.02 more; it is 0.038 more. On the deals with a player it has never seen it is only 0.007 better (0.002 to 0.011), no more than two small seeds differ. It is too sure of itself there: with its logits divided by 1.5 it is about 0.02 better.

**A lesson:** The held-back deals had the same kinds of players as the training deals. The number on them did not show how the network does among strangers. Every belief run now measures the strangers' deals beside them.

**Hands drawn straight from the guess (spec 046, D393):** The pool of even draws loses much of a sharp guess and costs a replay per draw. The new rule `exact-A-N-L` works out the exact chance of every place and draws from it. Tests: a small position by chi-square, 20 real positions against 40,000 weighted even draws. A card with 128 hands takes less time than today's search (6.6 against 9.8 ms, native, a loaded PC). It is not yet measured in play.

**Run log:** `s044-cards-8-passes` (seed 47, the small network, 25,000 steps) started at 10:22 and was stopped at step 17,100 (D394). It would only have said whether size or passes made the gain.

## 2026-12-28 — the app's features merged into `main` (parallel session of session 3, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12q)

**Done:** `main` with the search on likely hands (specs 044 to 046) is merged into the app's branch, and the branch into `main` (D403). The phone checks have a part D for the new features. README, report and demo name them.

**Measurements:** On the merged state: unit tests of the app 768 passed, 2 skipped, 3 over their time limits with other work on the PC; the three pass alone. All 82 browser tests pass in chromium. CI passed 161 browser tests in both browsers and failed one: the test read the page in the middle of a reload. It is corrected. Precache 9.28 MB.

**Broken:** Nothing known.

**The report, the same day:** The abstract is drafted with the numbers of `tarok-c6`. The method, the limitations and the AI-use declaration name the new way of working (D379) and count the decisions of the agents apart (11 of 386). A review pass checked each claim against its source.

**The times, on a quiet PC (18:12 to 18:18, load 7 to 9%, one training on the graphics card):** a move p95 30 to 45 ms in Chromium, times 4 for a phone at most 212 ms (limit 500). "Zakaj?": the cards p95 79 ms, with the counterfactual 736 ms; the king call takes 1 to 4 s. After that the king call got a cache per suit order: about four times faster with the same bits, not yet measured on a quiet PC. Details in the results of specs 027 and 030.

**The app in English, further:** a whole deal at a real table and four lessons are walked in English too. That found a cut-off title and two rows of low buttons in "Svetovalec"; corrected.

**Next:** The time of a move on the phone (specs 027 and 030), the user's phone checks and text corrections, then the final agent and its numbers.

## 2026-12-28 — spec 053: the app in English (parallel session of session 3, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12q)

**Done:** The app speaks English beside Slovenian: every text, the rules, the explanations, the lessons and the rule cards. The language is chosen in the settings or with `?jezik=en`. "Slovar" explains 24 terms, which stay Slovenian. The English texts are drafts for the user to correct.

**Measurements:** On the PC, with other work running beside. G13 in both languages: 500 decisions, 10,444 clauses, 0 wrong. Unit tests of the app, the whole suite: 769 passed, 2 skipped, 2 failed on time limits; both passed alone. Browser tests in chromium, all: 82 passed. Precache 9.24 MB.

**Broken:** Nothing known. The review pass found a wrong sentence in the explanations of card play and two in a lesson, among others; all are fixed.

**Next:** The push, CI, and the merge request to the main session.

## 2026-12-28 — spec 052: the scoring calculator (parallel session of session 3, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12q)

**Done:** "Računalo": at a real table the players enter how a deal ended and see what each of them writes, with a table of the evening. No card is entered, no model is needed. The user's new way of working is recorded (D379: no batches), and G3 is read on the full-length runs (D400: not met).

**Measurements:** On the PC. The calculator writes what the engine writes for 50,000 random deals and for 18 deals worked out by hand. Unit tests of the app without the six slow engine files, which the change does not touch: 663 passed, 2 skipped. Browser tests of the calculator, chromium and webkit: 6 passed; of the adviser, webkit: 2 passed.

**Broken:** Nothing known. The two review passes found, among others, a klop of three piles of 23 that was scored as if the fourth player had a trick, 70 points without a valat, and a wrong note on the mond in solo brez; all are fixed.

**Next:** Spec 053 (English), then the whole suites, the push and the merge request.

## 2026-12-28 — spec 051: puzzles, bidding practice, progress (parallel session of session 3, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12q)

**Done:** "Učenje" has "Uganke" (the learner's own mistakes, asked again), "Vadba licitiranja" (ten hands, one bid each) and "Napredek" (mean entry and mistakes over time and by phase). The grades of the stored deals are computed once per model in the background and kept.

**Measurements:** On the PC. Unit tests of the app, the whole suite: 724 passed, 2 skipped, 2 failed. One of the two is the coach's time limit, which passes alone. The other was a test of "Pregledi" that did not close the table's page first; it is corrected and passes. Browser tests of the study pages, the lessons and the look, chromium and webkit: 16 passed.

**Broken:** Nothing known. The review pass found 15 points, among them a left puzzle that could move the deal of the next page, a missing button under S6, and grades of an older model that stayed; all are fixed.

**Next:** Spec 052 (the calculator), then 053 (English).

## 2026-12-28 — spec 050: single deals (parallel session of session 3, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12q)

**Done:** On the user's order the planned app work goes on without a stop (D373); Batch 81 is accepted (D374 to D378). Spec 050 is built: a deal passed on as a link, "Igra dneva" with the agent on the same cards, "Igraj od tu" from the review, the rules as a code, the import of the records and "Izbriši vse podatke". The size and the first load of the published app are measured (spec 030, criterion 7, and G14).

**Measurements:** On the PC with other work running. The engine crate of the app: 112 tests passed, 1 ignored. Unit tests of the app: 703 passed, 2 skipped, 1 failed on its time limit under load (the coach's p95) and passed alone. Browser tests of spec 050 and the look tests, chromium and webkit: 14 passed. The first load and the size are in the results of spec 030.

**Broken:** Nothing known. Two review passes found faults, all fixed before the commit.

**Next:** Specs 051 (puzzles, bidding practice, progress), 052 (the calculator) and 053 (English), then a merge request to the main session.

## 2026-12-28 — specs 044 and 045: the long runs, and the end of a drawn deal (side session, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12p)

**Done:** The user gave the yes for the whole chain of runs (D385). The five long runs of [spec 044](specs/044-likely-hands.md) started at 11:43. The belief network runs in Rust and can weight the draws of the search. `one_step` compares candidates of the search on single changed cards. [Spec 045](specs/045-the-end-of-a-drawn-deal.md) is written and its code is built: labels, network, training, the search with it. The forward pass answers many seats at once and multiplies four rows at once, with the same bits.

**Measurements:** The ending of `rule-v0`, by which the search judges, and the ending of the network itself agree about which card is better with a correlation of 0.38 (0.27 to 0.48; 2,000 deals): 0.25 in tricks 1 to 4, 0.25 in tricks 5 to 8, 0.73 after that. A first measurement on 60 deals had said 0.20; it was noise and is withdrawn. The first long run ("cards", seed 44) ends at 1.409 bits per hidden card on the held-back deals; even guessing needs 1.668. In the app's module a deal takes 11 to 20% less time (8 deals, two runs). The critic of `tarok-c4` in that place lost 6.2 points per seat and deal (40 deals, -11.8 to -0.7).

**The merge:** The user said yes to the merge into `main` (D388). It is done (`296e50e`); all seven workflows are green and the app is published. It publishes the search on likely hands (D384). "Zakaj?" and the comparison with the learner's card now name the 512 hands dealt and the 128 likelier ones taken (D387). The library `wide` is new in the engine (D386). Speed is no limit any more where it makes the models stronger (D389). The step of the lesson "Kje je kralj?" stays (D390). The app does not load the new networks: on 409 searched cards it plays, number for number, as before.

**Review:** A separate review found eight faults in the first version of spec 045, all fixed before the labels were made: the labels held only two contracts, the baseline came from too few deals, a radelc doubled a lost mond, the quick comparison favoured the new network, the epoch was picked on the test deals, and three programs accepted wrong inputs in silence.

**Broken:** Two of our jobs on the graphics card at once filled its memory and slowed both by a factor of 4 to 10. From now on one job at a time; the labels run on the processor.

**The five long runs (11:43 to 17:57): criterion 11 of spec 044 is met.** One row per card guesses the hidden cards better than today's input: 0.013 and 0.021 bits more saved per hidden card on the two seeds, 10,000 held-back deals. It saves 0.181 bits; the released network saves 0.075. "rows" was cut off by an app update and ran again from the start.

**Run log:** `s044-cards-large` (seed 46, width 256, 4 layers, 25,000 steps) started at 18:02, about 11 hours. Hypothesis: 0.01 to 0.02 bits better than the smaller network. Checks: time per step, lost numbers, the held-back deals.

**A lesson:** The first small network of spec 045 agreed better with the endings it learned and played worse (-1.30 points per seat and deal, -2.00 to -0.60, 2,000 deals). A better number on the training goal is not strength.

**Next:** The comparison in play of the search with the new guess (8,000 deals, running), then a match with the best way. Then the network of spec 045 from 20,000 deals, alone and mixed with `rule-v0`.

## 2026-12-22 — spec 044, part 1: the search draws likely hands (side session, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12p)

**Done:** Batch 85 is answered, all as recommended (D380 to D383). Part 1 of [spec 044](specs/044-likely-hands.md) is built: draws weighted by the network's own guess of the hidden cards. The app still plays the old search. Nothing was trained.

**Measurements:** a = 0.5 is the best power: 0.066 bits saved per unseen card (0.064 to 0.067), 2,000 deals. With no weight the choice is the old one on 10,153 decisions. In the module under Node 4 × p95 is 181 ms against 160 ms today (limit 300).

**Broken:** nothing known.

**Part 2, the same day:** The deals, the three forms, their training and the judge are built. The trial of 50 steps took 0.81 s per step for "cards", 0.18 for "flat" and 0.13 for "rows". On 1,000 trial deals (seed 4430009) the released network's output saves 0.076 bits per unseen card among four agents (0.071 to 0.081) and 0.065 with other players at the table (0.057 to 0.072).

**The table of criterion 4 (2026-12-23): passed.** With the likely draws the defence is better by 0.47 points per deal (0.25 to 0.70; 160,000 deals) and the declarer's side by 0.44 (0.04 to 0.83; 40,000 deals). The app still plays the old search until the user has said yes (Batch 86).

**Criteria 16 and 17 (2026-12-23): passed,** on `tarok-c6`. The match over all seats: +0.19 points per deal (0.07 to 0.31; 20,000 deals × 8 seatings). Against `rule-v0`, 40,000 deals each: the defence is better by 0.72 (0.37 to 1.07), the declarer's side +0.36 (−0.01 to +0.73). The guess with other players at the table saves 0.055 bits per unseen card (0.054 to 0.057), among four agents 0.059; with a player it does not know 0.030. All 200,000 training deals are played.

**Criterion 18 (2026-12-23): passed.** The coach's limits of 6, 9 and 13 points stay (cost on fresh draws 4.01, 5.45 and 9.25 points). 16 of the 20 test hands pass, as with the old search. Težko against `rule-v0`: +8.71 points per deal (8.45 to 8.96; 10,000 deals, seed 40100); the old search had +8.59 there. Part 1 is measured.

**The switch (2026-12-23, D384):** The app plays with the new search, on this branch. Bots of Težko, hint, coach, adviser, review, "Zakaj?" and the check of the lessons share one function. Strength of Težko: +8.71 points per deal against `rule-v0`. `tarok-c1` no longer plays one lesson step (Batch 87 B). A Težko session stored before the switch may not continue. In the module 4 × p95 is about 270 ms beside Blender, against 230 with the old search (limit 300).

**The first stage of part 2 (2026-12-23):** Four short runs, 20,000 deals, 2,500 steps, seed 44; configs in `src/train/configs/belief/`. On 10,000 held-back deals "cards" saves 0.140 bits per unseen card (0.139 to 0.142), the better "flat" 0.115, "rows" 0.084, the released network 0.075. "cards" is ahead of "flat" by 0.025 (0.024 to 0.026), so its long runs may start by the rule written before. Points in play are not measured.

**Next:** The user's answer to Batch 87 (the long runs, one lesson step), and their word for the merge into `main`.

## 2026-12-22 — the merge of the app session; its numbers on `tarok-c6` (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12m)

**Done:** The branch `claude/app-rest-3482d4` is merged into `main` (D372). Specs 027 and 030 (criteria 1 to 6) are now on `main`. The tests of the app session that loaded `tarok-c5` load `tarok-c6`. New demo seeds for `tarok-c6`: 92 for play, 18 for coached play (`docs/demo.md`, `src/app/tests/e2e/why.spec.ts`). `docs/goals.md` and the report's results and limitations name `tarok-c6`.

**Measurements:** G11 on `tarok-c6`, 680 decisions, seed 270200: mean Spearman 0.076 ± 0.031 against random weights, deletion area lower by 0.111 ± 0.016; met (`docs/eval/attribution-tarok-c6.json`). G12: 82 counterfactuals on 200 decisions, all confirmed. G13: 500 decisions, 10,444 clauses of spec 025 and 2,000 of spec 027, 0 wrong. Precache 9.26 MB. Seed 92: the agent bids ena (74%); following the hints the user declares ena with a called king and wins 60. Seed 18: the agent bids solo tri, 44 points over passing; the counterfactual swaps škis for tarok XVI. Tests after the merge, on the PC at 100% load from the agent session: Rust (bots, engine, engine-wasm) and `tools/tests` (132) passed. Unit tests: 613 passed, 2 skipped, 11 failed on time limits; the 9 files passed alone except the coach p95 (576 ms against 500 ms), which passed in its own run (6 of 6). Browser tests, chromium and webkit: 134 passed, 2 skipped.

**Next:** Publication on GitHub Pages with this push. Then the phone checks (`docs/manual-tests/phone-checks.md`), the lesson texts, criterion 9 of spec 027 on a quiet PC (D371), and spec 044 in the agent session.

## 2026-12-22 — spec 043: the release of `tarok-c6` (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12m)

**Done:** The user accepted Batch 79 (D350, D351). `tarok-c6` is exported into `models/tarok-c6` with the measured rules S14 b, S18 b and S40 b, and is the app's agent in place of `tarok-c5`. MODEL.md, `strength.json`, `signals.json` and `coach.json` are in its folder. The lessons now name `tarok-c6`. The coach keeps the Q gap of the bids (D351).

**Measurements:** The export's golden check passed on 10,003 states. The tensors are the same bytes as the checked candidate; only the metadata of the measured rules differs, so the SHA-256 is now `983dde41…`. `lessons check --model tarok-c6`: every step of the six lessons is supported. The signals were measured again on the released file (the app's test ties `signals.json` to the shipped SHA-256), on the CPU because the GPU was busy: G8 66.9% and 84.5%, G10 mean absolute error 26.5. The first run on the GPU (67.9%, 85.0%, 26.1) lies inside these intervals. The deal for the pagat lesson test moved from 587 to 149: with `tarok-c6` the learner bids ena in deal 587 and holds 10 taroks.

**Next:** The side sessions go on: specs 027 and 030 in the app session, spec 044 in the agent session. The user decides on merging their branches.

## 2026-12-22 — spec 043: the release checks of `tarok-c6` (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12m)

**Done:** The checks of criterion 8 for the network of round 2, as `tarok-c6`, outside git in `src/train/runs/release-c6/`. Batch 79 (the release, and the old Q of the bids) is put to the user. On the user's order two side sessions started on 21 December: one for all work outside the agents, one for how to improve them (spec 044 drafted there).

**Measurements:** Arena, 10,000 deals × 8 seatings each. Steps against `rule-v0`, seed 40100: Težko +8.59, Srednje +5.83, Lažje +3.62 points per deal (`tarok-c5` +8.60, +5.86, +3.51). Against `tarok-c5` under six rule sets, seeds 4343211 to 4343219: +0.07 to +0.44, none below 0. The coach: every phase cost above its limit; card limits 13, 9 and 6 hold. Details and intervals in spec 043.

**Broken:** The computer restarted at 15:42 on 21 December and killed three background tasks; they were started again and finished.

**Next:** The user's answer to Batch 79. If (a): the release into `models/tarok-c6` and the app switch.

## 2026-12-22 — specs 027 and 030, the goals table, the demo script (parallel session of session 3, Claude Code 2.1.306, claude-sonnet-5-6; ai-log row 12o)

**Done:** Batch 80 and Batch 69 B answered (D360 to D365); Claude goes on with the work outside the agents (D366 to D370). Built: no points per move in card play in "Zakaj?" (D365); the levels screen and `?seme=N` (spec 030, criteria 1 to 4); the cards a choice depends on and the counterfactual in the panel (spec 027); `docs/goals.md` and its check (criterion 6); `docs/demo.md` with seeds 98 and 48 (criterion 5). Report sections drafted: introduction, goals, stack, method, results, limitations, AI-use.

**Measurements:** On the PC at 100% load from other work, after the fixes of the review pass. Unit tests: 623 passed, 2 skipped, 1 timing test failed (coach p95 630 ms against 500 ms) and passed alone. Browser tests, chromium and webkit: 134 passed, 2 skipped. `tools/tests`: 132, one failed (the report build test hung its fault on a `TODO` that the written section no longer has); fixed, the 5 tests of the file pass. Spec 027: 83 counterfactuals on 200 decisions, each confirmed on a new seat; audit 500 decisions, 1,975 clauses, 0 wrong. Time of the numbers in WASM (42 decisions): p95 1.4 s, 3.8 s with the counterfactual, worst 15 s; criterion 9 is not met. CI on `14cc4a7`: app, engine, bots and forward green; the app job took 27 minutes (22 before).

**Broken:** `tools/check_report.py` fails checks 12 and 15 until `tools/report_data.py` runs at the merge. G14 is not measured yet: the PC was busy. G2, G5 and G19 are recorded as not met (D369).

**Next:** The main session merges the branch into `main` and publishes (D372; criterion 9 stays as built until measured, D371). Then the phone checks (`docs/manual-tests/phone-checks.md`), the lesson texts, and after the final agent the numbers of the report.

## 2026-12-22 — the work outside training: two spec drafts, counted nouns, documents (parallel session of session 3, Claude Code 2.1.306, claude-sonnet-5-6; ai-log row 12o)

**Done:** Specs 027 and 030 drafted, not approved (Batch 80). One list of the open phone checks: `docs/manual-tests/phone-checks.md`. README, `docs/architecture.md` and stale lines of the planning README updated. App fix: a counted noun now follows the Slovenian number (tricks taken, cards left, discard, number of moves in Nastavitve). Before, the app could write "1 štihov". `check:style` now reads `tn()` as a text call.

**Measurements:** On the PC while another session's matches used about 10 of 12 threads. Unit tests: 566 passed, 2 skipped, 1 timed out; that file passed alone (9 of 9). Browser tests (chromium and webkit): 121 passed, 2 skipped, 5 webkit tests hit their time limit. Four of the five passed on a rerun. The fifth (spec 023, review) passed alone in 44 s with a limit of 240 s instead of 60 s. Lint, types and `check:style` passed.

**Broken:** `tools/check_report.py` fails checks 12 and 15 until `tools/report_data.py` runs at the merge (new model tag in the AI log). This session ran on Sonnet 5.6; D152 names Opus 5.5.

**Next:** The user decides Batch 80 and Batch 69 B and corrects the lesson texts. Then specs 030 and 027.

## 2026-12-21 — note 08: cards as inputs, and what the agent infers (side session, Claude Code 2.1.306, claude-opus-5-6; ai-log row 12p)

**Done:** Research note [08](planning/research/08-card-inputs-and-inference.md), the draft of [spec 044](specs/044-likely-hands.md) and Batch 85. The measuring program `src/bots/examples/inference_probe.rs`; its analysis and outputs are in `src/bots/results/note08/`. No training, no change of the product.

**Measurements** (`tarok-c5`, seeds 4400100 to 4406100; 95% intervals by deal):

- The network names the seat of the hidden called king right in 84.8% of 772 positions; the likeliest seat of the search's draws is right in 53.5%.
- Bits saved per unseen card against the search's draws, four agents, 3,600 positions: the network's card output 0.083 (0.078 to 0.088), draws weighted by all actions 0.123 (0.119 to 0.127), by the bids alone 0.017 (0.013 to 0.021).
- With one seat of `rule-v0` the output saves 0.063 (0.052 to 0.074), 900 positions. With three it saves nothing: −0.016 (−0.033 to 0.003), 1,000 positions.
- Worth of draws weighted by the output, per card in defence: +0.14 points (0.06 to 0.22) if the seats play like the network; on the true deals not shown, +0.03 (−0.25 to 0.26).

**Broken:** Two runs were stopped before their planned size, because another program took the processor. The sizes in the note are the true ones.

**Next:** The user answers Batch 85.

## 2026-12-21 — spec 028: the other three lessons; the match of spec 043 (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log rows 12n and 12m)

**Done:** The lessons Pagat ultimo, Klicana barva and Klop, with drafted texts (D349). All six lessons are in the app. The tool now lets the agent itself play out the draws of the pagat topic.

**Measurements:**

- Candidates: 32 for the pagat (800 deals), 18 for the called suit (400 deals), 71 for klop (2,000 deals), seed 28001. All three networks play the taught move at all 23 moves of the six lessons.
- The match (D348): `s043-r2` against `tarok-c5`, 20,000 deals with 8 seatings, seed 4343201: h +0.0111 (+0.0084 to +0.0139), so +0.56 points per deal (0.42 to 0.69). Criterion 4 of spec 043 is met. Criterion 6 stays missed.

**Broken:** CI of the first half of spec 028 was red: the lesson tool was missing from a test's list of tools that may see the whole game. Only the lesson tests had been run before that push. Fixed; the whole bots suite passes with and without the arena.

**Next:** The user corrects `docs/lessons/028-texts.md`. The release checks of `s043-r2` (criterion 8), then the user decides on the release. Then spec 027.

## 2026-12-21 — spec 028: three lessons and the rule cards (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12n)

**Done:** The search tool for lessons and its check. The first three lessons (D321): Štetje tarokov, Kje je kralj?, Varovanje monda. The lesson mode of the app. The eleven rule cards with their list and their popover at the table. All texts in one file for the user's corrections: `docs/lessons/028-texts.md`.

**Measurements:** 400 deals (seed 28001) give 65, 30 and 79 candidates for the three topics; 10 were asked. `tarok-c5`, `tarok-c1` and `tarok-c3` play the taught move at all 11 moves. A separate review found eleven points, all fixed; one was older: at "počasi" the finished trick faded before the tap.

**Broken:** With a rule card open at 360 × 800, the lower part of the hand is below the fold.

**Next:** The user corrects the texts (criterion 13). Then the lessons Pagat ultimo, Klicana barva and Klop.

## 2026-12-20 — spec 043: 128 draws and the run on the bids (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12m)

**The plan of the run, written before it** (D269; [spec 043](specs/043-bids-from-whole-deals.md), "How it is built"):

- Config: `src/train/configs/bid-learn/s043.toml`. Base: `tarok-c5`. Only the 13 bid rows learn (D346).
- Labels: 100,000 decisions, base seed 4343001; 20,000 held back, base seed 4343002. Made with 32 draws.
- Hypothesis: the network bids less with weak hands and gains about 0.3 points per deal and seat over `tarok-c5`.
- Checks: the cross-validation shows a gain above 0 with the whole interval; criteria 3 and 5 on the held-back decisions, read once; at most 0.5% of the new choices are options that were not played; at most 1% of the sure bids change; then the matches of criteria 4 and 6.
- If a check fails, `tarok-c5` stays.

**Result** (table in [spec 043](specs/043-bids-from-whole-deals.md), "Results"):

- Labels done: 100,327 training decisions, 20,070 held back. The fit took 21 minutes.
- Criteria 3 and 5 are met: +0.97 per held-back decision (0.57 to 1.38). Passing rises from 44% to 54% of the decisions.
- Criterion 6 is missed. In 20,000 whole auctions ena with at most 3 taroks falls from 623 to 575; at most 311 was needed. The new network moves Solo tri to Ena more than it moves Ena to a pass.
- So `tarok-c5` stays (D344). Criterion 4 was not played.
- The label job ended with exit code 1 from a wrong `tail` call in my own wrapper command; the label program itself finished.

**Next:** Batch 77 (answered the same day, see the rounds below).

**128 draws (D343), measured with `tarok-c5`:**

- Težko against `rule-v0`, 10,000 deals, seed 40100: +8.60 points per deal (h +0.1720, +0.1669 to +0.1772). With 32 draws it was +8.45. Summary in `src/bots/results/s043-search-vs-rule-v0-40100.json`.
- The coach's limits, 600 deals with the search, seed 89001, 20,593 decisions. Cost on fresh draws of a card the search finds surely worse: by 3 to 6 points +3.58 (2.62 to 4.54); 6 to 9 +4.62 (2.66 to 6.59); 9 to 13 +6.23 (3.34 to 9.12); 13 to 22 +13.06 (7.56 to 18.55). The limits 13, 9 and 6 hold; 6 stays (D345).
- Speed on an idle processor (`time-play.mjs`, 100 deals, 868 cards): median 16.8 ms, p95 37.4 ms, most 50.1 ms. Four times p95 is 150 ms; the limit is 300 ms.
- `models/tarok-c5/strength.json` now holds the numbers with 128 draws.

**Rounds of Batch 77** (D347), plan written before them:

- Configs `src/train/configs/bid-learn/s043-r1.toml` to `s043-r3.toml`. Round k starts from the network of the round before; round 1 from `runs/s043`.
- Labels with that network in all four seats: 100,000 decisions (seed 43430k1) and 20,000 held back (43430k2). Each row weighs as many decisions as its deal had open.
- Hypothesis: with the auctions of the new network in the labels and the bias removed, the weak enas fall by at least a quarter per round.
- Checks per round: the cross-validation gate, criteria 3 and 5 and the two limits, then a count of 20,000 new deals (43431k1) for `tarok-c5`, the network before and the new one.
- Stop: criterion 6 met, a check missed, or no fewer weak enas than the round before. Criterion 4 is played only if criterion 6 is met.

**Result of the rounds** (2026-12-20 22:11 to 2026-12-21 09:15; tables in [spec 043](specs/043-bids-from-whole-deals.md), "Results of the three rounds"):

- Weak enas in 20,000 new deals: round 1 498, round 2 410, round 3 373, against 605 to 621 with `tarok-c5`. At most half was needed, so criterion 6 is missed.
- Rounds 1 and 2 met criteria 3 and 5. Round 3 missed criterion 3 (+0.26, −0.08 to 0.59), and the rounds stopped there.
- The hypothesis failed: 12%, 15% and 19% fewer per round, not a quarter.
- `tarok-c5` stays. Criterion 4 was not played in the rounds.

**The match of round 2** (Batch 78, D348), plan written before it:

- `s043-r2` against `tarok-c5`, both with the search at 128 draws, 20,000 deals with 8 seatings, seed 4343201 (not used before). Played once; it is not made longer after the result is seen.
- Met: h above 0 with the whole 95% interval. Then the release checks of criterion 8 follow. Else `tarok-c5` stays.

## 2026-12-20 — `tarok-c5` in the app, the limits of the search, the worth of the bids (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12m)

**Done:**
- Batch 74 answered, both as recommended (D341, D342).
- `tarok-c5` released and in the app: the network `one` of spec 042. All checks of D341 are done.
- The search on draws that fit the bids: built as a prototype and measured. No gain is shown, so it does not go into the product.
- What limits the search in defence, and what the bids are worth: both measured. Spec 043, the bids learn from whole deals, is a draft.
- A separate review found 14 points, none in a number or in the weights. Fixed: false statements about the king call and the f32 file in `MODEL.md`, claims that were too strong, and the design of spec 043.
**Measurements** (tables in spec 042):
- Against `tarok-c4` without the search: +0.33 to +0.70 points per deal under six other rule sets, each with its whole interval above 0.
- The steps against `rule-v0`: Težko +8.45, Srednje +5.86, Lažje +3.51 points per deal (`tarok-c4`: +8.27, +5.73, +4.37).
- Speed: 4 × p95 is 95 ms with 32 draws, 148 ms with 64 and 252 ms with 128 (limit 300 ms).
- Defence with the search against no search: −6.33 with 32 draws, −7.05 with 128, −11.58 with the true deal.
- 128 draws against 32, second measurement on 20,000 new deals: 0.72 points better in defence (0.08 to 1.37) and 0.87 for the declarer (0.26 to 1.47).
- Bids, 32,000 deals: passing in place of the winning bid costs 4.3 points on average. With at most 3 taroks it would gain 8.6 (4.6 to 12.6).
**Broken:**
- The king call was neither trained nor held: the same king as `tarok-c4` in 90.5% of the calls. No difference in value is shown.
- "Lažje" is 0.9 points weaker than before. The order of the steps holds.
- One app test looked for the word "izgub" and met the score part "izgubljeni mond". The test is narrowed.
- The timed restore test missed its 2 s by 0.14 s while the processor was busy. Alone it passes.
- Browser tests: 113 passed, 2 skipped, 1 failed. A WebKit test in `explain.spec.ts` ran past its 60 s in the last trick, while the 128-draw measurement used 7 threads. Alone it passed 4 of 4 times in 41 to 44 s, so it has little room on a busy machine.
**Next:** Batch 75.

## 2026-12-19 — spec 042: the three runs and the choice (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12m)

**Done:**
- The three runs of D339, 11,250 steps each: `one`, `defence-head`, `two-networks`. No check stopped a run.
- Criteria 5 to 11 measured. **One network is chosen** (criterion 8): neither a separate output nor a separate network defends better with its whole interval.
- Batch 74 written: the new network in the app, and the search as the next step.
- The graphics-card test of spec 008 that was left over on 18 December passes.
**Measurements** (tables in spec 042):
- Defence without the search, the declarer's mean entry against `tarok-c4`'s 25.87: `one` 25.18, `defence-head` 24.99, `two-networks` 24.77. Against `one`: −0.19 (−0.60 to +0.22) and −0.41 (−0.98 to +0.16).
- With the search, `one` against `tarok-c4`: defence −0.63 (−1.42 to +0.16), klop +1.28 (+0.83 to +1.73). Over all seats +0.0064 (+0.0024 to +0.0105), about 0.3 points per deal.
- In defence the search itself lowers the declarer's entry by about 5 points.
- The runs took 12.6, 5.9 and 5.8 hours in place of 1.6, 1.7 and at most 4.0.
**Broken:**
- The hypothesis failed: 17.6% of the spots against the points rule in place of under 10%, 0.69 points in defence in place of 2.
- The graphics card was slow for long stretches. Likely cause, not proven: its 6 GB were full. Windows' `dwm.exe` held 3.9 GB, and Blender was open for a part of the time.
- Open before a release: the king call on more than two hands, the cards under other rules, and the speed in the browser module.
**Next:** Batch 74, then the plan of the final fine-tune (its own yes).

## 2026-12-18 — spec 042: the labels and the training code (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12m)

**Done:**
- Batch 72 answered, all as recommended (D333 to D337). Spec 042 is approved.
- Batch 73 and P7 answered, all as recommended (D338 to D340). Klop and berač are in the labels, the runs are approved, and a stored rule set of the user's own takes the new pagat rule.
- Built, with tests: the label program (`search_labels`), the replay of a deal's inputs for Python (`tarok_env.Observer`), the training code and the configs of the three variants, the table of one side's cards with klop and berač set (`side_table`).
- A separate review found seven points and no fault in the labels already written. The points are in spec 042. Six are fixed; the king call is checked after the runs. A second review looked at the fixes; its points are fixed too.
**Measurements:**
- Labels: about 34 rows per deal, 25% of the cards the network's own draw, 32 draws in every row looked at. 1,000 deals take 31 s on 12 threads, and about 70 s at low priority beside other work.
- Klop and berač, 3,000 deals each: in klop `tarok-c4` plays worse than random cards (−12.46 against −8.86 points per deal); with the search −7.56, `rule-v0` −6.88. Against berač the defenders win 2.8% of the deals with `tarok-c4`, 3.0% with the search and 7.0% with `rule-v0`.
- t = 2 is the best of 2, 5 and 10 after 1,000 steps: the search's mean of the network's card rises by 0.129, 0.073 and 0.044 points over `tarok-c4`.
- The trial of 50 steps per variant (D335): 0.52, 0.54 and 1.28 s per step, at most 2.7 GB. Two networks needed 5.1 GB at first; they now go backward one after the other, with the same gradients.
- `tarok-c4` in Python gives the probabilities of the engine's network within 0.002 on the 1,110 rows of 32 deals.
**Broken:**
- One Python test was not run here: `test_c16_with_the_controller...` of spec 008 trains on the graphics card, which Blender was using. This session did not change the code it tests.
- A test found that the copies which should learn were frozen. Fixed before any run.
**Next:** the three runs (D339), and then criteria 5 to 8.

## 2026-12-16 — the agent's weak cards, Svetovalec, spec 039 part 5 (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12l)

**Done:**
- Batch 68 answered, all as recommended (D310 to D313).
- Built: the anchored loss, the margin on the hand score, the floor, the new logs, the stop rule for a lost bid, and the replay test (`tarok_train.replay`). The config of run 3, `rare-berac-3.toml`. The tests were written first. A separate review found no fault in the loss; its six points on the test and the checks are fixed.
- **The user reported weak, random-looking cards, mainly in defence.** The cause was looked for: the app plays the network's own choice, and the network itself gives its cards away at random in some spots. A fix without training is prototyped and measured: the network proposes, redrawn hands decide. Spec 040 is a draft, Batch 70 asks.
- Spec 029, Svetovalec: the app part is built and merged. Two separate reviews, 26 points, all fixed but one question for the user (Batch 69 B).
- D318: no number of points in card play.
- Batches 70 and 71 answered, all as recommended (D324 to D331). Spec 041 built: pagat ultimo is written by its player only, engine 0.7.0, switch S41. Spec 040 built: the search decides the cards of the level "Agent", "Namig", the coach, the adviser and the review. Part 2 of it: the networks read the called suit as pik (D332), so the king of spades is no longer preferred.
- The user reported poor bidding: at least one agent wants to play ena in every deal. Measured (spec 042). Ena pays today, because the defenders are weak; with 3 or 4 taroks it may not. Spec 042 is drafted: the network learns from the search, the test of one network or several, then the bidding. Batch 72 asks.
- A separate review over specs 040 and 041: 8 points. Fixed: the king call still depended on the names of the other suits; the light warm step; the mark of the agent's card among the rare ones; tests that claimed too much. Written down for the user: P7.
- `tarok_train.export --measured`: a release can name the rule values that passed spec 036, criterion 31.
**Measurements:**
- At run 2's checkpoint 200, where the replay test starts, the mean log-probability of berač on the picked hands is about −30.
- On the mock a planted bid that always wins passes 1% between updates 40 and 50 with the anchored loss, and in under 20 with the clipped one. A bid that always loses stays at about 1 to 2% with the floor.
- The replay test: the old loss moved berač by −0.84 nats per update on average (standard error 0.32, 40 updates), with 2 falls of more than 5 nats. At least 3 were required, so the test stopped and the new loss was not tried. No training run started. Review in spec 039.
- `tarok-c4` passed the golden check and the play check (h +0.0041, −0.0015 to +0.0097; 10,000 deals) and is released in `models/`.
- The app against the network: 1,374 of 1,374 bot decisions in 30 coached deals are the most likely action of `tarok-c1`.
- Where a teammate already wins the trick and only the points are left to choose, `tarok-c1` gives less than it could in 58.8% of spots; a random card does so in 56.1% (3,000 deals).
- The fix on 3,000 fresh deals, one seat with it and three without: `tarok-c1` +2.05 points per deal (+1.65 to +2.46), `tarok-c4` +1.92 (+1.53 to +2.32). More in spec 040.
- Defence against the declarer's side, 3,000 deals with the same contracts: `tarok-c1` beats `rule-v0` by 13 to 25 points per deal on the declarer's side and by only 5 to 7 in defence. `tarok-c4` defends 4 to 5 points better than `tarok-c1`, and with the search 8 to 12 better.
- The search on 7,000 fresh deals (seed 88001), `tarok-c4`: +1.85 points per deal (+1.54 to +2.16), above 0 in every role; as a declarer's opponent +1.70 and +0.59.
- The 20 test hands with the search and home suits: `tarok-c1` 14, `tarok-c4` 16.
- One decision in the module under Node: median 20.5 ms, p95 29.0 ms.
- `tarok-c4`'s bidding: a seat bids ena or more in every deal; 75.7% ena, 24.4% solo tri.
- `tarok-c4` is the app's agent in place of `tarok-c1` (D325). Against `rule-v0`, 10,000 deals, seed 40100, engine 0.7.0: Težko +8.3 points per deal (+8.0 to +8.5), Srednje +5.7 (+5.5 to +6.0), Lažje +4.4 (+4.1 to +4.6). `tarok-c1` had +5.3, +4.2 and +2.4 on engine 0.5 with the old pagat rule and without the search. Signals and the coach's table are measured again.
- The king call, `tarok-c4`, 4,000 deals: pik in 32.1% of 3,046 calls, before the fix 92.7%. No difference in strength shown.
- Tests: engine 441, bots 212, engine-wasm 86, Vitest 464, Python 689 collected (one held a fixed count and is corrected, one compares clocks and passes only on a quiet machine), tools 130, all pass; the 7 Python tests marked slow were not run. Playwright, the whole run before the last corrections: 110 pass; 4 failed on two sessions whose stored entries were from before S41; written again, they pass in both browsers. With `tarok-c4` the 50 browser tests that depend on the network pass. A separate review of the change of network found no blocker; its corrections are in.
**Broken:** the first push of the day had a red `bots` run: the source scan of spec 011 did not know the new module `stand_in.rs`. Only the new module's tests had been run before it, not the whole crate. The module builds its own deal and plays no seat, so it is excepted like `redraw.rs` and held to the same ban on the full view. Also, `test_c14_four_seatings_give_the_file_of_the_code_before_this_spec` (spec 012, marked `machine`, not in CI) fails: its stored file names engine 0.4.0. Every other value in it matches.
**Next:** Batch 72 (spec 042), then Batch 69. Spec 028. The timed test of Svetovalec with real cards.

## 2026-12-15, evening — two berač runs, the coach and the grades (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12k)

**Done:**
- Batches 65 and 66 answered (D303 to D308). Two training runs approved (D309).
- Spec 039 parts 1 and 2: the hand score, `new_action_value` for any bid, and guided bids in the trainer.
- Run log, run 1: `rare-berac-transformer-20261215-2045-transformer`, config `rare-berac.toml`, from `toggles-check`'s checkpoint 1,000, commit `b7a9e46`. Hypothesis: criterion 9 of spec 039. **Stopped at update 300** by criterion 10. Review: the check read a number with a standard error of about 23 points. The warm-up had worked: the advantage at the guided bid went from −27 to +35 points.
- Fixed: the log and the checks read the advantage and the bid's own probability. New tool `tarok_train.guided_advantage`.
- Run log, run 2: `rare-berac-2-20261215-2154-transformer`, config `rare-berac-2.toml`, from run 1's checkpoint 300, commit `68e3426`. Hypothesis: criterion 18. **Stopped at update 300** by criterion 17. The bid rose from 4e-7 to 60% in 59 updates, then fell in several steps to about 1e-39.
- Likely cause, found by a separate review and supported by a measurement on gradients: the clipped loss takes a rising rare bid down and never repairs a fall. A replacement is drafted (spec 039, part 5; Batch 68).
- Spec 026 built: coached play, the grades in the review, the hub "Učenje" and the list "Pregledi". A separate review found six faults and the browser test one more; all fixed.
- Drafts of specs 028 (lessons and rule cards) and 029 (the adviser), both corrected after a separate review; Batch 67.
**Measurements:**
- The coach in card play, 1,600 decisions of `tarok-c1`: a common move with a gap of 9 or more costs 4.3 points on average (1.5 to 7.4). The app shows about 11.
- Run 2's checkpoint 300 against the base, 10,000 deals × 8 seatings: +0.02 points per deal (−0.23 to +0.28). Against `rule-v0`: +6.61 (+6.33 to +6.90), the base +5.68 on the same deals.
- Berač by hand score (run 1's checkpoint 300): 58% won from 1 above the threshold, 48% from 0 to 1, 27% more than 2 below.
- Tests: the app 410 unit and 110 browser tests; `test_spec039.py` 34.
**Broken:** the network bids no berač. One CI run failed on a race in a browser test (it read the grades too early); the test is fixed.
**Next:** Batch 68, then Batch 67. The phone checks of specs 025 and 026.

## 2026-12-15 — spec 037 part 2, spec 025, the evaluation of spec 036's check run (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12j)

**Done:**
- 14 Dec: spec 037 part 1, odprti berač and barvni valat in the engine, the bots, E8, the binding and the trainer. Batches 63 and 64 answered (D300 to D302).
- Spec 037 part 2: the two contracts in the app, and on in the presets pagat.com, Majority and Tarok.net. Part 4 (the check run) is prepared and **not run**: the network plays ena and solo tri only, so in 1,000 updates it would try the new contracts under 0.1 times.
- A tool for the evidence, `src/bots/src/bin/contract_prize.rs`, and the draft of spec 039, rare contracts. Batch 65 asks for both.
- Spec 025: the explanation panel with "Namig" and "Zakaj?" (Results in the spec). Separate Opus review passes over 037 with 039, over 025's panel and over the app fixes.
- Two app bugs found through red CI runs and fixed. (1) On a first visit in Chromium the agent sometimes did not load: two downloads of the weights at once. The service worker now starts after the agent. (2) The bots played on at a table that was left right after "Začni" or a move. The first fix of (2) could leave them silent; the review and CI caught it, the second one holds. Notes in specs 019 and 022.
- Spec 026, the coach and the grades, drafted; one review of the draft and one of the corrected draft; Batch 66.
- A flaky test explained and fixed: "Nadaljuj" in `net-store.test.ts`. The test's engine ran inside Vue's reactive proxy, so the garbage collector freed a session twice. 0 of 12 runs fail now.
- The evaluation of the check run `toggles-check` (D299), taken over from a session that had stopped. Results in spec 036.
**Measurements:**
- Contract prize (base `tarok-c3`): under the Default, berač is the better bid on 1.06% of first bids, by 22.7 points (+19.3 to +26.0). With the switch on, odprti berač loses 14.6 points (−19.2 to −10.0).
- G13: 500 decisions, 10,450 clauses, 0 without their signal.
- A hint, times 4, p95: 18 ms; one hint alone late in a deal 19 ms. Without the new warm step that one took 892 ms.
- First visits in Chromium on a busy PC: the agent failed to load in 13 of 100; after the fix in 0 of 100.
- The coach, on spec 024's record of `tarok-c1`: a move with a policy under 1% costs 17 to 331 points before the first card. In card play 54 pairs show +1 (−6 to +8).
- `toggles-check` (spec 036): +1.05 points per deal against `tarok-c3` under the Default, +0.58 to +0.85 under the other presets, +5.42 to +6.06 against `rule-v0`. The probe: S26 moves 3.2% of bidding positions, S31 0.45%, S32 0.50%, so criterion 30 is missed in its third part. Review in the spec.
**Broken:** the pytest tests marked `slow` and `machine` were not run on the merged branch. If the weights' download hangs without an error, that visit gets no service worker (spec 022).
**Next:** Batch 65 (spec 039, spec 037's check run, two sentences of the panel) and Batch 66 (spec 026). The phone check of the panel. Then the batch on the final agent (D267).

## 2026-12-12 — spec 038 part 1: what team-play errors cost (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12j)

**Done:** Batch 51 answered (D274 to D278); spec 038 approved. Part 1 built: `src/bots/src/team_cost.rs`, `src/bots/src/bin/team_cost.rs`, 11 tests written from criterion 3 first; planted faults caught (a pick on all draws; a redraw per card). Two Opus review passes (the spec, the code). The lead potential for part 2 is written and tested in `src/engine/src/encode/potential.rs`, not committed yet.
**Measurements:**
- Timing sample: 50 spots with 32 draws in 116 s.
- Full run (seed 38100, f32 export of `tarok-c2`, 400 spots per E7 row, 32 draws): 2,000 spots in 4,542 s. Cost of team-play errors: +0.53 points per seat-deal in E1's unit (+0.29 to +0.76); +0.41 of it where the partner is known. The cost is in which card the seat gives when the trick's winner is fixed; taking a teammate's trick costs nothing measurable. `rule-v0`'s card is level with the played card; the highest card is worse only where the partner is hidden. On the real cards the played card beats `rule-v0`'s card by 0.91 points per spot (0.15 to 1.66). Details in spec 038's Results.
**Broken:** nothing known. The true-deal check says the redraw may misjudge the model's card; written in the Results.
**Next:** Batch 52 (the gate, the success criteria, the run). Then part 2 and the run if the user says so.
- Batch 52 answered (D279 to D281): the gate is met; success judged on E7's two partner-known rows; yes for the run after part 2's checks. D282: the goal is the best tarok model possible, no shortcuts; app work goes on in parallel sessions (sprint-1 file, specs 025, 036 and 037 drafted, spec 033's rest in a worktree).
- Part 2 built: the potential in the engine and the binding, the shaping in `ppo.prepare`, `shaping_weight` in every config, the run config `team-shaping-c2.toml`. 7 Rust and 20 Python tests, six planted faults caught. An Opus review found 8 points; 7 fixed, 1 is Batch 53.
- Tests: engine all pass, clippy 0 warnings; Python 518 pass, 1 fails: `test_spec012` c14 (marked machine, failing since engine 0.5.0, not run in CI).
- Smoke run (20 updates, GPU, 145 s): `shaping/sum_abs_max` 1.1e-16, deal sums 7.2e-7, push 0.019 of a mean |S| of 0.048. Details in spec 038's Results.
- Batches 53 to 56 answered (D283 to D287): the advantage gains S + Φ; specs 025, 036 and 037 approved; order 036, 037 part 1, 025, 026 (D286); the sprint-1 file leaves out spec 038 (D287).
- S + Φ built and tested (19 tests in `test_spec038.py`; with specs 007 and 016, 129 pass). Second smoke run passes (details in spec 038's Results).
- Run log, `team-shaping-c2` (D281, D283): started 2026-12-12 13:39 on the GPU, from `tarok-c2`'s checkpoint (`finetune-c1-early-transformer-20261208-234949/checkpoint-001000.pt`), config `src/train/configs/team-shaping-c2.toml`, commit 4959492, run folder `src/train/runs/team-shaping-c2-transformer-20261212-133909`, log `src/train/runs/team-shaping-c2.log`. Hypothesis (criterion 12): the push raises the smearing share in E7's two partner-known rows by 10 points without a loss in strength (D280). Early checks (criterion 13) at update 100 and each checkpoint, against `tarok-c2`'s last 100 updates (entropy per phase within half and twice; `loss/critic` under 1.5 × 0.1006).
- Update 100: all early checks pass. `shaping/sum_abs_max` 1.1e-16; deal sums 7.2e-7; push 0.018 to 0.020; entropy per phase 0.86 to 1.15 times `tarok-c2`'s level; `loss/critic` 0.096 (limit 0.151); the difference part's critic loss 0.0099 to 0.0052. About 7.3 s per update.
- Checkpoint 500: all early checks pass (entropy per phase 0.79 to 1.22 times `tarok-c2`'s level; `loss/critic` 0.088; deal sums 3.8e-6; push 0.017 to 0.018). E7 on the f16 export (seed 33801, 2,000 deals with a partner, 75 s), share of spots where the seat gives a winning teammate its highest-point card, `tarok-c2` → checkpoint 500, difference with a 95% interval:
  - with a partner, declarer's side, partner known: 31.0% → 32.9%, +1.9 (−0.4 to +4.3);
  - with a partner, the seats not called, partner known: 27.1% → 33.8%, +6.6 (+4.0 to +9.2);
  - partner hidden: declarer's side +1.0 (−1.3 to +3.4); the seats not called +3.0 (−0.2 to +6.2);
  - defenders of a declarer alone: 34.4% → 45.2%, +10.8 (+9.2 to +12.4).
  The same deals played out by `rule-v0`: card points of the model's side +0.84 (`tarok-c2` +0.56) with a partner, +1.59 (`tarok-c2` +1.97) with a declarer alone. Not a stop rule (criterion 14). Results in `src/bots/results/eval/team-shaping-c2-500/team-play.json`.
- Run finished: 1,000 updates, 35,478,766 decisions in 7,715 s (2 h 9 min), exit 0. Checkpoint 1,000: all early checks pass (entropy per phase 0.79 to 1.15 times `tarok-c2`'s level; `loss/critic` 0.107, limit 0.151; push 0.017 to 0.020).
- E7 at checkpoint 1,000 (f16 export, seed 33801), `tarok-c2` → 1,000, difference with a 95% interval:
  - with a partner, declarer's side, partner known: 31.0% → 35.1%, +4.1 (+1.7 to +6.5);
  - with a partner, the seats not called, partner known: 27.1% → 34.9%, +7.8 (+5.1 to +10.5);
  - partner hidden: declarer's side −0.5 (−2.8 to +1.8); the seats not called +7.4 (+4.3 to +10.5);
  - defenders of a declarer alone: 34.4% → 44.5%, +10.1 (+8.5 to +11.8).
  Both partner-known rows rise, but neither by the 10 points of D280. Card points against `rule-v0`'s play-out: +0.53 with a partner (`tarok-c2` +0.56), +1.54 with a declarer alone (`tarok-c2` +1.97).
- Evaluation (criterion 15), f32 export, results in `src/bots/results/eval/team-shaping-c2/`:
  - E1 points per seat-deal: against `rule-v0` +5.80 (+5.51 to +6.09; `tarok-c2` +4.47); against `tarok-c1` +1.46 (`tarok-c2` +0.92); against `tarok-c2` +0.75 (+0.50 to +1.00). Run times 9 to 31 min per opponent.
  - E8 against `tarok-c2`: the gain sits in solo tri (+5.78 where the new model declared it) and in seats that do not declare (+1.03).
  - E7 (f32) as at checkpoint 1,000: +4.1 and +7.8 in the partner-known rows. Takes from a teammate: +10.9 points where the seats not called know the partner, +9.5 for the defenders of a declarer alone.
  - Part 1 on the new model (6,425 s): +0.39 per seat-deal (+0.29 to +0.50), `tarok-c2` +0.53. The take-or-keep spots now cost a little (0.86 and 0.51 per spot in those two rows).
- Success (criterion 16, D280): missed on smearing; both strength conditions met. Review (D269) in spec 038's Results: no bug found; the smearing target may ask for play that costs points; the takes are likely the shaping's (the potential pays the same for overtaking a teammate with a point card); the strength gain is confounded with 1,000 more updates.
- Merged `claude/spec-033-rest-0d799b` into `main` (D288 E; commit bdfcaf8) and rebuilt `tarok_env`. Tests after the merge: bots 30 suites, tools 126, app 207 (2 skipped), spec 038 and 016 tests 77, check_skeleton 10/10. Commit b7d1f45 has a wrong `Spec:` trailer: `docs/specs/021-report-data.md`, the real file is `021-report-skeleton.md`. It is pushed and stays as it is.
- Batch 58 answered (D289 to D291), all as recommended: a control run with w = 0; the release as `tarok-c3`; team-play runs judged by strength and part 1's cost.
- E2 for `tarok-c1` (D288 D; seed 33201, 500 positions per kind, 16 redraws, 6,519 s): card plays cross-fitted +0.85 (+0.40 to +1.31); king calls +0.35 (`tarok-c2` −2.24). Table in spec 033's Results; `docs/eval/tarok-c1.md` regenerated.
- `tarok-c3` released in `models/tarok-c3/` (D290): f16, golden check passed (release limits; same most likely action in 99.99% of 10,003 states), play check h +0.0012 (−0.0036 to +0.0059). The file is byte for byte the f16 export E7 ran on.
- Run log, `team-control-c2` (D289): started 2026-12-12 20:45 on the GPU, from `tarok-c2`'s checkpoint. Config `src/train/configs/team-control-c2.toml` (seed 38, `shaping_weight = 0.0`). Run folder `src/train/runs/team-control-c2-transformer-20261212-204510`; log `src/train/runs/team-control-c2.log`. Plan and readings in spec 038 part 4, written during the first 100 updates.
- Update 100: shaping monitors all 0; `loss/critic` mean 0.098, `loss/critic_difference` 0.006; no NaN. About 7.2 s per update. Update 643: criterion 13's checks pass (entropy per phase 0.87 to 1.22 times `tarok-c2`'s level; `loss/critic` 0.98 to 1.06 times).
- Control run finished 2026-12-12 22:52: 1,000 updates, 35,435,115 decisions in 7,621 s, exit 0. Final criterion 13 checks pass: entropy per phase 0.90 to 1.06 times `tarok-c2`'s level; `loss/critic` 1.08 times; shaping monitors 0; no NaN.
- 13 Dec: control evaluation (f32 export, results in `src/bots/results/eval/team-control-c2/`): E1 against `tarok-c2` +0.78 (+0.52 to +1.05), against `rule-v0` +5.82 (+5.52 to +6.12), against `tarok-c1` +1.20 (+0.93 to +1.46). `tarok-c3` against the control (seed 38901): −0.07 points per seat-deal (−0.33 to +0.19), no difference shown. E7: in two rows `tarok-c3` takes more from a teammate than both the control and `tarok-c2`, and in two it smears more than both. In a third row (declarer's side, partner hidden) the control fell below both. The control's smearing in the seats not called rose about as much as `tarok-c3`'s (no difference shown).
- Reading (spec 038 part 4): no strength from the shaping shown; the strength gain is consistent with the extra 1,000 updates. The extra takes are consistent with the shaping; by D291 the next variant is a potential that does not pay for overtaking a teammate. Tables in spec 038's part 4 results.
- Part 1's cost on the control (seed 38100, 2,000 spots in 4,158 s): +0.39 per seat-deal (+0.24 to +0.55); `tarok-c3` +0.39 on its own yardstick; no difference shown. No difference shown at the take-or-keep spots either; the intervals are wide. On D291's yardstick the shaping showed no gain. Review (D269) in spec 038's part 4 results.
- Two separate Opus review passes over the part 4 write-up and Batch 59: numbers all correct. 13 and 14 points on the reading, dates, units, the batch's options and sentence length, all fixed.
- Batch 59 written (the team-play line, the start of spec 036's check run, the control's weights).
- Batch 59 answered ("Sprejmem"): D292 to D294. Team play is paused, not closed; spec 036's check run starts from `tarok-c3`; the control's weights stay in `src/train/runs/team-control-c2-transformer-20261212-204510/` only.
- CI for `8190979`: the app job failed on one test (`net.spec.ts`, the throttled real-time test timed out waiting for the level picker). The commit touched no app file. The failed job was run again.
- Spec 036 part 1 built (the T0 toggles in the engine, CPU only). `Rules` holds the twelve toggles and the switch, with four presets and a text form. Play: S14, S18, S40. Scoring: S15, S22, S25, S26, S28, S29, S31, S32, S33. G1 and G2 written from the rules. The second scorer and the spec 038 potential follow the rules. Records are version 2. The engine is 0.6.0.
- Tests: 52 new engine tests in seven files; 20 rule sets × 2,000 deals for the properties, 6,000 deals per rule set for the second scorer. The Default is unchanged: the golden record differs only in its header, and the arena files rerun on 0.6.0 equal the 0.5.1 ones deal by deal. Planted-error run: 14 wrong rules, 14 caught. An Opus review pass found no engine bug and 8 points on tests and docs; all fixed (details in spec 036's Results).
- Batch 60 answered ("Sprejmem (a)"): D295. The replayed seeded deals are accepted; criterion 3 is amended for the scoring values.

- Spec 036 part 2 built (environment, binding, trainer; CPU only, no run). The environment draws each run's rules by a plan (`RulesPlan`); the state holds the plan. The binding takes the plan and rules for `play_deal`, `record_json` and `replay_record`. The trainer has a `[rules]` table (every config: the Default), logs the rules of its seat-deals, and writes `trained_rules` and `measured_rules` into checkpoints and weight files. `tarok_train/rule_inputs.py` copies the Default's rule columns for a fine-tune.
- Tests: 10 new engine tests (`rules_plan.rs`), 1 in `toggles_encoding.rs`, 35 in `test_spec036.py`. An Opus review pass found no defect in the code; it found two test gaps, a float comparison, a test that compared the new code with itself, and a slower state write. All fixed. Details in spec 036's Results.

- Sprint-1 file Draft 3 for the checkpoint (`docs/sprint-1.md`): a status table, section 12 (12 and 13 Dec) and the live demo on a laptop. Batch 61 answered ("Accept (a), (a)"): D296 (the demo on a laptop, amends D190), D297 (section 12 stays, amends D287).

- Spec 036 part 3 built (bots, arena, evaluation; CPU only, no run). The bots play legally under every rule set and read who takes a trick from the rules in force (S40, barvni valat). A network reads the rule inputs it was trained on and the Default's for the rest; it takes slots 10 and 89 only if trained with the switch. `arena`, `contract_table`, `team_play` and `tools/eval_ladder.py` take `--rules` and name the rules in their output. New program `rule_probe`.
- Tests: 23 in `src/bots/tests/rules.rs`, 3 in `tools/tests/test_eval_ladder.py`. Planted-fault run: 9 faults; the first run caught 7, two tests were added, then all 9. One Opus review pass: no blocking bug; 2 gaps (barvni valat in rule-v0 and team play; the long net-bot run) and 6 small points, fixed or noted in spec 036's Results.
- The probe on `tarok-c2` and `tarok-c1` (2,000 positions per phase): no rule input moves more than 0.9% of the choices in any phase. This is the floor for part 5's check run.

- Spec 036 part 4 built (WASM and the rules screen SC-07). The WASM session plays under the chosen rules and keeps them in its snapshot. SC-07 "Pravila igre" has the four presets, the seven groups, the T0 toggles, the later ones with "še ni na voljo", the S6/S7 row with "pride kmalu", the D98 note from the loaded model and each preset's warning. Home's "Pravila" link, the setup sheet's rules line and the table menu lead there. Screenshots in `docs/design/app-036/`.
- Tests: 10 in `engine-wasm/tests/rules.rs`, 19 in `tests/unit/rules.test.ts`, one Playwright test in Chromium and WebKit. One Opus review pass: no blocking bug; 2 test gaps and 5 small points, fixed or noted in spec 036's Results.
- Found, not caused here: `net-store.test.ts` "Nadaljuj on a net session …" fails about half the time when its file runs whole (5 of 10 at the last commit too).
- `src/app/node_modules` was emptied by mistake when a scratch git worktree with a link to it was removed; `npm ci` restored it.

- Spec 036 part 5 prepared, not run: config `toggles-check.toml`, the start checkpoint from `tarok-c3` (`runs/toggles-check-start/`, equal under every preset), the check tool `tarok_train/rules_check.py` (18 tests). One Opus review pass: the share checks at three standard errors would stop one healthy run in seven; Batch 62 asks the limit and the run.
- `tarok_env` rebuilt for part 3's bot code (the module was stale).

- Batch 62 answered ("Sprejmem, zaženi"): D298 (the share checks at four standard errors), D299 (the check run starts).
- Run log, `toggles-check` (D299): smoke run of 20 updates (`runs/smoke-toggles-check-transformer-20261214-142555`, 139 s): 42 of 42 checks pass, the checkpoint reads the rule inputs. Then the run: started 2026-12-14 14:33 on the GPU from `runs/toggles-check-start/checkpoint-001000-rules.pt`, config `src/train/configs/toggles-check.toml`, commit 824a117 plus the D298 change (b4a69f2), run folder `src/train/runs/toggles-check-transformer-20261214-143316`.
- Every checkpoint (100 to 1,000) passes every check of criterion 28 (43 to 52 checks). At 1,000: entropy per phase 0.83 to 1.08 times the base's; `loss/critic` 0.92 and `loss/critic_difference` 1.00 times the base's; the Default reward per window −0.002 to +0.001 (SE 0.001); every share within 1.6 standard errors; under each preset but the Default the outputs move (largest change 2.9 to 22.3).
- Run finished: 1,000 updates, 35,422,093 decisions in 6,937 s (1 h 56 min), exit 0, no illegal action.
- f32 export: golden check passed; the file holds `trained_rules` (all twelve toggles) and `measured_rules` (the Default).

## 2026-12-11 — E7 widened to every team (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12j)

**Done:** the user accepted spec 033's departures (D262) with a condition: team play is not only the declarer and partner. D263: E7 now measures the defenders of a declarer alone (solo, valat, berač, the king in the talon) and the two seats not called, in three groups. Tests first; two planted faults caught.
**Measurements:** smoke run only (seed 2): as defenders of a declarer alone, `tarok-c2` gives the highest-point card to the winning teammate in 31% of spots with a choice of value, `rule-v0` in 67%, random 37%.
**Broken:** nothing known.
- The check run (D249) stopped at update 2,540 of 3,000 at about 02:29; the cause was not seen. Checkpoint 2,500 evaluated: −5.8 points per deal against `tarok-c2`, −5.5 against `tarok-c1`, +1.4 against `rule-v0` (6 × 256: −4.8, −4.8, +2.0). It took up solo tri, and its own solo tri bids win it points; it loses where `tarok-c2` declares, most of the extra loss on `tarok-c2`'s ena. Size alone does not explain the loss. The review pass corrected a first reading ("it overbids solo tri"). Details in spec 034's Results.
- Batch 48 answered (D264, D265): no new training run; `tarok-c2` stays. The check run's checkpoints 1,500 and 2,000 lose to `tarok-c2` by 10.7 and 7.2 points per deal (2,500: 5.8); none is worth keeping.
- E3 for `tarok-c2` (10,000 deals, seed 33701): ena 64%, solo tri 36%, nothing else; kontra on the game in 14 of 100 deals.
- E7 for `tarok-c2` (2,000 deals with a partner, 3,574 with a declarer, seed 33801): it gives a winning teammate its highest-point card in 26% to 34% of the spots with a choice of value, slightly below random play (34% to 38%); `rule-v0` 37% to 66%.
- E1 for `tarok-c2` (seeds 33101 to 33104, 64 min): ahead of every opponent. +4.47 points per deal against `rule-v0` (+4.17 to +4.76), +0.92 against `tarok-c1` (+0.64 to +1.20). Both repeat spec 032 on new seeds.
- E8 against `rule-v0`, relative column: `tarok-c2` is ahead in every contract group but its own dve (340 seat-deals, −10.8 points). It is also ahead where it did not declare (+4.9).
- E1 for `tarok-c1` (63 min): it loses to `tarok-c2` by 0.52 points per deal (−0.79 to −0.25). It scores +4.94 against `rule-v0` on the same deals where `tarok-c2` scores +4.47.
- Batch 49 answered (D266 to D268): the work on the agent starts now beside spec 033; final agent frozen on 5 Jan.
- The user's rule for training runs recorded (D269). Batch 50 answered (D270 to D273): measure the cost of team-play errors first; then a fine-tune of `tarok-c2` with potential-based shaping, success fixed before the run.
- Spec 038 drafted (`docs/specs/038-team-play-shaping.md`): the cost measurement, the shaping code, the run with its hypothesis, early checks and readings. Its criteria and open points are Batch 51.
**Next:** Batch 51; then spec 038 part 1 on the CPU and part 2 in the code; the run near 13 to 14 Dec after an explicit yes. The playout bot and G6 on the CPU (D260).

## 2026-12-10 — spec 033, first parts built (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12i)

**Done:** Batch 47 recorded (D255 to D261). Spec 033 in the order of D260: the redraw of hidden cards (`src/bots/src/redraw.rs`), the strength ladder and paired comparison per contract (`tools/eval_ladder.py`), the contract and claim table (`src/bots/src/bin/contract_table.rs`) and the team-play measure (`src/bots/src/bin/team_play.rs`). Tests written from the criteria first; planted faults for each.
**Measurements:**
- Redraw: 9 tests pass in about 50 s; 29,512 whole-deal redraws with no failure, at most 15 tries.
- Python ladder tests 10 pass; E3 tests 4 pass (90 s); E7 tests 6 pass.
- Smoke runs only (not evaluation seeds): E3 300 deals in 7 s; E7 200 deals with a partner in 12 s.
**Broken:** nothing known. The full runs wait for the CPU: the check run of D249 is training (update 900 of 3,000 at 22:30; it ends near 04:30 on 11 Dec).
**Next:** the full E1, E3, E7 and E8 runs for `tarok-c2` and `tarok-c1` after the check run; then the playout bot and G6, E2, E4, E5, E6 (D260).

## 2026-12-10 — the 6 × 256 run and its evaluation (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12f)

**Done:** The 3,000-update run of `full-c-6x256.toml` (D230) finished: `src/train/runs/full-c-6x256-transformer-20261209-123637`. Exported in f32 and evaluated: matches against `tarok-c2`, `tarok-c1` and `rule-v0`, the king calls and the claims. Results in spec 034. Not released.
**Measurements:**
- Run log: started 2026-12-09 12:36; interrupted, resumed from checkpoint 1,200 at 16:47; paused by the user (the terminal closed, since Ctrl-C is ignored), resumed from checkpoint 2,100 on 2026-12-10 at 00:53. 3,000 updates, 34.2 million decisions, 0 illegal actions, peak GPU memory 3,419 MiB.
- Export: f32 golden check passed; f16 failed (0.00237 against 2e-3).
- Against `tarok-c2`: −4.8 points per deal (−5.2 to −4.4), seed 34400. Against `tarok-c1`: −4.8 (−5.2 to −4.4), seed 32400. Against `rule-v0`: +2.0 (+1.8 to +2.2), seed 32100. 10,000 deals × 8 seatings each.
- King calls even across the four suits (24.1% to 25.6%); 96.0% on the permuted deal.
**Broken:** the bidding. The net never bids solo tri; `tarok-c2` plays it in 21% of deals and wins 80%. The cause among the spec 034 changes is not known.
**Next:** the backlog plan in batches, with the bidding finding as an item. No training without an explicit yes (D208).

## 2026-12-10 — spec 035 built: the app's new look, template C3-B (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12e)

**Done:** The app moved from the craft look to template C3-B (D239, D240): navy, white and gold tokens, one font (Atkinson Hyperlegible), five type sizes, 48 px buttons with one primary per screen, a gold focus ring, no noise overlay. The cards were regenerated: white face, a navy band behind a tarok's index. The style checker now also checks family, size and weight. Tests were written first; three subagents restyled the components in parallel, one group of files each. One Opus review pass; its points fixed (spec 035 Results). It goes live when CI passes (D241).
**Measurements:**
- App unit tests 200 passed, 2 skipped; `check:style` OK; ESLint and `vue-tsc` clean; card tests 26 and `generate.py --check` OK.
- Playwright on the test build, Chromium and WebKit: 90 passed, 2 skipped, 54 min.
- Contrast: the lowest text pair is `text-soft` on `tint`, 5.2:1.
- Screenshots in `docs/design/app-035/`.
**Broken:** `net-store.test.ts` fails about one run in three in engine teardown (older than this spec). Rows 22 and 23 of `scripts/check-tests.mjs` no longer match `net.rs`. Home has no card fan or stats: the app has no such data.
**Next:** the evaluation of the 6 × 256 run, then the backlog plan in batches (team play, the other contracts and rule switches, spec 033, 6 × 384).

## 2026-12-09 — spec 034 built; `tarok-c2` released (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12d)

**Done:** `tarok-c2` exported into `models/` with MODEL.md (D226; the app keeps `tarok-c1`, D227). The king-call bias of `tarok-c1` measured; suit symmetry chosen as a canonical suit order (D238) and built as encoding version 2 through the engine, the bots, the binding and the trainer. `rule-v0` seats in the opponent pool (D234) and learning-rate decay (D235). Config `full-c-6x256.toml`. One Opus review pass: no bug; its points taken.
**Measurements:**
- King calls, 4,000 deals, seed 34000: `tarok-c1` calls pik in 86.5%, `tarok-c2` in 98.8%. On the suit-permuted deal `tarok-c1` calls the permuted king in 38.5%.
- A suit-fair king call patched onto `tarok-c1` at play time lost to plain `tarok-c1`: −0.99 points per deal (−1.36 to −0.63), 4,000 deals × 8 seatings, seed 34100.
- `tarok-c2` export: golden check passed; play check h −0.0031 (−0.0094 to +0.0031).
- Tests: Python `not slow` 498 of 499 (spec 012 c14, as before); engine `suit_order` 11; bots `suit_order` 2; four planted faults caught.
**Broken:** the first `tarok-c2` export failed its play check: the new engine file made the Python module look stale. Rebuilt and exported again. `signals.py` does not read version 2 yet.
**Next:** the memory trial of D231 (20 updates of `full-c-6x256.toml`), then the 3,000-update run (D230, yes given). Spec 033 during the run (D232).

## 2026-12-09 — spec 032 part 3: the fine-tune run and its evaluation (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12c)

**Done:** The smoke run of 20 updates and the 1,000-update fine-tune of `finetune-c1-early.toml` from `tarok-c1` ran on the GPU (D225). The final checkpoint was exported (f16, not released) and evaluated as criterion 18 asks: against `tarok-c1`, against `rule-v0`, the claim count and the entropies at the end. Results in spec 032.
**Measurements:**
- Smoke run: `runs/smoke-finetune-c1-early-transformer-20261208-234716`, 20 updates in 137.5 s, 708,622 decisions, 0 illegal actions, peak tensor memory 2,324 MiB.
- Full run: `runs/finetune-c1-early-transformer-20261208-234949`, commit `d2015a3`, clean tree, GTX 1660 SUPER. 1,000 updates in 7,211 s, 35,433,520 decisions, 4,914 played per second, 0 illegal actions, peak tensor memory 2,325 MiB, KL 0.002 to 0.010 after update 50 (median 0.0045). Every phase ended inside its entropy band.
- Fine-tune against `tarok-c1`, both `likely-before-play`, 10,000 deals in eight seatings, seed 32400: h +0.018 (+0.013 to +0.024), +0.9 points per deal, 2,084 s.
- Fine-tune against `rule-v0`, seed 32100: h +0.087 (+0.081 to +0.093), +4.3 points per deal, 950 s. `tarok-c1` on the same deals: +0.094. Paired difference −0.0074 (−0.0119 to −0.0029), −0.37 points per deal.
- Claims, 3,000 deals, seed 37000, 1,261 s: drawn from the policy, failed opponent claims 14 (`tarok-c1`: 302). Under `likely-before-play` the declarer's side announces trula 155 times, 12 failed (`tarok-c1`: 180, 24).
**Broken:** the first evaluation script stopped after its first match with exit code 4 and no message. The arena returns only 0, 1 or 2, so the 4 came from the shell; its cause is not known. The two remaining steps ran again on their own and finished.
**Next:** the user decides on a release as `tarok-c2` (criterion 19), with the mixed result in view: ahead of `tarok-c1` directly, behind it against `rule-v0`.

## 2026-12-08 — spec 032 part 3 code built: --init-from and the fine-tune config (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12b)

**Done:** `train.py --init-from <checkpoint>` starts a new run from a checkpoint's network and critic weights, with a fresh optimiser, entropy controller and pool (the pool holds the checkpoint). Config `finetune-c1-early.toml` holds the D211 values. The arena takes `--b-model`, for the fine-tune against `tarok-c1`. A separate Opus review found no blocking bug; its minor points were fixed. Its three questions (fresh entropy weights, the learning rate, `tarok-c1` leaving the pool at update 200) are in the spec Results.
**Measurements:**
- Tests: spec 032 Python 10; bots 83; Python `not slow` 478 of 479 (spec 012 c14, as before).
**Broken:** nothing new.
**Next:** the smoke run of 20 updates on the GPU, then the 1,000-update run (D225), then the evaluation of criterion 18.

## 2026-12-08 — spec 032 part 2 built: the failed-claim penalty (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 12a)

**Done:** The user said yes to the fine-tune and asked for part 2 first (D225). In training only, the announcer of a failed trula, kralji, kralj ultimo or pagat ultimo now pays the value one declarer-side seat writes for it, kontra and radelc included. The penalty sits in the reward part of its bonus. Paper entries, `entry_parts` and records are unchanged. Engine 0.5.1. Matches (the Rust arena, `evaluate.py`) now score by the paper reward, so earlier strength numbers stay comparable (P6, to be confirmed). A separate Opus review found no serious bug; its minor points were fixed.
**Measurements:**
- The rule bot in the training environment: 74 of 3,112 deals carry the penalty. Random legal play: 0 of 7,829 (it bids high contracts, where nothing is announced).
- The spec 012 arena files written again on 0.5.1 equal the 0.5.0 files in every deal; records differ only in the version.
- Tests: engine 333; bots 82; WASM crate 43; app 191, 2 skipped; tools 108; Python `not slow` 470 of 471 (spec 012 c14, as before); `check_skeleton` 10 of 10; fmt and clippy clean. Planted faults: three, each caught.
**Broken:** nothing new. `test_spec012.py` c14 (machine) still fails since engine 0.5.0.
**Next:** part 3 of spec 032: `--init-from`, the config of D211, the CPU test; then the smoke run and the fine-tune when the GPU is free.

## 2026-12-08 — spec 032 part 1b built: temperature steps (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11z)

**Done:** The user approved part 1b and paused the PC (D221); its code and tests were written during the pause. When the PC was free, it was built and tested, and four temperature matches ran. Batch 42 answered (D222 to D224): three steps T = 0, 1.5 and 3, named Težko, Srednje and Lažje, shown as 0, 0.5 and 1. `strength.json`, `MODEL.md` and the setup sheet show the steps; the choice is kept; a session keeps its T. A separate Opus review found no serious bug; its five smaller points were fixed with tests.
**Measurements:**
- `tarok-c1` with `Tempered(T)` against `rule-v0`, 10,000 deals in eight seatings, seed 32100, 12 CPU threads, 1,275 to 1,429 s each. h: T = 0.5 +0.102, T = 1.5 +0.084, T = 2 +0.072, T = 3 +0.049 (T = 0 +0.106 and T = 1 +0.094 from part 1). Paired per-deal differences: every pair excludes zero; 0 − 1.5 +0.022, 1.5 − 3 +0.035.
- Tests: bots crate all pass (12 new); WASM crate 43; app 191 unit tests, 2 skipped, Playwright 86, 2 skipped; tools 108; Python `not slow` 468 of 469 (spec 012 c14); `check_skeleton` 10 of 10; fmt, clippy, typecheck, lint and style clean.
- Planted faults: six, each caught (spec 032 Results).
**Broken:** `net-store.test.ts`, "Nadaljuj on a net session shows nalaganje modela …", fails about one run in three, also at the commit before (4 of 12). The shared WASM module's memory is overwritten in that test. Not changed. `test_spec012.py` c14 (machine) still fails since engine 0.5.0.
**Next:** the user tries the steps in the app. Then part 2 of spec 032 (the failed-claim penalty).

## 2026-12-08 — Batch 40 answered, part 1b of spec 032 drafted (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11y)

**Done:** The user proposed a temperature in card play, usable as difficulty, with the most likely action kept before the first card. Claude gave its view: one knob covers both options of the old Batch 40, but a high temperature makes random blunders, not a realistic beginner, and a free slider cannot show a measured line. The user agreed to fixed steps, the strongest as default, built now (D217 to D220). The realistic beginner is parked as C17. Part 1b drafted in spec 032: readings 5 to 7, criteria 23 to 32. Batch 41 asks for its approval.
**Measurements:** none.
**Broken:** nothing new.
**Next:** the user answers Batch 41. Then part 1b is built, tests first, and the four temperature matches are run.

## 2026-12-08 — spec 032 part 1 built: the agent's choice rule (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11x)

**Done:** Batch 39 recorded (D209 to D216). Part 1 of spec 032 built from its criteria, tests first. The bots crate has four choice rules; the arena takes `--a-choice` and `--b-choice`; the app's level "Agent" takes its most likely action before the first card and draws in card play. `strength.json` written again from the new match. Batch 40 put: criterion 6 sends the choice of rule to the user.
**Measurements:**
- `tarok-c1`, 10,000 deals in eight seatings, the Rust arena, 12 CPU threads, 1,563 to 2,759 s each. h against `rule-v0` (seed 32100): draw +0.070, likely-before-play +0.094, likely-everywhere +0.106, drop-under-10 +0.086. Against draw (seed 32200): +0.030, +0.041, +0.026. Directly (seed 32300): likely-everywhere +0.014 (+0.011 to +0.017) over likely-before-play.
- Claims, 3,000 deals, seed 37000, 6,885 s: draw and likely-everywhere equal Batch 38 exactly. Likely-before-play makes the same claims; 24 declarer trula claims fail instead of 22.
- Tests: engine 320; bots 70 (10 new); WASM crate 39 (1 new); app 178, 2 skipped; tools 101 (3 new); `check_skeleton` 10 of 10; fmt and clippy clean. Python `not slow`: 593 of 595. Spec 008 c10, a timing test, failed twice while another program loaded the CPU and passed on a rerun. Spec 012 c14, a `machine` test that CI leaves out, fails since spec 031: its reference file names engine 0.4.0. Not changed here.
**Broken:** `test_spec012.py::test_c14_four_seatings_give_the_file_of_the_code_before_this_spec` (a `machine` test) fails since engine 0.5.0; its reference names 0.4.0. Found now, not changed.
**Next:** the user plays a few deals and answers Batch 40 (D212). Then part 2 (the failed-claim penalty).

## 2026-12-07 — the agent's early choices: claims measured, spec 032 drafted (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11w)

**Done:** The user reported failed opponent claims and poor early play by the agents. Batch 37 (who writes an opponent's claim) was withdrawn: the paper scoring stays and the training signal is to be stronger (D203). The claims of `tarok-c1` were measured and Batch 38 answered (D204 to D208): the most likely action before the first card, a fine-tune with lower early entropy targets, a training-only penalty for the announcer of a failed claim, spec 032 next, and an explicit ask before any retraining. Spec 032 is drafted with 22 criteria. Batch 39 holds its open points and Claude's proposals on bigger networks, other improvements and an evaluation suite (spec 033).
**Measurements:**
- `src/bots/tests/claims_measure.rs`, `tarok-c1` in all four seats, 3,000 deals, seed 37000, 861 s on the CPU. Drawn from the policy: opponents made 198 trula claims (158 failed) and 151 kralji claims (144 failed); the declarer's side 384 trula (169 failed) and 93 kralji (75 failed). Failed opponent claims gave the declarer's side 12,100 points; their median policy probability was 0.034 (trula) and 0.025 (kralji). Most likely action: opponents 1 trula claim (0 failed), 0 kralji; the declarer's side 180 trula (22 failed), 0 kralji.
**Broken:** nothing new.
**Next:** the user answers Batch 39; then spec 032 is built, part 1 first.

## 2026-12-07 — spec 031 built: 35 points plus a card wins (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11v)

**Done:** Batch 36 answered "All recommended" (D198 to D202): spec 031 approved and built next; `tarok-c1` stays; the coach of spec 026 uses the Q gap and flags π under 1%; G9 recorded as not met. Spec 031 built from its criteria, tests first. The engine decides a card-point win at 106 thirds (35 points plus a card) in the normal contracts, the radelc's "won" and solo brez; klop is unchanged. Engine 0.5.0; the Python and WASM modules rebuilt. The result sheet shows "35 točk in ena karta → dobljeno" for such a win. `check_models.py` warns about a release of an older engine. A separate Opus review pass found nine points; all worked in.
**Measurements:**
- rule-v0 self-play, 20,000 deals, seed base 31000: 157 deals (0.79%) change their result (ena 108, dve 37, tri 5, solo tri 4, solo dve 2, solo ena 1, klop 0).
- Binding parity file: 1 of 1,000 rule deals changed (deal 753, ena, −30 → +30).
- Planted faults: 3 of 3 caught in the engine (threshold 105, solo brez at 36, the radelc's "won" at 36); 3 of 3 wrong conditions of the app line caught.
- Tests: engine 320, bots 60, binding 38, app 178, Python 466, tools 99. Two spec 012 tests now read arena files written again on 0.5.0 (`-e050`); spec 011's files stay.
**Broken:** `signals.py` no longer runs on `tarok-c1` (it refuses another engine version); `evaluate.py` needs `--other-engine` for its checkpoints. Not changed.
**Next:** the user checks the Slovenian wording of the new result line; then spec 025 (explanation panel) is drafted.

## 2026-12-07 — spec 024 built: the network's signals measured (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11u)

**Done:** Batch 35 answered "All recommended" (D196). Spec 024 built from its criteria: `tarok_train/signals.py` and 23 tests, a run on `tarok-c1`, `models/tarok-c1/signals.json`, a section in `MODEL.md`, `report/generated/signals.tex`. Two separate Opus review passes found 10 and 7 points before any commit; all worked in (spec 024, "Review of the build"). The user found that the engine scores exactly 35 card points as a loss; D197 makes 35 plus a card a win, and spec 031 is drafted for it. The playout check now also plays the rule bot's action and records the network's probability of each action.
**Measurements:** (all in spec 024 Results; relative points = reward x 50; 95% intervals over deals)
- 5,000 held-out deals (seed base 24000), 316,079 decisions; 715 s on the GPU.
- G8 met: declarer 76.8% (75.7 to 78.0) against chance 33.3%; opponent 89.4% (88.7 to 90.1) against 50%.
- G9 not met: 6.3% (6.3 to 6.4) better than uniform; 10% needed.
- G10: Q of the action taken, mean error +0.1, mean absolute error 25.9, correlation 0.61. Per phase up to +4.2.
- Playouts, 1,000 decisions x 32 x 4 actions: Q is above the playouts by +58.4 for actions with π under 1%; from 1% up the interval contains 0.
- Q gaps are 4.3 to 12.3 points larger than the playout loss for actions with π of 1% or more (paired intervals above 0). The rule bot's Q gap overstates its loss by 13.2 (10.0 to 16.4).
- The f32 checkpoint against the f16 release: Q differs by at most 0.51 relative points; best by Q differs in 0.10% of decisions with a choice.
- Planted faults: 6 of 6 caught.
**Broken:** nothing. G9 is not met. Read by Claude: a coach on raw Q gaps would stop the learner more often than its playout losses justify.
**Next:** the user answers Batch 36 (spec 031's criteria, and what the coach and the grades measure); on 12 Dec, the refresh of `docs/sprint-1.md` (D193).

## 2026-12-07 — spec 024 drafted: the network's signals measured (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11t)

**Done:** The user checked spec 023 on the phone ("looks great. Continue"). CI green on `e991052`. Spec 024 drafted from D82 step 6: it measures the Q, value, partner and card-location heads of `tarok-c1` on held-out deals (G8 to G10), checks Q on actions not taken by playouts, and proposes the thresholds of D93 and D95. A separate Opus review pass over the draft found ten points; all worked in (spec 024, "Review of the draft"). The spec also proposes the order of specs 025 to 030.
**Measurements:** none.
**Broken:** nothing new.
**Next:** the user answers Batch 35; then spec 024 is built, before the sprint-1 refresh on 12 Dec (D193).

## 2026-12-06 — spec 023 built: the deal record at the end of a deal (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11s)

**Done:** Batch 34 answered "All recommended" (D195). Spec 023 built. The binding replays a deal's record and returns its review: starting hands, talon packets, discards, every event and trick, card points. The result sheet shows the difference before and after rounding to 5, names the announcer on each bonus line, and has folded sections for announcements, bidding, talon, tricks and hands. A row number in the session table opens that deal's review. A new engine test plays the reported kralji case: the engine's +40 is correct. An Opus review pass found a radelc bug in the difference line and a duplicate record store; both fixed (spec Results, "Review pass").
**Measurements:**
- Tests: engine 310 (2 new), binding 38 (2 new), app unit 174 (13 new) with 2 skipped, browser 83 passed and 2 skipped in the full run; the 3 failures there were fixed and rerun (spec 023 Results, "Suites").
- Planted faults 28 to 31: 4 of 4 caught.
- The binding's review test: 1,500 deals at three levels, 170 s in a release build.
- Precache: 29 files, 8.70 MB (limit 15 MB). WASM module 502,182 bytes.
**Broken:** WebKit session 17 of spec 019's session test raced after "Naslednja igra"; the test now waits for the old sheet to go, then 9 of 9 runs passed. It failed once more under load before that, so CI may still show it. CI's first run failed spec 019's reload test: it read the result sheet before the review had loaded. The test now waits for the sheet to settle. The reported deal itself cannot be replayed: it was not kept.
**Next:** the user checks the review on the phone; on 12 Dec, the refresh of `docs/sprint-1.md` (D193).

## 2026-12-06 — spec 022 done; spec 023 drafted (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11r)

**Done:** the user ran the phone test of spec 022 (criterion 33) and it passed (D194); spec 022 is done. The user asked for more facts on the result sheet and reported a kralji line that looked wrong. Claude checked the scoring of announced kralji under kontra in the code and its tests: correct, and checked by the second scorer. The sheet does not say who announced a bonus, so an opponent's failed kralji shows as "kralji, napovedano +40" in the declarer's box. Spec 023 (the deal record at the end of a deal) drafted with 18 criteria; Batch 34 put to the user.
**Measurements:** the user's phone at "Agent": online median 63 ms, p95 121 ms (46 moves); offline median 64 ms, p95 99 ms (54 moves).
**Broken:** the reported deal cannot be replayed; only the current deal is stored.
**Next:** the user answers Batch 34; then spec 023 is built.

## 2026-12-05 — Batch 33 answered (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11q)

**Done:** CI green on all seven workflows for `192ad6c`. Batch 33 put to the user and answered "All recommended" (D189 to D193): criterion 27's proxy is accepted; the sprint-1 talk shows a deal against "Agent" on the phone, the rule bot as fallback; `docs/sprint-1.md` keeps its full length; talk notes in English; the numbers are refreshed on 12 Dec, then frozen. Sections 9 and 10 of `docs/sprint-1.md` now record the answers.
**Measurements:** none.
**Broken:** nothing known.
**Next:** the user's phone test at "Agent" (spec 022, criterion 33); on 12 Dec, the refresh of `docs/sprint-1.md` (D193) and its talk notes in English (D192).

## 2026-12-05 — spec 022 built: the trained network as the level "Agent" (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log rows 11o and 11p)

**Done:** spec 022 built from its criteria, tests first. The engine's encoder reads a seat's views (G (a)); the net bot in `tarok-bots` draws a seeded action from the masked softmax (A (a)); the arena takes `--model`. `tarok-wasm` has the level "net" with snapshot version 2 and the model's hash. The app precaches the weights, loads them in the worker, and shows "Agent" with its measured line, preselected once loaded (B (a), D (a)). The footer names the model; Settings shows the agent's move times (E (a)). The parallel session `sprint-1-doc` wrote `docs/sprint-1.md` (H (a)); an Opus review found it sound with four small fixes, applied.
**Measurements:**
- Arena, `tarok-c1` as "net" against `rule-v0`, 10,000 deals × 8 seatings, seed 22100, 12 threads, 968 s: h +0.0634 (+0.0573 to +0.0694). Spec 012 measured +0.0702 (+0.0645 to +0.0760); the intervals overlap.
- Net bot native, one thread: median 2.30 ms, p95 4.71 ms per decision (2,534 decisions).
- Browser, Chromium, one deal at "net": agent step median 8 ms, p95 13 ms; page throttled ×4: p95 22 ms, scaled ×4 to 88 ms (gate 500 ms). No long task on the page thread.
- WASM equals native on 200 net sessions (57 s in Node). Restore at the last trick: 75 to 421 ms.
- Precache: 29 files, 8.65 MB (limit 15 MB); the weights 7,541,428 bytes.
- Planted faults: 7 of 7 caught (rows 21 to 27 of `check-tests.mjs`).
- Tests: engine 308, bots 60 (41 without `arena`), binding 36, pytest 445 (not slow), app unit 161, tools 4 new; browser suite 83 of 86 in both browsers with 1 race in a spec 019 test (fixed; the table, net and shell files then 42 passed, 2 skipped).
**Broken:**
- Chromium cannot CPU-throttle a worker, so criterion 27 uses the page throttle and a ×4 scale. Recorded as a deviation; the phone test is the real check.
- Spec 019's criterion 47 test passed vacuously when the user acted first (random seed); fixed, and its planted fault fails again.
- The bots crate without `arena` did not compile the new test; `net_bot` now requires the feature.
- Spec 019's seat test raced in WebKit: after "Naslednja igra" the old result sheet was still shown, so a deal looked over at once (2 of 7 runs). The test now waits for the sheet to go; 6 of 6 then.
- The unit tests leaked one 15 MB network per test page into the shared WASM module and failed about once in 20 runs; the test workers are now freed after each test.
- An Opus review: no serious finding; eight small points fixed (a cancellable model wait, a retry after a failed load, the move times per session, and others; see the spec's Results).
**Next:** the user's phone test at the new level (criterion 33), then the next spec in the build plan.

## 2026-12-05 — spec 022 drafted (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11n)

**Done:** spec 022 (the trained network as a level in the app) drafted with 33 criteria and open points A to H (Batch 32). Two review passes. The first found that a bot in `tarok-bots` gets only its seat's views while the encoder needs the game (open point G), and that two draft questions were already decided by D53, D64 and SC-08 (now readings). The second found the default level could not start before the model loads, two statistics for G14 and a shared random stream; all fixed.
**Measurements:** none. Read from the match file: h +0.0702 against `rule-v0` is +3.5 points per deal (+3.2 to +3.8).
**Broken:** nothing known.
**Next:** the user answers Batch 32 and approves the criteria; then spec 022 is built.

## 2026-12-05 — the flaky reload test of spec 019 fixed (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11m)

**Done:** the WebKit reload test (spec 019, criterion 49) failed once on CI: after a reload at a bot's turn, the strip named the next seat. Cause: `page.clock.install()` lets page time run in real time between `runFor` calls. The bot delay at "hitro" is 250 ms, so on a slow run a bot acted between the read before the reload and the reload. A planted 600 ms wait there made both levels fail in WebKit. Fix, in the test only: the clock is paused (the pause holds across reloads); before a bot's turn the test moves time 150 ms, less than the bot delay; and the read before a reload waits until the table and the stored session are the same in three reads in a row. The app is unchanged. An Opus review pass found the first version's order weak (a step could land during the wait); its points were taken in.
**Measurements:** with the planted wait, the fixed test passed 4 of 4 (both levels, both browsers). Without it, 10 runs per level in each browser: 40 of 40 passed in 21.6 minutes locally. Every run reached the same places as before, the bots' turns included.
**Broken:** nothing known.
**Next:** the next spec in the build plan.

## 2026-12-04 to 05 — spec 020 built; the first release `tarok-c1` (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11l)

**Done:** spec 020 built from its criteria, tests first: the forward pass in Rust (`src/engine/src/net/`), the weight format in Rust and Python, the golden files and `net_golden`, the export with the golden check and the play check, the ONNX check, the forward pass in the WASM crate with parity tests, `forward.yml`, `tools/check_models.py`. The first two release exports stopped at the golden limits; Batches 30 and 31 went to the user (D186, D187). The third passed: `models/tarok-c1`, transformer 12 at update 6,000, f16. Two Opus review passes found 9 points each; all were fixed but one (the run time of `forward.yml`, measured at the push), the code points with tests.
**Measurements:** release golden check on 10,000 states: Rust f32 against PyTorch relative 1.18e-3 (limit 2e-3); f16 the same most likely action in 99.98% of states; play check f16-rounded against the original, 10,000 deals: h +0.0003 (−0.0051 to +0.0058). Random networks: f32 1.8e-6. WASM equals native bit for bit. Node, SIMD, f16: cached transformer decision median 5.44 ms (gate 20 ms); `.wasm` 444,805 bytes after the review's fixes (443,673 when the speed was measured). Native, 6 threads: transformer 3,800 decisions per second, MLP 38,967. MLP 13 (local, not released): criteria 19 to 21 pass; its play check showed h +0.0048 (+0.0001 to +0.0095), so its export stopped, as built.
**Broken:** nothing known. `forward.yml` ran 14 minutes on GitHub on the push (limit 30). The WebKit reload test of spec 019 (criterion 49) failed once on the push and passed on a re-run: a race when the page reloads while a bot acts. The full test run found an old failure in a GPU test of spec 015 (`widths` was used for a dict and then for a list); fixed by a rename.
**Next:** the next spec in the build plan. The app does not load the weights yet (criterion 47).

## 2026-12-04 — spec 019 done (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11k)

**Done:** the user ran the manual phone test of spec 019 at the Pages address and confirmed it: "I tested on the phone and confirm 019 as expected". Criterion 61 is met; spec 019 is done.
**Measurements:** none new; the versions of Android, Chrome and the app were not reported.
**Broken:** nothing.
**Next:** spec 020, in execution in this session.

## 2026-12-03 — spec 020 aligned (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11k)

**Done:** spec 020 (Rust forward pass, golden test, WASM) aligned with what was built since its draft: spec 019's crate `tarok-wasm` gets the forward pass; the first release is transformer 12 at update 6,000 (D179 E, D184, spec 012 criterion 35), new criteria 44 to 47; the local export test uses spec 012's checkpoints; SIMD for the module. An Opus review pass found 13 points, all taken in. Its criteria and open points G to J are Batch 29.
**Measurements:** none.
**Broken:** nothing.
**Next:** Batch 29. The phone run of spec 019, criterion 61.

## 2026-12-03 — spec 012, stage (h): the transformers to 6,000 updates (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11j)

**Done:** D184 recorded; both transformers went on from update 3,000 to 6,000 (`chain2.sh`), then the evaluations of criteria 32 to 34. Transformer 12 stopped twice on the CUDA fault (13:39, 16:30; nvlddmkm event 13 each time, card at 75 to 77 °C) and went on from its checkpoints; transformer 13 was paused by the user at 20:49 and went on at 22:17. Last part ended 01:09; the evaluations ended 01:33.
**Measurements:** against `rule-v0`, 10,000 deals: transformer 12 h +0.070 (+0.064 to +0.076), a +0.054; transformer 13 h +0.075 (+0.069 to +0.081), a +0.061. G4 is met in both readings. Each beats its own update-3,000 checkpoint by h +0.07 to +0.08. Transformer 12 is ahead of transformer 13, h +0.014 (+0.008 to +0.021), so it goes to spec 020 (criterion 35, D184 A). 0 illegal actions. The run logs follow.
**Broken:** the GPU fault came back twice in one run. It costs up to 100 updates each time; the chain handles it.
**Next:** spec 020 (D184 C): align it with the built specs 011, 012 and 019, then its criteria to the user. The phone run of spec 019, criterion 61.

### Run logs (criterion 31)

### Transformer 12, updates 1 to 6,000

**Run `full-c-transformer-20261201-160545`**

- log parts: 4; updates logged: 6000
- steps (decisions played): 215,638,486
- hours of logged updates: 12.44 (each part from its first logged update; its start-up and first update are not in it)
- decisions played per second: 4,817
- last checkpoint `checkpoint-006000.pt`, SHA-256 `fee1b0c72489fcaa714035ebf09edd478d98225e12c92eae46f3d1e125307348`

| monitor | 1 | 500 | 1000 | 1500 | 2000 | 2500 | 3000 | 3500 | 4000 | 4500 | 5000 | 5500 | 6000 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| entropy/bidding | 1.064 | 0.192 | 0.1946 | 0.2084 | 0.2145 | 0.1631 | 0.1897 | 0.2227 | 0.1993 | 0.2577 | 0.1809 | 0.1825 | 0.1963 |
| entropy/contract choice | 0.193 | 0.02466 | 0.04022 | 0.02158 | 0.02796 | 0.02038 | 0.01488 | 0.04364 | 0.06494 | 0.05124 | 0.03574 | 0.03872 | 0.06202 |
| entropy/king call | - | 0.4764 | 0.2777 | 0.4208 | 0.3312 | 0.4683 | 0.3209 | 0.4149 | 0.3502 | 0.3121 | 0.3369 | 0.3775 | 0.3164 |
| entropy/talon pick | 1.774 | 0.9708 | 0.5465 | 0.4074 | 0.441 | 0.478 | 0.4063 | 0.4597 | 0.4052 | 0.4765 | 0.463 | 0.4675 | 0.3378 |
| entropy/discard | 2.383 | 0.672 | 0.5932 | 0.5077 | 0.7069 | 0.5797 | 0.6008 | 0.6609 | 0.613 | 0.5788 | 0.6133 | 0.5993 | 0.6149 |
| entropy/announcements | 0.2982 | 0.2664 | 0.2199 | 0.2574 | 0.2927 | 0.2248 | 0.2041 | 0.2513 | 0.2529 | 0.2478 | 0.2896 | 0.2551 | 0.2625 |
| entropy/play | 1.137 | 0.686 | 0.6134 | 0.6104 | 0.586 | 0.59 | 0.5862 | 0.5909 | 0.5751 | 0.5585 | 0.5413 | 0.5532 | 0.5192 |
| entropy_weight/bidding | 0.01 | 0.0358 | 0.0462 | 0.01605 | 0.0212 | 0.01614 | 0.01064 | 0.01234 | 0.02198 | 0.01492 | 0.03767 | 0.02445 | 0.06856 |
| entropy_weight/contract choice | 0.01 | 0.08711 | 0.01844 | 0.03775 | 0.03866 | 0.01942 | 0.3423 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 |
| entropy_weight/king call | 0.01 | 0.02395 | 0.05777 | 0.06985 | 0.05702 | 0.07741 | 0.0893 | 0.1025 | 0.08425 | 0.1203 | 0.1292 | 0.1231 | 0.1191 |
| entropy_weight/talon pick | 0.01 | 0.01 | 0.01 | 0.03781 | 0.04892 | 0.03896 | 0.07119 | 0.06744 | 0.08642 | 0.05757 | 0.04259 | 0.07956 | 0.09734 |
| entropy_weight/discard | 0.01 | 0.01 | 0.01014 | 0.03223 | 0.02907 | 0.03422 | 0.01384 | 0.01 | 0.01255 | 0.02003 | 0.01418 | 0.01645 | 0.02995 |
| entropy_weight/announcements | 0.01 | 0.08671 | 0.1213 | 0.09134 | 0.09504 | 0.1516 | 0.1475 | 0.1127 | 0.1311 | 0.1198 | 0.1072 | 0.1523 | 0.1388 |
| entropy_weight/play | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 |
| deals/contract_berac | 0.02148 | - | - | - | - | - | - | - | - | - | - | - | - |
| deals/contract_dve | 0 | 0.8656 | 0.4404 | 0.01235 | 0 | 0.007005 | 0.005357 | 0.006957 | 0 | 0.003546 | 0.001783 | 0 | 0 |
| deals/contract_ena | 0 | 0.1012 | 0.5561 | 0.6455 | 0.477 | 0.606 | 0.4375 | 0.4522 | 0.4444 | 0.4681 | 0.6488 | 0.4245 | 0.6028 |
| deals/contract_klop | - | - | - | - | - | - | - | - | - | - | - | - | - |
| deals/contract_solo_brez | 0.09961 | - | - | - | - | - | - | - | - | - | - | - | - |
| deals/contract_solo_dve | 0 | 0 | 0 | 0 | 0.007092 | 0.003503 | 0.001786 | 0.005217 | 0.01058 | 0.003546 | 0 | 0 | 0 |
| deals/contract_solo_ena | 0.009766 | 0 | 0 | 0 | 0.001773 | 0 | 0 | 0.001739 | 0 | 0 | 0 | 0 | 0 |
| deals/contract_solo_tri | 0 | 0 | 0 | 0.3422 | 0.5142 | 0.3835 | 0.5536 | 0.527 | 0.5414 | 0.5248 | 0.3494 | 0.5755 | 0.3972 |
| deals/contract_tri | 0 | 0.03316 | 0.003454 | 0 | 0 | 0 | 0.001786 | 0.006957 | 0.003527 | 0 | 0 | 0 | 0 |
| deals/contract_valat | 0.8691 | - | - | - | - | - | - | - | - | - | - | - | - |
| bids/pass_share | 0.3517 | 0.6871 | 0.5823 | 0.6002 | 0.5877 | 0.5444 | 0.5903 | 0.6013 | 0.5847 | 0.5746 | 0.5628 | 0.589 | 0.5859 |
| deals/declarer_wins | 0.007812 | 0.7086 | 0.6511 | 0.6878 | 0.672 | 0.7128 | 0.6804 | 0.6713 | 0.7072 | 0.695 | 0.6756 | 0.6377 | 0.6874 |
| deals/declarer_wins_berac | 0.09091 | - | - | - | - | - | - | - | - | - | - | - | - |
| deals/declarer_wins_dve | - | 0.7097 | 0.7216 | 0.8571 | - | 1 | 1 | 1 | - | 0 | 1 | - | - |
| deals/declarer_wins_ena | - | 0.6034 | 0.5932 | 0.6503 | 0.6283 | 0.6618 | 0.5918 | 0.5885 | 0.6825 | 0.6742 | 0.6181 | 0.59 | 0.6476 |
| deals/declarer_wins_solo_brez | 0.03922 | - | - | - | - | - | - | - | - | - | - | - | - |
| deals/declarer_wins_solo_dve | - | - | - | - | 0.25 | 1 | 1 | 0.3333 | 0.3333 | 1 | - | - | - |
| deals/declarer_wins_solo_ena | 0.2 | - | - | - | 0 | - | - | 1 | - | - | - | - | - |
| deals/declarer_wins_solo_tri | - | - | - | 0.7526 | 0.7207 | 0.7854 | 0.7452 | 0.736 | 0.7329 | 0.7162 | 0.7806 | 0.6728 | 0.7478 |
| deals/declarer_wins_tri | - | 1 | 1 | - | - | - | 1 | 1 | 1 | - | - | - | - |
| deals/declarer_wins_valat | 0 | - | - | - | - | - | - | - | - | - | - | - | - |
| round/announced_kralj_ultimo | 0 | 0 | 0 | 0 | 0 | 0.003503 | 0 | 0 | 0.001764 | 0 | 0.003565 | 0.007105 | 0.005181 |
| round/announced_kralji | 0.009766 | 0.04014 | 0.1002 | 0.05996 | 0.09574 | 0.05079 | 0.01429 | 0.05043 | 0.07055 | 0.04965 | 0.05704 | 0.07993 | 0.09154 |
| round/announced_pagat_ultimo | 0.009766 | 0 | 0.1054 | 0.08642 | 0.0922 | 0.06655 | 0.075 | 0.09565 | 0.1393 | 0.1206 | 0.07487 | 0.1119 | 0.1071 |
| round/announced_trula | 0.009766 | 0.171 | 0.1468 | 0.2257 | 0.2252 | 0.1734 | 0.1375 | 0.2522 | 0.2716 | 0.1826 | 0.2531 | 0.1243 | 0.2176 |
| round/announced_valat | 0.009766 | 0 | 0 | 0.001764 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| round/bonus_kontra | 0.007812 | 0.04887 | 0.05699 | 0.1076 | 0.1773 | 0.1033 | 0.06607 | 0.1217 | 0.1287 | 0.1152 | 0.1283 | 0.1172 | 0.133 |
| round/decision_share | 0.3525 | 0.08383 | 0.08985 | 0.09062 | 0.09671 | 0.08799 | 0.08087 | 0.08947 | 0.0911 | 0.08897 | 0.09059 | 0.08382 | 0.0932 |
| round/decisions_per_seat_deal | 2.306 | 1.311 | 1.425 | 1.431 | 1.544 | 1.397 | 1.269 | 1.415 | 1.446 | 1.409 | 1.438 | 1.318 | 1.479 |
| round/game_kontra | 0.4219 | 0.1169 | 0.1572 | 0.127 | 0.1525 | 0.1243 | 0.08393 | 0.1078 | 0.1111 | 0.1206 | 0.1337 | 0.08881 | 0.1244 |
| round/game_mort | 0.1465 | 0.005236 | 0.005181 | 0 | 0 | 0 | 0.001786 | 0.001739 | 0 | 0 | 0.001783 | 0 | 0.001727 |
| round/game_none | 0.1543 | 0.8499 | 0.7755 | 0.8342 | 0.789 | 0.8371 | 0.875 | 0.8539 | 0.8413 | 0.828 | 0.8271 | 0.8917 | 0.8221 |
| round/game_re | 0.07031 | 0.02443 | 0.05527 | 0.03704 | 0.05851 | 0.03503 | 0.03929 | 0.03652 | 0.04409 | 0.05142 | 0.03743 | 0.01954 | 0.04491 |
| round/game_sub | 0.207 | 0.00349 | 0.006908 | 0.001764 | 0 | 0.003503 | 0 | 0 | 0.003527 | 0 | 0 | 0 | 0.006908 |
| deals/radelci_given | 4 | 0.02094 | 0.02073 | 0.02116 | 0.007092 | 0.007005 | 0.01429 | 0.02087 | 0 | 0.007092 | 0.01426 | 0.01421 | 0.006908 |
| deals/radelci_held | 0 | 0.1728 | 0.2332 | 0.06878 | 0.09043 | 0.02977 | 0.04464 | 0.05391 | 0.0388 | 0.04255 | 0.05348 | 0.04085 | 0.1209 |
| aux/partner_accuracy | 0 | 0.8764 | 0.9088 | 0.9164 | 0.9041 | 0.9383 | 0.9222 | 0.9331 | 0.9189 | 0.9277 | 0.9337 | 0.8932 | 0.9249 |
| aux/partner_guess | 0 | 0.8121 | 0.7471 | 0.8251 | 0.7976 | 0.8095 | 0.8172 | 0.8058 | 0.7325 | 0.8016 | 0.8147 | 0.7639 | 0.7591 |
| critic/explained_variance | 1.621e-05 | 0.2065 | 0.3751 | 0.571 | 0.5426 | 0.5518 | 0.583 | 0.5364 | 0.5432 | 0.51 | 0.6002 | 0.6269 | 0.5729 |
| env/illegal_actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rollout/played | 13,397 | 35,851 | 36,655 | 35,717 | 35,969 | 36,244 | 35,113 | 36,354 | 36,010 | 35,770 | 35,539 | 35,475 | 36,690 |
| gpu/peak_memory_mib | 2,385 | 2,686 | 2,686 | 2,686 | 2,686 | 2,686 | 2,686 | 2,382 | 2,438 | 2,325 | 2,325 | 2,326 | 2,325 |
| gpu/peak_memory_reserved_mib | 3,966 | 4,230 | 4,490 | 4,490 | 4,490 | 4,490 | 4,490 | 4,568 | 4,570 | 4,492 | 4,494 | 4,494 | 4,232 |
| loss/total | 25.02 | 0.3104 | 0.3646 | 0.2913 | 0.308 | 0.2836 | 0.2637 | 0.2854 | 0.275 | 0.3213 | 0.2609 | 0.2575 | 0.3042 |

### Transformer 13, updates 1 to 6,000

**Run `full-c-s2-transformer-20261201-234911`**

- log parts: 3; updates logged: 6000
- steps (decisions played): 214,756,296
- hours of logged updates: 12.43 (each part from its first logged update; its start-up and first update are not in it)
- decisions played per second: 4,798
- last checkpoint `checkpoint-006000.pt`, SHA-256 `529ed6f16e6734e208bdad8d85372d918840910a47578499fac85634871ebb63`

| monitor | 1 | 500 | 1000 | 1500 | 2000 | 2500 | 3000 | 3500 | 4000 | 4500 | 5000 | 5500 | 6000 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| entropy/bidding | 1.015 | 0.1888 | 0.2126 | 0.1917 | 0.243 | 0.17 | 0.2248 | 0.2215 | 0.1857 | 0.2304 | 0.1529 | 0.1778 | 0.2307 |
| entropy/contract choice | 0.1155 | 0.04916 | 0.03223 | 0.0349 | 0.02491 | 0.03015 | 0.05059 | 0.06055 | 0.04793 | 0.05827 | 0.03512 | 0.04097 | 0.06086 |
| entropy/king call | - | 0.5189 | 0.2969 | 0.3857 | 0.36 | 0.3845 | 0.3479 | 0.403 | 0.2139 | 0.3308 | 0.3714 | 0.365 | 0.2961 |
| entropy/talon pick | - | 1.003 | 0.7808 | 0.5817 | 0.4927 | 0.442 | 0.5614 | 0.5225 | 0.4301 | 0.4689 | 0.5047 | 0.4294 | 0.4622 |
| entropy/discard | - | 0.6095 | 0.6501 | 0.6859 | 0.605 | 0.588 | 0.6211 | 0.6534 | 0.6004 | 0.6317 | 0.6221 | 0.6595 | 0.5542 |
| entropy/announcements | 0.2742 | 0.31 | 0.2458 | 0.2023 | 0.2848 | 0.2818 | 0.2228 | 0.2576 | 0.2859 | 0.2465 | 0.2802 | 0.2855 | 0.2776 |
| entropy/play | 1.214 | 0.6855 | 0.582 | 0.5408 | 0.499 | 0.5488 | 0.5835 | 0.5342 | 0.5504 | 0.5189 | 0.5391 | 0.5066 | 0.4816 |
| entropy_weight/bidding | 0.01 | 0.0261 | 0.03741 | 0.01203 | 0.01421 | 0.02864 | 0.01636 | 0.04649 | 0.0677 | 0.02935 | 0.01817 | 0.04627 | 0.04167 |
| entropy_weight/contract choice | 0.01 | 0.01 | 0.01686 | 0.01 | 0.02359 | 0.1748 | 0.01444 | 0.01 | 0.01 | 0.01 | 0.01 | 0.0355 | 0.01 |
| entropy_weight/king call | 0.01 | 0.03984 | 0.09493 | 0.124 | 0.1383 | 0.1627 | 0.1451 | 0.08273 | 0.1123 | 0.1148 | 0.03894 | 0.1061 | 0.07829 |
| entropy_weight/talon pick | 0.01 | 0.01 | 0.01 | 0.01 | 0.01057 | 0.03791 | 0.02945 | 0.03223 | 0.05012 | 0.1057 | 0.06918 | 0.08693 | 0.1226 |
| entropy_weight/discard | 0.01 | 0.0101 | 0.01 | 0.03534 | 0.01348 | 0.01496 | 0.01637 | 0.01 | 0.01112 | 0.01 | 0.02217 | 0.01449 | 0.01821 |
| entropy_weight/announcements | 0.01 | 0.055 | 0.1302 | 0.1205 | 0.08129 | 0.1185 | 0.1351 | 0.1259 | 0.0759 | 0.1357 | 0.1346 | 0.11 | 0.1265 |
| entropy_weight/play | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 |
| deals/contract_berac | 0.01172 | - | - | - | - | - | - | - | - | - | - | - | - |
| deals/contract_dve | 0 | 0.7826 | 0.7954 | 0.1208 | 0.001789 | 0.001783 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| deals/contract_ena | 0 | 0.1965 | 0.1779 | 0.7793 | 0.8962 | 0.6809 | 0.7386 | 0.7776 | 0.6125 | 0.5325 | 0.4685 | 0.5616 | 0.4752 |
| deals/contract_klop | - | - | 0.003559 | 0.001751 | - | - | - | - | - | - | - | - | - |
| deals/contract_solo_brez | 0.05664 | - | - | - | - | - | - | - | - | - | - | - | - |
| deals/contract_solo_dve | 0 | 0 | 0 | 0.07005 | 0.09839 | 0.008913 | 0.005263 | 0.005254 | 0.00346 | 0.003515 | 0.01224 | 0.005282 | 0 |
| deals/contract_solo_ena | 0 | 0 | 0 | 0 | 0 | 0.001783 | 0 | 0 | 0 | 0 | 0 | 0.001761 | 0 |
| deals/contract_solo_tri | 0 | 0 | 0 | 0 | 0 | 0.3066 | 0.2561 | 0.2172 | 0.3841 | 0.4622 | 0.5192 | 0.4313 | 0.523 |
| deals/contract_tri | 0 | 0.02087 | 0.02313 | 0.02802 | 0.003578 | 0 | 0 | 0 | 0 | 0.001757 | 0 | 0 | 0.001773 |
| deals/contract_valat | 0.9316 | - | - | - | - | - | - | - | - | - | - | - | - |
| bids/pass_share | 0.2919 | 0.6667 | 0.6754 | 0.6022 | 0.6319 | 0.6349 | 0.5961 | 0.6255 | 0.6117 | 0.6055 | 0.6009 | 0.5692 | 0.5824 |
| deals/declarer_wins | 0.003906 | 0.6748 | 0.6929 | 0.6684 | 0.653 | 0.7184 | 0.6719 | 0.6988 | 0.6644 | 0.6573 | 0.6836 | 0.6831 | 0.6613 |
| deals/declarer_wins_berac | 0 | - | - | - | - | - | - | - | - | - | - | - | - |
| deals/declarer_wins_dve | - | 0.6778 | 0.698 | 0.8841 | 1 | 0 | - | - | - | - | - | - | - |
| deals/declarer_wins_ena | - | 0.646 | 0.63 | 0.618 | 0.6387 | 0.699 | 0.6081 | 0.6577 | 0.6073 | 0.6436 | 0.6418 | 0.6426 | 0.6381 |
| deals/declarer_wins_solo_brez | 0.06897 | - | - | - | - | - | - | - | - | - | - | - | - |
| deals/declarer_wins_solo_dve | - | - | - | 0.75 | 0.7636 | 0.8 | 0.3333 | 0.6667 | 0 | 0.5 | 0.2857 | 0.3333 | - |
| deals/declarer_wins_solo_ena | - | - | - | - | - | 1 | - | - | - | - | - | 0 | - |
| deals/declarer_wins_solo_tri | - | - | - | - | - | 0.7616 | 0.863 | 0.8468 | 0.7613 | 0.673 | 0.7306 | 0.7429 | 0.6814 |
| deals/declarer_wins_tri | - | 0.8333 | 1 | 0.9375 | 1 | - | - | - | - | 1 | - | - | 1 |
| deals/declarer_wins_valat | 0 | - | - | - | - | - | - | - | - | - | - | - | - |
| round/announced_kralj_ultimo | 0 | 0 | 0.001779 | 0.007005 | 0.001789 | 0.005348 | 0 | 0 | 0.00692 | 0 | 0.001748 | 0.005282 | 0.001773 |
| round/announced_kralji | 0 | 0.09565 | 0.06584 | 0.02452 | 0.0483 | 0.1034 | 0.05965 | 0.09457 | 0.08131 | 0.07206 | 0.08741 | 0.1144 | 0.09574 |
| round/announced_pagat_ultimo | 0 | 0.1965 | 0.02313 | 0.02627 | 0.06082 | 0.07665 | 0.07368 | 0.0648 | 0.1073 | 0.07557 | 0.08741 | 0.125 | 0.08865 |
| round/announced_trula | 0 | 0.2661 | 0.1584 | 0.1961 | 0.2522 | 0.2086 | 0.1333 | 0.2154 | 0.2543 | 0.1459 | 0.2448 | 0.2201 | 0.2057 |
| round/announced_valat | 0 | 0.003478 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| round/bonus_kontra | 0 | 0.1443 | 0.09964 | 0.1033 | 0.1449 | 0.1515 | 0.0614 | 0.1208 | 0.1211 | 0.08436 | 0.1626 | 0.1496 | 0.1223 |
| round/decision_share | 0.384 | 0.1053 | 0.08627 | 0.08706 | 0.09934 | 0.09281 | 0.08195 | 0.09214 | 0.09527 | 0.08776 | 0.09261 | 0.09457 | 0.09003 |
| round/decisions_per_seat_deal | 2.327 | 1.686 | 1.351 | 1.366 | 1.565 | 1.46 | 1.278 | 1.446 | 1.509 | 1.382 | 1.468 | 1.506 | 1.428 |
| round/game_kontra | 0.4688 | 0.1913 | 0.1512 | 0.1751 | 0.1807 | 0.1373 | 0.1035 | 0.1401 | 0.1609 | 0.1564 | 0.08916 | 0.1408 | 0.1188 |
| round/game_mort | 0.1797 | 0.003478 | 0.001779 | 0 | 0 | 0.003565 | 0 | 0 | 0.00173 | 0.001757 | 0.001748 | 0.001761 | 0.001773 |
| round/game_none | 0.1074 | 0.7878 | 0.8185 | 0.8126 | 0.7442 | 0.8431 | 0.8754 | 0.8389 | 0.7976 | 0.7856 | 0.8759 | 0.8222 | 0.8404 |
| round/game_re | 0.06836 | 0.01043 | 0.02491 | 0.01226 | 0.0644 | 0.01426 | 0.01754 | 0.01751 | 0.0346 | 0.05097 | 0.02972 | 0.02641 | 0.03901 |
| round/game_sub | 0.1758 | 0.006957 | 0.003559 | 0 | 0.01073 | 0.001783 | 0.003509 | 0.003503 | 0.00519 | 0.005272 | 0.003497 | 0.008803 | 0 |
| deals/radelci_given | 4 | 0.02087 | 0.02847 | 0.007005 | 0.007156 | 0.00713 | 0 | 0.01401 | 0.00692 | 0.01406 | 0.02098 | 0.02113 | 0.01418 |
| deals/radelci_held | 0 | 0.1113 | 0.1744 | 0.08406 | 0.07335 | 0.05526 | 0.0193 | 0.1103 | 0.06055 | 0.116 | 0.1171 | 0.03521 | 0.0461 |
| aux/partner_accuracy | 0 | 0.9102 | 0.9001 | 0.9252 | 0.9244 | 0.9262 | 0.9381 | 0.9325 | 0.9443 | 0.9072 | 0.9219 | 0.9456 | 0.931 |
| aux/partner_guess | 0 | 0.8646 | 0.8428 | 0.8305 | 0.8426 | 0.8114 | 0.8029 | 0.8014 | 0.7701 | 0.7761 | 0.7888 | 0.8126 | 0.7979 |
| critic/explained_variance | -2.086e-05 | -0.03012 | 0.5279 | 0.5166 | 0.3489 | 0.515 | 0.6141 | 0.5417 | 0.4313 | 0.4942 | 0.5397 | 0.5377 | 0.4082 |
| env/illegal_actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rollout/played | 12,413 | 36,798 | 35,226 | 35,726 | 35,228 | 35,313 | 35,552 | 35,877 | 36,559 | 35,819 | 36,256 | 36,189 | 35,736 |
| gpu/peak_memory_mib | 1,659 | 2,719 | 2,814 | 2,814 | 2,814 | 2,814 | 2,814 | 2,826 | 2,826 | 2,826 | 2,325 | 2,325 | 2,445 |
| gpu/peak_memory_reserved_mib | 2,118 | 4,598 | 4,598 | 4,598 | 4,598 | 4,598 | 4,598 | 4,260 | 4,260 | 4,260 | 4,260 | 4,260 | 4,262 |
| loss/total | 29.57 | 0.7916 | 0.2516 | 0.2609 | 0.3713 | 0.275 | 0.2253 | 0.2823 | 0.3367 | 0.3129 | 0.2979 | 0.3012 | 0.2909 |

## 2026-12-02 — spec 012, run logs (criterion 20; D79)

The output of `python -m tarok_train.full_report <run folder>` for the four runs: steps, hours, the SHA-256 of the last checkpoint and every logged monitor at update 1, every 500th and 3,000. Added after the review pass found that the entries above held only a subset.

### MLP, seed 12

**Run `full-c-mlp-20261201-144306`**

- log parts: 1; updates logged: 3000
- steps (decisions played): 107,517,411
- hours of logged updates: 1.33 (each part from its first logged update; its start-up and first update are not in it)
- decisions played per second: 22,530
- last checkpoint `checkpoint-003000.pt`, SHA-256 `e4e896b0ba48b725433456e419df1a30269aea293f1e8bf3bb1d34a682cbbcb8`

| monitor | 1 | 500 | 1000 | 1500 | 2000 | 2500 | 3000 |
|---|---|---|---|---|---|---|---|
| entropy/bidding | 1.005 | 0.1878 | 0.2333 | 0.2072 | 0.1907 | 0.189 | 0.1867 |
| entropy/contract choice | 0.1136 | 0.04294 | 0.0568 | 0.06798 | 0.02006 | 0.03947 | 0.04765 |
| entropy/king call | - | 0.2737 | 0.3726 | 0.3939 | 0.362 | 0.3433 | 0.4065 |
| entropy/talon pick | 1.792 | 0.5074 | 0.9693 | 0.8478 | 0.5479 | 0.8438 | 0.6633 |
| entropy/discard | 2.398 | 0.6567 | 0.7469 | 0.6245 | 0.5361 | 0.6709 | 0.5948 |
| entropy/announcements | 0.2831 | 0.2518 | 0.3201 | 0.2685 | 0.2962 | 0.2278 | 0.2409 |
| entropy/play | 1.176 | 0.4643 | 0.5283 | 0.6047 | 0.5896 | 0.5349 | 0.5233 |
| entropy_weight/bidding | 0.01 | 0.03913 | 0.03042 | 0.03483 | 0.04537 | 0.06223 | 0.03485 |
| entropy_weight/contract choice | 0.01 | 0.01 | 0.01 | 0.01 | 0.03178 | 0.0471 | 0.01 |
| entropy_weight/king call | 0.01 | 0.03565 | 0.06472 | 0.1013 | 0.02967 | 0.0256 | 0.05618 |
| entropy_weight/talon pick | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 |
| entropy_weight/discard | 0.01 | 0.01 | 0.01 | 0.01 | 0.01171 | 0.01 | 0.01022 |
| entropy_weight/announcements | 0.01 | 0.0819 | 0.0838 | 0.09847 | 0.1056 | 0.1385 | 0.1282 |
| entropy_weight/play | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 |
| deals/contract_berac | 0.009766 | - | - | - | - | - | - |
| deals/contract_dve | 0 | 0.8471 | 0.7955 | 0.5342 | 0.6408 | 0.4806 | 0.5194 |
| deals/contract_ena | 0 | 0.1478 | 0.1661 | 0.2067 | 0.09155 | 0.1849 | 0.2191 |
| deals/contract_klop | - | 0.001718 | 0.01049 | - | 0.005282 | 0.001761 | 0.001767 |
| deals/contract_solo_brez | 0.06836 | - | - | 0.001751 | - | - | - |
| deals/contract_solo_dve | 0 | 0 | 0 | 0.01576 | 0.001761 | 0 | 0 |
| deals/contract_solo_ena | 0.001953 | 0 | 0 | 0 | 0 | 0 | 0 |
| deals/contract_solo_tri | 0 | 0 | 0 | 0.2347 | 0.2201 | 0.3275 | 0.2527 |
| deals/contract_tri | 0 | 0.003436 | 0.02797 | 0.007005 | 0.04049 | 0.005282 | 0.007067 |
| deals/contract_valat | 0.9199 | - | - | - | - | - | - |
| bids/pass_share | 0.2927 | 0.671 | 0.6724 | 0.6381 | 0.6757 | 0.6255 | 0.6468 |
| deals/declarer_wins | 0.005859 | 0.7005 | 0.6484 | 0.6637 | 0.6832 | 0.7055 | 0.6796 |
| deals/declarer_wins_berac | 0.2 | - | - | - | - | - | - |
| deals/declarer_wins_dve | - | 0.7059 | 0.6571 | 0.6984 | 0.6236 | 0.696 | 0.6497 |
| deals/declarer_wins_ena | - | 0.6628 | 0.5789 | 0.5593 | 0.6538 | 0.6381 | 0.6613 |
| deals/declarer_wins_solo_brez | 0.05714 | - | - | 0 | - | - | - |
| deals/declarer_wins_solo_dve | - | - | - | 0.4444 | 1 | - | - |
| deals/declarer_wins_solo_ena | 0 | - | - | - | - | - | - |
| deals/declarer_wins_solo_tri | - | - | - | 0.6866 | 0.832 | 0.7527 | 0.7483 |
| deals/declarer_wins_tri | - | 1 | 0.8125 | 1 | 0.8696 | 1 | 1 |
| deals/declarer_wins_valat | 0 | - | - | - | - | - | - |
| round/announced_kralj_ultimo | 0 | 0.005155 | 0.003497 | 0.001751 | 0.001761 | 0 | 0 |
| round/announced_kralji | 0.001953 | 0.1082 | 0.08566 | 0.08056 | 0.07923 | 0.07923 | 0.1025 |
| round/announced_pagat_ultimo | 0.001953 | 0.09794 | 0.09091 | 0.06655 | 0.06338 | 0.04401 | 0.05124 |
| round/announced_trula | 0.001953 | 0.08591 | 0.2063 | 0.1629 | 0.1813 | 0.1426 | 0.1749 |
| round/announced_valat | 0.001953 | 0 | 0 | 0 | 0 | 0 | 0 |
| round/bonus_kontra | 0.001953 | 0.04124 | 0.1329 | 0.1173 | 0.1285 | 0.1197 | 0.1537 |
| round/decision_share | 0.388 | 0.08858 | 0.09856 | 0.09126 | 0.09277 | 0.08441 | 0.09408 |
| round/decisions_per_seat_deal | 2.384 | 1.392 | 1.563 | 1.446 | 1.465 | 1.33 | 1.49 |
| round/game_kontra | 0.416 | 0.1375 | 0.2115 | 0.1944 | 0.1866 | 0.09683 | 0.1784 |
| round/game_mort | 0.1895 | 0 | 0.001748 | 0 | 0.001761 | 0 | 0 |
| round/game_none | 0.123 | 0.8351 | 0.7185 | 0.7636 | 0.7729 | 0.8891 | 0.7756 |
| round/game_re | 0.07227 | 0.02749 | 0.05769 | 0.04203 | 0.03697 | 0.01408 | 0.03534 |
| round/game_sub | 0.1992 | 0 | 0.01049 | 0 | 0.001761 | 0 | 0.0106 |
| deals/radelci_given | 4 | 0.01375 | 0.04895 | 0.007005 | 0.02817 | 0.02113 | 0.02827 |
| deals/radelci_held | 0 | 0.366 | 0.1976 | 0.07531 | 0.2324 | 0.06338 | 0.1484 |
| aux/partner_accuracy | 0 | 0.8828 | 0.9043 | 0.8907 | 0.8828 | 0.8808 | 0.8802 |
| aux/partner_guess | 0 | 0.8529 | 0.8627 | 0.8474 | 0.8423 | 0.8143 | 0.8155 |
| critic/explained_variance | -6.986e-05 | 0.3275 | 0.391 | 0.3009 | 0.5681 | 0.5866 | 0.4517 |
| env/illegal_actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rollout/played | 12,581 | 36,631 | 36,300 | 36,108 | 35,931 | 35,706 | 35,887 |
| gpu/peak_memory_mib | 312 | 359 | 359 | 359 | 359 | 359 | 359 |
| gpu/peak_memory_reserved_mib | 380 | 598 | 598 | 598 | 598 | 598 | 598 |
| loss/total | 31.59 | 0.3805 | 0.3466 | 0.3046 | 0.2673 | 0.2315 | 0.3005 |

### Transformer, seed 12

**Run `full-c-transformer-20261201-160545`**

- log parts: 1; updates logged: 3000
- steps (decisions played): 107,410,293
- hours of logged updates: 6.07 (each part from its first logged update; its start-up and first update are not in it)
- decisions played per second: 4,919
- last checkpoint `checkpoint-003000.pt`, SHA-256 `228704277b95ff05c55e2ce479b8b178ce77743d510f4292e2107a0e019d1016`

| monitor | 1 | 500 | 1000 | 1500 | 2000 | 2500 | 3000 |
|---|---|---|---|---|---|---|---|
| entropy/bidding | 1.064 | 0.192 | 0.1946 | 0.2084 | 0.2145 | 0.1631 | 0.1897 |
| entropy/contract choice | 0.193 | 0.02466 | 0.04022 | 0.02158 | 0.02796 | 0.02038 | 0.01488 |
| entropy/king call | - | 0.4764 | 0.2777 | 0.4208 | 0.3312 | 0.4683 | 0.3209 |
| entropy/talon pick | 1.774 | 0.9708 | 0.5465 | 0.4074 | 0.441 | 0.478 | 0.4063 |
| entropy/discard | 2.383 | 0.672 | 0.5932 | 0.5077 | 0.7069 | 0.5797 | 0.6008 |
| entropy/announcements | 0.2982 | 0.2664 | 0.2199 | 0.2574 | 0.2927 | 0.2248 | 0.2041 |
| entropy/play | 1.137 | 0.686 | 0.6134 | 0.6104 | 0.586 | 0.59 | 0.5862 |
| entropy_weight/bidding | 0.01 | 0.0358 | 0.0462 | 0.01605 | 0.0212 | 0.01614 | 0.01064 |
| entropy_weight/contract choice | 0.01 | 0.08711 | 0.01844 | 0.03775 | 0.03866 | 0.01942 | 0.3423 |
| entropy_weight/king call | 0.01 | 0.02395 | 0.05777 | 0.06985 | 0.05702 | 0.07741 | 0.0893 |
| entropy_weight/talon pick | 0.01 | 0.01 | 0.01 | 0.03781 | 0.04892 | 0.03896 | 0.07119 |
| entropy_weight/discard | 0.01 | 0.01 | 0.01014 | 0.03223 | 0.02907 | 0.03422 | 0.01384 |
| entropy_weight/announcements | 0.01 | 0.08671 | 0.1213 | 0.09134 | 0.09504 | 0.1516 | 0.1475 |
| entropy_weight/play | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 |
| deals/contract_berac | 0.02148 | - | - | - | - | - | - |
| deals/contract_dve | 0 | 0.8656 | 0.4404 | 0.01235 | 0 | 0.007005 | 0.005357 |
| deals/contract_ena | 0 | 0.1012 | 0.5561 | 0.6455 | 0.477 | 0.606 | 0.4375 |
| deals/contract_klop | - | - | - | - | - | - | - |
| deals/contract_solo_brez | 0.09961 | - | - | - | - | - | - |
| deals/contract_solo_dve | 0 | 0 | 0 | 0 | 0.007092 | 0.003503 | 0.001786 |
| deals/contract_solo_ena | 0.009766 | 0 | 0 | 0 | 0.001773 | 0 | 0 |
| deals/contract_solo_tri | 0 | 0 | 0 | 0.3422 | 0.5142 | 0.3835 | 0.5536 |
| deals/contract_tri | 0 | 0.03316 | 0.003454 | 0 | 0 | 0 | 0.001786 |
| deals/contract_valat | 0.8691 | - | - | - | - | - | - |
| bids/pass_share | 0.3517 | 0.6871 | 0.5823 | 0.6002 | 0.5877 | 0.5444 | 0.5903 |
| deals/declarer_wins | 0.007812 | 0.7086 | 0.6511 | 0.6878 | 0.672 | 0.7128 | 0.6804 |
| deals/declarer_wins_berac | 0.09091 | - | - | - | - | - | - |
| deals/declarer_wins_dve | - | 0.7097 | 0.7216 | 0.8571 | - | 1 | 1 |
| deals/declarer_wins_ena | - | 0.6034 | 0.5932 | 0.6503 | 0.6283 | 0.6618 | 0.5918 |
| deals/declarer_wins_solo_brez | 0.03922 | - | - | - | - | - | - |
| deals/declarer_wins_solo_dve | - | - | - | - | 0.25 | 1 | 1 |
| deals/declarer_wins_solo_ena | 0.2 | - | - | - | 0 | - | - |
| deals/declarer_wins_solo_tri | - | - | - | 0.7526 | 0.7207 | 0.7854 | 0.7452 |
| deals/declarer_wins_tri | - | 1 | 1 | - | - | - | 1 |
| deals/declarer_wins_valat | 0 | - | - | - | - | - | - |
| round/announced_kralj_ultimo | 0 | 0 | 0 | 0 | 0 | 0.003503 | 0 |
| round/announced_kralji | 0.009766 | 0.04014 | 0.1002 | 0.05996 | 0.09574 | 0.05079 | 0.01429 |
| round/announced_pagat_ultimo | 0.009766 | 0 | 0.1054 | 0.08642 | 0.0922 | 0.06655 | 0.075 |
| round/announced_trula | 0.009766 | 0.171 | 0.1468 | 0.2257 | 0.2252 | 0.1734 | 0.1375 |
| round/announced_valat | 0.009766 | 0 | 0 | 0.001764 | 0 | 0 | 0 |
| round/bonus_kontra | 0.007812 | 0.04887 | 0.05699 | 0.1076 | 0.1773 | 0.1033 | 0.06607 |
| round/decision_share | 0.3525 | 0.08383 | 0.08985 | 0.09062 | 0.09671 | 0.08799 | 0.08087 |
| round/decisions_per_seat_deal | 2.306 | 1.311 | 1.425 | 1.431 | 1.544 | 1.397 | 1.269 |
| round/game_kontra | 0.4219 | 0.1169 | 0.1572 | 0.127 | 0.1525 | 0.1243 | 0.08393 |
| round/game_mort | 0.1465 | 0.005236 | 0.005181 | 0 | 0 | 0 | 0.001786 |
| round/game_none | 0.1543 | 0.8499 | 0.7755 | 0.8342 | 0.789 | 0.8371 | 0.875 |
| round/game_re | 0.07031 | 0.02443 | 0.05527 | 0.03704 | 0.05851 | 0.03503 | 0.03929 |
| round/game_sub | 0.207 | 0.00349 | 0.006908 | 0.001764 | 0 | 0.003503 | 0 |
| deals/radelci_given | 4 | 0.02094 | 0.02073 | 0.02116 | 0.007092 | 0.007005 | 0.01429 |
| deals/radelci_held | 0 | 0.1728 | 0.2332 | 0.06878 | 0.09043 | 0.02977 | 0.04464 |
| aux/partner_accuracy | 0 | 0.8764 | 0.9088 | 0.9164 | 0.9041 | 0.9383 | 0.9222 |
| aux/partner_guess | 0 | 0.8121 | 0.7471 | 0.8251 | 0.7976 | 0.8095 | 0.8172 |
| critic/explained_variance | 1.621e-05 | 0.2065 | 0.3751 | 0.571 | 0.5426 | 0.5518 | 0.583 |
| env/illegal_actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rollout/played | 13,397 | 35,851 | 36,655 | 35,717 | 35,969 | 36,244 | 35,113 |
| gpu/peak_memory_mib | 2,385 | 2,686 | 2,686 | 2,686 | 2,686 | 2,686 | 2,686 |
| gpu/peak_memory_reserved_mib | 3,966 | 4,230 | 4,490 | 4,490 | 4,490 | 4,490 | 4,490 |
| loss/total | 25.02 | 0.3104 | 0.3646 | 0.2913 | 0.308 | 0.2836 | 0.2637 |

### MLP, seed 13

**Run `full-c-s2-mlp-20261201-222145`**

- log parts: 1; updates logged: 3000
- steps (decisions played): 107,566,345
- hours of logged updates: 1.40 (each part from its first logged update; its start-up and first update are not in it)
- decisions played per second: 21,268
- last checkpoint `checkpoint-003000.pt`, SHA-256 `0e9d2d3d794df63a434c92e55a179bf880f5d493658b66f85c56dbe5d2f076fc`

| monitor | 1 | 500 | 1000 | 1500 | 2000 | 2500 | 3000 |
|---|---|---|---|---|---|---|---|
| entropy/bidding | 1.03 | 0.1869 | 0.1874 | 0.1818 | 0.1789 | 0.1964 | 0.1673 |
| entropy/contract choice | 0.1075 | 0.03444 | 0.01965 | 0.01725 | 0.0397 | 0.1065 | 0.04233 |
| entropy/king call | - | 0.1861 | 0.1974 | 0.2927 | 0.4912 | 0.4217 | 0.2648 |
| entropy/talon pick | 1.792 | 0.9102 | 0.6316 | 0.6445 | 0.6315 | 0.5746 | 0.5246 |
| entropy/discard | 2.398 | 0.7166 | 0.5904 | 0.5896 | 0.5829 | 0.5378 | 0.6706 |
| entropy/announcements | 0.2851 | 0.2107 | 0.2527 | 0.2634 | 0.2827 | 0.2491 | 0.2208 |
| entropy/play | 1.226 | 0.5428 | 0.6201 | 0.5943 | 0.5443 | 0.5112 | 0.4565 |
| entropy_weight/bidding | 0.01 | 0.04477 | 0.01688 | 0.06964 | 0.07036 | 0.06299 | 0.04454 |
| entropy_weight/contract choice | 0.01 | 0.0228 | 0.01555 | 0.06532 | 0.01 | 0.01 | 0.01 |
| entropy_weight/king call | 0.01 | 0.1201 | 0.1928 | 0.09207 | 0.03554 | 0.04357 | 0.08056 |
| entropy_weight/talon pick | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 |
| entropy_weight/discard | 0.01 | 0.01 | 0.01327 | 0.02722 | 0.01752 | 0.02725 | 0.01 |
| entropy_weight/announcements | 0.01 | 0.1398 | 0.136 | 0.1103 | 0.06492 | 0.1222 | 0.1431 |
| entropy_weight/play | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 |
| deals/contract_berac | 0.009766 | - | - | - | - | 0.001727 | - |
| deals/contract_dve | 0 | 0.8619 | 0.7105 | 0.5951 | 0.5682 | 0.4231 | 0.6316 |
| deals/contract_ena | 0 | 0.09912 | 0.0807 | 0.103 | 0.09965 | 0.2642 | 0.1825 |
| deals/contract_klop | - | 0.03894 | 0.003509 | - | - | - | - |
| deals/contract_solo_brez | 0.05273 | - | - | - | - | - | - |
| deals/contract_solo_dve | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| deals/contract_solo_ena | 0.001953 | 0 | 0 | 0 | 0 | 0 | 0 |
| deals/contract_solo_tri | 0 | 0 | 0.1754 | 0.281 | 0.3287 | 0.3092 | 0.1842 |
| deals/contract_tri | 0 | 0 | 0.02982 | 0.02094 | 0.003497 | 0.001727 | 0.001754 |
| deals/contract_valat | 0.9355 | - | - | - | - | - | - |
| bids/pass_share | 0.2937 | 0.6943 | 0.6706 | 0.6572 | 0.6587 | 0.5957 | 0.629 |
| deals/declarer_wins | 0 | 0.6851 | 0.7025 | 0.6963 | 0.6783 | 0.6459 | 0.6912 |
| deals/declarer_wins_berac | 0 | - | - | - | - | 0 | - |
| deals/declarer_wins_dve | - | 0.7002 | 0.6938 | 0.6657 | 0.6615 | 0.649 | 0.6972 |
| deals/declarer_wins_ena | - | 0.5536 | 0.6304 | 0.5932 | 0.5439 | 0.549 | 0.5769 |
| deals/declarer_wins_solo_brez | 0 | - | - | - | - | - | - |
| deals/declarer_wins_solo_dve | - | - | - | - | - | - | - |
| deals/declarer_wins_solo_ena | 0 | - | - | - | - | - | - |
| deals/declarer_wins_solo_tri | - | - | 0.73 | 0.7888 | 0.7447 | 0.7263 | 0.781 |
| deals/declarer_wins_tri | - | - | 0.9412 | 0.8333 | 1 | 1 | 1 |
| deals/declarer_wins_valat | 0 | - | - | - | - | - | - |
| round/announced_kralj_ultimo | 0 | 0 | 0.01053 | 0.001745 | 0.006993 | 0 | 0.001754 |
| round/announced_kralji | 0.001953 | 0.04602 | 0.08246 | 0.07679 | 0.1224 | 0.1019 | 0.07719 |
| round/announced_pagat_ultimo | 0.001953 | 0.04071 | 0.05439 | 0.06283 | 0.08916 | 0.07945 | 0.04035 |
| round/announced_trula | 0.001953 | 0.08142 | 0.1035 | 0.2286 | 0.1818 | 0.1848 | 0.1737 |
| round/announced_valat | 0.001953 | 0 | 0 | 0 | 0 | 0 | 0 |
| round/bonus_kontra | 0.001953 | 0.04602 | 0.09825 | 0.1169 | 0.1311 | 0.1364 | 0.1228 |
| round/decision_share | 0.3881 | 0.08176 | 0.08657 | 0.09046 | 0.09635 | 0.09553 | 0.0897 |
| round/decisions_per_seat_deal | 2.344 | 1.27 | 1.359 | 1.428 | 1.531 | 1.526 | 1.42 |
| round/game_kontra | 0.4668 | 0.1504 | 0.1035 | 0.1449 | 0.1748 | 0.1813 | 0.1825 |
| round/game_mort | 0.1875 | 0.00177 | 0 | 0.001745 | 0.001748 | 0 | 0 |
| round/game_none | 0.1152 | 0.8248 | 0.8526 | 0.7853 | 0.7552 | 0.7789 | 0.7825 |
| round/game_re | 0.05859 | 0.02124 | 0.04035 | 0.06457 | 0.06469 | 0.03454 | 0.02632 |
| round/game_sub | 0.1719 | 0.00177 | 0.003509 | 0.00349 | 0.003497 | 0.005181 | 0.008772 |
| deals/radelci_given | 4 | 0.1628 | 0.02807 | 0.006981 | 0 | 0.02763 | 0.02807 |
| deals/radelci_held | 0 | 0.3965 | 0.1 | 0.1169 | 0.07867 | 0.08463 | 0.0614 |
| aux/partner_accuracy | 0 | 0.8107 | 0.848 | 0.874 | 0.8886 | 0.9111 | 0.866 |
| aux/partner_guess | 0 | 0.7482 | 0.7613 | 0.7995 | 0.7997 | 0.8382 | 0.7877 |
| critic/explained_variance | 9.036e-05 | 0.2292 | 0.485 | 0.5322 | 0.4016 | 0.428 | 0.4766 |
| env/illegal_actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rollout/played | 12,372 | 35,123 | 35,837 | 36,306 | 36,377 | 36,853 | 36,073 |
| gpu/peak_memory_mib | 318 | 402 | 402 | 402 | 402 | 402 | 402 |
| gpu/peak_memory_reserved_mib | 430 | 606 | 606 | 606 | 606 | 606 | 606 |
| loss/total | 31.04 | 0.3844 | 0.2833 | 0.2871 | 0.311 | 0.3024 | 0.2836 |

### Transformer, seed 13

**Run `full-c-s2-transformer-20261201-234911`**

- log parts: 1; updates logged: 3000
- steps (decisions played): 107,027,320
- hours of logged updates: 5.98 (each part from its first logged update; its start-up and first update are not in it)
- decisions played per second: 4,972
- last checkpoint `checkpoint-003000.pt`, SHA-256 `fddbb0d98f58dbe4419c1ded5d3cc193e4bd3614a99ca926b3781edfa083c6b1`

| monitor | 1 | 500 | 1000 | 1500 | 2000 | 2500 | 3000 |
|---|---|---|---|---|---|---|---|
| entropy/bidding | 1.015 | 0.1888 | 0.2126 | 0.1917 | 0.243 | 0.17 | 0.2248 |
| entropy/contract choice | 0.1155 | 0.04916 | 0.03223 | 0.0349 | 0.02491 | 0.03015 | 0.05059 |
| entropy/king call | - | 0.5189 | 0.2969 | 0.3857 | 0.36 | 0.3845 | 0.3479 |
| entropy/talon pick | - | 1.003 | 0.7808 | 0.5817 | 0.4927 | 0.442 | 0.5614 |
| entropy/discard | - | 0.6095 | 0.6501 | 0.6859 | 0.605 | 0.588 | 0.6211 |
| entropy/announcements | 0.2742 | 0.31 | 0.2458 | 0.2023 | 0.2848 | 0.2818 | 0.2228 |
| entropy/play | 1.214 | 0.6855 | 0.582 | 0.5408 | 0.499 | 0.5488 | 0.5835 |
| entropy_weight/bidding | 0.01 | 0.0261 | 0.03741 | 0.01203 | 0.01421 | 0.02864 | 0.01636 |
| entropy_weight/contract choice | 0.01 | 0.01 | 0.01686 | 0.01 | 0.02359 | 0.1748 | 0.01444 |
| entropy_weight/king call | 0.01 | 0.03984 | 0.09493 | 0.124 | 0.1383 | 0.1627 | 0.1451 |
| entropy_weight/talon pick | 0.01 | 0.01 | 0.01 | 0.01 | 0.01057 | 0.03791 | 0.02945 |
| entropy_weight/discard | 0.01 | 0.0101 | 0.01 | 0.03534 | 0.01348 | 0.01496 | 0.01637 |
| entropy_weight/announcements | 0.01 | 0.055 | 0.1302 | 0.1205 | 0.08129 | 0.1185 | 0.1351 |
| entropy_weight/play | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 |
| deals/contract_berac | 0.01172 | - | - | - | - | - | - |
| deals/contract_dve | 0 | 0.7826 | 0.7954 | 0.1208 | 0.001789 | 0.001783 | 0 |
| deals/contract_ena | 0 | 0.1965 | 0.1779 | 0.7793 | 0.8962 | 0.6809 | 0.7386 |
| deals/contract_klop | - | - | 0.003559 | 0.001751 | - | - | - |
| deals/contract_solo_brez | 0.05664 | - | - | - | - | - | - |
| deals/contract_solo_dve | 0 | 0 | 0 | 0.07005 | 0.09839 | 0.008913 | 0.005263 |
| deals/contract_solo_ena | 0 | 0 | 0 | 0 | 0 | 0.001783 | 0 |
| deals/contract_solo_tri | 0 | 0 | 0 | 0 | 0 | 0.3066 | 0.2561 |
| deals/contract_tri | 0 | 0.02087 | 0.02313 | 0.02802 | 0.003578 | 0 | 0 |
| deals/contract_valat | 0.9316 | - | - | - | - | - | - |
| bids/pass_share | 0.2919 | 0.6667 | 0.6754 | 0.6022 | 0.6319 | 0.6349 | 0.5961 |
| deals/declarer_wins | 0.003906 | 0.6748 | 0.6929 | 0.6684 | 0.653 | 0.7184 | 0.6719 |
| deals/declarer_wins_berac | 0 | - | - | - | - | - | - |
| deals/declarer_wins_dve | - | 0.6778 | 0.698 | 0.8841 | 1 | 0 | - |
| deals/declarer_wins_ena | - | 0.646 | 0.63 | 0.618 | 0.6387 | 0.699 | 0.6081 |
| deals/declarer_wins_solo_brez | 0.06897 | - | - | - | - | - | - |
| deals/declarer_wins_solo_dve | - | - | - | 0.75 | 0.7636 | 0.8 | 0.3333 |
| deals/declarer_wins_solo_ena | - | - | - | - | - | 1 | - |
| deals/declarer_wins_solo_tri | - | - | - | - | - | 0.7616 | 0.863 |
| deals/declarer_wins_tri | - | 0.8333 | 1 | 0.9375 | 1 | - | - |
| deals/declarer_wins_valat | 0 | - | - | - | - | - | - |
| round/announced_kralj_ultimo | 0 | 0 | 0.001779 | 0.007005 | 0.001789 | 0.005348 | 0 |
| round/announced_kralji | 0 | 0.09565 | 0.06584 | 0.02452 | 0.0483 | 0.1034 | 0.05965 |
| round/announced_pagat_ultimo | 0 | 0.1965 | 0.02313 | 0.02627 | 0.06082 | 0.07665 | 0.07368 |
| round/announced_trula | 0 | 0.2661 | 0.1584 | 0.1961 | 0.2522 | 0.2086 | 0.1333 |
| round/announced_valat | 0 | 0.003478 | 0 | 0 | 0 | 0 | 0 |
| round/bonus_kontra | 0 | 0.1443 | 0.09964 | 0.1033 | 0.1449 | 0.1515 | 0.0614 |
| round/decision_share | 0.384 | 0.1053 | 0.08627 | 0.08706 | 0.09934 | 0.09281 | 0.08195 |
| round/decisions_per_seat_deal | 2.327 | 1.686 | 1.351 | 1.366 | 1.565 | 1.46 | 1.278 |
| round/game_kontra | 0.4688 | 0.1913 | 0.1512 | 0.1751 | 0.1807 | 0.1373 | 0.1035 |
| round/game_mort | 0.1797 | 0.003478 | 0.001779 | 0 | 0 | 0.003565 | 0 |
| round/game_none | 0.1074 | 0.7878 | 0.8185 | 0.8126 | 0.7442 | 0.8431 | 0.8754 |
| round/game_re | 0.06836 | 0.01043 | 0.02491 | 0.01226 | 0.0644 | 0.01426 | 0.01754 |
| round/game_sub | 0.1758 | 0.006957 | 0.003559 | 0 | 0.01073 | 0.001783 | 0.003509 |
| deals/radelci_given | 4 | 0.02087 | 0.02847 | 0.007005 | 0.007156 | 0.00713 | 0 |
| deals/radelci_held | 0 | 0.1113 | 0.1744 | 0.08406 | 0.07335 | 0.05526 | 0.0193 |
| aux/partner_accuracy | 0 | 0.9102 | 0.9001 | 0.9252 | 0.9244 | 0.9262 | 0.9381 |
| aux/partner_guess | 0 | 0.8646 | 0.8428 | 0.8305 | 0.8426 | 0.8114 | 0.8029 |
| critic/explained_variance | -2.086e-05 | -0.03012 | 0.5279 | 0.5166 | 0.3489 | 0.515 | 0.6141 |
| env/illegal_actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| rollout/played | 12,413 | 36,798 | 35,226 | 35,726 | 35,228 | 35,313 | 35,552 |
| gpu/peak_memory_mib | 1,659 | 2,719 | 2,814 | 2,814 | 2,814 | 2,814 | 2,814 |
| gpu/peak_memory_reserved_mib | 2,118 | 4,598 | 4,598 | 4,598 | 4,598 | 4,598 | 4,598 |
| loss/total | 29.57 | 0.7916 | 0.2516 | 0.2609 | 0.3713 | 0.275 | 0.2253 |

## 2026-12-02 — spec 012, the second seeds and the end of the chain (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11i)

**Done:** the second seeds ran and were evaluated; the chain ended at 05:56. Spec 012 is done but for criterion 27, the choice of the released checkpoint (Batch 28). `app` workflow fixed: a test of 300 positions ran 5.2 s on the GitHub runner, over Vitest's 5 s; it has its own limit now (`8bf3ea5`).
- `full-c-s2-mlp-20261201-222145`: 22:21 to 23:46, 3,000 updates, 107,566,345 steps, 1.40 hours, 0 illegal actions. SHA-256 `0e9d2d3d794df63a434c92e55a179bf880f5d493658b66f85c56dbe5d2f076fc`.
- `full-c-s2-transformer-20261201-234911`: 23:49 to 05:48, 3,000 updates, 107,027,320 steps, 5.98 hours, 0 illegal actions. SHA-256 `fddbb0d98f58dbe4419c1ded5d3cc193e4bd3614a99ca926b3781edfa083c6b1`.
- Both ran on commit `816cd65`, whose training code and module are those of `6748bb8`.
**Measurements:** against `rule-v0`, 10,000 deals: transformer 13 h +0.010 (+0.004 to +0.016), ahead; MLP 13 h −0.007, behind. Transformer 13 is behind both MLPs on 2,000 deals (h −0.040, −0.044); transformer 12 shows no difference from transformer 13 or MLP 13. All four rose from update 2,000 to 3,000; from 2,500 only the seed-13 runs still rose. Details in the spec.
**Broken:** nothing.
**Next:** Batch 28 (release, the reading of G4, the next step, the deal counts). The phone run of spec 019, criterion 61.

## 2026-12-02 — Pages on; spec 019 stage (e) (session 3 and side session `spec-019-app`, claude-opus-5-5; ai-log rows 11g, 11h)

**Done:** GitHub Pages switched on with GitHub Actions as the source (D182); the seven local commits pushed (`071e2e7`). Spec 019 stage (e) built by the side session: the table in every state, the deal result, the session with radelci and the −70 settlement, IndexedDB storage and "Nadaljuj". One answer of the user during the stage: one-tap buttons in the round of announcements (D183). The main session ran the checks again and committed the stage. The manual phone script `docs/manual-tests/019-play.md` went in with `816cd65` by accident of a `git add docs`; its content is final.
**Measurements:** 27 + 2 native tests, 120 unit tests, 36 browser runs (Chromium and WebKit, 6.9 minutes) pass; the `.wasm` is 302,422 bytes (110,799 gzipped). Enabled controls equal the legal set on 300 positions; 20 reloads per browser give back the same table; a whole deal plays offline.
**Broken:** criterion 34 is checked on 10 deals, not 100, until stage (f). A one-row hand of 12 cards is checked by the layout calculation, not on screen. Picked but unconfirmed discards go back to the hand after a reload.
Later: stage (f) of spec 019, all but criterion 61. 20 sessions of 5 deals pass in Chromium and WebKit; 14 component tests on 15 stored positions; 20 wrong behaviours, each caught by its named test; Lighthouse on the Pages build (mobile, CPU ×4) performance 98, accessibility 100, interactive at 1.9 s; "Začni" usable at 2.7 s on slow 4G. The main session ran the unit tests (134), the Chromium browser runs (38) and the card check again; the WebKit run (about 38 minutes) was not repeated here.
**Next:** the user's phone run of criterion 61 (`docs/manual-tests/019-play.md`); then spec 019 is done. The app workflow now runs the WebKit sessions on every app push, about 40 minutes more. The second seeds of spec 012 end about 06:00.

## 2026-12-01 — spec 012, the first pair: run log (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11g)

**Done:** the first pair of spec 012 ran in the chain `src/train/runs/s012/chain.sh`: three free GPU readings before each run, no stop, no resume. Configs `full-c-mlp.toml` and `full-c-transformer.toml`, seed 12, commit `6748bb8`, module `0b92f566a760ceef`. Then the evaluations of criteria 21 to 24. The second seeds started after it.
- `full-c-mlp-20261201-144306`: 14:43 to 16:02, 3,000 updates, 107,517,411 steps, 1.33 hours of updates, 22,530 decisions per second, 0 illegal actions. Last checkpoint SHA-256 `e4e896b0ba48b725433456e419df1a30269aea293f1e8bf3bb1d34a682cbbcb8`.
- `full-c-transformer-20261201-160545`: 16:05 to 22:09, 3,000 updates, 107,410,293 steps, 6.07 hours of updates, 4,919 decisions per second, 0 illegal actions, peak reserved 4,490 MiB. Last checkpoint SHA-256 `228704277b95ff05c55e2ce479b8b178ce77743d510f4292e2107a0e019d1016`.
**Measurements:** against `rule-v0`, 10,000 deals in eight seatings: MLP h −0.024 (−0.029 to −0.019), behind; transformer h +0.004 (−0.002 to +0.010), no difference shown. G4 is not met. Both still improve at update 3,000. The transformer is ahead of the MLP: h +0.011 (+0.004 to +0.019). Spread between the two networks: sd of h 0.387, so 230 deals for a half-width of 0.05. The monitors and all evaluations are in the spec's Results.
**Broken:** nothing.
**Next:** the second seeds (about 8 hours) and their comparisons; then the batch on what follows G4 (D179 F).

## 2026-12-01 — spec 019 stages (b) and (c) (side session `spec-019-app`, claude-opus-5-5; committed by session 3; ai-log rows 11g, 11h)

**Done:** Batch 27 answered (D180); spec 019 approved; `wasm-bindgen` 0.2.130 pinned. The side session built stage (b), the 54 cards from one script, and stage (c), the app shell: tokens, fonts, i18n, Home, Settings, the PWA and the workflow `app.yml`. Four answers of the user during the build are D181. The main session ran the tests again and committed the two stages.
**Measurements:** cards: `generate.py --check` OK, 25 tests. App: lint, type check and style check clean; 61 unit tests; 18 browser runs (Chromium and WebKit) pass on this PC.
**Broken:** `app.yml` has not run on GitHub yet; its deploy job needs GitHub Pages switched on (open point I, the user's yes). `npm audit` lists 7 moderate advisories in build tools; their fix would downgrade vite-plugin-pwa, so they stay.
Later the same evening: stages (a) and (d), the crate `tarok-wasm` in `src/app/engine-wasm` with the engine and the bots. The main session ran its checks again: 26 native tests and 2 golden tests, clippy clean natively and for wasm32, the module built (300,906 bytes, 110,319 gzipped), 71 unit tests (9 load the module in Node), 18 browser runs. Parity of native and WASM on 1,000 random deals and 200 deals with each bot; the information rule held on 13,674 swapped views. No file under `src/engine`, `src/bots` or `src/train` changed. The root README has the install commands now.
**Next:** the Pages switch, then the push; stage (e), the table, in the side session.

## 2026-12-01 — spec 012 runs started; spec 019 aligned (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11g)

**Done:** stage (d) of spec 012 passed (`6748bb8`). The run chain started at 14:43 as a detached script (`src/train/runs/s012/chain.sh`, untracked): the MLP, the transformer, their evaluations, the pair, then the second seeds. Spec 019 aligned with the built crate `tarok-bots`: the bot section rewritten, criteria 1, 2, 6, 8, 33 and 49 changed, open point J added (Batch 27). Spec 020's text names the bots crate too.
**Measurements:** the MLP run ended at 16:02: 3,000 updates, 107.5 million decisions in 1.33 hours (22,530 per second), 0 illegal actions. At update 3,000 dve 52%, solo tri 25%, ena 22%; the declarer wins 68%. The transformer started at 16:05. (An estimate written here, about 12 s per update, was wrong: the logs show 7.1 to 7.3 s per update.)
**Broken:** the first launch of the chain had no Unix tools on its PATH; its wait loop spun for seconds and was stopped before any GPU work. The review of the 019 alignment found that open point J's first reason used flow B numbers; rewritten with spec 011's flow C numbers.
**Next:** Batch 27. The transformer run then; it ended at 22:09, not about 02:30 as estimated here. Then the evaluations and the second seeds.

## 2026-12-01 — spec 012 approved; stages (a) to (c) built (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11f)

**Done:** Batch 26 answered "All recommended" (D179); spec 012 approved. Stages (a) to (c) and the configs of stage (e) built, tests first. The binding compiles the bots in (`tarok_env.Bots`, `deal_facts`) and its fingerprint counts `src/bots`. `evaluate.py --seatings 8` plays the eight seatings of D25 and decides by h (D158). Two monitors (`deals/declarer_wins_<contract>`, `bids/pass_share`), the run log script `full_report.py`, the four `full-c-*` configs. Details in the spec's Results.
**Measurements:** with `rule-v0` against `random` (seed 1101) and against `silent-random` (seed 1102), the Python match gives the arena's entries, rewards, contracts and declarers of all 16,000 games of each to the digit, and its statistics within 1e-12. 424 tests pass (`pytest -m "not slow"`), the bots crate's and the binding's tests too.
**Broken:** nothing known. The module was rebuilt (`SOURCE_HASH` `0b92f566a760ceef`); checkpoints made before keep their old fingerprint, so an evaluation of them warns.
**Next:** stage (d), the short check on the GPU, then the runs of the first pair: the MLP first, then the transformer. Spec 019's criteria are asked while the runs train (D173).

## 2026-12-01 — spec 012 drafted (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11e)

**Done:** spec 012, the first full training run, drafted with 30 criteria in seven stages: the bots in the binding, eight seatings in `evaluate.py`, a monitor and a report, a short check, the runs, the evaluations, the release. Six open points and the criteria are Batch 26. An Opus review pass over the draft found 16 points, all taken in. The main ones: the arena's rewards are the engine's 32-bit ones; two evaluation files would have had one name; open point E now follows spec 020's weight format (D177); spec 020 waits until this spec's evaluations are done (reading 5). The progress entry of spec 021 had lost a backslash in `tools
eport_data.py`; fixed.
**Measurements:** none. The time table in the spec is estimated from the flow C check (10.5 s and 1.8 s per update).
**Broken:** nothing.
**Next:** Batch 26. After approval: stages (a) to (c) in the main session, then the GPU runs. Spec 019's criteria are asked while the runs train (D173); its "Not touched" list gets `src/bots` then.

## 2026-11-30 — spec 021: report skeleton (side session `spec-021-report-skeleton`, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11d)

**Done:** spec 021, built in a side session (D173, D109) and committed by the main session. `report/` holds the template with nine section files, each naming the course requirements it covers. `tools/report_data.py` writes the generated parts (models and dates from the AI log, counts from the decisions, specs and commits, the goals from the README). `tools/check_report.py` checks the coverage (`--skeleton` in CI, `--final` at the end). `tools/build_report.py` builds the PDF; the `report` workflow builds it in CI and keeps it as an artifact.
**Measurements:** the PDF builds in 1.2 to 1.8 s on this PC (3 pages). 92 tests. 31 wrong changes in the tools and 12 in the report files, all caught.
**Broken:** nothing known. Criterion 19 (the CI build) is checked by the first push. A reading on criterion 15: each generated file names the commit it counted up to, so the counts lag the history by the commits since the last run.
**Next:** every session that edits the AI log, the decisions, a spec status line or the README goals must run `python tools\report_data.py` before its commit, or the check fails. Whether to add that step to the session routine (D78, `CLAUDE.md`) is the user's call.

## 2026-11-30 — spec 011: bots and arena (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11c)

**Done:** spec 011. A new crate `tarok-bots` in `src/bots`: `random`, `silent-random`, the rule bot v0 (34 lines) and the duplicate arena in eight seatings, with a CLI and a CI workflow `bots.yml`. A bot sees only a `BotView`; a source scan and a swap test of hidden cards check it. No file under `src/engine` or `src/train` changed.
**Measurements (the build plan's done-when):** the rule bot beats random on 1,000 deals, seed 1101: h +26.91 (+25.84 to +27.97); and silent-random, seed 1102: h +6.35 (+6.18 to +6.52). Spread, seed 1103, 10,000 deals: one seat's reward per game has sd 0.656 (33 points) with the rule bot in all four seats and 44.4 (2,220 points) with random in all four seats; sd of h is 16.6 for rule-v0 vs random and 21.0 for random vs random. A 95% half-width of 0.05 reward needs 662 deals for one rule-bot seat, 421,007 for h against random. Details in the spec's Results.
**Checks:** `cargo test` (all features and without the arena), fmt, clippy. 13 wrong changes, 13 caught.
**Broken:** nothing. Deviation: the rule bot's code came before its line tests (D73); the tests were written from the spec text. Readings 8 to 11 and the term "Unseen" go to the user; reading 9 fills a gap in line 33. An Opus review pass found no line that departs from its text; its smaller points are fixed.
**Next:** spec 012 (first full training run) needs a draft; its Python access to the bots is D174 B. Spec 021 waits for its side session; spec 019 after 011.

## 2026-11-30 — Batch 25: the four drafts (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11c)

**Done:** the drafts of specs 011, 019, 020 and 021 read side by side and put to the user as Batch 25; answered "All recommended" (D173–D177). Spec 011 and spec 021 are approved. Specs 019 and 020 have their open points answered; their criteria are asked when each is next. Found: spec 019 assumed the bots inside the engine with the whole game, against spec 011's own crate and `BotView`; 019 lacked the user actions for the WASM tools (added); 020's forward pass changes the engine's sources, so it runs between GPU runs. The README stack table now lists Opus 5.5.
**Measurements:** none.
**Broken:** nothing.
**Next:** spec 011 in the main session; spec 021 in a side session.

## 2026-11-30 — spec 010 criterion 61: the training check on flow C (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11b)

**Done:** spec 010 is done. Two runs of 200 aligned updates on flow C (D166, D169). A fix first: the rollout's sum check follows D171 (`a3b3cb9`).
**Run log (D79):**
- `check-c-mlp.toml`: run `check-c-mlp-20261130-120907`, seed 8, commit `a3b3cb9`, 12:09 to 12:15, 358 s, ended normally. 6,825,595 decisions, 0 illegal actions.
- `check-c-transformer.toml`: run `check-c-transformer-20261130-121509`, seed 8, commit `a3b3cb9`, 12:15 to 12:50, 2,103 s, ended normally. 6,896,225 decisions, 0 illegal actions. Peak reserved 4,488 MiB under the limit of 5,000.
- A first start of both at about 12:06 stopped at the first deals on the old sum check; logs kept outside the repo.
**Measurements:** see the spec's Results. Klop falls from 23% (MLP) and valat from 37% (transformer) to near zero within 100 updates; both networks end on dve (95% MLP, 86% transformer). Radelci given per deal fall from 3.7 to under 0.2.
**Broken:** nothing in the runs. The sum check they ran under (`a3b3cb9`) was ten times looser than the encoding bound; `bc37ecf` fixed it after CI found it, and 40 MLP updates ran clean under the fix. The bounds of the slow test of spec 015 c15 were set again from flow C afterwards (D172): sign 0.55, clipped 1.15.
**Next:** the batches of the drafts 011, 019, 020, 021; spec 011, then 012.

## 2026-11-30 — spec 010: Batch 24 and criteria 46 to 60 (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11b)

**Done:** Batch 24 answered (D168–D171, all as recommended). Odprti berač and barvni valat built behind one switch, `Rules::extra_contracts`, off by default: tests first from the criteria, then the code. The Default game is unchanged (golden record equal, engine stays 0.4.0). The trainer logs the radelci per deal (`deals/radelci_given`, `deals/radelci_held`). The configs of the training check: `check-c-mlp.toml`, `check-c-transformer.toml`. Details in the spec's Results.
**Measurements:** `cargo test` 287 tests pass. Wrong rules for criteria 47 to 58: 25 of 27 caught in the first run; two tests added; then 27 of 27. The slow GPU test of spec 015 c15 fails since engine 0.4.0: offsets on flow C are sign +0.14 to +0.22, clipped +0.32 to +0.45 (20 seeds), above its flow B bounds 0.12 and 0.25.
**Broken:** that slow test (not in CI); its bounds go to the user.
**Next:** criterion 61, the training check (200 aligned updates per network on flow C), when the GPU is free; then the batches of the drafts 011, 019, 020, 021.

## 2026-11-30 — spec 010, deal flow C: criteria 1 to 45 built (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11)

**Done:** the engine plays every contract of the Default preset: klop, berač, solo brez and valat as a contract, kontra on the game in those, radelci (D160 to D166). `tarok-engine` 0.4.0. The binding and the trainer follow: radelci in the environment state, `finished_contracts`, `play_deal` with radelci, `possible_places` and `deal_stats` for flow C. Details and every criterion in the spec's Results.
**Checks:** `cargo test` 270 tests (255 without `vecenv`), clippy and fmt clean on the engine and the binding; `pytest -m "not slow"` 386 tests. A second scorer written by a separate agent from the criteria agrees on 10,000 deals. 39 wrong rules, 39 caught. An Opus review pass: five findings and four small ones, all fixed.
**Measurements:** none (no GPU run). Random legal play on the whole ladder: klop 37%, valat 17%, solo brez 11% of deals; a valat usually ends at trick 1.
**Broken:** nothing. Deviations: the tests came after the code (against D73); the rounding bound of `docs/encoding.md` names the largest part too (amends D147, 1 a; Batch 24); reading 9 added (Batch 24).
**Parallel:** four sessions drafted specs 011 (bots and arena), 019 (app shell and Play), 020 (forward pass and WASM) and 021 (report skeleton), at the user's word ("lets in parallel start on the rest of the project"). Drafts only, uncommitted, for the user's approval.
**Next:** Batch 24; criteria 46 to 61 of spec 010 once approved; the four drafts.

## 2026-11-29 — spec 010, deal flow C: plan (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 11)

**Done:** Spec 010 drafted with 45 criteria and seven open points (Batch 23). The user answered and approved the criteria (D160–D167). Criteria 46 to 61 drafted: odprti berač and barvni valat, built now and pinned off (D165), and the training check (D166). An Opus review pass over the planning diff found 24 points; all are fixed or answered in the files.
**Source check:** a web-fetch subagent read `https://www.pagat.com/tarot/sltarok.html` on 2026-11-29 (HTTP 200, the whole page). Quotes used in the spec, each from the page:
- Klop: "If any player wins or loses, then only the the winners and losers score." The talon: "a card is turned up from the top of the talon and added to the trick as a "gift"".
- Lead: "from beggar upwards, the declarer leads to the first trick."
- Solo brez: "The talon (unrevealed) goes to the opposition." Mond: "In "solo without", the declarer does not suffer any penalty if the mond is in the talon."
- Radelci: given when "a klop is played", "a contract of beggar or higher is played", "any kind of valat is won or lost". Doubling: "the declarer's score (and that of the declarer's partner if any) for the cuerrent hand are doubled". Klop: "Any player with an uncancelled radl who wins a klop scores double (140) and cancels a radl."
- Odprti berač: "After the first trick is played, the declarer arranges all his cards face up on the table". Barvni valat: "the trumps do not win - the trick is won by the highest card of the suit led."
- Not on the page: kontra in berač, solo brez and valat brez; whether berač or valat stop early; the partner's own radelc; how often two radelci double.
**Measurements:** none.
**Broken:** nothing.
**Next:** build stages (a) to (d) of spec 010 on `main`; the user's approval of criteria 46 to 61.

## 2026-11-29 — spec 016, aligned updates (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 10c)

**Done:** spec 016 in the `train-env` session; verified and committed by the main session (`6638de1` code, `7984c47` configs, `7b02ae9` CI fix). The key `[ppo] collection` takes `"rolling"` or `"aligned"`. Aligned plays one deal per table per round, holds finished tables and drops nothing at an update. A round that does not end in 512 steps stops the run. The user changed the comparison rule (D158) and chose aligned for later runs of both networks (D159).
**Run log** (D79; seed 8, 200 updates, GPU; folders under `src/train/runs/s016/`):
- 2026-11-28 03:21 to 03:28, `smoke-b-mlp.toml` (rolling): 380 s. Not disturbed. `rolling-mlp-1`.
- 2026-11-28 03:33 to 03:39, `aligned-mlp.toml`: 354 s. Not disturbed. `aligned-mlp-1`.
- 2026-11-28 03:44, `smoke-b-transformer.toml`: stopped at update 117, CUDA error "misaligned address" (D156). Attempt 2 stopped for a render.
- 2026-11-28 12:29 to 13:02, `smoke-b-transformer.toml`, attempt 3: 2,006 s. Not disturbed. `rolling-transformer-3`.
- 2026-11-28 14:42, `aligned-transformer.toml`: stopped in update 79, CUDA error "unspecified launch failure". Attempts 1 and 2 stopped for renders.
- 2026-11-28 17:19 to 17:53, the same with `CUDA_LAUNCH_BLOCKING=1` (D156): 200 updates clean; speed not used.
- 2026-11-29 05:51 to 06:17, `aligned-transformer.toml`, attempt 9 (D157; 4 to 8 stopped for renders): 1,510 s. Not disturbed. `aligned-transformer-9`.
- 2026-11-29 06:27 to 06:44, the four evaluations, 2,000 deals, seed 5151.
**Measurements:**
- Median seconds per update, updates 101 to 200: transformer 9.78 rolling, 7.49 aligned (23.4% lower; gate 10%); MLP 1.87 and 1.74 (6.8% lower).
- Decisions trained on: 48% of those played with rolling, 91% with aligned (100% of the current network's seats).
- Update 200 against update 200, half the difference paired: transformer +0.151 (+0.121 to +0.181), aligned ahead; MLP −0.001 (−0.029 to +0.027), no gap. A lone seat among three of the other mode scores about 0.055 less in both networks (the half sum), so the MLP failed the old rule; D158 changed the rule.
- Tests: `test_spec016` 58 passed; CPU suite 379 passed, 14 skipped (CUDA hidden); GPU suite 14 passed (before the CPU-side held-table check); 15 of 15 wrong changes caught.
**Broken or open:** the GPU logs a "Misaligned Address" fault on one SM now and then (Windows event 13 of `nvlddmkm`; also twice on 2026-11-24 with no training). Each costs a rerun; a driver update or a card test is the user's call. CI does not run criterion 2's reference test: its numbers are bound to this PC's CPU (marker `machine`).
**Next:** specs 010, 011, 012.

## 2026-11-27 — spec 018, the first runs on flow B (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log rows 10, 10c)

**Done:** spec 018 in the `train-env` session; verified and committed by the main session (`41c6f29` code, `453885c` configs). The transformer ran out of memory in update 3; the user chose to free the acting cache during the update step (Batch 22, D155). That alone was enough; `update_batch` and the limit were not changed.
**Run log** (D79):
- 2026-11-25 21:20 to 21:27, `smoke-b-mlp.toml`, engine 0.3.0, GPU: 200 updates in 419 s, 32,900 decisions played per second. Not disturbed. Folder `smoke-b-mlp-20261125-212012`. Valat in 0.1% of deals, mean reward size 1.21 (updates 151 to 200).
- 2026-11-25 21:27, `smoke-b-transformer.toml`: out of memory in update 3. The acting cache, 2,080 MiB, stayed allocated through the update step. Stopped (criterion 13).
- 2026-11-27 01:13 to 01:26, the same config after D155 (a): disturbed by a video render, stopped after 54 updates. Peak 2,871 MiB. Kept as the memory record only.
- 2026-11-27 02:22 to 02:56, the same config: 200 updates in 2,062 s, 6,845 decisions played per second. Not disturbed. Peak 2,871 MiB, reserved 4,766 MiB. Folder `smoke-b-transformer-20261127-022207`. Valat in 0.3% of deals, mean reward size 1.37.
**Measurements** (2,000 deals in four seatings each; 95% intervals):
- Against the silent random opponent: MLP +0.874 (+0.863 to +0.885); transformer +0.713 (+0.703 to +0.723). Untrained: −2.37 and −2.43.
- Against random play: MLP +8.13 (+7.36 to +8.89); transformer +8.79 (+7.98 to +9.59). Too wide to compare networks: ±0.1 would need about 116,000 to 129,000 deals.
- Update 200 against update 100 (D153): MLP +0.079 and −0.084, both intervals off zero, so a lead; half the difference +0.081 (+0.046 to +0.116). Transformer +0.066 and −0.097, both intervals include zero, so no lead by the old rule; half the difference +0.082 (+0.020 to +0.144).
- The valat flood ends by itself in both networks (criterion 19): under 5% of deals from update 8 (MLP) and 14 (transformer).
- Tests: 321 passed and 14 skipped with CUDA hidden; 14 GPU tests passed on a clean card; 14 of 14 wrong changes caught, and the 2 of D155.
**Broken or open:** a video render of another project takes 1 to 5 GB of the GPU at night in bursts; timed runs wait for two free readings. Criterion 10 has one stated exception: the transformer config's memory limit.
**Next:** spec 016 (aligned updates); then specs 010, 011, 012.

## 2026-11-25 — spec 009 merged (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log row 10)

**Done:** the `engine-core` session fixed the six points of the review of stage (d) and two more faults it found while checking them (`af92922`, Results `11d071e`; by its report 260 CPU and 14 GPU tests in the worktree's environment). The checks of pull request 1 on `11d071e` were green (engine twice, pytest-cpu, repo-checks). Merged by the main session on the user's word (D154) as `8a65214`, a merge commit with trailers; `check_trailers.py` and `check_skeleton.py` pass; pull request 1 shows merged. Spec 009 is done.
**Broken or open:** the shared `.venv` still holds the engine 0.2.0 until the `engine-core` session rebuilds it; every engine run stops at the stale-module check until then. The worktree `.worktrees/spec-009` and its environment are still on disk.
**Next:** the rebuild and the test suites in the shared `.venv`; then spec 018 (first runs on flow B) in the `train-env` session; then spec 016.

## 2026-11-25 — spec 009, stage (d) done on the branch; its Fable review (session 3, Claude Code 2.1.306, claude-opus-5-5; ai-log rows 10, 10a, 10b)

**Done:** the `engine-core` session finished stage (d) of spec 009 in its own virtual environment in the worktree: the hold flag in `EngineEnv.step`, the engine version in checkpoints with the guard of criterion 53, the earlier Python tests that had to change, a smoke run of `smoke-a-ci.toml` with the round in play, benchmarks on a quiet machine. Branch `spec-009` at `8c41543`, pull request 1 to `main`, not merged. Two of its commits were made on Fable 5.2, two on Opus 5.5 (D152). The user answered Batch 21 and confirmed B20-2 (D153).
**Review** (separate agent on Fable 5.2, over `208857a`, `1e8292f`, `f76a46c`, `ee0ff45`, `f24389c`): no rule defect and no blocking defect. A merge of the branch into `main` at `97a3807` in a scratch clone is clean; `cargo test` on it 241 passed; the PR's `train` run on the merge ref 242 passed. Findings sent to the `engine-core` session to fix before the merge: a widened bound in a GPU test of spec 015 that no longer guards anything; every existing config trains flow B after the merge with no word, and run files do not name the engine version; results of the two engine versions can be mixed in two places; the Results text of criteria 45 to 47; two loosened assertions; the checkpoint guard reads the version string only.
**Found, for later specs:** on flow B, 2,000 deals give a 95% interval about 2.8 wide for a network against itself (under 0.2 on flow A): near-random networks cannot be told apart with that many deals. For spec 018. The mock environment has no hold flag: spec 016, criterion 12.
**Next:** the fixes on the branch, the PR's checks, the user's word on the merge.

## 2026-11-25 — spec 017, the trial of the lower entropy limit: run log (session `train-env`; verified by the main session; ai-log rows 8b, 10, 10a)

**Configs:** `src/train/configs/trial-floor-base-mlp.toml`, `-s15`, `-s16` (lower limit 0.01), `trial-floor-low-mlp.toml`, `-s15`, `-s16` and `trial-floor-low-transformer.toml` (0.001; the transformer with `gpu_memory_limit_mib = 5000`, D150). Each differs from its `long-a-*.toml` only in name, seed, updates (500), time limit and the two keys named (checked key by key by a test and by the review). The transformer's base arm is checkpoint 500 of `long-a-transformer-20261124-011623` (spec 014, commit `67c425b`, no memory limit).
**Runs:** on 2026-11-24, commits `579e3e6` and `c8c9b56` with the spec's uncommitted files; six MLP runs 19:14 to 20:45 (852 to 1,087 s each), the transformer run 20:47 to 21:58 (4,295 s); evaluations at 20:45 and 21:58, a second set with seed 5252 on 25 November. Every run reached 500 updates; no illegal action; loop checks clean. All seven new runs are disturbed by criterion 5: a video render of another project of the user's held 3 to 5 GB of the card in bursts. Their speed is not used.
**Numbers** (read again by the main session from the run files):
- Play entropy at update 500, base against trial arm: MLP seed 14 0.485 / 0.265, seed 15 0.421 / 0.247, seed 16 0.486 / 0.264; transformer 0.515 / 0.373. Target 0.25. The transformer's trial weight sat at 0.001 to the end.
- Against random legal play (seed 2008): all eight update-500 checkpoints between +0.595 and +0.607.
- Trial against base, one seat among three, seed 5151 (both directions): MLP seed 14 −0.065 and −0.004, seed 15 −0.020 and −0.054, seed 16 −0.003 and +0.002; transformer −0.041 and −0.025. Base against base: −0.103 to +0.004.
- Reading by the rule of criterion 14, applied by the main session on its own: no difference shown, for both networks. Recommendation by criterion 15: 0.01 stays.
**Found:**
- The single seat of a one-against-three comparison between two different runs tends to lose: half the sum of the two directions is 0.03 to 0.06 under zero in six of seven pairs. Within one run there is no such loss (a small gain, +0.011, for the transformer's 2,000 against 200). The reading of earlier numbers: comparisons within one run stand; the transformer-against-MLP pair of spec 015 shows a lead of +0.038 (0.026 to 0.050) by half the difference only if the handicap is the same in both directions, which is least likely for that pair. Cause not measured.
- GPU runs do not repeat bit for bit: the MLP run of spec 014 is a same-seed copy of the base arm of seed 14, equal to update 15, with an "ena" share of 72.6% against 56.6% at update 500.
**Review:** a separate agent (Fable 5.2) found every number in the tables right and fourteen points in the prose, the intervals (now paired over the deals) and the scripts; all fixed by the `train-env` session on Opus 5.5 before the commit.
**Tests:** `test_spec017.py` 23 passed (main session, CPU); the not-slow suite with the GPU 245 passed (`train-env`). The timing tests `test_c20` of spec 006 and `test_c10` of spec 008 fail now and then under load and pass alone.
**Broken or open:** the questions of Batch 21 (the limit, the measure for comparing runs, several seeds per network). The copy of the engine module 0.2.0 is kept in `src/train/runs/engine-0.2.0-module` (untracked) so that these checkpoints can still be evaluated on flow A.
**Next:** stage (d) of spec 009 in the `engine-core` session, then its review and merge; specs 018 and 016.

## 2026-11-25 — after a usage-limit stop: D150 built, Batch 20 answered, spec 017's runs ended (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 9)

**Done:** the user answered Batch 19 (D150, evening of 24 November) and Batch 20 (D151). The `engine-core` session built D150 on the branch `spec-009` (`d2e4c1b`; by its report 235 tests, 71 planted wrong rules caught, the `engine` workflow green). While checking it found that case (iii) of D148 was no longer true next to D150 and corrected it, and that "two seats shown as opponents, so the third is the partner" does not follow. A second separate review pass over the code that works out the public sides was ordered. The usage limit stopped the `train-env` session and that review at about 21:00; both are resumed today.
**Spec 017, state from the files, not yet the Results:** all seven runs reached 500 updates (six MLP runs between 19:14 and 20:45, the transformer run from 20:47), and the evaluations finished.
**Found:** the program that took 3 to 5 GB of the card in bursts is a headless browser started by a video render of another project of the user's on this PC. A watcher of the main session saw it at 21:15 to 21:21, during the transformer run. It probably also was the "other program" of the runs of spec 014 and of the first measurement of spec 015, which had been put down to Blender.
**Broken or open:**
- All six MLP runs of spec 017 are disturbed in speed; their checkpoints are used (criterion 5).
- The limit of spec 015 does not protect a run against another program on the card.
- A seat shown as an opponent that has announced nothing is not in the state vector, which is all the MLP control reads. For the training spec of flow B.
**Next:** the Results of spec 017, verification, review pass, commit. Then the rebuild of the binding (stage (d) of spec 009), the review findings, the merge. Then specs 018 and 016.

## 2026-11-24 — spec 015 committed; spec 017 started (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log rows 8, 8b, 8d)

**Done:** the `train-env` session fixed the eight points of the review, tests first (23 new tests failed on the code as it was). The defect: one generator per network for the whole evaluation; on the reviewer's recipe the correlation of deal values across chunks fell from +0.72 to −0.005, and `test_c15` now checks the control over 20 seeds. Checked by the main session: the not-slow suite with the GPU on the fixed code, 222 passed; the table of the twelve pairs rerun from the fixed code (all overlap the scratch intervals and those of the code before the fix; the largest correlation across chunks is 0.042). Committed as `65cc565` (code, tests, configs, README, Results) and pushed; `ci`, `engine` and `train` are green on it. Spec 015 is done.
**Measurements of spec 015 (details in its Results):**
- The transformer's excess memory sits in Windows shared GPU memory and starts at an allocator size of about 5,400 MiB.
- With `gpu_memory_limit_mib = 5000`, 200 updates of `smoke-a-transformer.toml`: allocator's peak 4,910 MiB, median 8.35 s per update over the updates 101 to 200 (smoke run 9.82), update step 4.09 s (4.48). Against random legal play +0.5997 (+0.5914 to +0.6080) with the fixed evaluation; +0.6015 before the fix; smoke run +0.6049.
- The twelve pairs from committed code, seed 5151: both controls include zero; transformer 2,000 against its update 200 +0.1205 (+0.1032 to +0.1378); MLP 2,000 among three transformer 2,000 seats −0.0596 (−0.0709 to −0.0483).
**Broken or open:**
- One commit holds all three parts; the spec planned three. The parts share `train.py` and one test file.
- The commit's trailer names ai-log row 8a. That is wrong: the work is row 8b (the side sessions) and row 8 (verification).
- `test_c20` of spec 006 is load-dependent on this PC: it failed in two of the main session's four runs today (both while a review agent ran its own tests) and, by its report, three of three for the `train-env` session on the idle PC. Not from this diff. Still open.
- The intervals of the untrained network against random play in spec 008 are too narrow by a factor of about 1.3 (the old seeding). The numbers of spec 008 are not changed.
- No config sets the limit of 5,000 MiB yet. Batch 19, item 2, asks for it in the trial of spec 017.
**Next:** spec 017 in the `train-env` session (the MLP runs first). The user's answers to Batch 19. Then the rebuild of the binding and the merge of spec 009, spec 018, spec 016.

## 2026-11-24 — spec 015 verified; its review pass; spec 009 at `6bce5d8` (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 8)

**Done:** the `train-env` session reported spec 015 executed. The main session read the numbers of criteria 7 and 8 from the run files (`src/train/runs/spec015/c7-smoke-limit5000-transformer`, not tracked): median 8.347 s per update over the updates 101 to 200 (smoke run of spec 008: 9.818), update step 4.086 s (4.477), allocator's peak 4,910 MiB (5,156), no illegal action, +0.6015 (+0.5931 to +0.6099) against random legal play (smoke run: +0.6049, +0.5968 to +0.6130). The not-slow suite with the GPU, run by the main session: 204 passed, 1 failed; the failure is `test_c20` of spec 006 under load from the review agent's own test run, and it passes alone. A separate agent reviewed the uncommitted diff; its CPU run of the not-slow suite: 194 passed, 11 skipped.
**Review findings, sent to the `train-env` session; nothing is committed before they are fixed:**
- A defect in the evaluation with a checkpoint as opponent: the sampling noise of both networks is seeded anew, with the same seed, in every seating and chunk. For a policy that reads the cards weakly the deal values are then not independent and the 95% interval is too narrow. The reviewer measured the recipe of `test_c15` on 20 seeds: the control's interval excludes zero in 8 of 20. In the files of the twelve pairs and of all trained checkpoints the effect is within ±0.03 correlation, so those intervals stand; for the untrained network against random play (spec 008) the standard error was understated 1.3 to 1.4 times. The seeding of the agent was there before spec 015.
- No test has the two checkpoints of different kinds or model configs; two wrong changes survive. The code is right by the reviewer's hand check.
- Evaluation files of the same pair with another seed, or of two opponents with one run name, overwrite each other.
- Lesser: the limit is set after a resumed checkpoint is on the card; a limit of 0 does not lift an earlier limit in one process; a limit equal to the card's size may be refused; `nan` passes as a temperature; a wrong path ends in a traceback.
**Not covered by the review:** nothing ran on the GPU; the measured numbers of the Results were not derived again by the reviewer (the main session read those of criteria 7 and 8).
**Spec 009:** the branch `spec-009` is at `6bce5d8`: D147, D148 and the tests the review asked for; 233 engine tests, 64 planted wrong rules caught, the `engine` workflow green (session's report and the workflow list). The new code gets a review pass with stage (d). Its question 4 is Batch 19, item 1.
**Broken or open:** both sessions and the review agent were stopped once more by the usage limit and resumed.
**Next:** the fixes of spec 015, then its commits; then spec 017. The user's answers to Batch 19.

## 2026-11-24 — Batches 17 and 18 answered; spec 018 approved (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 8)

**Done:** the user answered Batch 17 (D148) and Batch 18 (D149) with a for every item. Spec 018 (first runs on flow B: monitors of the round, a silent random opponent, two runs of 200 updates, a rule fixed beforehand for when the flood of announced valats counts as ended) is drafted and approved. The three more cases of the public partner and the guard by engine version (criterion 53) went to the `engine-core` session for spec 009.
**Broken or open:** nothing of specs 009 and 015 is verified or merged yet. The timed 200-update run of spec 015 started at about 13:40.
**Next, in the order of the GPU work:** spec 015 (report, verification, review pass, commits), spec 017, the rebuild of the binding and the merge of spec 009, spec 018, spec 016.

## 2026-11-24 — review pass over spec 009 (separate agent; ordered and read by the main session; ai-log row 8)

**Done:** a separate agent reviewed `719a968..5f198bc` of the branch `spec-009` in an export of its own. Result: no rule defect against the spec in criteria 1 to 44, 50 and 51. It ran `cargo test` (231 passed), `fmt` and `clippy`; computed the examples of criteria 30 and 31 by hand; ran seven scoring cases of its own with hand-computed results (all match); planted 16 wrong rules. The findings went to the `engine-core` session.
**Findings:**
- Tests, hidden partner: a wrong rule that makes the true partner public on a non-declarer's re on a bonus fails no named test, only a coverage counter. The no-leak test changes the partner in 50 of 9,352 cases.
- Tests, scoring: an announced king or pagat played early, and a talon card next to an opponent's announced trula or kralji, are held only by the second scorer on random deals. The second scorer has the same shape as `score.rs`.
- The bound of 187 actions per deal is argued, not walked by a test.
- A checkpoint of the engine 0.2.0 passes the trainer's guard on 0.3.0 (Batch 17, item 2).
- With uniform random legal actions a valat is announced in 19,806 of 20,000 deals; the mean entry of the declarer is 4,462 points (Batch 17, item 3).
- Three more cases in which the sides follow from what was said (Batch 17, item 1).
**Not covered by the review:** Python, the binding build, the GPU, the workflows; pagat.com was not read again; 16 wrong rules, not the 30 of criterion 49 (the session's own run has 52).
**Broken or open:** the review agent's `cargo test` ran while the `train-env` session had a timed run going. The engine session now reads the card before every build.
**Next:** the engine session closes the weak tests and builds the fifth case of D147. The user's answers to Batch 17.

## 2026-11-24 — reports on specs 009 and 015; Batches 15 and 16 answered (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 8)

**Done:** the `engine-core` session reported spec 009 built as far as Rust goes on the branch `spec-009` (last commit `dd012d9`). Checked by the main session from the branch: a test exists for each of the criteria 1 to 44, 50 and 51; the `engine` workflow is green on the branch tip; no `unsafe`; the version is 0.3.0. From the session's Results, not checked again: 231 engine tests, 52 of 52 planted wrong rules caught, 87.5 decisions per random deal (56.8 in flow A), 35% of them in the round. The user answered Batches 15 and 16 with a for every item (D146, D147): specs 016 and 017 are approved.
**Spec 015, from the session's interim notes, not verified:** the twelve comparisons ran from committed code and agree with the scratch numbers. With a limit of 5,200 MiB on the allocator nothing spills into shared memory and the update step stays at 4.1 to 4.3 s (long run: 5.2 to 5.8 s). A trial with 5,000 MiB was running at 13:12.
**Broken or open:**
- The review agent's `cargo test` ran at 13:12 to 13:20, at the start of that trial. Its first updates are disturbed in timing. The main session runs no build during a timed run from now on.
- Spec 009: criteria 45, 46 and the Python side of 52 need the module build. The review pass over its code is not back.
- Flow B and rewards: a lost announced valat at mort is a reward of −160. Random play announces valat in about 40% of deals. For the training spec of flow B.
**Next:** the review findings to the `engine-core` session, with the fifth case of D147. Spec 015: report, verification, review pass, commits. Then spec 017, then the rebuild and the merge of spec 009, then spec 016.

## 2026-11-24 — after the usage limit: sessions restarted; specs 016 and 017 drafted (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 8)

**Done:** both side sessions had stopped at the usage limit; both were started again after its reset. A review pass over the engine code of spec 009 (commits `719a968..5f198bc` of the branch `spec-009`) was ordered from a separate agent. Specs 016 and 017 drafted from D142 and asked as Batch 15.
**State of the side sessions, from their notes, not verified:**
- Spec 009: stages (a), (b), (c), (e) and the property tests of (d) are on the branch `spec-009`, seven commits, 231 engine tests. The wrong-rule run stood at 41 of 52 and the Results section was not in the spec.
- Spec 015: part A done; part C done on the CPU, its twelve comparisons queued for the card; part B: the excess of the transformer's allocator sits in shared GPU memory and starts at about 5,400 MiB of allocator size, at update 3. About 2 GB of the allocator is cache. Another program of the user's (Blender) took about 500 MiB of the card from update 29 of that measurement; four updates then took 24 to 503 s.
**Found while drafting (checked in `train.py`):** the trained deals are not a fair sample of the played deals. A deal is stored only when it starts and ends inside one collection, so short deals are stored more often. Not measured; criterion 17 of spec 016 measures it.
**Broken or open:** after spec 009 the engine plays the round of announcements in every deal. There is no switch back to flow A. Runs after the merge are not comparable with the runs of specs 008 and 014. This sets the order of spec 017 (Batch 15, item 5).
**Next:** the reports of both sessions; verification, review pass, commits (D144). The user's answers to Batch 15.

## 2026-11-24 — Batches 13 and 14 answered; spec 009 approved and handed out; the repo public (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 8)

**Done:** the user answered Batch 13 (D141) and Batch 14 (D142), approved spec 009 (D143), dropped the question before every commit (D144) and ordered the repo public (D145). Spec 009 carries the answers: criterion 17 is now free play (B13-3 b, against the recommendation), and criteria 50 to 52 add the hold flag for aligned updates. The repo was made public with the GitHub CLI after a check for secrets. Spec 009 went to the `engine-core` session on the branch `spec-009` in its own worktree. CI is green on `bb917ce`; spec 014 is done (`7206f9d`).
**Measurements:** none.
**Broken or open:**
- Spec 015 is still in execution in the `train-env` session.
- The binding module cannot be rebuilt for spec 009 before the GPU work of spec 015 ends; stage (d) of spec 009 waits.
- Open with the user: C13, C16, the open points A, B and D of spec 014.
**Next:** the reports of both sessions; verification and review of each; commits without a question (D144); merge of `spec-009`.

## 2026-11-24 — spec 014 committed; analysis of the run; spec 015 handed out (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 8)

**Done:** spec 014 committed on the user's go-ahead (D139) as `e1a325f`, notes as `bb917ce`, pushed. The user ordered an analysis of the training, proposals, fixes of the problems found and to go on (D140). Analysis by the main session: one checkpoint in one seat against another checkpoint in the three other seats, with a scratch script built on `evaluate.py`. Spec 015 written from it and handed to the `train-env` session: the GPU reading, the transformer's memory, a checkpoint as opponent. The improvements that are not fixes are Batch 14.
**Measurements** (scratch script, 2,000 deals in four seatings, seeds 5151 and 5252, mean reward per deal of the single seat with the 95% interval; flow A):
- Control, a checkpoint against itself: MLP +0.002 (−0.007 to +0.012); transformer −0.002 (−0.011 to +0.007).
- Update 2,000 against its own update 200: MLP +0.059 (+0.048 to +0.071); transformer +0.118 (+0.102 to +0.135).
- Update 2,000 against its own update 1,500: MLP +0.012 (+0.001 to +0.023); transformer +0.025 (+0.015 to +0.036). Both were still improving at the end. Against random legal play this was not visible.
- MLP 2,000 among three transformer 2,000 seats: −0.063 (−0.074 to −0.052). Transformer 2,000 among three MLP 2,000 seats: +0.010 (−0.008 to +0.027).
**Broken or open:**
- These numbers come from a script that is not in the repo. Criterion 16 of spec 015 repeats them from committed code.
- Batch 13 (announcements and kontra) and the criteria of spec 009 are not answered. Flow B cannot start before that.
- Batch 14 is asked: the dropped half of the acting, the entropy of play, the length of the full run.
**Next:** the report of the `train-env` session on spec 015; verification, review pass, the user's read of the diff. The user's answers to Batches 13 and 14.

## 2026-11-24 — spec 014, the longer run on flow A: run log (session `train-env`, claude-fable-5-2; verified by the main session, ai-log rows 8 and 8a)

**This is a run on deal flow A only**: six normal contracts, no announcements, no kontra, no klop. The opponent in the evaluation is random legal play. It says nothing more about playing strength. No weights are released.

**Done:** both networks trained for 2,000 updates, ten times the smoke run of spec 008, with the same settings and seed 14. Five checkpoints of each run were evaluated on the same deals. The numbers are in the Results of `docs/specs/014-longer-run-flow-a.md`.
**Run log (D79).** Engine 0.2.0, source fingerprint `64a6157fb05f43c4`. 512 tables, 2,048 seat-deals per update, a checkpoint every 100 updates. Tree at both starts: three uncommitted paths (the two configs and `src/train/README.md`). Folders in `src/train/runs/`, untracked.

| | MLP | Transformer |
|---|---|---|
| Config | `long-a-mlp.toml` | `long-a-transformer.toml` |
| Run folder | `long-a-mlp-20261124-000454` | `long-a-transformer-20261124-011623` |
| Commit | `9351c6b` | `67c425b` (docs only between the two) |
| GPU before (whole card) | 0% busy, 536 MiB | 0% busy, 372 MiB |
| Updates, exit code | 2,000 of 2,000, 0 | 2,000 of 2,000, 0 |
| Duration | 3,643.6 s (60.7 min) | 24,883.5 s (414.7 min; estimate 312) |
| Stops and resumes | none | none |
| What failed | another program used the card at times | the allocator's peak is above the card's size; 24% slower than the smoke run |

**Measurements** (from each run's `summary.json`, `evaluation-*.json` and the TensorBoard files; recomputed by the main session from the files):
- Loop: 0 illegal actions, 0 of 188,002 logged numbers not finite, largest sum of a deal's four rewards 1.3e-07, oldest trained decision 0 updates, in both runs.
- Against random legal play, 2,000 deals in four seatings, seed 2008, checkpoints 200, 500, 1,000, 1,500, 2,000. MLP: +0.595, +0.606, +0.613, +0.614, +0.619 (last interval +0.611 to +0.627). Transformer: +0.601, +0.604, +0.611, +0.622, +0.617 (last interval +0.609 to +0.625). Reward 1 is 50 points of the paper score. 100 of 100 exported records of each last checkpoint replay to the same entries.
- Paired on the same deals, update 2,000 minus 200: MLP +0.024 (+0.016 to +0.031), transformer +0.016 (+0.006 to +0.026). Update 2,000 minus 1,000: +0.007 (−0.001 to +0.014) and +0.006 (−0.002 to +0.014). Transformer minus MLP at 2,000: −0.002 (−0.012 to +0.008). Ten times the training moved this number by about one point of the paper score per deal. Update 2,000 is not measurably above update 1,000 or 1,500 in either run. Two of the 25 pairs after update 1,000 exclude zero by a small margin (transformer 1,500 minus 1,000: +0.011, +0.001 to +0.021; transformer minus MLP at 1,500: +0.008, +0.001 to +0.016).
- The same checkpoints evaluated again by the main session on other deals (seed 4141, copies in a scratch folder): MLP +0.587 at update 200 and +0.614 at 2,000; transformer +0.596 and +0.616.
- Speed end to end: MLP 33,848 decisions played per second and 16,286 trained (smoke run 34,743); transformer 4,948 played and 2,381 trained (smoke run 6,506). 48.1% of the played decisions are trained on. Seconds per update: 1.82 and 12.44.
- GPU memory, transformer: tensors' peak 4,364 MiB, allocator's peak 6,484 MiB against a card of 6,144 MiB, whole card 5,531 MiB (median of 413 samples). Both peaks are reached by update 32; no growth after that. MLP: 299 and 438 MiB.
- Seat-deal length: 14.3 decisions on average, 20 at most; 66 tokens at most (limit 128).
- Contracts at the last update: MLP ena 86.4%, dve 13.3%; transformer ena 52.9%, solo tri 46.3%. The declarer's side wins 60.6% and 64.2%. Two different mixes with the same result against random legal play.
- Entropy: no phase is under its band at the last update. The bidding dipped under it in updates 16 to 27 (MLP) and 17 to 31 (transformer) and came back. The weight of the contract choice reached the upper limit 1.0 in both runs (MLP 5 updates, transformer 51). Play stayed above its band for the whole run with its weight at the lower limit (0.46 and 0.51 against a target of 0.25).
- Heads at the last update: card location 39.1% and 40.0% (uniform guess 30.5% and 30.8%), the transformer's flat since update 1,000. Critic's explained variance 0.67 and 0.66.
- Tests with the two configs in the folder: 153 passed, 6 skipped (GPU), 6 deselected (slow), run by the session before the runs.
**Review pass (D72 step 4):** a separate subagent read the diff and recomputed the parts the main session had not. It found no fault in the runs. Two defects in the text: the README gave five to six hours for the transformer (measured 6.9), and the Results said that nothing is gained after update 1,000 although two pairs of checkpoints exclude zero. Twelve lesser points: counts and cuts in the GPU samples, statements read from single updates, two config comments, the name of the uniform-guess rows, the base commit of a diff. The `train-env` session fixed all of them and recomputed each number; the main session checked the fixes in the files. The list is in the spec under "Review fixes".
**Broken or open:**
- The transformer's allocator reserved more than the card holds. No error was raised. The run was 24% slower than the smoke run. The update step slows from update 21 on, where the allocator's peak passes the card's size (median 4.1 s before, 6.2 to 6.7 s from update 81 on; 4.4 to 4.5 s in the smoke run). The cause (the Windows driver moving the excess to shared system memory) is inferred, not measured. Flow B has longer sequences, so this gets worse before the full run.
- `gpu_snapshot` in `bench_model.py` returns an empty reading when nvidia-smi prints the temperature with decimals. `run-info.json` and `summary.json` of both runs hold no GPU state. The GPU state in this log comes from the pipeline's own nvidia-smi calls. A small fix with a test, as its own change.
- Another program used the card during the MLP run (11 of 60 one-minute samples at 3,118 to 5,634 MiB). At most 337 s of 3,602 s are affected. Criterion 3 ("nothing else running") did not hold for that run.
- Against random legal play update 2,000 is not measurably above update 1,000 in either run. Whether the networks still improve needs one checkpoint against another (open point C of the spec).
- Play and, for the MLP, talon pick sit above their bands with the weight at the lower limit. The controller cannot push an entropy down. Whether that is a finding belongs to C16.
- The two run folders take 5.8 GB.
**Next:** the user's read of the diff of spec 014; commit; push; CI. Then the answers to Batch 13 and spec 009.

## 2026-11-24 — the longer run started; spec 009 drafted (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 8)

**Done:** the GPU was free at 00:04 and the pipeline of spec 014 started the MLP run (`long-a-mlp-20261124-000454`, commit `9351c6b`, seed 14). Spec 009 (deal flow B: announcements and kontra) is drafted with 49 acceptance criteria. pagat.com was read again for it on this day; the spec lists what the page says and what it leaves open. Seven open points went to the user as Batch 13.
**Measurements:**
- GPU before the MLP run: 0% busy, 536 MiB in use (criterion 3 of spec 014: under 10% and under 700 MiB). The session waited 2 h 55 min for it.
- The run's own log at update 200: 38,432 decisions played per second, 48% of them trained on.
**Broken or open:**
- The run and its evaluations were not finished when this entry was written. Its results go into the run log of spec 014.
- Spec 009 is a draft. No test and no code of it exists.
**Next:** the report of the `train-env` session; verification of the run; the user's answers to Batch 13 and the approval of spec 009.

## 2026-11-23 — spec 008 committed, CI green; the longer run of spec 014 handed out (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 7)

**Done:** the user read the diff of spec 008 and gave the go-ahead (D137); committed as `124b2e9` and pushed; spec 008 is done. The user ordered a longer run (D138). Spec 014 holds it: both networks, 2,000 updates each on deal flow A, the MLP first, everything else as the smoke configs; every setting is a choice of Claude, written down for correction. The run went to the `train-env` session.
**Measurements:**
- CI on `124b2e9`: `ci` success; `engine` success; `train` success in 6 min 43 s with 150 passed, 9 skipped (GPU), 6 deselected (slow). This closes criterion 18 of spec 008.
**Broken or open:**
- The longer run has not started: a game was running on the GPU when it was handed out (79 to 96% busy, about 1,300 MiB). The session waits for a free GPU and gives up after six hours.
- C13 (the new figure of G3) and C16 (the entropy mean of the controller) were asked with the commit question and not answered. The longer run uses the controller as built.
- The repo was private on the day it had to be public or shared with the instructor (R5). The files hold no record that the proposal, the wireframe and the pitch slide of 18 Nov were handed in.
**Next:** the two runs of spec 014 and their evaluations; verification by the main session; the user's read of the two configs; commit. Then specs 009 to 011.

## 2026-11-12 — spec 008, pipeline smoke run on the real engine: run log (session `train-env`, claude-fable-5-2; verified by the main session, ai-log rows 6 and 6e)

**This is a test of the pipeline, not a result about playing strength.** The opponent in the evaluation is random legal play.

**Done:** the trainer runs on the real engine (`kind = "engine"`); monitors per phase; `evaluate.py` (a checkpoint against random legal play, 95% interval, records exported and replayed); the control fault `rewards_to_next_seat`; the entropy controller with a target per phase (D127, targets of D136); the stale-module check (D130); three configs. A review subagent found no defect that corrupts training or evaluation, seven lesser defects in reporting and checks, and 20 planted bugs that the tests let through; all fixed, 26 planted bugs caught after the fixes (session's count). Then the three runs. Not committed: waiting for the user's read of the diff.
**Run log (D79).** Commit `c7d1fa3` plus the uncommitted diff of spec 008 (16 paths, listed in each `run-info.json`). Engine 0.2.0, source fingerprint `64a6157fb05f43c4`. 512 tables, 2,048 seat-deals per update, 200 updates, seed 8. GPU before: 0% busy, 518 MiB. Folders in `src/train/runs/`, untracked; nothing is released.

| | MLP | Transformer | Control (MLP, rewards handed to the next seat) |
|---|---|---|---|
| Config | `smoke-a-mlp.toml` | `smoke-a-transformer.toml` | `smoke-a-mlp.toml`, `--name control-smoke-a --fault rewards_to_next_seat` |
| Run folder | `smoke-a-mlp-20261112-170937` | `smoke-a-transformer-20261112-171542` | `control-smoke-a-mlp-20261112-174730` |
| Updates, exit code | 200 of 200, 0 | 200 of 200, 0 | 200 of 200, 0 |
| Duration | 351.8 s | 1,881.7 s | 342.6 s |
| What failed | nothing | nothing | nothing in the run; it fails criterion 7, as it must |

**Measurements** (from each run's `summary.json`, `evaluation-*.json` and the report script; read again by the main session from the files):
- Loop: 0 illegal actions, 0 non-finite logged numbers, largest sum of a deal's four rewards 1.2e-07, oldest trained decision 0 updates, in all three runs.
- Against random legal play, 2,000 deals in four seatings, seed 2008: MLP +0.598 per deal (95% interval +0.590 to +0.606); transformer +0.605 (+0.597 to +0.613); untrained MLP −0.005 (−0.029 to +0.019); untrained transformer −0.124 (−0.148 to −0.099); control −0.211 (−0.239 to −0.184). Reward 1 is 50 points of the paper score. 100 of 100 exported records replay to the same entries in each run.
- The same three checkpoints evaluated again by the main session on other deals (seed 4040, copies in a scratch folder): MLP +0.595 (+0.587 to +0.603), transformer +0.605 (+0.597 to +0.612), control −0.184 (−0.211 to −0.157).
- Speed end to end: MLP 34,743 decisions played per second and 17,050 trained; transformer 6,506 played and 3,194 trained. 49.1% of the played decisions are trained on. Against the old G3 of 10,000: the MLP is 3.5 times above, the transformer at 65% played and 32% trained.
- Time split (environment, acting, bookkeeping, update): MLP 1.9%, 24.3%, 30.7%, 42.5%; transformer 0.4%, 46.2%, 5.8%, 47.5%.
- GPU memory, transformer: tensors' peak 4,441 MiB, allocator 5,156 MiB, whole card at the end 5,350 of 6,144 MiB. MLP: 294, 506, 1,115 MiB.
- Seat-deal length: 14.4 decisions on average, 20 at most; 67 tokens at most (limit 128).
- Bidding: the untrained policy bids solo ena in over 90% of the deals and the declarer's side wins 3.7%. After 200 updates: MLP dve 34.7%, ena 65.3%; transformer tri 6.8%, dve 48.8%, ena 44.1%; the declarer's side wins 65.7% and 66.9%.
- Entropy: the bidding collapsed around update 24 in both runs (0.012 to 0.016 against a target of 0.2); the controller raised that phase's weight from 0.01 to 0.38 and 0.59 and the entropy was back at 0.21 and 0.24 at the end. Play, discard and talon pick never came down to their targets.
- Heads at the last update: partner seat 95.6% and 92.4% (uniform guess over the possible seats 90.4% and 85.8%); card location 36.3% and 37.1% (guess 30.9% and 30.8%). Critic's explained variance 0.59 and 0.61.
- Tests on the final tree, re-run by the main session: 159 passed with the GPU tests, 6 slow left out. Three bugs planted by the main session in a scratch copy (the fault always on; the controller never steps; the interval over seat-deals) each fail a test.
**Broken or open:**
- The transformer run leaves about 800 MiB of the card free. 512 tables are the limit on this card; longer sequences (flow B) may not fit.
- Half of the play is not trained on (deals that straddle an update are dropped; 8.7% are a past checkpoint's seats).
- The controller steers on a phase mean that includes forced decisions; their share moved from 28% to 0% in the bidding during the runs. In the control run a phase with 99% forced decisions drove its weight to the upper limit without effect. Both means are logged; the user decides which one steers (C16).
- No run without the controller on real deals, so its effect on the bidding collapse is not measured against a fixed weight.
- The untrained transformer is under zero against random play (−0.12); the session's reading (first scale 0.3 gives fixed preferences) is not checked.
- The control corrupts about half the signal (two of three opponents of a solo keep their reward); it still failed clearly.
- `test_c20` of spec 006 fails on an idle PC (18.5% against 20%) and passes under load. Cause not established.
- CI is unverified for this code until the push.
**Next:** the user's read of the diff of spec 008; commit; push; CI. Then the new figure of G3 (C13), the controller's mean (C16), and specs 009 to 011.

## 2026-11-12 — spec 013, three rulings and D133 in the engine (session `engine-core`, claude-fable-5-2; verified by the main session, ai-log rows 6 and 6d)

**Done:** the trick winner and the score follow the user's table: the pagat wins a trula trick only when played after the škis and the mond (D131, D132); pagat ultimo is signed by the side that takes the last trick (D126); a valat keeps a mondfang lost in a trick (D125); in the declarer's valat the packets not taken are the declarer's, so a mond in them costs nothing (D133, ruled during the review). Crate version 0.2.0. The shared random-case helper of the tests has fixed seeds now. A review subagent found no defect in the code; it found two wrong rules that the suite let through, a clock-seeded test that almost never drew a trula trick, and two statements in Results that held only in some runs. All fixed. Not committed: waiting for the user's read of the diff.
**Measurements:**
- Re-run by the main session on the final tree: `cargo fmt --check` and clippy clean; `cargo test --locked` 182 tests, twice with the same result; 171 with `--no-default-features`; no `pyo3` in the engine's tree.
- Planted wrong rules: 4 old rules by the author (all caught), 24 by the reviewer (2 not caught before the fixes, 2 that cannot change behaviour), 9 by the author after the fixes (all caught). The main session planted three in its own scratch copy: the declarer's valat does not win the talon rest; every valat wins it, also the valat against; no pagat ultimo in a trula trick. Each fails at least one test.
- `winner_matches_the_reference_on_random_tricks` now builds a quarter of its 10,000 tricks with the whole trula: 2,519 trula tricks (session's count), before about two.
**Broken or open:**
- The module in `.venv` is still built from engine 0.1.0; the `train-env` session builds it again when its jobs end. The Python parity tests passed only against a wheel in a scratch folder (26 of 26, session's run).
- Replay does not look at the engine version: a 0.1.0 record can replay to other entries under 0.2.0. A question for the user in the spec.
- CI is unverified for this code until the push.
**Committed** on the user's go-ahead (D134) as `ce175f6`. CI on it: `ci` success; `engine` success in 3 min 2 s; `train` success in 7 min 9 s with 88 passed, 8 skipped, 5 deselected, the module built from engine 0.2.0 on Linux.
**Next:** verify and review the code of spec 008 before its three long runs.

## 2026-11-12 — spec 006 committed, the user's answers recorded, specs 008 and 013 started (session 3, Claude Code 2.1.306, claude-fable-5-2; ai-log row 6)

**Done:** the user answered everything open ("Specs accepted, continue"; D123–D131). Spec 006 is committed in two commits (`8f24dbb` engine, `8cb2bb0` bindings) and pushed. Batch 11, Batch 12 and C11 are recorded. `docs/encoding.md` has section 4a with the fifteen readings; the version stays 1. Spec 008 is approved and carries the settings of D127 and the stale-module check. Spec 013 is new: three rulings that change the engine (a valat keeps the mondfang; pagat ultimo by side; the pagat wins a trula trick only if it falls last). The local compiler pin file is deleted (D129). Spec 013 went to the `engine-core` session and spec 008 to the `train-env` session.
**Measurements:**
- CI on `8cb2bb0`: `ci` success; `engine` success in 3 min 1 s; `train` success in 4 min 45 s. The `train` log shows the wheel of `tarok_env` built on Linux in 27 s and pytest with 88 passed, 8 skipped (GPU), 5 deselected (slow). The binding crate has no Rust tests of its own ("0 passed"), so `cargo test` there only proves that it links.
- After the amendment of `docs/encoding.md`: `tools/check_encoding.py` 3 of 3, the engine's `c01` contract test and the learner's three `c01` tests pass.
**Broken or open:**
- The engine plays the old readings of the three rulings until spec 013 is in.
- C12 is open: what "falls last" means exactly. Spec 013 builds reading (a) in one marked place.
- G3 has no figure now (D128); it is proposed after the smoke run (C13).
- Open issues of spec 006 stay as listed in its entry below.
**Next:** verify and review the output of spec 013 and of spec 008's code; the user's read of each diff; then the three smoke runs (about three hours with the GPU free).

## 2026-11-11 — spec 006, encoding, vectorised environment, bindings, record (session `engine-core`, claude-fable-5-2; verified by the main session, ai-log rows 6 and 6c)

**Done:** in `src/engine`: an event log on `Game`; the module `encode` (tokens, the 1,382 state features with the exact inference bits, mask, critic features, targets, reward with ten parts); `vecenv` (N tables, runs of 24 deals, own thread pool, behind a feature so a build without threads stays possible); `record` (JSON, replay). A separate binding crate `src/train/tarok_env` (PyO3 0.30.1, no `unsafe`, no rule in it) and `src/train/tarok_train/env.py` with the mock's interface. A review subagent found no leak, no unsound bit and no wrong reward in the code. It found six planted wrong rules that the suite let through (one a leak), loose array checks in the binding, a contract reading nobody had listed (C4) and three overclaims; 19 items, all fixed. Not committed: waiting for the user's read of the diff.
**Measurements:**
- Re-run by the main session on the fixed tree: `cargo fmt --check` and clippy clean for both crates; `cargo test --locked` 180 tests; `--no-default-features` 169; no `pyo3` in the engine's dependency tree. Full pytest with the GPU and the slow tests: 101 passed in 253 s.
- Environment alone, 1,024 tables, random legal play, a full observation written at every step (session's run after the fixes, median of 3): through Python 396,822 steps/s with 1 thread and 976,682 with 12; inside the engine 564,587 and 3,213,112. The main session measured 374,161 and 968,028 through Python before the fixes. With 12 threads the single Python thread is the limit. The environment does not limit G3.
- Longest token sequence: 66 in 100,000 random deals; 71 is the longest possible in this slice. The limit is 128.
- No-leak test, last run: 15,415 cases compared in four kinds, 1,287 of them the kind the review added (which card the declarer put down).
- Soundness: 10,000 deals, four observers at every decision; 4.2 million void bits, 223 million "cannot hold" bits and 1.0 million "certainly holds" bits checked against the true hands, none wrong.
- Planted wrong rules: 26 by the author (24 caught; one changes nothing in this slice, one was dead code and is removed), 6 by the reviewer (0 caught before the fixes), 22 for the review items after the fixes (all caught). The main session planted the reviewer's leak again in a scratch copy: the no-leak test fails, the soundness test passes, as it should.
**Broken or open:**
- The two workflows are unverified for this code until the push: the build of the module on Linux, and `cargo test` of the binding crate there.
- A thread that holds the observation arrays can read half-written rows while another thread steps. `EngineEnv` has a lock for its own calls and the rule is written down; the code cannot enforce the rest without copying every observation.
- A stale installed module is not detected: after a change in `src/engine` the module must be built again (`maturin develop --release` in `src\train\tarok_env`).
- The trainer still starts the mock; the switch to the engine is in spec 008.
- The declarer's hidden discards give repeated token sequences; only the state token differs between them.
- Fifteen points wait for the user in Batch 12.
**Next:** the user's read of the diff of spec 006; commit; push; the two workflows. Then spec 008 once approved.

## 2026-11-11 — commit of specs 005 and 007, CI (main session, ai-log row 6; Claude Code 2.1.306, claude-fable-5-2)

**Done:** five commits pushed, `2bd5f21` to `819220d`: the engine's deal flow A (spec 005), the GPU-free benchmark results (spec 003), the encoding check script (spec 004), the model and learner (spec 007), and D122. The user's go-ahead was the word "Continue" in answer to the commit question; D122 records it as said. Specs 003, 004, 005 and 007 are done. Spec 006 is handed to the `engine-core` session. The open rulings are written down as Batch 11 in `docs/planning/open-questions.md`.
**Measurements:**
- Before the commits, on this PC: `cargo fmt --check` and clippy clean, 130 engine tests pass; the full training suite, with the GPU and the slow tests: 75 passed in 1,100 s. The CI set without a GPU (`-m "not slow"`, `CUDA_VISIBLE_DEVICES=-1`): 65 passed, 5 skipped, 5 deselected in 285 s.
- CI on `819220d`: `ci` success; `engine` success (format, clippy, 130 tests, the deal against the Python reference); `train` success: 62 passed, 8 skipped, 5 deselected in 148 s on the runner. The three more skips than here are the PyO3 probe tests; the probe is not built on the runner.
**Broken:** nothing new. The open points of the entries below stand: G3 and the transformer, the plateau on the token task, the value head's gradient, the acting cache, the valat and mond ruling.
**Next:** spec 006 (encoding in Rust, vectorised environment, bindings, record). Spec 008 (pipeline smoke run) to be drafted for approval. Batch 11 for the user.

## 2026-11-10 — session 2 continued and session 3, ai-log rows 4–5 (Claude Code 2.1.306, claude-fable-5-1 then claude-fable-5-2)

**Done:** Batches 7–10 answered; decisions D70–D113. Plan finalised as `docs/planning/plan.md`. Screen spec draft 2. Figma wireframe: 28 greyscale frames and one styled sample (`docs/wireframe/wireframe-overview.png`). Pitch text draft. Build plan with twelve specs to the first full training run. Specs 001–003 approved; spec 001 (this skeleton) executed.
**Measurements:** none of the product. PC check, read-only: GTX 1660 SUPER, driver 610.88, 6144 MiB with 2836 MiB in use by the desktop; global PyTorch is 2.12.0+cpu; Rust 1.94.1 on the `x86_64-pc-windows-gnu` toolchain; maturin and wasm-pack not installed. `python tools/check_skeleton.py`: all 10 checks pass; they cover criteria 1–9 of spec 001 (criterion 10 and the CI run are checked by hand). `python tools/check_trailers.py`: all commits since 0d5045d carry the trailer.
**Broken:** nothing built yet. The proposal format is unknown. Wireframe frames A-3 and A-5 do not show the D104 step.
**Next:** specs 002 (engine core) and 003 (training environment and benchmark) in parallel; spec 004 (encoding contract) for approval.

## 2026-11-11 — GPU-free benchmark (spec 003, open point B) and spec 007, model and PPO learner (session `train-env`, claude-fable-5-2)

**Done:** the benchmark of spec 003 ran once with the GPU idle. Spec 007 is written: the transformer in layout L2, the MLP control, the full-information critic, PPO with ten-part decomposed values (D121), whole-deal collection, past-checkpoint seats, checkpoints with resume, TensorBoard logs, a mock environment. A review subagent found no bug in the PPO math or the model, but showed that the first learning test let ten planted bugs through; thirteen findings were fixed. Not committed: waiting for the user's read of the diff.

**Measurements, GPU free** (nvidia-smi before and after: 0% busy, 234 MiB used; 3 repeats per row, medians, fp32; repeats agree within 1%):

| Network | Case | Acting decisions/s | Update samples/s |
|---|---|---|---|
| MLP 512-512-256 | | 1,546,968 | 640,075 |
| transformer | L1 bucketed, acting uncached | 7,673 | 2,532 |
| transformer | L2, acting cached, ragged, action copied to host | 34,911 | 19,864 |

- The free GPU is 4.0 to 4.8 times faster than under the game, in every row.
- Update, L2 against L1 bucketed: 7.8 times. The layout choice (D116) now stands on free-GPU numbers.
- Half precision is 2.6 to 4.5 times slower. fp32 stays.
- End-to-end estimate, **derived**, learner alone, the benchmark's synthetic shape: L2 gives 7,732 steps/s with 2 epochs, 4,348 with 4, 12,660 with 1. MLP 265,177 with 2 epochs.

**Measurements, spec 007** (session's numbers; tests re-run by the main session):

- Parameters: transformer 3,767,076; MLP control 1,242,916; critic 1,244,424.
- Mock task that can only be solved from the observation (random play 0.25, best 1.0), CPU test, 30 updates: transformer 0.28 → 0.80 in 49 s (the rewarded slot is named by a token); MLP 0.25 → 0.94 in 12 s (named by a state feature). Controls: reward to the wrong seat stays at 0.25; the MLP on the token task stays under 0.52.
- Ten planted bugs (mask left out of the update, stored log-probability zeroed, critic never trained, advantages reversed, no bootstrapping, reward averaged or swapped across deals, state from another seat-deal, decision points zeroed, cache never reset): each now fails at least one test. With the first version of the test all ten passed.
- 200 updates on the free GPU, 1,024 tables: MLP plays 19,604 decisions per second (median), transformer 5,621. Only whole deals under the current weights are trained on, so 39% of the decisions played are trained on with 2,048 seat-deals per update. Decision age in every update: 0. Peak GPU memory of the transformer run: 3,621 MiB.
- Gradient norms on the trunk at the transformer's first update: policy 1.33, value head 19.9, Q head 2.21; whole actor 22.2 against a clip of 0.5.

**Broken or open:**
- G3 (10,000 steps/s): not reached by the transformer in any measured or derived number with 2 or more epochs, before the engine is counted. The MLP is far above it.
- The transformer stops at 0.81 on the token task: it follows the token (1.000 right) and ignores the state hint (0.248 right), with policy entropy near zero from update 20. The cause is not established; an early entropy collapse is the guess.
- The policy head's first scale had to go from 0.01 to 1.0 for anything to learn on the stronger task; with 1.0 the first policy is not uniform.
- The acting cache needs about 8 KB per token per table and seat: 1,024 tables with 128-token deals do not fit on the 6 GB card next to the update.
- Whole-deal collection wastes the deal that straddles each update.
- The `train` workflow is unverified for this code until the push.

**Next:** the user's answers on loss weights, first scale and the plateau; the read of the diff; commit; then spec 006.

## 2026-11-10 — spec 005, deal flow A (session `engine-core`, claude-fable-5-2)

**Done:** in `src/engine`: bidding with priority, the declarer's contract choice, king call, talon packets and discards, the called king in the talon, play, and the score of the six normal contracts with silent bonuses and mondfang. Actions map to the 160 slots of the encoding contract. Public, private and full-information views are separate types. A review subagent found one bug (the debug text of the public view printed hidden cards) and test gaps in scoring and bidding; all are fixed. Not committed: waiting for the user's read of the diff.
**Measurements:**
- `cargo test --locked`: 130 tests pass (re-run by the main session); 47 of them are spec 002's. Format and clippy clean.
- Benchmark, `cargo run --release --bin bench_game`, one thread, CPU shared with a training run: 349,000 to 362,000 whole random deals per second, about 20 million actions per second, 56.8 actions per deal on average. The reviewer measured 316,000.
- Auctions: 1,297 possible in this slice, all walked for each dealer against a model written from the criteria. The longest has 13 calls. For the full ladder of the Default preset the longest has 19 calls (36,182 auctions, by the same model), so the 128-token limit of the encoding holds with room.
- A second scorer written only from the criteria agrees with the engine on 10,000 random deals.
- Mutation checks: 32 wrong rules by the author, 4 more scoring rules and 4 leaks after the review; each fails at least one test.
**Broken:**
- Open ruling: what a valat does to a lost mond (three cases). The current behaviour (the valat cancels every mondfang) is pinned by five tests.
- Random test auctions are thin (85% have one bid); the exhaustive walk covers the bidding instead.
- No rules parameter yet for score values, phase order and legality; flows B and C need one. No ordered action history yet; spec 006 adds the event log.
- The `engine` workflow is unverified for this code until the push.
**Next:** the user's read of the diff; commit; then spec 006.

## 2026-11-10 — first CI runs after the commit of specs 001–003

**Done:** five commits pushed (`011e288` to `3dbe257`).
**Measurements:** workflow `ci` (trailers, skeleton): success. Workflow `train` (CPU tests of `src/train`): success. Workflow `engine`: **failure**.
**Broken:** the `engine` run used the runner's newest stable compiler (clippy 1.99), because the toolchain file is switched off. That clippy has a lint the pinned 1.94.1 does not (`chunks_exact_to_as_chunks`, `src/engine/src/deal.rs:81`) and `-D warnings` turns it into an error. Tests did not run. The fix pins 1.94.1 inside `engine.yml`; it waits for the user's read of the diff.
**Next:** commit the workflow fix, re-run, then mark specs 001 and 002 done.

Update, same day: the fix is commit `56f4caf` (D115). All three workflows are green on it. In `engine`: format, clippy, 47 tests, and the deal compared with the Python reference on five seeds all passed on Rust 1.94.1. Specs 001 and 002 are done. Spec 003 waits only for the GPU-free benchmark run.

## 2026-11-10 — spec 003, training environment and benchmark (parallel session `train-env`, claude-fable-5-2)

**Done:** `.venv` with pinned packages (`src/train/requirements.txt`), `envcheck`, a PyO3 probe built with maturin on the GNU toolchain, a throughput benchmark of the stand-in transformer (3.49 M parameters) and the MLP control (0.83 M) in both sequence layouts. A review subagent found no functional bug, four method gaps, five overclaims and two test gaps; all were fixed and the benchmark was re-run with the better method. Not committed: waiting for the user's read of the diff.

**Measurements.** Every benchmark run had a game on the GPU (75 to 97% busy). The absolute numbers measure a loaded GPU. **The GPU-free run is pending.**

`python -m tarok_train.envcheck` (exit code 0, re-run by the main session):

```
torch: 2.14.1+cu130
torch cuda build: 13.0
numpy: 2.5.4
cuda available: True
device: NVIDIA GeForce GTX 1660 SUPER
capability: (7, 5)
cudnn: 92400
vram total: 6143 MiB
vram free: 5138 MiB
gpu matmul: ok
```

- `pytest` in `src/train`: 23 tests pass (re-run by the main session).
- Download 2,045 MB; `.venv` takes 3.2 GB on disk.
- PyO3 probe: works on `stable-x86_64-pc-windows-gnu` with `PYO3_USE_RAW_DYLIB=0` (pyo3 0.30.1, maturin 1.16.0). Without it the build fails: `dlltool` finds no assembler on this PC. No MSVC needed.

Benchmark run 3 (3 repeats per row, median, fp32, loaded GPU):

| Network | Case | Acting decisions/s | Update samples/s |
|---|---|---|---|
| MLP 512-512-256 | | 358,828 | 142,829 |
| transformer | L1 bucketed (recompute per decision), acting uncached | 1,593 | 592 |
| transformer | L2 (one pass per seat and deal), acting cached, deals at different points, action copied to host | 7,935 | 4,909 |

- Update, L2 against L1 bucketed: 6.8 to 8.3 times over four runs. The ratio follows from the synthetic shape (85 tokens for 15 decisions against about 47 padded tokens per decision).
- State width 1,382 as in the encoding draft changes little: L2 update 4,707, L1 bucketed 681.
- Half precision is slower on this card: a raw 2048 × 2048 matmul takes 24 ms in fp32 and 122 ms in fp16. Use fp32.
- Single-thread CPU, batch 1: MLP 0.16 ms, transformer 2.9 ms (cached) to 5.1 ms per decision. Mostly PyTorch overhead; a weak hint for G14.

End-to-end estimate, **derived**: `steps/s = 1 / (1/A + E/U)` with A acting decisions/s, U update samples/s, E PPO epochs. The engine, data transfer, GAE and the critic are not counted.

| Case (fp32, loaded GPU) | 4 epochs | 2 epochs |
|---|---|---|
| MLP | 32,476 | 59,561 |
| transformer L1 bucketed, acting cached | 145 | 285 |
| transformer L2, acting cached | 1,063 | 1,875 |

G3 (10,000 steps/s): the MLP is above it even on the loaded GPU. For the transformer it cannot be answered until the GPU-free run; under load both layouts are below it, L2 by less.

**Broken:** no GPU-free run yet. CI not run. An unknown Python 3.14 process used the GPU during run 1 and ended on its own. The first import of torch after the install took over two minutes; cause unknown.
**Next:** the user runs the GPU-free benchmark; the layout choice (D110) follows; spec 007 (model and learner) is drafted on that choice.

## 2026-11-10 — spec 002, engine core (parallel session `engine-core`, claude-fable-5-2)

**Done:** `src/engine`, crate `tarok-engine`: cards, card sets, card points, seeded deal, trick winner, legal cards for normal contracts, card-play state machine, benchmark binary. Tests were written from the 33 criteria before the code. A review subagent found no rule bug and seven test or API gaps; all seven were fixed. Not committed: waiting for the user's read of the diff.
**Measurements:**
- `cargo test --locked`: 47 tests pass (re-run by the main session). `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`: clean.
- Property tests: 10,000 cases each for criteria 6, 7, 27–30.
- Benchmark, `cargo run --release --bin bench_play`, one thread, Ryzen 5 5600: 35.8 to 36.6 million card plays per second (about 750,000 deals per second), three runs. The reviewer measured 34.4 million with the CPU shared. Card play only: no bidding, no encoding, no network. research/05 D4 had inferred 10^5 to 10^6.
- Shuffle check by the reviewer: chi-square 2742 for 2809 degrees of freedom on 540,000 decks. The Rust deal equals a separate pure-Python derivation on five seeds.
- Mutation check by the author: seven wrong rules put into the code one at a time; each made a numbered test fail.
**Broken:**
- `rust-toolchain.toml` at the root makes plain `cargo` fail on this PC: rustup's default host is MSVC and that toolchain cannot link here. Runs used `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu`. The user chooses the fix.
- Incident: a review agent ran `rustup toolchain list` in the repository; the toolchain file made rustup install `1.94.1-x86_64-pc-windows-msvc` (588 MB) without anyone asking. The main session uninstalled it and renamed the file to `rust-toolchain.toml.disabled`. The two toolchains that were there before (stable GNU, stable MSVC) are untouched.
- proptest is built without its `std` feature (no `dlltool` assembler on this PC), so the tests seed their own runner; regression files and `PROPTEST_*` settings are lost.
- Criterion 32 (CI green) is unverified until the first push.
**Next:** spec 005 (deal flow A). Notes for it: legality and trick rules need a rules parameter for klop and berač; `PlayState` needs a constructor for positions inside a deal; which seat is forehand is not defined yet.

## 2026-11-09 — session 2 (Claude Code 2.1.306, claude-fable-5-1)

**Done:** Batches 1–6 answered; decisions D1–D69. Git repository and private GitHub repo. Deep research on training methods, network and browser inference, and explanation methods (`docs/planning/research/05`–`07`). Rule-switch list with 39 toggles. Goals G1–G19.
**Measurements:** none.
**Broken:** nothing.
**Next:** agent workflow batch.

## 2026-11-06 — session 1 (Claude Code 2.1.306, claude-fable-5-1)

**Done:** Course requirements extracted (R1–R20). First research pass (`docs/planning/research/01`–`04`): rules and variants, existing software, bot methods, card artwork licensing. Planning files created.
**Measurements:** none.
**Broken:** nothing.
**Next:** first decision batch.
