# 042 — The network learns from the search: one network or several

Status: **approved** 2026-12-18 (D333 to D337). The test is done (2026-12-19): one network is chosen by criterion 8. It is in the app as `tarok-c5` (D341, 2026-12-20). For the search on draws that fit the bids no gain is shown (D342). Open: the final fine-tune, planned in the draft of [spec 043](043-bids-from-whole-deals.md), which needs its own yes (Batch 75).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

1. The network itself plays the cards as well as it can learn from the search of spec 040, in every role.
2. A test decides whether defence needs a network of its own (D327).
3. After that the network bids and announces against defenders that defend, under the rule that only the player writes pagat ultimo (D331).

## Why

- The user, 2026-12-16: the agent plays well only with good cards and as the declarer; several networks may be needed; in every game at least one agent wants to play ena; the agents do not know how to bid.
- The search repairs the cards without training, but it finishes the deals with `rule-v0` and looks at 32 draws. A network that has learnt from it gives the search a better start.
- The weak point of the training so far: a few card points reach it only at the end of a deal (spec 040, finding 4). The search gives a target at every single card.

## What was measured about the bidding (2026-12-16, `tarok-c4`)

Prototypes, kept on the local branch of the worktree `defence-search` (`60268aa`), card play with the search: `bids` (2,000 deals, seed 85001), `bid_hands` (2,500 deals, seed 87001), `bid_search` (200 deals, seed 86001). Differences are in relative points: the seat's entry minus the mean of the other three.

- In every deal a seat bids ena or more. Ena is the contract in 75.7%, solo tri in 24.4%. Tri, dve and klop never come up.
- Ena is not worse than dve: dve instead of ena changes the declarer's result by −1.6 (−3.8 to +0.6). Passing instead costs 10.0 points on average (6.3 to 13.7).
- Ena by the number of taroks in the declarer's hand:

| Taroks | Entry on the score sheet | Won | Change if the seat passes instead |
|---|---|---|---|
| 3 | −8.2 | 56% | +12.9 (−2.4 to +28.2) |
| 4 | +1.9 | 60% | +4.6 (−2.8 to +11.9) |
| 5 | +9.9 | 62% | −3.2 |
| 6 | +21.1 | 70% | −6.3 (−12.4 to −0.2) |
| 7 | +35.3 | 78% | not measured |
| 8 | +67.4 | 90% | not measured |

- With 3 or 4 taroks passing looks better, and that is not proven. With 6 it is worse.
- Bids chosen by playouts of `rule-v0` gave no proven gain: +0.18 (−1.19 to +1.55).

Read: ena pays because the defenders are weak. Against better defenders it should pay less often (inferred). So the bidding is trained after the cards, and not by labels of the search.

## Readings (approved with the spec, D333)

1. **The labels.** `tarok-c4` with home suits and the search plays all four seats. One card in four is the network's own choice, so the labels also cover positions after a worse card. Every decision with two or more legal cards gives one row: what the seat sees, the legal cards and the mean result of each card over the draws.
2. **The target** is the choice of the search in a soft form: each card's share is proportional to the network's share × e^(mean result / t). With t = 2 it is the score by which the search chooses. Because 32 draws are noisy, t is picked out of 2, 5 and 10 on a small part of the labels held back. **In the spots of the points rule** the card the agent plays gets the whole share. Without that the target would keep the network's wrong card: measured on 135 spots where a teammate wins the trick, the likeliest card of the soft form goes against the rule in 47%, the agent in 1.5% (the review of 2026-12-16).
3. **The base.** Every variant starts from the weights of `tarok-c4`. Bids, announcements and discards are held at what `tarok-c4` does, so that only the cards change.
4. **The three variants.** (1) One network. (2) One network with a separate output for the defenders' cards. (3) Two networks: a copy that learns only the defenders' cards, and one that learns the rest. Each row is shown the same number of times in all three.
5. **Who is better** is measured without the search, so that the networks are compared and not the search: the table "one side's cards" of spec 040 on new deals, and a match over all seats.
6. **Klop and berač** are measured first, in the same table, because spec 040 left them out. They do not come up in the network's own play, so the contract is set.
7. **After the test:** the best variant gets one more fine-tune by self-play, with the Default rules (S41 b) and a falling learning rate (D312). There the bidding can change. Its plan, its checks and its yes are separate (D208).

