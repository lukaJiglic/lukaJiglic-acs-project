# 027 — What the choice depends on, and the counterfactual

Status: **approved** (2026-12-22, D361; drafted 2026-12-21). Built on 2026-12-22; criterion 9 met on 2026-12-29.

Tool and model: Claude Code, side session, claude-sonnet-5-6.

## Goal

The explanation panel answers two more questions. Which cards of the hand does the choice depend on? What would have to be different for the agent to play my move? Both are computed from the network on changed hands, and shown only after their checks pass.

## Why

- D16 and D80: the tap layer has the top-3 attributions, the review has the contrast and one counterfactual. Both are T0. D243 keeps T0.
- D83: the demo shows one counterfactual.
- D196 gives 027 the goals G11 and G12. D317 puts it after 029 and 028.
- Spec 025 left both out until a check supports them (SC-04: a layer whose check failed is not shown).

## What exists (checked in the code, 2026-12-21)

- `OneDecision` (spec 025) gives the network's outputs for one seat's view. With a network of encoding version 1 (`tarok-c5`) a changed hand changes only the state token, so the cached history is reused (inferred from the encoding; to be tested). With version 2, or at the king call of a network with home suits, the order of the suits depends on the hand and more is computed again. (Since 2026-12-28 the changed hands of a king call share a cache per order; the numbers are the same.)
- `redraw.rs` draws the hidden cards again from the seat's view and replays the game.
- `play_choice.rs` (spec 040): in card play a search over 128 draws can overrule the network's card. It keeps the loss and its error per legal card.
- D318: no points in card play.
- The panel (`ExplainPanel.vue`), the coach banner, the adviser and the review already call `explain` and `judge`.

## Readings (Claude's, to be confirmed)

1. **A changed hand.** One card `h` of the seat's hand and one card `u` hidden from the seat change places. The hidden cards come from a redraw of the view, never from the real deal. The change is used only if the whole deal replays and every public event stays the same. Cards that all four have seen (the talon packet in the declarer's hand) do not change places.
2. **Attribution** of card `h` to the network's choice `c`: π(c) minus the mean π(c) over 8 valid replacements of `h`. π is taken over the legal actions of the changed state; if `c` is not legal there, it is 0. The card that is the choice itself is not tested.
3. Attribution explains **the network**. In card play it is shown only where the network's card is the agent's card. Where the search changed the card, the panel says so already (T10) and shows no attribution.
4. **The counterfactual** is one changed card after which the agent plays the learner's move `m`. "Agent" means the full choice: in card play the network and the search.
5. Candidates are tried nearest first: the same suit or taroks, then by the distance in rank; other cards after that. Only candidates where the network's most likely action is `m` are run through the full choice, at most 8. The first that gives `m` is shown. If none does, no sentence is shown.
6. The counterfactual is verified before it is shown, so G12 holds by construction. A test checks it apart.
7. The random numbers come from the view's hash, as in the search. The same view gives the same cards and numbers.

## The sentences (draft)

| Id | Where | Condition | Text (draft) |
|---|---|---|---|
| A0 | layer 2, heading | at least one of A1, A2 | "Od česa je odvisna izbira mreže:" |
| A1 | layer 2, up to 3 rows | attribution ≥ 5 points of probability | "Brez karte {h} bi mreža to izbrala redkeje: {p} % namesto {q} %." |
| A2 | layer 2, up to 3 rows | attribution ≤ −5 | "Brez karte {h} bi mreža to izbrala pogosteje: {p} % namesto {q} %." |
| K1 | layer 3 | m ≠ agent's choice | "Tvoja poteza: {m}, mreža ji da {p} %. Agentova: {c}, {q} %." |
| K2 | layer 3, card play | the search ran | "Na {n} razdelitvah skritih kart je bila tvoja karta boljša {b}-krat, agentova {w}-krat." Since spec 044, outside klop and berač: "Na {n} verjetnejših razdelitvah skritih kart, izbranih med {pool}, je bila tvoja karta boljša {b}-krat, agentova {w}-krat." For hands dealt straight from the guess (spec 046): "Na {n} razdelitvah skritih kart, med katerimi so verjetnejše pogostejše, je bila …" |
| K3 | layer 3, before the first card | — | "Po oceni je agentova poteza boljša za {točke}." The count takes the Slovenian form (1 točko, 2 točki, 3 točke, 5 točk), as `explain.points.acc` does. Only if it is above 0; D318 keeps points before the first card |
| C1 | layer 3 | a counterfactual was found | "Če bi namesto karte {h} imel {u}, bi tudi agent izbral tvojo potezo." |

