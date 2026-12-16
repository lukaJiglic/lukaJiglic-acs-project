# 042 — The network learns from the search: one network or several

Status: **draft** 2026-12-16; waits for Batch 72.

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

## Readings (Claude's, to be confirmed in Batch 72)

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
