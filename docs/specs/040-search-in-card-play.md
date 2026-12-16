# 040 — The agent's cards: the network proposes, redrawn hands decide

Status: **draft** 2026-12-16, waits for the user (Batch 70). A prototype is measured; nothing is in the app.

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

The agent plays its cards better in every role and stops giving points away at random. No training is needed. The bots, "Namig", the coach and the adviser all get the better choice.

## Why

The user, 2026-12-16, after playing the learning mode: the agents are much weaker than expected, mainly when they are not the declarer, and the cards it chose for the user looked random. It is urgent.

## What was found (2026-12-16)

1. **The app is not the cause.** In 30 coached deals all 1,374 bot decisions are the most likely action of `tarok-c1`, computed fresh from the record (the discard sets were not compared).
2. **The model is.** Some spots leave little but the points to decide: the seat plays last, its legal cards are all of one plain suit, none of them takes the trick, and it is public whose side wins it. The points rule there: the highest card to a teammate, the lowest to an opponent. How often `tarok-c1` goes against it, 3,000 deals:

| Spot | `tarok-c1` against the rule | A random card against the rule |
|---|---|---|
| A teammate wins the trick | 58.8% | 56.1% |
| An opponent wins the trick | 28.9% | 50.2% |

   For a teammate's trick that is no better than random. For an opponent's trick it is better than random and still far from good.
3. **`tarok-c4` cures only the second part.** On 3,000 deals of its own play it goes against the rule in 52.5% and 15.3%.
4. **It is not indecision.** In these spots `tarok-c1` gives its first card 78% on average, and `tarok-c4` 88%. But their own estimates of the cards differ by under 0.6 points. For a teammate's trick they are firm and arbitrary. (80 to 160 spots per figure; not checked a second time.) Inferred: a few card points reach the training only at the end of a deal, inside rewards that vary far more.

## The fix, as measured

In card play, with two or more legal cards:

