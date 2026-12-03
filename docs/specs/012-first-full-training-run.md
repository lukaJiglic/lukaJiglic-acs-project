# 012 — First full training run

Status: **done** (2026-12-03). Criteria 1 to 35 met; G4 met by both transformers at update 6,000; transformer 12 at 6,000 goes to spec 020 (criterion 35, D184 A). Approved 2026-12-01 (D179): criteria 1 to 30 and the five readings; open points A to F all (a); with E (a), criterion 29 does not apply. Stage (h), criteria 31 to 35, by D184.

Build-plan row 012. Tool and model: Claude Code, `claude-opus-5-5` (D152, D154). Executed in the main session: the GPU runs need it, and the binding is shared with every later Python step.

## Goal

The first full training run on the Default preset (D107), measured against the bots of spec 011.

- Python gets the bots of spec 011 through the binding (D174, open point B of spec 011).
- `evaluate.py` plays the eight seatings of D25 and decides by half the paired difference h (D158).
- Both networks train on flow C (engine 0.4.0) with the aligned collection (D159), long enough to show whether they still improve.
- Every 500th checkpoint is measured against `rule-v0`. The last checkpoints are measured against `rule-v0`, `random` and `silent-random`, and the transformer against the MLP (D153, D158).
- The spread between two networks is measured, so the deal counts of D25 can be set from data (D174, open point F of spec 011).

Done when (build plan, section 1): a run of at least 10^7 steps completes, checkpoints are saved, the monitors are logged, and the checkpoint is measured against the random bot and the rule bot on seeded duplicate deals. Results and failures go to `docs/progress.md`. A step is one decision of one seat, as G3 and C13 count them.

## Why

- G4 asks for a transformer that beats the rule bot. Nothing has measured a network against the rule bot yet.
- The training check of spec 010 (200 updates) ended with both networks on dve in 86% to 95% of the deals. Whether the bidding opens up again with longer training is not known.
- Spec 015 showed both networks still improving at update 2,000 on flow A, and the transformer ahead of the MLP. D153 asked to look at that again at this run, with two seeds per network on flow B if time allows. Flow C has replaced flow B since engine 0.4.0, so the seeds run on flow C.
- The app's Play against a network needs released weights (D79). This run picks the checkpoint; open point E says when and in which format it goes into `models/`.

## Needs

- Specs 010 and 011 committed (engine 0.4.0, crate `tarok-bots`). Both are done.
- The GPU free for the runs: three free readings before each start (standing rule). The runs take about 12 hours with open point B (a) at its recommendation; see "Time".
- No change under `src/engine`, `src/bots` or `src/train/tarok_env` from the start of stage (d) until the last evaluation of stage (f) (reading 5). Spec 019, built while this spec trains (D173), must not touch those folders in that time; its "Not touched" list gets `src/bots` when its criteria are aligned. Spec 020 changes `src/engine/src`, so it starts after stage (f), also when the second seeds run.

## In scope

1. **Stage (a): the bots in the binding.** `tarok_env` depends on `tarok-bots` without its default feature (no thread pool of its own). A class `tarok_env.Bots` holds one bot per seat of each table and returns their actions for a `VecEnv`.
2. **Stage (b): eight seatings in `evaluate.py`.** A new option `--seatings 8`. The checkpoint is A; the opponent B is `random`, `silent-random`, `rule-v0` or a checkpoint. The default `--seatings 4` and its files stay as they are, so the commands of earlier specs give their files again.
3. **Stage (c): monitors.** The share of deals the declarer's side wins, per contract, and the share of bids that pass. A report script that writes the monitor table of a run.
4. **Stage (d): a short check** on the rebuilt module: 20 updates per network and a small evaluation.
5. **Stage (e): the runs.** Two configs (four with open point B (a)), the runs, the run log.
6. **Stage (f): the evaluations** of criteria 21 to 26.
7. **Stage (g): the release** as open point E decides.

## Out of scope

- A change of the rules, the encoding, the reward, the network sizes or the PPO settings. The runs use the settings of the flow C check (`check-c-*.toml`) key by key, except the run's name, seed, length, checkpoint interval and time limit.
- The rule bot as a training opponent (open point C).
- A rule bot v1, or tuning `rule-v0` on these results.
- The f16 weight format and the Rust forward pass (spec 020, D177).
- New deal counts for D25. This spec measures the spread; the counts go to the user.
- Any change under `src/engine`.

## Time (estimates, not measured)

From the flow C check (spec 010, criterion 61): 10.5 s per update for the transformer and 1.8 s for the MLP, 200 updates each. Spec 014 ran 6.9 hours against an estimate of 5.2, so the long runs may be slower.

| Step | Estimate |
|---|---|
| Stages (a) to (c): code and tests | one session, no GPU |
| Stage (d): 20 updates per network, two small evaluations | about 15 minutes |
| Transformer, 3,000 updates | 9 to 12 hours |
| MLP, 3,000 updates | about 1.5 hours |
| Evaluations of criteria 21 to 25, first pair | 1 to 3 hours; stage (d) times it |
| Second seeds (open point B (a)) | another 11 to 14 hours |

A run of 3,000 updates is about 100 million decisions, ten times the 10^7 of the build plan. Disk: a transformer checkpoint is about 230 MB, so 30 checkpoints take about 7 GB per run. The disk had 941 GB free on 2026-12-01.

## Acceptance criteria

### Stage (a): the bots in the binding

