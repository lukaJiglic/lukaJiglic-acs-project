# 049 — The light player

Status: **in work** 2027-01-01. Under D385, D389 and D397 (the agent session improves the agents until the user stops it). The app changes only on the user's word.

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

The search judges a card by playing drawn deals to their end. `rule-v0` plays them, a list of rules from spec 011. A light player takes its place: as quick, but with the habits of the agent itself.

## Why

- `rule-v0` is a weak judge early in a deal: its endings agree with the playing network's by a correlation of 0.25 in the first eight tricks (spec 045).
- Spec 045 tried a network that says the end of a deal at once. It lost in play. Its error is the same on every draw of a decision, so it does not average out. A better player has no such fault: its deals still end by the rules, and its mistakes differ from draw to draw.
- The playing network itself is about a thousand times too slow to play hundreds of deals for one card.

## Form

1. `src/bots/src/light.rs`. Every legal card is 24 numbers: 14 about the decision (role, place in the trick, who holds the trick, its points, taroks held and unseen, voids shown, the trula, points won, the called king) and 10 about the card (the card, whether it takes the trick, whether it is the highest left, its suit's length, what `rule-v0` would play). Their rows are added, two small layers follow, and the card with the highest answer is played.
2. It reads the view of the seat that plays, as `rule-v0` does. It plays the normal contracts, solo brez and valat. Klop, berač and barvni valat stay with `rule-v0`, and so does everything before the first card.
3. Training (`src/train/tarok_train/light.py`): the cards of the agent in the deals of spec 048, all four seats, about 100,000 deals. Cross-entropy. 20,000 held-back deals say how often it plays the agent's card, beside `rule-v0`.
4. The weight file is given to the model beside the belief network; without it the search plays as before.

## Criteria

1. Hypothesis: 0.1 to 0.5 points per seat and deal.
2. `one_step` with other ways to search, 8,000 new deals, seed 4460011, finished by `exact-0.67-128-2` in all seats (the table below): it goes to a match if its mean against the same search with `rule-v0` is above 0.
3. The match against the best agent: parts of 1,000 new deals x 8 seatings, 2.6 standard errors, at most 12 looks (D397). It becomes part of the agent if the interval lies wholly above 0.
4. The time of a card stays fit for a phone: at most 500 ms at p95, estimated as in spec 046.
5. Rust and PyTorch choose the same card on the held-back decisions.

## The comparison, fixed before it runs

`one_step`, files of `tarok-c7`, the line "all" decides. The first way is `exact-0.67-128-2` with `rule-v0`. Against it:

| Hands, weight of the network's opinion | Deals played out by | Question |
|---|---|---|
| 128, 2 | light player, width 64 | is it a better judge |
| 128, 2 | light player, width 32 | is half the width enough |
| 256, 1 | light player, width 64 | and with more hands and less of the network |
| 256, 2 | `rule-v0` | are more hands enough |
| 256, 1 | `rule-v0` | less weight for the network |

The best mean goes to the match. It is picked out of five, so its number here is not evidence.

## Results

**The fit** (2027-01-01, 3,452,490 decisions of 100,254 deals; 80 seconds). On 701,056 decisions of 20,368 held-back deals the light player plays the agent's card in **74.7%** (width 32) and **75.5%** (width 64); `rule-v0` in 44.2%. In Rust the first file plays the agent's card 523,571 times, the same share as in PyTorch. An answer takes 1.1 and 1.8 microseconds on a busy computer.
