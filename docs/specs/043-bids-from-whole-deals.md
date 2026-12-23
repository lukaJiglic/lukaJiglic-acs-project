# 043 — The bids learn from whole deals

Status: **done; the network of round 2 is released as `tarok-c6` and is the app's agent** (2026-12-22, D350). Criterion 6 was missed (2026-12-21). The readings and the criteria are approved (D344), the form of the run (D346) and the rounds (D347) too. The network of round 2 won the match of criterion 4 (D348). The checks of criterion 8 are done (2026-12-22): every check with a limit is met, except G9, as in every release. The user released it (D350) and kept the coach's Q gap of the bids as it is (D351).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

The network bids less with weak hands and more surely with good ones, judged by whole deals in which all four seats play with the search. This is the final fine-tune of D312, done in another way than D334 planned.

## Why

- The user, 2026-12-18: in every game at least one agent wants to play ena; the agents do not know how to bid.
- Measured with `tarok-c5` and the search (spec 042, 2026-12-20, 32,000 deals): most bids are right. Ena with at most 3 taroks would be 8.6 points better as a pass. Solo tri with at most 3 taroks from XV up would be 3.6 points better, less surely.
- **This takes the option that D334 turned down.** D334 chose self-play (a) over labels from played-out deals (b), because bids chosen by playouts gave no proven gain. Those playouts were finished by `rule-v0`. Here all four seats play with the search. In self-play the defenders play without the search, which is worth about 6 points in defence. The network would learn to bid against weaker defenders than it meets in the app.
- If the other three pass, the forehand still chooses a contract, klop among them. So the goal is fewer bad bids, not deals without a declarer.

## Readings (approved, D344)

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

## How it is built (2026-12-20, written before the run)

The run differs from the plan above, which D344 approved, in three points. The text of the criteria is unchanged. The user approved this form (D346). A separate review read the code before the labels were done.

1. **Only 13 rows learn.** Pass and the 12 contracts have rows of their own in the policy output (slots 0 to 12), and these slots are legal only in the bidding and the contract choice. So only these rows are fitted: 13 × 256 weights and 13 constants out of about 3.6 million numbers. Cards, talon, discards, king call, announcements and all other outputs stay the same bit for bit, so reading 4 and criterion 7 hold by construction and the king call needs no new term. Fewer numbers also learn less from luck, and one result spreads by about 70 points.
2. **The fit has no random steps.** The loss of reading 3 over all decisions is minimised as a whole (`bid_learn.py`, L-BFGS). The old policy's log share counts 2 points, as in the card search (spec 040). How far the rows may move is picked by five-fold cross-validation on the training decisions: each decision is judged by rows that did not see it. This takes the place of the trial of 50 steps and of the stop at half the steps. Options that were not played keep their shares, and so do the bids with one clear option. Those come from 20,000 whole deals of spec 042, because a deal without an open bid gives no label.
3. **The labels are made with 32 draws**, the search at the time of the time estimate. The app takes 128 since D343. The gain from more draws is about the same on both sides (0.72 and 0.87 points, each give or take 0.6), so it should move a bid's worth by little; that is an inference, not a measurement. Criteria 3 and 5 are therefore judged on play with 32 draws, criterion 4 on play with 128.

The plan of the run in this form:

| Check | When | If it fails |
|---|---|---|
| The fit, on throwaway labels: time, memory, the shares equal those of the label program | before the labels are done | fix |
| Cross-validation on the 100,000 training decisions: a gain above 0 with the whole 95% interval, for the best of nine limits | before the held-back labels are read | the run stops and gets a written review |
| Criteria 3 and 5 on the 20,000 held-back decisions, read once (a second reading is refused) | after the final fit | `tarok-c5` stays |
| On the same decisions: the new choice is an option that was not played in at most 0.5%; at most 1% of the bids with one clear option change | after the final fit | `tarok-c5` stays |
| Criteria 4 and 6 | matches on the processor | `tarok-c5` stays |

