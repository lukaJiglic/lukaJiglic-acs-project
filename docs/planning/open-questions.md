# Open questions

## Where planning stands

- 2026-11-06, session 1: course requirements extracted, first research pass done (4 files), state files created.
- 2026-11-09, session 2: Batch 1 answered (see `decisions.md` D1–D13, F1–F7). Git started, private repo `lukaJiglic/lukaJiglic-acs-project` pushed. Deep research on training, network/browser inference and explanations started (`research/05–07`). Rule-switch list drafted (`rule-switches.md`).
- 2026-11-09, later: Batch 2 answered (D14–D26), C1–C4 answered (D27–D29). Report source copied to `report/`.
- 2026-11-09, later: Batch 3 answered (D31–D42), C5 answered (D30). A Figma connector is available in the user's setup.
- 2026-11-09, later: Batch 4 answered (D43–D49), C6 answered (D50: next session does the screen spec, the Figma wireframe, the pitch slide text).
- 2026-11-09, later: Batch 5 answered (D51–D64), all recommendations accepted.
- 2026-11-09, later: Batch 6 answered (D65–D69); goals G1–G19 with lowered thresholds are in `plan.md` section 4.
- 2026-11-10: Batch 7 answered (D70–D79), all recommendations accepted; plan.md section 5 written. The commit convention (D74) applies from this point.
- 2026-11-10: Batch 8 answered (D80–D87), C7 confirmed (D88). **All eight batches are answered.** `plan-draft.md` renamed `plan.md`; tiers, compliance mapping (section 6), fixed points and demo (section 7), not-in-scope (section 8) written.
- Two actions sit with the user: confirm the topic with the lecturer on 16 Nov (R2); make the repo public or add the instructor by 23 Nov (R5).
- 2026-11-10, session 3: model switched to Claude Fable 5.2 (D89). `screen-spec.md` draft 1 written (D50, first step).
- 2026-11-10: Batch 9 answered (D90–D102). `screen-spec.md` is at draft 2. The user said work can begin (D103).
- 2026-11-10: Figma wireframe built: 28 greyscale frames and one styled sample, file "Tarok trener — wireframe" in the user's Figma drafts (https://www.figma.com/design/XVrAGNVsQuisOd79HYbRBg). Overview image in `docs/wireframe/wireframe-overview.png`. Pitch slide text drafted in `pitch.md`. Spec `docs/specs/001-repo-skeleton.md` drafted, not approved.
- 2026-11-10, later: C8 answered (D104), mode names deferred (D105), building confirmed with training first (D106). `docs/build-plan.md` written: specs 001–009 to the first training run. Specs 002 (engine core) and 003 (training environment and benchmark) drafted. Read-only check of the PC: CUDA-capable driver present, PyTorch installed is CPU-only, Rust toolchain is windows-gnu, maturin missing.
- 2026-11-10, later: Batch 10 answered (D107–D113). The first run trains every phase from the start (D107). Specs 001–003 approved (D112). The trula rule was checked and kept (D113). `docs/build-plan.md` is at draft 2 with twelve specs.
- 2026-11-10, later: spec 001 executed; its files are in the working tree, **not committed, waiting for the user's read of the diff** (D72). A review subagent found 13 defects; 12 fixed, one deviation left for the user (an extra file, `tools/check_trailers.py`). Specs 002 and 003 are running in two parallel sessions (`engine-core`, `train-env`) on the shared checkout. `docs/encoding.md` draft 1 and spec 004 written.
- 2026-11-10, evening: specs 002 and 003 executed by the parallel sessions, each reviewed by a separate subagent and fixed. Verified by the main session: 47 engine tests, 23 training tests, `envcheck` exit 0. Results are in each spec and in `docs/progress.md`. **Nothing from specs 001–003 is committed** (D72: the user reads the diff first). Incident: the root `rust-toolchain.toml` made rustup auto-install an MSVC toolchain; it was removed and the file is disabled as `rust-toolchain.toml.disabled`.
- 2026-11-10, night: the user read the diffs and approved the commit (D114). Specs 001–003 are committed and pushed. The first `engine` CI run failed on an unpinned compiler; fixed in `56f4caf` (D115). All three workflows are green. Specs 001 and 002 are done; 003 waits for the GPU-free run.
- 2026-11-10, night: the layout is L2 (D116). Specs 005 (deal flow A, 53 criteria) and 007 (model and PPO learner, 24 criteria) are drafted.
- 2026-11-10, late: specs 004, 005 and 007 approved (D117–D119). Specs 005 and 007 are in execution in the two track sessions (`engine-core`, `train-env`). `tools/check_encoding.py` (spec 004, criterion 2) is written and passes; it is uncommitted until the user has read it. Spec 006 (encoding in Rust, vectorised environment, bindings, game record; 28 criteria) is drafted.
- Spec 006 approved (D120).
- 2026-11-11: specs 005 and 007 executed, reviewed, fixed and verified. The score has ten parts (D121). The user gave the go-ahead to commit (D122); five commits pushed, all three workflows green on `819220d`. Specs 003, 004, 005 and 007 are done. Spec 006 is in execution in the `engine-core` session.
- 2026-11-11, evening: spec 006 executed by `engine-core` (174 engine tests, 89 training tests in the CI set, verified by the main session). The review pass found no leak, no unsound bit and no wrong reward, but six planted wrong rules that the tests let through, loose array checks in the binding and three overclaims; the fixes are with the session. Nothing of 006 is committed.
- 2026-11-11, night: all 19 review items of spec 006 are fixed and verified by the main session (180 engine tests, 169 without the thread feature). **Spec 006 waits for the user's read of the diff.** Its two workflows are unverified until the push.
- 2026-11-12: the user answered everything open: spec 006 committed (D123; `8f24dbb`, `8cb2bb0`), spec 008 approved (D124), Batch 11 (D125–D129), Batch 12 (D130), C11 (D131). Three rulings change the engine: a valat does not cancel a lost mond, pagat ultimo follows the side, the pagat wins a trula trick only if it falls last. They are spec 013. `docs/encoding.md` has the readings of Batch 12 in section 4a.
- 2026-11-12, later: C12 answered (D132).
- 2026-11-12, later: spec 013 executed and reviewed (no code defect; test gaps in fixing). The review found a fifth valat case; the user ruled it (D133: in the declarer's valat the untaken talon is the declarer's, a mond in it is not lost).
- 2026-11-12, evening: spec 013 is fixed after the review, D133 is built, and the main session verified it (182 engine tests). **Spec 013 waits for the user's read of the diff.**
- 2026-11-12, evening: the user read the diff of spec 013 and approved the commit (D134; `ce175f6`).
- 2026-11-12, night: spec 008's code and short tests are built by `train-env` (138 tests pass here with the GPU tests). The user agreed with the open proposals (D135, D136). The review pass over spec 008 runs; the three long runs wait for it.
- 2026-11-12, late: spec 008 is executed: review fixes in, the three smoke runs done. Both networks beat random play (+0.60 per deal), the control run does not (−0.21). Verified by the main session (159 tests; the checkpoints evaluated again on other deals). **Spec 008 waits for the user's read of the diff.**
- 2026-11-23: the user read the diff of spec 008 and approved the commit (D137; `124b2e9`), and ordered a longer run on flow A (D138; spec 014, in the `train-env` session). C13 and C16 were asked in the same message and not answered; they stay open.
- 2026-11-24: the GPU was free at 00:04 and the longer run of spec 014 started (MLP first). Spec 009 (deal flow B: announcements and kontra) is drafted from a new read of pagat.com; its seven open points are Batch 13 below.
- 2026-11-24, later: the longer run ended at 08:12 (both networks 2,000 updates; +0.619 and +0.617 against random legal play). Verified, reviewed, committed on the user's go-ahead (D139). The user ordered an analysis of the training, proposals for improvements, fixes of the problems found, and to go on with development (D140). The fixes are spec 015. The message does not answer Batch 13.
- 2026-11-24, later: the analysis of the run is in spec 015. One checkpoint against another shows what random play hid: both networks were still improving at update 2,000 and the transformer is ahead of the MLP. Spec 015 (the GPU reading, the transformer's memory, a checkpoint as opponent) is in the `train-env` session. Batch 14 below holds the improvements that are not fixes.
- 2026-11-24, later: Batch 13 answered (D141; 3 b against the recommendation: no duty to keep an announced ultimo card), Batch 14 answered (D142, all a), spec 009 approved (D143). Claude no longer asks before every commit (D144). The repo is public (D145).
- 2026-11-24, afternoon: both side sessions stopped at the usage limit and were started again after its reset. Spec 009 has stages (a), (b), (c), (e) and the property tests on the branch `spec-009` (231 engine tests); the wrong-rule run and the Results are left. Spec 015 has parts A and C done; part B found the excess in shared GPU memory, from about 5,400 MiB of allocator size. Specs 016 (aligned updates) and 017 (the trial of the lower entropy limit) are drafted from D142; Batch 15 below.
- 2026-11-24, 13:20: the `engine-core` session reported spec 009 built as far as Rust goes (branch `spec-009`, last commit `dd012d9`; 231 engine tests; 52 of 52 planted wrong rules caught; the `engine` workflow green on the branch). Open: criteria 45, 46 and the Python side of 52, which need the module build. Its three questions are Batch 16 below. The `train-env` session reported the twelve comparisons of spec 015 done from committed code and the first memory trial: with a limit of 5,200 MiB on the allocator nothing spills and the update step stays at 4.1 to 4.3 s. Neither report is verified yet.
- 2026-11-24, 13:25: Batches 15 and 16 answered, a for every item (D146, D147). Specs 016 and 017 are approved. Order of the GPU work: spec 015, then spec 017 on the engine 0.2.0, then the rebuild of the binding for spec 009 and its merge, then spec 016.
- 2026-11-24, 13:40: the review pass over spec 009 is back: no rule defect; weak tests and two points for the user. Batch 17 below.
- 2026-11-24, 13:50: Batch 17 answered, a for every item (D148). Spec 018 (first runs on flow B) is drafted; Batch 18 below. The timed 200-update run of spec 015 is going since about 13:40.
- 2026-11-24, 13:55: Batch 18 answered, a for every item (D149). Spec 018 is approved. Order of the GPU work: spec 015, spec 017, the rebuild and merge of spec 009, spec 018, spec 016.
- 2026-11-24, evening: spec 015 is executed and verified from its run files; its review pass was cut by the usage limit and resumed. Spec 009 is at `6bce5d8` on its branch (D147, D148 and the review's tests built; 233 tests). Batch 19 below.
- 2026-11-24, 19:10: spec 015 is committed as `65cc565` after the review fixes; CI green. Spec 017 is handed to the `train-env` session: the MLP runs first; the transformer run waits for Batch 19, item 2.
- 2026-11-24, evening: Batch 19 answered, a for both (D150). The `engine-core` session builds the seat shown as an opponent on the branch; the `train-env` session runs spec 017 (the MLP runs are queued, the transformer run follows with the limit of 5,000 MiB).
- 2026-11-24, 21:00: the `engine-core` session built D150 (branch `spec-009` at `d2e4c1b`, 235 tests, 71 wrong rules caught, the `engine` workflow green; its report, not verified). While checking it found that case (iii) of D148 was no longer true next to D150 and corrected it. It found two more conclusions of the same kind and did not build them: Batch 20. A second review pass, over the code that works out the public sides, is ordered. Spec 017: the six MLP runs are done; all six count as disturbed in speed, because a headless browser (`chrome-headless-shell`, Playwright) took 3 to 5 GB of the card in bursts. What starts it is not known.
- 2026-11-25, 15:10: Batch 20 answered, a for both (D151). The usage limit stopped the `train-env` session and the second review pass on the evening of 24 November; both are resumed. All seven runs of spec 017 and their evaluations had finished before; the Results are not written yet. The headless browser is a video render (Remotion) of another project of the user's on this PC; it ran during the transformer run of spec 017 too.
- 2026-11-25, evening: the work switched to Opus 5.5 (D152). Spec 017 is committed (`931d7d4`): no difference shown. Batch 21 below. Batch 20, item 2 is asked again: the reason given for it was wrong (see its row).
- 2026-11-25, evening: Batch 21 answered and B20-2 confirmed, a for every item (D153). Spec 009 is complete on the branch (pull request 1, not merged); a Fable review of its last parts is running.
- 2026-11-25, 21:40: spec 009 merged and the shared `.venv` rebuilt; spec 018 started. The MLP run finished (the valat flood ends by update 8; criterion 19 holds). The transformer run stopped with an out-of-memory error at update 2 under the limit of 5,000 MiB (criterion 13: stop and report). Batch 22 below.
- 2026-11-26 to 29: Batch 22 answered (D155); spec 018 done. Spec 016: two CUDA faults, answered as single questions (D156 rerun, D157 rerun without blocking). The MLP's criterion 19 and open point C answered "1 b, 2 a" (D158: the paired half difference decides comparisons, amends D153; D159: later runs use `aligned`). Spec 016 done. No batch open.
- 2026-11-29: spec 010 (deal flow C) drafted with 45 criteria. Batch 23 answered and the criteria approved (D160–D167). Odprti berač and barvni valat are built now, pinned off (D165). Their criteria and that of the training check (46 to 61) are a draft waiting for the user.
- **Waiting on the user, to decide:** the open points of the drafts of specs 011, 019, 020 and 021; C13 (the new figure of G3; better after spec 015); C16 (which entropy mean the controller steers on); the open points A, B and D of spec 014; later C14.
- **Dates:** the repo must be public or shared with the instructor on Mon 23 Nov (R5); it is private on 2026-11-23. The proposal, wireframe and pitch slide were due Wed 18 Nov; the files hold no record that they were handed in.
- **Waiting on the user:** corrections to the wireframe and `pitch.md`; the proposal format. Later: C13 (the new figure of G3, after the smoke run), C14 (tier of the trula toggle).
- Next: spec 013 in the `engine-core` session and spec 008 in the `train-env` session; verification, review pass, the user's read of each diff, commit.
- The proposal, Figma wireframe and pitch slide are due Wed 18 Nov. The product batch must follow soon after the bots batch.
- 2026-12-01: spec 012 (first full training run) drafted with 30 criteria and six open points: Batch 26 below. Answered "All recommended" (D179); spec 012 approved. Later the same day: spec 019 aligned with the built spec 011; its criteria and open point J are Batch 27.
- 2026-12-11: Batch 49 answered (D266 to D268): the work on the agent starts now beside spec 033; the final agent has team play, the rule toggles and the two extra contracts; it is frozen on 5 Jan. Next: the team-play batch (causes and fixes).
- 2026-12-11: Batch 50 answered (D270 to D273): measure the cost of team-play errors first, then a fine-tune of `tarok-c2` with potential-based shaping, with success criteria fixed before the run. Spec 038 is drafted; its criteria and open points are Batch 51.
- 2026-12-11: Batch 51 answered (D274 to D278): spec 038 approved, the shaping in the policy's advantage only, w = 1.0, gate at 0.5 points per seat-deal. Part 1 is being built.
- 2026-12-12: spec 038 part 1 measured: +0.53 points per seat-deal (+0.29 to +0.76). Batch 52 (the gate, the success criteria, the run) is open.
- 2026-12-12: Batch 52 answered (D279 to D281): the gate is met, success judged on the two partner-known rows, the run starts after part 2's checks. D282: the goal is the best tarok model possible; no shortcuts; other parts of the app continue in parallel.
- 2026-12-12: spec 038 part 2 built; its smoke run passes. Batch 53 answered (D283: the push alone).
- 2026-12-12: Batches 54 to 56 answered, all as recommended: specs 025, 036 and 037 approved (D284 to D286; the open points are in each spec's table). D287: the sprint-1 file and Monday's talk leave out spec 038.
- 2026-12-12: Batch 57 (spec 033's rest) answered, all as recommended (D288). The user still reads the test hands (D257) and exports the app's games for E5.
- 2026-12-12: spec 038's run evaluated. Success (D280) missed: smearing +4.1 and +7.8 in the partner-known rows. Strength rose: +0.75 against `tarok-c2`, +5.80 against `rule-v0`. Batch 58 (control run, release, next step) answered, all as recommended (D289 to D291).
- 2026-12-13: the control run (D289) evaluated. `tarok-c3` against the control: −0.07 (−0.33 to +0.19). Part 1's cost +0.39 for both, each on its own yardstick. The shaping showed no gain on D291's yardstick; the extra takes are consistent with it. Batch 59 answered (D292 to D294): team play paused; spec 036 part 1 next; its check run (part 5) starts from `tarok-c3`.
- 2026-12-13: spec 036 part 1 built (engine 0.6.0, records version 2).
- 2026-12-13: spec 036 part 2 built (the rules plan in the environment, the binding and the trainer). Batch 61 asks about the checkpoint file and the live demo on a laptop.
- 2026-12-13: Batch 61 answered (D296, D297): the live demo on a laptop; section 12 stays in the sprint-1 file. Batch 60 answered (D295): the replayed seeded deals are accepted; criterion 3 amended for the scoring values. Next: spec 036 part 2.
- 2026-12-13: spec 036 part 5 prepared (config, start checkpoint, check tool). Batch 62 asks the share-check limit and the run.
- 2026-12-14: Batch 62 answered (D298, D299): the share checks at four standard errors; the check run starts.
- 2026-12-14: spec 037 part 1's Rust side built (branch `spec-037-part1`). Batch 63 answered (D300, D301): E7 keeps its barvni valat spots; line 37 stays.
- 2026-12-15: Batches 65 and 66 answered (D303 to D308), two training runs approved (D309). Both runs are done: stopped by their checks (spec 039). Spec 026 is built. 2026-12-16: Batch 68 answered (D310 to D313). Batch 67 answered (D314 to D322). The replay test of spec 039 part 5 stopped on its first rule; **Batch 69 is open**. The user reported weak card play in defence: spec 040 drafted, Batch 70 came first. Later that day Batches 70 and 71 were answered (D324 to D331), specs 040 and 041 were built, and spec 042 was drafted. 2026-12-18: Batches 72 and 73 and P7 answered (D333 to D340). 2026-12-19: the test of spec 042 is done, 2026-12-20: Batch 74 answered (D341, D342).

## Clarifications

Answered 2026-11-09: C1 (by D16), C2 (D27), C3 (D28), C4 (D29), C5 (D30: both certain facts and derived counts), C6 (D50). Answered 2026-11-10: C7 (D88: explicit end-session action settles leftover radelci at −70 each).

Answered 2026-11-10: C8 (D104: yes, the adviser contrasts every phase in T0), C9 (D105: names later), C10 (D106: building confirmed, training first).

Answered 2026-11-12: C11 (D131: the user's table plays "the pagat wins only if it falls last"; a toggle, S40, with that as the Default); C12 (D132: the pagat wins when played after both the škis and the mond; a fourth card may follow); C15 (D135: replay keeps going on a record of another engine version and names both versions on a mismatch; built with spec 009).

Answered 2026-12-10: C14 (D248: S40's other value, "in any order", selectable with the D98 note).

Open:

- **C13. The new figure of G3** (D128). *Closed 2026-12-28 with (a), D378.* Measured in spec 008, end to end on this PC with 512 tables and two epochs: transformer 6,506 decisions played per second and 3,194 trained; MLP 34,743 and 17,050. (a) at least 5,000 decisions played per second with the transformer; (b) at least 6,000 played; (c) at least 3,000 trained. Recommended: (a); it is met with a margin of 30%, which flow B's longer sequences will use up in part. Asked 2026-11-12.
- **C16. Which entropy mean the controller steers on.** Now: the mean over all decisions of a phase, forced ones included. In the smoke runs the share of forced decisions in the bidding went from 28% to 0%, so the mean moved without the policy getting firmer or looser. (a) the mean over decisions with two or more legal actions, with the targets set again as a quarter of random play under that mean; (b) keep the mean over all decisions. Recommended: (a). Asked 2026-11-12.
- **C17. A realistic beginner** (parked, D218; after the course, D254). The user, 2026-12-08: a high temperature "would not be a realistic beginner, we still have to work on that some other way". A high temperature makes random blunders, not a beginner's plan. Options are to be worked out later, for example a network trained on weaker play or rules that copy typical beginner mistakes. Not asked yet.

## Batch 87 — the long runs of part 2, and one lesson step (asked 2026-12-23; answered 2026-12-28, see D385 and D390)

The first stage of [spec 044](../specs/044-likely-hands.md) is done. The network with one row per card guesses the hidden cards best: 0.140 bits saved per card, against 0.115 for today's input and 0.075 for the released network's output (one seed, 20,000 deals). Whether better guesses win points is not measured yet.

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | May the five long runs use the graphics card? D381 allows the training itself; the word of 23 December does not say for how long the card is free. | (a) yes, now, about 7 hours in all; (b) only at times the user names, for example at night; (c) no, part 2 stops here | (a) | The rule written before the runs lets them start. They are needed by 27 or 28 December, or the tables and the match do not fit before 2 January. A run that shares the card with Blender gets slower and stops itself above twice the time of the trial. |
| B | Lesson "Kje je kralj?", deal 1, decision 26: with the new search the old `tarok-c1` no longer plays the taught move (reading 8 of spec 028). `tarok-c3`, `tarok-c5` and the app's `tarok-c6` do. | (a) the step stays; (b) it is replaced by another position, with a new text for the user to correct | (a) | Reading 8 was to make a step last when the model changes, and it did. The learner sees only the app's agent, and it plays the move. |

## Batch 86 — the search on likely hands in the app (asked 2026-12-23, answered 2026-12-23: "da lahko zdaj", read as (a); see D384)

Part 1 of [spec 044](../specs/044-likely-hands.md) has passed its checks. The search now draws hands that fit the network's own guess of the hidden cards. The network does not change.

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Does the app play with the new search in place of the present one? | (a) yes, now; (b) wait for part 2, so the release work is done once; (c) no, the present search stays | (a) | Against the same agent with the present search it wins 0.19 points per deal (0.07 to 0.31). Its defence is better by 0.47 (0.25 to 0.70) and against `rule-v0` by 0.72 (0.37 to 1.07); in these two tables the other side plays without a search. A declarer who plays alone shows no gain. The price is the release work: the change in every place that picks a card, the lessons checked again, the strength numbers written again. The slow cards (p95) take about 45 ms in place of 40 on this computer, one measurement each; with the factor 4 for a phone 181 in place of 160 (limit 300). "Zakaj?" searches several times for one question, is already over its time limit and gets a little slower. Part 2 can fail or come late. If it succeeds, part of this work is done again, with a new weight file. |

## Batch 85 — the inference and the cards as inputs (asked 2026-12-21, answered 2026-12-22: "Sprejmem"; see D380 to D383)

From a side session on the user's idea. The measurements are in [research note 08](research/08-card-inputs-and-inference.md), the draft in [spec 044](../specs/044-likely-hands.md). In short: the agent does guess the hidden cards, but the search that picks its card does not use the guess. The guess is good among players like the network. One other player at the table costs it a quarter; with three `rule-v0` it is worth about nothing.

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Is [spec 044](../specs/044-likely-hands.md) approved, its readings and criteria? Its part 1 then starts: the search draws hands that fit the network's guess. No training. | (a) yes; (b) part 1 only: no deals and no training for part 2, and question B falls away; (c) no, the search stays | (a) | It repairs a plain fault and changes no weights. Cost: about 2 days of work and one or two nights of the processor. The expected gain is small, about 0 to 0.4 points per deal in defence (inferred); D342 tried it with the bids alone and showed none. If the true gain is 0.25, the table of 160,000 deals shows it about every second time. If it is not shown, the search stays as it is. |
| B | May part 2 train? Three forms of the guess learn from the same deals: a small new network with one row per card (the user's idea), the same network with today's input, and today's playing network, in which only the last layer for the card guess learns. First 50 steps and a short stage on 20,000 deals, then five long runs, about 1 to 3 hours each (estimated), at most 6. The third form amends D202, which left that output untrained (D208). | (a) yes, all of it with the written checks; (b) the short stage only, the long runs asked again; (c) no | (a) | It is the smallest clean test of the user's idea, and the playing network is not touched. The short stage gives a first answer after about a day of work. |
| C | Does the app show the agent's guess about cards, for example where the called king and the škis probably are? | (a) yes, in "Zakaj?", once a guess is at least 10% better than chance (G9) also with other players at the table; own app spec; amends D284 (Batch 54 E), which left it out; (b) no, only the partner bar as now | (a) | Without it an inference shows only through the cards played. The limit of G9 stays: a bar that is often wrong would mislead. |
| D | When is the playing network rebuilt with one row per card? | (a) after the course, and only if the test in B speaks for that input; (b) now, before 5 January | (a) | One run would take about 40 hours in place of 6 (calculated), and the two runs from scratch so far lost by about 5 points per deal. A failure would leave no time before the freeze. |

## Batch 81 — the planned app features that are not built (asked 2026-12-28, answered the same day: "Accept all (a)"; see D374 to D378)

The user, 2026-12-28 (passed on by the main session): "kar se tice aplikacije, pejsi po vrsti in koncaj vse kar imamo v planu". All of T0 is built except two data actions of SC-09 (import, delete) and the English pass (D40). What is planned next is T1 (D42).

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Are specs [050](../specs/050-single-deals.md) (share a deal and the rules, daily deal, what if, import and delete), [051](../specs/051-puzzles-and-progress.md) (puzzles, bidding practice, progress), [052](../specs/052-scoring-calculator.md) (scoring calculator) and [053](../specs/053-english.md) (English) approved, with their readings and criteria, in this order? | (a) all four; (b) some, named by number, or with corrections; (c) none before the demo | (a) | They are the app's T1 list of D36, D38, D39 and D40. None needs training or changes the engine. Each is merged alone, so a late one can stay out. |
| B | The ten T1 rule toggles that are left (S1, S3, S8, S11, S12, S16, S20, S30, S34, S35) | (a) after the course; (b) now | (a) | They change the engine. The training module would have to be rebuilt while the agent session trains, and the agent has not learned these rules. |
| C | The T2 features (beat the bot, card-counting trainer, spaced repetition, score sheet, rules arbiter, playing styles) | (a) after the course; (b) those that fit before the stop of D | (a) | T2 is a stretch (D42). A small part comes with 050 and 052: the agent's result on the same cards, and a running table. |
| D | When do new features stop before Demo Day (11 Jan)? | (a) 7 Jan, in the evening: after that only fixes, the final agent and the report; (b) no stop | (a) | The phone checks and the rehearsal need a version that does not move. |
| E | C13, open since 12 Nov: the new figure of G3 (D128) | (a) at least 5,000 decisions played per second with the transformer; (b) 6,000; (c) 3,000 trained | (a) | 6,506 were measured, so G3 is then met as lowered (**corrected after the answer:** the full-length runs reached only 4,798 to 4,972; see D378). The table keeps saying that the first figure, 10,000, was missed. |

## Batch 79 — the release of `tarok-c6` (asked 2026-12-22, answered 2026-12-22: "Se strinjam z batchem"; see D350, D351)

The release checks of [spec 043](../specs/043-bids-from-whole-deals.md) are done. `tarok-c6` is `tarok-c5` with new bids; everything else is the same weights.

- Against `tarok-c5`: +0.56 points per deal (0.42 to 0.69), Default, 20,000 deals. Under the six other rule sets +0.07 to +0.44; never worse, twice the interval touches 0.
- Against `rule-v0` the steps of the app are as strong as `tarok-c5`'s (Težko +8.59 against +8.60).
- Golden check, speed, G8, the coach's phase costs and its card limits: all met. G9 is not met, as in every release.
- The Q outputs of the bids were not trained. The coach judges a bid by the Q gap between the agent's bid and the learner's. In 12.8% of its bids the most likely bid of `tarok-c6` is not the one its Q rates best (`tarok-c5`: 9.6%); in 3.5% Q rates another bid at least 9 points higher (2.3%). There "Zakaj?" shows a higher estimate for a bid the agent does not play, and the coach lets that bid through, for example a weak ena where the agent passes.

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Is `tarok-c6` released as the app's agent? | (a) yes: export into `models/tarok-c6`, MODEL.md, strength lines, the app's switch, the lesson and golden checks; `tarok-c5` stays in `models/` for the record; (b) no, `tarok-c5` stays | (a) | It beats `tarok-c5` head to head, is not worse under any rule set, and meets every check `tarok-c5` met. It bids about a third fewer weak enas (410 against 605 in 20,000 deals), the fault the user reported. |
| B | What do the coach and "Zakaj?" do with the old Q of the bids? | (a) in the bidding they judge by the network's shares only: the coach stops a bid the agent gives under 1% (as now), shows no points there, and "Zakaj?" shows the shares of the bids, not their estimates; (b) keep the Q gap as now, with the gap to the old estimates; (c) train the Q outputs of the bids on the labels of spec 043 (a training run, asked first by D208) | (b) | The contradiction is only a little larger than with `tarok-c5` (12.8% against 9.6% of bids), and the coach already works this way. (a) would hide the points of all bids to fix a few. (c) costs a run and checks that the time before the freeze (5 Jan) may need for spec 044. |

## Batch 80 — the work outside training: what is left (asked 2026-12-21, answered 2026-12-22: "Sprejmem", all a; see D360 to D364)

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The T0 check of D243 falls today. What stays of T0? | (a) all of it: build specs 027 and 030; (b) drop the attribution rows, keep the counterfactual, the levels screen and the demo; (c) drop spec 027 | (a) | Twenty days are left and each part of 027 is shown only if its check passes. A failed check is a result for the report. (b) changes D80; (c) also changes D83. |
| B | Approve spec 027: criteria 1 to 14, readings 1 to 7, the sentences as drafts? | (a) approve; (b) correct by number | (a) | They follow D16, D83, D318 and SC-04, and take spec 040's search into account. |
| C | Approve spec 030: criteria 1 to 11, readings 1 to 3? | (a) approve; (b) correct by number | (a) | Reading 1 departs from SC-08: the levels are the three steps of one network, because more networks break the 15 MB of G14. |
| D | G18: 30 deals against the agent by two people, over the winter break | (a) collect them: you and one more person; (b) skip, the report says so | (a) | It is the only measurement with people. The tool for the export exists (spec 033, E5). G18 is T1, so (b) is allowed. |
| E | The probes of hidden concepts that specs 024 and 025 left to 027 (spec 027, open point B) | (a) not built; (b) built as a further part | (a) | A probe needs new training data and its own check. The partner head and the counted facts already say what SC-04 names. No goal asks for a probe. |

## Batch 78 — the network of round 2 (asked 2026-12-21, answered 2026-12-21: "Da, odigraj tekmo"; see D348)

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The three rounds missed criterion 6 of [spec 043](../specs/043-bids-from-whole-deals.md): at most half the weak enas of `tarok-c5`. The network of round 2 plays a third fewer (410 against 605 in 20,000 deals) and passed every other check so far. D344 and D347 keep `tarok-c5` and play no match. Is the match of criterion 4 played for it all the same? | (a) yes: 20,000 new deals with 8 seatings, both with the search. If it is above 0 with the whole 95% interval, it goes on to the release checks and criterion 6 becomes a reported number; (b) no: `tarok-c5` is the final agent and the bid work ends; (c) no match, another way for the bids is planned first | (a) | The match measures strength directly; "half" was a guess made before the numbers. Rounds 1 and 2 gained on single decisions (in round 3 no gain is shown), but the gain over `tarok-c5` in whole deals is not measured. The match takes about 6 hours of the processor (estimated from the Težko measurement, 10,000 deals in 84 minutes with one side searching) and trains nothing. If it is lost, `tarok-c5` stays. Before a release one more question comes up: the coach shows the old estimates of bids, and they rated about three quarters of the changed bids lower in each round. |

## Batch 77 — the bids after the missed criterion 6 (asked 2026-12-20, answered 2026-12-20: "(c) Three rounds"; see D347)

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The fit of spec 043 met criteria 3 and 5 but missed criterion 6: in whole auctions ena with at most 3 taroks falls only from 623 to 575 in 20,000 deals ([spec 043](../specs/043-bids-from-whole-deals.md), "Results"). The labels were made with `tarok-c5` in the other three seats. When one seat now passes, another often bids the ena. What next? | (a) stop the bid work; `tarok-c5` stays, time goes to the app; (b) one more round: new labels with the new network in all four seats, a new fit, the same criteria on new seeds; (c) up to three such rounds in a row, stopping when criterion 6 is met or a round does not lower the weak enas | (c) | One round costs about 3 hours of the processor and 20 minutes of the graphics card, and it runs without me. The labels then show the auctions the new network makes, which one round could not. Each round keeps the gates of D344, so a failed round changes nothing in the app. It is a new training run, so it needs your yes (D208). If a round meets criterion 6, criterion 4 still needs about a day of the processor. A review found a bias that (b) and (c) fix first: the label program picks one open decision per deal, so a bid is sampled less often when other seats also had a choice. Deals where the others are clearly weak count too much, which pushes the fit towards bidding. Each row will be weighted by its number of open decisions. |

## Batch 76 — the form of the final fine-tune (asked 2026-12-20, answered 2026-12-20: "Samo licitiranje"; see D346)

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | D344 approved a run on the whole network after a trial of 50 steps. The run as built is narrower ([spec 043](../specs/043-bids-from-whole-deals.md), "How it is built"): only the 13 rows for pass and the 12 contracts learn, and a cross-validation takes the place of the trial and of the stop at half the steps. Is this form approved? | (a) yes; (b) the whole network learns, as first approved | (a) | Cards, talon, king call and announcements stay exactly those of `tarok-c5`. One label spreads by about 70 points, and fewer numbers learn less from luck. The price: the network learns nothing new about a hand, and the coach keeps the old estimates of bids. |

## Batch 75 — the search and the final fine-tune (asked 2026-12-20, answered 2026-12-20: "Se strinjam"; see D343 to D345)

Measured since Batch 74 ([spec 042](../specs/042-learn-from-the-search.md), "After the choice"). For draws that fit the bids no gain is shown. Four times the draws, 128 in place of 32, give 0.7 points in defence (0.07 to 1.38) and still fit the app's time limit: 252 of 300 ms per card. Most bids are right, but ena with 3 taroks or fewer loses 8.6 points against a pass.

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Does the search in the app take 128 draws in place of 32? | (a) yes. The condition is met: a second measurement on 20,000 new deals gives 0.72 points in defence (0.08 to 1.37) and 0.87 for the declarer (0.26 to 1.47). Then the step "Težko", the coach's limits and the speed are measured again; (b) 32 stay | (a) | It is the only gain in card play found without training. The price is about 2.7 times the time per card; a slow phone will feel it. |
| B | Is [spec 043](../specs/043-bids-from-whole-deals.md) approved: its readings, its criteria, and the run on the graphics card after a trial of 50 steps? The bids learn from whole deals in which all four seats play with the search. | (a) yes, all of it; (b) the labels only, the run asked again after the trial; (c) plain self-play, as D334 planned; (d) no further training, `tarok-c5` is the final agent | (a) | It goes at the fault the user reported. The expected gain is small, about 0.3 points per deal and seat. It amends D334: in self-play the defenders play without the search, so the network would keep bidding too much. If a criterion is missed, `tarok-c5` stays. |
| C | The coach's lowest limit in card play is 6 points. Cards worse by 3 to 6 points cost 3.8 (1.7 to 5.9) with `tarok-c5`, so they pass the rule of spec 026 too; with `tarok-c4` they cost 1.9. | (a) 6 stays; (b) 3 | (a) | One measurement, and the next row costs less (3.2). A limit of 3 would stop the user more often for little. |

## Batch 74 — after the test of one network or several (asked 2026-12-19, answered 2026-12-20: "Sprejmem obe"; see D341 and D342)

The test of D327 is done ([spec 042](../specs/042-learn-from-the-search.md)). Neither a separate output nor a separate network for defence is shown to be better, so one network stays. It is better than `tarok-c4`, but by little: about 0.3 points per deal with the search. In klop one seat gains 1.3 points, measured with klop set by hand, because the networks do not come to klop in their own games. In defence with the search the gain is not proven. The search itself adds about 5 points in defence.

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Does the new network go into the app now, as `tarok-c5`? | (a) yes, after these are measured: the golden check, the king call, the cards under other rules, the speed, the three steps and the coach's limits; (b) wait for the final agent | (a) | It is better over all seats, by little, and it makes the fallback for the freeze stronger. No training. |
| B | Is the search improved next? Today it draws the hidden hands without regard to the bidding. The change: hands that fit the bids are drawn more often. | (a) yes, built and measured on the processor; (b) leave the search and go straight to the final fine-tune | (a) | In defence the search adds about 5 points, the new training 0.7. A declarer's strong hand is drawn too rarely now. The gain is a guess until it is measured. No training. |

Not asked here: the final fine-tune, in which the bidding can change (D334). Its plan is written next and gets its own yes (D208). D334 counted on better defenders; without the search they are only 0.7 points better, so the plan must say how the bidding learns against defenders that defend.

## Batch 73 — the runs of spec 042 (asked and answered 2026-12-18: "Se strinjam z vsemi"; see D338 and D339)

The trial is done: all three variants learn, and each fits the graphics card. The plan, the hypotheses and the checks are in [spec 042](../specs/042-learn-from-the-search.md), "The plan of the runs".

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Start the runs of spec 042? | (a) the short runs that pick t (about half an hour) and then the three runs (about 6 hours; about 7.5 with B) on the graphics card; (b) only the short runs now; (c) not now | (a) | It is the test of one network or several (D327). The labels are written. The card must be free for the whole time. |
| B | `tarok-c4` plays klop worse than random cards (−12.5 against −8.9 points) and defends badly against berač. The labels hold neither contract. Add them? | (a) before the runs, add labels with the contract set: klop for every seat, berač for the declarer only; 20,000 deals each, on the processor; (b) run without them and look at the two contracts after the runs | (a) | In klop the search gains 4.9 points and for the berač declarer 7.6, so there is something to learn. For the defenders in berač the search gains nothing, so their cards would teach nothing. Added later, all three runs would have to be repeated. The label program and its file need a small extension for a set contract. |

## Batch 72 — the network learns from the search (asked 2026-12-16, answered 2026-12-18: "Se strinjam"; see D333 to D337)

[Spec 042](../specs/042-learn-from-the-search.md) is the draft. It answers D327 (one network or several), D331 (the new pagat rule) and the user's complaint of 2026-12-16 about the bidding.

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve spec 042 with its readings and criteria 1 to 13? | (a) approve; (b) correct by number | (a) | The search gives a target at every card. That is the signal the training lacked (spec 040, finding 4). The test follows D327. |
| B | How does the network learn to bid? | (a) after the cards, by self-play against the better defenders; (b) now, with labels from played-out deals | (a) | Ena pays today because the defenders are weak. Bids chosen by playouts gave no proven gain: +0.18 (−1.19 to +1.55). |
| C | The trial on the graphics card: 50 steps per variant, to measure time and memory | (a) yes, when the card is free; (b) not now | (a) | The time of the three runs can only be given after it. The runs get their own question (D208). |
| D | If the separate defence network wins, the app's download is about 16.2 MB; the limit is 15 MB (G14). | (a) raise the limit to 17 MB in that case; (b) keep 15 MB, so the separate network is out from the start; (c) a smaller defence network | (a) | Asked before the test, so that size does not decide it afterwards. It matters only if variant 3 wins. |
| E | With `tarok-c4` the easiest step, "Lažje", beats the rule bot by 4.4 points per deal; with `tarok-c1` it was 2.4. Make it easier? | (a) keep T = 3 now and set the three steps again for the final agent; (b) look for a higher T now | (a) | The final agent changes the steps once more. "Srednje" and "Lažje" stay clearly weaker than "Težko" (+5.7 and +4.4 against +8.3). |

## Batch 71 — pagat ultimo is written by its player (asked and answered 2026-12-16: "sprejmem vse"; see D328 to D331)

Decided: D323. [Spec 041](../specs/041-pagat-ultimo-by-its-player.md) is the draft.

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | An opponent of the declarer makes pagat ultimo. Who writes? | (a) that opponent writes plus, the declarer's side nothing; (b) the declarer's side writes minus, as today | (a) | It is what the sentence of D323 says when taken by the word. It changes D203 for the pagat. |
| B | Pagat ultimo is lost. Who writes the minus? | (a) only its player; (b) the whole side | (a) | The same seat for plus and minus. |
| C | Approve spec 041 with the other readings and criteria 1 to 9? | (a) approve; (b) correct by number | (a) | The rule sits in the engine, so it needs hand-written tests first (D70). |
| D | The networks learned the old rule. When do they learn the new one? | (a) with the final fine-tune, which has its own plan and yes (D312, D208); (b) not before the freeze | (a) | One run covers it. Until then the search of spec 040 would already count the new score in card play; bids and announcements would not know it. |

## Batch 70 — the agent's weak cards (asked and answered 2026-12-16: "sprejmem vse"; see D324 to D327)

The user, 2026-12-16: the agents are much weaker than expected, mainly when they do not play themselves, and the cards chosen for the user looked random. Cause, numbers and criteria: [spec 040](../specs/040-search-in-card-play.md).

The user again, the same day, after more play: the agent is very weak and plays well only with good cards as the declarer; probably several networks are needed for different contracts and roles; think about it or propose another solution. Measured: on the declarer's side `tarok-c1` is 13 to 25 points per deal better than `rule-v0`, in defence only 5 to 7. The proposal is point D.

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve spec 040: in card play the network proposes and a search over redrawn hands decides? | (a) approve criteria 1 to 13 and the readings; (b) correct by number | (a) | +2.05 relative points per deal for `tarok-c1` (+1.65 to +2.46) and +1.92 for `tarok-c4`, on 3,000 fresh deals, better in every role. It needs no training. Moves search in play from T1 (D252) to now. |
| B | Which network in the app? | (a) `tarok-c4`; (b) keep `tarok-c1` | (a) | With the fix in both, `tarok-c4` beats `tarok-c1` by +0.90 (+0.08 to +1.71; 1,000 deals in eight seatings). The strength steps and the coach's limits were measured on `tarok-c1` and must be measured again for `tarok-c4`. Changes D227 and D313. |
| C | Where does the search choose? | (a) everywhere: the bots, "Namig", the coach, the adviser and the review; (b) only the bots | (a) | The complaint names the cards chosen for the user. Under (b) the coach would praise cards that the bots no longer play. |
| D | One network or several (asked by the user) | (a) plan one test: the networks learn card play from the search's cards; one network, one with a separate output for defence, and a separate network for defence, compared on the same deals; the best goes into the final agent; (b) build separate networks per role and contract now; (c) leave the training as it is | (a) | `tarok-c4`, one network, already defends 4 to 5 points better than `tarok-c1`, so the split is not shown to be needed. The weak signal is the likelier cause (inferred). The test decides it by measurement. It takes the place of the plan for the final fine-tune (D312). Klop and berač are measured first. Every run needs a separate yes (D208). |

## Batch 69 — berač after the replay test, and points in "Zakaj?" (asked 2026-12-16; B answered 2026-12-22, a, see D365; A open)

| # | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The approved stop rule fired: 2 large falls with the old loss, 3 were required. By that rule cause 1 is not confirmed and the work stops there. The new loss was not tried. What next for berač? | (a) test the new loss all the same: the same 40 seeds, judged on the mean change, and if it passes 100 updates in a row and then one run of 1,000 updates; (b) leave berač out of the final agent; (c) teach the bid from played-out deals as labels (the next step named in D310), a new part with its own criteria and a new tool | (b) for now | The weak card play in defence comes first, and it touches every deal. Berač is worth at most about 0.24 points per first bid. (a) takes about 16 minutes of updates on the graphics card (140 × 7 s) plus the start, and code changes in `replay.py`. (c) needs a new tool and time before 5 Jan. **(a) also drops a gate and changes a criterion after its numbers were seen.** (a) and (c) need your yes to training (D208). |
| B | The panel "Zakaj?" still shows points in card play. Its second layer ("Več", already open in the review) lists an estimate per move; sentences T5, T6 and T7 of the first layer state the difference. It opens from "Namig", from the coach and from the adviser. D318 took the number out of the coach's line, the grades and the adviser. | (a) in card play the panel keeps the share of each move and the expected result of the deal, but no points per move and no difference; (b) the panel stays as it is | (a) | Two moves at −55 and −59 show the same difference that D318 hides, and it is too large for card play. |

Criterion for A (a), fixed now, before any update with the new loss. Two things change against criterion 23: the gate on the old loss is dropped, and "the mean is above 0" becomes "the whole 95% interval is above 0".

- 40 single updates with the new loss, on the seeds of the old one. The mean change is above 0 with its whole 95% interval. No fall of more than 5 nats.
- The paired difference to the old loss is above 0 with its whole 95% interval.
- Then 100 updates in a row. The stop rule of criterion 24 does not fire.
- All updates of the test run on copies that are thrown away. If a step fails, no run starts.
- The change is measured on the 72 fixed hands that no update trains on. The interval is the mean ± 2.02 standard errors (t, 39 degrees of freedom).

How strong this test is. With a true gain of +0.4 nats per update, the whole interval lies above 0 in about 23% of tests if single updates spread as with the old loss (SD 2.0), in 69% at SD 1.0 and in 94% at SD 0.7. So a miss would not show that the new loss fails. The rule over 100 updates would stop a loss that works in about 4% of cases at +0.4 nats and in 24% at +0.2.

Code for A (a), in `tarok_train/replay.py`: read a stopped file, drop the gate on the old loss, judge by the interval and the paired difference, put a gate between the single updates and the 100 in a row, and check that the 72 hands are the same ones (mean −30.0267).

## Batch 68 — berač once more, and the way to the final agent (asked 2026-12-15, answered 2026-12-16: "Accept Batch 68"; see D310 to D313)

What the two runs of D309 showed (spec 039, Results, parts 3 and 4):

- The network learned to bid berač in 35 updates and lost it again. The likely cause is in the loss. A replacement passes its first test, on gradients alone. A replay test decides before any long run.
- Run 2's checkpoint 300 has 600 more updates than `toggles-check`. Head to head no difference shows: +0.02 points per deal (−0.23 to +0.28). Against the rule bot, on the same deals, it scores +6.61 and `toggles-check` +5.68.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve part 5 of spec 039 (criteria 19 to 25)? | (a) approve; (b) correct by number; (c) train the bid on played-out values as labels instead; (d) leave berač out of the final agent | (a) | The likely fault is found and the fix is small. Note criterion 25: it asks for a quarter fewer missed berač bids, where criterion 12 asked for half. The most berač can bring is about 0.24 points per first bid. (c) needs a new tool and more time before 5 Jan. It is the next step if (a) fails. |
| B | The yes for training (D208) | (a) the replay test of criterion 23 (180 updates on copies), and the run of 1,000 updates (about 2 h) if the test passes; (b) the replay test only; (c) no | (a) | The test is about a fifth of the run's length and can stop the run before it starts. |
| C | What the final agent is built from (D267, freeze 5 Jan) | (a) the line of fine-tunes: from `toggles-check`, from run 2's checkpoint 300, or from run 3 if it succeeds, one more run with a falling learning rate, with its own plan and yes; (b) from scratch with suit symmetry; (c) `toggles-check` as it is | (a) | The two latest runs from scratch lost to `tarok-c2` (spec 034: −4.8 and −5.8 points per deal). 600 more updates of fine-tuning, with guided bids in them, gained 0.93 points against the rule bot and nothing measurable head to head. A falling rate is a common remedy for a plateau. It is untested on a fine-tune here, and both losing runs from scratch used one (D235). The run's plan picks the starting checkpoint. (c) stays as the fallback. |
| D | Release `toggles-check` as `tarok-c4`, in `models/` only? | (a) yes; (b) not now | (a) | It beats `tarok-c3` by +1.05 points per deal, with no loss under any preset. Run 2's checkpoint 300 is level with it head to head, but it was measured under the Default only. Its `MODEL.md` names the missed probe condition (spec 036, criterion 30). The app changes only with the final agent. |

## Batch 67 — specs 028 and 029, and one point of spec 026 (asked 2026-12-15, answered 2026-12-16: "Accept Batch"; see D314 to D322)

Items A to D are about the draft `docs/specs/029-adviser.md`, F to I about `docs/specs/028-lessons-and-rule-cards.md`. Item E comes from spec 026's measurement (`docs/specs/026-coach-and-grades.md`, Results).

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Spec 029, the adviser: approve criteria 1 to 18 and readings 1 to 7? | (a) approve; (b) correct by number | (a) | They follow D3, D17, D37, D88, D97 and D104. Items B and C change D96 and D104. |
| B | An entry that contradicts an earlier one (D96 says: warn, and it can be kept) | (a) warn and correct; if a rule really was broken at the table, the deal can be ended without a score; (b) keep it, and the advice stops for the rest of the deal; (c) keep it, and loosen the rules in the engine | (a) | No legal deal fits both entries, so the network has nothing to read. Most often one of the two is a typing error. (c) changes the engine. |
| C | The learner's intended move when the agent agrees | (a) it counts as the real move, one tap; (b) always enter the real move | (a) | It saves up to 12 taps per deal. "Razveljavi" corrects it. |
| D | The order of the next app specs | (a) 029 adviser, then 028 lessons, then 027 counterfactual; (b) 027, 028, 029 as in D286 | (a) | G15, G16 and two minutes of the demo (D83) need the adviser. The demo also shows a counterfactual, so 027 is still needed. If time runs out under (a), 027 is what is missing, and D80 and D83 would have to change. |
| E | The points shown for a common move. The coach says about 11 points where a move in card play costs 4.3 on average. Before the first card a gap of 13 to 22 costs 7.5. | (a) no number in card play: the coach still stops there and the grade word stays; (b) keep "približno N točk" everywhere; (c) multiply the number by a measured ratio, per phase | (a) | The order of the moves is right, the size is not. (a) changes D93's banner and D95 ("the number is shown too") in card play, and the lessons and the adviser follow it. (c) rests on one model and one sample, and has to be measured again for the final agent. Please decide E before A and F. |
| F | Spec 028, lessons and rule cards (`docs/specs/028-lessons-and-rule-cards.md`): approve criteria 1 to 15 and readings 1 to 8? | (a) approve; (b) correct by number | (a) | They follow D31, D34, D35, D100 and D101. |
| G | 028: how the deal goes on after the learner's move | (a) with the stored move; (b) with the learner's own move, and the later steps are dropped | (a) | Every step stays valid and can be checked in CI. (b) is coached play, which exists. |
| H | 028: how many lessons first | (a) three (Štetje tarokov, Kje je kralj?, Varovanje monda), then the other three; (b) all six at once | (a) | Three meet G17. The user corrects the texts of three before the same form is used again. |
| I | 028: on which model the lessons are built | (a) now, with steps on which `tarok-c1` and `tarok-c3` agree; (b) wait for the final agent (frozen 5 Jan, D268) | (a) | (b) leaves six days to the Demo Day for the search, the texts and the corrections. Criterion 4 finds the steps that the final agent no longer supports. |

## Batch 66 — spec 026, the coach and the grades (asked 2026-12-15, answered the same day: "I accept all"; see D306 to D308)

The draft is `docs/specs/026-coach-and-grades.md`. One finding touches a decision. D201 says a move with π under 1% is always flagged. Before the first card such moves are expensive (+17 to +331 points). In card play 54 pairs show no loss: +1 (−6 to +8). That is too few to decide, so item B asks to measure first.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve criteria 1 to 27 and readings 1 to 12? | (a) approve; (b) correct by number | (a) | They follow D34, D93 and D95, with the number left out for rare moves (reading 3). Item B changes D201 and may narrow D93. |
| B | The coach and the grades in card play | (a) measure first (criterion 1), then the rule of criterion 2 decides; before the first card D201 stays; (b) keep D201 everywhere, no new measurement; (c) no coach in card play | (a) | The 54 pairs show no loss in card play, but they are too few to rule one out. With (b) a fair player is stopped there about 1.5 times a deal, without evidence. (c) gives up most of the game before it is measured. |
| C | The thresholds in points: blago, srednje, strogo | (a) 13, 9, 6; (b) 22, 13, 9; (c) correct | (a) | Spec 024's proposal. Gaps from 9 up cost points on average. 6 to 9 is not proven, so only "strogo" stops there. Default: srednje. |
| D | The grade borders in points | (a) 3, 6, 11, 22 (spec 024), and a rare move before the first card is at least "napaka"; (b) correct | (a) | On the rule bot's decisions the points alone give 82% best, 9% good, 6% inaccuracy, 3% mistake, 1% blunder. "Best" includes moves under 3 points off. |
| E | Where the grades are shown | (a) in the existing review sections, with a head line and "Ključni trenutki"; (b) the scrubber screen of SC-06 | (a) | The sections exist and open the panel already. The scrubber is a new screen and can follow if time is left. |
| F | The labels: najboljša, dobra, netočnost, napaka, groba napaka | (a) as drafted; (b) correct | (a) | D95 leaves the words to the user. |
| G | Spec 039's GPU trial and this spec at the same time? | (a) yes; (b) one after the other | (a) | They share no files. Criterion 1 runs on the CPU, so it slows the trial a little. |

## Batch 65 — rare contracts, spec 037's check run, two points of spec 025 (asked 2026-12-15, answered the same day: "I accept all"; see D303 to D305)

The finding: the network plays ena and solo tri only. Spec 037's check run would give it under 0.1 tries of odprti berač in 1,000 updates, so it would learn nothing. The evidence and the draft fix are in `docs/specs/039-rare-contracts.md`.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Spec 039: teach the network the contracts it has dropped, berač first | (a) approve spec 039 with its open points A to E as recommended; (b) correct by number; (c) no, keep the network as it is | (a) | Berač is better than the network's bid on 1% of first bids, by 22.7 points. No run so far could find it. |
| B | Spec 037's check run | (a) do not run it; odprti berač and barvni valat stay playable in the app, the network does not bid them, and the D98 note stays; (b) run it after spec 039's trial with guided bids for both; (c) run it as specified | (a) | Odprti berač loses 14.6 points on average when a good player holds all seats. (c) would teach nothing. (b) costs a second run; ask again if spec 039's trial works and time is left. Amends D267: the final agent would not bid the two contracts. |
| C | Spec 025, the sentence P2 "Igralec je morda sam" | (a) drop it; (b) keep it | (a) | The network has no trained signal for it: the mean is between 1e-9 and 9e-9. |
| D | Spec 025, the partner sentence P1 after a kontra | (a) leave out seats already shown as opponents; (b) show them as the network gives them | (a) | A seat that said kontra to the declarer cannot be the partner. The network's head still lists it. |

## Batch 64 — spec 037 part 1: the F4 block under the open hand (asked 2026-12-15, answered the same day: "I accept"; see D302)

Found by criterion 4's test. After odprti berač's first trick the other seats see the declarer's hand. The engine puts those cards in F2 and F3 (the declarer certainly holds them; nobody else can). F4 ("card is unseen") still marks them. `docs/encoding.md` defines F4 as "not in own hand, not played, not shown". The card-location loss counts F4 cards; F5 (own highest card of a suit among the unseen) and F6 (unseen counts and points) read F4 too.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | F4 under the open hand | (a) keep the engine; amend `docs/encoding.md`: "shown" means the talon and the shown discards, and the open hand's place is in F3; (b) change the engine: the open hand counts as seen, as the shown talon does | (a) | Under (b) F5 would mark a defender's card as the highest of its suit while the declarer holds a higher one, open on the table. Under (a) F5 and F6 stay right. The cost of (a) is a few easy targets in the card-location loss; the network reads their place in F3. No network has trained with the switch, so either way breaks nothing. |

## Batch 63 — spec 037 part 1: two points from the build (asked 2026-12-14, answered the same day: "Sprejmem oba"; see D300, D301)

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Reading 5 of spec 037 says barvni valat has no team spots in E7. Spec 036 part 3 built them by the colour rule, and a test wants them. | (a) keep as built, amend reading 5; (b) remove them | (a) | Three defenders against one declarer do cooperate. The measure is built and tested, and costs nothing. |
| B | Line 37 leads a low card of a suit where the open hand holds a higher one. Under the duty to beat the second and third seats often beat it, and the declarer plays under. | (a) keep as written; (b) sharpen it | (a) | `rule-v0` is a baseline without tuning. The playout bot sets the trap, and the network can learn it. |

## Batch 62 — spec 036 part 5: the check run (asked 2026-12-13, answered 2026-12-14: "Sprejmem, zaženi"; see D298, D299)

The run is prepared, not started. Config `src/train/configs/toggles-check.toml` (tarok-c3's config key by key, except the name, seed 36 and the rules plan). The start checkpoint is `tarok-c3` after `rule_inputs.py`; under every preset its outputs equal `tarok-c3`'s under the Default (difference 0 on 500 states). The checks of criterion 28 are a tool, `tarok_train/rules_check.py`, with 18 tests. A review pass simulated the share checks: at three standard errors, read at ten checkpoints, they stop about one healthy run in seven (14%).

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The limit of the share checks in criterion 28 | (a) four standard errors instead of three; the other checks stay at three; (b) three, but a failed share check is reported and does not stop the run; (c) three, as written | (a) | 26 share checks at ten checkpoints make about 140 tests. At three standard errors one healthy run in seven stops for nothing. At four the rate is about 1%. A plan off by 5 points of share (0.20 instead of 0.25) is 5 standard errors off at update 100 and 17 at update 1,000, so four still catches it. |
| B | The run (D208) | (a) a 20-update smoke run (about 3 minutes on the GPU), the checks on it, then the 1,000-update run (about 2 h 10 min; the base run took 2 h 9 min), checked at update 100 and at each checkpoint; the evaluation of criterion 29 after it on the CPU, its time measured on the first match; (b) not now | (a) | The checks catch a broken run within 100 updates (about 13 minutes). The final run needs this check first (D268: the final agent is frozen on 5 Jan). |

## Batch 61 — the checkpoint file and the live demo on a laptop (asked 2026-12-13, answered the same day: "Accept (a), (a)"; see D296, D297)

The talk on Mon 14 Dec is now on a laptop, not the phone of D190. `docs/sprint-1.md` is Draft 3, written as recommended below. Its numbers of 12 Dec stay frozen (D193); spec 038 stays out (D287).

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The live demo (amends D190) | (a) the Pages app in Chrome on the laptop, full screen (F11) at 100%, stored for offline use the evening before; the rule bot, then screenshots as fallbacks (section 9); (b) the phone mirrored onto the laptop with a mirroring tool; (c) no live deal: a screen recording | (a) | The same app and network as D190, with nothing to install. Checked on 13 Dec in an emulated window: at 1366 × 768 in full screen the table, the hand and the bid buttons fit; with the browser bar or at 125% they do not. The session for the review is started the evening before and resumed with "Nadaljuj": "Začni" would close it. (b) adds a cable or a tool that can fail on the day. |
| B | The work of 12 and 13 Dec in the file (amends D287's "the rest stays as Draft 2"; D193's frozen numbers stay) | (a) a dated section 12 (spec 033's rest with G6, E2, E4 to E6; spec 036 parts 1 and 2) and a status table at the top; sections 1 to 8 unchanged; (b) Draft 2 as it was, with only the demo change | (a) | G6 moved from "not started" to reported, and the toggles are built in the engine. The file then shows the state on the day of the talk. The frozen numbers stay as they were. |

## Batch 60 — spec 036: the test method for the scoring toggles (asked 2026-12-13, answered the same day: "Sprejmem (a)"; see D295)

Criterion 3 asks for each value's test to be "a deal or a scoring case written out by hand". The play values (S14, S18, S40) are tested that way. The nine scoring values are not. Each test takes the first 25 seeded deals that show its case, plays each again under the Default and under the value with the same actions, and checks every part of every seat. The planted-error run caught all 14 wrong rules. Details in spec 036's Results.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The test method for the scoring values | (a) accept the replayed seeded deals as written; amend criterion 3 for the scoring values; (b) also add one deal written out card by card per scoring value (about 10 deals, half a day) | (a) | Each case is checked on 25 deals, and the second scorer checks 6,000 deals per rule set on its own. A written deal would add a readable example but no check that is not already there. |

## Batch 59 — team play after the control run (asked 2026-12-13, answered the same day: "Sprejmem"; see D292 to D294)

The numbers are in spec 038's part 4 results. In short:

- Strength: `tarok-c3` against the control (w = 0): −0.07 points per seat-deal (−0.33 to +0.19), no difference shown. Against `tarok-c2` the control has +0.78, `tarok-c3` +0.75.
- Part 1's cost: +0.39 for both, each on its own yardstick; no difference shown.
- E7: in two rows `tarok-c3` takes more from a teammate than both other models, and in two it smears more. This is consistent with the shaping. No difference in points is shown.
- So the shaping at w = 1 showed no gain on D291's yardstick.

D291 named the next variant if the shaping causes the takes: a potential that does not pay for overtaking a teammate. The takes are consistent with the shaping, so D291 points to that variant. A asks again because of the new fact: the shaping showed no gain in points at all. The take-or-keep spots are not shown to cost more under `tarok-c3`, but the intervals are wide.

Part 1 measures only card play where a teammate already wins the trick, and its losses come out low by design (reading 2). So +0.39 is a low estimate of what team play costs. It does not show that the room is small.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The next team-play step | (a) Build D291's variant as spec 039. Cost: about 1 day of work, a 2 h run (its own D208 yes), about 3.5 h of CPU evaluation (E1, E7, part 1). Spec 036 part 1 moves back about a day (D286). (b) Close the line: spec 038 is done as a miss, no shaping in the final agent's run. Amends D267: the final agent gets no team-play fix; E7 and part 1 are measured on it and reported. (c) Pause, not close: specs 036 and 037 part 1 first (D286). Then, if time is left before 5 Jan (D268), a team-play batch from the review's improvements: one shared yardstick, a wider cost measure, then a variant. (d) A wider cost measure now (leads, partner finding, the king call), before any new run; about 1 to 2 days | (c) | The shaping at w = 1 bought nothing measured, and D291's variant only removes its side effect. The final agent needs specs 036 and 037 by 5 Jan. (c) keeps team play open (D269, D282) without delaying them. The risk: if time runs short, the final agent goes in without a team-play fix, as in (b). |
| B | Where spec 036's check run starts (D285 A a, D290) | (a) `tarok-c3`, as decided; (b) the control: release it as `tarok-c4` (f16, `MODEL.md`, golden check) and start from it | (a) | The two are level in strength (no difference shown). (a) keeps D290 and costs nothing. (b) costs a release; in exchange it starts from a model without `tarok-c3`'s extra takes. Those takes stay in `tarok-c3`'s weights when the push stops, but they are not shown to cost points. |
| C | The control's weights | (a) keep them in the run folder only: `src/train/runs/` is untracked, so they exist only on this PC; the results stay in `src/bots/results/eval/team-control-c2/`; (b) release as in B (b) | (a) | Under B (a) nothing uses them. Its E1 runs could not be repeated from the repo alone. If that matters, (b). |

## Batch 58 — spec 038: after the run (asked 2026-12-12, answered the same day: "Sprejmem"; see D289 to D291)

The numbers are in spec 038's Results, part 3. In short: smearing rose +4.1 and +7.8 points in the two partner-known rows, short of the +10 of D280, so the run missed its success criterion. The new model is stronger: +0.75 points per seat-deal against `tarok-c2` (+0.50 to +1.00), +5.80 against `rule-v0` (`tarok-c2` +4.47). Part 1's cost fell from +0.53 to +0.39 per seat-deal, on a yardstick that moved with the model. Takes from a teammate rose in two rows and now cost a little. The new model also had 1,000 more updates, so the gain may be partly the extra training.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | A control run (D208) | (a) yes: `team-shaping-c2.toml` with `shaping_weight = 0.0`, everything else the same, from `tarok-c2`, 1,000 updates (about 2 h 10 min on the GPU); then E1 against `tarok-c2` and the new model, and E7 (about 1 h on the CPU); (b) no: count the gain as the shaping's | (a) | Only this run splits the gain between the shaping and the extra training. It also shows whether the extra takes come from the shaping. Whether the shaping goes into the final agent's run (D267) depends on it. |
| B | The new model's weights (criterion 18) | (a) release it now as `tarok-c3` in `models/`, f16 with `MODEL.md` and the golden test; spec 036's check run starts from it (D285 A a); (b) after the control run; (c) not at all | (a) | It is the strongest model measured, whatever the cause of the gain. The control run does not change that. |
| C | How the next team-play step is judged and what it is | (a) chase the smearing target: w = 2 from the new model, 1,000 updates; (b) judge team-play runs by strength and part 1's cost, not by the smearing share; study the takes first with the control run, then, if the shaping causes them, a potential that does not pay for overtaking a teammate; (c) put w = 1 into the final agent's run as it is | (b) | Part 1 on the new model says more smearing at the declarer's side's partner-known spots would cost points (2.05 against 0.63 per spot); at the other partner-known row the two overlap. That yardstick moved with the model. The extra takes now cost a little. Spec 038 stays a miss; this changes only how later runs are judged. |

## Batch 53 — spec 038: the shaping term before the run (asked 2026-12-12; answered: D283, (b))

The review of part 2 found this. With lambda 0.95, the shaping term is S_k = −Φ_k + 0.05 × Σ 0.95^(j−k) Φ_(j+1) (reading 9 b). The first part, −Φ_k, depends only on the state at decision k. It moves no expected gradient, but it adds noise to every advantage. The advantages are normalised per minibatch, so that noise also shrinks the real signal. Φ reaches about 0.5 at a lead of 35 points, the size of a typical advantage. The second part is the push. In the smoke run the mean |S| was 0.048, of which the push alone was 0.019.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Which term enters the advantage | (a) S as approved (D274), with −Φ_k; (b) S + Φ_k: the push alone | (b) | The same expected gradient with less noise. The critic already counts the lead; −Φ_k counts it a second time. The run then tests the push, not the push plus noise. |

## Batch 52 — spec 038: the gate after part 1 (asked 2026-12-12, answered the same day: "Sprejmem"; see D279 to D281)

Part 1's numbers are in spec 038's Results. In short: the errors at team spots cost +0.53 points per seat-deal (+0.29 to +0.76). About three quarters of it is where the partner is known. It is in which card the seat gives when the trick's winner is fixed, not in taking a teammate's trick. `rule-v0`'s card is level with the played card. The highest card is clearly worse where the partner is hidden and level where the partner is known. On the real cards the played card beats `rule-v0`'s card and the highest card by about 0.9 points per spot, so the redraw may misjudge the model's card.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Is the gate of D277 met? | (a) yes, on the point estimate: build part 2, then the run; (b) no, the interval and the true-deal check say the cost may be smaller: no shaping run, a new batch on the agent's other work | (a) | +0.53 meets the gate as written. Most of the cost is in giving points where the partner is known, which is what the shaping rewards. Risk: the shaping also pushes where the partner is hidden, where smearing costs; E7 and part 1 per row at checkpoints 500 and 1,000 watch it. A miss gets a written review (D269). |
| B | Success (D273, criterion 16): the condition that smearing rises 10 points in each of E7's five rows | (a) keep it; (b) the rise of 10 points only in the two rows where the partner is known; the other three rows are reported; the two strength conditions stay | (b) | Part 1 shows smearing costs where the partner is hidden (+2.28 per spot on the declarer's side). A rise there would count as success while it loses points. Where the partner is known, the highest card is level or better. |
| C | The run (D208) | (a) yes now, if part 2's tests and the 20-update smoke run pass; (b) ask again after part 2 | (a) | The run can start the same day as part 2 is done. The trade-off: you give the yes before you see part 2's code and smoke run. The early checks of criterion 13 still stop a broken run. |

## Batch 51 — spec 038: criteria and open points (asked 2026-12-11, answered the same day: "Sprejmem"; see D274 to D278)

Spec 038 (`docs/specs/038-team-play-shaping.md`) follows Batch 50. Part 1 measures on the CPU what `tarok-c2`'s team-play errors cost, in E1's points per deal. Part 2 builds the shaping. Part 3 is the run, with its hypothesis, early checks and the meaning of each result written before it (D269).

Two findings of the review pass change what Batch 50 said:

- Batch 50 B said the shaping gives each card its own signal and keeps the goal. With a critic that learns the shaped values (form a), the advantages become exactly the unshaped ones once the critic has learned them. The push lasts only while the critic lags. Claude's error in Batch 50.
- Form (b) keeps the push for the whole run: the shaping goes into the policy's advantage only, the critic stays as it is. It values card points a little beyond the score. This amends D271 in part, so it is asked here.

Also: E7's criterion 14 moved the declarer side by only 0.6 card points, although `tarok-c2`'s opponents smear far less than `rule-v0`'s. The cost may be small; part 1 settles it.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Where the shaping enters | (a) in the difference part, learned by the critic; (b) its own term in the policy's advantage, no critic | (b) | Under (a) the push fades once the critic learns it. (b) keeps it for the whole run; the strength criteria guard against overvaluing card points. |
| B | The weight w | (a) 1.0, the difference part's own scale; (b) 0.5; (c) 2.0 | (a) | Under (b) of A the push is then about half the lead held over the next tricks. |
| C | Part 1's sample | (a) 400 spots per E7 row, 32 draws per spot, if the timing says at most 12 h; (b) 200 spots, 16 draws | (a) | An interval per row in one night on the CPU. |
| D | Gate before the run | (a) the run is asked for if the cost at team spots is at least 0.5 points per seat-deal in E1's unit; below that, a new batch; (b) the run regardless | (a) | If the errors cost little, the run would fix the wrong thing. 0.5 is about a tenth of `tarok-c2`'s +4.47 over `rule-v0`. |
| E | Spec 038's criteria | (a) approved; (b) changes | (a) | They follow Batch 50, with A as amended here. |

## Batch 50 — team play: the first step and the first run (asked 2026-12-11, answered the same day: "Sprejmem"; see D270 to D273)

Facts (spec 033 Results, E7): `tarok-c2` gives a winning teammate its highest-point card in 26% to 34% of spots with a choice, random play 34% to 38%, `rule-v0` 37% to 66%. Where it can take a teammate's trick or leave it, it takes it in 52% to 81% of spots. This holds with a partner and among the defenders of a declarer alone (D263).

Checked in the code: the reward is one number at the end of the deal (`src/engine/src/encode/reward.rs`), gamma 1.0, GAE lambda 0.95 (`src/train/configs/*.toml`). Teammates get the same reward, so the goal already rewards cooperation. The network sees its role and the partner once public (`docs/encoding.md` B4, B6) and has a partner-seat target in training. A card's points reach the score only through the difference, rounded to 5, and the win threshold.

Inferred, not tested: the cause is credit assignment. A smeared card changes the end reward by a few points among many other choices, so the signal per card is weak and noisy. Self-play may also settle where no seat punishes a seat that does not cooperate.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | First step, before any run | (a) measure what the team-play errors cost: at E7's spots, redraw the hidden cards, play each legal card, finish the deal with `tarok-c2` in all seats, compare the model's card with the best; on the CPU, about 1 day, with the redraw already built; (b) no measurement, train at once | (a) | D269: it shows how many points a fix can win and which error costs most, so the run's goal is set from data. |
| B | The change the first run tests | (a) potential-based shaping: after each trick, a seat gets w × the change in its team's card-point lead; the shaping sums to zero over the deal, so the goal does not change (Ng, Harada and Russell, ICML 1999; known result, not re-read this session); (b) a plain reward for team card points (changes the goal: it may chase points over the game); (c) no reward change, only more updates | (a) | It gives each card its own signal and keeps what the agent plays for. |
| C | Where the first run starts | (a) a fine-tune of `tarok-c2` with this one change, 1,000 updates, about 2 h; (b) from scratch with suit symmetry and the change, about 8 h | (a) | One change against the same net, so the result points to the change. The final agent from scratch (D267) is its own batch after this run. |
| D | What counts as success, fixed before the run | (a) all three: E7's share of high cards to a winning teammate rises by 10 points or more in the groups with a partner and among the defenders of a lone declarer; against `tarok-c2` the interval of h is not below zero; against `rule-v0` not worse than `tarok-c2`'s +4.47 beyond its interval; (b) E1 only | (a) | Team play is the goal, but not at the cost of strength. |

After a run that misses (D269): a written review of bugs, settings and measurement, then the next variant (another w, the measurement of A redone, or from scratch).

## Batch 49 — when the work on the agent starts (asked 2026-12-11, answered the same day: "Se strinjam"; see D266 to D268)

The user: `tarok-c2` is not the final agent for 11 Jan; the improvements discussed are urgent. Under D242 and D264 no training was planned, and team play would wait for the end of spec 033, near 16 Dec. A run of 3,000 updates takes one night; about 25 nights are left before a freeze. The app still plays `tarok-c1` (D227) and refuses encoding version 2.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | When the work on the agent starts | (a) now, beside spec 033; (b) after spec 033, near 16 Dec | (a) | Every night without a run is lost; the rest of spec 033 runs on the CPU. |
| B | What goes into the final agent | (a) team play, the rule toggles (036), odprti berač and barvni valat (037); (b) team play only; (c) (a) and search in play | (a) | That is the T0 scope. Search in play takes longer; G6 shows what it gives. |
| C | When the final agent is frozen | (a) 5 Jan; (b) 1 Jan | (a) | Three days after the exam remain for the app and the report. |

## Batch 48 — the next training step after the check run (asked 2026-12-11, answered the same day: "Vsa priporočila"; see D264, D265)

D250 asks again after the check run. Facts (spec 034 Results):

- The 4 × 256 check run (checkpoint 2,500) loses to `tarok-c2` by 5.8 points per deal; the 6 × 256 run (3,000) by 4.8.
- The 6 × 256 net never played solo tri as declarer; the 4 × 256 net took it up near update 1,000. Its own solo tri bids win it points. Both lose about the same where `tarok-c2` declares solo tri; the 4 × 256 net loses more where `tarok-c2` declares ena.
- By the reading set before the run, taking up solo tri points to the size as the cause of the missing solo tri. D250's condition for 6 × 384 ("the size is not the cause") is not met.
- A run of 3,000 updates takes about 7.7 h (2,540 took 6.5 h); 6 × 384 about 18 h. 31 days are left to 11 Jan; team play is the user's priority (D263).

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The next training run | (a) none now: `tarok-c2` stays the model; the two runs go into the report as a finding; (b) the check run resumed from 2,500 to 3,000, about 1.5 h; (c) a second seed of the 4 × 256 or 6 × 256 config, about 7.7 h; (d) an ablation, 4 × 256 without one spec 034 change, about 7.7 h; (e) 6 × 384, about 18 h | (a) | Neither run beats `tarok-c2`, and one more run tests one cause among several. The machine is needed for the spec 033 runs, and team play needs its own plan first. (e) is out by D250's own condition. |
| B | Earlier checkpoints of the check run | (a) match checkpoints 1,500 and 2,000 against `tarok-c2` on the CPU, 10,000 deals × 8 seatings, about 1 h; (b) no | (a) | No training is needed. It shows whether the net was stronger before solo tri rose to 60% and more, and may find a checkpoint worth keeping. |

## Batch 47 — spec 033, the evaluation suite (asked 2026-12-10, answered the same day: "Vsa priporočila"; see D255 to D261)

Spec 033 is drafted from D215, D244, D245 and D251: `docs/specs/033-evaluation-suite.md`. It is built on the CPU while the check run of D249 trains (D232).

Facts and estimates (2026-12-10): in the arena a network decision takes about 6 ms on one CPU thread (inferred from the 6 × 256 match against `tarok-c2`: 80,000 deal-plays of about 60 decisions in 2,434 s on 12 threads). A playout from a mid-deal position to the end is about 25 decisions, so about 0.15 s with the network and well under 1 ms with `rule-v0`. The GPU run uses 6 threads, so the suite shares the CPU with it.

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | The criteria of spec 033 | (a) approve 1 to 20 and readings 1 to 5; (b) correct some | (a) | They follow D215, D244, D245 and D251 part by part. |
| B | Size of E2 (decision loss), six kinds of decision, at most 8 actions each, the same redraws for every action | (a) 500 positions per kind, 16 redraws per action: about 2 h on 12 threads; (b) 1,000 and 32: about 6 h; (c) 2,000 and 32 as Batch 39 said: about 12 h | (a) | Means over 500 positions are tight enough to rank the kinds. (b) can follow for the final report if a kind looks weak. |
| C | Who writes the fixed test hands (E4) | (a) Claude, from the sources, each checked by playouts; the user reads the list; (b) the user; (c) Claude writes 20, the user adds more | (a) | The playouts check each answer, and the user's reading catches a wrong idea of the game. |
| D | The record export (E5) | (a) "Izvozi zapise iger" in Settings: one JSON file of the records the app keeps; (b) no export now, E5 later | (a) | It is the only way to measure the user's own games, and it is a small change. |
| E | Budget of the playout bot (G6) | (a) 32 redraws per action, about 50 ms per decision; (b) 128 redraws, about 200 ms; (c) both, two matches | (c) | G6 has no pass or fail; two budgets show how the agent compares as search gets stronger. Each match is about half an hour. |
| F | Order of the parts | (a) the redraw, then E1, E3 and E8 (from arena matches), E7 team play, the playout bot and G6, E2, E4, E5, E6 last; (b) as numbered | (a) | E3, E7 and E8 answer D245 and D246 first and are cheap. E2 is the longest run and goes after its base is tested. |
| G | Where specs 036 and 037 go among 025 to 030 (D242 fixed 033 first and 036 before 037, not the rest) | (a) 033, 036, 037, then 025 to 030; (b) 033, 025 to 030, then 036 and 037; (c) 033, 036, 025, 026, 037, 027 to 030 | (c) | 036's fine-tune trains on the GPU while 025 and 026 are built; 037 needs 036's rules screen; the T0 product still gets most of the time before 21 Dec. |

## Batch 46 — the plan to 11 January (asked 2026-12-10, answered the same day: "Vsa priporočila"; see D242 to D254)

The user, 2026-12-10: "Po spremembi designa in evalvaciji začni planirati vse kar sva govorila", and the other contracts and rule changes are to be included. Spec 035 is live and the 6 × 256 run is evaluated (spec 034 Results). A separate Opus pass checked the facts below against the repo before the batch was asked.

Facts (checked 2026-12-10):

- Dates (`course-requirements.md`): the sprint-1 file on Sun 13 Dec, the checkpoint talk on Mon 14 Dec, the sprint review on Mon 21 Dec, the exam on Mon 4 Jan, Demo Day with the report and the code on Mon 11 Jan. 32 days are left.
- Not built in T0 (D80, D196): explanation panel (025), coached play and review grades (026), attribution and counterfactual (027), lessons and rule cards (028), adviser (029), evaluation, demo and report (030); the screens SC-07 (rules and presets) and SC-08 (levels); the search benchmark of G6 (no search bot exists). Spec 033 (evaluation suite, D215) is not drafted. No section of the report is written: only the stack table and the generated tables exist. C13 (the figure of G3) and C16 are still open.
- Rule switches: the engine plays the Default value of all 12 T0 toggles (`rule-switches.md`: S6, S14, S15, S18, S22, S25, S26, S28, S29, S31, S32, S33) as fixed rules. Only S6 has a switch, shared with S7 barvni valat (a T1 toggle; spec 010). The other values of the remaining 11 are not built. Nine of the 12 change only the score (S15, S22, S25, S26, S28, S29, S31, S32, S33); the network already has inputs for them (encoding block G1, fixed at Default). The app plays only Default.
- Odprti berač and barvni valat: the switch reaches only the engine core. The training environment, the Python binding, the bots, the arena, the WASM build and the app do not pass it; `record.rs` refuses a deal played with it on, so the deal record and review would break; `rule-v0` has no play for either contract. D44 pins S6 and S7 off until T1.
- Team play: each seat's reward is its entry minus the mean of the other three (`reward.rs`). The partner writes the declarer's entry (S26 a), so both get nearly the same reward (the mondfang, the +70 of a cancelled radelc and the failed-claim penalty are individual). Inferred, not measured: the weak cooperation is a learning problem, not a reward problem. Cooperation is not measured yet.
- Models: the 6 × 256 run loses to `tarok-c2` and `tarok-c1` by 4.8 points per deal; it never took up solo tri (it stayed at about 1% of deals from update 250, before the decay began at 2,000). `tarok-c2` beats `tarok-c1` directly by 0.37 points per deal; the app plays `tarok-c1` (D227).
- GPU time: 3,000 updates take about 6 h for 4 × 256 (measured 6.07 h), about 9 h for 6 × 256 (D230, an estimate), 18 h or more for 6 × 384 (Batch 39). Runs need no attention, but an interruption loses the work since the last checkpoint (every 100 updates).

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Order of the work to 11 Jan | (a) T0 product and report first (033, 025 to 030, SC-07, SC-08, the report); agent work on the GPU beside it; (b) agent first (team play, contracts, bigger networks), T0 cut to fit; (c) agent work to 21 Dec, T0 and report after | (a) | Demo and code are 25% and the report 25% of the grade (course requirements D3, D4). GPU runs go on beside the app work. |
| B | T0 scope | (a) keep all of T0; check it at the sprint review on 21 Dec and cut then if needed; (b) move attribution (027) to T1 now; (c) also move the adviser (029) to T1, which reverses D3 | (a) | Specs 019 to 035 took one to three days each, but 025 to 030 are bigger. A check on 21 Dec still leaves three weeks. |
| C | What spec 033 adds (its timing is decided: built while the GPU trains, D232) | (a) the six parts of D215, plus two: team play (item D) and a paired comparison per contract against `rule-v0` and `tarok-c2` (E3 already gives each contract's bid rate, win rate and points); (b) the six parts only | (a) | Items D and E need these numbers, and the tables go straight into the report. |
| D | Team play | (a) measure first in spec 033: points the partner smears onto the declarer's tricks, the called suit led, tricks left to the partner, against `rule-v0` and random play; then a batch of fixes; (b) change the training now; (c) after the course | (a) | The reward already pays for cooperation, so the fix is not obvious. A measurement shows where the agent fails. |
| E | Separate networks per contract | (a) decide after spec 033's per-contract numbers; (b) a shared trunk with heads per contract group in the next run; (c) separate networks | (a) | Rare contracts would get few samples alone. Only a measured weak contract justifies the cost. |
| F | Odprti berač and barvni valat | (a) a spec (037) after item G: the switch through the environment, binding, bots, arena, records, WASM and app (the open hand of odprti berač, the raise to barvni valat), the agent with the D98 note, trained later; S6 and S7 stay one switch; this moves them from T1 to T0 and changes D44; (b) the same with S6 and S7 split into two switches; (c) T1 as D44 says, after 11 Jan | (a) | The user asked for them. Keeping one switch is how the engine is built; splitting adds work and tests. It comes after G because G builds the rules screen it needs. |
| G | The 12 T0 rule toggles and SC-07 | (a) a spec (036) after 033: the other values of the 11 toggles in the engine, bots and app; the SC-07 rules screen with presets; a fine-tune of `tarok-c2` with the 9 scoring toggles drawn at random, as D47 says; S14 and S18 off Default carry the D98 note; S40's other value ("any order") selectable with the same note (C14 as recommended); (b) the same without the fine-tune, every non-Default value with the D98 note (changes D47); (c) the 9 scoring toggles only; (d) T1, G1 changed | (a) | They are T0 (D47, D80) and G1 counts them. The network already has the inputs, so the fine-tune needs no new shape and runs on the GPU beside the app work. |
| H | The next GPU run (asked under D208: a yes here starts it) | (a) a check run: 4 × 256 with the three spec 034 improvements, 3,000 updates, about 6 h; it shows whether the size or the improvements cost the solo tri, but not which improvement; (b) 6 × 256 from checkpoint 2,000 without the decay, 1,000 updates, about 3 h; it tests only the decay; (c) 6 × 256 again without decay, 6,000 updates, about 18 h; (d) 6 × 384 (D213), 3,000 updates, 18 h or more; (e) no run now | (a) | The 6 × 256 run skipped solo tri before the decay began, so (b) tests the least likely cause. (a) is the cheapest run that separates size from the improvements. |
| I | 6 × 384 (D213, D228) | (a) only if item H shows the size is not the cause; asked again then; (b) now, after H; (c) not before 11 Jan | (a) | A bigger network that skips solo tri would lose the same way. |
| J | The search benchmark of G6 | (a) a playout bot in Rust (sampled hidden hands, `rule-v0` rollouts) built in spec 033 and measured against the agent; it is also the first step of search in play; (b) drop G6 from the report as not met | (a) | G6 is T0 and reported without pass or fail. The same bot serves search in play later. |
| K | Search in play (D214, D237) | (a) T1, after T0, on top of item J's bot; (b) now | (a) | It needs engine and app work; T0 comes first. |
| L | SC-08, the levels screen | (a) a part of spec 030 (the levels and their strength lines already exist in the Play setup); (b) its own spec now | (a) | The content exists; the screen is small. |
| M | A realistic beginner (C17) | (a) after the course (T2); (b) a small spec after 21 Dec: a rule bot that makes typical beginner mistakes; (c) a network trained on weaker play | (a) | Nothing in T0 needs it. (b) is cheap if there is time after 21 Dec. |

Fixed, not asked: `docs/sprint-1.md` is refreshed on 12 Dec and frozen (D193), with `tarok-c2`, the 6 × 256 result and the new look added.

## Batch 45 — spec 035, the app's new look (asked 2026-12-10, answered the same day: A, B, C as recommended, D (a): live at once; see D240, D241)

The user, 2026-12-10: "Make sure the new design is in the app soon". Spec 035 is drafted: `docs/specs/035-redesign-c3b.md`. It is built as soon as A is answered, while the 6 × 256 evaluation runs on the CPU.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Spec 035: criteria 1 to 18 and readings 1 to 3 | (a) approve; (b) correct by number | **(a).** |
| B | Spec 019's craft look (warm palette, three serif families, noise overlay, clip-path diagonals, clay shadows) | (a) dropped; its look criteria are replaced by spec 035's; (b) keep some of it (name which) | **(a).** C3-B was chosen against it; mixing the two gives neither look. |
| C | The font | (a) Atkinson Hyperlegible, one family, as in C3-B. It is a sans-serif, made for legibility; the style checker's "no sans-serif" rule goes; (b) a serif body with Atkinson for numbers and labels | **(a).** The user named the fonts as a main reason the old look did not work; C3-B was picked with this font. |
| D | When it goes live | (a) on GitHub Pages when the four commits pass CI, as every app change so far; (b) only after the user checks the screenshots | **(b).** It changes every screen. The screenshots go to the user first; one word puts it live. |

## Batch 44 — spec 034, the training improvements (asked 2026-12-09, answered the same day: A, C, D, E, F as recommended; B left to Claude; see D233 to D238)

D229: the improvements of D214 are built before the next run. Spec 034 is drafted: `docs/specs/034-training-improvements.md`. The GPU waits until it is built; the yes for the memory trial and the 3,000-update 6 × 256 run (D230, D231) stands.

Found while drafting: suit symmetry as Batch 39 F2 put it ("each training deal gets its suits permuted at random") adds nothing. Training deals are already random, and a permuted random deal is just another random deal. Claude's error. Item B gives the two forms that work.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Spec 034: criteria 1 to 19 and readings 1 to 5 | (a) approve; (b) correct by number | **(a).** |
| B | The form of suit symmetry | (a) a canonical suit order per seat and deal, from its dealt hand (encoding version 2). The network never sees which real suit is which, so what it learns for one suit holds for all four. Touches the engine encoding, the bots, the WASM crate and the app; `tarok-c1` and `tarok-c2` keep version 1. About a day of code (estimate); (b) augmentation: each trained decision is also trained as a suit-permuted copy. About 60% more update time per run, and the copy's old probability is not known exactly, which bends the PPO ratio; (c) leave suit symmetry out; C and D take a few hours, so the run starts sooner | **(a).** It is the form that works with fresh random deals and costs nothing at play time. The gain is inferred, not measured: the run shows it only mixed with the other changes. |
| C | `rule-v0` in the pool | (a) 10% of deals get 1 to 3 rule seats, as Batch 39 put it; (b) 20% | **(a).** The agent meets another style of play without losing much of its self-play data. |
| D | The learning-rate schedule | (a) fixed for the first two thirds, then linear down to a tenth (3e-4 to 3e-5); (b) cosine from the first update down to a tenth | **(a).** The first two thirds train as `tarok-c1` did, so its checkpoint at the same update compares. |
| E | The entropy targets of the run | (a) `tarok-c1`'s targets (D136, announcements 0.25); (b) the halved early targets of D211 | **(a).** The fine-tune with the halved targets scored lower against `rule-v0`; a run from scratch needs more exploration than a fine-tune. |
| F | Search in play (D214 item 1) | (a) its own spec after 033: it changes play, not training; (b) in spec 034 | **(a).** It needs a Rust playout and a check of the 500 ms limit on the phone; the runs do not need it. |

## Batch 43 — the app's model and the bigger-network runs (asked 2026-12-09, answered the same day: A a, B c, C the user's own: build the improvements first, D a, E a, F a; see D227 to D232)

The user, 2026-12-09: "We can release it. The pc is now free, can we train the other networks we discussed, with the improvements already?" The networks are the two trials of D213 (6 × 256; 6 × 384 with feed-forward 1,536). D216 had spec 033 (the evaluation suite) before them. No run starts without the user's yes on its config, length and GPU time (D208).

Facts (checked 2026-12-09): `tarok-c1` (4 × 256) took 7.1 to 7.3 s per update with 512 tables, peak 4,570 MiB under a limit of 5,000 MiB; the acting cache took 2,080 MiB. Built and on in every new run: the failed-claim penalty (engine 0.5.1). Built as a config choice: the halved early targets of D211. Not built: suit symmetry, `rule-v0` in the pool, learning-rate decay (D214 items 2 to 4). The bigger networks start from scratch: `--init-from` needs the same architecture.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | The app's model | (a) keep `tarok-c1` in the app; `tarok-c2` is a release in `models/` only; (b) switch the app to `tarok-c2`: three temperature matches first (about 1 hour of CPU), `strength.json`, `model.ts` and the app tests | **(a).** The app shows one line, against Pravila, and `tarok-c2` is 0.37 points per deal lower there. Switch later if the suite (spec 033) shows it better against people's play. |
| B | Which network first | (a) 6 × 256 (about 5.3 M parameters); (b) 6 × 384, ff 1,536 (about 11.5 M); (c) both, 6 × 256 first | **(c).** 6 × 256 is cheaper and fits the phone limit with margin; its result tells whether 6 × 384's cost is worth it. Each run is asked again before it starts. |
| C | The recipe | (a) `tarok-c1`'s recipe (D136 targets) with the penalty, which is now always on; (b) as (a) with the halved early targets of D211; (c) first build learning-rate decay (D214 item 4; about 1 to 2 hours of code, tests first), then (a) with it | **(a).** The comparison with `tarok-c1` then shows the size alone, plus the penalty. The halved targets came with a lower line against `rule-v0` in the fine-tune, so they are not proven. |
| D | Length of the 6 × 256 run | (a) 3,000 updates, about 9 hours (estimate: 1.5 × the compute per update); (b) 6,000 updates, about 18 hours | **(a).** `tarok-c1`'s checkpoint at 3,000 exists, so the comparison at equal updates is ready. Continue with `--resume` if it is still gaining. |
| E | Memory | (a) a memory trial of 20 updates first (about 5 minutes); 512 tables if the peak stays under 5,000 MiB, otherwise 384; (b) 384 tables without a trial | **(a).** The acting cache grows with the layers (estimate about 3,100 MiB at 6 layers); the trial measures it. |
| F | Order against spec 033 (D216) | (a) the run now; spec 033 is drafted and built while the GPU trains; (b) spec 033 first | **(a).** The GPU is free now, and the suite needs no GPU. |

## Batch 42 — spec 032 criterion 27, the temperature steps (asked 2026-12-08, answered the same day: A a shown as 0, 0.5 and 1, B b, C a; see D222 to D224)

The four matches ran (criterion 26; table and paired differences in spec 032, Results, part 1b). Against `rule-v0`, in points per deal: T = 0: +5.3, T = 0.5: +5.1, T = 1: +4.7, T = 1.5: +4.2, T = 2: +3.6, T = 3: +2.4. Every T beats Pravila. Every pair of temperatures differs in the paired per-deal comparison.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Which steps | (a) three: T = 0, 1.5, 3 (+5.3, +4.2, +2.4); (b) four: T = 0, 1, 2, 3 (+5.3, +4.7, +3.6, +2.4); (c) two: T = 0, 3 | **(a).** The gaps are even and clear: h falls 0.022 and then 0.035 per deal. With four steps, neighbours are 0.6 to 1.2 points apart, which a player will hardly feel. |
| B | Slovenian names, strongest first | (a) Ostro, Zmerno, Sproščeno; (b) Težko, Srednje, Lažje; (c) Mojster, Izkušen, Rekreativec | **(a).** They say how the agent plays, not how easy it is. Even the weakest step beats Pravila by 2.4 points, so "lažje" would promise too much. |
| C | A weaker step past T = 3 | (a) no, stop at T = 3; (b) one more match at T = 5 (about 25 minutes of CPU), then decide on a fourth step | **(a).** A higher T moves card play toward random moves, not toward a human beginner. The real beginner stays C17. |

## Batch 41 — spec 032 part 1b, the temperature steps (asked 2026-12-08, answered the same day: A a; see D221)

Batch 40 is answered (D217 to D220). Part 1b is drafted in spec 032: readings 5 to 7 and criteria 23 to 32. In short:

- `Tempered(T)`: most likely before the first card, temperature T in card play. T = 0 and T = 1 must play exactly like `likely-everywhere` and `likely-before-play`, so the two existing matches count for them.
- Four new matches against `rule-v0`, T = 0.5, 1.5, 2 and 3, 10,000 deals each, about 27 minutes of CPU each (from part 1's run times). No GPU, no training.
- Claude then proposes two to four steps with Slovenian names. A step must beat Pravila. Neighbouring steps must differ measurably, judged by the paired per-deal difference of their matches; separate intervals against `rule-v0` already overlap for T = 0 and T = 1. The steps go to the user before the app code.
- The setup sheet shows the steps under "Agent", the strongest preselected, each with its own line. The choice is kept. A session keeps its step; snapshots of the level "net" go to version 3 and store T in hundredths.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Spec 032 part 1b: readings 5 to 7, criteria 23 to 32 | (a) approve; (b) correct by number | **(a).** It follows Batch 40 as answered; the steps themselves come back to the user after the numbers. |

## Batch 40 — spec 032 criterion 6, the choice rule of the app (asked 2026-12-08; answered the same day: A to D as recommended, after the user proposed a temperature in card play; see D217 to D220)

The table below is the first form of Batch 40. The user proposed instead: most likely before the first card, a temperature in card play, usable as difficulty. Claude's second form had four items: A most likely before the first card; B a few fixed steps, each measured, steps weaker than Pravila dropped; C the strongest step as default; D built now in spec 032. The user agreed to all four.


Part 1 of spec 032 is built. Measured on `tarok-c1`, 10,000 deals in eight seatings each (spec 032, Results). Points per deal are h × 50.

| A | B | h (95% interval) | Points per deal |
|---|---|---|---|
| likely-before-play | rule-v0 | +0.094 (+0.089 to +0.100) | +4.7 |
| likely-everywhere | rule-v0 | +0.106 (+0.100 to +0.111) | +5.3 |
| likely-everywhere | likely-before-play | +0.014 (+0.011 to +0.017) | +0.7 |

Criterion 6: the direct match excludes zero in favour of `likely-everywhere`, so the choice goes to the user. D212: the user plays a few deals with part 1 first.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | The choice rule of the level "Agent" in the app | (a) keep `likely-before-play` (D204): most likely before the first card, drawn in card play; (b) `likely-everywhere`: most likely in card play too | **(b).** It is stronger in all three measurements, each interval above zero. The cost: the agent always plays the same card in the same situation, so there is less variety. |

## Batch 39 — spec 032, bigger networks, other improvements, evaluation (asked 2026-12-07, answered the same day: A a, B b, C a, D a, E b and c, F 1 to 5, G a, H a; see D209 to D216)

Spec 032 is drafted from D204 to D207: `docs/specs/032-choices-before-the-first-card.md`. Items A to D are its open points. Items E to H answer the user's request: "Think about bigger networks, and other improvements that could be made, soon we need thorough evaluation." No training run starts without a separate yes (D208).

Facts (checked 2026-12-07): GPU GTX 1660 SUPER, 6,144 MiB. `tarok-c1` is a transformer of width 256 with 4 layers, 3,767,590 parameters, f16 file 7.5 MB. Its run took 7.1 to 7.3 s per update with 512 tables, peak 4,570 MiB under a limit of 5,000 MiB, of which the acting cache took 2,080 MiB; 3,000 updates take about 6 hours. On the user's phone a move takes median 63 ms, p95 121 ms; the limit is 500 ms (G14). From update 3,000 to 6,000 the network still gained h = +0.078 against itself.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Spec 032: criteria 1 to 22 and readings 1 to 4 | (a) approve; (b) correct by number | **(a).** Part 1 is the measured fix: with the most likely action, opponents made 1 claim in 3,000 deals instead of 349. |
| B | The failed-claim penalty (D206): size and scope | (a) the value the declarer's side writes for the failed bonus, kontra included; opponents' trula and kralji only; (b) the same value, for every announcer of a failed trula, kralji, kralj ultimo or pagat ultimo; (c) twice the value, scope as (b) | **(b).** One plain rule: the announcer pays. Example, a failed kralji against a three: the announcer's reward goes from −13.3 to −33.3 points, its partner's from −13.3 to −6.7. The cost moves to the seat that made the claim. Rewards always sum to zero, so each declarer-side seat's gain rises from +13.3 to +20.0; a kontra on the claim doubles that, which also makes the declarers' kontra more attractive. |
| C | The fine-tune's config (part 3) | (a) early-phase targets halved: bidding 0.1, contract choice 0.015, king call 0.175, talon pick 0.225, discard 0.3, announcements 0.125; play stays 0.25; min weight 0.001; 1,000 updates, about 2 hours; (b) as (a) with 2,000 updates, about 4 hours; (c) early targets at a tenth of random play, 1,000 updates | **(a).** A short, measured step. The min weight goes down because the 0.01 floor may hold the entropy above a lower target (inferred, not measured). Criterion 18 shows whether more is worth it. |
| D | The user's check of part 1 | (a) after part 1 is in the app, the user plays a few deals and says whether the early play looks better; the run ask of part 3 comes after that; (b) no check; the run ask follows part 2 directly | **(a).** The complaint came from the user's games. A few deals show whether part 1 already fixes most of it. |
| E | A bigger network | (a) not now; train 256 × 4 longer; (b) a trial of 6 layers at width 256: about 5.3 M parameters, f16 file about 11 MB, about 1.5 × the compute per move, phone p95 about 180 ms, a 3,000-update run about 9 hours; the acting cache grows by about 1 GB, so the run needs fewer tables or a memory trial first; (c) a trial of width 384 with 6 layers and feed-forward 1,536: about 11.5 M parameters, file about 23 MB, about 3.4 × the compute, phone p95 about 410 ms, a 3,000-update run 18 hours or more and fewer tables to fit 6 GB | **(b), after spec 033.** It stays well inside the phone limit. On the card it needs a memory trial first. (c) leaves little margin on the phone. All sizes and times are Claude's estimates from the parameter count; the trial measures them. |
| F | Other improvements, choose any | 1. **Search in play** for the early decisions. Before a talon pick, a discard, a claim or a kontra, the agent plays out each candidate with the network. The hidden cards are drawn again from what it can see. It takes the candidate with the best mean. No training. It needs a new Rust playout (spec 024's are Python and use the true deal). It must fit the 500 ms limit. 2. **Suit symmetry**: each training deal gets its suits permuted at random. The rules treat the four suits alike (inferred; to be checked in the engine). 3. **`rule-v0` in the opponent pool**: about 10% of the opponent seats, so the agent meets a player that is not itself. 4. **Learning-rate decay** over the last third of a run. 5. **Longer training** of 256 × 4 from `tarok-c1` (the same as E a). | **1 and 5.** 1 aims straight at the user's complaint and needs no GPU time. 5 has a measured gain. 2 is next if the suite shows the network short of data. |
| G | Spec 033, the evaluation suite | (a) all six parts below; (b) E1 and E3 only | **(a).** Each part answers a different question; together they show where the agent is weak, not only how strong it is. |
| H | Order | (a) spec 032 in full, then 033, then the improvements of E and F, each run asked separately; (b) 033 before part 3 of 032 | **(a).** D205 wants the fine-tune now; criterion 18 of 032 measures it. The suite then measures it again with everything else. |

The parts of spec 033 (item G):

- **E1. Strength ladder.** h with its interval against random, silent random, `rule-v0`, `tarok-c1` and every later release. 10,000 deals in eight seatings each; evaluation seeds apart from training seeds.
- **E2. Decision loss per phase.** Fixed sets of positions, about 2,000 per kind: bids, king calls, talon picks, discards, claims, kontras and card plays. For each, the loss of the chosen action against the best one by playouts on redrawn hidden cards.
- **E3. Contract and claim table.** Per contract: how often bid, the declarer's win rate, mean points. Per bonus and side: claim rate and success rate. Kontra rate and success. Next to the same table for `rule-v0`.
- **E4. Fixed test hands.** Hand-built positions with a clear answer, for example a talon packet with the called king, or a kralji claim with all four kings. Written by the user or by Claude from the sources and checked by playouts. Reported as a pass rate.
- **E5. The user's games.** The app keeps deal records (spec 023). A script reads exported records and gives E2's loss for the agent's moves in them.
- **E6. One report.** A script writes E1 to E5 into one markdown file per model, for the course report.

## Batch 38 — the agent's choices before the first card (asked 2026-12-07, answered the same day: A a, B b, C b, D a; see D204 to D208)

The user plays against the agents: card play is good, but the bids, the talon pick, the discards, the claims and the kontras are often poor. D203: the claim scoring stays; the signal is to be stronger.

Measured (2026-12-07, `src/bots/tests/claims_measure.rs`, `tarok-c1` in all four seats, 3,000 deals, seed 37000):

| | Drawn from the policy (as the app, D188 A) | Most likely action |
|---|---|---|
| Opponent trula claims, failed | 198, 158 | 1, 0 |
| Opponent kralji claims, failed | 151, 144 | 0, 0 |
| Declarer's side trula claims, failed | 384, 169 | 180, 22 |
| Declarer's side kralji claims, failed | 93, 75 | 0, 0 |
| Points to the declarer's side from failed opponent claims | 12,100 | 0 |

The failed opponent claims had a policy probability of 2.5% to 3.4% (median). The network rates them low; the app draws them anyway. Training keeps every phase's policy spread on purpose: the entropy targets are a quarter of random play's entropy (D136, D149), with a floor on the weight.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | How the agent chooses in the app and the arena | (a) the most likely action before the first card (bidding, king call, talon, discard, announcements, kontra), drawn in card play; (b) the most likely action everywhere; (c) drawn, but actions under 10% are dropped first; (d) as now | a, if the measurement in D does not show (b) or (c) clearly stronger |
| B | A training change for the early phases (lower entropy targets, then a fine-tune of `tarok-c1`) | (a) not now; decide after A is in the app and the user has played; (b) now, in the same spec | a |
| C | A training-only penalty for the announcer of a failed claim | (a) not now: with its most likely action the network makes almost no failing opponent claim; (b) now | a |
| D | Spec and order | (a) spec 032, built next before 025: the choice rule in the bots crate and the app, measured against `rule-v0` and against the current agent on 10,000 deals in eight seatings (D184 D), the claim count above repeated, the strength line in Settings updated; (b) after 030 | a |

## Batch 37 — who is scored for an opponent's announcement (asked 2026-12-07; withdrawn the same day: the scoring stays, the training signal is to be stronger; see D203)

The user: "when someone who is not playing makes a claim, like trula or kings, they should be the ones scored." Now the engine writes an opponent's announced bonus in the declarer's side's entries only: a failed kralji announced by an opponent is +20 for the declarer and the partner (×2 per kontra level), and the announcer writes nothing (D141, spec 009 criteria 18 to 22). This follows the paper rule of the sources: the declarer and the partner write, the opponents write nothing (research/01, scoring; PAG, SLW). In training the announcer already loses by it, but its partner loses the same (reward = own entry minus the mean of the other three).

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Who writes an announced bonus of an opponent | (a) only the announcer: +value if made, −value if failed; the declarer's side writes nothing for it; (b) both opponents write it, as the partner writes the declarer's score; (c) the announcer writes it and the declarer's side the opposite; (d) keep the paper rule | a |
| B | Which announcements | (a) trula, kralji, kralj ultimo, pagat ultimo; an announced valat keeps D141 5 a; (b) trula and kralji only; (c) all five, valat too | a |
| C | Silent trula and kralji held by the opponents (now −10 for the declarer's side) | (a) unchanged; (b) the opponents write them too | a |
| D | Spec and order | (a) spec 032 drafted now and built next, before 025, as spec 031 was: scenario tests, a new engine version, a count of changed deals; `tarok-c1` stays until the count is known; (b) after 030 | a |

## Batch 36 — spec 031 (35 plus a card) and what the coach measures (asked 2026-12-07, answered the same day: "All recommended"; see D198 to D202)

The user found that the engine scores exactly 35 card points as a loss and decided that 35 plus a card wins (D197). Spec 031 is drafted for it. Spec 024 is built: Q is off by about +58 for actions the network plays with π under 1%. From 1% up, Q gaps are 4 to 12 points larger than the playout loss. The rule bot's Q gap overstates its loss by 13.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Spec 031's criteria 1 to 12 and readings 1 to 3 | (a) approve; (b) correct by number | a |
| B | Number and order of spec 031 | (a) 031, built next, before 025; (b) after 030 | a |
| C | The released network after spec 031 | (a) keep `tarok-c1`; criterion 8 counts the deals that change; (b) retrain | a |
| D | What the coach and the grades of spec 026 measure | (a) Q gap, and an action with π under 1% is always flagged; thresholds set in spec 026 with the 4 to 12 point overstatement in mind; (b) Q gap alone, the thresholds of spec 024's proposal; (c) playouts in the app | a |
| E | G9 (card-location head) not met: 6.3%, 10% needed | (a) record it as not met in the report; (b) a training change for the head | a |

## Batch 35 — spec 024, the network's signals measured (asked 2026-12-07, answered the same day: "All recommended"; see D196)

Spec 023 is done and the user checked it on the phone ("looks great. Continue"). Next in D82 is step 6, explanations. Spec 024 measures the released network's Q, value, partner and card-location heads on held-out deals (G8 to G10), checks Q on actions the network did not take by playing the deal out, and proposes the coach and grade thresholds of D93 and D95. Drafted with 25 criteria and reviewed once. Reasons in its section "Open points for the user".

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Spec 024's criteria 1 to 25 and five readings | (a) approve; (b) correct by number | a |
| B | Size of the playout check | (a) 1,000 decisions, 32 playouts per action; (b) 300, 16; (c) 2,000, 64 | a |
| C | Stand-in learner for the thresholds | (a) rule bot; (b) random legal play; (c) both, rule bot first | c |
| D | Where the numbers go | (a) `models/tarok-c1/signals.json` and `MODEL.md`; (b) the run folder only | a |
| E | Order of the next specs 024 to 030 | (a) as in the spec's table; (b) adviser before attribution; (c) correct by number | a |

## Batch 34 — spec 023, the deal record at the end of a deal (asked 2026-12-06, answered the same day: "All recommended"; see D195)

The user asked for every trick, its winner, the exact score before rounding and similar facts at the end of a deal. They also reported a kralji line that looked wrong. The engine scores that case correctly in its tests; the sheet does not say who announced a bonus. Spec 023 is drafted with 18 criteria. Reasons in its section "Open points for the user".

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Spec 023's criteria 1 to 18 and three readings | (a) approve; (b) correct by number | a |
| B | Earlier deals of the session | (a) every row of the session table opens its review; (b) only the deal just finished | a |
| C | Points of each trick | (a) exact in thirds ("4⅓"); (b) the sum of the card values; (c) none, only the totals | c |
| D | Which section is open first | (a) the tricks; (b) the score lines; (c) all folded | b |
| H | The four starting hands after the deal | (a) shown; (b) not shown | a |

## Batch 33 — after spec 022 was built, and the sprint-1 file (asked 2026-12-05, answered the same day: "All recommended"; see D189 to D193)

Criterion 27 of spec 022 could not be measured as written: Chromium cannot CPU-throttle a worker. Items 2 to 5 were section 10 of `docs/sprint-1.md`.

| # | Question | Options | Rec. |
|---|---|---|---|
| 1 | Criterion 27's proxy (page throttled ×4, step scaled ×4) | (a) accept; (b) find another method | a |
| 2 | The live thing in the talk | (a) a deal against "Agent" on the phone, the rule bot as fallback; (b) the rule bot only; (c) the arena on the laptop | a |
| 3 | Length of `docs/sprint-1.md` | (a) keep the full document; (b) cut to about two pages | a |
| 4 | Language of the talk notes | (a) English; (b) Slovenian; (c) none in the file | a |
| 5 | When the numbers are frozen | (a) refresh on 12 Dec, then freeze; (b) freeze at the 5 Dec draft | a |

## Batch 32 — spec 022, the trained network as a level in the app (asked 2026-12-05, answered the same day: "All recommended"; see D188)

Spec 022 is drafted with 33 criteria: the encoder from a seat's views, the network bot in `tarok-bots`, an arena check against spec 012's strength, the level in `tarok-wasm`, the app, G14 measured, the reload and offline tests at the new level, the phone test. The user approves the criteria and answers A to H. Reasons in spec 022's section "Open points for the user". D53 and D64 (the weights in the service worker's cache) and SC-08 (points per deal against the rule bot) are applied as readings, not asked.

| # | Question | Options | Rec. |
|---|---|---|---|
| A | How the network picks its action | (a) seeded draw from its policy, as measured; (b) argmax; (c) both as levels | a |
| B | Default level on the setup sheet | (a) the network; (b) Pravila | a |
| C | Trained levels | (a) only `tarok-c1`; (b) also an earlier checkpoint | a |
| D | The level's name | (a) "Agent"; (b) "Mreža"; (c) "tarok-c1" | a |
| E | G14's 500 ms on the phone | (a) move time in Settings, the user's phone test; (b) the throttled proxy only | a |
| F | Where the network bot lives | (a) Rust, `tarok-bots`; (b) TypeScript in the worker | a |
| G | The encoder needs the game; a bot gets only views | (a) encoder entry points from the views, tested equal; (b) the net bot gets the game, an exception to spec 011 | a |
| H | When `docs/sprint-1.md` (due Sun 13 Dec) is written | (a) now, in a side session; (b) after spec 022 | a |

## Batch 31 — spec 020, the release limit after the second export (asked 2026-12-05, answered the same day: "Agree with a"; see D187)

On all 10,003 states one q entry of 1.6 million is 1.18e-3 relative from PyTorch; D186 set 1e-3 from a sample of 205 states. PyTorch f32 itself is 8.0e-4 relative from float64. Numbers in spec 020's section "Open point found at the second release export".

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Release limit of criteria 19 and 20 | (a) relative 2e-3; (b) a float64 reference, Rust no further from it than twice PyTorch f32; (c) f64 sums in Rust | a |

## Batch 30 — spec 020, the limits at the release export (asked 2026-12-04, answered 2026-12-05: "All recommended"; see D186)

The export of transformer 12 stopped at the golden check: f32 rounding on a trained network exceeds 1e-4, and the f16 file moves q by up to 0.86 while the play does not change. Numbers and reasons in spec 020's section "Open points found at the release export".

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Limit of criteria 19 and 20 for a release | (a) 1e-4 on CI's random networks, relative 1e-3 for a release; (b) f64 sums in Rust, no further from float64 than PyTorch; (c) 1e-4 everywhere, no release | a |
| B | Criterion 21 for the f16 release | (a) same most likely action in ≥ 99.9% of states and no difference in play on 10,000 deals; (b) release f32 | a |

## Batch 29 — spec 020, aligned with the built specs 011, 012 and 019 (asked 2026-12-03, answered 2026-12-04: "All recommended"; see D185)

Open points A to F are answered (D177). The alignment changed criteria 24, 26 to 28, 30, 35 to 38, 41 and added 44 to 47 (the first release: transformer 12 at update 6,000). Options and reasons are in the spec.

| # | Question | Options | Rec. |
|---|---|---|---|
| K | Criteria 1 to 47 of spec 020 and its reading | (a) approve; (b) correct by number | a |
| G | Name of the first release folder | (a) `models/tarok-c1`; (b) `models/full-c-t12-u6000` | a |
| H | Where the weight files are stored | (a) plain git; (b) Git LFS; (c) a GitHub release asset | a |
| I | Licence of the weights | (a) CC BY 4.0; (b) MIT; (c) none for now | a |
| J | WASM SIMD | (a) for the whole module; (b) two builds; (c) none in this spec | a |

## Batch 28 — after the runs of spec 012 (asked 2026-12-02; corrected the same day after the review pass, before an answer; answered "All recommended", see D184)

The options, the recommendation and the reason for each point are in spec 012's section "Open points after execution".

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Which checkpoint is released | (a) transformer 13; (b) transformer 12; (c) MLP 13 | a |
| B | How G4 is read | (a) h of D158; (b) G4's own wording; (c) both | a |
| C | The next step | (a) both transformers on to 6,000 updates, then spec 020; (b) spec 020 first; (c) a training-change trial first | a |
| D | The deal counts of D25 | (a) 2,000 routine, 10,000 for every deciding comparison incl. pairs; (b) as now, pairs at 2,000; (c) 500 and 2,000 | a |

## Batch 27 — spec 019, aligned with the built spec 011 (asked and answered 2026-12-01: "All recommended"; see D180)

The open points A to I are answered (D176). The alignment rewrote the bot section and criteria 1, 2, 6, 8, 33 and 49; open point J is new. Options and reasons are in the spec.

| # | Question | Options | Rec. |
|---|---|---|---|
| K | Criteria 1 to 66 of spec 019 and its 14 readings | (a) approve; (b) correct by number | a |
| J | Which random bot plays "Naključni" | (a) `silent-random`; (b) `random`; (c) both; (d) none yet, Pravila only | a |

## Batch 26 — spec 012, the first full training run (asked and answered 2026-12-01: "All recommended"; see D179)

The options, the recommendation and the reason for each point are in the spec's section "Open points for the user".

| # | Question | Options | Rec. |
|---|---|---|---|
| K | Criteria 1 to 30 of spec 012 and its five readings | (a) approve; (b) correct by number | a |
| A | Length of each run | (a) 3,000 updates; (b) 2,000; (c) 5,000 | a |
| B | Second seeds (D153) | (a) a second seed of each network after the first pair; (b) the MLP only; (c) none | a |
| C | Opponents in training | (a) as D14; (b) also `rule-v0` in 10% of the seats | a |
| D | Evaluation plan | (a) every 500th checkpoint against `rule-v0`, then the last ones in full; (b) the last ones only | a |
| E | Release | (a) name and keep the checkpoint; the first release is spec 020's export (safetensors f16); (b) release now as `actor.pt` (f32), f16 later; (c) both networks now | a |
| F | If the transformer does not beat `rule-v0` | (a) done anyway, next step as a batch; (b) go on to 6,000 updates | a |

## Batch 25 — the four drafts: specs 011, 019, 020, 021 (asked and answered 2026-11-30: "All recommended"; see D173–D177)

The options, the recommendation and the reason for each point are in each spec's section "Open points for the user". Here: the order, the criteria, and what the main session found when it read the four drafts side by side.

| # | Question | Options | Rec. |
|---|---|---|---|
| S | Order of work | (a) 011 next in the main session; 021 now in a side session (touches only `report/` and `tools/`); 019 after 011, while spec 012 trains; 020 after 019's crate, between GPU runs; (b) 011, 019, 020 in a row, 021 later; (c) all four now in parallel | a |
| C1 | Criteria of spec 011 (1–30) and the 34 heuristic lines | (a) approve; (b) correct by number | a |
| C2 | Criteria of spec 021 (1–22) | (a) approve; (b) correct by number | a |
| C3 | Criteria of specs 019 (1–66) and 020 (1–43) | (a) approve when each is next, after the main session aligns them with the built spec 011; (b) approve now | a |
| 011 A–F | Bots crate; Python access; radelci in the arena; which random bot to beat; tuning; deal counts | as in spec 011 | a for all |
| 019 A–I | Engine in the browser; binding crate; Home; session; suit colours; index marks; language; undo; Pages switch | as in spec 019 | a for all |
| 020 A–F | Weight format; speed gates; build tool; native vs WASM; first release; who builds the crate | as in spec 020 | a for all |
| 021 A–H | PDF build; CI build; template tab defect; goals; R17 reading; (F dropped); PDF in git; page limit | as in spec 021 | a for all, F dropped |

Found when the drafts were read together:

1. Spec 019 assumes the bots live in `tarok-engine` with `act(&Game, Seat)`. Spec 011 puts them in a crate `tarok-bots` behind `Bot::act(&BotView)`, and a bot never gets the `Game`. Under 011 A (a), the assumption section of 019 is rewritten to 011's interface before 019's criteria are asked (C3).
2. Spec 019 lists no user actions for the WASM target and `wasm-bindgen-cli`; spec 020 does. They move to 019, which needs them first. The agent never runs `rustup`.
3. 019 reading 1 and 020 C are the same choice (`wasm-bindgen-cli`, pinned); one answer covers both. 019 B (a) and 020 F (a) agree: one crate `src/app/engine-wasm`.
4. Spec 020 puts the forward pass in the engine crate (D54). That moves the engine's source fingerprint, so `tarok_env` must be rebuilt, and it must not run while a GPU run of spec 012 reads the module.
5. 021 F (README stack table lacks the Opus 5.5 rows): fixed by the main session on 2026-11-30; dropped from the batch. 021 I (when it runs) is folded into S.
6. The four drafts were committed with `ac0d5a0` as drafts; their status lines say "draft".

## Batch 24 — spec 010 after execution (asked 2026-11-30; answered: D168 to D171, all as recommended)

In `docs/specs/010-deal-flow-c.md`, section "Open points for the user (Batch 24)": A criteria 46 to 60, B criterion 61, C reading 9, D the rounding bound (amends D147, 1 a).

## Batch 23 — open points of spec 010 (asked and answered 2026-11-29: "a b, b doubling, c for any game, d a, e a, f b, g a"; see D160–D166)

The seven points and their options are in `docs/specs/010-deal-flow-c.md`, section "Open points for the user (Batch 23)". Answers: klop talon card turned after the fourth card; a won klop is doubled by a radelc; kontra on the game in every contract with a declarer; early end of berač and valat; any valat gives radelci; odprti berač and barvni valat now, pinned off; a training check of 200 updates per network.

Open after it: criteria 46 to 61 of spec 010 (odprti berač, barvni valat, the training check), a draft.

## Batch 22 — the transformer's memory on flow B (asked 2026-11-25, answered 2026-11-26: a, then b and c if needed; see D155)

The transformer run of spec 018 stopped at update 2 in the update step: PyTorch held 4.69 GiB of the 4.88 GiB allowed and wanted 132 MiB more. The card was free. Flow B deals are longer, and the update step's memory grows with the longest sequence of a minibatch. Criterion 13 of spec 018 says stop and report; the limit and the number of tables are not to be changed to get through. The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B22-1 | How the transformer gets through the update step on flow B | (a) free the acting cache before the update step; it grows again in acting. A code change of a few lines in `train.py` and `model.py`, with a test that three updates give the same numbers with and without it. (b) `update_batch` 128 for the transformer: half the memory per minibatch, but twice the optimizer steps, so the training is not the one of flow A. (c) raise the limit to 5,300 MiB; spec 015 measured spill from about 5,400. (d) report the MLP only now; the transformer later | a: read from the code, not measured: the acting cache holds about 2.1 GB (512 tables × 4 seats, 4 layers, 130 positions, keys and values in float32) and stays allocated through the update step, though its contents are thrown away after every update. Freeing it changes nothing the training computes and should save about 2 GB at the peak. The training session checks the arithmetic first; if it is wrong, this comes back to the user |

## Batch 21 — after the trial of spec 017 (asked 2026-11-25, answered 2026-11-25: a for all three; see D153)

From the Results of spec 017. The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B21-1 | The lower limit of the entropy controller for later runs. With 0.001 the MLP's play reached its target and the transformer's came closer; no difference in strength was shown by the rule fixed before the trial | (a) 0.01 stays (criterion 15, B15-7 a). (b) 0.001 | a: no setting changes without a measured gain. The trial does not show that a firmer play is better at 500 updates |
| B21-2 | How runs are compared from now on. Between two different runs the single seat of one-against-three tends to lose, so "both intervals on one side of zero" can hide a real lead | (a) report both: the old rule, and half the difference of the two directions with its paired interval, saying that it is a lead only if the handicap is the same both ways; decide by the old rule. (b) decide by half the difference. (c) build a seating of two against two in `evaluate.py` (own spec) | a: nothing better is tested yet; (c) is worth its own spec when the arena of spec 011 is written, because it meets the same question |
| B21-3 | The evidence that the transformer is ahead of the MLP rests on one run of each, and the two play very different contracts by update 2,000. D18 (the transformer as the main network) was decided before any run and is not touched | (a) leave it until the full run of spec 012; then train two seeds of each network on flow B, if the time allows. (b) a comparison with several seeds of each network now. (c) leave it | a: the full run is on flow B, so a comparison on flow A would not carry over; the cost is known only after spec 016 |

## Batch 20 — a standing rule for what all know about the sides (asked 2026-11-24, answered 2026-11-25: a for both; see D151)

Four times today the user chose that the engine shows a fact about the sides when it follows from what was said (D147, D148, D150). The engine session has found two more. The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B20-1 | A standing rule instead of a question each time. The new case: a seat says re on a bonus that was announced by a seat already shown as an opponent. Only that bonus's own side may say re, so this seat is an opponent too | (a) standing rule: the engine shows every fact about the sides that every seat can work out strictly from what was said and from who may say what. The engine session checks each case with two deals that look the same from outside before it builds it, and reports it; it does not ask. This case is built under the rule. (b) build this case and keep asking for each further one. (c) stop here: this case and later ones are left to the network | a: the user's four answers follow this rule already, and each further case costs a round of asking. The check stays: a case that does not follow strictly is not built |
| B20-2 | **Asked again on 2026-11-25: the reason first given was wrong.** A review measured it: the conclusion changes no legal action; its only effect is that declarer's own observation of its partner's announcements, in 81 decisions of 9 in 2,000 deals. What only one seat can work out. Example: a declarer without the called king sees two seats shown as opponents and knows, alone, that the third seat is its partner. The other seats cannot know it | (a) the engine does not use private conclusions; the network may draw them. (b) the engine uses them for that seat's legal actions and observation | a: such a conclusion depends on the seat's own cards, so what that seat then does would tell the others about its cards in a way that is hard to check for leaks. The engine session recommends leaving it too |

Noticed, no decision asked now: a seat shown as an opponent that has announced nothing appears in the legal actions and the tokens, but not in the state vector. The MLP control reads only the state vector. For the training spec of flow B.

## Batch 19 — a seat shown as an opponent; the memory limit in the trial (asked 2026-11-24, answered 2026-11-24: a for both; see D150)

The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B19-1 | Found by the engine session while it checked the cases of D148. A seat that says kontra on the game, or on a bonus the declarer announced, is an opponent, and every seat sees it. The engine does not use this. Example: D says kontra on the game and then announces trula. The declarer does not hold the called king and the partner is hidden. At the table the declarer knows the trula is the opponents' and may say kontra on it; in the engine it may not | (a) the engine keeps "shown as an opponent" per seat: a seat may raise a bonus of such a seat, the observation shows that seat's announcements on the opponents' side, and when all three other seats are shown so, the declarer is publicly alone. Built now on the branch, before the merge. (b) the same, built after the merge as a spec change. (c) leave it | a: the same reason as D147 and D148. Before the merge, because it changes who may say kontra; built later it would change the game under the first runs on flow B (spec 018). The engine session has the time while spec 017 holds the card |
| B19-2 | Spec 017, criterion 1, says the trial's transformer config differs from `long-a-transformer.toml` in four values only. Spec 015 has since added the key `gpu_memory_limit_mib`; the run of spec 014 had no limit and spilled into shared memory | (a) the trial's transformer config sets the limit 5,000 MiB; criterion 1 allows that key. (b) no limit, as in the run of spec 014 | a: the limit is a setting of the machine and changes no number of the training; without it the run is about a third slower. The MLP configs keep 0 |

## Batch 18 — spec 018, first runs on flow B (asked 2026-11-24, answered 2026-11-24: a for all four; see D149)

Spec 018 follows from D148 (B17-3 a). The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B18-1 | Spec 018: the 24 acceptance criteria | (a) approve. (b) changes | a |
| B18-2 | Spec 018 A: the target entropy of the phase "announcements". Today 0.25, a placeholder | (a) a quarter of the measured entropy of random legal play in the round. (b) 0.25 stays | a: the rule approved for the six other phases (D136) |
| B18-3 | Spec 018 B: when "the flood ends by itself" | (a) over the updates 151 to 200 a valat is announced in under 5% of deals and the mean reward size is under 2. (b) other numbers | a: a good player announces a valat far less often than one deal in twenty; 2 is twice the reward size of flow A |
| B18-4 | Spec 018 C: the length of the two runs | (a) 200 updates each. (b) 500 | a: as the smoke run of spec 008; about ten minutes for the MLP and under an hour for the transformer, estimated |

## Batch 17 — after the review of spec 009 (asked 2026-11-24, answered 2026-11-24: a for all three; see D148)

From the separate review pass over the branch `spec-009`. The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B17-1 | Three more cases in which the sides follow from what was said, of the kind of D147. (i) A non-declarer says kontra on another non-declarer's bonus while the partner is hidden: it may do that only if it holds the called king, so it is the partner. (ii) A non-declarer says re on the declarer's bonus: only the declarer's side may, so it is the partner. (iii) The declarer says kontra on a non-declarer's bonus while the partner is hidden: it may only if it holds the called king itself, so it plays alone | (a) show the partner (or "alone") as public in all three. (b) leave them; only the five cases so far | a: the same reason as D147. The fact is public at the table; without it other seats are refused a re they could say by logic. The engine session checks the three cases against the code before it builds them |
| B17-2 | A checkpoint made on the engine 0.2.0 passes the trainer's guard on the engine 0.3.0, because the guard reads the encoding version, which stays 1 (D141). But six state inputs that were always 0 are now 1, a phase and twelve slots are new, and the saved table state has another shape | (a) a guard by engine version: resuming such a checkpoint is refused with both versions named; the evaluation takes it as an opponent only with a flag and prints a warning. Built in stage (d) of spec 009. (b) raise the encoding version to 2. (c) leave it | a: the encoding contract did not change, the engine now fills what the contract reserved, so the version of D141 stays right; the guard names the real reason |
| B17-3 | Training on flow B. With uniform random legal actions, which is about what an untrained network plays, a valat is announced in 19,806 of 20,000 deals and the game is under kontra in 19,552. The mean reward of the declarer is about 89 in size, against under 1 in flow A. Random legal play as the evaluation opponent does the same | (a) measure first: a spec "first runs on flow B" before the measurement of spec 016. 200 updates per network, with the rates of each announcement and kontra level and the sizes of the rewards per update. The evaluation gets a second fixed opponent: random legal cards, silent in the round. Remedies are proposed from the numbers. (b) change something before any run, for example a start bias toward "done". (c) a switch in the engine that turns the round off, so that a flow A mode exists | a: a lost valat is a strong signal and the network may drop it within a few updates; a 200-update MLP run takes minutes and shows it. (b) picks a remedy without a measurement. (c) is a rule switch to build and test for a state the product does not have |

For information, no decision asked: no game record written by the engine 0.2.0 replays on 0.3.0, because every deal now has the round. This is what criterion 40 of spec 009 says (the error names both versions). The saved records of the run of spec 014 are of that kind.

## Batch 16 — three readings found while building spec 009 (asked 2026-11-24, answered 2026-11-24: a for all three; see D147)

From the Results of spec 009 on the branch `spec-009`. The code follows the spec as approved; each item would change it. The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B16-1 | Rewards are 32-bit numbers. With a valat under kontra a reward is above 100 and its last place is about 1e-5, so "the four rewards add up to zero within 1e-6" no longer holds | (a) the room grows with the largest reward of the deal (as built). (b) rewards as 64-bit numbers through the binding and the trainer. (c) a smaller reward scale | a: the entries are whole numbers in the engine and stay exact there; only the scaled reward rounds. (b) changes array types on both sides for no gain in training |
| B16-2 | A declarer who holds the called king announces kralj ultimo. Only the holder may announce it, so every seat then knows the declarer plays alone. Reading 3 of spec 009 names four cases in which the partner is public; this is not one of them, so the observation still shows the partner as hidden | (a) add it as a fifth case: the declarer is shown as alone. (b) leave it | a: it is public knowledge at the table; without it the network has to learn it from the token |
| B16-3 | An announced pagat ultimo shows who holds the pagat; an announced kralj ultimo shows who holds the called king. The state features that track where cards can be (block F) do not use this | (a) use it, built with the training spec for flow B. (b) leave it; the token is in the sequence | a: block F exists so that the network does not have to work out such facts; no hurry, the engine's rules do not depend on it |

## Batch 15 — specs 016 and 017 (asked 2026-11-24, answered 2026-11-24: a for all seven; see D146)

Both specs follow from D142. Each needs the approval of its acceptance criteria (D73). The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B15-1 | Spec 016, aligned updates: the 24 acceptance criteria | (a) approve. (b) changes | a |
| B15-2 | Spec 016 A: the old collection | (a) keep it behind a config key `collection`. (b) remove it | a: the configs of specs 008 and 014 can still be run as they were, and the two modes can be compared |
| B15-3 | Spec 016 B: the speed gate | (a) the transformer's update is at least 10% faster, else stop and report. (b) no gate, only the report | a: under 10% the change does not pay for a second code path. Estimate before the measurement: 14% to 23% |
| B15-4 | Spec 017, the trial of the lower limit 0.001: the 18 acceptance criteria | (a) approve. (b) changes | a |
| B15-5 | Spec 017 A: when the trial runs | (a) right after spec 015, on the installed engine 0.2.0, before the binding is rebuilt for spec 009. (b) after the merge of spec 009, on flow B | a: it compares with the checkpoints of spec 014, and the card is free while spec 009 is verified and reviewed. Cost: if spec 009 is ready first, its rebuild waits up to three and a half hours |
| B15-6 | Spec 017 B: the seeds | (a) three MLP seeds per arm, one transformer seed. (b) one seed everywhere. (c) two transformer seeds per arm as well | a: the MLP runs take 15 minutes each and show how far two runs with the same settings lie apart; a second transformer pair costs about three more hours |
| B15-7 | Spec 017 C: what follows when no difference is shown | (a) the limit 0.01 stays. (b) take 0.001 if the entropy of the play came closer to its target | a: no change of a setting without a measured gain |

Noticed while drafting, no decision needed now: the lower limit is one value for all phases, so the trial lowers it for every phase. After spec 009 the engine plays the round of announcements in every deal, so the measurement of spec 016 is the first training on flow B; the look at flow B itself (reward size under kontra) is a spec of its own.

## Batch 14 — improvements after the longer run (asked 2026-11-24, answered 2026-11-24: a for all three; see D142)

From the analysis in `docs/specs/015-findings-of-the-longer-run.md`. None of these is a defect; each changes how the training works, so the user decides. The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B14-1 | Half of the played decisions are not trained on. An update trains on one deal per table and plays about two, because a deal cut by an update is dropped. Acting is 47% of the transformer's time. | (a) align the tables with the updates: a table that has finished its deal waits until the update is over. Needs a "wait" in the engine's environment; built with the engine work of spec 009. (b) keep the cut deals and train on them in the next update; their first decisions are then one update old. Python only. (c) leave it | a: nothing is thrown away and every trained decision is still played under the current weights (criterion 5 of spec 008 holds). Estimate, not measured: about a quarter less time per update for the transformer |
| B14-2 | The entropy of play stays at 0.46 to 0.51 against a target of 0.25; its weight sits at the controller's lower limit 0.01 for the whole run | (a) lower the lower limit to 0.001 and compare the result with a checkpoint as opponent after 500 updates. (b) keep the limit and raise the target of play to what is measured. (c) leave both | a: the controller can then let play firm up; the comparison shows whether that helps before the full run |
| B14-3 | Length of the first full run (spec 012). The transformer gained +0.025 per deal over its last 500 updates against its own checkpoint | (a) decide when spec 012 is written, from the speed after spec 015 and B14-1. (b) fix a number now | a: the speed is about to change |

Open from before and touched by the run: **C13** (the long run measured 4,948 decisions played per second for the transformer, under option a's 5,000; the smoke run 6,506; decide after spec 015) and **C16** (play has 29% forced decisions; over decisions with a choice its entropy is 0.64 and 0.71).

## Batch 13 — announcements and kontra (asked 2026-11-24, answered 2026-11-24: 1 a, 2 a, 3 b, 4 a, 5 a, 6 a, 7 a; see D141)

The open points of `docs/specs/009-deal-flow-b.md`. Source: pagat.com, Slovenian Tarok, read again on 2026-11-24. Each point is a place where the page is silent or where the user's table decides. The first option is the recommendation.

| # | Question | Options | Recommended, and why |
|---|---|---|---|
| B13-1 | May both sides announce the same bonus? | (a) each bonus once in a deal; the other side answers with kontra. (b) each side may announce it | a: the page has one kontra ladder per bonus and so has the encoding; b makes the encoding version 2 |
| B13-2 | Kontra on a bonus when the announcer's side is hidden | (a) only a seat that knows the announcer's side may say it. (b) every announcement shows the announcer's side | a: the page's rule ("knows for certain"); the legal actions then leak nothing |
| B13-3 | The duty to keep an announced ultimo card | (a) the engine enforces it: not a legal play before the last trick while another card is legal. (b) free play | a: the page's rule; an agent cannot break it by mistake |
| B13-4 | Announced pagat ultimo, the pagat's side takes the last trick with another card | (a) won, like the silent one (D126). (b) the pagat itself must take the trick | a: one rule for silent and announced |
| B13-5 | An announced valat that fails | (a) −500 and nothing else is scored. (b) −500 and the game is scored as usual | a: the page says a valat removes all other scores |
| B13-6 | Order of the round | (a) the declarer first, then in order of play; several things per turn; ends after three passes in a row. (b) another order | a: the page's rule with a fixed order added |
| B13-7 | Kralj ultimo by a declarer who holds the called king | (a) may announce it. (b) only a partner may | a: the silent one is already scored in this case (spec 005, answer C) |

Four readings about the machine side are in the spec under "Readings chosen by Claude" ("done" writes no token; an announcement of unknown side; when the partner is shown as public; the size of the reward under kontra). They are not table rules. They stand unless the user objects.

## Batch 12 — readings of the encoding contract (asked 2026-11-11, answered 2026-11-12: a for all fifteen; see D130 and `docs/encoding.md` section 4a)

Context: the `engine-core` session read `docs/encoding.md` against the engine before writing spec 006 and found eight places the contract leaves open (B12-1 to B12-8). The review pass over spec 006 added three (B12-9 to B12-11) and the session asked four more (B12-12 to B12-15). None changes a size or an id. The session builds the recommended reading of each in one marked place, so another ruling is a small edit. Checked by the main session against `docs/encoding.md` sections 3, 4, 6, 7 and the learner's `contract.py` and `ppo.py`. After your answer the contract is amended; it stays version 1, because no model has been trained on it.

| # | Place in the contract | Question | Options | Recommended | Reason |
|---|-----------------------|----------|---------|-------------|--------|
| B12-1 | G1, scoring toggles (19 bits) | The engine has no toggles yet. What do the bits hold now? | a) the one-hot of the Default preset's values; b) all zero | a | The inputs then mean the same when toggles arrive. "One-hot each" already implies one bit per toggle. |
| B12-2 | Critic, "the true partner seat" (4) | Whose partner? | a) the declarer's true partner, relative to the acting seat, like B6; b) the acting seat's own team-mate | a | The contract's wording. The same information for the critic either way. |
| B12-3 | Partner target | What is the target when the acting seat has no single team-mate: the declarer alone, an opponent in a one-against-three game, every seat during the bidding? | a) "none", and the loss skips the decision; b) something else | a | The learner already skips "none". An opponent in a two-against-two game keeps a normal target: the other opponent. |
| B12-4 | F5, "own card is the highest unseen of its suit" | Which own cards get the bit? | a) every own card that no unseen card of its suit beats (king and queen in hand: both); b) only the single highest own card | a | (a) marks every sure winner of the suit. |
| B12-5 | F3, "certainly holds", "includes the revealed called king" | The partner is public only when the king is played, and then nobody holds it. Reading: a king or trula card in the packet the declarer took is certainly in the declarer's hand until played; so is a taken tarok that was not shown as a discard. Plus plain elimination. | a) this reading; b) elimination only | a | All of it follows from public facts: kings and trula cannot be discarded, discarded taroks are shown. The soundness test (criterion 8) covers each source. |
| B12-6 | F6, two counts | "Card points unseen / 70": the unseen cards counted as one pile. "Most taroks a seat can still hold / 12": the smaller of its hand size and the taroks it can still hold, capped at 12. | a) as written here; b) other | a | The cap keeps every feature in 0 to 1; the declarer holds 15 cards during the exchange. |
| B12-7 | Token seat field | Which seat do tokens without an actor carry? | a) the start token and the six shown talon cards: "no seat"; contract, called king, taken packet, shown discard: the declarer; b) other | a | The declarer did those four things. Nobody did the other two. |
| B12-8 | Record and deal seeds | Three details not fixed anywhere: the seed in the JSON record, the mixing function for (base seed, table, run, deal), the first dealer of a run. | a) seed as a decimal string; SplitMix64 mixing; first dealer of run r at table t = (t + r) mod 4; all frozen by a golden test; b) other | a | A 64-bit seed does not survive JavaScript numbers. The rest only has to be fixed and written down. |
| B12-9 | C4, "last bid per seat" | Found by the review of spec 006. The code wrote the seat's last call, so a pass erased its bid; after the auction C4 said the same as C3. | a) the seat's last real bid, kept after a pass, zero if it never bid; b) the last call, a pass included | a | The MLP reads only the state. With (b) it cannot see what a seat bid before it passed. The code now does (a). A seat that passed without ever bidding has all thirteen entries at zero; C3 holds the pass. |
| B12-10 | F4, "card is unseen" | The taken packet and the declarer's own discards count as seen. So the card-location head is never trained on a taken card, although for the other seats a taken suit card may be in the declarer's hand or in the hidden discards. | a) as built; b) a taken card whose place is not certain counts as unseen | a | The contract's words: "not shown". The shown-talon and taken-packet features already carry the cards. Look again if discards are played poorly. |
| B12-11 | B7, E3, E4, small readings | "Called king lies in the shown talon" stays set after the king is taken and played. E3 rounds each seat's pile of card points on its own. E4's trick number is 0 before play and 12/12 at the end. | a) as built; b) name the one to change | a | None loses information. |
| B12-12 | Repeated token sequence | The declarer puts down two or three cards one at a time and a hidden discard is no token. Between those decisions the tokens are equal; only the state token differs. | a) leave it; b) a new token "the declarer put a card down", without the card: one new event id in the contract | a | The model reads the state token at every decision. Look again if the smoke run shows poor discards. |
| B12-13 | Engine tests | The engine's tests now play several hundred thousand deals. Unoptimised, the soundness test alone took 215 seconds. | a) test builds are optimised (`opt-level = 2`, overflow checks stay on); b) the long tests run only with a flag | a | One command runs every test, here and in CI. |
| B12-14 | `EngineEnv.observe()` | It returns the same NumPy arrays on every call and the next step overwrites them. The mock returns new arrays. | a) keep reusing; the caller copies what it keeps; b) new arrays per call, a copy of about 14 MB per step at 1,024 tables | a | The trainer already copies; the review checked every place. The rule is written in the docstring and the README. |
| B12-15 | A stale Python module | After a change in `src/engine` the installed module must be built again, or Python runs the old rules with no sign of it. | a) a check: the module carries a hash of the engine's sources from build time, and `EngineEnv` refuses to start when the files on disk differ; about 40 lines, built with spec 008; b) the README rule only | a | A stale module would train on old rules silently. |

