# 034 — training improvements before the bigger networks

Status: **approved** (2026-12-09, D233 to D238); built 2026-12-09; the 6 × 256 run done and evaluated 2026-12-10 (it loses to `tarok-c2`; not released). Rule share 10% (D234), learning rate down to a tenth over the last third (D235), `tarok-c1`'s entropy targets (D236), search in play later (D237). The form of suit symmetry is Claude's to pick (D238).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

The next training runs, starting with the 6 × 256 transformer (D228), include three improvements of D214: suit symmetry, `rule-v0` in the opponent pool, and learning-rate decay (D229). The failed-claim penalty of spec 032 is already in every run.

## Why

- The user, 2026-12-09: "Build all of the improvements first so they are included in the next trainings, i agree with the rest" (D229).
- D214 chose all five items of Batch 39 F. Items 2 to 4 change training and are not built. Item 1 (search in play) changes play only. Item 5 (longer training of 4 × 256) was the fine-tune of spec 032.

## What exists (checked in the code, 2026-12-09)

- `src/train/tarok_train/train.py`: Adam at a fixed `learning_rate` (3e-4); no schedule. A deal gets frozen seats with probability `past_share` (0.2), 1 to `max_frozen_seats` (3) of them (`opponents.assign_frozen_seats`); `frozen_net` plays them and they are not trained. The flag array `self.frozen` holds them per table and seat; checkpoints store it.
- `src/train/tarok_env/src/lib.rs`: the class `Bots(kind, tables, seed, letter)` plays `random`, `silent-random` or `rule-v0` for listed tables of an environment. `evaluate.py` uses it in matches.
- `src/engine/src/encode`: tokens carry card ids (talon shown, talon taken, discard shown, play, klop talon); the state features carry the hand; the action slots name cards (discard, play) and suits (king call). `ENCODING_VERSION = 1`, written into every weight file and record and checked when they are read.
- `src/engine/src/card.rs`: within each suit a higher index is a stronger card, for red and black suits alike. So a permutation of the four suits that keeps the index within the suit keeps every rule (checked for strength; the scoring treats suits alike, to be confirmed by test).
- The acting network keeps a token cache across a deal (`cache_initial_tokens`): tokens written earlier in a deal are not encoded again.

## The problem with suit symmetry as drafted in Batch 39

Batch 39 F2 said: "each training deal gets its suits permuted at random". Training deals are already drawn at random, and a random suit permutation of a random deal is just another random deal. So that version adds nothing. Claude's error; the two working forms are open point B.

## Readings (Claude's, to be confirmed)

1. Suit symmetry means a canonical suit order (open point B a). Each seat's view of a deal gets a fixed order of the four suits, computed once from that seat's twelve dealt cards. Every card id and suit in its observations (tokens, state features, mask) is mapped through that order, and its chosen slot is mapped back. The order is fixed for the whole deal, so the token cache stays valid.
2. The key for the order: per suit, the number of the seat's cards, then the bit pattern of its cards in that suit from strongest to weakest, then a hash of the whole hand and the suit to break exact ties. Ties only arise between suits with the same holding, where the order matters only for history. (Changed in the build from "the suit's own index": see Results, "Deviations".)
3. Canonical order is encoding version 2. Version 1 stays readable: `tarok-c1`, `tarok-c2` and records of version 1 play and replay as now. A weight file says its version; the bots, the WASM crate and the app pick the encoding by it.
4. `rule-v0` seats are drawn apart from frozen seats: a deal has either rule seats or frozen seats or neither. Rule seats are not trained and their decisions are not stored.
5. The learning rate decays linearly from `learning_rate` to `learning_rate × final_factor` over the last `decay_share` of the run's `updates`. A run extended with `--resume` and more updates recomputes the schedule from the new total.

## Acceptance criteria

### Suit symmetry (encoding version 2)

1. `src/engine/src/encode`: a `SuitOrder` per seat and deal, from the seat's dealt hand by the key of reading 2. A function maps a card or suit to its canonical form and back.
2. With version 2, every card id and suit in a seat's tokens, state features and mask is in its canonical form, and the env maps the chosen slot back before it steps the engine.
3. `ENCODING_VERSION` becomes 2. The engine encodes either version on request; the training env and new configs use 2. Weight files and records written from now on carry 2. Records and weight files of version 1 still load, replay and play.
4. Tests (`src/engine/tests/suit_order.rs`):
   - two deals that differ only by a suit permutation give the same observations to the matching seats, decision by decision, and the same rewards;
   - the map and its inverse give back every card and every slot;
   - the order is fixed for the whole deal, also after the talon and the discard;
   - for a seat with two suits of the same holding, the order still gives the same observations under a swap of those two suits, up to the history (checked on hand-built deals);
   - 3,000 seeded deals with suits permuted at random: the scores of the four seats are the same as in the original deals.
