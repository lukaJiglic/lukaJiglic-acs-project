# 042 — The network learns from the search: one network or several

Status: **approved** 2026-12-18 (D333 to D337); in execution.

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
- **Klop, berač and other rules.** The labels hold only the Default rules, so the cards under other rules may get worse. Klop and berač are in the labels since D338. The table of one side's cards measures them for the chosen variant. In klop the main network plays every seat, also in variants 2 and 3, so there the line is `defence=net:` with the main network's file.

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