Trial on 1,800 throwaway decisions (seed 4343990): the whole cross-validation takes 10 minutes and less than 2 GB on the graphics card. The shares agree within 0.000002. Its gain, 1.7 points per decision (0.04 to 3.4), is from too few decisions to say anything.

## Limits

- The gain is small by nature: most bids are right already.
- The other seats keep their bidding while the labels are made. If all four bid better, the value of a bid can shift.
- A bid with a very low share in the network is not tried, so a bid that it never thinks of is not learned.
- Only 13 rows learn, from numbers that were trained for the old bids. What those numbers do not hold about a hand cannot be learned.
- The network's own estimates (Q) and its value output do not learn. The coach and the panel "Zakaj?" show these estimates for bids. Where the new network passes, the old estimate can still rate ena higher, and the coach would then let the ena through. The run reports how often this happens; before a release the user decides what to do about it.
- Criterion 3 is a mean per picked decision, one per deal, and not per deal and seat. It is not to be compared with the +0.3 of the hypothesis.

## Results (2026-12-20)

Labels: 100,327 training decisions from 161,000 whole deals, 20,070 held back. The fit ran on the graphics card in 21 minutes. Files outside git: `src/train/runs/s043-labels/`, `src/train/runs/s043/summary.json`, `src/train/runs/s043/weights/main.safetensors`.

| Check | Result | Met |
|---|---|---|
| Cross-validation, best of nine limits (0.1) | +0.87 per decision (0.70 to 1.05) | yes |
| 3. Held back, the new choices against `tarok-c5` | +0.97 per decision (0.57 to 1.38), 20,000 decisions | yes |
| 5. Where the new network bids less (2,563) | +7.09 (4.13 to 10.04) | yes |
| 5. Where it bids more (535) | +2.47 (−2.83 to 7.77); the mean is above 0, the interval is not | yes, by the mean |
| Options not played among the new choices | 0.005% (limit 0.5%) | yes |
| Sure bids changed | 0.05% (limit 1%) | yes |
| 6. Ena with at most 3 taroks, 20,000 deals (seed 4343101) | 623 with `tarok-c5`, 575 with the new network; at most 311 needed | **no** |
| 4. The match against `tarok-c5` | not played | — |
| 7. Cards, talon, discards, king call, announcements | the same by construction (only the 13 bid rows changed) | yes |

Other numbers from the same runs:

- Held back: passing rises from 44.1% to 53.7% of the decisions. Ena with at most 3 taroks falls from 984 to 692 there; the change gains +1.35 per decision (−0.50 to 3.19).
- 67% of the changed choices go to an option that the old estimates (Q) rate lower. The coach and "Zakaj?" would disagree with the new bids that often.
- Whole auctions, 20,000 deals, all four seats bid by the most likely option, as under the search in the app: `tarok-c5` declares Ena 15,215 times and Solo tri 4,785 times. The new network declares Ena 16,349 times and Solo tri 3,651 times. No other contract and no klop occurs with either network.
- In none of the 20,000 deals do the three seats before forehand all pass. Of the weak enas, 294 are the only bid of the auction and 329 are bid over another bid (`tarok-c5`); 280 and 295 with the new network.

What this says:

- The fit does what it was built to do on single decisions with the other seats fixed: it passes more and gains about 1 point per decision.
- It does not change the auction enough. Mostly it moves Solo tri down to Ena. The weak enas fall by 8%, not by half.
- Criterion 4 was not played: with criterion 6 missed, `tarok-c5` stays whatever it shows, and the match was thought to take about a day of the processor (later estimate: about 6 hours).

Review of the code after the run (a separate Opus agent, 2026-12-20): no wrong sign, leak, fold leak or format mismatch. Two CI faults were fixed: `bid_labels.rs` was missing from the allow-list of `tests/crate_and_view.rs`, and `bid_count.rs` was not formatted. One bias is open: one open decision is picked per deal, so each row enters with probability 1/`open`. The rows are not weighted by `open`, so deals where the other seats had no choice count too much. That leans the fit towards bidding and may explain part of the miss of criterion 6. Criterion 3 is defined per picked decision, so its number stands. A further round weights each row by `open` first. Smaller points: the read-once marker only guards against a second run, not against a deleted file; the sure bids of spec 042 are not checked by seed.

