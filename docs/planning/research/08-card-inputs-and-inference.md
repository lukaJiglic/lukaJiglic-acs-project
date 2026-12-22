# 08 — Cards as inputs, and what the agent infers

Research note, 2026-12-21. Question of the user: should every card have a fixed place at the input, with whether we hold it, whether it has fallen, who played it and when? And why is no inference visible?

Labels: **[M]** measured for this note. **[R]** measured earlier in this repo, with the place. **[V]** read in the source for this note. **[I]** inferred or calculated.

Nothing was trained. The network measured is `tarok-c5` with home suits and the search of 128 draws, the agent of the app on this day. `tarok-c6` differs only in the bid rows (spec 043), so its cards and guesses are the same.

## (a) In short

1. **The user's idea is half there.** The network already gets every fact the user listed. New are two things: all facts of one card kept together, and a row for each card that has not fallen yet.
2. **The user is right about the inference, and the main cause is in the search.** The network does guess: it names the seat of the hidden called king in 85% of the positions. The search that picks the card then deals the hidden cards evenly, and in its draws the likeliest seat is right in 54%. What the seats bid and played is lost there.
3. **The guess can be better.** What the seats did carries at least about half as much again as the network's card output reads from it. The difference begins at about trick 5 and is large late in the deal.
4. **Better guesses are shown. Better cards from them are only partly shown.** One of three measures shows a gain, about 0.14 points per card in defence. For whole deals that means about 0 to 0.4 points (inferred). It is not the cure for the weakness in defence.
5. **The guess is fitted to players like the network.** With one `rule-v0` among three agents three quarters of it are left. Against three seats of `rule-v0` it is worth about nothing. A person does not play like the network either (inferred). So a better guess must be learned from mixed players.
6. **Recommended:** first let the search use the guess the network has (no training). Then train the guess alone, in the user's form and in today's form, on the same deals. That tests the idea in about a day of computing and does not touch the playing network. A playing network in the new form comes after the course, if the test speaks for it.

## (b) What the network sees today

Source: `docs/encoding.md`, `src/train/tarok_train/model.py`.

| The user's idea | Today | |
|---|---|---|
| A fixed place per card | Yes. Blocks A1 to A8 and F2 to F5 have one entry per card. | exists |
| Do I hold it | A1 | exists |
| Has it fallen, and who played it | A2, one entry per seat and card | exists |
| When it fell | Not in the state vector. Each played card is a token of its own with the seat, the trick and the place in the trick. | exists, in another place |
| On the table, in the talon, taken, discarded | A3 to A8 | exists |
| Who cannot hold it, who surely does | F2, F3 | exists |
| Contract, bids, announcements, kontra, roles, rules | B, C, D, G, and tokens | exists |
| **All facts of one card kept together as one object** | No. The 1,382 numbers go through one linear layer into one vector of 256 numbers. | **new** |
| **A row for a card that has not fallen** | No. Only played cards have a token. The unseen cards, the ones to guess, have none. | **new** |

So the facts are there. The shape is new. In the new form the network could compare one card with another by attention, and the guess for a card would be read from that card's own row. Today 54 guesses are read from one vector of 256 numbers, which also has to hold the plan, the value and the choice.

The price of the new form: the rows change at every decision. Today the event tokens are computed once per seat and deal (layout L2, D116). Spec 003 measured what giving that up costs: the update is 6.8 to 8.3 times slower with about 47 tokens per decision [R].

## (c) Why no inference is visible

### How it was measured

Program: `src/bots/examples/inference_probe.rs`. The analysis and its full output are in `src/bots/results/note08/`; the `.txt` files are the outputs. The agent plays all four seats. At random card decisions with two or more legal cards the hidden cards are dealt again 256 times, exactly as the search does. For each draw the network is asked how likely the other seats' real bids, talon picks, discards, announcements and cards would have been with those hands. Forced moves and the king call are left out. A draw that explains the actions well gets a high weight. The true deal is used only to judge.

| Set | Positions | Deals | Seeds |
|---|---|---|---|
| Four seats of the app's agent | 3,600 | 813 | 4400100 and 4403100 |
| One seat of the app's agent, three of `rule-v0`; only that seat's decisions | 1,000 | 201 | 4401100 and 4405100 |
| Three seats of the app's agent, one of `rule-v0`; only the agents' decisions | 900 | 150 | 4406100 |
| No draws, for cause 4 | 20,583 | 600 | 4404100 |