1. `src/train/tarok_env/Cargo.toml` depends on `tarok-bots` by path with `default-features = false`. `cargo tree -e features` in `src\train\tarok_env` shows `tarok-bots` without its feature `arena`.
2. The binding's source fingerprint counts `src/bots` too, the same way it counts the engine: its `Cargo.toml` and every `.rs` file under `src`. A change of a file under `src/bots/src` changes `tarok_env.SOURCE_HASH`. The list changes in both places that hold it, `src/train/tarok_env/build.rs` and `SOURCE_CRATES` in `src/train/tarok_train/env.py`. Spec 011's test c02 is changed to expect the three crates. `src/bots/README.md`, the comment in `src/bots/Cargo.toml` and `docs/architecture.md` say so.
3. `tarok_env.Bots(kind, tables, seed, letter)`: `kind` is `random`, `silent-random` or `rule-v0`; `letter` is `A` or `B`; `seed` is the engine seed of the environment's chunk. The random bots of table t and seat s draw from the key (seed, t, s, letter) of spec 011. In a chunk with the arena's seed, table t plays the arena's deal t, so the bots draw what the arena's bots draw. Another kind or letter raises `ValueError` and names the valid ones.
4. `Bots.act(env, tables)` returns, for each listed table, the action slot its bot chooses for the seat to act. The bot gets the `BotView` the arena gives: the public view, the acting seat's private view and the legal set. A table index out of range or listed twice raises `ValueError`. (A table always has a seat to act: it starts its next deal when one ends.)
5. Over 2,000 deals with each kind in all four seats, played through `VecEnv`, no action is illegal and every deal ends.
6. **Same as the arena.** A Python run of the eight seatings with bots in both letters plays the arena's deals when one chunk holds all deals. `rule-v0` against `random`, seed 1101, 1,000 deals, and `rule-v0` against `silent-random`, seed 1102, 1,000 deals: every deal's a_d and b_d equal the committed deals files in `src/bots/results/` within 1e-12, and so do a, b, h and s of the summary files.

### Stage (b): eight seatings in `evaluate.py`

