# 023 — The deal record at the end of a deal

Status: **draft** (2026-12-06).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

When a deal ends, the user can check every number on the result sheet against what happened. The sheet shows every trick, who won it and what it was worth. It shows who announced each bonus and who said kontra. It shows the card points and the difference before rounding, then the rounded value the score uses.

## Why

- The user asked for it on 2026-12-06 after the phone test (D194): "At the end of the game there should be more information on the game available, I want to see every hand played and who won it, the exact score at the end, not just rounded to 5, and similar information."
- The user also reported a possible scoring error: "one of the predictions was kings played in a solo 3, and they got a kontra. They did not get all of the kings but got the prediction added to their points in the end." See "The kralji report" below. The engine's scoring of that case is correct in the code; its tests cover the same path. The sheet does not say who announced a bonus, so the line cannot be checked from the sheet. This spec fixes that.
- D16: no LLM text. Every line is a template filled from the engine's data.

## The kralji report (checked in the code, 2026-12-06)

- `src/engine/src/score.rs`, `in_piles`: an announced kralji is +20 for its owner's side when all four kings are in that side's pile, else −20 for the owner's side, times the kontra level. The declarer's side writes it; the opponents write nothing.
- Tests: `scoring_b.rs` c19 (kralji announced by the declarer or by an opponent, made or failed, no kontra) and c27 (kontra on an announced trula, made and lost; on kralji only made). Trula and kralji share one code path (`in_piles`), so the logic is covered. No test has announced kralji, failed, under kontra, and none is a solo tri. Criterion 14 adds that case. The second scorer (`tests/common/second_scorer*.rs`) scores whole random deals apart from the engine and must agree (`assert_scores_agree`).
- Kings cannot be discarded (`talon.rs`). In a solo the packets not taken go to the opponents, unless the declarer takes all twelve tricks, which is the valat branch. So a declarer who announced kralji, got kontra and missed a king always writes a negative kralji part.
- So with the declarer as the announcer, missing a king under kontra gives −40 on the declarer's line. If an **opponent** announced kralji and missed, the declarer's side writes **+40**. The sheet then shows "kralji, napovedano +40" in the declarer's box. It does not say who announced, so it looks as if the declarer was paid for a failed announcement.
- Inferred, not proven: that is what the user saw. The deal is gone (the session keeps only the current deal), so it cannot be replayed. Criteria 6 and 7 make the case checkable on the sheet. Criterion 14 adds a test of exactly the reported case.

## What exists (checked in the code, 2026-12-06)

- `ResultView.vue`: contract, declarer (won or lost), partner, card points of both sides, early-end and valat notes, kontra lines, and per seat the score lines and the entry. Bonus lines say "napovedano" or "tiho", not who.
- `TableView.vue`: a "Zadnji štih" sheet with the last trick only.
- The page already has at the end of a deal: `view.tricks` (leader, four cards, winner, klop gift), `view.events` (bids, contract, king, talon, announcements, kontras with the seat), `result.announced` (the seat that announced each bonus), `result.kontra` (levels), `result.parts`, `result.declarerPoints`, `result.opponentsPoints`, and `result.record`, the JSON record of D59 with the seed and every decision.
- In a contract with a talon, `view.talon` holds all six talon cards from the pick on, with `packetSize` and `takenPacket`.
- Not on the page: the four hands at the start, and the declarer's discards when they were not shown. The worker can rebuild them from the record.
- `SessionInfo.rows` keeps each deal's entries, not its record. A finished deal cannot be opened again.
- Card points (`points::count`) are counted in thirds and rounded once to whole points; that is the usual count and stays. `rounded_difference` (`score.rs`): points − 35, rounded to the nearest 5 (S25 a, D44). 37 gives 0; 38 gives 5. The user asked about this second rounding.

## Readings (decided items this spec applies)

1. **The rule stays.** The score rounds the difference to 5 (S25 a, D44); the network was trained with it. The sheet shows the difference before rounding to 5 next to the rounded one. It does not change the score.
2. **Seat names** as on the table: Ti, Levi, Zgornji, Desni.
3. **Only after the deal.** Nothing here is shown before the deal is over. The other hands are not shown during play.

## In scope

1. The worker returns a "deal review" for a finished deal: built from the record by the engine, so every number comes from the engine.
2. The result sheet gets the review: tricks, bidding and announcements, talon, hands (H), points before rounding.
3. Bonus lines and kontra lines name their seats.
4. With B (a): the review of earlier deals of the session.

## Out of scope

- Any change to the rules or the score.
- Explanations of why a bot played a card (later specs; D16 applies there too).
- Export or share of a deal.

## Acceptance criteria

### The review data

1. The binding has `review(record)`: it replays the record and returns, as JSON: the four starting hands, the talon in its packets, the packet taken, the discards, every event in order with its seat, and every trick with leader, cards in play order with their seats, and winner. Also the card points of each side, and in klop of each seat. With C (a) or (b) also the trick's points.
2. The review of a record equals what the table showed: the tricks equal `view.tricks`, the events equal `view.events`, the entries equal `result.entries`. Tested on 500 seeded deals at each level.
3. A record that does not replay gives an error, not a partial review.

### The sheet