## Results of the three rounds (D347, 2026-12-21)

Each round made 100,000 training decisions and 20,000 held back, with the network of the round before in all four seats, and weighted each row by the open decisions of its deal. Outputs outside git: `src/train/runs/s043-r1` to `s043-r3`, with their labels beside them.

| | Round 1 | Round 2 | Round 3 |
|---|---|---|---|
| Cross-validation, weighted, best limit (0.1 each time) | +0.74 (0.57 to 0.92) | +0.71 (0.53 to 0.90) | +0.26 (0.10 to 0.41) |
| 3. Held back, against the network before | +0.50 (0.13 to 0.87) | +0.73 (0.36 to 1.10) | +0.26 (−0.08 to 0.59), **missed** |
| 5. Where it bids less | +4.42 (1.05 to 7.80) | +5.18 (2.01 to 8.35) | +1.90 (−1.63 to 5.43) |
| 5. Where it bids more | +1.38 (−2.30 to 5.05) | +4.37 (0.54 to 8.20) | +2.73 (−1.52 to 6.98) |
| Options not played; sure bids changed | 0%; 0.02% | 0%; 0.01% | 0%; 0% |
| 6. Weak enas in 20,000 new deals: `tarok-c5`, the network before, the new one | 617, 568, 498 | 605, 485, 410 | 621, 458, 373 |
| 6. At most half of `tarok-c5` | 308 needed, **missed** | 302 needed, **missed** | 310 needed, **missed** |

- The rounds ended with round 3, which missed criterion 3. The last network that passed its checks is that of round 2 (`s043-r2`, sha256 `6989b919…`). It plays a third fewer weak enas than `tarok-c5`.
- The hypothesis (at least a quarter fewer weak enas per round) failed: 12%, 15% and 19% fewer than the round before.
- Criterion 4 was not played in the rounds, as D347 says. D348 allows it for the network of round 2.
- The gains of the rounds are each against the network before, with that network in the other seats. Their sum is not a measured gain over `tarok-c5`.

All networks on the same 20,000 deals (seed 4343121; every count is in `src/bots/results/s043-bid-counts.txt`):

| Network | Ena | Solo tri | Weak enas | of these the only bid | over another bid |
|---|---|---|---|---|---|
| `tarok-c5` | 15,301 | 4,699 | 605 | 257 | 348 |
| first run | 16,356 | 3,644 | 540 | 232 | 308 |
| round 1 | 17,035 | 2,965 | 485 | 211 | 274 |
| round 2 | 17,475 | 2,524 | 410 | 156 | 254 |
| round 3 | 17,663 | 2,336 | 360 | 137 | 223 |

In none of these deals do the three seats before forehand all pass. So the user's remark, that someone wants to play in every game, still holds for every one of these networks.

What the weak enas that are left cost, from the labels of round 3 (made with the network of round 2, which was not fitted to them). Counted are the decisions where it chooses ena and a pass was tried; the number is how much better the pass is, weighted by the open decisions:

| Taroks | Training labels | Held-back labels | Both |
|---|---|---|---|
| at most 3 | +3.8 (1.2 to 6.3), 2,874 | −1.4 (−6.8 to 4.0), 583 | +2.9 (0.6 to 5.2) |
| 4 | +1.1 (−0.3 to 2.4), 8,406 | +2.1 (−1.0 to 5.2), 1,694 | +1.2 (0.0 to 2.5) |

So a small loss is probably left in the weak enas, but the held-back labels alone do not show it. Unweighted, the pass is better in both rows (+3.4, 1.4 to 5.4; +1.8, 0.7 to 2.9).

Review of the rounds (a separate Opus agent, 2026-12-21): no wrong sign, weight, seed or model path. Two limits of the fit it named:

