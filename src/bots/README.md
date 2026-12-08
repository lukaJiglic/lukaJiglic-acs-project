# src/bots

The Rust crate `tarok-bots` (spec 011): fixed opponents and a fair way to measure against them.

- `random`: every legal action with the same chance.
- `silent-random`: as `random`, but "done" at every turn of the round of announcements.
- `rule-v0`: the rule bot v0. Its 34 numbered lines are in `docs/specs/011-bots-and-arena.md`, section "Rule bot v0: the heuristics". Each choice names the line that decided it.
- `net`: the released network as a bot (spec 022). It encodes from its `BotView` and draws from the softmax of the masked logits, seeded. Needs `--model PATH` in the arena.
- The arena: seeded deals in the eight seatings of D25, compared by half the paired difference h (D158).

A bot sees a `BotView` only: the public view, its own seat's private view and the legal set. It never gets the game, the deal or another seat's cards. A test scans the sources for this (criterion 4), and a swap test checks it in play (criterion 5).

The crate has its own workspace and reads the engine by path. Since spec 012 the Python binding `tarok_env` compiles the bots in (without the feature `arena`) as `tarok_env.Bots`, and its source fingerprint counts this crate's `Cargo.toml` and `src`. A change here makes the installed module stale: rebuild it with `maturin develop --release` in `src\train\tarok_env`, and never while a GPU run reads it.

## Layout

| File | Holds |
|---|---|
| `src/view.rs` | `BotView`, `Choice`, the trait `Bot`. |
| `src/random.rs` | `Key`, `Letter`, `RandomBot` (`random` and `silent-random`). |
| `src/net.rs` | `Model`, `SeatAgent`, `NetBot`, `NetMaker`; the observation from the views, `exp_neg`, `uniform`, `draw` (spec 022). |
| `src/rule_v0.rs` | `RuleBot`; `strength` (line 1), `is_berac_hand` (line 2), `ceiling` (line 3). |
| `src/arena.rs` | The referee and the tournament: `play_seating`, `play_deal`, `run`, the statistics, the two files and the records. Feature `arena`. |
| `src/bin/arena.rs` | The arena from the command line. |
| `results/` | The summary files of the measured runs, and the deals files of the runs of 1,000 deals. Spec 022's run keeps only its summary. |

## Commands

From `src\bots` in cmd:

```bat
cargo test
cargo test --no-default-features
cargo run --release --bin arena -- --a rule-v0 --b random --deals 1000 --seed 1101 --out results\rule-v0-vs-random-1101
cargo run --release --bin arena -- --a net --b rule-v0 --model ..\..\models\tarok-c1\model.safetensors --deals 10000 --seed 22100 --out results\net-tarok-c1-vs-rule-v0-22100
```

The second line is spec 022's check (criterion 8). It took 16 minutes on 12 threads.

The arena writes `<out>.json` (the summary), `<out>-deals.json` (one row per deal) and `<out>-records\` (the first 10 deals of each seating as game records). An existing file is refused unless `--overwrite` is given. `--threads N` sets the threads; the result does not depend on it.

The feature `arena` is on by default. Without it (`--no-default-features`) the bots build with no thread pool, as a WASM build will need.

## The unit

The reward on paper: (own paper entry − mean of the other three) / 50 (`Rewards::paper_reward`). It holds no failed-claim penalty (spec 032); with no radelci in a match it equals the training reward of engine 0.5.0 and older. Files written before 0.5.1 call it "reward of training". The four rewards of a game add up to zero. a_d is A's mean reward alone in seatings 0 to 3, b_d is B's in seatings 4 to 7. h_d = (a_d − b_d) / 2 decides; A is ahead when the 95% interval of h is wholly above zero.

Do not run the arena during a timed GPU run: it uses every CPU core unless `--threads` says otherwise.
