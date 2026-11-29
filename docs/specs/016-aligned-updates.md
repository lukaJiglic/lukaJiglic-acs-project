# 016 — Aligned updates: every played deal is trained on

Status: **done** (2026-11-29). Approved 2026-11-24 (D146); executed 2026-11-27 to 2026-11-29 in the `train-env` session. Criterion 19 by D158, open point C by D159.

Tool and model: Claude Code. Drafted by the main session with claude-fable-5-2; executed in the `train-env` session with claude-opus-5-5 (D152, D154).

## Goal

The trainer plays one deal per table for an update and trains on all of them. A table that has finished its deal waits (D142, B14-1 a). The engine's part, the hold flag, is criteria 50 to 52 of spec 009. This spec is the trainer's part.

## Why

Checked in the code (`src/train/tarok_train/train.py`, `collect`, `step`, `update`):

- The tables are never in step. A collection ends when 2,048 trained seat-deals have finished. Every deal that is running at that moment is dropped, because its first decisions would be one update old.
- After an update only the tables that stand at a deal's first decision are stored from the start. The others first play out their dropped deal.

Measured in spec 014: 48.1% of the played decisions are trained on. Acting is 47% of the transformer's time.

Inferred from the code, not measured: the trained deals are not a fair sample of the played deals. A deal is stored only when it starts and ends inside one collection, so short deals are stored more often than long ones. Klop and deals with a short bidding are short. Criterion 17 measures this.

## Needs

- Spec 009 merged into `main` and the binding rebuilt: `step(actions, hold)`.
- Spec 015 committed: the memory tags and a checkpoint as the opponent in the evaluation.
- Spec 018 done (D148): the first runs on flow B come before the measurement here.

## In scope

- A config key `[ppo] collection` with the values `"rolling"` (the collection as it is now) and `"aligned"`.
- The aligned collection in the trainer.
- The hold flag in the mock environment and in the wrapper `tarok_train/env.py`.
- Two run configs and a measurement of both modes, 200 updates each, both networks.

## Out of scope

- Judging the training on deal flow B. After spec 009 the engine plays the round of announcements in every deal, so the runs here are the first on flow B. They are compared with each other only. The reward size under kontra and the first look at flow B are their own spec.
- The number of tables and `seat_deals_per_update`. Both stay 512 and 2,048.
- The lower limit of the entropy controller (spec 017).
- The evaluation's own play loop. It does not collect and does not change.

## How the aligned collection works

1. At the start of a collection every table stands at a deal's first decision.
2. A collection is one or more rounds. In a round each playing table plays exactly one deal. When its deal ends it is held until the round ends.
3. A round plays only as many tables as are needed. The tables are taken in order of their number until their trained seats reach what is still missing of `seat_deals_per_update`. Without seats of a past checkpoint the first round is all 512 tables and there is no second round. With such seats a short second round fills the gap.
4. A held table gets no row in the network's batch.
5. Nothing is dropped at an update. Every table then stands at a first decision again.

## Acceptance criteria

**The config key**
1. `[ppo] collection` is `"rolling"` or `"aligned"`. A missing key or another value stops the run with an error that names the key. Every config in `src/train/configs/` has the key. The configs that exist today get `"rolling"`, so each still describes the run that was made with it.
2. With `"rolling"` the trainer does what it does today. Test: a run of three updates on the mock environment on the CPU with a fixed seed gives the same statistics, apart from the time tags, as the code before this spec. The test holds numbers that were produced before the change.

**The aligned collection**
3. At the start of every collection each table stands at a deal's first decision.
4. In a round a playing table plays exactly one deal. From the step after its deal ends to the end of the round it is held: its deal counter and its observation do not change.
5. A held table has no row in the actor's batch. Test: the rows that go through the network in an update equal the decisions played in it.
6. A round plays the lowest-numbered tables whose trained seats reach what is still missing. The trained seat-deals of an update are at least `seat_deals_per_update` and at most three more.
7. Every decision of a trained seat is trained on: `rollout/trained_share_own_seats` is 1.0 in every update. The storage drops no row at an update.
8. Every trained decision was played under the current weights: the age of every stored row is 0 (criterion 5 of spec 008).
9. Seats of a past checkpoint are drawn at the start of each deal, as today. Over 200 updates the share of deals with such a seat is within two percentage points of `past_share`.
10. The same config and seed give the same statistics twice, apart from the time tags (mock environment, CPU).
11. A run that is stopped and resumed from a checkpoint gives the same statistics as the run that was not stopped (mock environment, CPU). A checkpoint resumes in the mode of its own config.

