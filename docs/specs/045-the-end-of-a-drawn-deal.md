# 045 — The end of a drawn deal

Status: **in work since 2026-12-28 under D385** (the agent session improves the agents until the user stops it). The run is planned here before it starts (D269). A release needs the criteria below; the app changes only on the user's word.

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

The card search judges a card by how its drawn deals end. So far `rule-v0` played them to the end. A small network takes its place, trained on how the playing network ends them.

## Why

Every legal card of a decision was played, and the deal finished once by the network and once by `rule-v0`, with all hands known to the program. The table says how well the two endings agree about which card is better: the correlation of the results, each with the mean of its decision taken off, every decision with the same weight. 95% intervals by whole deals.

Measured on 2026-12-28 on the 2,000 held-back deals (seed 4450011):

| Tricks | Correlation of `rule-v0` with the network |
|---|---|
| all | 0.38 (0.27 to 0.48) |
| 1 to 4 | 0.25 (0.08 to 0.41) |
| 5 to 8 | 0.25 (0.18 to 0.33) |
| 9 to 12 | 0.73 (0.65 to 0.78) |

So `rule-v0` is a good judge at the end of a deal and a weak one before. One ending of the network is noisy too, so 1.0 is out of reach for any judge. How much of the rest can be learned is what the run measures.

**Corrected.** The first draft of this spec had 0.20 over all tricks and -0.04 in the first four, from 60 deals and without an interval. The review showed that samples of 60 deals give anything from 0.03 to 0.67. Those numbers are withdrawn, and so is the sentence that early cards are judged at random.

The full-hand network of the old training (the critic of `tarok-c4`) does not help. A trial put it in as it is; it lost 6.2 points per seat and deal on 40 deals (-11.8 to -0.7). That was a one-off program and is not kept.

## Form

1. **Input.** The open position after a card, seats counted from the declarer: the four hands, the cards on the table, the two piles, the leader, the trick, the contract, the partner, the called king, what was announced and its kontras, points and tricks so far, a lost mond. All are 0 or 1. Beside them the four results that `rule-v0` reaches (`src/bots/src/finisher.rs`). It does not see who announced (only the side), whether the partner is publicly known, which suits a seat has shown to lack, and who played which card. The ending of the playing network depends on those too; that part stays noise.
2. **Output.** The relative points of the four seats at the end.
3. **Labels.** Deals of `tarok-c6` with itself, one played card in four drawn from its policy. One card decision in four is labelled, half of them on the true hands and half on hands redrawn from the seat's view, because the search asks about drawn hands. Every legal card is finished by the network alone, the likeliest action in every seat. Klop and berač have no labels and keep `rule-v0`.
   One deal in four gets a contract from outside the network's habit. Left alone it plays only ena and solo tri, and people declare the others too. The contract and its declarer are drawn; one king call, packet or announcement in five is any legal one. Valat and a kontra on a kontra are not drawn: they are rare, and their points would drown the rest.
   A number that fewer than 200 training decisions had is marked in the weight file. Where a position has such a number, `rule-v0` ends the deal.
4. **Loss.** What matters is the difference between the cards of one decision. The loss is the squared error of the choosing seat's result with the decision's mean taken off, plus a small part for the level of all four seats.
5. **Suits.** The four suits are swapped at random in training, in one order for all cards of a decision, since the numbers say which king was called.
6. **What it may read.** Only hands the search has drawn itself. The true hands are read in the labels, never in play. A test scans who may ask it.
7. **Radelc.** The network knows none. With a radelc of the declarer it is asked for the plain deal, and the answer is doubled except for a lost mond.

## Criteria

1. The labels are the same for any number of threads. The labels of the first run come from the processor only; the graphics card answers in half precision, so a few of its endings differ.
2. On 2,000 deals the network has not seen: the correlation with the network's endings, card against card, is above that of `rule-v0`; the interval of the gain over all tricks lies above 0. The epoch is picked on training deals, not on these.
3. `one_step` on 8,000 new deals, finished by the search `likely-512-0.5` in all seats: the search with the new ending gains more than 0 against `likely-512-0.5`, whole interval, all seats together. If not, no match, and a written review. This only decides whether to go on. The number is not a claim of strength; criterion 5 is. (An ending by the network alone would favour the new network, since it has learned exactly such endings.)
4. Rust and PyTorch agree within 0.01 points on a golden file.
5. A match against the released search, 20,000 new deals x 8 seatings: above 0 with the whole interval.
6. The time of a card in the module: within the limit of spec 044, criterion 5.
7. Tests, a separate review, all suites, CI.