Not a question: the trainer (`train.py`) still builds only the mock environment. Switching it to the real one is in spec 008's scope.

## Batch 11 — rulings and settings found while building (asked 2026-11-11, answered 2026-11-12: 1 b, 2 b, 3 a, 4 b, 5 b, 6 a, 7 b, 8 a, 9 a; see D125–D129)

Context: specs 005 and 007 are done. Their sessions and the two review passes left these points. None blocks spec 006. Items 4 to 6 should be answered before the first real run; they can also be settled inside spec 008. Sources: `docs/specs/005-deal-flow-a.md` ("Readings and deviations", "Questions for the user"), `docs/specs/007-model-and-learner.md` ("Questions for the user"), `docs/progress.md`.

| # | Question | Options | Recommended | Reason |
|---|----------|---------|-------------|--------|
| B11-1 | **Valat and a lost mond.** One side takes all twelve tricks and someone lost the mond. Four cases: (i) declarer's side takes all, an opponent loses the mond to the škis; (ii) declarer's side takes all, one of the two loses the mond to the other's škis; (iii) opponents take all, the declarer loses the mond or leaves it in the talon; (iv) opponents take all, one of them loses the mond to another opponent. | a) the valat cancels the −20 in all four (the code now); b) the −20 is written next to ±250 in all four; c) your table's answer per case | a | Checked: research/01 B3 says a valat cancels all other scores of the hand. Inferred: that this includes the mondfang; no source names the case. Five tests pin (a). |
| B11-2 | **Pagat ultimo when the pagat's own side wins the last trick with another card** (the partner's pagat is in the trick, the declarer takes it with a higher tarok). | a) lost, −25 for that side (the code now); b) won | a | The usual meaning: the pagat itself must take the last trick. |
| B11-3 | **Kralj ultimo when the called king is in the last trick and the declarer's side wins it with another card.** | a) +10, the side decides (the code now, criterion 38); b) the king itself must take the trick | a | The spec's criterion as approved (D118). Your table decides. |
| B11-4 | **Weight of the actor's own value head in the loss.** Measured: at the transformer's first update its gradient on the trunk is 15 times the policy's. | a) 0.5 (now); b) 0.1; c) leave the head out of the loss until the app needs it | b | The critic, not this head, drives PPO. The head is for the app's explanations. 0.1 keeps it learning without steering the trunk. |
| B11-5 | **First scale of the policy head.** | a) 1.0 (now; learns fastest on the mock, first policy not uniform); b) 0.3, then measure on the smoke run; c) 0.1 (uniform start, slower) | b | 0.01 did not learn the stronger mock task; 1.0 may be part of the early entropy collapse. A middle value, checked by measurement. |
| B11-6 | **An entropy controller before the first real run** (target entropy per phase, research/05 e7). Measured: the transformer's policy entropy is near zero from update 20 on the token task, and it stops at 0.81. | a) yes, built and tested before the first real run; b) only if the monitors show a collapse | a | D107 trains every phase from the start; a collapse in bidding is the documented failure there. The mock already shows one. |
| B11-7 | **G3, 10,000 steps per second.** Measured and derived: the transformer learner alone reaches about 7,700 with two epochs; the MLP is far above. | a) G3 stays for the pipeline, measured with the MLP; the transformer's number is reported next to it; b) G3 is lowered to a figure the transformer can reach; c) G3 stays as written and is reported as not met | a | The goal was set to show the pipeline is fast enough. The transformer's limit is the GPU, and the report should say so with numbers. |
| B11-8 | **The local compiler pin** (`rust-toolchain.toml.disabled`, untracked). | a) delete the file; the pin lives in the `engine` workflow only; b) switch the rustup default host to GNU and restore the file | a | CI already pins 1.94.1 (D115). The file caused the MSVC install incident. Option (b) changes a machine-wide setting of yours. |
| B11-9 | **"Fant" or "pob"** for the jack, in code and in the app. | a) fant (the code now); b) pob | a | research/01 and the Tarok.net rules use "fant". Your table's word wins if it differs. |

