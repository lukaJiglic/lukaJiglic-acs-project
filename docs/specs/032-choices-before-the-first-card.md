# 032 — the agent's choices before the first card

Status: **approved** (2026-12-07, D209 to D212); in execution. Part 1 built 2026-12-08. Batch 40 answered (D217 to D220): part 1b, temperature steps in card play, is added; its criteria 23 to 32 wait for the user's approval (Batch 41). Then parts 2 and 3. Penalty: open point B (b), D210. Fine-tune config: C (a), D211. The user plays a few deals with part 1 before the run ask (D212). The training run of part 3 waits for a separate yes (D208).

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

### Part 1b: temperature steps in card play (D217 to D220; criteria 23 to 32, waiting for approval, Batch 41)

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
28. `models/tarok-c1/strength.json` keeps `model` and `date` at the top and gets `steps`: for each its T in hundredths, its name key, h with interval, points per deal with interval, seed, source file and the source's sha256. `tools/write_strength.py` writes it from one match file per step, `--match T=PATH`, also in `--check` mode. It maps `likely-everywhere` to T = 0, `likely-before-play` to T = 1 and `tempered-X` to T = X, and refuses a file whose rule does not give the step's T. Tests in `tools/tests` cover the mapping and the refusal. The readers of the file are updated: `src/app/src/engine/model.ts`, `src/app/src/game/strength.ts`, `src/app/src/views/PlayView.vue`, `src/app/tests/unit/net-level.test.ts` (it pins the line and matches `MODEL.md` against the file). `MODEL.md` lists the steps and their lines.
29. The app. The setup sheet shows the steps under the level "Agent", where the level is chosen. The default is the strongest step (D219). The choice is kept in local storage. Each step shows its own line in the form of `level.net.line`. T goes from the sheet to the session: `game.ts` `start`, the `start` message of `protocol.ts`, `host.ts`, `startWithModel` in `wasm.rs`, a field of `Session` so that every later deal of the session uses it, and `Table::try_new_with` and `replay_with` in `table.rs`, which build the net bot with `Tempered(T)` in place of the fixed `NET_RULE`. `restoreWithModel` takes T from the snapshot (reading 6).
30. The snapshot of the level "net" goes to version 3 and stores T in hundredths. Version 2 is still read, as T = 1 (reading 7). The restore check accepts version 3 for "net". A test covers each version.
31. Tests:
    - a binding test: a session at a given T plays the same moves as the bots crate's `Tempered(T)`, and a restored session keeps its T;
    - the test `s032_c04_the_level_net_uses_likely_before_play` is replaced by one for the step list; the callers of `startWithModel` (`net_level.rs`, `binding.rs`, the Node test) pass T;
    - app unit tests: the step list, the default, the kept choice, the line of each step, and that each step's name key exists in `sl.ts`;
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