**The hold flag on the Python side**
12. (Found by the review of spec 009, stage (d): the mock has no hold flag yet.) The mock environment takes `step(actions, hold)` with the meaning of criterion 50 of spec 009: a held table does not move, gives no reward, is not done, and its action is ignored.
13. The wrapper `tarok_train/env.py` passes the flag to the binding. `step(actions)` works as before.
14. Holding does not change what a table plays. Test on the mock and on the engine: 64 tables, once without holds and once with random holds; each table's sequence of deals and rewards is the same.

**The measurement** (GPU, the engine as merged with spec 009, seed 8, 200 updates)
15. Four runs finish: `rolling` and `aligned`, MLP and transformer. The configs are `smoke-b-<network>.toml` of spec 018 for `rolling` (changed with D148; the draft named `smoke-a`) and two new files `aligned-<network>.toml`, which differ from them in the name and the collection only. A test checks that.
16. The loop checks of spec 008 hold in all four runs: no illegal action, the rewards of a deal add up to zero (within the tolerance of D147), no logged number is not finite.
17. Reported for both modes, no threshold: decisions played and trained per update, environment steps per update, the mean and the longest number of decisions of a trained seat-deal, the contract shares of the trained deals in update 1 (the weights are the same in both modes there, so a difference is the selection of the rolling mode), the four time shares, the memory tags of spec 015.
18. Speed of the transformer: the median of the seconds per update over the updates 101 to 200 is at least 10% lower with `aligned` than with `rolling`. The MLP's figure is reported. Estimated before the measurement, not measured: 14% to 23%.
19. Strength: the update-200 checkpoint of `aligned` is not behind that of `rolling`, for each network. Measured with the evaluation of spec 015, 2,000 deals in four seatings, seed 5151: the interval of one `aligned` seat among three `rolling` seats is not wholly under zero, and the interval of one `rolling` seat among three `aligned` seats is not wholly above zero. Both are reported.
20. If criterion 18 or 19 fails, or a run stops for a reason that is not the collection: stop and report. The user decides what happens with the mode. No setting is changed to pass.

**Quality gates**
21. `pytest` in `src\train` passes on the CPU and with the GPU tests. The `train` workflow is green.
22. Check of the tests: at least eight wrong changes, put into the code one at a time, each fail a numbered test. Among them: a held table gets a network row; a held table's action is applied; a table plays two deals in a round; the second round plays every table; rows are dropped at an update; the hold flag is inverted. The list is in the Results.
23. `SOURCE_HASH` does not change. This spec changes no engine source.
24. `src/train/README.md` describes both modes. `docs/architecture.md` describes the collection as built.

## Checks

- Criteria 1 to 14: `src/train/tests/test_spec016.py`, written before the code.
- Criteria 15 to 19: the run folders, read by a script that is committed; the numbers in the Results come from files, not from the console.
- Criterion 22: the list of wrong changes with the test each one failed.
- The main session verifies the numbers from the files and orders a separate review pass over the diff.

## Files expected to change

`src/train/tarok_train/train.py`, `mock_env.py`, `env.py`, `rollout.py` (if the storage needs it), `src/train/configs/*.toml` (the new key), two new configs, `src/train/tests/test_spec016.py`, `src/train/README.md`, `docs/architecture.md`.

## Commits

1. `feat(train): the hold flag in the mock environment and the wrapper (spec 016)`
2. `feat(train): the aligned collection (spec 016)`
3. `train(configs): both collections measured on 200 updates (spec 016)`

## Open points for the user

- **A. The old collection.** (a) Keep `rolling` in the code behind the config key. Recommended: the configs of specs 008 and 014 can still be run as they were, and the two modes can be compared. (b) Remove it. Less code, but the old configs describe runs that cannot be repeated.
- **B. The speed gate of criterion 18.** (a) 10%. Recommended: under that the change does not pay for a second code path. (b) No gate, only the report.
- **C. Which mode later runs use.** Decided by the user from the Results. Proposed rule: `aligned` if criteria 18 and 19 hold.

## Answers to the open points (D146)