Moved into spec 008 (the smoke run), not asked here: the number of tables for the first run (512, because the acting cache of 1,024 tables does not fit in 6 GB) and the number of seat-deals per update.

## Batch 10 — build decisions (asked 2026-11-10, answered 2026-11-10; see D107–D113 and `docs/build-plan.md` draft 2)

Context: the user wants training running as soon as possible (D106). `docs/build-plan.md` gives the path. These are the choices in it that are the user's. Sources: research/05 (stages, failure modes, throughput arithmetic), research/06 (training stack), and read-only checks of the PC on 2026-11-10. The throughput numbers are inferred by arithmetic; spec 003 measures them.

**B10-1. What the first training run covers (stage 1).**
- a) The network learns card play. Rule-based code bids, calls the king, picks the talon packet and discards; their tokens are in the sequence (D21). Contracts: tri, dve, ena, solo tri, solo dve, solo ena. If the other three pass, forehand plays tri (legal in the baseline), so no klop yet. No announcements, no kontra. Silent bonuses and mondfang scored. Radelci off.
- b) One fixed contract only (tri with a called king), as research/05 first sketched.
- c) Everything from the start, including klop, berač and announcements.
- Recommendation: **a**. It gives the agent the real mix of partner and solo games. b is quicker by a day at most and teaches less. c puts the passive-bidding failure (research/05 e1) in front of the first result.