4. **Tricks.** A section "Štihi" lists tricks 1 to 12 (fewer after an early end). Each row: the trick number, the four cards in play order with the seat of each, and the winner. With C (a) or (b) also the trick's points. The winner's card is marked. In klop the talon gift is shown in its trick.
5. **Points.** The card points of both sides, as now, and the difference written out before and after rounding to 5. The cases:
   - Normal contract (tri to solo ena): "36 − 35 = 1 → 0". With a kontra on the game, the factor follows: "38 − 35 = 3 → 5, kontra ×2 = 10". The last number equals the difference part of the score.
   - A valat taken, silent or announced: no difference line; the existing valat note stays.
   - Berač, solo brez, valat as a contract and the T1 contracts: no difference; the declarer's tricks are shown.
   - Klop: each seat's points and the klop rule that decided the entry.
   - A radelc doubles the entry; the sheet says so as now ("radelc ×2"). The difference line shows the value before the doubling.
6. **Announcements.** Each announced bonus has one line: the bonus, the seat that announced it, the kontra level and who said each level, and the result: made or failed, with the fact it was decided on. Trula and kralji: how many of the three or four cards the announcer's side holds. Kralj ultimo and pagat ultimo: the last trick and who won it. Valat: the tricks of the declarer's side.
7. **Score lines.** A bonus line in a seat's box names the announcer: "kralji, napovedal Levi" or "kralji, tiho". The numbers of the lines are unchanged and still add up to the entry (spec 019, criterion 48).
8. **Bidding.** The bids in order with their seats, the contract, the called king, and who was the partner.
9. **Talon.** The six talon cards in their packets, the packet taken, the declarer's discards, and where the other packets went.
10. With H (a): the four starting hands, sorted as the user's hand is.
11. The sheet stays usable on a 360 px wide phone: the sections fold, and "Naslednja igra" stays reachable without scrolling past every section. With D (b): the score lines are open and the other sections folded.
12. Every text is a key in `sl.ts`. No free text (D16).

### Earlier deals (B)

13. With B (a): each row of the session table opens the review of that deal. The records are stored with the session (IndexedDB) and survive a reload. A session from before this spec shows its old rows without a review, and does not fail. A stored record that no longer replays on the current engine (D135) shows its entries and one line: the review is not available for this engine version.

### Tests

14. The reported case, in a deal with no radelci: a solo tri where an opponent announces kralji, the declarer says kontra, and the opponents miss a king. The declarer's box shows "kralji, napovedal …" +40, and the announcement line says the announcer's side failed. The mirror case: the declarer announces, gets kontra and misses: −40. The engine's part: a new test in `src/engine/tests/` (test files only), checked by the second scorer. The sheet's part: a unit test in the app from the same deals.
15. Unit tests for criteria 4 to 10 from written deals, one per section. Snapshot tests are not used for numbers; each number is asserted.
16. Browser test, both browsers: one whole deal at "Pravila", the review opens, every section is present, the trick winners equal the table's tricks.
17. Planted faults, each caught by a named test: a wrong winner in one trick; the difference shown already rounded; an announcer's seat swapped; the review of the previous deal shown for the current one.
18. The suites pass: `cargo test` in the engine and the binding, the app's unit and browser tests, `check_skeleton.py`. The precache stays under 15 MB.

## Checks

- 1 to 3: binding tests in `src/app/engine-wasm/tests`.
- 4 to 12: unit tests of the sheet; criterion 11 in the browser at 360 px.
- 13: unit test with a fake IndexedDB; browser reload test.
- 14 to 18: as written.

## Files expected to change

- `src/app/engine-wasm/src/` (`review`), its tests.
- `src/app/src/engine/` (types, host, worker protocol), `src/app/src/components/table/ResultView.vue`, new review components, `SessionTable.vue` (B), `src/app/src/stores/game.ts`, `src/app/src/lib/storage.ts` (B), `src/app/src/i18n/sl.ts`, `src/app/src/game/result.ts`.
- Tests under `src/app/tests/`.
- Under `src/engine`: one new test file for criterion 14, no source change. No change under `src/bots`. So no retraining. If the fingerprint of `tarok_env` (D130) covers the test files, the module is rebuilt before pytest. The binding builds the review from the engine's public API (`Record::from_json`, replay, `Deal::from_seed`, `talon::packet_cards`, `FullView::discards`, `points`). If something needed is missing, the spec stops and asks.

## Commits

1. `feat(wasm)`: the review from a record, with its tests.
2. `feat(app)`: the review on the result sheet.
3. `feat(app)`: earlier deals (B), if (a).
4. `docs(spec)`: Results, progress, ai-log.

## Open points for the user (Batch 34)

| # | Question | Options | Recommendation |
|---|---|---|---|
| A | Approve criteria 1 to 18 and the three readings? | (a) approve; (b) correct by number | (a) |
| B | Earlier deals of the session | (a) every row of the session table opens its deal's review; (b) only the deal just finished | **(a).** A deal is easy to miss once "Naslednja igra" is tapped. The records are a few KB each. |
| C | Points of each trick | (a) the card points of the trick, exact in thirds shown as whole points and thirds ("4⅓"); (b) only the sum of the card values, without the counting by thirds; (c) no points per trick, only the totals | **(c).** Tarok counts in groups of three cards, so one trick has no whole point value. The side totals and the difference before rounding to 5 are shown. (a) is exact but hard to read. |
| D | Which section is open first | (a) the tricks; (b) the score lines, as now; (c) all folded | **(b).** The score is what most users check first; the tricks are one tap away. |
| H | Show the four starting hands after the deal | (a) yes; (b) no | **(a).** The deal is over, so nothing is hidden any more. It lets the user check every trick and every bonus. |

The criteria are written for the recommendations. Another answer changes criteria 1, 4, 11 or 13 as their text says.

## Verified and inferred

- Checked in the code: the scoring of announced kralji and kontra, the tests named above, the fields the page holds at the end of a deal, the rounding function.
- Inferred: that the user saw an opponent's failed kralji on the declarer's line. Not provable: the deal is not stored.

## Results

Not executed.