Intervals are 95%, by deal. The first three sets were planned larger. The first two were stopped and the third was cut before its start, because another program took the processor and not because of a result.

"Bits saved" is the gain in log loss per unseen card. 0 is what the present draws know. They already respect the certain facts and the number of cards in each hand, so they are the honest baseline. An even guess over the possible places is worse than they are.

### Cause 1: the seats' play gives no readable signals. Not so.

With four seats of the agent only 2.1% (1.9 to 2.3) of the even draws explain the seats' actions better than the true deal does. If the actions said nothing, it would be about 50%. So the actions say a lot. The signals are there, at least for someone who knows how the network plays.

This does not show that a person can read them.

### Cause 2: the network's own guess is weak. Partly.

3,600 positions, 73,747 unseen cards.

| Guess | Bits per card | Saved | Brier |
|---|---|---|---|
| Certain facts only, even over the possible places | 1.669 | −0.072 (−0.075 to −0.069) | 0.677 |
| The present draws: certain facts and hand sizes | 1.597 | 0 | 0.654 |
| Draws in which `rule-v0` would have played the same cards (a simple count of misses) | 1.589 | +0.008 (0.007 to 0.009) | 0.650 |
| Draws weighted by the bids alone | 1.580 | +0.017 (0.013 to 0.021) | 0.644 |
| **The network's card output** | 1.514 | **+0.083** (0.078 to 0.088) | 0.621 |
| Draws weighted by the output (a = 0.5) | 1.535 | +0.062 (0.059 to 0.064) | 0.629 |
| **Draws weighted by all actions (a = 0.25)** | 1.474 | **+0.123** (0.119 to 0.127) | 0.601 |

- The output is better than every simple count. It reads about two thirds of what the weighted draws read, and those are a lower bound of what can be known.
- Against an even guess over the possible places the output is 8.3% better in Brier. G9 asks for 10%. The weighted draws reach 11.3%. The official number of `tarok-c5` for G9 is 6.2% (`MODEL.md`): 5,000 other deals, without the search in play and without home suits.
- The gap grows late in the deal:

| Bits saved in tricks | 1–2 | 3–4 | 5–6 | 7–8 | 9–12 |
|---|---|---|---|---|---|
| The network's card output | 0.070 | 0.081 | 0.096 | 0.105 | 0.074 |
| All actions (a = 0.25) | 0.044 | 0.085 | 0.137 | 0.210 | 0.311 |

- Two likely reasons [I]: this output had a weight of only 0.1 in training, and it reads one vector made for choosing a card.

Where a person would infer something:

| Position | | Present draws | Network's output | All actions |
|---|---|---|---|---|
| The called king is hidden (772 positions) | likeliest seat is right | 53.5% | 84.8% | 90.5% |
| Taroks in the declarer's hand (2,597) | mean error | 0.96 | 0.62 | 0.60 |
| XX, mond or škis, where it lies (4,222 cards) | bits per card | 1.566 | 1.327 | 1.267 |
| Cards of a suit another seat led (13,221) | bits per card | 1.436 | 1.336 | 1.220 |
| A king that did not come when its suit was played (910) | bits per card | 1.198 | 1.146 | 0.944 |

Column "All actions" is a = 0.25. A shown void is not in the table: it is a certain fact, and the network and every draw respect it (F2). The weakest place is the king that did not come. There the output finds a fifth of what the actions say.

### Cause 3: the search throws the guess away. Yes.

- The rule is in `src/bots/src/play_choice.rs`. The search takes 128 draws. They agree with the certain facts and are otherwise even. No output of the network goes into them.
- So where the king is hidden, the network's likeliest seat is right in 85% and the draws' likeliest seat in 54%. The declarer holds 3.9 taroks on average and 3.2 in the draws.
- The network has a say in the score: mean + 2 × ln(its share). So its inference enters only through the cards it likes. The search moves away from them where the draws say so, and the draws know nothing of the play.

### Cause 4: the policy does not use its guess. Partly.

The check: the seat cannot win the trick and can give few or many points. How many does the network give (0 = the fewest, 1 = the most), without the search? 2,316 such spots.

| The trick is being won by | a team-mate | an opponent | difference |
|---|---|---|---|
| Sides known | 0.35 | 0.17 | 0.18 (0.14 to 0.22) |
| Side of the winner hidden | 0.18 | 0.16 | 0.02 (−0.05 to 0.08) |
| Last to play, sides known | 0.56 | 0.10 | 0.46 (0.39 to 0.53) |
| Last to play, side hidden | 0.33 | 0.10 | 0.23 (0.12 to 0.35) |

