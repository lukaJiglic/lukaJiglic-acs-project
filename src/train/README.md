# src/train

The Python training code: environment check, the model, the PPO learner, run configs in `configs/`, evaluation and weight export. It talks to the engine through a PyO3 module.

Built so far: the pinned environment, the GPU check, a PyO3 probe and a throughput benchmark (spec 003); the networks, the PPO learner and the training loop on a mock environment (spec 007); the engine as a Python module and the real environment behind the mock's interface (spec 006). The trainer runs on the mock or on the engine, as the config's `[env]` table says; the monitors, the evaluation against random play, the entropy controller and the stale-module check came with the smoke run (spec 008).

## Files

| Path | What it is |
|------|------------|
| `requirements.txt` | Every package pinned with `==`. PyTorch 2.14.1 for CUDA 13.0 from `https://download.pytorch.org/whl/cu130`. |
| `requirements-ci.txt` | CPU-only set for the GitHub runner (`.github/workflows/train.yml`). |
| `tarok_train/envcheck.py` | Prints versions, the GPU, its capability and the free VRAM. Exit code 1 if CUDA is not usable. |
| `tarok_train/bench_model.py` | Times the stand-in transformer (layouts L1 and L2) and the MLP control on random data. |
| `tarok_train/contract.py` | The sizes and index ranges of `docs/encoding.md` (encoding version 1). A test compares them with the document. |
| `tarok_train/model.py` | The transformer in layout L2 with cached acting, the MLP control, the heads, the full-information critic. |
| `tarok_train/ppo.py` | GAE, the clipped policy loss, the critic, Q and auxiliary losses, the update. |
| `tarok_train/rollout.py` | Storage by table, seat and deal. One seat's deal is one sequence. |
| `tarok_train/opponents.py` | Past checkpoints as opponents: which seats they play, the pool of snapshots. |
| `tarok_train/mock_env.py` | Mock environment with the contract's arrays: a learnable task and a random one. Built with `table_streams=True` it can hold tables (spec 016). |
| `tarok_train/env.py` | The real environment: the Rust engine behind the mock's interface (`EngineEnv`, `make`), and the environment-only benchmark. |
| `tarok_env/` | Rust crate with the PyO3 bindings of the engine (`src/engine`) and, since spec 012, of the bots (`src/bots`, class `Bots`). Built with maturin into the venv as the module `tarok_env`. Its fingerprint counts the engine, the bots and the binding. |
| `tarok_train/train.py` | The loop on the mock or the engine, config check, checkpoints, TensorBoard logs, `run-info.json` and `summary.json` per run. |
| `tarok_train/evaluate.py` | A checkpoint on seeded deals, against random legal play, silent random play (`--opponent silent-random`, spec 018) or another checkpoint (`--opponent`, spec 015), with a 95% interval; exports game records. `--seatings 8` (spec 012): the eight seatings of D25 against `random`, `silent-random`, `rule-v0` or a checkpoint, decided by the half difference h (D158). |
| `tarok_train/weights.py` | Spec 020: the weight file (safetensors, written and read with NumPy only), its metadata, a network rebuilt from the file alone. |
| `tarok_train/export.py` | Spec 020: a checkpoint's actor as a weight file (f16), the golden check on 10,000 states through the Rust side, the play check (D186), the draft `MODEL.md`. |
| `tarok_train/golden.py` | Spec 020: golden states from seeded games (every phase at least 20 in 1,000), PyTorch's outputs in f32 and with f16 weights, the games of criterion 30. |
| `tarok_train/onnx_check.py` | Spec 020: the networks exported to ONNX, onnxruntime against PyTorch (D54). Needs the ONNX packages. |
| `tarok_train/full_report.py` | Spec 012: the run log of a long run from its TensorBoard files (all log parts of a resumed run): steps, hours, the SHA-256 of the last checkpoint and the monitors at update 1, every 500th and the last. |
| `tarok_train/smoke_report.py` | Reads the files of a run folder and prints the numbers of spec 008 as Markdown. |
| `tarok_train/trial_report.py` | Reads the files of a run folder and prints the numbers of spec 017 as Markdown: the entropy of the play and its weight over the run, every phase beside its target, the phases whose weight went under 0.01, means over the last 100 updates, the dips under the band. |
| `tarok_train/trial_compare.py` | Reads the two evaluation files of a pair of checkpoints (one seat against three, both ways) and prints both, with half their sum and half their difference, paired over the deals (spec 017). |
| `tarok_train/aligned_report.py` | Spec 016: reads the four run folders of the two collections and prints criteria 15 to 19 as Markdown: the loop checks, decisions played and trained, steps, lengths, contract shares of update 1, time shares, memory tags, the speed gate and the strength of the two checkpoints of update 200. |
| `tarok_train/flowb_report.py` | Spec 018: measures the entropy of random legal play per phase on the engine (`--random-entropy`), and reads the run folders of the first runs on flow B: the round's monitors at eight updates, when the valat share stays under 50%, 20% and 5%, the reading of criterion 19, the evaluations. |
| `configs/` | One TOML file per run (D79). Every hyperparameter is in the file; the code has no defaults. `mock.toml` (spec 007), `smoke-a-mlp.toml`, `smoke-a-transformer.toml` and the small `smoke-a-ci.toml` for the tests (spec 008). `long-a-mlp.toml` and `long-a-transformer.toml`: the same runs with 2,000 updates (spec 014). `trial-floor-*.toml`: the seven runs of the trial of the entropy controller's lower limit (spec 017). `smoke-b-mlp.toml`, `smoke-b-transformer.toml`: the first runs on deal flow B (spec 018). `aligned-mlp.toml`, `aligned-transformer.toml`: the same runs with the aligned collection (spec 016). `check-c-*.toml`: the training check on flow C (spec 010). `full-c-*.toml`: the first full training run, 3,000 updates, seeds 12 and 13 (`-s2`) (spec 012). |
| `runs/` | Checkpoints and TensorBoard files of local runs. Not tracked by git. |
| `pyo3_probe/` | Throwaway Rust crate: fills an array on 12 threads with the GIL released, returns NumPy arrays. |
| `bench_results/` | Raw rows of each benchmark run, JSON. Numbers only: no process names, no paths. |
| `tests/` | pytest. Tests marked `gpu` are skipped without CUDA. PyO3 tests are skipped when the probe is not built. `test_spec006.py` is skipped when `tarok_env` is not built (in CI it must be built). |