- A. (a) `rolling` stays in the code behind the config key.
- B. (a) The gate of criterion 18 is 10%.
- C. Not decided. The user decides from the Results.
- C, answered after the Results (D159): later runs of both networks use `aligned`.

## Results

Executed 2026-11-27 to 2026-11-29 in the `train-env` session (Opus 5.5). Code on `321838a` plus the changes of this spec, committed afterwards by the main session (`6638de1`, `7984c47`, `7b02ae9`). The user decided the two points left open: the MLP's criterion 19 by the paired rule (D158) and the mode of later runs (D159).

### What ran

- `test_spec016.py`, written from criteria 1 to 14 before the code. Before the code: 51 failed, 2 passed. The two that passed test the wrapper's hold flag (criterion 13) and holding on the engine (criterion 14), which spec 009 built. After the code: all passed.
- The code: the hold flag in the mock, the aligned collection in `train.py`, the key `[ppo] collection` in every config, two new configs, the report script `tarok_train/aligned_report.py`.
- Four GPU runs, 200 updates, seed 8, and the evaluations of criterion 19. Two transformer runs stopped with a CUDA error, and renders of another project stopped several attempts. See below.
- 15 wrong changes (criterion 22), and after the runs a loop guard with its test.

### Criterion 2: the reference numbers

The test holds the statistics of three updates on the mock (mode "tokens"), the CPU, seed 3, a past checkpoint from update 2, for both networks. They were produced on `321838a` before any code of this spec was written. The tags are compared exactly. The values are compared to a relative 1e-5 (absolute 1e-7), because another CPU may round the last bits of a float differently. On this machine they agree.

The CI runner does round differently: on `7984c47` the test failed there (MLP: `grad/actor` off by about 2.7e-4 relative at update 2; transformer: `ppo/behaviour_mismatch` 9.5e-7 against 4.8e-7 at update 3). The test is therefore marked `machine`, and CI runs `-m "not slow and not machine"`. Criterion 2 is checked on the training PC only; CI still runs `test_c02_rolling_never_holds_a_table`. The criterion does not ask for CI.

### The mock's random streams

Criteria 2 and 14 pull in different directions on the mock. The old mock draws all tables from one random stream, so the rolling numbers of criterion 2 need that stream. But with one stream, holding a table shifts what every other table is dealt, which breaks criterion 14. The mock therefore has two kinds (`table_streams`, a required constructor argument):

- One stream, as before. The trainer builds it for `rolling`, so rolling gives the numbers of the code before this spec. This mock refuses a hold and names `table_streams`.
- One stream per table (`table_streams=True`). Each draw is a hash of the seed, the table, a counter and the purpose. The counter is the table's own step count or deal number. A held table draws nothing, so holding never changes a table's play. The trainer builds it for `aligned`. Its deals are not those of the same seed under `rolling`.

The engine needs neither: its deals depend only on the seed, the table and the deal.

### The GPU runs

All runs use commit `321838a` plus the uncommitted code of this spec. From 12:12 the commit is `fc78029` and from 22:39 `eb7dc26`; they add D156 and D157 to `docs/planning/decisions.md` only, so the code is the same. The rolling runs are `smoke-b-<network>.toml` of spec 018, run again with the new key.

Seconds in this table are the process times from `runs.log`. The criterion 17 tables and the run log use `seconds` from `summary.json`, which leaves out the start-up (about 10 s).

| Run | Result |
|---|---|
| rolling MLP, `rolling-mlp-1` | 200 updates, 391 s, not disturbed. Used. |
| aligned MLP, `aligned-mlp-1` | 200 updates, 361 s, not disturbed. Used. |
| rolling transformer, `rolling-transformer-1` | Stopped at update 117 (04:03): "CUDA error: misaligned address" in the update step. Not disturbed. Kept as the record of the error (D156). |
| rolling transformer, `rolling-transformer-2` | Stopped after 418 s: a video render of another project of the user's started. Marked `DISTURBED.txt`. Not used. |
| rolling transformer, `rolling-transformer-3` | 200 updates, 2,016 s, not disturbed. Used. |
| aligned transformer, `aligned-transformer-1` and `-2` | Each stopped after about 7 minutes for a render. Marked `DISTURBED.txt`. Not used. |
| aligned transformer, `aligned-transformer-3` | Stopped in update 79 (14:52; 78 updates in `summary.json`): "CUDA error: unspecified launch failure" at the same line. Not disturbed. Not used. |
| aligned transformer, `aligned-transformer-4` to `-8` (D157, without blocking) | 2026-11-28 22:39 to 2026-11-29 02:10. Each started after two free readings. A render began after 73 s, 16 s, 461 s, 57 s and 36 s, so each was stopped and marked `DISTURBED.txt`. Not used. The driver logged one event 153 per attempt, at the moment the watcher stopped the run, and no event 13. |
| aligned transformer, `aligned-transformer-9` | 2026-11-29 05:51 to 06:17: 200 updates, 1,521 s, not disturbed, no driver event. Used. |