- The last to play uses its guess, about half as firmly as a known side.
- Before the last seat the network makes no such difference even when the sides are known (−0.01, −0.05 to 0.03). So those spots do not speak of an unused guess. With the side hidden it gives a team-mate a little less (−0.10, −0.18 to −0.01).
- A declarer whose hidden partner is winning gives little (0.07). By the playouts giving much is worse there by 8 points, but on 55 spots that is not certain.
- The hidden rows hold 341 spots, and only 132 of them are last to play.

### Cause 5: the app does not show it. Yes.

- The panel shows one guess only: a bar for the partner. It appears while the partner is not public, and only after a tap on "Namig" or on "Zakaj?" in the review (spec 025, P1).
- The guess about cards is not shown, because G9 was missed (D202, D284 E).
- So the user can see an inference only through the cards that are played.

### What the inference is worth

Three measures, points per decision, against even draws of the same number.

| Draws | True deal, `rule-v0` finishes: all | the same, defence | Held-back draws: all | the same, defence |
|---|---|---|---|---|
| Weighted by the network's output (a = 0.5) | −0.06 (−0.31 to 0.15) | +0.03 (−0.25 to 0.26) | +0.06 (0.01 to 0.11) | +0.14 (0.06 to 0.22) |
| Weighted by all actions (a = 0.25) | +0.32 (0.08 to 0.56) | +0.13 (−0.13 to 0.32) | +0.11 (0.02 to 0.20) | +0.14 (0.04 to 0.25) |
| The true deal itself | +3.44 (2.85 to 4.09) | +2.53 (2.05 to 3.08) | | |
| No search, the network alone | −0.88 (−1.37 to −0.47) | −0.39 (−0.72 to −0.11) | −0.50 (−0.64 to −0.38) | −0.22 (−0.33 to −0.13) |

- "Held-back draws": the card is chosen on one half of the draws and judged on the other half, which is weighted by the actions. This measure believes that the seats play like the network. It has less noise. The judge's weight is a = 0.5; with a = 1 the output's gain in defence is 0.17 (0.06 to 0.29).
- The row of the true deal is chosen and judged with the same playouts, so it is too good by construction.
- Only 5 to 7% of the cards change.
- Third measure: the network finishes the true deal instead of `rule-v0` (700 positions of the first seed). There no weighting shows a gain, and even the card picked on the true deal does not (−0.39, −1.06 to 0.18). The sample is small. It is a hint that the finisher limits the search too.
- For the declarer's side the network's output shows no gain: −0.04 (−0.12 to 0.03) on the held-back draws.

From decisions to deals [I]: knowing the true deal is worth 2.53 per decision in defence here, and about 4.5 per deal in the table of spec 042 against 128 draws. That is a factor of 1.8. With it, 0.14 per decision (0.06 to 0.22) is about 0.25 points per deal (0.1 to 0.4). But the factor comes from another measure than the 0.14, and the two other measures show no gain. So the honest range is about 0 to 0.4.

So better draws are worth something, and probably not much. D342 showed no gain for the bids alone; its interval was ±0.7. A gain of 0.25 cannot be seen in 20,000 deals.

### Against players who do not play like the network

The same count with other players at the table:

| Guess, bits saved per card | Four agents | Three agents, one `rule-v0` | One agent, three `rule-v0` |
|---|---|---|---|
| The network's card output | +0.083 (0.078 to 0.088) | +0.063 (0.052 to 0.074) | −0.016 (−0.033 to 0.003) |
| Draws weighted by it (a = 0.5) | +0.062 (0.059 to 0.064) | +0.051 (0.046 to 0.058) | +0.010 (0.002 to 0.020) |
| Draws weighted by all actions (a = 0.25) | +0.123 (0.119 to 0.127) | +0.091 (0.084 to 0.098) | +0.009 (−0.001 to 0.019) |
| Draws weighted by all actions (a = 0.5) | +0.072 (0.061 to 0.082) | +0.046 (0.029 to 0.062) | −0.123 (−0.147 to −0.100) |
| Even draws that explain the actions better than the truth | 2.1% | 7.6% | 29.8% |
| The hidden king's likeliest seat is right, network's output | 84.8% | 85.1% | 57.1% |

