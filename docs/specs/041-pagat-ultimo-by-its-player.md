# 041 — Pagat ultimo is written by its player only

Status: **draft** 2026-12-16, waits for the user (Batch 71). The rule itself is decided (D323). Nothing is built.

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

## Limits

- The networks were trained on the old rule. They know neither who writes the bonus nor the switch. Their bids and announcements stay as they are until the next training (open point D in Batch 71).
- The strength numbers so far were measured with the old rule. They are not compared with numbers under the new one.