From attempt 9 of the aligned transformer, a start needs three free readings 5 minutes apart, not two. The renders come in bursts that begin soon after a quiet gap. The main session set this, carrying out D157 and the user's rule to watch for renders only. Attempts 9 to 20 are allowed. A crash, or a new event 13 from the driver, stops the chain.

Both errors are raised in `ppo.compute_losses`, at `batch.action[v]`. CUDA reports errors late, so that line is where the error was noticed, not where it happened. In `rolling-transformer-1` the memory tags equal those of the clean transformer run of spec 018 (peak 2,871 MiB, reserved 4,766 MiB), and updates 1 and 2 give the same loss to four decimals.

The four runs used: `rolling-mlp-1`, `aligned-mlp-1`, `rolling-transformer-3`, `aligned-transformer-9`. In each, only the run's own process held more than 300 MiB on the card, and no build or render ran. The same holds for the four evaluations (2026-11-29 06:27 to 06:44). The folders are under `src/train/runs/s016/`; the report is `python -m tarok_train.aligned_report` on the four folders.

### Criteria 16, 18 and 19

- Criterion 16 holds in all four runs: illegal actions 0, the largest deal sum 3.83e-06 (within D147), no tag that is not finite, oldest stored decision age 0.
- Criterion 18 holds. The median seconds per update over updates 101 to 200:

| network | rolling | aligned | lower with aligned |
|---|---|---|---|
| transformer | 9.78 | 7.49 | 23.4% (gate 10%; estimated before: 14% to 23%) |
| MLP | 1.87 | 1.74 | 6.8% (reported, no gate) |

- Criterion 19, update 200 against update 200, 2,000 deals in four seatings, seed 5151 (the evaluation of spec 015). Both measures of D153:

| network | one aligned seat among three rolling | one rolling seat among three aligned | half the difference, paired | half the sum, paired |
|---|---|---|---|---|
| MLP | −0.0568 (−0.0931 to −0.0205) | −0.0548 (−0.0922 to −0.0173) | −0.0010 (−0.0286 to +0.0265) | −0.0558 (−0.0803 to −0.0313) |
| transformer | +0.0982 (+0.0532 to +0.1433) | −0.2032 (−0.2401 to −0.1664) | +0.1507 (+0.1206 to +0.1809) | −0.0525 (−0.0805 to −0.0245) |

- Transformer: the first interval is not wholly under zero and the second is not wholly above zero. The old rule holds. The paired half difference puts aligned ahead.
- MLP: the first interval is wholly under zero. The paired half difference is −0.001, with an interval across zero. Under the old rule this fails. The user changed the rule after seeing this result (D158): the paired half difference decides from now on. Under it the MLP's aligned run is not behind, so criterion 19 holds.
- Both networks show the same lone-seat effect: a seat alone among three of the other mode scores less, whichever mode it plays. The half sum measures it: −0.056 for the MLP, −0.053 for the transformer, each with a paired interval wholly under zero. The half difference removes it.

### Criteria