**B10-2. Engine order.**
- a) A vertical slice first: the rules stage 1 needs (specs 002 and 005). Klop, berač, solo brez, valat, announcements, kontra, radelci and the other toggles follow while the first runs train. The encoding reserves their slots from the start, so old checkpoints stay loadable.
- b) The whole T0 rule set with all tests before any training.
- Recommendation: **a**. It is what "as soon as possible" needs. G1 (150 tests, every T0 toggle) is still met, later.

**B10-3. Two tracks at once.**
- a) After spec 001, the Rust track (002, 005, 006, 007) and the Python track (003, 008) run in separate sessions at the same time. They touch different folders. Spec 004 (the encoding document) is the contract between them.
- b) One spec at a time.
- Recommendation: **a**. It can halve the waiting time. The cost is yours: you read two streams of diffs (D72 step 3).

**B10-4. How the state token sits in the sequence (D18, D30).** By arithmetic, recomputing the whole sequence for every decision gives about 600 steps/s on this GPU; G3 asks for 10,000. See `docs/build-plan.md` section 5.
- a) Play and bid tokens are computed once per seat and deal. Each decision has its own state token that looks at the tokens before it, through an attention mask. Play tokens never look at state tokens. Training is one pass per seat and deal; acting reuses cached tokens. Estimated about 5,000 steps/s or more.
- b) The state token is appended last and everything is recomputed per decision. Simplest. Estimated about 600 steps/s.
- c) Measure both in spec 003, then decide.
- Recommendation: **a as the working design, with spec 003 measuring both**. It keeps your design (a state token inside the transformer) and changes only how attention is masked.

