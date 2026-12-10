# 032 — the agent's choices before the first card

Status: **approved** (2026-12-07, D209 to D212); done 2026-12-09 (`tarok-c2` released, D226). Part 1 built 2026-12-08. Batch 40 answered (D217 to D220): part 1b, temperature steps in card play, is added; its criteria 23 to 32 are approved (D221). Part 1b built 2026-12-08: steps T = 0, 1.5 and 3, named Težko, Srednje and Lažje, shown as 0, 0.5 and 1 (D222 to D224). Then parts 2 and 3. Penalty: open point B (b), D210. Fine-tune config: C (a), D211. The user plays a few deals with part 1 before the run ask (D212). The training run of part 3 waits for a separate yes (D208). Parts 2 and 3 built 2026-12-08 (D225); the fine-tune ran 2026-12-08 to 2026-12-09 and is evaluated (criterion 18). The release as `tarok-c2` waits for the user (criterion 19).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

The agent plays its early decisions better: bidding, contract choice, king call, talon pick, discard, announcements and kontra. Three parts, in this order:

1. **Choice rule** (D204, D207). The agent takes its most likely action before the first card. In card play it still draws from its policy. Measured against `rule-v0` and against the agent as it is now.
2. **Failed-claim penalty in training** (D206). The announcer of a failed claim pays once more, in training only. Paper scoring stays (D203).
1b. **Temperature steps in card play** (D217 to D220). Before the first card the agent stays on its most likely action. In card play a temperature sets how it picks, offered as a few fixed difficulty steps, each with its own measured line. The default is the strongest step.
3. **Fine-tune** (D205). Lower entropy targets for the early phases, then more training of `tarok-c1` with the penalty of part 2. The run itself needs the user's explicit yes (D208).

## Why

- The user, 2026-12-07: the agents play the cards well, but "at the beginning they are making very poor decisions on what to play, what to pick from the talon, what to put down, what claims to make, when to kontra".
- The claim count (Batch 38, `src/bots/tests/claims_measure.rs`, `tarok-c1` in all four seats, 3,000 deals, seed 37000): drawn from the policy, opponents made 349 trula and kralji claims and 302 failed. With the most likely action they made 1, and it did not fail. The failed claims had a median policy probability of 2.5% to 3.4%.
- Training keeps each phase's policy spread on purpose: the entropy targets are a quarter of random play's entropy (D136, D149). The app draws from that spread (D188 A).

## What exists (checked in the code, 2026-12-07)

- `src/bots/src/net.rs`: `NetBot` draws every action with `draw(logits, legal, uniform(stream, decisions))`. `probabilities` gives the softmax over legal slots in f64. The stream is the key's stream at letter NA or NB.
- `src/app/engine-wasm/src/table.rs:228`: the app's "Agent" level is a `NetBot`. The app and the arena share this code.
- `src/bots/src/arena.rs`: eight seatings, paired, on rayon threads; the result does not depend on the thread count. `src/bots/src/bin/arena.rs` is the command line.
- `src/app/src/game/strength.ts`: the strength line in Settings reads `models/tarok-c1/strength.json`, which `tools/write_strength.py` writes from a match file.
- `src/engine/src/score.rs`: `ScoreParts` has ten parts; `entry()` adds up the paper parts, trula and kralji among them; `training_entry()` is the paper entry plus the +70 of a cancelled radelc (D117 B). The round knows each bonus's announcer (`round.announced(bonus)`).
- `src/engine/src/encode/reward.rs` builds the reward parts from the score; every part sums to zero over the four seats. `src/engine/src/record.rs` stores the paper parts (`entry_parts`) in each record, and replay compares them.
- `tools/write_strength.py` reads the Python evaluator's match file (`b_name`). The Rust arena's summary names the bot `b`.
- `src/train/tarok_train/contract.py`: `SCORE_PARTS` has ten names; the value head predicts them (D121).
- `src/train/tarok_train/train.py`: `--resume` goes on from a checkpoint with the checkpoint's own config. There is no way to start a new config from a checkpoint's weights.
- `tarok-c1` is `checkpoint-006000.pt` of `full-c-transformer-20261201-160545`; the file is on disk. That run took 7.1 to 7.3 s per update on the GTX 1660 SUPER, peak 4,570 MiB (the acting cache alone 2,080 MiB at 512 tables).
- Entropy targets now (`full-c-transformer.toml`): bidding 0.2, contract choice 0.03, king call 0.35, talon pick 0.45, discard 0.6, announcements 0.25, play 0.25. The controller keeps each weight in [0.01, 1.0].

## Readings (Claude's, to be confirmed)

1. "Before the first card" is every phase from Bidding to Announcements. Kontra is a move in the Announcements phase, so it is included.
2. "Most likely" is the legal slot with the highest probability; a tie goes to the lowest slot. The bot still counts the decision, so the card-play draws use the same uniform numbers as before for a given decision index.
3. "Drop actions under 10%" (variant c): legal actions with probability under 0.10 are removed and the rest drawn in proportion. If none reaches 0.10, the most likely action is played.
4. The penalty of part 2 is the value one seat of the declarer's side writes for the failed bonus, kontra and radelc included. It is a new training-only field of `ScoreParts`, like `radelc`: `entry()` leaves it out, `training_entry()` adds it. `reward.rs` adds it to the reward part of its bonus (trula, kralji, …), so the value head keeps its ten parts, the network's shape does not change, and the fine-tune starts from `tarok-c1` as it is. The paper parts in records do not change. Its size and scope are open point B.
5. The temperature T acts in Play only. T is held as a whole number of hundredths (0 to 1,000, so T = 0 to 10), which keeps it exact in snapshots and names. The weight of a legal slot is `exp_neg((logit − max) / T)` in f64, with T = hundredths / 100; the value is never above 0, so no T gives NaN. `powf` is not used, because native code and WASM need not give it the same bits. The draw uses `draw`'s own loop (`u < sum` over weight / total). So T = 1 gives exactly the slots of `LikelyBeforePlay`. T = 0 is `most_likely`. Before Play the agent always takes the most likely action (D217).
6. A session keeps the step it started with: every deal of the session, "Nadaljuj" and a reload take T from the session's snapshot, not from the step kept in local storage. A new step applies to the next new session.
7. A snapshot of the level "net" of version 2 is read as T = 1. Version 2 has been written since spec 022. Snapshots written before part 1 were played with `Draw`; they may fail replay already since part 1, and they still may.