7. `--seatings 8` plays each deal in the eight seatings of D25, with the letters of the arena: seatings 0 to 3 put A alone in seat 0 to 3, seatings 4 to 7 put B alone in seat 0 to 3. a_d is A's mean reward alone, b_d is B's. h_d = (a_d − b_d) / 2 decides (D158); s_d = (a_d + b_d) / 2 is reported. Intervals: mean ± 1.96 standard errors, standard deviation with n − 1.
8. Rewards are the engine's reward of each seat (32-bit, as training gets it), widened to 64 bits; means and intervals are computed in 64 bits. That is what the arena does.
9. The file is `match-NNNNNN-vs-<opponent>-s<seed>-d<deals>.json` next to the checkpoint (N: A's updates), so the evaluations of criteria 21 and 22 of the same checkpoint get two files. It holds a, b, h and s with their intervals, the old rule's two intervals (D158 keeps them reported), the standard deviation of h_d, the deals needed for a half-width of 0.05 and of 0.1 of h, the per-deal a_d and b_d, the seed, the deals, the engine version and `SOURCE_HASH`, and A's and B's names. An existing file is replaced only with `--overwrite`.
10. B may be `random`, `silent-random` or `rule-v0` (from `tarok_env.Bots`, letter B) or a checkpoint. A network samples from its policy with one generator per letter, seeded from `--seed` (A) and `--seed` + 1 (B), as spec 015.
11. The same command twice gives the same file on the same device.
12. `rule-v0` against `rule-v0` gives h_d = 0 in every deal (a test of the letters; the rule bot draws no random numbers).
13. A chunk of deals must not use the training seed of A or of B (as today). `--records N` exports N deals of the first chunk, seating 0, and replays them to the same entries.
14. `--seatings 4` (the default) is unchanged: a small evaluation of a fixed checkpoint gives the same file as the code before this spec, every field but `engine_sources` (the fingerprint moves with criterion 2). The test stores that file before the change. It is a "machine" test, run locally: the CI runner rounds floats otherwise.
15. The behaviour of each letter is in the file: contracts as declarer with share and win rate, announcements per game and kontras per game, as the arena's summary has them for bots.

### Stage (c): monitors

16. The trainer logs `deals/declarer_wins_<contract>`: the share of deals the declarer's side wins, per contract, when that contract occurs in the update. Klop has no declarer and is left out, as in `deals/declarer_wins`. It also logs `bids/pass_share`: the share of bidding decisions with a choice that pass. Tests on hand-built seat-deals.
17. `python -m tarok_train.full_report <run folder>` writes the monitor table of criterion 20 from the run's logs, at updates 1, 500, 1,000 and so on to the last. A resumed run has several log parts; the report joins them. Test on a short mock run with one resume.

### Stage (d): the short check

18. On the rebuilt module: 20 updates of each network with the configs of stage (e) and `--updates 20`, then `--seatings 8` of each update-20 checkpoint against `rule-v0`, 200 deals. Passes when nothing stops with an error and no action is illegal. The folders are deleted after the check is logged; they are not results.

### Stage (e): the runs

19. Configs `full-c-mlp.toml` and `full-c-transformer.toml` (with open point B (a) also `full-c-mlp-s2.toml` and `full-c-transformer-s2.toml`). Each is its `check-c-*.toml` key by key except: `name`, `seed` (12; the second seeds 13), `updates` (3,000, open point A), `checkpoint_every` (100) and `time_limit_minutes` (720). A test compares the keys.
20. Each run reaches its updates. A run that stops (time limit, out of memory, a CUDA fault, the PC) goes on from its last checkpoint with `--resume`; the run log names every stop and its cause. Every run has zero illegal actions. The run log in `docs/progress.md` (D79) holds the steps, the hours and the SHA-256 of the last checkpoint of each run, and, at updates 1, 500, 1,000 and so on: entropy per phase and the controller's weight per phase; the share of each contract and of klop; the share of bids that pass; the declarer's wins overall and per contract; announcements and kontra per deal; radelci given and held per deal; partner accuracy next to the uniform guess; the critic's explained variance; decisions per second (next to G3); GPU memory peaks.

### Stage (f): the evaluations

21. Every 500th checkpoint of each run against `rule-v0`: 2,000 deals in eight seatings, seed 12000, the same deals for all. h and its interval per checkpoint, as a table and a line per run.
22. The last checkpoint of each run: against `rule-v0`, 10,000 deals, seed 12100 (the release count of D25); against `random`, 2,000 deals, seed 12200; against `silent-random`, 2,000 deals, seed 12300. 100 records against `rule-v0` replay to the same entries.
23. G4 is reported for the last transformer checkpoint: h against `rule-v0` with its interval (the rule since D158), and G4's own wording next to it (a, the mean reward of one transformer seat among three rule bots, with its interval). Whether it beats the rule bot is a result, not a pass condition (open point F).
24. The last transformer checkpoint against the last MLP checkpoint, 10,000 deals, seed 12400. D158 decides which is ahead. With the second seeds: each of the other three transformer–MLP pairs at 2,000 deals, seed 12500, and each network's seed 12 against its seed 13 at 2,000 deals, seed 12600.
25. The spread between two networks: the standard deviation of h_d in criterion 24 and the deals needed for a half-width of 0.05 and 0.1. In `docs/progress.md`, next to the bot spreads of spec 011. New counts for D25 go to the user.
26. Every evaluation file names a checkpoint whose engine version and `SOURCE_HASH` equal the module's.

### Stage (g): the release (open point E)

27. The run log names the checkpoint chosen for release, with its SHA-256 and its numbers of criteria 21 to 24. It is the last transformer checkpoint; if the MLP is ahead under D158, the choice goes back to the user. The file is kept when other checkpoints are cleaned up.
28. With E (a): nothing goes into `models/` in this spec. The first release is spec 020's export of the checkpoint of criterion 27, in spec 020's format (`model.safetensors` in f16 and `MODEL.md`, D177).
29. With E (b): `models/tarok-c1/actor.pt` holds the actor's state dict, float32, no optimizer, no critic, no pool, and loads with `torch.load(..., weights_only=True)`. `MODEL.md` beside it names the run, the config, the commit, the engine version, `SOURCE_HASH`, the encoding version, the parameter count, the file's size and SHA-256, the numbers of criteria 21 to 24, and how to load it (cmd). A test loads it into the config's network and gets the full checkpoint's policy logits on 64 engine observations, to 1e-6. Spec 020's criterion 40 must then accept this folder.

### All stages

30. `cargo test` in `src\bots` and in `src\train\tarok_env` where it has tests, `pytest` in `src\train`, `python tools\check_skeleton.py`, `python tools\check_report.py --skeleton` and CI pass at each commit. Tests are written from these criteria before the code (D73).

## Checks

- Criteria 1 to 17, 19 and 29: tests, written before the code.
- Criterion 6 reads the committed files of spec 011; nothing is regenerated.
- Criteria 18, 20 to 27: the run folders and evaluation files. The numbers in the Results come from those files, read by a committed script, not from the console. The main session reads them again before it writes the Results.
- A separate review pass over each code commit's diff (D72).

## Files expected to change

`src/train/tarok_env/` (`Cargo.toml`, `Cargo.lock`, `build.rs`, `src/lib.rs`), `src/bots/tests/crate_and_view.rs` (c02), `src/bots/README.md`, the comment in `src/bots/Cargo.toml`, `src/train/tarok_train/env.py` (`SOURCE_CRATES`), `evaluate.py`, `ppo.py` (the monitor), `full_report.py` (new), `src/train/configs/full-c-*.toml` (new), `src/train/tests/test_spec012.py` (new) and its stored reference file, `src/train/README.md`, `models/tarok-c1/` (new, with E (b) only), `.github/workflows/train.yml` if the build needs the bots path, `docs/architecture.md`, `docs/progress.md`, this spec.

## Commits

1. `test(train): tests for the bots in the binding and the eight seatings (spec 012)`
2. `feat(train): the bots in the binding (spec 012)`
3. `feat(train): eight seatings in the evaluation, the declarer monitor, the report (spec 012)`
4. `train(full-c): the configs and the run log of the first pair (spec 012)`
5. `docs(progress): the evaluations of the first pair (spec 012)`
6. With B (a): `train(full-c): the second seeds (spec 012)`
7. With E (b) only: `model(tarok-c1): the first released weights (spec 012)`

## Open points for the user (Batch 26)

| # | Question | Options | Rec. | Reason |
|---|---|---|---|---|
| A | Length of each run | (a) 3,000 updates; (b) 2,000; (c) 5,000 | (a) | Spec 015 saw both networks still improving at 2,000. 3,000 fits a night and a morning for the transformer. A longer run can go on later with `--resume` and a higher `--updates`, so nothing is lost. |
| B | Second seeds (D153: two seeds per network if time allows) | (a) after the first pair, a second seed of each network at the same length; (b) a second seed of the MLP only; (c) none in this spec | (a) | D153 asked for two. One transformer seed cannot show the spread between runs. The GPU is otherwise idle while spec 019 is built. You can stop the second pair at any point. |
| C | Opponents in training | (a) as D14: self-play, 20% past checkpoints; (b) also `rule-v0` in 10% of the seats | (a) | One change at a time. Kept out of training, the rule bot stays a clean measure. |
| D | Evaluation plan | (a) as criteria 21 to 25; (b) the last checkpoints only | (a) | The curve against the rule bot shows whether a longer run is worth it. It adds twelve evaluations of 2,000 deals; stage (d) measures what that costs. |
| E | Release | (a) name and keep the checkpoint now; the first release is spec 020's export in its format (safetensors f16, D177); (b) release now as `models/tarok-c1/actor.pt` (f32, about 15 MB), and spec 020 adds the f16 file later; (c) both networks now, as (b) | (a) | One release, in the format the app reads, with no 15 MB file in git that is replaced soon after. The cost: until spec 020, the weights exist only on this PC's disk. |
| F | If the transformer does not beat `rule-v0` | (a) the spec is done anyway; the result is reported and a next step is proposed as a batch; (b) the run goes on with `--resume` to 6,000 updates and is measured again | (a) | The run is the deliverable of this spec. Why it falls short decides the right next step, and that is your call. |

Readings in the criteria, accepted with them:

1. The binding's fingerprint counts `src/bots` from now on (criterion 2). Spec 011 kept the bots out so a bot change never made the module stale. Once the binding compiles the bots in, a bot change must make it stale.
2. `--seatings 4` stays the default, and its random opponents stay the NumPy ones (criterion 14). The files of earlier specs can still be repeated.
3. With `--seatings 8`, `random` and `silent-random` are the Rust bots of spec 011 (criterion 10). That is what makes criterion 6 possible.
4. The flow C check's settings are kept key by key (criterion 19), including the learning rate with no schedule. A change there is a later trial, not part of this run.
5. D173 puts spec 020 "between GPU runs". Here that means after the last evaluation of this spec, not between its first pair and its second seeds. Spec 020 changes the engine's sources, and every evaluation must name the module's fingerprint (criterion 26).

## Results

### Stages (a) to (c) and the configs (2026-12-01)

Built in the main session with Claude Code, model claude-opus-5-5. Tests were written first from the criteria (`src/train/tests/test_spec012.py`, D73); 27 of the first 28 failed before the code, and the 28th was the stored reference of criterion 14, made with the code before the change.

| # | Met | How |
|---|---|---|
| 1 | yes | `tarok-bots` by path with `default-features = false`; `cargo tree -e features` shows no feature `arena` or `default` of it. |
| 2 | yes | `build.rs` and `env.py` `SOURCE_CRATES` count `bots` (`Cargo.toml` and `src`). A changed file under `src/bots/src` changes the hash (a copy of the tree in a temp folder). Spec 011's c02 now expects three crates. The module's `SOURCE_HASH` is `0b92f566a760ceef`. |
| 3, 4 | yes | `tarok_env.Bots(kind, tables, seed, letter)` and `act(env, tables)`. An enum per seat, not a boxed trait object. Unknown kind or letter, a table out of range, a table listed twice and a `Bots` of another size raise `ValueError`. Read through `EngineEnv.bot_actions`, under the environment's lock. |
| 5 | yes | 2,000 deals per kind in all four seats: all end, 0 illegal actions. |
| 6, 8 | yes | `evaluate.match` with `rule-v0` against `random` (seed 1101) and against `silent-random` (seed 1102), 1,000 deals in one chunk: every seating's entries, rewards, contract and declarer equal the arena's deals files exactly; a, b, h and s within 1e-12; the behaviour too. Sums run in order, as Rust's. A second test checks that two chunks give what two one-chunk matches with seeds S and S + 1 give (the keys after chunk 0). |
| 7, 12 | yes | `letters(seating)` as the arena. a_d and b_d from the lone seats. `rule-v0` against itself gives h_d = 0 in every deal. A spy checks that an agent is asked only for open tables and its letter's seats. A small transformer plays the eight seatings under the hold flag. |
| 9 | yes | `match-NNNNNN-vs-<opponent>-s<seed>-d<deals>.json`: a, b, h, s with intervals; the old rule's two intervals; h's sd; the deals for a half-width of 0.05 and 0.1; a_d and b_d; seed, deals; engine version; `SOURCE_HASH` of the module and of each checkpoint (criterion 26); A's and B's names. Strict JSON: no NaN. Not replaced without `--overwrite`. |
| 10, 11 | yes | B is a bot or a checkpoint. A's generator is seeded with `--seed`, B's with `--seed` + 1 (a test records the seeds). The same command gives the same file. |
| 13 | yes | A's and B's training seeds are refused; `--records` replays to the same entries. |
| 14 | yes | `--seatings 4` gives the stored file of the code before, but for `engine_sources`. Marked "machine". The 4-seating path changed only by a refusal of `rule-v0` and a help text. |
| 15 | yes | Contracts as declarer with games, share and win rate; announcements and kontras per game; the klop rate. Equal to the arena's summaries. The arena's `decisions_by_line` is not there: `Bots.act` returns the slot only. |
| 16 | yes | `deals/declarer_wins_<contract>` (not klop) and `bids/pass_share`, both in `deal_stats`, so the mock's tags stay as they were (spec 016's machine test c02 compares them). The test reads deals whose first stored seat is an opponent, so the side's sign is checked. |
| 17 | yes | `python -m tarok_train.full_report <run folder>`. The log parts are read one by one; a later part replaces the values from its first update on, for every tag. Tests: a mock run resumed once, and two hand-written log parts that overlap. |
| 19 | yes | `full-c-mlp.toml`, `full-c-transformer.toml`, `full-c-mlp-s2.toml`, `full-c-transformer-s2.toml`: the check configs but for five keys of `[run]`. Spec 016's config test now counts `full-c-*` as aligned (D159). |