**B10-5. Where the network runs during the first self-play runs (D22, D54).**
- a) In Python on the GPU, in batches, with the Rust engine stepping many games at once. The hand-written Rust forward pass (D54) is built after training has started, and is then measured as the alternative for actors (D22) and used for the browser.
- b) The Rust forward pass first, actors on CPU threads.
- Recommendation: **a**. It needs no second implementation of the network before the first run. By arithmetic a 3 M-parameter transformer on CPU threads would be far slower than the GPU.

**B10-6. Approve specs 001–003 and their open points.**
- 001 repo skeleton: A force LF line endings (recommended yes); B licence holder "Luka Jelenko Iglic"; C a `tools/` folder for check scripts (recommended yes).
- 002 engine core: A Slovenian card names in code (recommended yes); B "fant" or "pob"; C check the trick and legal-card rules (criteria 11–25) against how you play.
- 003 training environment: A TensorBoard (recommended yes); B benchmark with the GPU free and as used daily (recommended both). It downloads about 3 GB into `.venv`.
- Recommendation: approve all three. 001 runs first; 002 and 003 right after (in parallel under B10-3 a).

## Batch 9 — screen spec (asked 2026-11-10, answered 2026-11-10; see D90–D102 and `screen-spec.md` draft 2)

Context: `screen-spec.md` draft 1 describes the T0 screens. These are the points where Claude had to choose and should not. Sources: decisions D2–D88; `research/07` (f) and (c) for the explanation layers and the over-reliance risk; `research/02` (e) for ideas from other apps; `research/01` for the direction of play. Layout sizes and tap counts are Claude's estimates, not measurements.