## Acceptance criteria

### The labels

1. A program writes the rows on the processor, the same rows for any number of threads. A row holds only what the seat sees; a test swaps the hidden cards.
2. 200,000 deals for training and 10,000 held back, from seeds that no other measurement used.
3. Python reads a row into the same input and the same legal cards as the engine gives for that position, on 1,000 positions.

### The training

4. The three variants of reading 4, one config each. Same labels, same number of passes.
5. On the rows held back, each variant is nearer to the target than `tarok-c4`. If not, the run stops and gets a written review.
6. Bids, announcements and discards: the same most likely action as `tarok-c4` in at least 98% of 20,000 decisions.

### The test

7. The table "one side's cards": the declarer's mean entry with the variant in defence, and with the variant on the declarer's side, 10,000 new deals, the other side `tarok-c4`. Separate lines for a declarer with a partner and alone.
8. A separate defence network is chosen only if (3) defends better than (1) with its whole 95% interval (D327). The same rule holds for (2) against (1). If both pass, the better mean wins.
9. The chosen variant is better than `tarok-c4` over all seats in 10,000 deals, with and without the search, each with its whole 95% interval above 0.
10. In the spots of the points rule it goes against the rule less often than `tarok-c4` (52.5% and 15.3%). Reported per role.
11. The 20 test hands: no fewer than `tarok-c4`.

### The whole

12. Size and speed in the app: the limit of 15 MB (spec 022, G14) holds for one network. Two networks need about 16.2 MB, so variant 3 needs the user's answer to Batch 72 D. Criterion 10 of spec 040 (300 ms) holds in each case.
13. Tests before the code, a separate review, all suites, CI green, a run log with the hypothesis and the checks written before the run (D269).

## Plan of the runs

| Step | Where | Needs a yes |
|---|---|---|
| Klop and berač in the table of spec 040 | processor | no |
| The labels | processor | no |
| A trial of 50 steps per variant, to measure time and memory | graphics card | yes |
| The three variants | graphics card | yes, after the trial gives the time |
| The final fine-tune | graphics card | yes, with its own plan |

Hypothesis: variant 1 goes against the points rule in under 10% of the spots and defends at least 2 points per deal better than `tarok-c4`, without the search.

## Limits

- The labels carry the faults of the search: `rule-v0` finishes the deals, and the hidden hands are drawn without regard to the bidding.
- Two networks hold twice the weights, so a win of (3) would not say whether the split or the size did it.
- The bidding is not improved by the test itself, only by the fine-tune after it.

## Progress

### The labels (criteria 1 to 3)

- `src/bots/src/labels.rs` and the program `search_labels`. The base seeds are 4242001 (training) and 4242002 (held back). A search of the configs, the specs and the progress log found no earlier use.
- Written on the processor in parts of 1,000 deals into `src/train/runs/s042-labels`, outside git. About 34 rows per deal. A stopped run goes on at the next part.
- Done on 2026-12-18: 200,000 training deals with 6,885,154 rows and 10,000 held-back deals with 344,246 rows. No gap, no seed twice, 32 draws in every row, 25.0% of the cards the network's own draw.
- `tarok_env.Observer` replays a recorded deal and gives each decision's input as the net bot reads it, the called suit as pik included. Python reads the labels with it (`src/train/tarok_train/search_learn.py`).
- Criterion 3 is tested on the 1,110 rows of 32 deals kept in the tests: the legal cards are the same, and `tarok-c4` in Python gives the probabilities the engine's network gave, within 0.002.

### The training code (criteria 4 to 6)