**The review pass** (a separate Opus agent over the diff) found no mismatch with the arena. Of its 15 items, 12 are fixed: a lost backslash in `src/bots/README.md`; three stale or wrong sentences in the READMEs and `docs/architecture.md` (the statistics agreed only within 1e-14, so sums now run in order; the command line always takes a checkpoint as A); the missing "machine" mark on c14; the checkpoints' fingerprints missing from the file; a declarer test that could not see a wrong sign; no test of the keys after chunk 0, of the agents' rows, of a transformer under hold, of B's seed or of B's training seed; NaN in the JSON; the report's join of overlapping log parts. Two are noted, not changed: c12 cannot see a letters bug (c07 does), and the file has no decisions by line. The last item confirmed the fields of criterion 9.

### Stage (d): the short check (criterion 18; 2026-12-01)

Commit `07556ab`, module `0b92f566a760ceef`. Three free GPU readings a minute apart (0%, 456 to 462 MiB) before the start, 14:34 to 14:36. Each network ran 20 updates with its `full-c` config and `--updates 20`, then `--seatings 8` of its update-20 checkpoint against `rule-v0`, 200 deals, seed 12900, 10 records.

| | MLP | Transformer |
|---|---|---|
| 20 updates | 27.0 s, 512,285 decisions, 0 illegal | 144.8 s, 567,133 decisions, 0 illegal |
| Peak memory (tensors / reserved) | 359 / 598 MiB | 2,735 / 4,228 MiB |
| h against `rule-v0` (update 20) | −0.61 (−0.76 to −0.46) | −1.54 (−1.99 to −1.09) |
| The evaluation, 200 deals in eight seatings | 1.1 s | 4.1 s |
| Records replayed equal | 10 of 10 | 10 of 10 |