## Acceptance criteria

### Part 1: the choice rule

1. `net.rs` has a choice rule with four values: `Draw` (as now), `LikelyBeforePlay` (D204), `LikelyEverywhere`, `DropUnder10`. `NetBot` takes it. The crate's default stays `Draw`, so existing users of `NetBot` do not change; the app passes `LikelyBeforePlay` explicitly.
2. Unit tests in `src/bots`, written before the code:
   - `LikelyBeforePlay` returns the most likely legal slot in each phase before Play, and the same slot as `Draw` in Play for the same stream and decision index.
   - A tie goes to the lowest slot.
   - `DropUnder10` never returns a slot under 0.10 when one at or above 0.10 exists; with none, it returns the most likely slot.
   - `Draw` gives the same actions as before the change on a stored deal (a golden list of slots).
3. The arena command line takes `--a-choice` and `--b-choice`, each `draw|likely-before-play|likely-everywhere|drop-under-10`. The rule is part of the bot's name in the match file.
4. The app's "Agent" level uses `LikelyBeforePlay`. The WASM module is rebuilt. The app tests and the parity goldens pass; any golden that changes is regenerated and named in the commit.
5. Measurement, 10,000 deals in eight seatings each (D184 D), seeds named in the Results:
   - each of the three new rules against `rule-v0`;
   - each of the three new rules against `Draw`.
   h with its 95% interval for each of the six. Written to the Results with run time.
6. Decision by the numbers. If another rule's h against `rule-v0` is above that of `LikelyBeforePlay`, the two play a direct match of 10,000 deals. `LikelyBeforePlay` stays unless that match's interval excludes zero in the other rule's favour. If it does, the choice goes to the user.
7. `claims_measure.rs` gets a third mode, `LikelyBeforePlay`, and its counts go to the Results next to the two of Batch 38. Its claim counts must equal the "most likely" column of Batch 38, because every decision before play is the same; a difference is a fault. Only the failures may differ.
8. `tools/write_strength.py` also reads the Rust arena's summary, with a test. `models/tarok-c1/strength.json` is written again from the new match against `rule-v0`. The Settings line shows it. `MODEL.md` names the choice rule.

### Part 1b: temperature steps in card play (D217 to D221)

23. `ChoiceRule` gains `Tempered(u16)`, T in hundredths: most likely before Play, temperature T in Play (reading 5). A value above 1,000 is refused where it is parsed. `Tempered` is not in `ChoiceRule::ALL`; `name()` returns a `String`, `tempered-0.5` for 50 (no trailing zeros), so one T has one name. The four rules of part 1 stay as they are.
24. Unit tests in `src/bots`, written before the code:
    - `Tempered(0)` returns the same slot as `LikelyEverywhere`, and `Tempered(100)` the same slot as `LikelyBeforePlay`, at every decision of the stored deals of criterion 2, same stream.
    - For T = 0.5 and T = 2 on a fixed logit vector, the probabilities equal the softmax of logits / T, within 1e-12; a draw with a known uniform number returns the expected slot.
    - On a fixed logit vector the entropy rises with T over 0.25, 0.5, 1, 2, 3.
    - At T = 0 a tie goes to the lowest slot. At T = 0.01 a vector with a large logit spread gives no NaN.
    - Names: `tempered:0.5` and `tempered:0.50` parse to the same rule; `tempered:-1`, `tempered:nan`, `tempered:10.01` and `tempered:0.005` are refused.
