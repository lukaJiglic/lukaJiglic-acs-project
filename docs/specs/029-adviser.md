# 029 — The adviser: entering a real deal

Status: **approved** 2026-12-16 (D314 to D318). In execution.

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

"Svetovalec": the learner sits at a real table with real cards and enters what happens. At each of their own decisions they first tap what they would do, then see the agent's choice and the difference, then enter what they really did (D3, D17, D104).

## Why

The adviser is in the core (D3) and in T0 (D80, D243). Goals G15 (a full deal end to end) and G16 (entry in at most 6 minutes) depend on it. The demo gives it two minutes (D83).

## What exists

- The table, the action bar and the result sheet of the app (spec 019), the panel (025), the coach's `judge` (026).
- `src/bots/src/redraw.rs` (spec 033): from a seat's view it deals the hidden cards again so that every public event stays legal. It starts from a game whose events are already legal. So it cannot take "West now plays this card" when the stand-in gave that card to North, and it does not model a tarok shown by another declarer (S14 b).
- A test that two deals which differ only in hidden cards give the same answer (spec 026, criterion 7).

## The main problem and its solution

The engine plays a full deal. At a real table the app knows only the learner's 12 cards.

**A stand-in deal.** The app keeps a full deal that fits everything entered so far, with the unknown cards placed at random. The network reads only the learner's view, so every fitting deal gives the same advice. When an entry does not fit (the stand-in gave that card to another seat), the hidden cards are dealt again with the new card in its place, and the entries are replayed. This replay from a list of entries with fixed cards is new work in `src/bots`.

**What an entry says about hidden cards.** Seats that could not follow suit; the duty to beat and the pagat rule in klop and berač; kralj ultimo, and a kontra or re against the game (who holds the called king); pagat ultimo; a shown tarok. A pass, the king call and a claimed trula or kings say nothing.

**When no deal fits**, an entry contradicts earlier ones, for example a seat that showed no hearts now plays one. The search must tell "no deal fits" from "none found yet": today's redraw gives up after 200 tries and says the same for both.

## Readings (Claude's, confirmed with D314)

1. The learner is one seat for the whole deal, at the bottom, as in Play.
2. The stand-in deal is never shown and never stored as if it were true. The record marks it.
3. The advice is the shipped model at T = 0, as the coach (spec 026, reading 8).
4. No stop and no strictness here: the difference is always shown, because the learner has to enter the real move anyway.
5. The thresholds, grades and the rule for rare moves are those of spec 026.
6. A discard another declarer does not show stays unknown. Taroks put down are entered (S14).
7. The deal score needs the cards of all tricks and the declarer's discards. The hidden discards are known at the end: they are the cards nobody played.

## In scope

- The stand-in deal in `src/bots` and `engine-wasm`.
- A record with explicit cards. Today `Record`, `judge_record`, the review and the result rebuild the cards from a seed, and an entered deal has none.
- Radelci: entered at the start, carried through "Nova igra", settled by "Končaj sejo" (D88).
- The screens A-1 to A-8 of SC-03, undo, the stored open entry.
- The deal score, "Nova igra" with the same seats.

## Out of scope

- A score sheet that edits or corrects earlier deals of the evening, the rules arbiter (T2), the scoring calculator (T1).
- Counterfactuals (spec 027).

## Acceptance criteria

### The engine

1. `Adviser` in `engine-wasm` takes the dealer, the rules and the learner's 12 cards. It accepts one entry at a time: a bid, the contract named after the auction, a king, the six talon cards in packet order, a packet, the learner's discards, a shown discard and "no more shown", the raise to barvni valat, an announcement, a kontra, "done" in the announcements, the open hand of odprti berač, the talon card turned up after each of the first six tricks of klop, a card. The seats' radelci are given at the start.
2. After each entry the stand-in deal fits all entries. Test: 1,000 recorded deals are entered card by card from each seat's view. They come from rule-bot and random play and hold every contract, kontra, radelci, S14 a and b, and the S6 switch; every entry is accepted, and at each of that seat's decisions the encoding is equal, bit for bit, to that of the true deal.
3. An entry that no deal fits is refused, and the answer names the entries it contradicts (there may be several). "Not found in time" is a different answer and never reads as a contradiction. Tests for: a void seat that follows suit; a card entered twice; a bid out of turn; a suit that still has cards out while every seat is void in it.
4. For a seat other than the learner the list of possible cards holds every card that could be legal in some fitting deal, and none that was played, shown as a discard, left in the talon, or held or laid away by the learner. The cards of a taken packet and of an open hand stay possible for their owner.
5. Undo steps back one entry, any number of times, and gives the state before that entry.
6. One entry takes at most 100 ms at p95, times 4, over 100 deals.

### Entering

7. A-1 to A-8 as in the screen spec, with the learner's intended move first at each own decision (D17, D104), then the agent's move and the difference, then the real move.
8. The hand grid shows 54 cards at 360 px without sideways scroll. Every target is at least 40 px high.
9. In A-7 the cards of criterion 4 are at full strength and the others are dimmed. A tap on a dimmed card says what it contradicts. The card grid opens on the suit that was led.
10. A contradiction shows which entries do not fit, and offers "Razveljavi" and "Popravi" (open point B).
11. A reload comes back to the same point. Nothing entered is lost.
12. The announcements of another seat need one tap when it says nothing.

### After the deal

13. The deal score equals the engine's on the true deal: tested on the 1,000 deals of criterion 2.
14. The record holds the cards that were seen and a mark that it is an entered deal. `judge_record`, the review and the result read it. "Pregled" opens the review and grades the learner's moves.
15. "Nova igra" keeps the seats and the radelci and moves the deal on. "Končaj sejo" settles the radelci left (D88).

### The whole

16. A Playwright test in both browsers enters one full deal.
17. `docs/manual-tests/029-adviser.md`: one real deal with cards, timed. At most 6 minutes of entry (G16).
18. All suites, the repo checks, a separate review pass, CI green, screenshots at 390 × 800.

## Open points (Batch 67, all answered (a): D314 to D317)

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve criteria 1 to 18 and readings 1 to 7? | (a) approve; (b) correct by number | (a) | They follow D3, D17, D37, D88, D97 and D104. Items B and C change D96 and D104. |
| B | An entry that contradicts an earlier one (D96 says: warn, and it can be kept) | (a) warn and correct; if a rule really was broken at the table, the deal can be ended without a score; (b) keep it, and the advice stops for the rest of the deal; (c) keep it, and loosen the rules in the engine | (a) | No legal deal fits both entries, so the network has nothing to read. Most often one of the two is a typing error. (c) changes the engine. |
| C | The learner's intended move when the agent agrees | (a) it counts as the real move, one tap; (b) always enter the real move | (a) | It saves up to 12 taps per deal. "Razveljavi" corrects it. |
| D | The order of the next app specs | (a) 029 adviser, then 028 lessons, then 027 counterfactual; (b) 027, 028, 029 as in D286 | (a) | G15, G16 and two minutes of the demo (D83) need the adviser. The demo also shows a counterfactual, so 027 is still needed. If time runs out under (a), 027 is what is missing, and D80 and D83 would have to change. |

## Verified and inferred

- A separate review pass (2026-12-15) found six faults in the first draft, corrected above: missing entries (klop's talon cards and others), two wrong tests of the rules, a grid that hid contradictions, no record for an entered deal, no radelci, and too much said about the redraw.
- Checked in the code: the redraw, its rules and its output; `judge` reads the learner's views only.
- Not checked: how long one redraw takes in the browser. The module has no thread pool there.
- Inferred: about 90 taps per deal (screen spec). Not measured.