**Passes.** Nothing stopped with an error; no action was illegal. After 20 updates both networks are behind the rule bot, as expected. The evaluations are much faster than the spec's estimate: 10,000 deals in eight seatings should take about one minute for the MLP and four for the transformer, so all evaluations of the first pair take well under an hour. The two folders were deleted after this was written, as the criterion says.

### Stages (e) and (f): the first pair (criteria 20 to 26; 2026-12-01)

A detached script ran the chain (`src/train/runs/s012/chain.sh`, untracked; its log `chain.log` and a GPU sample per minute `gpu-samples.log`). Each run waited for three free GPU readings a minute apart. Commit `6748bb8`, module `0b92f566a760ceef`. No run stopped; no resume was needed.

**The run log (criterion 20).** From `python -m tarok_train.full_report <run folder>`.

| | MLP, seed 12 | Transformer, seed 12 |
|---|---|---|
| Folder | `full-c-mlp-20261201-144306` | `full-c-transformer-20261201-160545` |
| Wall time | 14:43 to 16:02 | 16:05 to 22:09 |
| Updates; steps (decisions played) | 3,000; 107,517,411 | 3,000; 107,410,293 |
| Hours of logged updates; decisions per second | 1.33; 22,530 | 6.07; 4,919 |
| Illegal actions | 0 | 0 |
| Peak memory (tensors / reserved) | 359 / 598 MiB | 2,686 / 4,490 MiB |
| SHA-256 of `checkpoint-003000.pt` | `e4e896b0…a682cbbcb8` | `228704277b…0e019d1016` |

The full hashes are in the progress entry. The transformer's speed is under G3's old 10,000 decisions per second, as in spec 008 (C13 is still open). The whole card read at most 5,525 MiB during the transformer run.

Monitors at updates 500, 1,500 and 3,000 (MLP / transformer):

| Monitor | 500 | 1,500 | 3,000 |
|---|---|---|---|
| dve | 0.85 / 0.87 | 0.53 / 0.01 | 0.52 / 0.01 |
| ena | 0.15 / 0.10 | 0.21 / 0.65 | 0.22 / 0.44 |
| solo tri | 0 / 0 | 0.23 / 0.34 | 0.25 / 0.55 |
| klop | 0.002 / 0 | 0 / 0 | 0.002 / 0 |
| bids that pass | 0.67 / 0.69 | 0.64 / 0.60 | 0.65 / 0.59 |
| declarer's side wins | 0.70 / 0.71 | 0.66 / 0.69 | 0.68 / 0.68 |
| trula announced | 0.09 / 0.17 | 0.16 / 0.23 | 0.17 / 0.14 |
| kontra on a bonus | 0.04 / 0.05 | 0.12 / 0.11 | 0.15 / 0.07 |
| radelci given per deal | 0.014 / 0.021 | 0.007 / 0.021 | 0.028 / 0.014 |
| partner accuracy (uniform guess) | 0.88 (0.85) / 0.88 (0.81) | 0.89 (0.85) / 0.92 (0.83) | 0.88 (0.82) / 0.92 (0.82) |
| critic's explained variance | 0.33 / 0.21 | 0.30 / 0.57 | 0.45 / 0.58 |
| entropy of play | 0.46 / 0.69 | 0.60 / 0.61 | 0.52 / 0.59 |