| # | Status | Evidence |
|---|---|---|
| 1 | met | `test_c01_*` (9 tests): a missing key and three other values stop the run and name the key; every config has the key; the 15 configs that existed are `"rolling"`; a checkpoint from before the key is read as `"rolling"`. |
| 2 | met | `test_c02_*` (3 tests): the statistics of both networks against numbers from `321838a`, and rolling never holds a table. |
| 3 | met | `test_c03_*`. |
| 4 | met | `test_c04_*` (5 tests; two of them, the loop guard and the held-table check, added after the runs). |
| 5 | met | `test_c05_*` (2 tests, both networks). |
| 6 | met | `test_c06_*` (3 tests). In the runs: 2,048 to 2,051 trained seat-deals per update with aligned. |
| 7 | met | `test_c07_c08_*` (3 tests). In the runs: `trained_share_own_seats` 100%, rows dropped 0. |
| 8 | met | the same tests; age 0 in all four runs. |
| 9 | met | `test_c09_*` (2 tests): the share over 200 updates, and that the past seats are drawn when a deal starts. In the runs: 6.7% and 6.6% of the decisions by past seats. |
| 10 | met | `test_c10_*` (2 tests, both networks). |
| 11 | met | `test_c11_*` (5 tests). |
| 12 | met | `test_c12_*` (10 tests). |
| 13 | met | `test_c13_*` (3 tests). The wrapper already passed the flag (spec 009); `env.py` did not change. |
| 14 | met | `test_c14_*` (4 tests): the mock in three modes and the engine, 64 tables. |
| 15 | met | four runs of 200 updates; `test_c15_*` (both networks). Two transformer runs stopped with a CUDA error first (D156, D157). |
| 16 | met | see above. |
| 17 | reported | the tables below. |
| 18 | met | 23.4% for the transformer. |
| 19 | met by D158 | transformer: holds by both rules. MLP: fails the old rule, holds the paired rule of D158, which was decided after this result. |
| 20 | applied | the work stopped and was reported after each CUDA error and after the MLP's result. No setting was changed. |
| 21 | met | CPU suite 379 passed, 14 skipped (after the held-table check); GPU suite 14 passed, before the held-table check, which is CPU-side (see "Suites"). CI: the `train` job failed on `7984c47` (criterion 2's machine-bound numbers, see above) and passed on `7b02ae9`, with `ci` and `engine`. |
| 22 | met | 15 wrong changes, each caught; the list is below. |
| 23 | met | `SOURCE_HASH` is `fe9b13e811e50d2b` in the module and in all four evaluation files. No file under `src/engine` changed. |
| 24 | met | `src/train/README.md` describes both modes, the loop guard and the measured numbers. `docs/architecture.md` has "The collection of an update — built (spec 016)". |
| C | decided (D159) | later runs of both networks use `aligned`. |

### Wrong changes (criterion 22)

Each was put into the code alone; `tests/test_spec016.py` then ran on the CPU; the file was put back byte for byte. The first six are those the spec names.

| # | Wrong change | Caught by (failed tests) |
|---|---|---|
| 1 | a held table gets a network row | 22, among them `test_c05_the_rows_through_the_network_equal_the_decisions_played` |
| 2 | a held table's action is applied (the mock ignores the hold) | 26, among them `test_c12_a_held_mock_table_does_not_move_...` and `test_c14_holding_does_not_change_what_a_mock_table_plays` |
| 3 | a table plays two deals in a round | 8, among them `test_c04_a_playing_table_plays_one_deal_per_round_and_is_held_after_it` |
| 4 | the second round plays every table | 1: `test_c06_a_round_plays_the_lowest_numbered_tables_whose_trained_seats_reach_what_is_missing` |
| 5 | rows are dropped at an update (a round stops when enough seat-deals are in) | 1: `test_c09_over_200_updates_the_share_of_deals_with_a_past_seat_is_within_two_points_of_past_share` |
| 6 | the hold flag is inverted | Before the loop guard the tests did not end within 30 minutes: a round ran forever. With the guard (added after the runs): 23, among them `test_c04_*`, `test_c05_*` and `test_c06_*`, each with "round 1 of update 1 did not end within 512 steps". |
| 7 | the highest-numbered tables play a round, not the lowest | 5, among them `test_c06_without_past_seats_a_smaller_target_plays_the_first_tables_only` |
| 8 | a held mock table draws: its count of steps goes on | 8, among them `test_c14_holding_does_not_change_what_a_mock_table_plays` |
| 9 | a held table is marked as inside a deal | 22, among them `test_c03_at_the_start_of_every_collection_each_table_stands_at_a_first_decision` |
| 10 | any value of the collection key is taken | 3: `test_c01_another_value_of_the_collection_key_stops_the_run_and_names_the_key` |
| 11 | a checkpoint from before the key is read as aligned | 2: `test_c01_a_checkpoint_from_before_the_key_is_read_as_rolling`, `test_c11_a_checkpoint_without_the_key_resumes_as_rolling` |
| 12 | the rolling collection passes a hold of no table | 1: `test_c02_rolling_never_holds_a_table` |
| 13 | the aligned collection builds the mock of one stream | 21, among them `test_c12_the_trainer_builds_the_mock_of_table_streams_for_the_aligned_collection` |
| 14 | the past seats are not drawn when a deal starts in a step (found by the review) | 3: `test_c02_rolling_gives_the_statistics_...` (both networks), `test_c09_the_past_seats_of_a_deal_are_drawn_when_it_starts` |
| 15 | the acting cache is not freed before the update step (D155) | 2: `test_d155_the_update_step_runs_with_the_acting_cache_freed_in_both_modes` (both modes) |

### The loop guard and the held-table check (added after the runs)

- `Trainer.play_round` stops the run when a round has not ended after `ROUND_STEP_LIMIT` steps. The error names the round and the update. The limit is the number 512. It is about 4× the longest deal measured (123 decisions, spec 009) and about twice a hand count of the longest possible deal (under 250, not proven). The longest mock deal has 60 decisions. The limit is a fixed number, so it does not move with the token limit. The test `test_c04_a_round_that_cannot_end_stops_the_run_and_names_the_round` was written before the guard and failed until it was in.
- From the review of the code: the aligned step stops the run when the environment reports a held table as done. The error names the update, the round and the tables. The test `test_c04_an_environment_that_reports_a_held_table_as_done_stops_the_run` uses a stand-in environment that does so. It was written first and failed ("did not raise") before the check.
- Neither changes what a normal round computes, so the runs above stay valid. They ran without both.

### Two points of the review, kept as they are

- `make_env` and `mock_env.make` keep the default `table_streams=False`. The call with two arguments, `make(cfg_env, seed)`, stays as spec 007 has it, because the tests of spec 006 put stand-ins with two arguments in its place. The constructor `MockEnv` has no default (spec 007, criterion 24). A hold on the one-stream mock fails loudly with an error that names `table_streams`.
- The aligned step copies the observation rows of the acting tables before the network runs. The review estimates this at about 0.08 s per update (not measured here), logged as acting. So the time shares of criterion 17 are slightly unfair to aligned. The speed verdict of criterion 18 does not change: 0.08 s of 7.49 s is about 1%.

### Criterion 17: the four runs (from `aligned_report`)

| | mlp rolling | mlp aligned | transformer rolling | transformer aligned |
|---|---|---|---|---|
| folder | smoke-b-mlp | aligned-mlp | smoke-b-transformer | aligned-transformer |
| updates | 200 | 200 | 200 | 200 |
| finished | True | True | True | True |
| seconds, whole run | 380 | 354 | 2,006 | 1,510 |
| illegal actions | 0 | 0 | 0 | 0 |
| largest deal sum | 3.83e-06 | 3.83e-06 | 3.83e-06 | 3.83e-06 |
| deal sum within D147 | True | True | True | True |
| tags not finite | none | none | none | none |
| oldest decision (age) | 0 | 0 | 0 | 0 |
| decisions played per update | 68,375 | 36,673 | 69,750 | 36,401 |
| decisions trained per update | 32,968 | 33,396 | 33,484 | 33,193 |
| trained share, all seats | 48.2% | 91.0% | 48.0% | 91.1% |
| trained share, trained seats | 53.0% | 100.0% | 52.8% | 100.0% |
| trained seat-deals, least | 2,048 | 2,048 | 2,048 | 2,048 |
| trained seat-deals, most | 2,106 | 2,051 | 2,091 | 2,051 |
| environment steps per update | 133.5 | 170.2 | 136.2 | 172.5 |
| how the steps are counted | decisions played / tables | logged | decisions played / tables | logged |
| rounds per update | - | 1.90 | - | 1.90 |
| rows dropped at an update, most | - | 0 | - | 0 |
| decisions of a trained seat-deal, mean | 15.97 | 16.30 | 16.23 | 16.20 |
| decisions of a trained seat-deal, longest | 37 | 40 | 44 | 40 |
| share of decisions by past seats | 6.6% | 6.7% | 6.6% | 6.6% |
| time share environment | 1.7% | 2.0% | 0.4% | 0.5% |
| time share acting | 24.9% | 29.5% | 44.1% | 29.9% |
| time share bookkeeping | 27.8% | 15.6% | 5.5% | 3.6% |
| time share update | 44.9% | 51.5% | 49.7% | 65.7% |
| seconds per update, mean | 1.87 | 1.74 | 10.00 | 7.52 |
| seconds per update, median 101 to 200 | 1.87 | 1.74 | 9.78 | 7.49 |

Contract shares of the trained deals in update 1 (the weights are the same in both modes there):

| contract | mlp rolling | mlp aligned | transformer rolling | transformer aligned |
|---|---|---|---|---|
| dve | 0.2% | 0.2% | 0.2% | 0.2% |
| ena | 0.0% | 0.0% | 0.0% | 0.0% |
| solo_dve | 7.2% | 7.2% | 2.7% | 2.7% |
| solo_ena | 91.0% | 91.0% | 96.1% | 96.1% |
| solo_tri | 1.6% | 1.6% | 1.0% | 1.0% |
| tri | 0.0% | 0.0% | 0.0% | 0.0% |

Memory tags of spec 015, MiB, at updates 1, 100, 200 and the largest:

| tag | mlp rolling | mlp aligned | transformer rolling | transformer aligned |
|---|---|---|---|---|
| gpu/allocated_after_acting_mib | 22 / 59 / 59 / 60 | 22 / 59 / 59 / 60 | 2,122 / 2,188 / 2,189 / 2,189 | 2,122 / 2,189 / 2,188 / 2,190 |
| gpu/allocated_after_update_mib | 59 / 59 / 59 / 60 | 59 / 59 / 59 / 60 | 108 / 108 / 109 / 109 | 109 / 108 / 108 / 110 |
| gpu/peak_memory_mib | 352 / 377 / 377 / 377 | 352 / 396 / 396 / 396 | 2,700 / 2,871 / 2,871 / 2,871 | 2,659 / 2,806 / 2,806 / 2,806 |
| gpu/peak_memory_reserved_mib | 500 / 566 / 566 / 566 | 500 / 632 / 632 / 632 | 3,982 / 4,506 / 4,506 / 4,506 | 3,982 / 4,504 / 4,504 / 4,504 |
| gpu/reserved_after_acting_mib | 50 / 566 / 566 / 566 | 50 / 632 / 632 / 632 | 3,914 / 4,506 / 4,506 / 4,506 | 3,914 / 4,504 / 4,504 / 4,504 |
| gpu/reserved_after_update_mib | 500 / 566 / 566 / 566 | 500 / 632 / 632 / 632 | 3,982 / 4,506 / 4,506 / 4,506 | 3,982 / 4,504 / 4,504 / 4,504 |

### Suites (criterion 21)

All CPU runs with `CUDA_VISIBLE_DEVICES=-1` and `TAROK_REQUIRE_ENV=1`, from `src\train`.

| When | Command | Result |
|---|---|---|
| before the code | `pytest tests/test_spec016.py` | 51 failed, 2 passed (criteria 13 and 14 on the engine, built by spec 009) |
| after the code | `pytest tests/test_spec016.py` | 53 passed |
| before the runs | `pytest` | 377 passed, 14 skipped (1:08:32) |
| after the loop guard | `pytest tests/test_spec016.py` | 57 passed (1:36) |
| after the loop guard | `pytest` | 378 passed, 14 skipped (44:08) |
| after the loop guard, free card | `pytest -m gpu` (card visible) | 14 passed (2:09); three free readings before, no render during it |
| after the held-table check | `pytest tests/test_spec016.py` | 58 passed (1:34) |
| after the held-table check | `pytest` | 379 passed, 14 skipped (44:14) |

An earlier full run failed once: `test_spec007.py` criterion 24 (no defaults in constructors) found `MockEnv(table_streams=False)`. The argument is now required; `mock_env.make` keeps the two-argument call of spec 007.

### Files

- `src/train/tarok_train/train.py`: the key, the aligned collection (`Trainer.step` with the active tables, `collect`, `play_round`), the loop guard, the new tags, D155's release in both modes.
- `src/train/tarok_train/mock_env.py`: `step(actions, hold)`, table streams.
- `src/train/tarok_train/aligned_report.py` (new): criteria 15 to 19 from the run folders.
- `src/train/configs/*.toml`: `collection = "rolling"` in the 15 configs that existed; `aligned-mlp.toml` and `aligned-transformer.toml` (new).
- `src/train/tests/test_spec016.py` (new, 58 tests).
- `src/train/README.md`, `docs/architecture.md`.
- `env.py` and `rollout.py` did not need a change.

### Run log draft for `docs/progress.md` (D79)

- 2026-11-28 03:21 to 03:28, `smoke-b-mlp.toml` (rolling), seed 8: 200 updates in 380 s. Not disturbed. Folder `s016/rolling-mlp-1/smoke-b-mlp`.
- 2026-11-28 03:33 to 03:39, `aligned-mlp.toml`: 200 updates in 354 s. Not disturbed. Folder `s016/aligned-mlp-1/aligned-mlp`.
- 2026-11-28 03:44, `smoke-b-transformer.toml`: stopped at update 117, CUDA error "misaligned address". Kept as the record (D156).
- 2026-11-28 12:29 to 13:02, `smoke-b-transformer.toml` again (third attempt; the second was stopped for a render): 200 updates in 2,006 s. Not disturbed. Folder `s016/rolling-transformer-3/smoke-b-transformer`.
- 2026-11-28 14:42, `aligned-transformer.toml`: stopped in update 79, CUDA error "unspecified launch failure". 17:19 to 17:53, the same with `CUDA_LAUNCH_BLOCKING=1`: 200 updates, clean; speed not used.
- 2026-11-29 05:51 to 06:17, `aligned-transformer.toml` (attempt 9; 4 to 8 were stopped for renders): 200 updates in 1,510 s. Not disturbed. Folder `s016/aligned-transformer-9/aligned-transformer`.
- 2026-11-29 06:27 to 06:44, the four evaluations of criterion 19, 2,000 deals, seed 5151.

### The driver's event log

Checked in the Windows System log, event source `nvlddmkm` (the NVIDIA display driver), from 2026-11-20:

- At both crash times (2026-11-28 04:03:55 and 14:52:37) the driver logged event 13, "Graphics SM Warp Exception on (GPC 0, TPC 0, SM 1): Misaligned Address", with the register value `0x5047a8=0x4c1eb72`. At 04:03:55 a second event 13 reads "Multiple Warp Errors" on the same SM.
- The same exception, on the same SM and with the same register value, was logged on 2026-11-24 at 09:26:55 and 14:34:26. No run of this project was on the card then. Spec 015's first run started at 09:32, and its GPU tests ended at 14:20 (spec 015 Results). So another program on the card hit the same fault.
- At 12:19:04 the driver logged only event 153, with no event 13. That is the moment the watcher stopped `rolling-transformer-2` for a render.

Inferred, not proven: a fault of that one SM or of the driver, not of this spec's code. The two MLP runs, `rolling-transformer-3`, and `aligned-transformer-9` went through 200 updates on the same code, and the driver logged no event during the last of them.

### The diagnostic run (D156)

`aligned-transformer.toml` with `CUDA_LAUNCH_BLOCKING=1`, folder `aligned-transformer-diag`, with the same guards. The card's temperature, SM clock and memory clock were logged each minute. Its speed is not used.

- 2026-11-28 17:19 to 17:53: 200 updates in 2,036 s by the process time (2,022 s in `summary.json`), exit code 0. No CUDA error. The driver logged no event from the start to the end.
- Not disturbed: only the run's own process held more than 300 MiB, and no build or render ran.
- Clocks, 33 readings under load (a 34th, at idle before the start, is left out): temperature at most 69.4 °C; SM clock 2,055 to 2,085 MHz under load; memory clock 7,551 MHz throughout; power at most 156 W; no throttle reason at any reading.
- The loop checks: illegal actions 0, age of the oldest stored decision 0, 100% of the decisions of the current network's seats trained on.

A clean run proves nothing for a fault that comes now and then. It does show that the aligned transformer can run 200 updates on this code. The card was not hot and was not throttled. The run did not find the kernel, because the fault did not come.

### Follow-ups

- The card: a fault on one SM, or in the driver, stops a run now and then (see "The driver's event log"). Each CUDA error costs a rerun. A driver update or a stress test of the card is the user's call.
- `docs/architecture.md`: the Training section is still marked "planned", although specs 007 to 018 built most of it. A separate docs change.