- The three configs are `src/train/configs/search-learn/s042-one.toml`, `s042-defence-head.toml` and `s042-two-networks.toml`. They differ only in the variant.
- Added to reading 3 (Claude's choice): the other outputs (value, q, partner, card locations) are held at `tarok-c4`'s too, because the app's explanations read them.
- The second output of variant 2 is exported as a second whole network, so the test of criterion 7 plays variants 2 and 3 with the same code.

### The table of one side's cards (criterion 7, reading 6)

- The program `side_table`. In klop forehand names klop after three passes, and one seat plays the style.
- A hand good enough for berač did not come up once in 400 random deals. So the table deals the declarer such a hand: the first twelve cards of the shuffled deck that fit the rule of `rule-v0`. The other cards are random.
- Every two lines of the same side are compared on the same deals, with a 95% interval. Criterion 8 reads that.

### The separate review of 2026-12-18

It found no fault in the labels already written. Fixed, with tests:

- In klop the styled seat was always the dealer. It now stands in every place equally often. No klop number had been written.
- In a spot of the points rule the target was the rule's card also where the search had overridden it (0.76% of these spots). It is now the card the agent plays, as reading 2 says. Where the network's own draw was played, the file does not hold the search's card, and the rule's card stands for it.
- Criterion 6 was measured on about 13,100 decisions. The final measure now takes 8,000 held-back deals, over 100,000 decisions, and reports each phase.
- t is picked on the last 2,000 held-back deals. They are used for nothing else.
- A folder of labels with a gap, or with another number of deals than the config, is refused. Only the trial may take a part of them.
- The weights are saved at every measure. A new network's file no longer says that `tarok-c4`'s rule measurements hold for it.

A test of a two-step run found one more fault: the copies that should learn were frozen. Fixed.

A second review looked at these changes. It found no fault in the losses or the labels. Fixed after it: the stop checks of the plan are now in the program; t is picked by the card the network plays, not by its shares; the table of one side's cards has a line over all deals, which criterion 8 reads; three tests claimed more than they tested.

Open, to be checked after the runs and before a release:

- **The king call** has no loss, because the network is asked once per king. It is compared with `tarok-c4`'s calls.
- **Klop, berač and other rules.** (Klop and berač are measured since 2026-12-19, below. Other rules are still open.) The labels hold only the Default rules, so the cards under other rules may get worse. Klop and berač are in the labels since D338. The table of one side's cards measures them for the chosen variant. In klop the main network plays every seat, also in variants 2 and 3, so there the line is `defence=net:` with the main network's file.

### Klop and berač with `tarok-c4` (reading 6), 2026-12-18

3,000 deals each, seeds 88201 (klop) and 88202 (berač). One side's cards are played in another way, the rest is `tarok-c4`. Points per deal, with the 95% interval of the difference. In klop it is the entry of the one seat that plays so; in berač the declarer's entry.

| Who plays in another way | Cards | Points | Against `tarok-c4`'s own cards |
|---|---|---|---|
| one seat in klop | `tarok-c4` | −12.46 | |
| | random | −8.86 | +3.60 (+2.89 to +4.31) |
| | `rule-v0` | −6.88 | +5.58 (+4.84 to +6.32) |
| | `tarok-c4` with the search | −7.56 | +4.89 (+4.22 to +5.57) |
| the defenders in berač | `tarok-c4` | +132.14 | |
| | random | +136.99 | +4.85 (+3.07 to +6.64) |
| | `rule-v0` | +120.47 | −11.67 (−13.78 to −9.55) |
| | `tarok-c4` with the search | +131.48 | −0.65 (−1.82 to +0.52) |
| the declarer in berač | `tarok-c4` | +132.14 | |
| | random | +132.51 | +0.37 (−0.95 to +1.69) |
| | `rule-v0` | +130.74 | −1.40 (−2.83 to +0.03) |
| | `tarok-c4` with the search | +139.70 | +7.56 (+5.94 to +9.18) |

- **In klop the network plays worse than random cards.** The search of the app repairs most of it and reaches about `rule-v0`.
- **Against berač the defenders are weak,** and the search does not help them. `rule-v0` beats the berač in 7.0% of the deals, the network in 2.8%. The hands are good berač hands, so most are won in any case.
- The likely cause, not tested: both contracts hardly come up in the network's own play, so it did not learn them. The labels of D338 are the answer.

### The trial of 50 steps per variant (D335), 2026-12-18

On the GTX 1660 SUPER, 64 deals per step, the labels still being written on the processor.

| Variant | Seconds per step | Highest memory | Three passes (9,375 steps) |
|---|---|---|---|
| one network | 0.52 | 2.6 GB | 1.4 h |
| a defence output | 0.54 | 2.6 GB | 1.4 h |
| two networks | 1.28 | 2.7 GB | 3.3 h |

- Two networks in one pass needed 5.1 GB and 3.95 s per step. They now go backward one after the other. A test shows that the gradients are the same. Blender was open during the repeated trial, so 1.28 s may be too high.
- All three learn. After 50 steps the cross-entropy to the soft target on 1,000 held-back deals fell from 0.550 to 0.526 to 0.527. The search's mean of a card drawn by the network's shares rose from 7.66 to 7.70 points. Part of that can come from sharper shares alone.
- The most likely action before the cards stayed the same in 99.8% of 13,105 held decisions (criterion 6 asks at least 98% of 20,000).
- The two networks saw other deals than the other two, because more label parts were on disk by then. And 50 steps do not tell the variants apart. These weights are not used.

### Klop and berač in the labels (D338)

- The label program sets the contract as the table does. Base seeds: 4242003 and 4242005 for klop, 4242004 and 4242006 for berač (training, held back). 20,000 training deals and 1,000 held-back deals each.
- In berač only the declarer's cards are labelled. The defenders' cards are held at `tarok-c4` (Claude's choice), so that they do not get worse.
- A third review looked at this addition and found nothing that touches the labels or the runs. Its four small points are done: each folder's contract is checked, the short runs do not look at the held-back klop and berač deals, the note on klop above, and some stale text.
- The three runs learn all 240,000 deals in one mixed order. Klop and berač are measured apart at the end, so criteria 5, 6 and 10 stay measures of the contracts the network bids itself.

### t is 2 (2026-12-18)

Three short runs of the variant `one`, 1,000 steps each, measured on the 2,000 held-back deals set apart for it (68,811 card decisions):

| t | Search's mean of the most likely card | Against `tarok-c4` (7.399) | Same action before the cards |
|---|---|---|---|
| 2 | 7.528 | +0.129 | 99.7% |
| 5 | 7.471 | +0.073 | 99.7% |
| 10 | 7.442 | +0.044 | 99.8% |

The hypothesis held: the sharpest target is best. A t under 2 was not tried. These weights are not used.

### The plan of the runs (D269), approved (D339)

1. **Pick t.** Variant `one`, 1,000 steps each with t = 2, 5 and 10, about 10 minutes each. Measured on the 2,000 held-back deals set apart for it. The t wins whose most likely card has the highest mean in the search (`played_value`). That is the card the bot plays. Hypothesis: 2 is nearest to the search's choice, 10 stays too near to `tarok-c4`.
2. **The three runs.** 11,250 steps each (three passes over 240,000 deals), the same deals in the same order, one after the other: about 1.6, 1.7 and at most 4.0 hours. Hypothesis: all three get nearer to the search; the two networks gain most in defence.
3. **Checks on the way,** every 1,000 steps on 1,000 held-back deals. The program stops the run when the cross-entropy is not below `tarok-c4`'s, when fewer than 98% of the decisions before the cards stay the same, or when a loss is not a number. The last good weights stay on disk. A stopped run gets a written review and starts again only after it.
4. **After the runs:** criteria 5 to 8. The search stays in the app whatever the result; only the network under it changes.

### Variant 1, `one`: the run and its table (2026-12-19)

11,250 steps, t = 2. The run took 12.6 hours in place of 1.6. From about step 3,000 the part on the graphics card was slow in long stretches, on average up to 17 s per step over 250 steps. Likely cause: the card's memory was full. Read with the Windows counters: `dwm.exe` 3.9 GB, the training's process 4.1 to 5.2 GB, of 6 GB. The training itself uses at most 2.9 GB; the rest is reserved by PyTorch. The cause is not proven.

On 8,000 held-back deals (275,435 card decisions, 105,193 held decisions): cross-entropy 0.534 against 0.657 for `tarok-c4` (criterion 5 met); the search's mean of the most likely card 8.112 against 7.909; the same action before the cards in 99.7% (criterion 6 met).

One side's cards, without the search, the other side `tarok-c4`. The declarer's mean entry, new deals (10,000 natural, seed 88204; 3,000 klop, 88205; 3,000 berač, 88206):

| Who plays with the variant | `tarok-c4` | Variant | Difference (95%) |
|---|---|---|---|
| the defence, all deals | 25.87 | 25.18 | −0.69 (−1.37 to −0.01) |
| the defence, declarer with a partner | 30.03 | 29.14 | −0.88 (−1.70 to −0.07) |
| the defence, declarer alone | 18.09 | 17.75 | −0.33 (−1.56 to +0.89) |
| the declarer's side, all deals | 25.87 | 27.84 | +1.97 (+1.16 to +2.78) |
| the declarer's side, with a partner | 30.03 | 32.19 | +2.16 (+1.25 to +3.07) |
| the declarer alone | 18.09 | 19.70 | +1.61 (+0.03 to +3.19) |
| one seat in klop | −12.26 | −11.18 | +1.08 (+0.67 to +1.49) |
| the defence in berač | 131.88 | 131.51 | −0.37 (−0.95 to +0.21) |
| the declarer in berač | 131.88 | 139.25 | +7.37 (+5.77 to +8.98) |

A lower number is better for the defence. The variant defends better than `tarok-c4`, but only a little. In klop it stays below what random cards gave in the earlier table (−8.86, other deals).

### Variant 2, `defence-head`: the run and its table (2026-12-19)

11,250 steps, t = 2, 5.9 hours. On the same held-back deals: cross-entropy 0.534, the search's mean of the most likely card 8.113, the same action before the cards in 99.7% (criteria 5 and 6 met).

The same deals as variant 1, without the search:

| Who plays with the variant | `tarok-c4` | `one` | `defence-head` | `defence-head` minus `one` (95%) |
|---|---|---|---|---|
| the defence, all deals | 25.87 | 25.18 | 24.99 | −0.19 (−0.60 to +0.22) |
| the declarer's side, all deals | 25.87 | 27.84 | 27.49 | −0.36 (−0.73 to +0.01) |
| one seat in klop | −12.26 | −11.18 | −11.20 | −0.02 (−0.17 to +0.13) |

In berač the two gave the same results.

The defence apart: with a partner −0.05 (−0.40 to +0.30), declarer alone −0.45 (−1.44 to +0.54). **Variant 2 does not pass criterion 8**: its interval in defence contains 0.

### `one` under the search (2026-12-19)

The app plays with the search, so the same table was run with it. The other side is `tarok-c4` without the search, on the same deals.

| Who searches | No search | Search on `tarok-c4` | Search on `one` | `one` minus `tarok-c4`, both with the search (95%) |
|---|---|---|---|---|
| the defence, all deals | 25.87 | 20.92 | 20.30 | −0.63 (−1.42 to +0.16) |
| the declarer's side, all deals | 25.87 | 31.64 | 31.82 | +0.17 (−0.65 to +1.00) |
| one seat in klop | −12.26 | −7.49 | −6.21 | +1.28 (+0.83 to +1.73) |
| the defence in berač | 131.88 | 131.93 | 131.93 | 0.00 (−0.63 to +0.63) |
| the declarer in berač | 131.88 | 139.86 | 139.95 | +0.09 (−0.09 to +0.28) |

- In this table, under the search, the new network is proven better only in klop. In defence the difference points the right way, but 0 is inside the interval.
- The search itself is worth about 5 points in defence. Without it, `one` gains 0.69 of that.

### `one` over all seats and on the test hands (2026-12-19)

10,000 deals with 8 seatings each, `one` against `tarok-c4`, Default rules. The score is (own entry − mean of the other three) / 50.

| | Seed | `one` ahead by (95%) | In points |
|---|---|---|---|
| without the search (`likely-everywhere`) | 88207 | +0.0097 (+0.0058 to +0.0135) | about +0.5 |
| with the search | 88208 | +0.0064 (+0.0024 to +0.0105) | about +0.3 |

Both intervals lie above 0, so `one` meets criterion 9. The gain is small.

The 20 test hands: the network alone 15 against 14, the bot of the app 16 against 16. `one` meets criterion 11. The call of the king did not change (1 of 2).

### Variant 3, `two-networks`: the run and its table (2026-12-19)

11,250 steps, t = 2, 5.8 hours. On the same held-back deals: cross-entropy 0.533, the search's mean of the most likely card 8.116, the same action before the cards in 99.7% (criteria 5 and 6 met).

The same deals as variant 1, without the search:

| Who plays with the variant | `tarok-c4` | `one` | `two-networks` | `two-networks` minus `one` (95%) |
|---|---|---|---|---|
| the defence, all deals | 25.87 | 25.18 | 24.77 | −0.41 (−0.98 to +0.16) |
| the defence, declarer with a partner | 30.03 | 29.14 | 29.08 | −0.06 (−0.69 to +0.56) |
| the defence, declarer alone | 18.09 | 17.75 | 16.69 | −1.07 (−2.20 to +0.07) |
| the declarer's side, all deals | 25.87 | 27.84 | 27.52 | −0.33 (−0.75 to +0.10) |
| one seat in klop (main network) | −12.26 | −11.18 | −11.05 | +0.12 (−0.10 to +0.34) |
| the defence in berač | 131.88 | 131.51 | 131.79 | +0.28 (−0.20 to +0.76) |

### The choice: one network (criterion 8)

- Neither variant 2 nor variant 3 defends better than `one` with its whole interval. **`one` is chosen.** The download stays under 15 MB, so D336 is not needed.
- The best sign for a separate network is against a declarer who plays alone (−1.07), but 0 is inside the interval. A small gain is not ruled out; it is not shown.
- `one` against the criteria:

| Criterion | Result |
|---|---|
| 5, nearer to the search | met |
| 6, the same before the cards | met, 99.7%; the weakest phase is the discards, 98.8% |
| 9, better over all seats | met, with and without the search |
| 10, the points rule | met: against the rule in 17.6% of 15,958 spots, `tarok-c4` in 36.1%. Declarer 23.1% (41.6%), called partner 21.8% (45.1%), opponent of a declarer with a partner 14.5% (31.7%), opponent of one alone 16.8% (33.6%) |
| 11, the test hands | met, 15 against 14 |
| 12, size and speed | the weights are 7.5 MB, as `tarok-c4`'s. The whole download was not built again and the speed was not measured; the network has the same shape |
| 13, tests, review, CI | the review of the results is done; CI is checked after the push |

- The 36.1% of `tarok-c4` pools the partner's tricks and the opponents' tricks. Spec 040 gave them apart, 52.5% and 15.3%. The split was not measured here.
- **The hypothesis failed.** It said: against the points rule in under 10% of the spots, and at least 2 points better in defence. Measured: 17.6% and 0.69 points. In defence the network learned about a seventh of what the search adds; on the declarer's side a third, for the declarer in berač nearly all.
- The plan's second hypothesis, that two networks gain most in defence, is not shown: theirs is the best mean, but the lead over `one` is within chance.
- The bidding did not change, as intended (reading 3). The king call was compared only on the two test hands. The choices are the same, but on one hand the probability of the king to name fell from 0.43 to 0.24. A larger comparison is needed before a release.
- Also open before a release: the cards under other rules than the Default. Nothing was measured there.

## After the choice (D341, D342; 2026-12-20)

### The search on draws that fit the bids (D342)

A prototype, not in the product; its code is on the local branch `bid-draws`. A pool of redraws is made and weighted by how well the other seats' dealt hands fit their public bids. The weight comes from a model fitted to the bids of bots. 32 or 64 draws are then taken from the pool. Network `one` with the search, defence only, the other side `tarok-c4`. The number is the declarer's mean entry against the present search on the same deals; below 0 is better for the defence.

| Draws | Seed 88221, 10,000 deals | Seed 88222, 20,000 deals |
|---|---|---|
| 32 out of 128 | −0.53 (−1.59 to +0.54) | +0.39 (−0.32 to +1.10) |
| 32 out of 128, half the weight | −0.21 (−1.20 to +0.78) | not measured |
| 64 out of 256 | not measured | −0.29 (−0.96 to +0.37) |

- **No gain is shown.** The two runs of "32 out of 128" together give +0.11 (−0.48 to +0.70).
- On the declarer's side (seed 88221, 32 out of 128) the declarer's entry changes by +0.20 (−0.84 to +1.25); there above 0 is better. This is not shown either.
- The draws themselves do improve. On 500 true deals the declarer's dealt hand holds 5.95 taroks, in the uniform draws 4.65, in the weighted ones 5.63. That better draws of this kind give better cards is not shown. The intervals still allow a gain of up to about 1 point.
- The row "64 out of 256" also has twice the draws, so it does not show the weighting alone.
- The present search is worth 6.1 points to the defence in the second run (5.4 to 6.9) over the base network `tarok-c4` without it.

### What limits the search in defence (diagnosis)

Same table, seed 88223, 20,000 deals, defence only. The true deal is not available to a player. It is used here only to see how much the hidden hands cost.

| Search of the defence | Against no search | Against the present search |
|---|---|---|
| Present: 32 uniform draws | −6.33 (−7.13 to −5.53) | |
| 128 uniform draws | −7.05 (−7.85 to −6.26) | −0.72 (−1.38 to −0.07) |
| The true deal in place of the draws | −11.58 (−12.44 to −10.73) | −5.25 (−6.05 to −4.45) |

- Four times the draws give 0.7 points. It is shown with a partner (−1.27), not alone against the declarer (+0.34, −1.03 to +1.70).
- More draws fit the app's time limit. The same timing with 64 draws gives 4 × p95 = 148 ms, with 128 draws 252 ms (limit 300 ms).
- Knowing every hand gives 5.3 points. That is the most that better draws can give with this finisher (`rule-v0` plays every draw out). No player can reach it.

**Second measurement of 128 draws** (Batch 75 A; base `tarok-c5`, seed 88224, 20,000 new deals, 2026-12-20). The declarer's mean entry, 128 draws against 32. In defence below 0 is better, for the declarer above 0.

| Side that searches | With a partner | Alone | All |
|---|---|---|---|
| Defence | −0.89 (−1.62 to −0.16) | −0.41 (−1.66 to +0.83) | −0.72 (−1.37 to −0.08) |
| Declarer | +0.89 (+0.23 to +1.56) | +0.82 (−0.39 to +2.03) | +0.87 (+0.26 to +1.47) |

- Both conditions of Batch 75 A are met: better in defence with the whole interval, and not worse for the declarer. The declarer gains too.
- For a declarer or defenders who play alone the gain is not shown.
- The search plays on one side at a time here. What both together give against `rule-v0` is not measured.

### What the bids of `tarok-c5` are worth (2026-12-20)

A prototype, no training (`bid_hands` on the local branch `bid-draws`). 32,000 deals (seeds 88292 and 88293), four seats of `tarok-c5` with the search. Each deal is played a second time with the declarer always passing in the bidding. The number is the change for that seat in relative points: its entry minus the mean of the other three. Above 0 means that passing would have been better.

| Hands | Deals | Change by passing |
|---|---|---|
| All | 32,000 | −4.30 (−5.19 to −3.41) |
| Ena | 24,331 | −5.19 (−6.14 to −4.25) |
| Ena with at most 3 taroks | 970 | +8.62 (+4.64 to +12.61) |
| Ena with at most 4 taroks | 4,530 | +2.80 (+1.02 to +4.58) |
| Ena with exactly 4 taroks | 3,560 | +1.22 (−0.77 to +3.20) |
| Solo tri | 7,668 | −1.48 (−3.68 to +0.71) |
| Solo tri with at most 3 taroks from XV up | 4,841 | +3.60 (+0.91 to +6.28) |

- In every deal a seat still bids: one seat in 34%, two in 61%, three in 5%. Most of these bids are right: passing costs the seat 4.3 points on average.
- The network bids ena too often with 3 taroks or fewer. With exactly 4 it is not shown. Solo tri as a whole is not shown to be better than passing. Its row with few high taroks rests on seed 88293; seed 88292 alone gives +1.32 (−3.28 to +5.91).
- A linear rule "pass with this hand" was fitted on the deals of seed 88293 and tested on those of seed 88292. It passes in 31% of the declared deals. It gains +1.09 points per declared deal for the declarer's seat (+0.29 to +1.89). A seat declares in about one deal of four, so this is about 0.3 points per deal and seat. Per passed deal: ena +2.57 (−0.03 to +5.17), solo tri +5.05 (−0.21 to +10.30). The rule also uses the seat's turn and the final contract, which a bidder does not always know yet.
- The rows by number of taroks were chosen after looking at the data. The linear rule is the clean test.
- Not measured: hands with which the network passes and should bid, and a lower bid in place of solo tri.

### The checks before the release of `tarok-c5` (D341)

| Check | Result |
|---|---|
| Golden forward pass | passed |
| The f16 file against the f32 file | h −0.0008 (−0.0058 to +0.0043), no difference shown |
| King call, 2,296 calls | the same king as `tarok-c4` in 90.5%; value −0.045 points per call (−0.129 to +0.039), no difference shown |
| The coach's limits, 600 deals with the search, seed 89001 | 13, 9 and 6 stay. Cost on fresh draws of a card that the search finds surely worse by 6 to 9 points: 3.16 (1.49 to 4.82); by 9 to 13: 7.31 (2.13 to 12.49); by 13 to 22: 10.27 (5.54 to 15.00). The limit of 6 passes narrowly. By 3 to 6 points: 3.78 (1.65 to 5.91), which passes the rule too and is more than the next row; with `tarok-c4` it was 1.88. The limit is not lowered on this one measurement |
| Speed in the app's module under Node (criterion 10 of spec 040), 874 cards | median 13.4 ms, p95 23.7 ms, so 4 × p95 is 95 ms (limit 300 ms), passed |
| The three steps against `rule-v0`, points per deal, seed 40100 | Težko +8.45 (+8.20 to +8.71), Srednje +5.86 (+5.59 to +6.12), Lažje +3.51 (+3.25 to +3.78); `tarok-c4` had +8.27, +5.73 and +4.37 |
| Explanations (G8, G9) | as `tarok-c4`: declarer 71.1% and opponent 87.2%, met; G9 6.2%, not met |

Cards under other rules, 10,000 deals with 8 seatings, without the search. Points per deal with the 95% interval:

| Rules | Seed | Against `tarok-c4` | Seed | Against `rule-v0` |
|---|---|---|---|---|
| S14 b | 88211 | +0.70 (+0.48 to +0.93) | 88214 | +6.80 (+6.54 to +7.06) |
| S18 b | 88212 | +0.34 (+0.16 to +0.52) | 88215 | +6.57 (+6.31 to +6.83) |
| S40 b | 88213 | +0.36 (+0.17 to +0.55) | 88216 | +6.66 (+6.40 to +6.92) |
| pagat.com | 88217 | +0.50 (+0.32 to +0.69) | | not measured |
| Majority | 88218 | +0.57 (+0.34 to +0.80) | | not measured |
| Tarok.net | 88219 | +0.33 (+0.16 to +0.49) | | not measured |

The three single values stay in the list of measured values (spec 036, criterion 31).
