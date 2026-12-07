# 031 — 35 points plus a card wins

Status: **done** (2026-12-07). Approved with Batch 36 (D198 to D202); built the same day. Results below.

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

The declarer's side wins a contract with 35 card points plus a card (D197). Until now the engine scored every count of 35 as a loss.

## Why

- The user, 2026-12-07: "Check how the scoring works when the score is 35 at the end, it should not count as a loss always, there are specific ways to score this." Then, asked which rule: "its 35 plus a card" (D197).
- Sources (research/01 #42; fetched again 2026-12-07): pagat.com needs "at least 36 of the available 70 points" and names the house rule "35 points plus one card (rather than 36 points)". Slovenian Wikipedia: exactly 35 is a loss with no difference. rule-switches.md lists the house rule as S24 b.

## What exists (checked in the code, 2026-12-07)

- `src/engine/src/points.rs`: a pile is counted in thirds of a point (each card is worth 3 × value − 2 thirds; the deck is 210 thirds) and rounded once. A count of 35 is 104, 105 or 106 thirds: two cards left over (34 2/3), none (35), or one (35 1/3).
- `src/engine/src/score.rs`: `POINTS_TO_WIN = 36`. It decides the win in three places: `game_and_difference` (normal contracts, line 223), the `won` flag for radelci (line 438) and solo brez (line 587). The difference is card points minus 35, rounded to 5; at 35 it is 0.
- Klop has its own threshold (S28 b, 35 or more is full) and does not change.
- Tests with 36 written out: `tests/scoring.rs`, `tests/flow_c.rs`, `tests/common/second_scorer.rs`, `tests/common/second_scorer_c.rs`.
- The app shows "won" or "lost" from the engine's `declarerWon` (`ResultView.vue`) and the line "Razlika: {points} − 35 = {exact} → {rounded}" (`review.ts`, `sl.ts`).
- The released network `tarok-c1` was trained with the 36 rule. The network gets no rule input for S24 (a T1 switch, D47).

## Readings (Claude's, to be confirmed)

1. "35 plus a card" means: the declarer's side wins when its pile is 106 thirds or more, that is 35 1/3. In counting by threes that is 35 points with one card left over. With two cards left over the count is also 35, but the exact value is 34 2/3. Then the opponents hold 35 1/3 and the declarer's side loses.
2. The same threshold applies to solo brez, which also wins on card points.
3. A win at 35 scores the game value with a difference of 0. Bonuses, kontra and radelci follow the win as for any other win.

## Acceptance criteria

1. `score.rs` decides a card-point win by `points::thirds(declarer pile) >= 106` in all three places. `POINTS_TO_WIN` is replaced by a thirds constant with a comment that names D197 and S24 b.
2. Scenario tests in a new `tests/thirty_five.rs`, one per case, each with a hand-built pile and contract:
   - 35 1/3 in solo tri: win, +40, difference 0.
   - 35 exactly in solo tri: loss, −40, difference 0.
   - 34 2/3 (counted 35, two cards left over) in solo tri: loss, −40.
   - 35 1/3 in a three with the partner: both partners write +10.
   - 35 1/3 in solo brez: win, +80.
   - 35 1/3 with a radelc: the radelc is cancelled, as for any win (S33 a).
   - 35 1/3 under kontra on the game: +80 for solo tri, difference 0.
   - Klop: a seat with 35 1/3 is still full (−70), unchanged.
3. The old tests that write 36 use the new rule or the thirds constant. The second scorers (`second_scorer.rs`, `second_scorer_c.rs`) apply the new rule on their own, not by calling `score.rs`.
4. `cargo test` in the engine, bots and binding crates passes.
5. The engine version goes to 0.5.0. The Python module and the WASM module are rebuilt. `check_models.py` warns that `tarok-c1` was trained with the older rule. Nothing else fails.
6. The binding exposes the declarer's thirds (or one flag `wonOnACard`) in the result. The app shows one more line on the result sheet when the declarer's side won with 35 1/3: a template such as "35 točk in ena karta → dobljeno". The Slovenian wording is the user's to fix (D16: a template, no generated text).
7. An app unit test renders that line for a 35 1/3 result and not for 35 or 34 2/3.
8. Over 20,000 self-play deals of `rule-v0` at seed base 31000, the count of deals whose result changes under the new rule, with the contract, written to the spec's Results.
9. `rule-switches.md`: S24's default becomes b (D197). research/01 #42 notes the decision.
10. `docs/architecture.md` names the thirds threshold.
11. Planted faults, each caught by a named test: the threshold at 105 thirds; the threshold left at 36 points in solo brez; the radelc flag left at 36 points.
12. A separate Opus review pass over the diff before the commit.

## Not in this spec

- Retraining the network. The open point C asks whether to measure the effect first.
- Klop, which keeps S28 b.

## Open points for the user (Batch 36)

| # | Question | Options | Rec. |
|---|---|---|---|
| A | Criteria 1 to 12 and readings 1 to 3 | (a) approve; (b) correct by number | **(a).** Reading 1 is the only exact form of "35 plus a card" when piles are counted in threes. |
| B | Number and order | (a) number 031, built next, before 025; (b) after 030 | **(a).** It is a scoring fault the user found, and it changes what the coach and the review show. Number 031 leaves D196's numbers 025 to 030 as decided. |
| C | The released network | (a) keep `tarok-c1`; criterion 8 shows how many deals change; (b) retrain after this spec | **(a).** The change touches only deals at exactly 35 1/3. A retrain is a long run on the GPU. Criterion 8 gives the number before anyone decides. |

## Results (2026-12-07)

Built in the main session on `main`, claude-opus-5-5. Approved with Batch 36 (D198 to D202).

**What was built.**

- `score.rs`: `POINTS_TO_WIN` (36 points) is replaced by `THIRDS_TO_WIN = 106` and `wins_on_card_points(thirds)`. `game_and_difference` now takes the pile in thirds. The three places that decide a card-point win use it: normal contracts, the radelc's "won" and solo brez. Klop keeps `KLOP_FULL_POINTS = 35`.
- `Score::won_on_a_card()`: true when the declarer's side wins on card points with exactly 106 thirds. False in klop, berač, valat and whenever a valat part is scored.
- Engine 0.5.0. The Python module and the WASM module are rebuilt.
- The binding's `DealResult` has `wonOnACard`. The result sheet shows "35 točk in ena karta → dobljeno" under the declarer's line when it is true. The wording is a template; the user may change it (D16).
- `tools/check_models.py` warns, and does not fail, when a release names another engine version.
- `models/tarok-c1/MODEL.md` notes the change and the count of criterion 8.

**Criteria.**

| # | Met | How |
|---|---|---|
| 1 | yes | `THIRDS_TO_WIN = 106` with a comment naming D197 and S24 b; used in all three places. |
| 2 | yes | `tests/thirty_five.rs`, one test per case. See the note below. |
| 3 | yes | `scoring.rs` passes thirds. Both second scorers use `wins_on_points`: a count of 36 or more, or a count of 35 with `pile.len() % 3 == 1`. That is the same as 106 thirds (thirds = 3 × points − 2 × cards, so thirds mod 3 = cards mod 3), but found without thirds. |
| 4 | yes | Engine 320 tests, bots 60, binding 38. |
| 5 | yes | 0.5.0; both modules rebuilt; `check_models.py` prints a warning for `tarok-c1` and exits 0. |
| 6 | yes | `wonOnACard` in `DealResult` and `types.ts`; the line in `ResultView.vue`; the string `result.onACard` in `sl.ts`. |
| 7 | yes | `tests/unit/thirty-five.test.ts`: the line for 106 thirds, none for 105, 104 or 108. The test counts the pile's thirds itself from the review's pile. |
| 8 | yes | See the table below. |
| 9 | yes | `rule-switches.md` S24: default b since D197. research/01 #42 notes it. |
| 10 | yes | `docs/architecture.md`, engine section. |
| 11 | yes | See the planted faults below. |
| 12 | yes | See "Review of the build". |

**Criterion 2 note.** The criterion says "a hand-built pile". The piles are not written card by card. Each test plays a seeded deal in which A declares the contract; the talon exchange and the play are drawn from the seed. The seeds are the first from 0 whose pile has the wanted thirds (the ignored test `find_seeds` prints them). Each test first checks the pile's thirds with the second scorer's pile, or the tricks in solo brez, then the score. Building twelve forced tricks to an exact third was not worth the work; a pinned seed fixes the pile just as well.

| Case | Seed | Pile | Result |
|---|---|---|---|
| Solo tri | 471 | 106 thirds | won, +40, difference 0 |
| Solo tri | 22 | 105 thirds | lost, −40, difference 0 |
| Solo tri | 742 | 104 thirds | lost, −40, difference 0 |
| Tri with a partner | 219 | 106 thirds | both write +10 |
| Solo brez | 538 | 106 thirds | won, +80 |
| Solo tri, A has a radelc | 471 | 106 thirds | +80, the radelc cancelled (+70), A has none left |
| Solo tri, kontra on the game | 471 | 106 thirds | +80, difference 0 |
| Klop | 105 and 31 | a seat with 106, a seat with 104 | full, −70 |

A further test plays 3,000 seeds in solo tri, tri and solo brez: the declarer wins exactly when its side has 106 thirds or more, and `won_on_a_card` is set exactly at 106.

**Criterion 8: deals that change.** rule-v0 self-play, 20,000 deals, seed base 31000, zero radelci (`src/bots/tests/thirty_five_count.rs`, ignored; run with `cargo test --release --test thirty_five_count -- --ignored --nocapture` in `src\bots`). A deal changes when the declarer's side wins with 106 thirds; under the old rule it lost.

| Contract | Deals | Changed | Declarer's gain per changed deal |
|---|---|---|---|
| Tri | 1,158 | 5 | +20 |
| Dve | 6,275 | 37 | +40 |
| Ena | 10,033 | 108 | +60 |
| Solo tri | 679 | 4 | +80 |
| Solo dve | 144 | 2 | +100 |
| Solo ena | 27 | 1 | +120 |
| Klop | 1,684 | 0 | — |
| **All** | **20,000** | **157 (0.79%)** | |

The rule bot did not play solo brez in these deals. The gain is twice the game value: −value becomes +value.

**Golden files.** The binding's `parity.json`: one of 1,000 rule deals changed, deal 753 (ena), entries −30 → +30 for the declarer and the partner. `net-parity.json` changed only its engine version. The engine's `record_seed_42.json` changed only its engine version.

**Criterion 11: planted faults.** Each was put into `score.rs`, the whole engine suite was run with `--no-fail-fast`, then the code was restored.

| Fault | Caught by (among others) |
|---|---|
| Threshold at 105 thirds | `c01_the_threshold_is_106_thirds`, `c02_solo_tri_with_35_exactly_loses_40`, `c30_declarer_wins_with_35_plus_a_card`, 13 tests in all |
| Solo brez left at 36 points | `c02_solo_brez_with_35_and_a_third_wins_80`, `c02_won_on_a_card_only_at_106_thirds`, `second_scorer_agrees_on_flow_c` |
| The radelc's "won" left at 36 points | `c02_a_win_at_35_and_a_third_cancels_a_radelc` and four other tests of `thirty_five.rs`, `second_scorer_agrees_on_flow_c` |

Three wrong conditions for the app line were also planted (always shown; shown on any win; shown at a count of 35). The app test failed for each.

**Found on the way.** `signals.py` (spec 024) refuses a weight file of another engine version, so it no longer runs on `tarok-c1` with engine 0.5.0. `evaluate.py` needs `--other-engine` for the checkpoints of `tarok-c1`. Neither was changed. The app and the arena play `tarok-c1` as before.

**Suites.**

- `cargo test` in `src/engine`: 320 pass. `cargo fmt --check` and `cargo clippy --all-targets -D warnings`: clean.
- `src/bots`: 60 pass; fmt and clippy clean. `src/app/engine-wasm`: 38 pass.
- App: vitest 178 pass, 2 skipped (21 files); `vue-tsc`, eslint and the style check clean.
- Python (`pytest -m "not slow and not machine"` in `src	rain`, as CI): 466 pass after the fix below. Tool tests 99 pass. `check_skeleton.py`: 10 of 10.

**Found after the review.** Two tests of spec 012 compare a Python match with the arena files of spec 011 (`rule-v0-vs-random-1101`, `rule-v0-vs-silent-random-1102`). Those files were written on engine 0.4.0; under 0.5.0, 4 and 5 of 8,000 seatings score differently. The old files stay as spec 011's record. The arena was run again on 0.5.0 into files with `-e050` in the name (h 26.909 and 6.349, as before to three decimals). The test reads those and checks that their engine version is the installed one.
- `python tools\check_models.py`: one warning for `tarok-c1`, exit 0.

**Review of the build.** A separate Opus review pass over the diff ran the suites, clippy and the count again (157 of 20,000), compared the golden files as JSON, and proved the second scorers' rule equal to 106 thirds. It found nine points; all were worked in.

| # | Finding | Done |
|---|---|---|
| 1 | `cargo fmt --check` failed in the engine and the bots (CI runs it). | `cargo fmt` in both. |
| 2 | Section 7 of `rule-switches.md` (the Default preset) had no S24 row, so S24 read as a. | Row added: S24 b. |
| 3 | The decision was written into research/01's column for the official rule. | Moved to the "options seen" cell; the official column says 36 again. |
| 4 | `flow_c.rs` still tested solo brez against 36 points. | Now against `THIRDS_TO_WIN` on the declarer's tricks. |
| 5 | The spec had no status change and no Results. | This section. |
| 6 | Criterion 2's seeded piles needed to be stated. | "Criterion 2 note" above. |
| 7 | A comment in `scoring.rs` claimed "no card left over" without a check. | Reworded; the second scorer's rule decides. |
| 8 | The new `check_models` test compared with the installed module's version. | It reads the version from `Cargo.toml` as the tool does. |
| 9 | `game_and_difference` could overflow above 210 thirds. | `debug_assert!(thirds <= 210)`. |

Still the user's: the Slovenian wording of the line on the result sheet (criterion 6).