- Against three `rule-v0` the guess is worth about nothing, and a firm weight on the actions does harm. Even draws find the hidden king in 50.0% there, the output in 57.1%, on 154 positions.
- With one other player among three agents, as in the app, three quarters of the guess are left. The hidden king is found as often as before (202 positions).
- There the worth of the draws weighted by the output is +0.12 per decision (0.04 to 0.20) on the held-back draws, in defence alone +0.05 (−0.03 to 0.14), not shown.
- `rule-v0` is not a person. How well the network reads people was not measured. There are too few recorded deals of people.

## (d) What others found

| Source | What | Result | |
|---|---|---|---|
| Solinas, Rebstock, Buro 2019, arXiv 1903.09604 | Skat; a network trained on 20 million human games guesses the card locations; the search draws by it | +8.3 / +4.0 / +10.8 tournament points per game in suit / grand / null against even draws. The gain is flat from 80 to 320 draws | [V] |
| Rebstock and others 2019, arXiv 1905.10911 | Skat; each draw weighted by how likely the seen actions were | +10.4 / +3.6 / +6.3 against even draws. Nearly all of it in defence: +9.1 / +3.1 / +6.8. For the declarer +1.4, +0.4 and −0.5, the last two not shown. About five times slower than card locations. The authors warn that it can be exploited | [V] |
| The same | How much of the true deal's worth is won in null | about 40% with card locations, about 49% with the actions | [I] from their tables |
| Ataraxos 2025, arXiv 2511.07312 | Stratego; search with a learned guess | Elo 2095 without search, 2148 with even draws, 2218 with the learned guess | [V] |
| The same | Dou Dizhu; a network that names the owners card by card, 3.3 million weights | +0.107 ± 0.012 | [V] |
| Learned Belief Search 2021, arXiv 2106.09086 | Hanabi; learned against exact guess | 55 to 91% of the exact guess's gain | [V] |
| SPARTA 2019, arXiv 1912.02318 | Hanabi; copying the search into the network keeps little | about 27% kept; search on top of the copy is best | [V], share [I] |
| Field-Time Transformer 2026, arXiv 2611.35759 | Hanabi; structured tokens against one flat input | 84.7 and 97.1% perfect games against 73.2 and 83.4%. The networks also differ in kind and size, so it is not a clean test | [V] |
| Skat league 2026, arXiv 2612.10070 | Skat; an input as a grid of cards was the strongest of several agents | not a controlled comparison | [V] |

Not found: a clean test of one row per card against a flat input in a trick-taking game. So the user's idea is plausible and not proven. A test here would fill that gap.

What fits our own numbers: in Skat the gain is in defence, and defence is the user's complaint. What does not carry over: Skat has 3 players and no hidden partner, and their networks learned from people.

## (e) The options

Gain in points per deal. All gains are inferred unless marked. The hours are for this PC.

| | Option | Expected gain, and what it rests on | Code | Computing | In the browser | Weights kept | Risk for 5 January |
|---|---|---|---|---|---|---|---|
| 1 | **The search weighs its draws by the outputs the network has.** 512 redraws, 128 kept | about 0 to 0.4 in defence; the table above | small, about 2 days with tests | no training; one or two nights of matches | about 1.5 times the time of a card; about 225 of 300 ms (calculated) | all | small: switch it off and all is as before |
| 2 | **Only the 54 × 4 card rows are fitted again** on mixed deals, like the bid rows of spec 043 | makes option 1 better; how much is not known. The vector may not hold more | small; amends D202 | deals 5 hours, fit under an hour | nothing extra | all, the cards played alone stay the same | small |
| 3 | **A network for the guess alone, in the user's form** (3 × 128) | the most the draws can give, so likely still under 1 point. In Skat a learned guess won much in defence, against people [V] | medium: the input, training, the forward pass in Rust | 5 hours of deals, 1 to 3 hours per run | about +18 ms per card in Node, +1.3 MB (calculated) | all | medium: time |
| 4 | Naming the owners card by card (autoregressive), or weighing by all actions | the best guess: hands that fit together | medium to large | like 3 | weighing by all actions asks the network again for every action in every draw, thousands of times per card. Too slow | all | large |
| 5 | **The playing network with a row per card**, from scratch | not known. No clean test was found in the papers. Two runs from scratch lost to `tarok-c2` by 4.8 and 5.8 points per deal [R] | large | about 40 hours per run: 6 hours measured, times about 7 | about 95 ms per decision in place of 5 | no; distillation or a new run | very large |
| 6 | The same, but **the card rows are added beside today's network** and their links start at zero | like 5, but it starts from today's play | large | distillation or fine-tune, 10 to 40 hours | like 5 | yes | large |
| 7 | Targets from the search with better draws (as spec 042) | small: a seventh of the search's gain was learned in defence [R] | small | 5 hours of labels, 2 to 12 hours of training | nothing extra | yes | medium |
| 8 | A better finisher than `rule-v0` | not known. The third measure above hints at it | medium | matches | the network as finisher is far too slow; a small one would be needed | all | large |
| 9 | **Fixed test positions for inference** | none by itself. It shows whether a later model infers | small | minutes | nothing | all | none |

