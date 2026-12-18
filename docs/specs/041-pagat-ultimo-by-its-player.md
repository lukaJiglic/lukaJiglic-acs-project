# 041 — Pagat ultimo is written by its player only

Status: **approved** 2026-12-16 (D330); built. P7 is confirmed (D340): a stored rule set of the user's own takes the new rule.

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

The score sheet of the Default rules follows the user's table: pagat ultimo is written by the player who played it, and not by their partner (D323).

## As built today

- The declarer and the partner both write ±25 (silent) or ±50 (announced). The opponents write 0 (D118, D141, `src/engine/src/score.rs`).
- An opponent's pagat ultimo is written by the declarer's side with the opposite sign (D203).
- The pagat's side wins the bonus when it takes the last trick, also with another card (D126, D141 4 a).

## Readings (Claude's, to be confirmed in Batch 71)

1. **Player.** "Its player" is the seat that holds and plays the pagat. For an announced pagat ultimo it is the seat that announced it; only the holder can.
2. **An opponent's.** The opponent writes their own plus or minus. The declarer's side writes nothing for it. This changes D203 for the pagat only.
3. **Lost.** The same player writes the minus. Nobody else writes anything.
4. **When it is won** does not change: the player's side takes the last trick, also with another card (D126).
5. **Kontra** multiplies the player's entry, as it does today.
6. **Radelc.** The declarer's radelc doubles the entry when the declarer or the partner wrote it, as today. An opponent's entry is not doubled.
7. **Other bonuses** stay with the side: trula, kralji, kralj ultimo and valat. A valat still removes pagat ultimo.
8. **S26 b** (the partner writes half): the bonus is left out of the halving, like the mondfang.
9. **The other presets** keep the side rule. So the rule becomes a switch with the values "side" and "player"; its number is the next free one in `docs/planning/rule-switches.md`.

## Acceptance criteria

1. Scenario tests written by hand before the code, for silent and announced, won and lost, with the pagat at the declarer, the partner and an opponent. Each names the entry of all four seats.
2. Tests for kontra, radelc, S26 b, a valat, the failed-claim penalty of training (it stays with the announcer) and a trick taken by the partner's other card.
3. The second scorer of the tests, written apart from the engine's, agrees on 10,000 random deals under each value of the switch.
4. Under "side" every score of the recorded games stays as it is.
5. The Default has "player". A stored session from before keeps the rules it was played with.
6. The result view shows pagat ultimo in the row of its player only. The review, the adviser and the session table show the same numbers.
7. The rule text in the app says who writes it.
8. The reward parts of a seat still add up to its entry, and the encoding's input does not change.
9. All suites, a separate review and a green CI.

## Results (2026-12-16)

| Criterion | Result |
|---|---|
| 1 | 13 cases written by hand before the code, `src/engine/tests/pagat_ultimo_player.rs`. Each names all four entries. |
| 2 | In the same file. The failed-claim penalty of training stays with the announcer and costs the amount they wrote. |
| 3 | The second scorer agrees on 10,000 random deals under each value. They hold 590 announced and 23 silent pagat ultimos, so the hand-written cases carry the silent one. |
| 4 | The recorded game of engine 0.6.0 is kept (`record_seed_42_engine_060.json`) and scores the same. |
| 5 | The Default is S41 b. A record or a session of before reads as the side's rule. The chosen rules of the app: pagat.com, Majority and Tarok.net stay as they are; the Default and a set of the user's own take the new rule (P7). Native and store tests, with three more deals played under it. |
| 6 | Six cases on the result sheet: declarer, partner and opponent, won and lost. The line stands with its player only. The review asked the declarer's line whether an opponent's bonus was made; it now asks the announcer's. The adviser and the session table show the engine's entries. |
| 7 | "Pravila igre" has the row "Kdo zapiše pagat ultimo". The row of S16 follows it. |
| 8 | The reward parts add up to the entry in all 10,000 deals; the input did not change. |

Engine version 0.7.0. The switch is S41: a is the side, b the player.

What changes outside the score sheet:

- Every model so far was trained on S41 a, so the app shows "agent ni učen s tem pravilom" at that row.
- The two arena files that a Python test reads were written again on 0.7.0 (`-e070`). Of 1,000 deals 83 and 149 differ.

## Limits

- The networks were trained on the old rule. They know neither who writes the bonus nor the switch. Their bids and announcements stay as they are until the next training (open point D in Batch 71).
- The strength numbers so far were measured with the old rule. They are not compared with numbers under the new one.