25. The arena takes `--a-choice tempered:T` and `--b-choice tempered:T`, T with at most two decimals. The bot's name in the match file ends in `:tempered-T`.
26. Measurement: `Tempered(T)` against `rule-v0` for T = 0.5, 1.5, 2 and 3, each 10,000 deals in eight seatings, seed 32100. T = 0 and T = 1 use the existing `likely-everywhere` and `likely-before-play` matches; criterion 24 shows they play the same moves. The Results get a table with h, its 95% interval, points per deal and run time for all six values of T.
27. Choosing the steps. From the table Claude proposes two to four steps, each with a temperature and a Slovenian name. Every step's interval against `rule-v0` lies above zero (D218). Neighbouring steps must differ measurably: the per-deal difference of h between their two matches (same seed, so the same deals in the same seatings) has a 95% interval that excludes zero. Separate intervals against `rule-v0` are not used for this; they overlap even for T = 0 and T = 1, whose direct match is +0.011 to +0.017. The proposal goes to the user as a batch before the app code of criterion 29.
28. `models/tarok-c1/strength.json` keeps `model` and `date` at the top and gets `steps`: for each its T in hundredths, its name key, h with interval, points per deal with interval, seed, source file and the source's sha256. `tools/write_strength.py` writes it from one match file per step, `--step T NAME FILE`, also in `--check` mode. It maps `likely-everywhere` to T = 0, `likely-before-play` to T = 1 and `tempered-X` to T = X, and refuses a file whose rule does not give the step's T. Tests in `tools/tests` cover the mapping and the refusal. The readers of the file are updated: `src/app/src/engine/model.ts`, `src/app/src/game/strength.ts`, `src/app/src/views/PlayView.vue`, `src/app/tests/unit/net-level.test.ts` (it pins the line and matches `MODEL.md` against the file). `MODEL.md` lists the steps and their lines.
29. The app. The setup sheet shows the steps under the level "Agent", where the level is chosen. The default is the strongest step (D219). The choice is kept in local storage. Each step shows its name, its shown temperature and its own line in the form of `level.net.line`. The shown temperature is the step's T divided by the weakest step's T, so the steps read 0, 0.5 and 1 (D222). T goes from the sheet to the session: `game.ts` `start`, the `start` message of `protocol.ts`, `host.ts`, `startWithModel` in `wasm.rs`, a field of `Session` so that every later deal of the session uses it, and `Table::try_new_with` and `replay_with` in `table.rs`, which build the net bot with `Tempered(T)` in place of the fixed `NET_RULE`. `restoreWithModel` takes T from the snapshot (reading 6).
30. The snapshot of the level "net" goes to version 3 and stores T in hundredths. Version 2 is still read, as T = 1 (reading 7). The restore check accepts version 3 for "net". A test covers each version.
31. Tests:
    - a binding test: a session at a given T plays the same moves as the bots crate's `Tempered(T)`, and a restored session keeps its T;
    - the test `s032_c04_the_level_net_uses_likely_before_play` is replaced by one for the step list; the callers of `startWithModel` (`net_level.rs`, `binding.rs`, the Node test) pass T;
    - app unit tests: the step list, the default, the kept choice, the line of each step, the shown temperature of each step, and that each step's name key exists in `sl.ts`;
    - the parity golden `net-parity.json` is written for the default T = 0 and for one step with T above 0, so the draw path keeps its native-to-WASM check; the commit names it.
    Planted faults, each caught by a named test: T applied before Play; T inverted (logits × T in place of logits / T); the worker ignoring the chosen step; a restore taking T from local storage.
32. A separate Opus review pass over part 1b's diff before its commit.

### Part 2: the failed-claim penalty

9. Scenario tests in a new `src/engine/tests/failed_claim.rs`, written before the code, one per case, with hand-built deals or found seeds:
   - an opponent announces kralji and fails: the paper entries are as before; the announcer's training entry is lower by the value the declarer's side writes (20 without kontra);
   - the same under kontra: lower by 40;
   - an opponent announces trula and makes it: no penalty;
   - the cases of open point B's scope (declarer's side, kralj ultimo, pagat ultimo), as decided;
   - under a declarer's radelc, which doubles the declarer's side's parts: lower by 40 without kontra;
   - a silent valat that cancels the announced bonuses: no penalty;
   - an announced valat: no penalty (valat keeps D141 5 a).
10. `training_entries()` holds the penalty; `entries()`, every paper total and the records' `entry_parts` are unchanged. The record tests and the golden record change only in the engine version (`record.rs`, `flow_c.rs`, `golden/record_seed_42.json`); nothing else in them changes.
11. The training environment's `reward_parts` hold the penalty in the part of its bonus. A Python test checks that the parts of a seat still add up to its reward and that each part still sums to zero over the four seats.
12. The engine version goes to 0.5.1 (a training change, no rule change). The Python and WASM modules are rebuilt. `check_models.py` warns that `tarok-c1` names 0.4.0 and the engine is 0.5.1.
13. Planted faults, each caught by a named test: the penalty in the paper entry; the penalty on the announcer's partner; the penalty on a made claim.

### Part 3: the fine-tune (the run waits for the user's yes, D208)

14. `train.py` takes `--init-from <checkpoint>`: a new run with its own config, starting from the checkpoint's actor and critic weights. The optimizer, the entropy controller and the opponent pool start fresh; the pool starts with the checkpoint itself. A test checks that the first update's weights before the step equal the checkpoint's.
15. A config `src/train/configs/finetune-c1-early.toml` with the values of open point C. Every changed key names its decision in a comment.
16. A test on the CPU with the mock environment runs two updates of the new config from a saved checkpoint. No GPU run before the ask of criterion 17.
17. The fine-tune is run only after the user's explicit yes, with config, length and GPU time named in the ask (D208). The ask covers a smoke run of 20 updates first and then the full run; the smoke run's log goes to `docs/progress.md`.
18. Evaluation of the result (if it was run), each 10,000 deals in eight seatings, both sides under `LikelyBeforePlay`:
    - the new checkpoint against `tarok-c1`;
    - the new checkpoint against `rule-v0`;
    - the claim count of criterion 7 for the new checkpoint;
    - the per-phase entropies at the end of the run against the targets.
    The Results note that the gain mixes three changes: the penalty, the lower targets, and the rule of 35 plus a card (D197), since `tarok-c1` was trained on engine 0.4.0.
19. A release as `tarok-c2` (with `MODEL.md`, the golden forward-pass test, the f16 file and `strength.json`) only if the user decides so after criterion 18. Its `MODEL.md` notes that the trula and kralji parts of its value head include the penalty, which `signals.py` reads as they are.

### All parts

20. `docs/architecture.md` names the choice rule and the training-only penalty.
21. Tests pass: `cargo test` in engine, bots and binding; `pytest`; the app tests; `python tools/check_skeleton.py`.
22. A separate Opus review pass over each part's diff before its commit. One commit per part.

## Not in this spec

- A change to the paper scoring of claims (D203).
- A bigger network, other training changes, the evaluation suite: Batch 39 E to H.
- A realistic human-like beginner. A high temperature makes random blunders, not a beginner's plan (D218). Parked in the open questions.

## Open points (Batch 39 A to D, answered)

A a, B b, C a, D a (D209 to D212).

## Review of the draft (2026-12-07)