Feeding the guess into the policy directly was not listed as an option of its own. In option 6 it comes with the form: the choice can look at each card's row.

## (f) Recommendation

Order:

1. **Option 1**, no training. It repairs a plain fault: the agent knows more than its search uses.
2. **Options 2, 3 and 9 as one test.** Three guesses learn from the same mixed deals: the present rows fitted again, a small network with today's flat input, and the same network with the user's input. The fixed positions measure all three.
3. The best guess goes into the search of step 1, if there is time.
4. **After the course:** the playing network. Option 6 before option 5, because it keeps what works. And option 8.

**The smallest cheap test of the user's idea** is the first stage of step 2: 20,000 deals, about half an hour to make, and short runs of the three forms. After about a day of work it shows whether a row per card guesses better than today's input. If it does not, the new form is not worth a new playing network.

**Before 5 January:** step 1 and the test of step 2. Step 3 only if everything is ready by 2 January. **After the course:** the rest. The fallback is the released agent; no step changes its weights.

This is in [spec 044](../../specs/044-likely-hands.md). The questions are Batch 85.

**What it will not do.** It will not make the defence strong by itself. The expected gain is a tenth or less of what the true hands would give. The user would notice it first where the called king is hidden and when a king has not come. To see the inference, the app would have to show it; that is question C of the batch.

## (g) Limits of the measurements

- The weights ask "how would `tarok-c5` have played this hand". The seats were `tarok-c5` with the search, so the question fits them well. It fits people less well.
- Every weighted guess is mixed with 5% of the even draws, because few draws carry the weight. The network's output is taken as it is.
- 256 draws are few. With full weight only about 6 of them count. That is why a softer weight (a = 0.25) guesses better than the full one. With many more draws the full weight should win; that was not tested.
- The value of a card on the true deal is one sample with much noise. The value on the other half of the draws has little noise and believes the weights. Neither replaces a table of whole deals.
- The discards count as actions too. In a draw they stand in random order, in the true deal in the order the network chose. That favours the truth a little and adds noise. Without talon picks and discards 3.5% of the even draws beat the truth in place of 2.1%, and the weights save 0.109 (a = 0.25) and 0.106 (a = 0.5) in place of 0.123 and 0.072. The conclusions stay.
- Every action's likelihood has a floor: 2% of an even choice is mixed in.
- Only two contracts came up among four agents: ena (2,676 positions) and solo tri (924). The other contracts were not measured, apart from 130 positions at the table of `rule-v0`.
- One decision is changed at a time. Gains of single decisions do not add up to the gain of a deal.
- The positions are the agent's own. A user who plays worse or better brings about others.
- The weightings were compared on the same positions, and many were tried. The best of them looks a little better than it is.

## (h) Verified vs inferred

**Measured for this note:** section (c), with the seeds given there. The time of a redraw: 128 draws take 1.7 ms and their playouts 8.6 ms (449 decisions of `rule-v0`, one thread, busy PC, seed 4400900).

**Measured earlier in this repo:** the worth of the true deal and of 128 draws (spec 042); the partner guess on 5,000 deals and G9 (spec 024, `models/tarok-c5/MODEL.md`); the cost of recomputing (spec 003); 110.7 ms for 64 tokens in the app's module (spec 020); the runs from scratch that lost (spec 034); the share learned from the search (spec 042).

**Read in the source for this note:** the rows marked [V] in (d). The first two papers and the Hanabi papers in full text, Ataraxos and the Skat league in the pages that hold the numbers.

**Inferred:** every number in (e) under gain, hours and speed that is not marked [R]; that a trained guess reaches a given share of the actions' worth; that the new form carries over from the guess to the play.

**Not checked:** SkaRL, DeltaDou and the ablations of Tjong (mahjong); found in search results only and not used.