## Set up (cmd, from the repo root)

```bat
py -3.12 -m venv .venv
.venv\Scripts\python -m pip install -r src\train\requirements.txt
.venv\Scripts\python -m pip install --no-build-isolation --no-deps -e src\train
```

The first command downloads about 2 GB. Nothing is installed outside `.venv`.

## Build the PyO3 probe (cmd)

```bat
.venv\Scripts\activate
cd src\train\pyo3_probe
maturin develop --release
cd ..\..\..
```

Run maturin from `src\train\pyo3_probe`: the folder's `.cargo\config.toml` sets `PYO3_USE_RAW_DYLIB=0`, which the GNU Rust toolchain needs here.

## Build the engine module (cmd)

```bat
.venv\Scripts\activate
cd src\train\tarok_env
maturin develop --release
cd ..\..\..
```

Run maturin from `src\train\tarok_env`, for the same reason as the probe: the folder's `.cargo\config.toml` sets `PYO3_USE_RAW_DYLIB=0`. Build again after every change in `src\engine`, `src\bots` or `src\train\tarok_env`. The build takes about 15 seconds.

A module that is out of date is refused (D130). The build writes a fingerprint of the Rust sources into the module (`tarok_env.SOURCE_HASH`, `tarok_env.SOURCE_MANIFEST`: every `.rs` file under `src` of the engine, the bots (since spec 012) and the binding, their `Cargo.toml`, the binding's `Cargo.lock` and `build.rs`). `EngineEnv` compares it with the files on disk when it starts. If they differ it raises `StaleModuleError` and names the files; build again. Where the sources are not on disk nothing is compared.

```python
from tarok_train.env import EngineEnv
env = EngineEnv(n_tables=1024, seed=3, threads=12)
obs = env.observe()                 # dict of NumPy arrays, one row per table
done, reward, parts = env.step(actions)
done, reward, parts = env.step(actions, hold)   # hold: one bool per table (spec 009)
```

With `hold`, a table whose flag is true does not move: its action is ignored and need not be legal, it is not done and gets no reward, and its rows of the observation stay as they were. Holding never changes what a table plays. `step(actions)` holds no table.

The observation arrays are written in place by the engine; the next `step` overwrites them. The docstring of `tarok_train/env.py` lists every array.

Threads: the engine releases the GIL while it observes, steps or runs random steps, and writes into the arrays during that time. No other thread may read, write or resize the arrays while a call is running. The methods of `EngineEnv` take a lock, so a second thread that calls a method waits. A thread that already holds the arrays from `observe()` is not protected. Use one thread per environment.

The arrays must have exactly the documented shapes and be C-contiguous. `tarok_env.Tables` refuses anything else and names the array and both shapes.

Speed of the environment alone, random policy (venv active, from `src\train`):

```bat
python -m tarok_train.env --tables 1024 --threads 1 12 --seconds 5
```

## Run (cmd, venv active)

```bat
python -m tarok_train.envcheck
python -m tarok_train.bench_model --label "gpu free"
cd src\train
python -m pytest
```

The benchmark writes its raw rows to `src\train\bench_results\`. It times every row in 3 repeats and prints the median with the minimum and maximum. A full run takes about 7 minutes.

Benchmark options:

| Option | Meaning |
|--------|---------|
| `--label "..."` | What else used the GPU. Goes into the result file name. |
| `--seconds 1 --repeats 3` | Least time per repeat and the number of repeats. |
| `--precisions fp32` | Only fp32 (default: `fp32,fp16`). |
| `--state-features 1382 --actions 160 --vocab 288` | Sizes of the encoding contract (`docs/encoding.md`). |
| `--play-tokens 128 --decisions 20` | Tokens per deal and decisions per seat and deal. |
| `--quick` | Tiny batches, a smoke test. |

The PyO3 setting `PYO3_USE_RAW_DYLIB=0` is read by cargo from the folder it runs in. A new binding crate needs its own `.cargo\config.toml`, or one at the repo root.

## Train on the mock environment (cmd, venv active, from the repo root)

```bat
python -m tarok_train.train --config src\train\configs\mock.toml --mode tokens
python -m tarok_train.train --config src\train\configs\mock.toml --network mlp
tensorboard --logdir src\train\runs
```

The first line trains the transformer for 200 updates on the mock task that needs the tokens, the second the MLP control on the task that needs the state only. Each run writes a folder under `src\train\runs\` with its checkpoints and TensorBoard files.

To go on from a checkpoint, up to 300 updates in all:

```bat
python -m tarok_train.train --resume src\train\runs\<run folder>\checkpoint-000200.pt --updates 300
```

Training options (each overrides a value of the config file; the checkpoint records what ran):

| Option | Meaning |
|--------|---------|
| `--network mlp` | `transformer` or `mlp`. |
| `--updates 50` | Number of updates, in all. |
| `--tables 256` | Tables stepped in parallel. |
| `--seat-deals 512` | Finished seat-deals an update waits for. |
| `--mode tokens` | Mock mode: `learnable` (a state feature names the rewarded slot), `tokens` (a cue token does) or `random`. |
| `--device cpu` | `cuda` or `cpu`. |
| `--out-dir other\folder` | Another folder for checkpoints and logs. |
| `--resume checkpoint.pt` | Go on from a checkpoint, with its config. On the CPU the result equals an unbroken run. |

How an update collects its data. `[ppo] collection` in the config names one of two modes (spec 016). A config without the key is refused. A checkpoint made before the key existed is read as `"rolling"`.

- `"rolling"` (specs 007 and 008; every config made before spec 016). Every table acts at every step. The collection ends when enough seat-deals have finished that began under the current weights. Deals that straddle an update are played but not trained on: their rows are dropped. On flow B about 48% of the played decisions are trained on (47.8% in the clean transformer run of spec 018).
- `"aligned"`. Every collection starts with every table at a deal's first decision. It is one or more rounds. A round plays the lowest-numbered tables whose trained seats reach what is still missing of `seat_deals_per_update`. Each of them plays exactly one deal. A table whose deal has ended is held until the round ends. The environment's hold flag keeps it where it stands. It gets no row in the network's batch. Without seats of a past checkpoint the first round is all tables (512 tables, 2,048 seat-deals). With them a short second round fills the gap. An update has from `seat_deals_per_update` to three more trained seat-deals. Nothing is dropped: every decision of a trained seat is trained on. The price is the steps in which tables wait for the longest deal of the round. A round that has not ended after `ROUND_STEP_LIMIT` steps stops the run with an error that names the round and the update. The limit is 512 steps. That is about 4× the longest deal measured (123 decisions, spec 009). It is about twice a hand count of the longest possible deal (under 250, not proven). An environment that reports a held table as done also stops the run.

On the mock the trainer builds the mock with one random stream per table for `"aligned"` (`table_streams=True`), so holding a table changes nothing another table is dealt. Its deals are not those of the same seed with `"rolling"`. The engine needs nothing of the kind: the cards of a deal depend only on the seed, the table and the deal.

In both modes `rollout/decision_age_max` in the logs must be 0 and `ppo/behaviour_mismatch` about 1e-6; anything else is a bug in the pipeline.

A checkpoint holds the config, the encoding version, the engine version, the step counts, the weights, the optimiser, the pool of past checkpoints, the random generators and the environment's state. Loading a checkpoint of another encoding version fails with a message.

The engine version (spec 009). A checkpoint of a run on the engine holds `engine_version`, the version of the engine's rules (`tarok_env.ENGINE_VERSION`). The rules change with it while the encoding version stays 1: deal flow B (announcements and kontra) came with 0.3.0. `--resume` refuses a checkpoint made with another engine version, or with none (made before 2026-11-25), with one line that names both versions and exit code 2: the run would go on in another game. The evaluation takes such a checkpoint, as the agent or as `--opponent`, only with `--other-engine`; it prints a warning, and the result file holds the versions (`engine_version` of the engine that played, `checkpoint_engine_version`, `opponent_engine_version`). A checkpoint of the mock environment names no engine and is not checked.

## Train on the engine: the smoke run (spec 008; cmd, venv active, from the repo root)

Build the engine module first (above). Check that nothing else uses the GPU: `nvidia-smi`.

```bat
python -m tarok_train.train --config src\train\configs\smoke-a-mlp.toml
python -m tarok_train.train --config src\train\configs\smoke-a-transformer.toml
python -m tarok_train.train --config src\train\configs\smoke-a-mlp.toml --name control-smoke-a --fault rewards_to_next_seat
```

Each line is one run of 200 updates with 512 tables. The third is the control run: every seat gets the reward of the seat before it. A fault is refused unless the run's name starts with `control-`.

A run writes into its folder under `src\train\runs\`:

| File | Content |
|------|---------|
| `run-info.json` | Written at the start: the commit, the output of `git status --short`, the config as it ran, the GPU load, the fingerprint of the engine's sources. |
| `summary.json` | Written at the end, also when the run fails: updates done, finished or not, what failed, decisions played and trained per second, the time split, peak GPU memory, the numbers of the first and the last update. |
| `checkpoint-NNNNNN.pt` | Every `checkpoint_every` updates and at the end. |
| `events.out.tfevents...` | The TensorBoard scalars of every update. |

A run stops with exit code 3 when it passes `time_limit_minutes` and is reported as not finished. A logged number that is not finite stops the run with an error; `summary.json` then names it and counts only the updates before it.

More training options for these runs: `--name`, `--fault`, `--time-limit-minutes` and `--gpu-memory-limit-mib`, each overriding the value of `[run]`.

**The limit on GPU memory (spec 015).** `[run] gpu_memory_limit_mib` limits PyTorch's allocator on the GPU to that many MiB; 0 is no limit. Use it for the transformer on the 6 GB card:

```bat
python -m tarok_train.train --config src\train\configs\smoke-a-transformer.toml --gpu-memory-limit-mib 5000 --name limit-test
```

Why it is needed. On Windows the driver does not refuse memory above what the card has free: it places the excess in shared system memory, and the run slows down without an error. PyTorch's allocator keeps freed blocks as a cache, and in the transformer run that cache grew past the card (measured: tensors 2.2 GB between the phases and 4.4 GB at their peak, allocator up to 6.5 GB, spill from about 5.4 GB on). With the limit the allocator frees its cache and retries when a new block would pass the limit. Only if the tensors themselves do not fit does the run stop with an out-of-memory error; then raise the limit or resume. The limit changes nothing that is trained. It holds for the whole process and is printed at the start of a GPU run. It is set before anything is put on the card, also on `--resume`. A limit a little above what PyTorch reports as the card's size (6,143.7 MiB for this card of 6,144 MiB) is read as the whole card; more than 1% above is refused. If one process runs a trainer with a limit and then one without, the second sets the limit back to the whole card and says "lifted": that is the widest setting PyTorch takes, and it is not the same as a process that never set a limit, where the driver may hand out more than the card has.

The value. 5,000 MiB is measured for 512 tables and 2,048 seat-deals per update on the GTX 1660 SUPER with under 700 MiB of other programs on the card. Other sizes or another card need their own value: above the tensors' peak (`gpu/peak_memory_mib`) and under what the card has free. The config files of the finished runs (`smoke-a-*.toml`, `long-a-*.toml`) keep 0, the value those runs had. A checkpoint from before the key existed is read as 0, and `--resume` takes `--gpu-memory-limit-mib` to set one. A config file without the key is refused, like any missing key.

Evaluate a checkpoint against random legal play, then the same network before its first update:

```bat
python -m tarok_train.evaluate --checkpoint src\train\runs\<run folder>\checkpoint-000200.pt --deals 2000 --seed 2008 --records 100
python -m tarok_train.evaluate --checkpoint src\train\runs\<run folder>\checkpoint-000200.pt --deals 2000 --seed 2008 --untrained
```

Every deal is played four times, with the agent in each seat and random legal play in the other three. The value of a deal is the mean of the agent's four rewards. The output is the mean over the deals and its 95% interval; "beats random" means the whole interval is above zero. The result goes to `evaluation-NNNNNN.json` (or `evaluation-untrained.json`) in the run folder. `--records 100` writes 100 of the deals as game records into `records-NNNNNN\` and replays each one. The deals are played in chunks of `--tables` tables; chunk c uses the engine seed `--seed` + c. No chunk may use the seed of the training run, or its deals would be deals the agent trained on: such a call is refused.

Evaluate a checkpoint against another checkpoint (spec 015). Checkpoint A plays one seat, checkpoint B the three others, each deal in four seatings:

```bat
python -m tarok_train.evaluate --checkpoint src\train\runs\<run folder of A>\checkpoint-002000.pt --opponent src\train\runs\<run folder of B>\checkpoint-000200.pt --deals 2000 --seed 5151
```

Both sample from their policy, each from its own seeded generator (`--seed` for A, `--seed` + 1 for B). The value of a deal is the mean of what A's seat earns in the four seatings. Above zero means: one seat of A among three seats of B earns more than a seat of B does there. A checkpoint against itself has an expected value of zero: its 95% interval includes zero for about 19 of 20 seeds, not for every seed.

The result goes to `evaluation-NNNNNN-vs-<run folder of B>-MMMMMM.json` next to A (N: A's updates, M: B's updates), and `--records` to a folder `records-...` of the same name. The run folder carries the date and time of the run, so two runs with one name (one config, several seeds) give two files. The files of the evaluation against random play are never replaced. The same pair with another `--seed`, `--deals` or `--tables` has the same file name: such a call is refused with one line that names the file, unless `--overwrite` is given. The file holds both checkpoints, the seed, the deals, `tables` and `threads`. Refused with one line: a path that is no checkpoint; a checkpoint of a run on the mock environment; an opponent of another encoding version; a `--seed` whose chunks hold the training seed of A or of B. The two networks may be of different kinds and sizes (a transformer against an MLP); each plays with the model config of its own checkpoint.

The random numbers. Each network draws from one generator for the whole evaluation, so no chunk of deals and no seating gets the numbers of another one. The result does not depend on `--threads`. It does depend on `--tables`, which sets what a chunk is. Until 2026-11-24 every chunk and every seating started again from the same seed. The deal values of one table index were then tied to each other (correlation +0.72 for a network after two updates against itself) and the interval was too narrow for policies that depend little on the cards. For the trained checkpoints of specs 008 and 014 the tie is under 0.03, and their intervals stand. An evaluation repeated now does not give the digits of a file made before that date. This holds for the evaluation against random play too: its file has the same name as before and is replaced as before.

The numbers of a run for the spec's Results, as Markdown:

```bat
python -m tarok_train.smoke_report src\train\runs\<run folder>
```

Monitors on real deals (TensorBoard tags, one value per update):

| Tag | Meaning |
|-----|---------|
| `entropy/<phase>`, `entropy_weight/<phase>` | Policy entropy of the decisions of a phase, and the entropy weight the controller gives that phase for the next update. |
| `entropy_choice/<phase>`, `forced_share/<phase>` | The same entropy over the decisions with two or more legal slots only, and the share of decisions with one legal slot. A forced decision has entropy 0 whatever the policy is, so `entropy/<phase>` = `entropy_choice/<phase>` x (1 - `forced_share/<phase>`). The controller steers on `entropy/<phase>`. |
| `entropy/phases_outside_band` | Phases whose entropy is further from its target than the band allows. |
| `deals/contract_<name>` | Share of the deals played in each contract. |
| `deals/forehand_forced`, `deals/forehand_forced_tri` | Share of the deals in which the three others passed before forehand spoke, and in which forehand then played tri. |
| `deals/declarer_wins` | Share of the deals the declarer's side won. |
| `rollout/decisions_per_seat_deal_mean`, `_max`; `rollout/tokens_per_seat_deal_mean`, `_max` | Length of a seat's deal in decisions and in tokens. |
| `rollout/played`, `rollout/played_own_seats`, `rollout/decisions` | Decisions of the update: played by all seats (also those of a past checkpoint), played by the seats of the current network, and trained on. |
| `rollout/trained_share` | Trained / played: the share of played decisions that were trained on. Played counts every seat. This is the number of spec 008, criterion 9, and the `trained_share` of `summary.json`. |
| `rollout/trained_share_own_seats` | Trained / the decisions of the current network's seats. Higher than the share above once a past checkpoint plays some seats. 1.0 in every update of the aligned collection. |
| `rollout/env_steps`, `rollout/rounds`, `rollout/dropped_rows` | Aligned collection only (spec 016): the environment steps of the update, its rounds, and the rows left in the storage at the update (must be 0). The rolling collection logs none of them, so its tags stay those of the runs before. Its steps are the decisions played divided by the tables. |
| `speed/steps_per_second`, `speed/trained_per_second` | Decisions played (all seats) and trained per second. |
| `rollout/decision_age_max` | Must be 0. A stored decision carries the number of updates done when its deal began; the age is the number of updates since. A deal that began under older weights would show as 1 or more. |
| `time/environment_share`, `time/acting_share`, `time/bookkeeping_share`, `time/update_share` | Where the wall time of the update went. |
| `aux/partner_accuracy`, `aux/partner_guess`; `aux/card_accuracy`, `aux/card_guess` | Accuracy of the two auxiliary heads, each next to what a uniform guess over the places still possible would get. |
| `reward/deal_sum_abs_max`, `env/illegal_actions` | Both must be 0: the four rewards of a deal add up to zero, and the engine refused no action. |
| `gpu/peak_memory_mib`, `gpu/peak_memory_reserved_mib` | GPU runs only, peak so far. The first is the largest sum of the run's tensors (`torch.cuda.max_memory_allocated`). The second is what PyTorch's allocator held from the card for them (`max_memory_reserved`); it is the larger one and the one that must fit. `summary.json` has both, and under `gpu_before` and `gpu_after` what `nvidia-smi` shows for the whole card, every program on it: load in percent, memory used and total in MiB, temperature. If `nvidia-smi` gives nothing the trainer can read, the reading is empty (`{}`) and the trainer prints one line that says so (spec 015). The reading is for one card: a PC with two cards prints two lines, which is not read, so every run there has an empty reading. A temperature that is not a number ("nan") is not a reading either. |
| `gpu/reserved_after_acting_mib`, `gpu/allocated_after_acting_mib`, `gpu/reserved_after_update_mib`, `gpu/allocated_after_update_mib` | GPU runs only, the size at that moment, not a peak (spec 015). Read twice per update: when acting is over (the acting cache is at its largest), and when the update step is over. "reserved" is what PyTorch's allocator holds from the card (`torch.cuda.memory_reserved`), "allocated" the tensors in it (`memory_allocated`). The difference is the allocator's cache: memory it keeps for reuse. From D155 (spec 018) the transformer frees its acting cache after the reading "after acting" and before the update step. So `gpu/allocated_after_update_mib` no longer holds the acting cache, and its values are not comparable with readings of flow A runs, which held it. The cache grows again from its first size in every acting phase; that costs a little time per update. |

The entropy controller (D127) is set in `[entropy_control]` of the config. It keeps one entropy weight per phase. After every update, for each phase that had decisions:

```
error    = (target - entropy) / target, cut to [-1, 1]
integral <- integral * exp(gain * error),         kept inside [min_weight, max_weight]
weight    = integral * exp(proportional * error), kept inside [min_weight, max_weight]
```

It changes only these weights. Every weight starts at `[ppo] entropy_weight`. With `enabled = false` the weights never move and the update uses `[ppo] entropy_weight`. `band` is used by the monitor `entropy/phases_outside_band` and by the test of the controller: a phase is in its band when its entropy is within that share of its target.

## The longer run on flow A (spec 014; cmd, venv active, from the repo root)

The smoke configs with 2,000 updates, a checkpoint every 100 updates and seed 14. Measured on 2026-11-24 on a free GTX 1660 SUPER: 60.7 minutes for the MLP and 414.7 minutes (6.9 hours) for the transformer.

```bat
python -m tarok_train.train --config src\train\configs\long-a-mlp.toml
python -m tarok_train.train --config src\train\configs\long-a-transformer.toml
```

A run that stops (time limit, out of memory, the PC) does not go on by itself. At the time limit the trainer saves a checkpoint and ends with exit code 3. Start it again from its last checkpoint; the folder then holds one `run-info-from-NNNNNN.json` per resume, and `summary.json` is that of the last part. The two runs of 2026-11-24 did not need a resume. So the resume is covered only by the small test `test_c06_a_resumed_run_reaches_the_same_update_count_from_the_checkpoints_state` of `tests\test_spec008.py` (engine, CPU, three updates), not by a run on the GPU:

```bat
python -m tarok_train.train --resume src\train\runs\<run folder>\checkpoint-NNNNNN.pt
```

Evaluate several checkpoints on the same deals: one call per checkpoint with the same `--seed`. Each call writes its own `evaluation-NNNNNN.json`, named by the checkpoint's update, so nothing is overwritten.

```bat
python -m tarok_train.evaluate --checkpoint src\train\runs\<run folder>\checkpoint-000500.pt --deals 2000 --seed 2008
```

The runs of spec 014 were made on engine 0.2.0: deal flow A only (six normal contracts, no announcements, no klop). The same configs on engine 0.3.0 train deal flow B, with the round of announcements in play (spec 009); `run-info.json`, `summary.json` and every checkpoint name the engine version. Its evaluation is against random legal play and says nothing more about playing strength.

## The trial of the entropy controller's lower limit (spec 017; cmd, venv active, from the repo root)

Two arms, each the config of the longer run with 500 updates. The base arm keeps `[entropy_control] min_weight = 0.01`; the trial arm has 0.001. `min_weight` is one value for all phases. The MLP runs with three seeds per arm, one config file per run. The transformer runs the trial arm once; its base arm is the checkpoint of update 500 of the run of spec 014.

| File | Arm | Seed |
|------|-----|------|
| `trial-floor-base-mlp.toml`, `-s15.toml`, `-s16.toml` | base, lower limit 0.01 | 14, 15, 16 |
| `trial-floor-low-mlp.toml`, `-s15.toml`, `-s16.toml` | trial, lower limit 0.001 | 14, 15, 16 |
| `trial-floor-low-transformer.toml` | trial, lower limit 0.001 | 14 |

`tests\test_spec017.py` compares each file with its `long-a` file key by key. The run name holds the arm and the seed (`trial-floor-low-s15`), and the run folder holds the config as it ran.

```bat
python -m tarok_train.train --config src\train\configs\trial-floor-base-mlp.toml
python -m tarok_train.train --config src\train\configs\trial-floor-low-mlp-s15.toml
python -m tarok_train.train --config src\train\configs\trial-floor-low-transformer.toml
```

The numbers of a run (the play at updates 100 to 500, every phase beside its target, the phases whose weight went under 0.01, contracts, the loop checks). `--at 500` reads a longer run as if it had ended at update 500:

```bat
python -m tarok_train.trial_report src\train\runs\<run folder>
python -m tarok_train.trial_report --at 500 src\train\runs\long-a-transformer-20261124-011623
```

The comparison of two checkpoints, one seat against three and the other way round:

```bat
python -m tarok_train.evaluate --checkpoint src\train\runs\<trial run>\checkpoint-000500.pt --opponent src\train\runs\<base run>\checkpoint-000500.pt --deals 2000 --seed 5151
python -m tarok_train.evaluate --checkpoint src\train\runs\<base run>\checkpoint-000500.pt --opponent src\train\runs\<trial run>\checkpoint-000500.pt --deals 2000 --seed 5151
```

Both directions of a pair at once, with half their sum (what the single seat gets whichever of the two it is) and half their difference, each with an interval paired over the deals:

```bat
python -m tarok_train.trial_compare src\train\runs\<trial run> src\train\runs\<base run>
python -m tarok_train.trial_compare src\train\runs\<run X> src\train\runs\<run Y> --updates 2000 --updates-y 200
```

Between two different runs the single seat tends to lose in both directions (spec 017, Results). Half the difference is a lead of X only if that handicap is the same in both directions.

The trial was run on engine 0.2.0, deal flow A. On engine 0.3.0 the same configs train deal flow B (spec 009); `trial_compare` refuses two files that name different engines (a file without the key counts as 0.2.0). Its results compare checkpoints of these runs with each other; they say nothing more about playing strength.

## The first runs on flow B (spec 018; cmd, venv active, from the repo root)

`smoke-b-mlp.toml` and `smoke-b-transformer.toml` are the smoke configs of flow A key by key, but for the run's name and the target of the phase "announcements". The transformer's file also sets the memory limit of 5,000 MiB (spec 015, D150). `tests\test_spec018.py` checks this. The target follows D136's rule: a quarter of the entropy of random legal play in the round, rounded to 0.05. Measure that entropy, per phase:

```bat
python -m tarok_train.flowb_report --random-entropy --deals 32000 --seed 3018
```

```bat
python -m tarok_train.train --config src\train\configs\smoke-b-mlp.toml
python -m tarok_train.train --config src\train\configs\smoke-b-transformer.toml
```

**The monitors of the round** (`ppo.round_stats`, logged every update on the engine). They are read from the tokens 146 to 156 of the trained deals. A deal counts once, whatever number of its seats is trained.

| Tag | What it is |
|-----|------------|
| `round/announced_<bonus>` | Share of deals in which the bonus was announced: `trula`, `kralji`, `kralj_ultimo`, `pagat_ultimo`, `valat`. |
| `round/game_<level>` | Share of deals with the game at that level at the end of the round: `none`, `kontra`, `re`, `sub`, `mort`. Each kontra token on the game raises it by one. The five add up to 1. |
| `round/bonus_kontra` | Share of deals with a kontra on any bonus. |
| `reward/abs_mean`, `reward/abs_max`, `reward/share_above_10` | Size of the rewards, over the trained seat-deals (each seat counts). |
| `round/decision_share`, `round/decisions_per_seat_deal` | Trained decisions in the phase "announcements": their share of all trained decisions, and their number per trained seat-deal. |

**The silent opponent.** `--opponent silent-random` plays uniform random legal actions outside the round and "done" at every turn in the round, so it never announces and never says kontra. Random legal play announces a valat in almost every deal of flow B. The result goes to `evaluation-NNNNNN-vs-silent-random.json`. It reports where the interval lies, not "beats random". `--opponent random` is the default and writes `evaluation-NNNNNN.json` as before. Every result file has `opponent_kind`: random, silent-random or checkpoint.

```bat
python -m tarok_train.evaluate --checkpoint src\train\runs\<run folder>\checkpoint-000200.pt --opponent silent-random --deals 2000 --seed 2008
python -m tarok_train.evaluate --checkpoint src\train\runs\<run folder>\checkpoint-000200.pt --opponent silent-random --untrained --deals 2000 --seed 2008
python -m tarok_train.evaluate --checkpoint src\train\runs\<run folder>\checkpoint-000200.pt --opponent src\train\runs\<run folder>\checkpoint-000100.pt --deals 2000 --seed 5151
```

The numbers of the runs (criteria 12 and 14 to 19), with the evaluation files next to their checkpoints:

```bat
python -m tarok_train.flowb_report src\train\runs\<MLP run folder> src\train\runs\<transformer run folder>
```

## The two collections measured (spec 016; cmd, venv active, from the repo root)

`aligned-mlp.toml` and `aligned-transformer.toml` are `smoke-b-mlp.toml` and `smoke-b-transformer.toml` key by key, but for the run's name and `[ppo] collection`. `tests\test_spec016.py` checks this. The rolling runs are the `smoke-b` files again.

Measured on 200 updates, seed 8 (spec 016, Results):

| | MLP rolling | MLP aligned | transformer rolling | transformer aligned |
|---|---|---|---|---|
| decisions played per update | 68,375 | 36,673 | 69,750 | 36,401 |
| share trained on | 48.2% | 91.0% | 48.0% | 91.1% |
| seconds per update, median of 101 to 200 | 1.87 | 1.74 | 9.78 | 7.49 |

The strength of the two modes is in the spec's Results. Later runs of both networks use `collection = "aligned"` (D159); the configs of past runs stay `"rolling"`. Two networks are compared by half the difference of the two one-against-three directions, with its paired interval (D158).

```bat
python -m tarok_train.train --config src\train\configs\smoke-b-mlp.toml
python -m tarok_train.train --config src\train\configs\aligned-mlp.toml
python -m tarok_train.train --config src\train\configs\smoke-b-transformer.toml
python -m tarok_train.train --config src\train\configs\aligned-transformer.toml
```

The strength of the two checkpoints of update 200, one seat against three, both ways (criterion 19):

```bat
python -m tarok_train.evaluate --checkpoint src\train\runs\<aligned run folder>\checkpoint-000200.pt --opponent src\train\runs\<rolling run folder>\checkpoint-000200.pt --deals 2000 --seed 5151
python -m tarok_train.evaluate --checkpoint src\train\runs\<rolling run folder>\checkpoint-000200.pt --opponent src\train\runs\<aligned run folder>\checkpoint-000200.pt --deals 2000 --seed 5151
```

The numbers of criteria 15 to 19, from the run folders and the evaluation files:

```bat
python -m tarok_train.aligned_report src\train\runs\<rolling MLP> src\train\runs\<aligned MLP> src\train\runs\<rolling transformer> src\train\runs\<aligned transformer>
```

## The first full training run (spec 012; cmd, venv active, from the repo root)

`full-c-mlp.toml` and `full-c-transformer.toml` are the `check-c` configs key by key but for five keys of `[run]`: name, seed (12), updates (3,000), `checkpoint_every` (100) and `time_limit_minutes` (720). The `-s2` files are the second seed (13). `tests\test_spec012.py` checks this. Wait for three free GPU readings before each start. A run that stops goes on with `--resume` from its last checkpoint.

```bat
python -m tarok_train.train --config src\train\configs\full-c-mlp.toml
python -m tarok_train.train --config src\train\configs\full-c-transformer.toml
python -m tarok_train.train --resume src\train\runs\<run folder>\checkpoint-001200.pt
```

The run log, with the monitors at update 1, every 500th and the last:

```bat
python -m tarok_train.full_report src\train\runs\<run folder>
```

The eight seatings (D25) against the rule bot, a fixed bot or another checkpoint. h, half the difference of the two one-against-three directions, decides (D158). The file is `match-<updates>-vs-<opponent>-s<seed>-d<deals>.json` next to the checkpoint:

```bat
python -m tarok_train.evaluate --checkpoint src\train\runs\<run folder>\checkpoint-003000.pt --seatings 8 --opponent rule-v0 --deals 10000 --seed 12100 --records 100
python -m tarok_train.evaluate --checkpoint src\train\runs\<transformer folder>\checkpoint-003000.pt --seatings 8 --opponent src\train\runs\<MLP folder>\checkpoint-003000.pt --deals 10000 --seed 12400
```

The command line always takes a checkpoint as A. In Python, `evaluate.match()` also plays a bot against a bot: with one chunk (`tables` at least `deals`) and the arena's seed, the deals, the random bots' draws, the entries and the rewards are those of the Rust arena of spec 011 to the digit, and its statistics agree within 1e-12 (criterion 6).

## The weight export and the golden check (spec 020; cmd, venv active, from the repo root)

A release: the actor in f16, the golden check on 10,000 states (needs cargo), the play check of D186 (the f16-rounded network against the original, 10,000 deals in eight seatings, on the GPU when there is one), the draft `MODEL.md`. A failed check writes no `MODEL.md` and exits with 1:

```bat
python -m tarok_train.export --checkpoint src\train\runs\<run folder>\checkpoint-006000.pt --out models\tarok-c1 --name tarok-c1
```

Golden files for the Rust and WASM tests (`TAROK_GOLDEN_DIR`), from a seeded random network of full size or a release:

```bat
python -m tarok_train.golden --random transformer --states 1000 --games 1000 --out <folder>\transformer
python -m tarok_train.golden --weights models\tarok-c1\model.safetensors --states 1000 --out <folder>\release
```