## The forward pass is faster (2026-12-28)

The labels need tens of millions of answers of the playing network, so the forward pass was made faster first. No number changes: the labels of 60 deals are the same bytes before and after.

- `ops::linear_all` multiplies four rows of a matrix at once and all inputs one after the other. The lanes are written with the library `wide` 1.8.0 (safe Rust, x86-64 and WASM; a general library, D27). The engine forbids `unsafe`, so the processor's own instructions cannot be called directly in it. The compiler alone did not find the lanes.
- `Network::step_many` answers many seats at once. The label program finishes the cards of ten decisions side by side.

| | before | after |
|---|---|---|
| One matrix of 1024 x 256 with six inputs, built for any x86-64 | 316 us (one row at a time) | 121 us |
| The same, built for this processor | 228 us | 65 us |
| Labels of 60 deals, eleven threads before and ten after, built for this processor | 40 s | 20 s |

In the app's module, old and new in turn on the same 8 deals, a whole deal takes 11 to 20% less time (two runs, on a busy computer).

## Plan of the first run

- Hypothesis: a network of open hands agrees with the playing network's endings better than `rule-v0` does, by at least 0.05 in correlation over all tricks on the same decisions, and the search gains points with it.
- Labels: seed 4450010, up to 60,000 deals, about 2.4 million cards; held back: seed 4450011, 2,000 deals.
- Config: `src/train/configs/open-value/s045-first.toml`. The learning curve over the number of deals (a quarter, half, all) says whether more labels would help.
- What the results mean. Correlation up and points up: go on to criteria 5 and 6. Correlation up and no points: the endings of the network are the wrong goal, and the labels should come from deals finished with a search. (Added after the trials below: or the network's own error is the same on every draw and stays in the mean. Then the mix with `rule-v0` and more labels are the next step, not other labels.) Correlation not up: the endings are mostly noise, and the labels need more than one ending per card.

## Trials before the first run (2026-12-28)

These choose nothing and prove nothing about the first run. They were made to find faults early.

**A network from 6,000 deals** (12 label files, one deal in 25 kept back for picking the epoch, about 20 seconds of training). On the held-back deals it agrees with the network's endings better than `rule-v0` does: 0.43 against 0.38, gain 0.050 (0.027 to 0.076).

**In play it is worse.** `one_step`, 2,000 deals, seed 4409010, finished by `likely-512-0.5`, points per seat and deal, all seats:

| Against `likely-512-0.5` | Gain | Changed cards |
|---|---|---|
| with this network as the ending | -1.30 (-2.00 to -0.60) | 9,509 of 68,585 |
| `search` (even draws) | -0.47 (-1.15 to +0.21) | 3,697 |

So a better agreement on single endings is not enough. A likely reason, not tested yet: the search takes the mean over 128 draws. What `rule-v0` gets wrong differs from draw to draw and averages out. What the network gets wrong is the same on every draw, because the draws of one decision look alike to it, and it stays in the mean. If so, more labels help only as far as they make the network's own error small, and the two judges may be better together than alone.

What follows from it:

- Criterion 2 is not a sign of strength. Criterion 3 decides.
- `one_step` now also gives the gain by thirds of the play.
- The next trial mixes both judges: the network's answer times 0.5 or 0.25, the rest from `rule-v0`; 1,500 deals, seed 4409011.

**The mixed judges** (1,500 deals, seed 4409011, the same network; gain per seat and deal against `likely-512-0.5`):

| Ending | All | Tricks 1 to 4 | Tricks 5 to 8 | Tricks 9 to 12 |
|---|---|---|---|---|
| network alone | -1.07 (-1.99 to -0.16) | -0.75 (-1.41 to -0.09) | -0.06 (-0.54 to +0.42) | -0.26 (-0.45 to -0.07) |
| half and half | -0.07 (-0.64 to +0.51) | -0.07 (-0.53 to +0.39) | +0.12 (-0.18 to +0.42) | -0.11 (-0.24 to +0.01) |
| a quarter network | -0.27 (-0.72 to +0.17) | -0.18 (-0.55 to +0.19) | -0.06 (-0.28 to +0.16) | -0.03 (-0.08 to +0.02) |

A loss of the network alone is shown in the first and in the last four tricks; for the middle nothing is shown. Mixed with `rule-v0` no loss is shown any more, and no gain either. Why the last four tricks lose is not known: on single endings the two judges are level there (0.72 and 0.73). The network with more labels is measured the same way, alone and half and half.