Both networks leave the high contracts and klop within the first updates, as in the check of spec 010. Then the bidding opens up again: the transformer moves from dve to ena and solo tri by update 1,500; the MLP follows more slowly. Berač, solo brez and valat are almost never played after the first updates (solo brez 0.2% of the MLP's deals at update 1,500).

**The evaluations (criteria 21 to 24).** Eight seatings; h decides (D158).

h of every 500th checkpoint against `rule-v0`, 2,000 deals, seed 12000:

| Update | 500 | 1,000 | 1,500 | 2,000 | 2,500 | 3,000 |
|---|---|---|---|---|---|---|
| MLP | −0.089 | −0.089 | −0.085 | −0.032 | −0.026 | −0.018 |
| Transformer | −0.120 | −0.087 | −0.048 | −0.058 | +0.012 | +0.007 |

The last checkpoints:

| A against B | Deals, seed | h (95% interval) | a | b |
|---|---|---|---|---|
| MLP, `rule-v0` | 10,000, 12100 | −0.024 (−0.029 to −0.019), behind | −0.038 (−0.044 to −0.033) | |
| Transformer, `rule-v0` | 10,000, 12100 | +0.004 (−0.002 to +0.010), no difference shown | −0.033 (−0.041 to −0.025) | |
| MLP, `random` | 2,000, 12200 | +16.59 (+16.13 to +17.05), ahead | | |
| Transformer, `random` | 2,000, 12200 | +22.66 (+22.09 to +23.23), ahead | | |
| MLP, `silent-random` | 2,000, 12300 | +5.81 (+5.71 to +5.91), ahead | | |
| Transformer, `silent-random` | 2,000, 12300 | +5.97 (+5.86 to +6.07), ahead | | |
| Transformer, MLP | 10,000, 12400 | +0.011 (+0.004 to +0.019), ahead | −0.014 (−0.024 to −0.003) | −0.036 (−0.044 to −0.027) |

- **G4 (criterion 23): not met.** Under D158 the transformer and the rule bot show no difference: h +0.004 (−0.002 to +0.010). In G4's own wording, one transformer seat among three rule bots, it is behind: a −0.033 (−0.041 to −0.025). Under D179 F (a) the spec is done anyway; the next step goes to the user as a batch.
- **Both networks rose to the end.** h against the rule bot rose by about 0.07 (MLP) and 0.13 (transformer) from update 500, and both are higher at 3,000 than at 2,000. The transformer peaked at 2,500 (+0.012); from 2,500 to 3,000 neither change is outside its interval (see "What the four runs show").
- **The transformer is ahead of the MLP** (criterion 24), as spec 015 found on flow A.
- 100 records of each last checkpoint against `rule-v0` replay to the same entries (criterion 22).
- All 19 evaluation files name the module's fingerprint `0b92f566a760ceef`, and so do their checkpoints (criterion 26).

**The spread between two networks (criterion 25).** In the transformer–MLP pair the sd of h per deal is 0.387. A half-width of 0.05 needs 230 deals and 0.1 needs 58. Against a bot the spread is larger: sd of h 0.25 (MLP) and 0.30 (transformer) against `rule-v0` at update 3,000, 2.4 against `silent-random`, 10 to 13 against `random`. New counts go to the user (Batch 28, D).

### The second seeds (D179 B; 2026-12-01 to 02)

Configs `full-c-mlp-s2.toml` and `full-c-transformer-s2.toml`, seed 13, the same chain, no stop. Their `run-info.json` names commit `816cd65`; the training code there is that of `6748bb8` (only documents and app files changed in between), and the module is the same, `0b92f566a760ceef`.

| | MLP, seed 13 | Transformer, seed 13 |
|---|---|---|
| Folder | `full-c-s2-mlp-20261201-222145` | `full-c-s2-transformer-20261201-234911` |
| Wall time | 22:21 to 23:46 | 23:49 to 05:48 |
| Steps; hours of updates; decisions per second | 107,566,345; 1.40; 21,268 | 107,027,320; 5.98; 4,972 |
| Illegal actions; peak reserved | 0; 606 MiB | 0; 4,598 MiB |
| SHA-256 of `checkpoint-003000.pt` | `0e9d2d3d…5c2f076fc` | `fddbb0d9…edfa083c6b1` |
| Contracts at update 3,000 | dve 0.63, ena 0.18, solo tri 0.18 | ena 0.74, solo tri 0.26 |
| Declarer's side wins at 3,000 | 0.69 | 0.67 |

h against `rule-v0`, 2,000 deals, seed 12000:

| Update | 500 | 1,000 | 1,500 | 2,000 | 2,500 | 3,000 |
|---|---|---|---|---|---|---|
| MLP, seed 13 | −0.114 | −0.107 | −0.061 | −0.064 | −0.037 | −0.008 |
| Transformer, seed 13 | −0.091 | −0.074 | −0.046 | −0.036 | −0.008 | +0.011 |

The last checkpoints of seed 13:

| A against B | Deals, seed | h (95% interval) | a |
|---|---|---|---|
| MLP 13, `rule-v0` | 10,000, 12100 | −0.007 (−0.012 to −0.002), behind | −0.013 (−0.019 to −0.008) |
| Transformer 13, `rule-v0` | 10,000, 12100 | **+0.010 (+0.004 to +0.016), ahead** | −0.009 (−0.016 to −0.001) |
| MLP 13, `random` / `silent-random` | 2,000 | +28.27 / +6.21, ahead | |
| Transformer 13, `random` / `silent-random` | 2,000 | +16.47 / +5.03, ahead | |

The pairs (2,000 deals; seeds 12500 and 12600):

| A against B | h (95% interval) |
|---|---|
| Transformer 12, MLP 12 (10,000 deals, above) | +0.011 (+0.004 to +0.019), ahead |
| Transformer 13, MLP 12 | −0.040 (−0.058 to −0.022), behind |
| Transformer 12, MLP 13 | −0.010 (−0.029 to +0.009), no difference shown |
| Transformer 13, MLP 13 | −0.044 (−0.066 to −0.023), behind |
| Transformer 12, transformer 13 | +0.010 (−0.005 to +0.026), no difference shown |
| MLP 12, MLP 13 | −0.007 (−0.021 to +0.007), no difference shown |

100 records of each last checkpoint against `rule-v0` replay to the same entries. All 42 evaluation files of the four runs name the module's fingerprint, as do their checkpoints.

### What the four runs show

- **Against the rule bot,** all four networks end close to it: from h −0.024 (MLP 12) to +0.010 (transformer 13), all within 0.035 of each other. Transformer 13 is ahead under D158; transformer 12 shows no difference; both MLPs are just behind. In G4's own wording (one seat among three rule bots, a) all four are still under zero.
- **All four rose from update 2,000 to 3,000.** h against the rule bot rose by 0.07 to 0.13 from update 500. From 2,500 to 3,000 only the two seed-13 runs still rose, with paired intervals above zero (MLP 13 +0.030, +0.013 to +0.046; transformer 13 +0.020, +0.008 to +0.032, on the same 2,000 deals). MLP 12 rose +0.008 (−0.003 to +0.020); transformer 12 fell −0.005 (−0.017 to +0.007) from its peak at 2,500. These paired differences were computed by the review pass from the per-deal files.
- **Transformer against MLP is not settled.** Transformer 12 is ahead of MLP 12; transformer 13 is behind both MLPs, although it does better than they do against the rule bot. So the order is not transitive: who is ahead depends on the opponent. The two transformers show no difference from each other, nor do the two MLPs. D153's question (is the transformer ahead of the MLP?) has no clear answer from two seeds; the run-to-run spread is as large as the difference.
- **The spread between two networks** is sd of h 0.31 to 0.49 per deal over the six pairs. A half-width of 0.05 needs 150 to 370 deals. The differences measured here are 0.01 to 0.04. At sd 0.4 a half-width of 0.01 needs about 6,000 deals; at 2,000 deals a pair's half-width is 0.014 to 0.022, so the three pairs with "no difference shown" were all too small to see a difference of 0.01.

### Criteria

| # | Met | Note |
|---|---|---|
| 18 | yes | Stage (d). |
| 19 | yes | Four configs, tested. |
| 20 | yes | Four runs of 3,000 updates, no stop, 0 illegal actions. The full monitor table of each run (every monitor of the criterion at updates 1, 500 to 3,000) is in `docs/progress.md`, entry "spec 012, run logs"; it was added after the review pass found it missing. |
| 21 | yes | Every 500th checkpoint of each run against `rule-v0`. |
| 22 | yes | The last checkpoints against `rule-v0` (10,000), `random`, `silent-random` (2,000); 100 records replay. |
| 23 | yes | G4 reported both ways; met under h by transformer 13 only; not met in G4's own wording. A result, not a pass condition (D179 F). |
| 24 | yes | The pairs above. |
| 25 | yes | The spread above; new counts go to the user. |
| 26 | yes | 42 of 42 files. |
| 27 | open | Two transformer seeds, and the MLPs are ahead of transformer 13: under the criterion the choice goes to the user (Batch 28). |
| 28 | — | With E (a), no file in `models/`; the release is spec 020's export. |
| 30 | yes | Tests and CI green at each commit. |

## Open points after execution (Batch 28)

| # | Question | Options | Rec. | Reason |
|---|---|---|---|---|
| A | Which checkpoint is released (criterion 27) | (a) transformer 13; (b) transformer 12; (c) MLP 13 | (a) | The only network ahead of the rule bot (h +0.010, 10,000 deals), and no difference shown against transformer 12. It is behind both MLPs on 2,000 deals. The transformer is the main network and the MLP its control (D18, D155). |
| B | How G4 is read | (a) h of D158; (b) G4's own wording, a; (c) both | (a) | h counts both directions, one network alone among three of the other and the other way round, as D158 decided for networks. a counts only the agent alone. Against the rule bot the lone-seat effect differs by network: the half sums are −0.037 and −0.018 for the transformers, −0.015 and −0.007 for the MLPs, so the rule bot alone among three MLPs even scores +0.009 and +0.000. a alone mixes that effect into the result. Under (a) G4 is met by transformer 13 only; under (b) by no network. |
| C | The next step | (a) both transformers on to 6,000 updates with `--resume` (about 12 GPU hours), measured as here, then spec 020 with the stronger one; (b) spec 020 first with the checkpoint of A, longer training later; (c) a trial of a training change first (for example the rule bot in 10% of the seats) | (a) | All four rose from update 2,000 to 3,000, and the seed-13 runs still rose from 2,500. Transformer 12 had flattened from 2,500, so a longer run also tests whether it goes on. Spec 020 changes the engine's sources, so training after it needs a rebuilt module. Spec 020's criteria can be asked while the runs train. |
| D | The deal counts of D25 | (a) 2,000 routine; 10,000 for every comparison that decides something, pairs of networks included; (b) keep 2,000 and 10,000 as now, pairs at 2,000; (c) 500 and 2,000 | (a) | The differences that matter are about 0.01, which needs about 6,000 deals. At 2,000 deals the pairs of the second seeds could not see that. An evaluation of 10,000 deals takes 20 s (MLP) to about 2 minutes (transformer, or a pair). |

Answered 2026-12-02 (D184): A (a), B (a), C (a), D (a).

## Stage (h): the transformers on to 6,000 updates (D184 C)

Criteria, as answered in D184 C ("measured as here") and D (10,000 deals for every deciding comparison). No new code.

31. Both transformer runs go on from `checkpoint-003000.pt` with `--resume` and `--updates 6000`, into the same folders. Three free GPU readings before each part. A stop goes on from the last checkpoint, as criterion 20. Zero illegal actions. The run log of the second part in `docs/progress.md`, with the full monitor table from update 1 to 6,000 (criterion 17's report joins the parts).
32. Every 500th checkpoint from 3,500 to 6,000 against `rule-v0`, 2,000 deals, seed 12000 (routine, D184 D).
33. Each update-6,000 checkpoint: against `rule-v0`, 10,000 deals, seed 12100, 100 records replayed; against `random` and `silent-random`, 2,000 deals, seeds 12200 and 12300.
34. Deciding pairs at 10,000 deals: each transformer at 6,000 against itself at 3,000 (seed 12700), and transformer 12 against transformer 13 at 6,000 (seed 12800).
35. The stronger transformer at 6,000 under D158 against `rule-v0` and in the pair of criterion 34 is named for spec 020 with its SHA-256 (criterion 27). If the two disagree, the choice goes to the user.

### Stage (h): results (2026-12-02 to 03)

The chain `src/train/runs/s012/chain2.sh`, after the pause `chain3.sh` (one log, `chain2.log`), resumed each transformer from update 3,000, commit `d2ef488`, module `0b92f566a760ceef`. Three free GPU readings before every part.

- **Transformer 12** went on in three parts. The CUDA fault of D156 and D157 stopped it twice: at 13:39 (last checkpoint 4,400) and at 16:30 (last checkpoint 5,700). Each time the Windows log holds an nvlddmkm event 13, "Graphics Exception", one second before the stop; the card read 75 to 77 °C before both. The chain went on from the last checkpoint each time (criterion 31). It reached 6,000 at 17:08.
- **Transformer 13** went on from 17:11. The user paused it at 20:49 ("pause it now") at checkpoint 4,600; it went on at 22:17 when the GPU read free ("When the GPU is free") and reached 6,000 at 01:09.
- The stops lost 58 updates (4,401 to 4,458) and 79 (5,701 to 5,779), and the pause at least 44 (to 4,644); each part played them again from its checkpoint. The card read 75 to 77 °C before both faults, but it read 75 °C or more in 233 of 814 samples of the stage, up to 78.1 °C with no fault, so the heat is not shown to cause them. The driver log also holds an event 153 at 20:48:58, six seconds before the pause; most likely from stopping the process.

| | Transformer 12 | Transformer 13 |
|---|---|---|
| Log parts; updates | 4; 6,000 | 3; 6,000 |
| Steps (decisions played), all 6,000 updates | 215,638,486 | 214,756,296 |
| Hours of logged updates; decisions per second | 12.44; 4,817 | 12.43; 4,798 (both about 1% to 2% low: the hours count the replayed updates, the steps do not) |
| Illegal actions; peak reserved | 0; 4,570 MiB | 0; 4,598 MiB |
| SHA-256 of `checkpoint-006000.pt` | `fee1b0c72489fcaa714035ebf09edd478d98225e12c92eae46f3d1e125307348` | `529ed6f16e6734e208bdad8d85372d918840910a47578499fac85634871ebb63` |
| Contracts at 6,000 | ena 0.60, solo tri 0.40 | ena 0.48, solo tri 0.52 |
| Declarer's side wins at 6,000 | 0.69 | 0.66 |

h against `rule-v0`, 2,000 deals, seed 12000 (criterion 32):

| Update | 3,000 | 3,500 | 4,000 | 4,500 | 5,000 | 5,500 | 6,000 |
|---|---|---|---|---|---|---|---|
| Transformer 12 | +0.007 | +0.034 | +0.015 | +0.037 | +0.054 | +0.044 | +0.062 |
| Transformer 13 | +0.011 | +0.036 | +0.011 | +0.029 | +0.041 | +0.079 | +0.076 |

The update-6,000 checkpoints (criteria 33 and 34):

| A against B | Deals, seed | h (95% interval) | a |
|---|---|---|---|
| Transformer 12, `rule-v0` | 10,000, 12100 | **+0.070 (+0.064 to +0.076), ahead** | **+0.054 (+0.047 to +0.062)** |
| Transformer 13, `rule-v0` | 10,000, 12100 | **+0.075 (+0.069 to +0.081), ahead** | **+0.061 (+0.053 to +0.069)** |
| Transformer 12, `random` / `silent-random` | 2,000 | +25.75 / +6.11, ahead | |
| Transformer 13, `random` / `silent-random` | 2,000 | +16.82 / +5.74, ahead | |
| Transformer 12 at 6,000, itself at 3,000 | 10,000, 12700 | +0.078 (+0.072 to +0.085), ahead | |
| Transformer 13 at 6,000, itself at 3,000 | 10,000, 12700 | +0.072 (+0.063 to +0.080), ahead | |
| Transformer 12, transformer 13 (both 6,000) | 10,000, 12800 | +0.014 (+0.008 to +0.021), ahead | |

100 records of each update-6,000 checkpoint against `rule-v0` replay to the same entries. All 21 evaluation files of stage (h) name the module's fingerprint, as do their checkpoints.

**What it shows.**
- **G4 is met in both readings** by both transformers at update 6,000: h is ahead under D158, and in G4's own wording one transformer seat among three rule bots scores above zero (a +0.054 and +0.061, intervals above zero, 10,000 deals). The rule bot alone among three transformers scores −0.086 and −0.089.
- **Both improved from 3,000 to 6,000.** Each beats its own update-3,000 checkpoint by about 0.07 to 0.08 in h. Whether they still rise at 6,000 is not shown: transformer 13 is flat from 5,500 (+0.079) to 6,000 (+0.076). Against the rule bot h rose from about +0.01 to +0.07 over the 3,000 more updates, with ups and downs between checkpoints (2,000 deals each, half-width about 0.013).
- **The two seeds.** Against the rule bot they show no difference: +0.070 and +0.075 with overlapping intervals (two unpaired measurements). In the direct pair transformer 12 is ahead, +0.014 (+0.008 to +0.021). The pair is the paired comparison of the two; the rule-bot measures do not disagree with it, they only do not separate the two.

| # | Met | Note |
|---|---|---|
| 31 | yes | Both to 6,000; two CUDA faults and one pause, each gone on from the last checkpoint; 0 illegal actions; the run logs in `docs/progress.md`. |
| 32 | yes | Above. |
| 33 | yes | Above; 100 of 100 records. |
| 34 | yes | Above. |
| 35 | yes | Transformer 12 at update 6,000 (`full-c-transformer-20261201-160545/checkpoint-006000.pt`, SHA-256 `fee1b0c7…25307348`) goes to spec 020. The rule bot does not separate the two seeds; the direct pair puts transformer 12 ahead; the two do not disagree, so under this criterion and D184 A ("the stronger transformer goes to spec 020") the choice is made, not asked again. |