5. `src/bots/src/net.rs`, `src/app/engine-wasm` and `src/train/tarok_train/export.py` read the version from the weight file and encode with it. `tarok-c1` and `tarok-c2` give bit-for-bit the same actions as before (the existing parity goldens pass unchanged). A version 2 test file passes the golden forward-pass test.

### `rule-v0` in the pool

6. `[opponents] rule_share` (open point C) and `max_rule_seats`. A deal has rule seats with probability `rule_share`, 1 to `max_rule_seats` of them at random seats, drawn apart from frozen seats.
7. A `Bots("rule-v0", …)` instance plays the rule seats from the first update. Their decisions are not stored and not trained; the trained seats' rewards are unchanged in form.
8. Checkpoints store the rule seats; `--resume` goes on with them. `--init-from` starts them fresh.
9. The run log and TensorBoard show `opponents/rule_share` (share of decisions by rule seats).
10. Tests (`src/train/tests/test_spec034.py`): the share of deals with rule seats over 10,000 draws is within 1 point of `rule_share`; no deal has both kinds; rule seats' actions equal `Bots("rule-v0")` on the same views; their decisions are not in the batch; a resumed run keeps them.

### Learning-rate decay

11. `[ppo] lr_decay_share` and `lr_final_factor` (open point D). Before the last share of `updates` the rate is `learning_rate`; then it falls linearly to `learning_rate × lr_final_factor` at the last update.
12. The run log and TensorBoard show `ppo/learning_rate`. Checkpoints keep the schedule's inputs; `--resume` with more updates recomputes it from the new total.
13. Tests: the rate at updates 1, 2,000, 2,001, 2,500 and 3,000 of a 3,000-update run with share 1/3 and factor 0.1; the rate after a resume to more updates; a config without the keys keeps the rate fixed.

### The config and the check run

14. `src/train/configs/full-c-6x256.toml`: `full-c-transformer.toml` with `layers = 6`, the three improvements on, and the entropy targets of open point E. Every changed key names its decision in a comment.
15. A CPU test with the mock environment runs two updates of the config, with all three improvements on.
16. On the GPU, after this spec is built: the memory trial of D231 is the check run: 20 updates of the config. It shows the peak memory, the time per update, rule seats played, the learning rate and 0 illegal actions. Then the 3,000-update run (D230), whose yes the user gave in Batch 43.

### All parts

17. `docs/encoding.md` describes version 2. `docs/architecture.md` names the three improvements.
18. Planted faults, each caught by a named test: the suit map not inverted on the slot; a rule seat's decision stored; the rate decaying from the first update.
19. A separate Opus review pass over the diff before each commit.

## Open points (Batch 44)

- A. Approve the criteria.
- B. The form of suit symmetry.
- C. The share of `rule-v0`.
- D. The learning-rate schedule.
- E. The entropy targets of the run.
- F. Search in play (D214 item 1).

## Results

### The king-call bias (measured before the build)

The user saw `tarok-c1` call the king of pik nearly always (2026-12-09). Measured on 4,000 deals (seed 34000) under `likely-before-play`, with the bots crate's ignored tests in `src/bots/tests/king_calls.rs`:

| | `tarok-c1` | `tarok-c2` |
|---|---|---|
| Calls of the king of pik | 86.5% | 98.8% |
| Calls of the other three kings | 13.5% | 1.2% |
| Permuted deal: the permuted king called | 38.5% | 35.4% |
| Mean total variation, original vs permuted | 0.566 | 0.634 |

`tarok-c1` made 2,386 king calls: srce 13.0%, križ 0.5%, karo none. "Permuted deal": the whole deal with its suits permuted, on the 1,560 deals of `tarok-c1` with the same declarer and contract. A suit-blind network would call the permuted king every time; `tarok-c1` does so in 38.5% of the deals. In 56% of `tarok-c1`'s calls another legal king had a suit of the same length. So the habit is a real-suit preference, not a reading of the hand. The fine-tune made it stronger.