**B9-1. Navigation.**
- a) Home is a hub with three large tiles (Learn, Play, Table) and small links (Rules, Levels, Settings). No tab bar. The table is full screen with a back button and a small menu.
- b) Bottom tab bar on every screen.
- c) Side menu.
- Recommendation: **a**. The table needs every pixel of a 360 px screen; a tab bar costs about 56 px of it.

**B9-2. Direction of play on screen.** The sources disagree (`research/01` point 2): anticlockwise in pagat.com and the 4-player texts, clockwise in the TARZS and Tarok.net competition rules. The engine does not care; it is a display choice.
- a) Anticlockwise.
- b) Clockwise.
- c) A setting, default as at your table.
- Recommendation: **the direction your table uses**, as a fixed choice in T0; a setting can come in T1. Which is it?

**B9-3. Hand layout (12 to 15 cards on a 360 px wide screen).**
- a) Two rows: taroks above, suits below, sorted, slight overlap.
- b) One overlapping fan, sorted.
- c) One row with sideways scroll.
- Recommendation: **a**. Every card stays tappable without scrolling; the split matches how players sort a hand.

**B9-4. Coach interrupt in coached play (D34).**
- a) A banner over the explanation strip. The card is held. Buttons: "Vzemi nazaj", "Vseeno igraj", "Zakaj?". Three strictness levels (blago / srednje / strogo); the point values are set after the Q head is calibrated (G10). Card play only in T0; bidding, call, talon and announcements are graded in review, not interrupted.
- b) A full-screen stop.
- c) As a, but also interrupt in bidding, talon and announcements in T0.
- Recommendation: **a**. A banner keeps the table visible. Bidding advice is already T1 (D36). The idea of an adjustable stop comes from GNU Backgammon's tutor mode (`research/02` e7).

**B9-5. Information rule and hints.** Explaining why a bot played a card uses that bot's hidden hand. Shown during the deal, it would leak cards.
- a) During a deal the app explains only the user's own seat ("what would the agent play with my cards"). Other seats' moves are explained only after the deal, in review. In Play mode hints are off by default; a "Namig" button gives one and marks the deal "s pomočjo".
- b) As a, but no hints at all in Play mode; hints exist only in Learn.
- c) Explain every seat live (leaks hidden cards).
- Recommendation: **a**.

**B9-6. Move grades in review.**
- a) Three classes by points lost against the agent's choice: v redu / netočno / napaka.
- b) Five classes as on Chess.com (best, good, inaccuracy, mistake, blunder).
- c) Numbers only, no classes.
- Recommendation: **a**. Two thresholds to calibrate instead of four; the number is still shown.