A separate Opus pass checked the draft against the code. It found three faults (the penalty in a paper part would change `entry()` and the records; the golden record must change its engine version; `write_strength.py` cannot read the arena's summary), five gaps (the crate default, one choice flag for both bots, the radelc and silent-valat cases, the memory of a 6-layer net, the zero-sum effect of the penalty) and some small points. All are worked into the criteria, the readings and Batch 39.

## Review of the part 1b draft (2026-12-08)

A separate Opus pass checked readings 5 to 7 and criteria 23 to 32 against the code. Worked in:
- T in hundredths (u16), so `ChoiceRule` and the snapshot keep `Eq`, names are canonical and replay is exact. The weight formula avoids NaN at small T; `powf` is not used.
- Neighbouring steps are judged by the paired per-deal difference, since separate intervals against `rule-v0` overlap for T = 0 and T = 1.
- The mapping of the existing match files to T = 0 and T = 1.
- The readers of `strength.json`, and the full path of T from the setup sheet to the table.
- A session keeps its step; restore takes T from the snapshot. Reading 7 corrected: version 2 dates from spec 022.
- The parity golden covers one step with T above 0, so the draw path keeps its native-to-WASM check.
- D218 corrected: the lines are on the setup sheet, not in Settings.

## Results

### Part 3, the run, 2026-12-08 to 2026-12-09

The user said yes on 2026-12-08 (D225): a smoke run of 20 updates, then 1,000 updates of `finetune-c1-early.toml` from `tarok-c1` (`full-c-transformer-20261201-160545/checkpoint-006000.pt`). Both ran on commit `d2015a3`, clean tree, GTX 1660 SUPER, engine 0.5.1.

**Smoke run (criterion 17).** `runs/smoke-finetune-c1-early-transformer-20261208-234716`: 20 updates in 137.5 s, 708,622 decisions, 0 illegal actions, peak tensor memory 2,324 MiB. KL 0.0117 at the first update, then 0.003 to 0.010.

**Full run (criterion 17).** `runs/finetune-c1-early-transformer-20261208-234949`: 1,000 updates in 7,211 s (2 h 0 min), 35,433,520 decisions, 4,914 played per second, 90% trained (100% of the current network's seats). 0 illegal actions. Peak tensor memory 2,325 MiB. KL 0.002 to 0.010 after update 50 (median 0.0045). Time: update 62%, acting 31%. `checkpoint-001000.pt` SHA-256 `a6b2119d…77c0`; its f16 export (`export/model.safetensors`, not released) `c9bfc9a1…f7f0`.

**Entropies at the end (criterion 18).** Means over updates 901 to 1,000, from the TensorBoard file. The band is 75% of the target either side.

| Phase | Target | Fine-tune, updates 1–20 | Fine-tune, 901–1,000 | Weight, 901–1,000 | `tarok-c1`, 5,901–6,000 |
|---|---|---|---|---|---|
| bidding | 0.100 | 0.160 | 0.105 | 0.020 | 0.199 |
| contract choice | 0.015 | 0.049 | 0.025 | 0.001 | 0.056 |
| king call | 0.175 | 0.175 | 0.188 | 0.066 | 0.349 |
| talon pick | 0.225 | 0.275 | 0.220 | 0.033 | 0.444 |
| discard | 0.300 | 0.556 | 0.434 | 0.001 | 0.595 |
| announcements | 0.125 | 0.122 | 0.125 | 0.151 | 0.249 |
| play | 0.250 | 0.501 | 0.373 | 0.001 | 0.526 |

- Every phase ends inside its band. Over the last 100 updates, 0.51 phases per update were outside it (mostly contract choice); `tarok-c1` ended at 1.66.
- Discard and play stay above target with the weight at its floor of 0.001: the policy loss alone keeps them there.
- Announcements needed a weight of 0.15 to hold 0.125, as `tarok-c1` needed 0.14 to hold 0.25.

**Claims in training.** Share of deals with the announcement, means over the same updates:

| Announcement | `tarok-c1`, 5,901–6,000 | Fine-tune, 1–20 | Fine-tune, 901–1,000 |
|---|---|---|---|
| trula | 0.200 | 0.071 | 0.069 |
| kralji | 0.071 | 0.028 | 0.003 |
| kralj ultimo | 0.005 | 0.003 | 0.000 |
| pagat ultimo | 0.081 | 0.085 | 0.059 |
| kontra on a bonus | 0.117 | 0.047 | 0.022 |

- Most of the drop in trula came in the first 20 updates: 0.209 at update 1, 0.05 at update 5. In those updates the announcement weight was low (0.004 to 0.018, against `tarok-c1`'s 0.14) and the announcement entropy fell from 0.225 to 0.067. The penalty also acted from update 1. The run cannot tell which caused the drop.
- By updates 13 to 20 trula was at 0.03 to 0.06. That is below `tarok-c1`'s own most-likely rate (181 of 3,000 deals under `likely-before-play`), so the most likely choice itself changed.
- Kralji kept falling to update 1,000.
- Declarer wins: 0.69 in `tarok-c1`'s last 100 updates, 0.68 here.

**Matches (criterion 18).** The f16 export of `checkpoint-001000.pt`, both sides `likely-before-play`, 10,000 deals in eight seatings, the Rust arena, 12 CPU threads. Script: `src/bots/results/s032-finetune-matches.sh`. The `tarok-c1` line against `rule-v0` is the part 1 match on the same seed.

| A | B | Seed | h (95% interval) | Points per deal | Run s |
|---|---|---|---|---|---|
| fine-tune | `tarok-c1` | 32400 | +0.018 (+0.013 to +0.024) | +0.9 | 2,084 |
| fine-tune | rule-v0 | 32100 | +0.087 (+0.081 to +0.093) | +4.3 | 950 |
| `tarok-c1` | rule-v0 | 32100 | +0.094 (+0.089 to +0.100) | +4.7 | 1,610 |

- Paired per deal on seed 32100 (`results/s032-finetune-paired.py`): fine-tune minus `tarok-c1` is −0.0074 (−0.0119 to −0.0029), −0.37 points per deal. The interval excludes zero.
- So the fine-tune beats `tarok-c1` directly, and scores less than `tarok-c1` against `rule-v0`.
- The `tarok-c1` match against `rule-v0` ran on engine 0.5.0. Matches score the paper reward, which 0.5.1 did not change, and the spec 012 files are equal on both versions (part 2).

Behaviour of A in the two `rule-v0` matches:

| | Fine-tune | `tarok-c1` |
|---|---|---|
| announcements per game | 0.064 | 0.086 |
| kontras per game | 0.071 | 0.050 |
| ena: share of deals as declarer, win rate | 0.575, 0.613 | 0.498, 0.624 |
| solo tri: share, win rate | 0.228, 0.719 | 0.240, 0.750 |
| dve: share, win rate | 0.005, 0.706 | 0.033, 0.655 |

Against `tarok-c1` the fine-tune declares ena in 0.363 of deals (win rate 0.655); `tarok-c1` in 0.250 (0.690). It plays more ena and wins a smaller share of them.

**Claims (criterion 18).** `claims_measure.rs` with `TAROK_CLAIMS_MODEL` set to the export, in all four seats, 3,000 deals, seed 37000, 1,261 s. It uses 3,000 deals as in criterion 7, so the counts compare with `tarok-c1`'s. The test prints "tarok-c1 self-play" as a fixed label; the model line above it names the export.

| Model, mode | Opponent trula (failed) | Opponent kralji (failed) | Declarer's side trula (failed) | Declarer's side kralji (failed) | Points to the declarer's side from failed opponent claims |
|---|---|---|---|---|---|
| `tarok-c1`, draw | 198 (158) | 151 (144) | 384 (169) | 93 (75) | 12,100 |
| fine-tune, draw | 20 (12) | 2 (2) | 193 (34) | 12 (8) | 780 |
| `tarok-c1`, likely-before-play | 1 (0) | 0 (0) | 180 (24) | 0 (0) | 0 |
| fine-tune, likely-before-play | 1 (0) | 0 (0) | 155 (12) | 0 (0) | 0 |
| fine-tune, likely-everywhere | 1 (0) | 0 (0) | 155 (9) | 0 (0) | 0 |

- Drawn from the policy, failed opponent claims fall from 302 to 14, and their points from 12,100 to 780. The median policy probability of a failed opponent trula is 1.4%.
- Under `likely-before-play`, which the app plays, the opponents' claims were already few. The declarer's side announces trula 155 times instead of 180, and 12 fail instead of 24.

**What the gain mixes (criterion 18).** The fine-tune differs from `tarok-c1` in three ways at once. They are the failed-claim penalty, the lower entropy targets (with a fresh, low entropy weight), and the rule of 35 plus a card (D197), since `tarok-c1` was trained on engine 0.4.0. The run does not separate them. The trula drop in the first 20 updates does not separate them either.

### Part 3, code built 2026-12-08 (the run follows)

**Code.**
- `src/train/tarok_train/train.py`: `--init-from <checkpoint>` and `Trainer.init_from`. A new run of `--config` takes the checkpoint's network and critic weights. The optimiser, the entropy controller (every phase at `[ppo] entropy_weight`), the counters, the generators and the environment start as the config makes them. The pool starts with the checkpoint, and its frozen seats play from the first deal. `check_init_source` refuses another encoding version, another network kind or other architecture keys, before the run folder is made. Another engine version is allowed: `tarok-c1` was trained on 0.4.0. The checkpoint's name, folder, SHA-256, updates and engine version go into `run-info.json` and every checkpoint (`init_from`); `--resume` keeps them. `--init-from` with `--resume` is refused.
- `src/train/configs/finetune-c1-early.toml`: `full-c-transformer.toml` with the D211 values (early-phase targets halved, play 0.25, min weight 0.001, 1,000 updates). Name, seed 32 and a 240-minute time limit are Claude's choices, marked "spec 032".
- `src/bots/src/bin/arena.rs`: `--b-model PATH` gives B its own weight file, for the fine-tune against `tarok-c1` (criterion 18). `tests/claims_measure.rs` reads `TAROK_CLAIMS_MODEL`.

**Tests (criteria 14 to 16).** `test_spec032.py`, 8 tests (`test_spec016.py` now lists `finetune-*` as aligned): the config against `full-c-transformer.toml` key by key, with each changed key naming D211 or spec 032; the weights before the first update's step equal the checkpoint's, with a fresh Adam, fresh entropy weights and a pool of one; another network refused, another kind refused, another engine version taken; a bad source stops the run before its folder exists; a resumed fine-tune keeps its source; two updates of the config on the CPU with the mock environment from a saved checkpoint, through `main`; `--init-from` with `--resume` refused. `choice_rule.rs`: the arena's `--b-model`.

**Review.** A separate Opus pass found no blocking bug. It dry-loaded `checkpoint-006000.pt` into the config: the architecture keys match, strict loading works, the SHA-256 is `tarok-c1`'s. Its minor points were fixed (the early check, per-network architecture keys, four tests). Three questions it raised, not changed, as D211 and D225 decided the config:
- The fresh entropy controller starts every phase at 0.01; `tarok-c1` ended at 0.069 to 0.139 in bidding, king call, talon pick and announcements. Criterion 14 asks for the fresh start.
- The learning rate stays 3e-4 with a fresh Adam.
- With a pool of 10 and a snapshot every 20 updates, `tarok-c1` leaves the pool at update 200.

### Part 2, built 2026-12-08

**Code.**
- `src/engine/src/score.rs`: `FailedClaims` (trula, kralji, kralj ultimo, pagat ultimo) in `ScoreParts::failed_claims`. `charge_failed_claims` runs after `apply_radelci`, so a doubled bonus costs double. For each of the four bonuses with an announcer it reads the part the declarer writes: an announcer on the declarer's side failed if that part is below 0, an opponent if it is above 0. The announcer alone pays minus its absolute value. A bonus a valat cancels is written as 0 and costs nothing. `training_entry()` adds the penalty; `entry()` does not.
- `src/engine/src/encode/reward.rs`: `Rewards::training_parts` is `entry_parts` with the penalty added to parts 2 to 5. The reward parts come from it, so there are still ten. `entry_parts` is unchanged and the records use it. `Rewards::paper_reward` is the reward from the paper entries alone.
- Engine 0.5.1: `Cargo.toml`, the four lock files, the record doc, `record.rs` and `flow_c.rs` tests, `golden/record_seed_42.json`, the app goldens `parity.json` and `net-parity.json`. Each golden differs from the old one only in the version string.
- Matches score by `paper_reward` (P6, to be confirmed): `src/bots/src/arena.rs` and `evaluate.py` (`paper_reward`, used by `play_seating` and `play_letters`). The summary's unit reads "reward on paper". A match plays first deals with no radelci, so the unit equals the old one.

**Tests (criteria 9 to 11).** Written from the criteria before the code.
- `src/engine/tests/failed_claim.rs`, 13 tests: kralji failed by an opponent (20), under kontra (40), a made trula (0), the declarer's own failed trula and pagat ultimo (20 and 50), the declarer's failed pagat ultimo under kontra (100), an opponent's failed pagat ultimo (50), only the announcer pays and not its partner, a failed kralj ultimo, an opponent under the declarer's radelc (40), a silent valat, an announced valat, 3,000 seeded deals at two radelci settings (only announcers of failed claims pay, paper parts untouched), and the reward with the penalty in the kralji part.
- `src/train/tests/test_spec032.py`, 2 tests: over 3,112 deals of the rule bot in the training environment, a seat's ten parts add up to its reward and each part sums to zero over the seats; 74 deals carry the penalty. `evaluate.paper_reward` equals the arena's stored rewards bit for bit over 8,000 seatings.
- `flow_c.rs` c40_c42: the identity "the parts add up to the training entry" now reads the training parts. This is a reward test, not a record test; criterion 10 named the file for its record test only.

**Criterion 12.** `check_models.py` prints "tarok-c1: trained with engine 0.4.0; the engine is now 0.5.1". The Python and WASM modules were rebuilt.

**Planted faults (criterion 13).** Each caught by a named test:
- the penalty in the paper entry: 8 of 11 tests in `failed_claim.rs` fail;
- the penalty moved from the declarer to its partner: `c09_only_the_announcer_pays_not_its_partner` and the 3,000-deal test fail;
- the penalty on a made claim: `c09_an_opponent_who_makes_the_trula_pays_nothing` and the 3,000-deal test fail.

**Found while building.**
- The arena and `evaluate.py` scored matches by the training reward. With the penalty, strength numbers would shift and stop being comparable with earlier files. They now use the paper reward (P6).
- The two spec 012 tests that compare a Python match with arena files check the engine version. The arena was run again on 0.5.1 into `rule-v0-vs-random-1101-e051` and `rule-v0-vs-silent-random-1102-e051`. Every deal and every summary number equals the `-e050` files; each record differs only in the version string.
- Random legal play bids a high contract nearly every deal, where no bonus is announced: 7,829 random deals held no penalty. The Python test uses the rule bot instead.

**Review.** A separate Opus pass over the diff found no serious problem. It checked the sign of a failed claim at every kontra level and under the radelc, valat, klop and the high contracts, and the leaks of the penalty (none: only the training environment and `play_deal(training=True)` read it). Its minor points, all handled:
- `docs/encoding.md` said the first nine parts add up to the paper entry and did not name the penalty: both fixed.
- No hand-built case for kontra on a failed declarer-side claim or for an opponent's failed pagat ultimo: two tests added.
- A comment in `test_spec006.py` named only the +70: fixed.
- `signals.py` (`play_out` and the outcome numbers) reads the training reward, so its point numbers include the penalty. That matches the value head. A `tarok-c2` `MODEL.md` must say so (criterion 19).
- The Python test's check that a penalised deal has a claim part is weak; the Rust test c10 checks where the penalty lands.

**Test runs.** Engine 333; bots 82; WASM crate 43; app 191 (2 skipped); tools 108; Python `not slow` 470 of 471 (spec 012 c14, a `machine` test whose reference was written on 0.4.0, fails since 0.5.0); `check_skeleton` 10 of 10; fmt and clippy clean.

### Part 1b, built 2026-12-08

Criteria 23 to 31 are met; criterion 32 is the review below. The code was written while the PC was paused (D221), then built, tested and measured when it was free.

**Code.**
- `src/bots/src/net.rs`: `ChoiceRule::Tempered(u16)`, `tempered_probabilities`, `draw_tempered`, `MAX_TEMPERATURE_HUNDREDTHS`; `name()` returns a `String`; `from_name` reads `tempered:T` and `tempered-T` (criterion 23). The weight is `exp_neg((logit − max) / T)` in f64, so native and WASM give the same bits (criterion 24). The arena takes `--a-choice tempered:T` (criterion 25).
- `tools/write_strength.py`: `steps()`, `hundredths_of_choice`, `--step T NAME FILE`, also with `--check`. `models/tarok-c1/strength.json` has three steps; `MODEL.md` lists them (criterion 28).
- `src/app/engine-wasm`: `table::Net` (model and T) in place of `NET_RULE`, `DEFAULT_TEMPERATURE = 0`; `Session::new_with` takes T and every deal of the session uses it; snapshot version 3 with `temperature`, version 2 read as T = 1; `startWithModel` takes T; `restoreWithModel` takes T from the snapshot (criteria 29 and 30).
- The app: `strength.ts` reads the steps; the setup sheet lists them under "Agent", each with its name, shown T and line; the choice is kept in local storage (`tarok.settings`, `netTemperature`); `start` carries T through the protocol, the host and the game store (criterion 29).

**Tests (criterion 31).** Written from the criteria before the code. `src/bots/tests/temperature.rs`, 11 tests: T = 0 and T = 1 equal `likely-everywhere` and `likely-before-play` over 15 stored deals; the probabilities against a reference softmax; the draw; names; the arena flag. `src/app/engine-wasm/tests/net_level.rs`, 5 new tests: the default, a session at T plays as the crate's tempered bots, the restore keeps T, version 2 reads as T = 1, out-of-range T is refused. The parity golden `net-parity.json` was written again: 200 deals at T = 0, 50 at T = 1.5. App: `net-store.test.ts` (the step list, the default, the kept choice, each line and shown T, the T sent by "Začni", "Nadaljuj" ignoring a changed choice) and `net-level.test.ts` (each step's line, its match file and `MODEL.md`). `tools/tests/test_write_strength.py`: the mapping and the refusal.

**Planted faults (criterion 31).** Each was planted alone and caught:

| Fault | Caught by |
|---|---|
| T applied before Play | `c24_before_play_every_temperature_takes_the_most_likely`, `c24_t0_is_likely_everywhere_and_t1_is_likely_before_play` |
| T inverted (logits × T) | `c24_the_probabilities_are_the_softmax_of_logits_over_t` and three more |
| The worker ignoring the chosen step | `the chosen T goes to the worker, the session and its snapshot`; `"Začni" sends the chosen step to the worker` |
| A restore taking T from local storage | `"Nadaljuj" takes T from the snapshot, not from a new choice (reading 6)` |
| "Začni" ignoring the chosen step | `"Začni" sends the chosen step to the worker` |
| The shown T divided by 100 | `three steps, strongest first, shown as 0, 0,5 and 1`; the `MODEL.md` test |

**Review (criterion 32).** A separate Opus pass over the diff found no serious bug. Fixed from it: the host refuses a T that is not a whole number from 0 to 1000 before WASM cuts it to a `u16` (1.5 would become 1, 65536 would become 0); the draw's rounding fallback skips a slot of probability 0; `write_strength.py` reads ASCII digits only; `models/README.md`, `src/app/README.md` and `docs/architecture.md` describe the steps and snapshot version 3. Each fix has a test. Kept: the step buttons use `aria-pressed`, as the level buttons do.

**Builds and tests.** fmt and clippy clean in the bots and WASM crates. Bots crate: all tests pass (11 in `temperature.rs`, 1 new unit test). WASM crate: 43. App: 191 unit tests, 2 skipped (they need `TAROK_GOLDEN_DIR`); typecheck, lint and the style check clean; Playwright 86 passed, 2 skipped. Tools: 108. Python `not slow`: 468 of 469; the failure is spec 012 c14 (see below). `check_skeleton` 10 of 10. One fix while building: a `u16` slot compared with a `usize` in `s032_c31`.

**Found, not changed.** `net-store.test.ts`, "Nadaljuj on a net session shows nalaganje modela …" (spec 022) fails about one run in three, also at the commit before part 1b (4 of 12 runs). The shared WASM module's memory is overwritten during that test: a state's JSON reads as garbage and a live session reports "the session has ended". It needs its own investigation. `test_spec012.py` c14, a `machine` test, still fails since engine 0.5.0 (its reference names 0.4.0).

**Matches (criterion 26).** `tarok-c1` with `Tempered(T)` against `rule-v0`, 10,000 deals in eight seatings, seed 32100, 12 CPU threads. T = 0 and T = 1 are the `likely-everywhere` and `likely-before-play` matches of part 1; their run times are not comparable, because those matches shared the CPU. Script: `src/bots/results/s032-tempered-matches.sh`.

| T | h (95% interval) | Points per deal | Seconds |
|---|---|---|---|
| 0 | +0.106 (+0.100 to +0.111) | +5.3 | 1,582 |
| 0.5 | +0.102 (+0.096 to +0.108) | +5.1 | 1,348 |
| 1 | +0.094 (+0.089 to +0.100) | +4.7 | 1,610 |
| 1.5 | +0.084 (+0.078 to +0.089) | +4.2 | 1,388 |
| 2 | +0.072 (+0.066 to +0.077) | +3.6 | 1,275 |
| 3 | +0.049 (+0.043 to +0.054) | +2.4 | 1,429 |

**Paired differences (criterion 27).** Per deal, h at the lower T minus h at the higher T, over the same 10,000 deals. Script: `src/bots/results/s032-paired.py`, which also checks each h against the arena's summary.

| Pair | Difference of h (95% interval) |
|---|---|
| 0 − 0.5 | +0.0034 (+0.0009 to +0.0060) |
| 0.5 − 1 | +0.0078 (+0.0053 to +0.0104) |
| 1 − 1.5 | +0.0105 (+0.0080 to +0.0130) |
| 1.5 − 2 | +0.0121 (+0.0096 to +0.0146) |
| 2 − 3 | +0.0231 (+0.0202 to +0.0259) |
| 0 − 1.5 | +0.0218 (+0.0185 to +0.0250) |
| 1.5 − 3 | +0.0352 (+0.0320 to +0.0383) |
| 0 − 3 | +0.0569 (+0.0533 to +0.0605) |

Every pair of the six values excludes zero; the full list is the script's output. Strength falls steadily with T. Even T = 3 is ahead of `rule-v0` by 2.4 points per deal.

**The steps (criterion 27, D222 to D224).** T = 0, 1.5 and 3, named Težko, Srednje and Lažje, shown as 0, 0.5 and 1. Neighbours differ: 0 − 1.5 by +0.022 and 1.5 − 3 by +0.035 in h per deal, both intervals above zero.

### Part 1, built 2026-12-08

Criteria 1 to 5, 7 and 8 are met. Criterion 6: the direct match excludes zero in favour of `likely-everywhere`, so the choice goes to the user (Batch 40 A). The app plays `likely-before-play` until then, as D204 says.

**Code.**
- `src/bots/src/net.rs`: `ChoiceRule` (four values, default `Draw`), `most_likely`, `draw_above`, `choose`; `NetBot::with_rule`; `NetMaker` carries a rule. Every decision counts toward the stream, so decision n uses the same uniform number under every rule.
- `src/bots/src/bin/arena.rs`: `--a-choice` and `--b-choice`. The rule is appended to the bot's name, except `draw`, so older files keep their names. A choice on a bot that is not `net` is refused with code 2.
- `src/app/engine-wasm/src/table.rs`: `NET_RULE = LikelyBeforePlay` for the level "net".
- `tools/write_strength.py` reads the arena summary too, and writes the `choice` key.

**Tests (criterion 2).** `src/bots/tests/choice_rule.rs`, 10 tests, written before the code. The `Draw` golden is three deals at seed 32001, written from the code of commit 6d4ce3b. Planted faults caught: `>` instead of `>=` at the 10% floor; the maker ignoring its rule. `tools/tests/test_write_strength.py` gained two tests.

**Golden changed (criterion 4).** `src/app/engine-wasm/tests/golden/net-parity.json` was written again, because the level "net" now takes its most likely action before the first card.

**Matches (criterion 5 and 6).** `tarok-c1`, 10,000 deals in eight seatings, the Rust arena, 12 CPU threads. h is half the paired difference (D158); points per deal are h × 50. The first four ran while the claim count also used the CPU.

| A | B | Seed | h (95% interval) | Points per deal | Seconds |
|---|---|---|---|---|---|
| draw | rule-v0 | 32100 | +0.070 (+0.064 to +0.076) | +3.5 | 1,563 |
| likely-before-play | rule-v0 | 32100 | +0.094 (+0.089 to +0.100) | +4.7 | 1,610 |
| likely-everywhere | rule-v0 | 32100 | +0.106 (+0.100 to +0.111) | +5.3 | 1,582 |
| drop-under-10 | rule-v0 | 32100 | +0.086 (+0.080 to +0.092) | +4.3 | 1,583 |
| likely-before-play | draw | 32200 | +0.030 (+0.025 to +0.035) | +1.5 | 2,759 |
| likely-everywhere | draw | 32200 | +0.041 (+0.036 to +0.046) | +2.1 | 2,144 |
| drop-under-10 | draw | 32200 | +0.026 (+0.021 to +0.031) | +1.3 | 2,335 |
| likely-everywhere | likely-before-play | 32300 | +0.014 (+0.011 to +0.017) | +0.7 | 2,543 |

- `draw` against `rule-v0` gives +0.070, the same as the release's match with the Python evaluator (seed 12100). The two paths agree.
- Every new rule beats `draw` and `rule-v0`, each interval above zero.
- `likely-everywhere` is above `likely-before-play` against `rule-v0`, so the two met directly (criterion 6). Its interval excludes zero.
- Files: `src/bots/results/s032-*.json` (summaries tracked; deals files and records stay local). Script: `src/bots/results/s032-matches.sh`.

**Claims (criterion 7).** `src/bots/tests/claims_measure.rs`, `tarok-c1` in all four seats, 3,000 deals, seed 37000, three modes, 6,885 s on the CPU.

| Mode | Opponent trula (failed) | Opponent kralji (failed) | Declarer's side trula (failed) | Declarer's side kralji (failed) | Points to the declarer's side from failed opponent claims |
|---|---|---|---|---|---|
| draw | 198 (158) | 151 (144) | 384 (169) | 93 (75) | 12,100 |
| likely-everywhere | 1 (0) | 0 (0) | 180 (22) | 0 (0) | 0 |
| likely-before-play | 1 (0) | 0 (0) | 180 (24) | 0 (0) | 0 |

- `draw` and `likely-everywhere` equal the two columns of Batch 38 exactly.
- `likely-before-play` makes the same claims as the "most likely" column. Two more fail, because card play is drawn. This is what the criterion allows.
- The old "most likely" mode of Batch 38 broke ties to the last slot; `most_likely` takes the first. The counts are equal, so no tie decided a claim.

**Strength (criterion 8).** `models/tarok-c1/strength.json` is written from the `likely-before-play` match: +4.7 (4.4 to 5.0) points per deal, `"choice": "likely-before-play"`. The Settings line reads "+4,7 točke na igro proti Pravilom (4,4 do 5,0), 10.000 iger · tarok-c1, 5. 12. 2026". The date is the model's export date, as before. `MODEL.md` names the rule and the file.

**Tests run.** engine 320; bots 70 (10 new); WASM crate 39 (1 new); app 178, 2 skipped; tools 101 (3 new); `check_skeleton` 10 of 10; fmt and clippy clean. Python `not slow`: 593 of 595. Spec 008 c10, a timing test, failed twice while another program loaded the CPU and passed on a rerun. Spec 012 c14, a `machine` test that CI leaves out, fails since spec 031: its reference file names engine 0.4.0. Not changed here.

**Run it again.** From `src\bots`, in cmd:

```
cargo build --release --bin arena
target\release\arena --a net --a-choice likely-before-play --b rule-v0 --model ..\..\models\tarok-c1\model.safetensors --deals 10000 --seed 32100 --out results\s032-likely-before-play-vs-rule-v0-32100 --overwrite
cargo test --release --features arena --test claims_measure -- --ignored --nocapture
```

The other seven matches change `--a-choice`, `--b`, `--b-choice` and `--seed` as in the table.