- The smallest of the nine limits (0.1) won in all four runs, so the best one may be smaller still. A looser fit could gain more. This is not tested.
- The fit does not report whether its 200 steps were enough to converge.

## The match (D348, 2026-12-21)

`s043-r2` against `tarok-c5`, both with the search (128 draws), 20,000 new deals with 8 seatings, seed 4343201, 10 threads, 4 h 18 min. Summary: `src/bots/results/s043-r2-vs-tarok-c5-4343201.json`.

**Criterion 4 is met:** h = +0.0111 (+0.0084 to +0.0139), t = 7.9. That is +0.56 points per deal (0.42 to 0.69).

How each side played in this match:

| | `s043-r2` | `tarok-c5` |
|---|---|---|
| Declarer of an ena, per game | 40.1% | 41.1% |
| Ena won | 72.5% | 69.5% |
| Declarer of a solo tri, per game | 6.5% | 12.4% |
| Solo tri won | 81.3% | 75.0% |
| Kontras per game | 0.157 | 0.135 |

- The new network plays half as many solo tri and wins more of both contracts.
- The gain is small: `tarok-c5` was ahead of `tarok-c4` by little too.
- Criterion 6 is still missed (a third fewer weak enas, not half). D348 makes it a reported number.
- The match is played once. It is not made longer.

## The release checks (criterion 8, from 2026-12-21)

The candidate has the working name `tarok-c6`. It is the file of `s043-r2` as `tarok_train.export` writes it, outside git in `src/train/runs/release-c6/` (SHA-256 `019430d0…`). Releasing it is the user's decision. `export.py` now takes the weight file of a run of this spec, because the run writes no training checkpoint. A separate Opus agent reviewed that change: the weights are the same byte for byte; three unclear lines of the `MODEL.md` draft and one traceback were fixed.

| Check | Result |
|---|---|
| Golden check, 10,003 states | passed; the most likely action is the same in 100.00% of the states |
| Play check | not played: the source is f16 already, so the network would play itself |
| Speed, idle processor, 100 deals, 862 cards | median 16.8 ms, p95 37.4 ms, most 54.3 ms; four times p95 is 149 ms, the limit is 300 ms |
| G8, the partner head, declarer | 67.9% (66.8 to 69.0); `tarok-c5` 71.1%. Met |
| G8, opponent | 85.0% (84.4 to 85.7); `tarok-c5` 87.2%. Met |
| G9, the card-location head | 6.4% (6.3 to 6.5); `tarok-c5` 6.2%. Not met, as before |
| G10, Q of the action taken | mean error +1.3, mean absolute error 26.1, correlation 0.62 |

- The heads are the same numbers as in `tarok-c5`. G8 is lower because the bids, and so the hands of the declarers, are others than the ones the head learned from. This cause is inferred, not measured.
- The heads were not trained in this spec; only the bid rows of the policy head were.

Measured on 2026-12-21 and 22. The Rust arena on engine 0.7.0, 10,000 deals × 8 seatings per match, home suits on. Points per deal with 95% intervals; h is half the paired difference (D158).

**The steps of the app**, against `rule-v0`, seed 40100, the same deals as `tarok-c5`'s files:

| Step | `tarok-c6` | `tarok-c5` |
|---|---|---|
| Težko, the search with 128 draws | +8.59 (+8.34 to +8.85) | +8.60 (+8.34 to +8.86) |
| Srednje, T = 1.5 | +5.83 (+5.57 to +6.09) | +5.86 (+5.59 to +6.12) |
| Lažje, T = 3 | +3.62 (+3.36 to +3.88) | +3.51 (+3.25 to +3.78) |

- The steps keep their order and their gaps. Against `rule-v0` the new bids show no gain: the two columns differ by less than their noise. The gain of +0.56 points per deal shows in the match against `tarok-c5` itself.

