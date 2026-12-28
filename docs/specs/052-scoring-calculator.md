# 052 — Scoring calculator

Status: **done** (2026-12-28; approved the same day, D374).

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

At a real table: enter what happened, get what each player writes. No cards are entered.

## Why

D39: the scoring calculator is T1. The adviser scores a deal only when every card was entered.

## Readings (Claude's, to be confirmed)

1. The input is what players count at the table: the contract, who played, the partner, the card points of the declarer's side (or of each player in klop), the bonuses, the announcements, the kontras, the lost mond, the radelci.
2. The engine scores tricks and piles, not such a summary. Changing the engine would force a rebuild of the training module in the middle of the agent work. So the calculator is its own function in the app's Rust crate and is held to the engine by a test.
3. The rules are those chosen on "Pravila igre".
4. Impossible input cannot be chosen where one rule forbids it. What is left over is refused with one line.

## Acceptance criteria

1. "Računalo" opens from Home and from Svetovalec. It works without the model and offline.
2. For 10,000 finished random deals per preset, and 10,000 under random rule sets, the summary of the deal gives the same entries, parts and radelci as the engine, for every contract.
3. Hand-written deals of the engine's tests, at least ten, give their known scores.
4. The form shows only what the contract needs: no partner in a solo contract, no bonuses in klop and berač, four point fields in klop.
5. The points of the two sides add up to 70 on the screen. In klop the last field fills itself. A win with 35 points and a card (S24) can be marked.
6. The result shows the four entries with the same lines as the result sheet, and the radelci after the deal.
7. "Nova igra" clears the form and keeps names, rules and radelci. "Dodaj v zapis" keeps a running table of the evening: a row per deal, totals, one deletion step back. The table survives a reload and can be cleared.
8. The labels say plainly what is meant, for a player who does not know the app. Every field is reachable by keyboard.
9. Tests before the code, look tests as in spec 035, all suites green, a separate review pass, CI green.

## Out of scope

- The rules arbiter and the export of a score sheet (T2).
- Corrections of an earlier row other than deleting the last one.

## Results (2026-12-28, parallel session, claude-opus-5-6)

| Criterion | Result |
|---|---|
| 1 | "Računalo" on Home, on the setup sheet and in the menu of Svetovalec; `#/racunalo`. Offline: `tests/e2e/calculator.spec.ts`. |
| 2, 3 | `engine-wasm/src/calculator.rs`, `tests/calculator.rs`: 10,000 deals of each preset and 10,000 under random rules, and 18 deals worked out by hand. |
| 4, 5 | `lib/calculator.ts`, `components/calculator/`; `tests/unit/calculator-lib.test.ts`, `calculator-view.test.ts`. |
| 6 | `components/table/SeatLines.vue`, shared with the result sheet. |
| 7 | `stores/calculator.ts`, `components/calculator/EveningTable.vue`; `tarok.calculator` in localStorage. |
| 8 | `tests/e2e/calculator.spec.ts` goes over every field with the keyboard. |
| 9 | A separate review pass over the Rust part and one over the app part, their findings fixed. Screenshots in `docs/design/app-052/`. Suites: in `docs/progress.md`. |

As built, where the text left it open:

- Three piles of a klop that sum to 69 do not fill the fourth. Each may have lost a third by rounding, so the fourth player may have no trick at all. The page asks.
- 70 points for one side are refused with the hint to mark a valat. In solo brez the declarer can have 68 at most, because the talon counts for the opponents.
- The rows of the evening hold finished entries. Another rule set later in the evening does not change them.
- "Dodaj v zapis" adds the deal that stands on the form, also when the engine has not answered yet.