The cost of the habit cannot be read from a patch at play time. A bot that averages `tarok-c1`'s king probabilities over the 24 permutations of its own hand ("suit-fair king call") lost to plain `tarok-c1`: 4,000 deals × 8 seatings, seed 34100, −0.99 points per deal (interval −1.36 to −0.63). The network's play after the call is tuned to its own calls (for example, what its partners expect). A fix belongs in training.

### Research (what was checked, what is inferred)

- Checked: SLAP (arXiv 2301.04746) maps symmetric board positions to one canonical form before the network. Its abstract reports faster learning than data augmentation (about 8× fewer samples in Gomoku). Stebbing (ICGA 2009) treats suit-equivalent poker hands as one.
- Not found: a published suit permutation for Mahjong or card-game agents such as Suphx.
- Inferred: augmentation of random deals adds nothing here (a permuted random deal is another random deal). A canonical order removes the real suit from the input, so no real suit can be preferred, and every deal teaches all four suits at once.

### The choice (D238, Claude's)

The canonical order of readings 1 to 3, built as encoding version 2. The engine keeps writing version 1 and reports each row's order. A version 2 network maps its rows and its outputs through tables the engine exports. So version 1 and version 2 networks can sit at one table (matches against `tarok-c1`). Details in `docs/encoding.md` section 9a.

### Deviations from the criteria

- Reading 2, the tie-break: a hash of the whole hand and the suit, not the suit's index. An index would prefer srce over križ every time two suits are held the same way (two voids, say), and a void suit's king is a common call. Over random hands each tied suit now comes first half the time (engine test `c01_a_tie_prefers_no_real_suit`).
- Criterion 3: the engine's `ENCODING_VERSION` stays 1 and names the arrays it writes; `CANONICAL_VERSION = 2` names the mapping. A run picks its version with `[model] encoding_version` (1 in every older config, 2 in `full-c-6x256.toml`). Checkpoints and weight files carry the run's version. Game records stay version 1: they hold actions, not observations, and replay the same.
- Criterion 5: the WASM crate reads the version and refuses version 2 with a message. The app keeps `tarok-c1` (D227); mapping in the app is built when a version 2 network goes into it.
- Criterion 13, "a config without the keys": the code has no defaults, so every config has the keys, set to off. A checkpoint from before the spec reads them as off (`LATER_KEYS`).
- The bot of a version 2 network chooses in its own order and maps the choice back. So a deal and its suit-permuted twin get the same choices, draws and ties included, when no seat holds two suits the same way (bots test `s034_a_version_2_bot_sees_a_permuted_deal_the_same_way`, on such deals).
- Not built: `tarok_train/signals.py` still refuses a version 2 weight file. The signals of a version 2 release need the mapping there too (review finding).

### The build (2026-12-09)