1. **The points rule.** In the spots above, and also where only the seat itself knows the sides: the highest card to a teammate, the lowest to an opponent.
2. **Else the search.** The cards hidden from the seat are dealt again 32 times (`redraw.rs`). Every legal card is played on every draw and `rule-v0` finishes the deal. The card with the best mean + 2 × ln(the network's probability) is played.

Before the first card nothing changes.

The setting was chosen among 13 on other deals. The numbers below are from 3,000 fresh deals (seed 79001): one seat plays with the fix, three without. 95% intervals.

The unit is the project's relative points: the seat's own entry minus the mean of the other three. It is not what the score sheet shows. An opponent's +2.61 is about 3.9 points off the declarer's score, and +0.97 against a lone declarer about 2.9. So the rows cannot be ranked against each other.

| Role of the seat | `tarok-c1` with the fix against `tarok-c1` |
|---|---|
| Declarer | +2.83 (+1.30 to +4.36) |
| Called partner | +2.37 (+1.08 to +3.66) |
| Opponent of a declarer with a partner | +2.61 (+1.66 to +3.57) |
| Opponent of a lone declarer | +0.97 (+0.48 to +1.46) |
| All | **+2.05 (+1.65 to +2.46)** |

`tarok-c4` with the fix against `tarok-c4`: **+1.92 (+1.53 to +2.32)** over all seats, above 0 in every role; as an opponent of a declarer with a partner +0.89 (+0.11 to +1.67).

The 20 test hands of spec 033: `tarok-c1` goes from 12 to 14 and `tarok-c4` from 14 to 15. All five card-play hands pass with the fix. The hands still missed are decisions before the first card.

Time of the search: 2.1 ms at the median and 9.3 ms at p95 natively on one thread. Not measured in the browser.

Both errors of the first table fall to 0 with the fix. That follows from the rule and is no separate proof. The rule alone gained +0.21 (−0.01 to +0.43; 1,200 other deals), so nearly all of the gain is the search. The cards given away in the first table explain about a tenth of it.

## Readings (Claude's, to be confirmed)

1. The fix belongs to the level "Agent" at its strongest step (T = 0). The weaker steps and the other levels stay as they are.
2. The random numbers of the draws come from what the seat has seen. So the bot, the hint, the coach, the adviser and the review give the same card for the same spot, also after a reload.
3. `rule-v0` is our own bot (D9 holds).
4. The panel keeps the network's shares. Where the search changed the card, one template sentence says so with its own numbers, in how many of the 32 deals the card was better **and** in how many worse (D16: a template bound to a signal). Better alone would mislead: on average the new card is better in 12, worse in 4 and equal in 16. Where the points rule decides, the sentence names the rule.
5. The models in `models/` and their cards do not change.
6. The points rule is no order. Its card takes the place of the network's card, and the search can overrule it on the same draws. The prototype always obeyed the rule. The review found spots where that surely loses: it gave away the called king one trick too early. This change is not measured yet; criterion 4 does that.
7. Near-equal cards count as equal for the coach and the grades. With other draws 14% of the searched decisions give another card. How much such cards differ in value was not measured.

## Acceptance criteria

### The choice (`src/bots/src/play_choice.rs`)

1. It reads the seat's own view only. Test: two deals with the same view and different hidden cards give the same card and the same numbers.
2. The same view gives the same card in a second run, after a reload and in the review.
3. In the spots of the points rule its card is played unless the search finds another better on the same draws by more than two standard errors. Hand-made cases: the called king in trick 11, an unknown partner, klop, berač, odprti berač, barvni valat, and a trick that a legal card can still take.
4. On 7,000 fresh deals, with seeds not used before, the gain over the same network is above 0 with its whole 95% interval, over all seats and as an opponent of a declarer with a partner. No role has its whole interval under 0. With `tarok-c4` and a true gain as measured, the part on the opponents passes in about 93% of such matches; on 3,000 deals it would be 61%.
5. The 20 test hands of spec 033: the number passed does not fall, and "the partner wins the trick: give it the dama" passes.
6. If no redraw is made, the network's card is played. The match log counts these.

### The app

7. The bots of the level "Agent" at T = 0 play by it.
8. No rule set of the app breaks it: 200 deals each under the four presets, S6 on included.
9. "Namig", the coach, the grades, the key moments, the adviser and the bots give the same card for the same view. Test over 30 coached deals.
10. Over 100 deals in the module under Node, four times the p95 of one decision is at most 300 ms (the factor stands for a phone). The bots' pace on screen does not change.
11. The panel and the banner say when the search changed the card, as in reading 4. The faithfulness checks of spec 025 cover the sentence.
12. The coach's stops and the grades are measured again for card play, as in spec 026, criterion 2, and their limits kept or set again from that.

### The whole

13. All suites, a separate review pass, CI green, a manual test on the phone: three coached deals.

## Open points (Batch 70)

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve criteria 1 to 13 and the readings? | (a) approve; (b) correct by number | (a) | Moves search in play from T1 (D252) to now. It is the fix that needs no training. |
| B | Which network in the app? | (a) `tarok-c4`; (b) keep `tarok-c1` | (a) | With the fix in both, `tarok-c4` beats `tarok-c1` by +0.90 (+0.08 to +1.71; 1,000 deals in eight seatings). The strength steps and the coach's limits were measured on `tarok-c1` and must be measured again for `tarok-c4`. Changes D227 and D313. |
| C | Where does the search choose? | (a) everywhere: bots, "Namig", coach, adviser, review; (b) only the bots | (a) | Your complaint named the cards it chose for you. Under (b) the coach would praise cards that the bots no longer play. |
| D | The cause, in training | (a) plan the final fine-tune (D312) so that the network learns from the search's cards, with its own plan and yes; (b) leave the training as it is | (a) | The search plays cards better than the network that self-play gave. Whether the network can learn that from it is inferred, not measured. It costs a plan now; the run needs a separate yes (D208). |

## Limits

- `rule-v0` finishes the deals, so the search sees only what such players would do.
- That bot alone is weaker than `tarok-c1` (−4.92, −5.78 to −4.06). As a finisher for the search it still helps.
- The table shows one fixed seat among three others. In an earlier eight-seating match without the points rule the gain was +2.98.
- Measured under the Default rules with no radelci at the start. Klop did not come up in the matches of one network with itself.
- The hidden hands are drawn without regard to the bidding. A declarer's strong hand is drawn too rarely.
- The user's own game was not seen. The export in Nastavitve ("Izvozi zapise iger") would show whether these are the cards that looked random.
- The matches seat the fixed agent beside three others without the fix, not beside people.
