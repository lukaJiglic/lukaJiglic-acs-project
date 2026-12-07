# 031 — 35 points plus a card wins

Status: **draft** (2026-12-07). Waits for the user's approval of criteria 1 to 12 and the open points (Batch 36).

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