Slovenian texts are drafts for the user to correct (D35).

## Acceptance criteria

### The numbers (`src/bots`)

1. A function takes the seat's view and returns the valid changed hands of reading 1. Test: every one replays; two deals with the same view and other hidden cards give the same list.
2. Attribution by reading 2. Tests: the same view gives the same numbers twice; the card of the choice is not listed; a planted fault that reads the real hidden cards fails the information test.
3. The counterfactual by readings 4, 5 and 7. Test: on 200 seeded decisions, the agent plays `m` on every returned state (100%; G12 asks for at least 95%). A planted fault that skips the verification fails it.
4. `PlayChoice` also reports, for a given card, the draws where it did better and worse than the chosen card. Test against a count made apart.

### The checks (G11)

5. A tool in `src/bots` measures G11 on at least 500 decisions of seeded self-play, seeds not used before:
   - (a) Spearman rank correlation between the attributions of the shipped network and of a network with random weights, per decision, and the mean over decisions. Met if the mean is below 0.3 in size.
   - (b) Deletion: replace the top 1, 2 and 3 attributed cards, with other replacements than the attribution used, and record π(c). Do the same for a random order. Met if the area under the curve is lower for the attribution order, with the whole 95% interval of the difference below 0.
6. **If (a) or (b) is not met, the attribution rows are not shown**, and the Results and the report say so. The counterfactual does not depend on this.
7. The tool also reports: the share of learner-move decisions with a counterfactual, against `rule-v0` as the stand-in learner, per phase.

### The app