**B9-7. Adviser: corrections and contradictions.**
- a) "Razveljavi" steps back one entry at a time, any number of steps. An entry that contradicts earlier play (a seat that showed void now follows suit) gives a warning and can be kept, since real tables make mistakes.
- b) Any earlier trick can be edited directly.
- c) Contradicting entries are blocked.
- Recommendation: **a** for T0.

**B9-8. Adviser extras in T0.**
- a) Show the deal score at the end of an entered deal. The engine has every card by then, so it costs nothing. Talon and bidding contrast wait for the T1 bidding adviser.
- b) No score in the adviser until the T1 scoring calculator.
- Recommendation: **a**.

**B9-9. Toggle values the first model is not trained on.** `rule-switches.md` defines T0 as "every option is in the first trained model". D20 fixes the play-changing toggles for the first model. S14 (discarding taroks) and S18 (kontra levels) are T0 and change legal moves, so the two statements disagree for their non-default values. (S6 is pinned off, D44.)
- a) The app lets the user pick them. The bots still play legally through the move mask. A visible note says "agent ni učen s tem pravilom" and the strength figures in Levels apply to the Default preset only.
- b) Lock S14 and S18 to their defaults until the rule-vector model; retier their other values to T1.
- c) Add S14 and S18 as inputs to the first model and randomise them in self-play, like the scoring toggles (changes D20).
- Recommendation: **a**. The engine supports and tests them anyway (G1); the note keeps the claim honest. c is the cleaner end state but changes the training design; it can be revisited at stage 3.

**B9-10. Wireframe fidelity, frame and labels.**
- a) Low-fidelity greyscale frames (boxes and labels), about 26 of them, plus one styled sample frame of the table in your craft palette. Frame 360 × 800. Slovenian UI labels, English frame titles and notes for the lecturer.
- b) Every frame styled.
- c) Greyscale only, no styled sample.
- Recommendation: **a**. The course asks for a wireframe; the styled sample shows the direction without spending the week on it.

**B9-11. Lesson topics for T0 (at least three, G17).** Claude's proposals from general tarok knowledge, not from a source:
1. Štetje tarokov: how many taroks are still out, and who has them.
2. Kje je kralj?: reading who holds the called king before it falls.
3. Varovanje monda: keeping the mond away from the škis.
4. Pagat ultimo: when to try it and how to stop it.
5. Klicana barva: why the opponents lead the called suit.
6. Klop: how to take few points.
- Recommendation: **1, 2, 3** for T0, the rest T1. You know the game better; replace any of them.

**B9-12. Rule cards (at least eight, G17).** Proposed list: klop; mondfang; trula in one trick (the pagat wins); kralj ultimo; pagat ultimo; valat; radelc; kontra and its levels; berač (must overtake, pagat last); called king in the talon; talon cards left to the opponents.
- a) Accept the eleven.
- b) Change the list.
- Recommendation: **a**.

**B9-13. Names.** The pitch slide and the Home screen need them.
- App name: a) "Škis"; b) "Tarok trener"; c) your own.
- Mode names: a) Učenje · Igra · Svetovalec; b) Uči se · Igraj · Za mizo; c) your own.
- Recommendation: yours to choose. Claude's suggestions: "Škis" (short, the highest card) and option a for the modes.

## Batch 8 — tiers and demo (asked 2026-11-10, answered 2026-11-10; see D80–D87 and plan.md sections 1, 5–8)

Context: this is the last planned batch. It fixes what the proposal promises (tiers), the order in which work happens (no calendar, D26), what the 10-minute demo shows (R3), and what the checkpoint deliverable contains (D2 in `course-requirements.md`). Sources: the course text for the deadlines and formats; everything else is Claude's proposal built on D1–D79.

**B8-1. The T0 list (what the proposal promises as "must work for the demo").**
Claude's reading of D31–D64 gives this T0 set:
- Engine: 4-player rules on the Default preset, the 12 T0 toggles, scoring, seeded deals, game records, CLI. Tests G1–G2.
- Bots: random, rule-based, trained transformer through at least stages 1–2 (card play, talon, bidding, announcements, kontra, klop, berač), levels from checkpoints. MLP control run (G7) and search benchmark (G6) are measured and reported, not shown in the demo.
- App: Home, Learn hub, Table in Lesson / Play / Adviser modes, Review, Rules and presets, Levels, Settings. PWA on GitHub Pages, offline.
- Learn: coached play, review, at least 3 lessons and 8 rule cards (G17).
- Adviser: full entry of a real deal (G16).
- Explanations: default layer and tap layer (D16), review contrast with one counterfactual, faithfulness goals G8–G13.
- Process: CI, specs, progress file, AI log, trailers (G19).
- a) Accept this T0 list as final for the proposal. T1–T3 as in plan.md section 1.
- b) Trim: name the items to move to T1.
- c) Extend: name the items to pull into T0.
- Recommendation: **a**. It matches the goals already fixed in Batch 6; moving items would reopen them.

**B8-2. Fallback if the trained agent is weaker than hoped at demo time.**
- a) The app always ships the best measured checkpoint, whatever its strength. The demo shows that model and its real numbers. The report states what was reached (R15 asks for failures too). Nothing is hidden behind the rule bot.
- b) Demo against the rule bot only if the trained agent fails G4.
- Recommendation: **a**. The levels system (D24) already exposes checkpoints; honesty is graded (R4, R15).

**B8-3. Order of work (a sequence, not a calendar).**
- a) (0) Repo skeleton: README with goals, `CLAUDE.md`, `docs/progress.md`, CI, licences. (1) Engine stage 0: rules, Default preset, T0 toggles, tests, CLI, records, random and rule bots, seeded deals, speed harness and gate. (2) Training pipeline: PyO3 actors, learner, stage-1 card-play run started. (3) App shell while training runs: Table component, Play vs rule bot, cards, PWA, Pages. (4) WASM export of engine and forward pass, first checkpoint in the browser, levels. (5) Stage-2 training (talon, bidding, announcements, klop/berač), monitors. (6) Explanations: signals, templates, aux-head readouts, attributions, counterfactuals. (7) Learn: coached play, review, lessons, rule cards. (8) Adviser entry. (9) Evaluation: benchmarks, MLP control, faithfulness checks, phone measurements. (10) Report and demo script. Training runs are long and unattended, so app work fills the GPU time.
- b) Engine → full app → training last.
- c) Engine → training to completion → app.
- Recommendation: **a**. Bots come first (D7) but the GPU should not sit idle, and the course has a checkpoint where something must run.

**B8-4. What the 10-minute demo shows.**
- a) Scripted on a seeded deal, phone in hand, laptop as fallback. (1) 1 min: the problem, the agent, the three uses. (2) 3 min: play a deal against the agent in the app; open the explanation layers on one or two moves. (3) 2 min: coached play: the learner's card vs the agent's card, the contrast, one counterfactual. (4) 2 min: adviser on a real deal with physical cards, or a prepared deal if time is short. (5) 2 min: numbers: goals table with measured values, tests and CI, commit log with trailers, AI log. Script in `docs/demo.md`; the seeded deal is fixed so the demo repeats.
- b) Free play and questions.
- Recommendation: **a**. R3 asks for "demoable in 10 minutes"; a fixed script and seed make it repeatable.

**B8-5. Checkpoint deliverable (sprint-1 milestone, self-submitted Sun 13 Dec; 5-min lightning talk Mon 14 Dec; 10%).**
- a) A written sprint report `docs/sprint-1.md`: goals table G1–G19 with status and measured values so far; what was built; stage-0 measurements (test count, speed gate result, per-deal score spread); what broke and what was dropped; what the next sprint does; the AI-log excerpt for the sprint. The talk shows one live thing (engine CLI tournament, or the app shell playing vs the rule bot) and the goals table. The aim for the sprint-1 content is order-of-work steps 0–3 (engine, pipeline, stage-1 run started, app shell). The aim is a target, not a plan against dates (D26): the report shows whatever exists.
- b) Slides only.
- Recommendation: **a**. It reuses `docs/progress.md` and the goals table; nothing is written twice.

**B8-6. Report writing cadence (ERK report, 11 Jan).**
- a) Skeleton in `report/` from the start of building: section headings, stack table, goals table pulled from README. Method and stack table updated at the end of each session that changes them. Results filled as measurements land in `docs/progress.md`. Final pass at the end.
- b) Written at the end from the files.
- Recommendation: **a**. The AI-use declaration (R17) and stack table (R13) are hard to reconstruct late.

**B8-7. "Not in scope" list.**
- a) README and plan carry a short "Not in scope" section: 3-player tarok (after T0, if time), online multiplayer (T3), LLM narration (never), code from other tarok engines (never), the rule variants in the left-out list of `rule-switches.md`, styles as fine-tuned copies (T2).
- b) No such list.
- Recommendation: **a**. It tells the reader what the goals do not claim.

**B8-8. Plan document for the proposal.**
- a) After Batch 8, `plan.md` is renamed `plan.md` and tidied: decisions referenced by number, open items marked, sections 6 (compliance mapping) and 7 (fixed points only) completed. The proposal text is derived from it.
- b) Keep the draft as is and write the proposal separately.
- Recommendation: **a**. One source for the proposal, README and report.

## Batch 7 — working with agents day to day (asked 2026-11-09, answered 2026-11-10; see D70–D79 and plan.md section 5)

Context: the course grades the process (R4, R9, R14, R17): how work was split, which files carried state, how output was verified before each commit, and which prompt and model produced which part. Primary tool: Claude Code with Claude Fable 5.1 (F6). The user reviews TypeScript/Vue, Python, Rust, C++ (F5). Progress is recorded thoroughly instead of dates (D26). These are Claude's proposals; the course text is the only source.

**B7-1. Unit of work: task specs.**
- a) Every task is a spec file `docs/specs/NNN-short-name.md`: goal, acceptance criteria (the tests or checks that prove it), files expected to change, out of scope, the model and tool that will run it. Claude drafts, the user approves, an agent executes, verification runs, the commit references the spec. Specs are numbered and never deleted; status at the top (draft / approved / done / dropped).
- b) GitHub Issues as the task unit.
- c) Chat only, no task files.
- Recommendation: **a**. Files carry state across sessions (G6) and are the "specs, progress files" the report template asks about. Issues can mirror specs later if useful.

**B7-2. State files.**
- a) `docs/planning/` (decisions, open questions, plan, research, AI log) stays as is. Add `docs/progress.md` (one entry per session: date, what was done, measurements, what is broken), `docs/specs/` (tasks), `docs/architecture.md` (the built architecture, kept current), `CLAUDE.md` at the repo root (standing instructions for every agent session).
- b) One big `STATUS.md`.
- Recommendation: **a**.

**B7-3. Verification before each commit.**
- a) Checklist in `CLAUDE.md`: (1) the spec's acceptance criteria are met and named in the commit; (2) tests pass locally (`cargo test`, app tests, `pytest`, as applicable); (3) the user reads the diff; (4) an agent review pass over the diff for correctness, separate from the writing pass; (5) CI green after push. For model weights: the golden forward-pass test. For rule changes: the scenario tests for that toggle.
- b) Tests and CI only.
- Recommendation: **a**. Step 3 is what makes it your process rather than the agent's.

**B7-4. Acceptance criteria before tests.** a) The user approves the acceptance criteria in the spec before an agent writes the tests, so tests cannot be written to fit the code. b) Agents write tests freely. Recommendation: **a**.

**B7-5. Commit convention.**
- a) `type(scope): subject` (types: feat, fix, test, docs, plan, chore, train, model). Body says what and why. Trailers: `Spec: docs/specs/NNN-name.md` (when a spec applies), `Produced-by: Claude Code <version>, model <tag>` (or `Produced-by: user` for hand-written changes), `Session: <ai-log row>`, `Co-Authored-By` line. One commit per task or logical step. No end-of-day dumps.
- b) Plain messages.
- Recommendation: **a**. It makes the commit log the replication record the template asks for (R14) and gives G19 something to count.

**B7-6. Session logging.**
- a) One `ai-log.md` row per session: date, tool and version, model tag, what the agent did, what the user did, outputs. Prompts summarised in the row; standing instructions live in `CLAUDE.md`; a prompt is stored verbatim in `docs/prompts/` only when it is reused (e.g. the lesson-text prompt). Subagents get a sub-row with their model.
- b) Full transcripts exported per session.
- Recommendation: **a**. Transcripts are optional extras; the row plus commit trailers already give prompt, model and output traceability.

**B7-7. Tools and roles (the agentic-stack table).**
- a) Claude Code with Claude Fable 5.1 for planning, code, tests, research subagents and review passes. Figma connector for the wireframe. GitHub Actions for CI. A local Ollama model only later, with one declared role (e.g. a second-opinion review or Slovenian text checks), if time allows (F6). Every model gets its own row with a pinned tag and the date range of use.
- b) Several models from the start.
- Recommendation: **a**.

**B7-8. Branching.**
- a) Trunk-based: small commits on `main`; a branch only for a long or risky change (e.g. a training-pipeline rewrite), merged with a merge commit so the history stays visible.
- b) A pull request per task.
- Recommendation: **a**. Solo project; the course grades the commit history, not PRs.

**B7-9. Session routine.**
- a) Start: read `docs/planning/README.md`, `docs/progress.md`, the open specs. Work in spec order. End: update `docs/progress.md`, the spec status, `ai-log.md`; commit; push.
- b) Free form.
- Recommendation: **a**. Written into `CLAUDE.md` so every session does it.

**B7-10. Training runs as commits.**
- a) Each training run has a config file under `src/train/configs/`, a run log in `docs/progress.md` (steps, hours, metrics, checkpoint hash), and released weights in `models/` with a `MODEL.md` (config, data, date, metrics). A `model:` commit per released weight file.
- b) Weights outside git.
- Recommendation: **a**, with weights kept small (one f16 file per release). Large intermediate checkpoints stay out of git.

## Batch 6 — measurement: the numbered goals (asked 2026-11-09, answered 2026-11-09; see D65–D69 and plan.md section 4)

Context: the course wants goals someone can check (R7, R12). They go into `README.md` and the report as G1, G2, …. Every goal below names a number, how it is measured, and where the measurement lives. Thresholds are Claude's proposals; the ones most worth adjusting are marked. Sources: research/05 (evaluation protocol), research/07 (faithfulness checks D1–D8, D10).

**B6-1. Goal list.** Accept, or change thresholds (give the goal and the new number).

Rules and engine
- G1. The engine passes a rule-scenario suite of at least **200** tests covering the baseline and every T0 toggle value, plus property tests (card conservation, 70 points per deal, legal-move sets) on 100,000 random deals. Measured by `cargo test` in CI.
- G2. Native, WASM and PyTorch agree: identical legal-move sets and scores on 10,000 random games; forward-pass outputs within 1e-4 (fp32) / 1e-2 (fp16) on 10,000 random states. Measured by the parity tests in CI.

Training pipeline
- G3. End-to-end self-play throughput of at least **20,000** steps/s on the training PC (D22). Measured by the stage-0 benchmark script; the number is logged in `docs/progress`.

Agent strength (8-seating duplicate protocol, D25)
- G4. The trained agent (transformer) beats the rule bot by a positive mean score per deal with a 95% confidence interval that excludes zero, over at least **2,000** deals. [threshold worth adjusting: a minimum margin, e.g. +5 points per deal]
- G5. Zero illegal moves in 100,000 self-play deals; declare rate, pass rate and announcement rate per contract logged and within ranges set in stage 2 (no all-pass collapse).
- G6. Agent vs the PIMC/ISMCTS benchmark at a fixed iteration budget: result reported with a 95% CI over at least 2,000 deals. No pass/fail threshold; the honest number is the result. [option: add "not worse than the benchmark" as an aspirational target, marked as such]
- G7. Transformer vs MLP control, same pipeline, same step budget: score difference with a 95% CI over at least 2,000 deals, reported.

Explanations (faithfulness)
- G8. Partner-prediction accuracy before the called king falls: at least **60%** on held-out deals (chance is about 33%). Measured on 10,000 held-out self-play deals.
- G9. Belief head: Brier score better than the uniform prior by at least **20%** on held-out deals; expected calibration error reported.
- G10. Q-head calibration: mean absolute error between predicted and realised deal score reported on held-out deals. [threshold optional, e.g. ≤ 15 points]
- G11. Attribution sanity: rank correlation between attributions from trained and weight-randomised models below **0.2**; deletion-curve AUC better than random ordering on at least 1,000 decisions.
- G12. Counterfactual consistency: the model plays the stated card in at least **99%** of shown counterfactuals.
- G13. Template audit: **100%** of rendered explanation clauses are backed by their signal and threshold, checked by a test over sampled decisions.

Phone and app
- G14. Agent move latency at most **300 ms** on the reference phone (to be named; see B6-2); app shell plus weights at most **10 MB**; first load at most 3 s on a 4G connection (Lighthouse or manual timing). Measured on the Pages build.
- G15. Coached play, review and adviser each complete a full deal end to end in the T0 app (manual test script, recorded in `docs/`).
- G16. Adviser: a full deal (hand, bids, king, talon if declarer, 12 tricks) can be entered in at most **4 minutes** by the user. Timed.
- G17. At least **5** scripted lessons and at least **10** rule cards in Slovenian, each tied to a seeded deal or rule.
- G18. Human sessions: at least **50** deals played against the agent by at least **3** people, results and feedback recorded, reported with standard error as anecdote. [option: drop if time runs short; keep as T1]

Process
- G19. **100%** of commits on `main` carry the tool and model trailer (P3); `ai-log.md` has a row for every session; `README.md` lists every tool with a pinned model tag.

**B6-2. Reference phone for G14.** a) Your own phone (name the model). b) A mid-range Android of a friend. c) Browser DevTools CPU throttling ×4 on desktop as a proxy. Recommendation: **a**, with c as the CI-able proxy.

**B6-3. Strength margin in G4.** a) CI excludes zero (any positive margin). b) At least +5 points per deal. c) At least +10. Recommendation: **a** for the goal, b as the aspiration; tarok's per-deal spread is unknown, so a fixed margin is a guess until stage 1 measures it.

**B6-4. Human sessions (G18).** a) Keep in T0 goals. b) Move to T1 (nice to have). Recommendation: **b**; it depends on other people's time.

**B6-5. Goal numbering.** a) Freeze G1–G19 now and renumber only by appending. b) Renumber freely until the proposal. Recommendation: **a** after the proposal is submitted; b until then.

## Batch 5 — architecture and technology (asked 2026-11-09, answered 2026-11-09; see D51–D64)

Context: Rust engine with the forward pass in Rust, PyO3 to PyTorch (D22); transformer network (D18); model runs in the phone browser (research/06); Vue is the user's stated preference in their global notes and they review TypeScript/Vue, Python, Rust, C++ (F5); online play is T3 (D38). Sources: `research/06` for the browser and training stack. The rest are Claude's proposals.

**B5-1. Engine.**
- a) One Rust crate `tarok-engine`: rules, legal moves, scoring, rule toggles, deal seeding, game records, state encoding, and the network forward pass. Built three ways: native library for training actors (PyO3), WASM for the browser (wasm-bindgen, SIMD), native CLI for tests and tournaments.
- b) Rust for training plus a separate TypeScript engine for the app, kept equal by cross-tests.
- Recommendation: **a**. One rules implementation means one set of rule tests and no drift between what the agent learned and what the app enforces. b doubles the rule-switch work (D12).

**B5-2. App framework.**
- a) Vue 3 + Pinia + Vite, TypeScript, custom CSS variables (no Tailwind), VueUse for storage. PWA via vite-plugin-pwa.
- b) React.
- c) Svelte.
- Recommendation: **a**. It is the stack you review best and your notes already set its conventions (Pinia store per concern, Teleport for drawers, v-reveal). Agents produce it reliably.

**B5-3. Where the model runs.**
- a) In the browser only, inside the engine's WASM module. Weights as a versioned f16 file fetched once and cached by the service worker. No server.
- b) A small inference server.
- c) Both, browser by default.
- Recommendation: **a**. Nothing in T0–T2 needs a server; the table adviser must work offline at a real table.

**B5-4. Forward pass for the transformer in the browser.**
- a) Hand-written in Rust inside the engine crate (embedding, attention, LayerNorm, GELU, heads), with a golden test against PyTorch on 10,000 random states on every weight export. ONNX export kept in CI only as a second cross-check.
- b) tract-onnx compiled into the WASM module.
- c) ONNX Runtime Web (10–12 MB runtime).
- Recommendation: **a**, with b as the fallback if the hand-written pass is too slow or too much work. A hand-written pass exposes the hidden state and attention weights directly, which the explanation layer needs (D16). The network is small (4+ layers, 256 wide), so the code is a few hundred lines.

**B5-5. Training code.**
- a) Python package `train/`: PyTorch learner, config files, checkpointing, evaluation runner, export script. Rust actors called through PyO3/maturin return batches as NumPy arrays. Native Windows, PyTorch cu130 wheel (Turing supported). No WSL2.
- b) All in Rust (burn/candle).
- Recommendation: **a** (research/06). PyTorch tooling and debugging outweigh the FFI cost. Pin versions in `requirements.txt` and `Cargo.lock`.

**B5-6. Repository layout.**
- a) `src/engine/` (Rust crate), `src/app/` (Vue), `src/train/` (Python), `src/assets/cards/` (SVG generator and output), `docs/` (planning, architecture notes, screenshots), `report/` (ERK source), `models/` (released weights, small), `.github/workflows/`.
- b) Separate repositories per part.
- Recommendation: **a**. The course names `src/` and `docs/`; one repo keeps one commit history, which is graded.

**B5-7. Hosting and demo.**
- a) GitHub Pages from the same repo, deployed by GitHub Actions on push to `main`. Phone demo = open the URL. `README` gives install, run and demo steps.
- b) Cloudflare Pages or Netlify.
- c) Local only.
- Recommendation: **a**. No extra account; the repo goes public on 23 Nov anyway.

**B5-8. Storage.**
- a) Browser storage (IndexedDB for games and sessions, localStorage for settings via VueUse `useStorage`), plus JSON export/import of games, sessions and presets. No backend.
- b) Backend database.
- Recommendation: **a**.

**B5-9. Game record format.**
- a) One JSON schema for every deal, used by self-play logs, app games, adviser sessions and lessons: seed, preset and toggle values, model version, seat names, full deal, and for every decision the acting seat, the observation as that seat saw it (information-set discipline, research/07), the legal actions, the chosen action, and the agent's outputs if an agent acted. Defined in the engine crate; validated in tests.
- b) Separate formats per use.
- Recommendation: **a**. Review, replays, puzzles and the faithfulness checks all read the same records.

**B5-10. Card assets.**
- a) Index-only SVG cards generated by a script from one template (54 files): large Roman numeral for taroks, suit symbol and rank for suit cards, colour-blind-safe suits. Your own work by authorship of the template; licensed CC BY 4.0 in the repo, separate from the code licence. Style per your craft aesthetic (warm palette, serif numerals).
- b) Hand-drawn cards.
- Recommendation: **a**. Consistent, cheap, readable on a phone. A hand-drawn "classic" skin can come later (T2).

**B5-11. Code licence.** a) MIT for code, CC BY 4.0 for cards and texts. b) Apache-2.0. c) GPL. Recommendation: **a**; no copyleft dependency is planned (D9 bans the copyleft tarok engines anyway).

**B5-12. Engine tests.**
- a) Rule scenario tests per toggle (from `rule-switches.md`), property tests (card conservation, 70 points per deal, legal-move sets), golden games replayed from records, parity tests native ↔ WASM ↔ PyTorch forward pass, Python binding tests.
- b) Fewer: scenarios and parity only.
- Recommendation: **a**. The counts feed the measurement batch.

**B5-13. CI.** a) GitHub Actions: `cargo test`, `cargo clippy`, WASM build, app lint/unit tests, Python tests, golden forward-pass test when weights change, Pages deploy. b) No CI. Recommendation: **a**.

**B5-14. Offline.** a) PWA: service worker caches the app and the weights; weights refetched silently if evicted (iOS 7-day cap); never block the UI on cache presence. b) No offline support. Recommendation: **a**.

## Batch 4 — rules (asked 2026-11-09, answered 2026-11-09; see D43–D49)

Source: `rule-switches.md` (39 toggles, presets, incompatibilities, left-out list), derived from `research/01`. Claude read the whole file. Facts in it come from the research subagent's reading of pagat.com, the Tarok.net rulebook, the TARZS rules and others; a few cells are marked unverified. Context: 4-player (D4), first model on one default preset with play-changing toggles fixed (D20).

**B4-1. Default preset.**
- a) Your own table's rules. You answer the 11 open defaults below; the result is saved as the preset "Default" and is the rule set the first model is trained on.
- b) pagat.com's 4-player description.
- c) The "Majority" preset (per toggle, the option most Slovenian sources support).
- Recommendation: **a**. You are the one who checks the agent's play and the rule tests. A rule set you know by heart is the one you can verify. pagat.com and Majority stay as named presets.