**Other rules**, the most likely action in every seat, no search (the same form as spec 042's table):

| Rules | Against `tarok-c5` | Against `rule-v0` | `tarok-c5` against `rule-v0` |
|---|---|---|---|
| S14 b | +0.18 (−0.01 to +0.37) | +6.92 (+6.66 to +7.18) | +6.80 (+6.54 to +7.06) |
| S18 b | +0.31 (+0.15 to +0.48) | +6.80 (+6.54 to +7.05) | +6.57 (+6.31 to +6.83) |
| S40 b | +0.20 (+0.02 to +0.38) | +6.81 (+6.55 to +7.07) | +6.66 (+6.40 to +6.92) |
| pagat.com | +0.22 (+0.04 to +0.41) | not measured | not measured |
| Majority | +0.44 (+0.24 to +0.64) | not measured | not measured |
| Tarok.net | +0.07 (−0.07 to +0.22) | not measured | not measured |

- Seeds 4343211 to 4343219. Files in `src/bots/results/eval/spec-043/`. `tarok-c5`'s column is from `src/bots/results/eval/spec-042/`, seeds 88214 to 88216: other deals, so the two columns against `rule-v0` are not paired, and their differences (+0.12 to +0.23) are within the noise.
- Under no rule set is `tarok-c6` worse than `tarok-c5`. Under S14 b and Tarok.net the interval includes 0.

**The coach's numbers** (`python -m tarok_train.coach_rates`, 5,000 deals, the file `release-c6/coach.json`). A move the network plays under 1% of the time costs, before the first card: bidding 283 points (249 to 318; `tarok-c5` 255), contract choice 152 (121 to 184; 202), king call 17 (8 to 25; 15), talon 21 (12 to 30; 23), discard 10 (5 to 14; 18), announcements 366 (278 to 469; 331). Each interval lies above 0 and each mean above 3, so the coach keeps stopping there.

**The coach's limits in card play** (`play_search coach`, 600 deals, seed 89001, the search with 128 draws (`play_choice::REDRAWS`), each card turned down by the search played out on 16 fresh draws):

| Cards surely worse by | Cost on fresh draws | `tarok-c5` |
|---|---|---|
| 3 to 6 points | 3.17 (2.39 to 3.94), 148 cards | 3.6 (2.6 to 4.5) |
| 6 to 9 | 5.39 (3.62 to 7.16), 77 cards | 4.6 (2.7 to 6.6) |
| 9 to 13 | 6.69 (4.19 to 9.20), 70 cards | 6.2 (3.3 to 9.1) |
| 13 to 22 | 11.74 (7.44 to 16.05), 60 cards | 13.1 (7.6 to 18.6) |
| 22 and more | 25.89 (19.01 to 32.78), 73 cards | 33.3 |

- The limits of 13, 9 and 6 points pass the rule (mean above 3, interval above 0) and stay. 3 to 6 passes narrowly again; the lowest limit stays 6 (D345).
- `coach.json` also has the older card-play groups judged by the Q gap. "1% or more, gap 9 or more" fails here: 1.96 (−2.12 to +5.62), against 7.45 (3.43 to 12.19) for `tarok-c5`. The card-play weights of the two networks are the same, so this is a difference of the 400 sampled decisions, not of the networks. The app judges cards by the redraws since spec 040, not by this group. A move under 1% in card play costs 3.72 (0.76 to 6.57).

**What the checks leave open.** Every check that the app relies on is met, except G9, which no release meets. Two points are for the user: the release itself, and what the coach does with the old Q estimates of the bids. The Q outputs did not learn (Limits). Measured on the signal records (5,000 self-play deals each, `src/train/runs/signals-tarok-c{5,6}/decisions.npz`), bids with a choice: the network's most likely bid is not the one its Q rates best in 12.8% of 23,515 bids for `tarok-c6`, against 9.6% of 23,965 for `tarok-c5`. Q rates another bid at least 9 points higher in 3.5% (`tarok-c5` 2.3%). At those bids "Zakaj?" shows a higher estimate for a bid the agent does not play, and the coach lets that bid through. (In the fits, 76% of the bids `s043-r2` changed against `s043-r1` went to an option the old Q rates lower; 67%, 72% and 81% in the other rounds, each against the network before it, `src/train/runs/s043*/summary.json`.)