| Criterion | Met by |
|---|---|
| 1, 2, 4 | `src/engine/src/encode/suits.rs`; engine tests `tests/suit_order.rs` (11): permuted deals give equal observations and scores, 3,000 permuted deals score the same, the map and its inverse, the order fixed through the deal (6,000 deals), the swap of a tied pair, the key, ties without a real-suit preference, the tables equal the mapping, the env's order per row |
| 3 | `[model] encoding_version`; checkpoints and weight files carry it; version 1 files load as before; `forward.rs` `s034_encoding_versions_1_and_2_load`; Python `test_c3_*` (a version 2 run on the engine, alone and with rule seats and the aligned collection) |
| 5 | bots `tests/suit_order.rs` (2): a version 2 bot on permuted deals, a version 1 bot unchanged bit for bit; the export writes the checkpoint's version; WASM refuses version 2 |
| 6 to 10 | `opponents.assign_seats`, the trainer; `test_spec034.py` c6 to c10 |
| 11 to 13 | `learning_rate_at`; `test_spec034.py` c11 to c13 |
| 14, 15 | `full-c-6x256.toml`; c14, c15 |
| 17 | `docs/encoding.md` section 9a; `docs/architecture.md` |
| 18 | Four planted faults, each caught: the slot not mapped back in the trainer (two `test_c3_*` fail on the engine's illegal action) and in `suits.py` (`test_c2_canonical_rows_map_back_to_legal_real_slots`); a rule seat's decision stored (`test_c7_rule_seats_play_the_bot_and_are_not_stored`); the rate decaying from update 1 (`test_c13_the_rate_is_fixed_then_falls_linearly_to_the_final_factor`) |
| 19 | One Opus review pass: no bug. Its points were taken: a test of version 2 with rule seats and the aligned collection on the engine, a cheaper order index, a check that a checkpoint's config and version agree, three doc fixes. Not built: `signals.py` for version 2 (above). |

- Tests: Python `not slow` 498 of 499 (spec 012 c14 fails as before this spec); spec 034 Python 20; engine and bots suites pass; clippy clean.
- Older tests changed: four used encoding version 2 as "an unknown version" and now use 3; two list the observation keys and now include `suit_order`; spec 016's comparison with the code before it takes the two new log tags at their off values, and every old number still matches.
- `tarok-c2` released in `models/` (D226): the export's golden check and play check passed.

### The 6 × 256 run (2026-12-09 to 2026-12-10)

Run `src/train/runs/full-c-6x256-transformer-20261209-123637`, config `full-c-6x256.toml`, engine 0.5.1, CUDA. It ran in three parts: from the start at 12:36; resumed from checkpoint 1,200 at 16:47 after an interruption; paused by the user and resumed from checkpoint 2,100 on 2026-12-10 at 00:53. The trainer ignores Ctrl-C, so the pause closed its terminal; the work since the last checkpoint was lost and done again.

- 3,000 updates, 34.2 million decisions played, 0 illegal actions, peak GPU memory 3,419 MiB (4,896 MiB reserved).
- Export: the f32 golden check passed; the f16 check failed (largest relative error 0.00237 against the limit 2e-3, D187), so the export removed the file. The evaluation used the f32 export, made with `--no-golden` after its f32 check had passed. Not released.

**Matches** (`src/bots/results/s034-6x256-matches.sh`, the arena, `--a-choice likely-before-play`, 10,000 deals × 8 seatings; h is the paired half-difference, × 50 for points per deal):

| Against | Seed | h | 95% interval | Points per deal |
|---|---|---|---|---|
| `tarok-c2` | 34400 | −0.096 | −0.104 to −0.088 | −4.8 |
| `tarok-c1` | 32400 | −0.096 | −0.103 to −0.089 | −4.8 |
| `rule-v0` | 32100 | +0.039 | +0.035 to +0.044 | +2.0 |

For comparison, on the same seed against `rule-v0`: `tarok-c1` +0.094 (+4.7 points), `tarok-c2` (the fine-tune) +0.087 (+4.3 points; spec 032).

**Why it loses: the bidding.** Against `tarok-c2` the 6 × 256 net is declarer in 18.6% of deals, `tarok-c2` in 81%. `tarok-c2` plays solo tri in 21% of deals and wins 80% of them; the 6 × 256 net never plays it as declarer in any of the three matches. Its training log: after an early spike (up to 29% near update 44), solo tri stays at about 1% of deals or less from update 250 to 3,000; ena ends at 88% with a pass share of 55%. `tarok-c1`'s training log (`full-c-transformer-20261201-160545`) has the same early spike, then takes up solo tri near update 1,250 to 1,300, plays it in 30% to 45% of deals up to update 3,000 and in about half after. So in 3,000 updates the 6 × 256 run did not take up solo tri. Inferred, not tested: the learning-rate decay over the last third (D235) may have made a late take-up less likely. Which of the spec's changes causes it is not known.

**King calls** (`king_calls.rs`, 4,000 deals, seed 34000): srce 25.6%, karo 25.1%, pik 25.2%, križ 24.1% (`tarok-c1` 86.5% pik, `tarok-c2` 98.8% pik). On the suit-permuted deal the permuted king is called in 96.0%. Suit symmetry works as built.

**Claims** (`claims_measure.rs`, all four seats, 3,000 deals, seed 37000):

| Mode | Opponent trula (failed) | Opponent kralji (failed) | Declarer's side trula (failed) | Declarer's side kralji (failed) | Points from failed opponent claims |
|---|---|---|---|---|---|
| draw | 46 (38) | 41 (39) | 440 (222) | 203 (161) | 5,720 |
| likely-before-play | 1 (0) | 0 (0) | 143 (14) | 0 (0) | 0 |
| likely-everywhere | 1 (0) | 0 (0) | 143 (23) | 0 (0) | 0 |

Drawn from the policy it claims far more than the fine-tune of spec 032 (opponents 87 claims against 22). Under `likely-before-play`, which the app plays, the claims are as few as `tarok-c2`'s.

### The check run (D249, 2026-12-10 to 2026-12-11)

Run `src/train/runs/check-c-4x256-improved-transformer-20261210-195930`, config `check-c-4x256-improved.toml`: the 6 × 256 config with 4 layers. It started at 19:59 and stopped at update 2,540 of 3,000 at about 02:29 on 11 Dec. The cause was not seen: the terminal tab held only a new prompt when it was read at 12:50. Its last checkpoint is 2,500. Evaluated as the 6 × 256 run, on the f32 export of checkpoint 2,500 made with `--no-golden` (the golden check was not run). Script `src/bots/results/s034-check-c-matches.sh`.

**Solo tri in training** (`deals/contract_solo_tri`, mean per 250 updates): under 3% to update 1,000, then 24% at 1,000 to 1,250, 49% at 1,500 to 1,750, 62% at 2,000 to 2,250, 73% at 2,250 to 2,500 (87% in the last 41 updates, after the evaluated checkpoint). So the 4 × 256 run took up solo tri near update 1,000, as `tarok-c1` did near 1,250, and kept raising it.

**Matches** (10,000 deals × 8 seatings, both sides `likely-before-play`, the seeds of the 6 × 256 evaluation):

| Against | Seed | h | 95% interval | Points per deal | 6 × 256 run |
|---|---|---|---|---|---|
| `tarok-c2` | 34400 | −0.116 | −0.126 to −0.106 | −5.8 | −4.8 |
| `tarok-c1` | 32400 | −0.110 | −0.118 to −0.101 | −5.5 | −4.8 |
| `rule-v0` | 32100 | +0.028 | +0.023 to +0.034 | +1.4 | +2.0 |

**Where it loses.** Against `tarok-c2` it plays solo tri as declarer in 32% of deal-plays and wins 73.5% of them; `tarok-c2` plays solo tri in 20% and wins 81%. It almost never plays ena (1%; `tarok-c2` 46%). It is declarer in 34% of deal-plays, `tarok-c2` in 66%. Against `rule-v0` it plays solo tri in 51% and wins 67.5%. (Declarer wins count a positive paper entry, read from the deals files.)

The loss split by who declared and the contract, in points per deal (they add up to h × 50; split by the review pass, the pattern checked again by the main session):

| Deal-plays where | Check run 4 × 256 | 6 × 256 run |
|---|---|---|
| the net declares solo tri | +4.4 | (never) |
| `tarok-c2` declares solo tri | −5.6 | −5.5 |
| `tarok-c2` declares ena | −4.6 | −0.9 |

So its own solo tri bids win it points. The extra loss is where `tarok-c2` plays ena: `tarok-c2` wins its ena 67% against this net and 62% against the 6 × 256 net. That points to the defence against ena, or to passing too often. The split is by who declared, not a counterfactual. Against `tarok-c1` the split is the same (+4.7 on its own solo tri; −5.8 and −4.2 on `tarok-c1`'s solo tri and ena).

**King calls** (4,000 deals, seed 34000): only 462 deals call a king, since it plays mostly solo. Srce 21.2%, karo 29.7%, pik 24.9%, križ 24.2%; the permuted king is called on the permuted deal in 96.1%.

**Claims** (3,000 deals, seed 37000; the test's label still says `tarok-c1`): drawn, opponents claim trula 28 times (25 failed) and kralji 18 (18 failed), 3,400 points to the declarer's side. Under `likely-before-play` the opponents claim nothing.

**Reading.**
- The question set before the run (Batch 46 H, the config's comment): did the size or the improvements cost the solo tri? With the same seed and only the layers changed, the 4 × 256 run took up solo tri. By that reading the size points to the cause of the 6 × 256 run's missing solo tri. One run per size, so chance is not ruled out.
- With the improvements, engine 0.5.1 and this seed, a 4 × 256 net also loses to `tarok-c2`, by more. So the size alone does not explain the loss.
- Both nets lose about the same where `tarok-c2` declares solo tri. The check run loses more where `tarok-c2` declares ena.
- Caveat: this net is at 2,500 updates, the 6 × 256 net at 3,000; the learning-rate decay runs over the last third, so they sit at different points of it.
- Not released.

**Earlier checkpoints** (D265; script `src/bots/results/s034-check-c-early.sh`, same seed 34400, f32 exports with `--no-golden`), against `tarok-c2`:

| Checkpoint | h | 95% interval | Points per deal |
|---|---|---|---|
| 1,500 | −0.213 | −0.224 to −0.202 | −10.7 |
| 2,000 | −0.145 | −0.156 to −0.134 | −7.2 |
| 2,500 | −0.116 | −0.126 to −0.106 | −5.8 |

The net grew stronger while solo tri rose; it was still improving when the run stopped. No checkpoint is worth keeping. No new run (D264).