**B4-2. The 11 open defaults** (from `rule-switches.md` section 6). Answer each with a letter.
1. S14 discarding taroks: a) allowed, shown face up; b) only when forced.
2. S25 rounding: a) nearest 5; b) exact.
3. S29 mondfang: a) −20; b) −21.
4. S28 klop "full": a) more than 35 points; b) 35 or more.
5. S26 partner's share: a) same as declarer; b) half.
6. S33 radelc cancellation: a) only when the declarer wins; b) after the next game as declarer, won or lost.
7. S34/S35 session: unused radelci a) −100 each, b) none; session end a) škis round, b) fixed deal count (how many), c) open-ended.
8. S6 odprti berač in the first model: a) yes, on by default; b) in the engine but pinned off until T1.
9. S7 barvni valat: a) in the engine, pinned off until T1 (proposed); b) in the first model.
10. S1 compulsory klop at a cumulative score of exactly 0: a) yes (pagat.com); b) none.
11. S18 kontra depth: a) four levels (kontra, re, sub, mort, ×16); b) two (×4).
- Recommendation: answer from your table. Where your table has no habit: 1b, 2b, 3b, 4b, 5a, 6a, 7 none + škis round, 8a, 9a, 10b, 11a. Reason: these are the options with the most Slovenian sources behind them; 8a and 9a keep the first model's action space small.

**B4-3. The toggle list and tiers.** 39 toggles: T0 12 (S6, S14, S15, S18, S22, S25, S26, S28, S29, S31, S32, S33), T1 13, T2 14 (incl. four 3-player-only).
- a) Accept. b) Changes (name the toggle and the new tier or option).
- Recommendation: **a**.

**B4-4. The left-out list** (15 variation points dropped, 12 partly, each with a reason in section 5).
- a) Accept. b) Bring back a point (name it).
- Recommendation: **a**.

**B4-5. Scoring-only T0 toggles in the first model.**
- a) Feed the T0 scoring-only toggles (S15, S22, S25, S26, S28, S29, S31, S32, S33) to the network as inputs and randomise them in self-play, so one model covers all their values.
- b) Fix them to the default preset for the first model; add them to the input later with the rule vector.
- Recommendation: **a**. They change the payoff only, not the legal moves, so they cost no new actions. D20 allows this. Risk: slightly more to learn; mitigated by evaluating per preset.

**B4-6. Incompatibility handling in the UI.**
- a) Dependent toggles are greyed out and forced (e.g. klop off forces radelci off); presets set every toggle; the share code encodes all toggle values; a warning lists what a preset leaves unspecified.
- b) No enforcement; a warning only.
- Recommendation: **a**. The 13 rules in section 3 are mechanical.

**B4-7. All pass with klop off (S4 = off).** No source says what happens. a) Redeal by the next dealer. b) Keep klop always on in T0 and T1 (S4 moves to T2). Recommendation: **b**; it removes a source-less rule from the first releases.

**C6. Figma wireframe timing.** The connector is available (D41). a) Next session: Claude writes the screen spec, then builds the wireframe in Figma, with the pitch slide text after it. b) After Batch 5 (architecture). Recommendation: **a**; the screens depend on Batches 1–3 only, which are decided.

## Batch 3 — product and screens (asked 2026-11-09, answered 2026-11-09; see D31–D42)

Context: Learn → Play → Table (D2), Learn screens built first (D29), live adviser in the core (D3), adviser asks for the learner's card first (D17), explanations layered (D16), own SVG cards (D11), 4-player (D4). Sources: `research/02` (existing apps, borrowable features), `research/07` (explanation display). No new research was run for this batch; the options are Claude's design proposals.

**B3-1. Primary user.**
- a) A player who knows the rules and wants to play better. Beginners get a rules layer on top.
- b) A beginner who has never played tarok.
- c) Both as equals.
- Recommendation: **a**. The explanation signals (expected score, partner belief, attributions) are about strategy. A beginner needs rules first, which is cheap to add as rule cards. Designing for the beginner first would push the agent's output out of the main screens.

**B3-2. Form factor.**
- a) Phone-first web app (portrait), installable as a PWA, usable on desktop.
- b) Desktop-first, phone later.
- c) Both from the start, separate layouts.
- Recommendation: **a**. The table adviser is used on a phone. One responsive layout keeps the Figma work small.

**B3-3. Screen list for Tier 0** (the Figma wireframe).
- a) Home · Learn hub (lessons, progress) · Lesson deal (table with teaching overlay) · Play table (game screen with explanation panel) · Post-game review (trick by trick, divergence, score loss) · Adviser (hand entry → trick-by-trick entry → learner's card → contrast) · Rules and presets (toggles, incompatibility warnings, share code) · Levels (bot ladder with measured strength) · Settings (language, card style).
- b) Same, but Lesson deal, Play table and Adviser are one table component in three modes (one screen in Figma, three states).
- c) A trimmed list: Home, Table (3 modes), Review, Rules. Levels and Settings folded into Home.
- Recommendation: **b**. One table component with modes is less to build and keeps the explanation panel identical everywhere. Levels and Settings stay separate screens because they carry report results (strength ladder) and the rule toggles.

**B3-4. What "teaching as you go" means.**
- a) Scripted lessons: each lesson is a seeded deal chosen to trigger one concept (e.g. partner inference, pagat safety, when to kontra); the explanation layer narrates; the learner plays it.
- b) Coached free play: the learner plays any deal; the app interrupts when the learner's intended card loses more than a threshold against the agent's choice, and shows the contrast.
- c) Both: lessons first, then coached play with an adjustable interrupt threshold.
- Recommendation: **c**. Lessons give structure for a beginner-to-intermediate path; coached play scales without writing content. Lesson deals can be mined from self-play by the key-moment method (research/07, method 13).

**B3-5. Lesson content and who writes it.**
- a) Claude drafts the lesson list and texts from the rules and the agent's signals; the user, who plays, corrects them.
- b) The user writes them.
- Recommendation: **a**. Template sentences are bound to signals (D16), so most "teaching" text is generated from numbers. Strategy framing needs a player's judgement, which is the user's review step.

**B3-6. Learn features and tiers.** Proposed: post-game review (T0); coached play (T0); scripted lessons (T0, small set; grows in T1); bidding adviser from the Q over bids (T1); "what if" replays (T1); puzzles generated from key moments (T1); progress tracking (T1); card-counting trainer (T2); puzzles from own mistakes with spaced repetition (T2).
- a) Accept. b) Move the bidding adviser to T0. c) Other changes.
- Recommendation: **a**. The bidding adviser is cheap once bidding is learned, but bidding is learned in stage 2, after card play.

**B3-7. Adviser input flow (T0).**
- a) Hand entry on a 54-card grid (tap 12 cards). Then bidding entry (what each seat bid), king call, talon shown if the learner is declarer. Then trick by trick: tap the cards others played in order; the grid hides cards already seen. Before each of the learner's plays: tap the intended card → agent's card and contrast.
- b) As a, but play phase only in T0 (bids and talon entered as a summary: contract, declarer, called king).
- c) Voice or camera entry.
- Recommendation: **b** for T0, **a** in T1. The agent needs the contract and the called king to reason; it does not need the full bid sequence to give card-play advice. Entering every bid is friction at a real table. Camera entry is out (high risk, no gain for the core).

**B3-8. Play features and tiers.** Proposed: play vs bots (T0); levels (T0); daily deal with comparison to the bots (T1); share a deal by code (T1); beat-the-bot duplicate mode (T2); online play with friends (out of the course scope: needs a server and adds nothing to the agent core).
- a) Accept. b) Keep online play as T3 (after the course). c) Other.
- Recommendation: **b**. Listing it as T3 records the idea without planning for it.

**B3-9. Table tools and tiers.** Proposed: scoring calculator (T1; the rules engine already computes it); house-rules share code (T1; the preset is a short string); score sheet for a session (T2); rules arbiter (T2).
- a) Accept. b) Other.
- Recommendation: **a**.

**B3-10. Languages.**
- a) i18n keys from the first screen, English text first, Slovenian added as a translation pass. Tarok terms stay Slovenian in both.
- b) Slovenian first.
- c) English only during the course.
- Recommendation: **a**. The demo and report are in English; the users are Slovenian; keys from the start cost little, retrofitting costs a lot.

**B3-11. Figma wireframe.**
- a) Claude writes a screen-by-screen spec (layout, elements, states); the user draws it in Figma.
- b) Claude also builds a clickable HTML wireframe from the spec; the user screenshots it into Figma or redraws it.
- c) Use a Figma connector if one is available in the user's Claude setup.
- Recommendation: **b**. The HTML wireframe becomes the first UI code later; the spec is needed either way.

**B3-12. Tier scheme.** T0 = must work for the demo; T1 = planned; T2 = stretch; T3 = after the course.
- a) Accept. b) Other.
- Recommendation: **a**.

## Batch 2 — bots (asked 2026-11-09, answered 2026-11-09; see D14–D26)

Sources: `research/05` (training method), `research/06` (network, browser), `research/07` (explanations). Claude read the method, failure-mode, evaluation and recommendation sections of all three; the subagents read the papers. Key numbers that are inferred, not measured: pipeline step rates, training hours, tarok's per-deal score spread. Nothing in the literature trains a rule-conditioned card-game policy, and no user study of explanations exists for any card game.

**B2-1. Training method.**
- a) PPO actor-critic with a full-information critic (critic sees all hands, talon and true partner during training; actor sees only its own view), self-play with 20% past checkpoints. Plus a Deep Monte Carlo (DouZero-style) run on the same pipeline as a control and fallback.
- b) Deep Monte Carlo only.
- c) PPO with a behaviour-cloning warm start from a search bot from day one.
- d) AlphaZero-style with determinisation.
- Recommendation: **a**. PerfectDou's ablation (read by the subagent): vanilla PPO against DouZero reached win rate 0.509; the same PPO with a full-information critic reached 0.738. The hidden partner is exactly what the critic can be told. DMC needs 10^9–10^10 steps in Dou Dizhu. AlphaZero-style lost at student scale without supervised pretraining (Jass, Klaverjas). c is kept as a fallback if the agent loses badly to the benchmark.

**B2-2. Heads on the network (what explanations are built from).**
- a) Actor trunk with: policy head (masked logits), an observation-only Q-per-action head regressed on returns (usable in the browser, gives "expected score per card"), a decomposed value head (trick points / king / pagat / announcements / penalties), auxiliary heads for partner seat and unseen-card location at low loss weight. Full-information critic is a separate network, training only.
- b) Policy and value only. Explanations post hoc (probes, perturbation).
- c) Q-per-action only (DMC style).
- Recommendation: **a**. The PPO critic needs hidden information, so it cannot produce expected scores on the phone; an observation-only Q head fills that gap. Research 07's methods 1, 4, 11 and 12 need these heads. Cost at inference is negligible. Risk: auxiliary losses can weaken play; mitigation is to measure strength with and without and keep weights ≤ 0.1.

**B2-3. Explanation methods and order** (this also answers C1).
- a) In order: (1) intrinsic signals (Q per card, margin, reward components) rendered through templates bound to thresholds; (2) belief and concept readouts (partner estimate, trumps out, pagat safety, final score) via auxiliary heads and post-hoc probes; (3) perturbation attribution by card swaps and single-edit counterfactuals; (4) review replays and key-moment summaries. LLM narration optional and last, local Ollama model, review mode only, with a hallucination check.
- b) Only (1) and (2).
- c) LLM narration as a core feature.
- Recommendation: **a**. Each method has a numbered faithfulness check (research 07, D1–D10), which feeds the course's checkable goals. Evidence from chess: a good action-specific attribution raised puzzle accuracy from 57% to 72%; two older saliency methods lowered it. LLM commentary has documented hallucination even with strong models and does not run on phones.
- Sub-decision: in adviser mode the learner enters their intended card first, then sees the agent's card and the contrast. Reason: studies on human-AI decisions show people copy the AI otherwise. Recommendation: yes.

**B2-4. Network and encoding.**
- a) Flat encoding of about 620 features (own hand, cards played per seat, current trick, talon seen, discards, contract, called king, partner seat if revealed, announcements, counts, phase, rule vector), seat-relative. MLP 620→512→512→256, about 0.8 M parameters (1.5 MB fp16). GRU over the play history as a measured ablation later.
- b) GRU over history from the start.
- c) Transformer over card tokens.
- Recommendation: **a**. Every credible trick-taking net is a shallow wide MLP of 1–7 M parameters; the Skat imitation net at 2.4 M ran at 2.5 ms per move on one CPU thread. A card-aligned flat encoding keeps attributions readable per card. Start simple, measure, add order information only if the ablation says so.

**B2-5. Phases and action space.**
- a) One network for all phases. Phase one-hot in the input. One masked action vector of about 140 logits (bids, king call, talon choice, single-card discards in sequence, announcements and kontra one at a time, 54 cards).
- b) Separate networks per phase.
- Recommendation: **a**. Masking is a valid policy gradient (Huang and Ontañón). Separate heads are an optimisation to try only if bidding underperforms.

**B2-6. Rule switches inside the agent.**
- a) One network with a rule vector, trained on a mixture of presets from the start.
- b) One model per preset.
- c) First model on one default preset with play-changing toggles fixed; rule vector and preset mixture added in a later stage (research 05 stage 3). Scoring-only toggles can be inputs from the start.
- Recommendation: **c**. Rule-conditioned card-game policies have no published precedent, so start without that risk and add it once the basic loop is proven. The rule list and the default preset come in Batch 4.

**B2-7. Curriculum.**
- a) Phase by phase: card play with a fixed contract and a rule-called king → talon exchange → bidding → announcements and kontra → klop and berač last. Each phase has monitors (declare rate, pass rate, announcement rate, partner-prediction accuracy, legal-move violations).
- b) Whole game from the start.
- Recommendation: **a**. Bidding collapse ("never bid") is documented three times in this game family; kontra must exist before bidding is trained or the agent over-bids.

**B2-8. Training pipeline.**
- a) Rust engine with the forward pass in Rust; self-play actors on 12 CPU threads; PyO3 hands batches to a PyTorch learner on the GPU. Gate: at least 20,000 steps/s end to end, measured in week 1.
- b) Rust engine, Python actors with batched GPU inference.
- c) Python environment.
- Recommendation: **a**, decided by measurement. Research 05 and 06 differ on where inference runs during self-play (GPU batches vs CPU in Rust); both agree the engine must be Rust. A 10^9-step run is estimated at 3–9 h with a fast pipeline and 2–6 days in Python. These rates are inferred; no Rust trick-taking engine publishes a benchmark. PyTorch still ships CUDA wheels for this GPU (Turing). torch.compile is not usable on it under Windows; eager mode is fine. 6 GB VRAM is not a constraint for a 0.8 M-parameter net.

**B2-9. Other bots.**
- a) Random bot and a rule-based bot (per-contract heuristics) in stage 0; PIMC/ISMCTS search bot in stage 3 as the benchmark and, if needed, a behaviour-cloning teacher; a cheating full-information version of the agent as an upper bound; past checkpoints as yardsticks.
- b) Search bot early (stage 0–1).
- Recommendation: **a**. The search bot is only needed when there is something to benchmark (D10). Build it early only if bidding collapse needs seeding with non-passive games.

**B2-10. Difficulty levels and styles.**
- a) Levels = random bot, rule bot, and checkpoints of the trained agent at measured strengths; styles (e.g. aggressive bidder, cautious) = fine-tuned copies with small reward changes, later tier.
- b) Levels by sampling temperature only.
- c) Separate training runs per level.
- Recommendation: **a**. Checkpoints give measured strength for free from the evaluation harness. Temperature alone produces random blunders rather than weaker play.

**B2-11. Evaluation protocol.**
- a) Fixed seeded deal files. Each deal played in 8 seatings (A in each seat with B elsewhere, and the reverse). Mean, standard error, paired t-test. 2,000 deals for routine checks, 10,000 for release claims, recomputed once the per-deal spread is measured. Behaviour monitors from day one. Human sessions of 50–200 deals reported as anecdote with standard error.
- b) Simpler: 4-seat rotation, 1,000 deals.
- Recommendation: **a**. Sample-size formula n = (1.96·σ/d)². With an assumed σ of 50 points per deal, ±5 points needs about 400 deals, ±2 points about 2,400. σ for tarok is unknown and must be measured.

**B2-12. Stages and budget** (research 05, G2; weeks counted from the start of building).
- Stage 0 (wk 1–2): engine, rules tests, harness, random and rule bots, pipeline speed gate.
- Stage 1 (wk 2–3): card play only, 10^7 then 10^8 steps. Gate: beats random widely by 10^7; beats the rule bot at card play by 10^8.
- Stage 2 (wk 3–5): talon, bidding, announcements, kontra, then klop and berač.
- Stage 3 (wk 5–6): search benchmark, tournament, rule vector on a preset mixture; BC warm start if the agent loses badly.
- Stage 4 (wk 6–8): one or two 10^9 runs overnight, export to WASM, phone test, human sessions.
- Stage 5 (wk 8–9): evaluation tables, ablations, writing.
- Options: a) accept as the draft schedule; b) compress stages 1–2; c) other.
- Recommendation: **a** as a draft; the sprint plan in Batch 8 will align it with 23 Nov, 13 Dec and 11 Jan. Note: 66 days from 2026-11-06 is about 9.4 weeks including planning, so the stages overlap the proposal and checkpoint dates.

## Batch 1 — foundations (asked 2026-11-06, answered 2026-11-09; kept for the record)

### Facts only the user knows

- **F1. Topic approval.** Is a tarok app on the Moodle topic list (e.g. as "browser game"), already approved, or still to be approved at consultation? Own topics need approval before 18 Nov.
- **F2. Your tarok.** Which form do you play (3 players, 4 players with a called king, both)? How well do you play? Which house rules does your table use?
- **F3. Time.** Hours per week until 11 Jan. Dates you cannot work. (The exam is 4 Jan.)
- **F4. Compute.** Is this PC (Ryzen 5 5600, 32 GB, GTX 1660 SUPER 6 GB) the training machine? Can it run overnight or for several days? Any other compute: the course's dingo server, a cloud budget?
- **F5. Review skills.** Which languages can you read well enough to catch an agent's mistakes: TypeScript/Vue, Python, Rust, C++?
- **F6. Agent tools.** Which tools and plans do you have (Claude plan and its limits, the course's pi + dingo, local Ollama)? Does the course expect local or dingo models to be used?
- **F7. Tarok Counter.** Research found "Tarok Counter" (GitHub user gajbrus; web + Android, closed source, updated 2026-11-04): score sheet with a rule engine, heuristic and Monte Carlo bots, online play, replays. Do you know it? Is it a classmate's or a friend's?

### Decisions

**D1. Centrepiece — what must be excellent, with the rest thinner.**
- a) The explaining bot. One rules engine, one bot that scores every legal move, and an explanation built from those scores. Play, learn and table use are layers on it.
- b) Self-play-trained bots and their measured strength.
- c) The teaching experience (tutorial, review, puzzles).
- d) The real-life table tools.
- Recommendation: **a**. All three uses need it. It gives checkable numbers for the report. Research found only one tarock app with "ask the bot why" (KubiTarock, for Königrufen) and none for Slovenian tarok.

**D2. Order of the three uses if time runs short.**
- a) Play → Learn → Table.
- b) Learn → Play → Table.
- c) Table first.
- Recommendation: **a**. Play is the test bench for the engine and bots. Learn is Play plus explanations. Table needs its own input screens. Note: play-against-bots already exists (TAROK.net, Tarock Palčka), so Play alone is not the pitch. The pitch is the explanation.

**D3. The real-life use.**
- a) Live adviser in the core, as in the brief.
- b) Adviser in Tier 1, on top of the play core. Input designed to work during a hand (with the table's consent) and after it.
- c) Score sheet and scoring calculator first, adviser later.
- d) Leave all real-life features for after the course.
- Recommendation: **b**. Research found no adviser for real tables, so it is the new part. Score sheets already exist. The adviser is only as good as the bot behind it, so it comes after the bot. Live advice is cheating unless the table agrees; after-the-hand entry avoids that.

**D4. Which form of the game is the baseline.**
- a) 4 players with a called king. No official ruleset exists; reference would be pagat.com plus the Tarok.net rulebook.
- b) 3 players. Official TARZS tournament rules exist (2010, amended to 2022). No hidden partner, so bots and explanations are simpler. Earlier academic work (Silicon Tarokist 2003) is 3-player, which gives a comparison.
- c) Both from the start.
- Recommendation: **the form you play most**, since you have to catch rule errors. If you play both equally: **b** for the core and 4 players as the first expansion. The engine should be designed for both either way.

**D5. What "played differently everywhere" covers.**
- a) Slovenian tarok and its house rules only.
- b) Also the neighbouring games (Königrufen, Hungarian tarokk, Czech taroky).
- Recommendation: **a**. The neighbouring games differ in deck, partner call or scoring unit. They are separate games, not settings. Research found 55 variation points inside Slovenian tarok alone; which become switches is a later batch.

**D6. Repository and planning files.**
- a) Start git now. Commit the planning files. Create `lukaJiglic-acs-project` on GitHub as private now, public by 23 Nov.
- b) Local git now, GitHub later.
- c) No git until building starts.
- Sub-question: planning files stay in `planning/` at the root, or move to `docs/planning/`?
- Recommendation: **a**, with `docs/planning/`. The commit history is graded as the log of how you worked, and planning is part of that. The course names `docs/` as the place for notes.

**D7. Order of the planning itself.**
- a) Product core and screens → architecture and agent workflow → bots → measurement → tiers and timeline. A deeper bot-research pass runs before the bots batch.
- b) Bots first, since they carry the most risk.
- c) Workflow first, since the repo goes live on 23 Nov.
- Recommendation: **a**. The proposal and Figma wireframe are due in 12 days and need the product and screens.

## Backlog — later batches (not asked yet)

None. Batch 8 was the last planned batch. New questions go to "Loose questions" below or become a clarification (C-numbers).

## Loose questions noticed along the way

- ~~The `project/` folder: public repo or only the report source?~~ Answered: only the report source (D28), `project/` gitignored.
- ~~Who draws the Figma wireframe?~~ Answered: Claude through the Figma connector, from an approved screen spec (D50).
- ~~OpenSpiel's tarok engine worth a closer look before Batch 4.~~ Closed: no code from other engines (D9); rules were derived from research/01 instead.
- Tarok's per-deal score variance is unknown. It sets how many deals a strength comparison needs. Measured early in stage 0 (D25). Still open; needs an engine.
- Proposal format for 18 Nov: the course text gives no length or template for the proposal itself. Ask the user, or check Moodle. **Still open; blocks the proposal text.**
- The Figma file sits in the user's drafts (starter plan, three pages per file at most, so the wireframe is on one page in rows A–E). The lecturer needs a share link; sharing is the user's action.
- In the wireframe the suit glyphs come from a fallback font and ♦ shows in red. Cosmetic. The real cards are the script-generated SVGs (D60).
- Card index letters in the wireframe (K, D, C, P for kralj, dama, kaval, pob) are drafts. Decide with the card SVG spec.
- Weight file size for the 4-layer, 256-wide transformer is not estimated; G14's 15 MB budget assumes it fits. Measure at the first export.
- Git warns LF→CRLF on every commit (`.gitattributes` has `* text=auto`). Harmless; decide at step 0 whether to force LF.
- **Team play (user, 2026-12-09).** The agents play solo contracts well but do not work together with a partner in team play. The user: this "will need serious attention later". Raise it as the first item once the 6 × 256 run, spec 033 and the redesign pick are done: measure cooperation first, then a batch of options.
- **Redesign (user, 2026-12-09).** C3-B chosen and refined (D239, `docs/design/templates/c3b-dodelana.html`). The user: "zaenkrat naj bo tako". The redesign spec waited until the user asked; the user asked on 2026-12-10, spec 035 drafted, Batch 45.
- **Separate networks per contract (user, 2026-12-09).** The user asked how separate networks would work: one each for barvni valat, berač, klop, valat and the normal game, and one for bidding. Claude's reading (not yet measured):
  - Gains: one goal per network (berač takes no trick, klop the fewest points, valat every trick); settings per contract; easier diagnosis.
  - Losses: rare contracts get few samples and stay weak; shared skills (following suit, counting taroks) are learnt again per network; bidding must know how well the play networks play, so separate training chases moving targets; more GPU memory, training time and download size (one network is about 5 MB of the 15 MB budget); more export, test and WASM work.
  - Recommended path: (1) measure strength per contract first, against `rule-v0` and self; (2) if a contract is weak, a shared trunk with separate heads per contract group (normal and solo games, berač and klop, valats, bidding); (3) force rare contracts in a share of training deals so they get enough samples; (4) fine-tune specialists only where needed, as with `tarok-c2`.
  - Separate networks would not fix team play, which happens inside the normal game.
  - Raise together with team play, after the 6 × 256 run is evaluated: a batch with options and the per-contract measurement.
- **The other contracts and the rule switches (user, 2026-12-10).** The user: "Treba bo vključiti tudi druge igre kot so barvni valat, spremembe pravil in podobno." Odprti berač and barvni valat are in the engine behind a switch, off (spec 010); the rule switches of `rule-switches.md` are not in training or the app. Plan it with team play and the per-contract networks.
- **Planning after the redesign and the evaluation (user, 2026-12-10).** Asked as Batch 46, answered (D242 to D254). The user: "Po spremembi designa in evalvaciji začni planirati vse kar sva govorila." Once spec 035 is live and the 6 × 256 run is evaluated, Claude drafts a plan with batches for: team play, separate networks per contract, the other contracts and rule switches, spec 033 (evaluation suite), the 6 × 384 run (asked first, D228), search in play (D214), a realistic beginner (C17).
