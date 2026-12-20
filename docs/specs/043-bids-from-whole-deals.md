# 043 — The bids learn from whole deals

Status: **draft** 2026-12-20. The criteria wait for the user's answer to Batch 75. No label and no training step before it (D70, D73, D208).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

The network bids less with weak hands and more surely with good ones, judged by whole deals in which all four seats play with the search. This is the final fine-tune of D312, done in another way than D334 planned.

## Why

- The user, 2026-12-18: in every game at least one agent wants to play ena; the agents do not know how to bid.
- Measured with `tarok-c5` and the search (spec 042, 2026-12-20, 32,000 deals): most bids are right. Ena with at most 3 taroks would be 8.6 points better as a pass. Solo tri with at most 3 taroks from XV up would be 3.6 points better, less surely.
- **This takes the option that D334 turned down.** D334 chose self-play (a) over labels from played-out deals (b), because bids chosen by playouts gave no proven gain. Those playouts were finished by `rule-v0`. Here all four seats play with the search. In self-play the defenders play without the search, which is worth about 6 points in defence. The network would learn to bid against weaker defenders than it meets in the app.
- If the other three pass, the forehand still chooses a contract, klop among them. So the goal is fewer bad bids, not deals without a declarer.

## Readings (to approve)

1. **The decisions.** `tarok-c5` deals with itself. A decision counts if it is a bid or the contract choice after the bidding, and the network gives at least two options 2% or more. One of them is picked at random per deal. The contract choice belongs here, because an ena can be raised to solo tri there.
2. **The labels.** The deal is played to the end once for each option of 2% or more. All four seats play with the search. The result is the seat's entry minus the mean of the other three.
3. **The loss** raises the mean result of the network's own choice over the measured options, and holds it near `tarok-c5` at the same time. The options of one decision share the deal, so the luck of the cards is smaller but not gone: one difference still spreads by about 80 points. That is why many decisions are needed.
4. **What changes.** Bids and the contract choice. Cards, talon, discards, announcements and the king call are held at `tarok-c5`. The king call needs a new term in the trainer; the run of spec 042 did not hold it.
5. **The base** is `tarok-c5`.

## Acceptance criteria

1. A program writes the labels on the processor, the same labels for any number of threads. A row holds only what the seat sees; a test swaps the hidden cards.
2. 100,000 decisions for training and 20,000 held back, from seeds that no other measurement used.
3. On the decisions held back, the mean result of the network's choices is above that of `tarok-c5` with the whole 95% interval. If not, no match is played and the run gets a written review.
4. Against `tarok-c5`, both with the search, 20,000 new deals with 8 seatings: above 0 with the whole 95% interval. If not, `tarok-c5` stays the final agent.
5. On the decisions held back where the two networks choose differently: one row where the new one bids less and one where it bids more. The mean change is above 0 in each. This guards against a network that just passes more.
6. In 20,000 new deals, ena with at most 3 taroks is played at most half as often as with `tarok-c5`.
7. Cards, talon, discards, king call and announcements: the same most likely action as `tarok-c5` in at least 98% of 20,000 decisions, the king call counted alone as well.
8. Golden check, speed, the three steps, the coach's limits and the cards under other rules are measured as for `tarok-c5` before a release.
9. Tests before the code, a separate review, all suites, CI green, a run log with the hypothesis and the checks written before the run (D269).

## Plan of the run (D269)

| Step | Where | Time |
|---|---|---|
| The label program, the new terms in the trainer, their tests | | before the labels |
| The labels, about 300,000 whole deals | processor | about 5 to 8 hours, estimated from 40,000 deals per hour on 7 threads |
| A trial of 50 steps, for time and memory | graphics card | minutes |
| The run | graphics card | given by the trial; stops by itself if the mean of criterion 3 is below 0 at half the steps |
| The matches | processor | a night |

Hypothesis: +0.3 points per deal and seat over `tarok-c5`. A linear rule fitted on 20,000 deals gains 1.1 points per declared deal, which is about 0.3 per deal and seat. The network sees more than that rule, but the labels are noisy.

Fallback: `tarok-c5`. The freeze is 5 January (D268).

## Limits

- The gain is small by nature: most bids are right already.
- The other seats keep their bidding while the labels are made. If all four bid better, the value of a bid can shift.
- A bid with a very low share in the network is not tried, so a bid that it never thinks of is not learned.