8. The WASM crate adds the numbers to `explain`, `explainRecord` and `judge`, computed only when asked: layer 2 opens, or a contrast is shown. Layer 1 is not slower than before.
9. Time: the computation for one decision, times 4, is at most 2 s at p95 over a seeded deal (D189's method). Longer work shows "računam".
10. Layer 2 shows A0 to A2. Layer 3 opens from "Zakaj?" where the learner's move differs from the agent's: in coached play, the adviser and the review. It shows K1 to K3 and C1.
11. No number of points in card play (D318). A test over the audit sample.
12. The template audit (G13) covers the new clauses: 100% on 500 decisions, checked by code written apart. Planted faults: the sign of A1 and A2 swapped; C1 shown without verification; K3 shown in card play.
13. The information rule in the module: two deals that differ only in hidden cards give the same JSON.
14. All suites, the repo checks, a separate review pass, CI green, screenshots at 390 × 800.

## Out of scope

- Attribution over the played cards and the bids. Only the hand changes. A change of history would change what everyone saw.
- Probes of hidden concepts (check D4 of `research/07`). Specs 024 and 025 had put them into 027. The layer's partner head and the counted facts cover what SC-04 names (open point B).
- What-if replay of a deal (T1).
- Any change to the network or its training.

## Files expected to change

`src/bots/src/` (new `attribution.rs`, `play_choice.rs`), a tool in `src/bots/src/bin/`, `src/app/engine-wasm/src/`, `src/app/src/explain/`, `ExplainPanel.vue`, `src/i18n/sl.ts`, tests.

## Open points (Batch 80)

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve criteria 1 to 14, readings 1 to 7 and the sentences as drafts? | (a) approve; (b) correct by number | (a) | They follow D16, D83, D318 and SC-04, and take spec 040's search into account. |
| B | The probes of hidden concepts that specs 024 and 025 left to 027 | (a) not built; (b) built as a further part | (a) | A probe needs new training data and its own check (D4). The partner head and the counted facts already say what SC-04 names. No goal G1 to G19 asks for a probe. |

## Verified and inferred

- Checked in the code: the files named under "What exists".
- Inferred, not measured: the time on a phone; that the network's attributions beat a random order; how often a one-card change gives the learner's move.

## Results (2026-12-22, parallel session, claude-sonnet-5-6)

| Criterion | Result |
|---|---|
| 1 to 4 | Met. `src/bots/tests/attribution.rs`. The information and verification faults are harness checks: the planted code stands beside the function, it is not a changed function. The counterfactual is checked apart, on a new seat: 83 counterfactuals on 200 decisions, all confirmed. One shared cache answers as a new one where the called king moves (`src/attribution.rs`). |
| 5, 6 | Met. `tarok-c6` (2026-12-22): `docs/eval/attribution-tarok-c6.json`, 680 decisions, base seed 270200, Spearman 0.076 ± 0.031, deletion area difference −0.111 ± 0.016. `tarok-c5`: `docs/eval/attribution-tarok-c5.json`: 680 decisions, 48 deals, base seed 270100. Spearman 0.106 ± 0.032 (below 0.3). Deletion area difference −0.103 ± 0.015 (below 0). The rows are shown. |
| 7 | Met. Counterfactual found: bidding 55 of 58, discard 3 of 4, king call 8 of 8, card play 165 of 318, talon 2 of 6. |
| 8 | Met with one difference: a request of its own (`why`, `whyRecord`, `adviserWhy`) instead of new fields. Layer 1 waits for nothing new. |
| 9 | **Met on 2026-12-29** (below). On 2026-12-22 not met: measured on the PC under full load from other work, in WASM: median 0.29 s and p95 1.4 s for the cards; 0.68 s and 3.8 s with the counterfactual; worst 15 s at the king call (42 decisions, seeds 98, 48, 3). Times 4 is far over 2 s. "računam" shows meanwhile. Not measured on a quiet PC or a phone. |
| 10, 11 | Met. Unit tests and `tests/e2e/why.spec.ts`. |
| 12 | Met. 500 decisions, 1,975 clauses of this spec, 0 wrong. The three planted faults are caught. "C1 without verification" is caught as a C1 the answer does not hold; the check itself is criterion 3. |
| 13 | Met. `engine-wasm/tests/why.rs`. |
| 14 | Screenshots in `docs/design/app-027/`. Separate review pass done. Suites and CI: in `docs/progress.md`. |

**Readings used:** the rows are the three largest changes from 5 points on; none where one action is legal or where the search changed the card; a discard of more than one card gets no comparison; the panel sends the agent's choice it already has (D368).

**Known limit.** The numbers are computed in the one engine worker. A move tapped while they run waits for them. The table then says "računam".

**Since D384 (2026-12-23)** the changed hands are judged by the search on likely hands (spec 044). On the 200 decisions of the test of criterion 3 it finds 80 counterfactuals, all confirmed on a new seat. The cards of criteria 5 and 6 are read from the network alone and do not change. The shares of criterion 7 and the block `counterfactual` in `docs/eval/attribution-tarok-c6.json` were counted with the search before D384 and were not counted again.

**After the report (D371):** criterion 9 stays as built. Measure on a quiet PC and the phone, then decide.

**On a quiet PC (2026-12-28, claude-opus-5-6):** `node scripts/time-why.mjs tarok-c6 98 48 3 101 … 110`, 184 decisions of 13 deals, processor load 7 to 9%. The faster forward pass of spec 044 is in it.

| What | Median | p95 | Most | p95 × 4 |
|---|---|---|---|---|
| The cards | 44 ms | 79 ms | 1.2 s | 0.3 s |
| With the counterfactual, the likeliest other move | 83 ms | 736 ms | 1.8 s | 2.9 s |
| With the counterfactual, the least likely other move | 118 ms | 635 ms | 4.2 s | 2.5 s |

So the criterion is met for the cards and not for the counterfactual. The king call takes longest: median 0.9 s for the cards and 1.1 to 2.0 s with the counterfactual (8 decisions). In card play p95 is 61 ms for the cards and 145 to 236 ms with the counterfactual, well inside the limit. The phone is still open.

**The king call after that (the same evening):** the changed hands now share one cache per suit order, with the same bits (a test in `src/bots/src/attribution.rs`). With other work on the PC, 4 king calls before and after: the cards 1.7 s and 0.4 s (median), with the likeliest other move 2.0 s and 0.4 s, with the least likely 2.5 s and 0.6 s. The table above is from before.

**Criterion 9 is met (2026-12-29, 01:35, load 1 to 2%):** the same command and the same 184 decisions.

| What | Median | p95 | Most | p95 × 4 |
|---|---|---|---|---|
| The cards | 52 ms | 89 ms | 0.3 s | 0.4 s |
| With the counterfactual, the likeliest other move | 91 ms | 371 ms | 0.5 s | 1.5 s |
| With the counterfactual, the least likely other move | 143 ms | 415 ms | 1.1 s | 1.7 s |

The king call alone (8 decisions): the cards median 0.3 s; with the counterfactual 0.3 to 0.6 s, most 1.1 s. On its own it would still miss the limit; it is one decision in some of the deals. The phone is still open.
