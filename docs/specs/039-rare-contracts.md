# 039 — Training the contracts the network has dropped

Status: **approved** (2026-12-15, D303). In execution. The trial run has its yes (D309).

Tool and model: Claude Code, main session, claude-opus-5-5.

## Goal

The network learns when a rare contract pays. Berač comes first. Odprti berač and barvni valat use the same tool. Play in the common contracts is not weaker.

## Why

**The network plays two contracts.** The model of spec 036's check run bids ena in 37% of its first bids, solo tri in 4%, dve in 2%, and passes the rest. It never bids berač, solo dve, solo ena or solo brez (40,000 first bids, table below). `tarok-c2` plays the same way (spec 033, E3).

**It cannot find its way back alone.** PPO learns only from actions it samples. The highest probability of berač seen in 28,955 bidding decisions is 8.6e-4, the mean 1.1e-6 (spec 037, part 4). A whole run samples it a few times at most.

**Berač is worth points.** Measured by `src/bots/src/contract_prize.rs` on the Default, 40,000 first bids of the model's own auctions (results: `src/bots/results/eval/contract-prize/toggles-check-default.json`). The model is the f32 export of spec 036's check run, update 1,000, SHA-256 `454cbccc…6211731`:

1. At each first bid every legal bid is played out on 64 redraws, `rule-v0` in all seats. The best bid is picked on one half and valued on the other.
2. Second look: the spots where both halves pick the same bid, on 16 fresh redraws. `rule-v0` plays before the first card, the playout bot (`search:16:6`) plays the cards in all seats. At most 300 spots per bid.

| Bid picked over the model's | Share of first bids | Gain per spot, second look (95%) | Better in |
|---|---|---|---|
| berač | 1.06% | **+22.7** (+19.3 to +26.0) | 231 of 300 |
| pass | 5.83% | +4.3 (+2.6 to +6.0) | 175 of 300 |
| ena | 2.88% | +2.1 (+0.6 to +3.6) | 167 of 300 |
| dve | 6.51% | +0.8 (−0.1 to +1.6) | 103 of 300 |
| solo tri | 1.64% | +0.5 (−1.3 to +2.2) | 156 of 300 |
| solo dve | 0.30% | −1.5 (−3.9 to +1.0) | 54 of 119 |
| solo ena | 0.14% | −3.9 (−8.2 to +0.4) | 23 of 56 |

With the switch on (`toggles-check-S6a.json`):

| Bid picked over the model's | Share of first bids | Gain per spot, second look (95%) | Better in |
|---|---|---|---|
| odprti berač | 1.12% | **−14.6** (−19.2 to −10.0) | 91 of 300 |
| berač | 0.09% | +18.5 (+8.7 to +28.4) | 26 of 35 |

**Reading.**

- Berač is worth about 0.24 points per first bid (1.06% × 22.7), if the network learns to play it as well as the playout bot. Spec 036's check run gained 0.58 points per deal under Majority, for scale.
- Odprti berač looks good when `rule-v0` plays all seats: +19.0 over every pick (1.82% of first bids). When the playout bot plays the cards in all seats it loses 14.6. The two are not the same spots: the second covers the first 300 where both halves agree. The likely reason is the open hand, which helps good defenders. It may still pay on a few hands; the average pick does not.
- Pass, ena and dve are shifts between contracts the network does play. The finisher is not the network, so these gains may only say that the network plays ena better than `rule-v0` does. They are no target here.

**Limits of these numbers.** The finisher plays all four seats. The network may play or defend berač worse. Kontra is never said. Only the first bid is measured. The pick still favours the finisher's strong side.

## What exists

- `ppo.py`: the policy loss uses exp(new − old log-probability); `rollout.py` stores the log-probability at the time of the action; frozen and `rule-v0` seats are not stored.
- `rules_check.py` (spec 037 part 4): the expected-tries check.
- `rule-v0`'s berač test (`is_berac_hand`) holds for 310,492 of 3.4 × 10^11 hands, 1 in 1.1 million. It is no guide to which hands to try.

## Readings

1. **Guided bids.** At a trained seat's first bid, if its hand passes the **hand score** of reading 2 and berač is legal, the seat bids berač with probability `share`, drawn by the run's seed. If it wins the auction, it names berač at the contract choice. Every other action in the deal is the network's own. At most one seat per deal is guided, the first that passes.
2. **The hand score** is a small fixed formula over the hand: the number of taroks, the highest tarok, and per suit the number of cards and the lowest and highest rank. It is fitted once (logistic regression) on the prize tool's 40,000 spots and checked on fresh ones. It chooses which hands to try. It is not in the product and the network never sees it.
3. **The loss treats a guided bid as the network's own choice.** The stored log-probability is the network's, not that of the guide. With the true behaviour probability the gradient is weighted by π/μ, about 1e-6 / 1, and nothing is learnt. Treated as its own, a bid that did better than the critic expected is raised, and one that did worse is lowered. The estimate is biased: it counts tried hands more often than the policy would. That is the purpose. The clip (0.2) stops the push once a sample's ratio passes 1.2 or 0.8. It is not a hard bound on the step, because all samples share the weights. At ×1.2 per update, all upwards, 1e-6 to 1e-2 takes 51 updates. That is the best case: an update holds about nine guided bids, and their results differ.
4. **A start-up phase.** The network first has to learn to play and defend berač; until then the bid loses. Nothing stops a losing bid from falling: 100 updates at ×0.8 take 1e-6 to about 2e-16, and the way back alone is over 120 updates at ×1.2. So for the first `warmup` updates (300) a guided bid gives no policy loss at the bid itself. The card play, the critic and the other seats train on these deals as usual. After that the bid's loss is on, and the guided share stays on to the end.
5. **The card play in guided deals is normal training data** for all four seats.
6. **One change per run** (D269): the trial keeps the switch for odprti berač and barvni valat off (`switch_share` 0), as in spec 036's check run.

## Scope

In: the hand score, the guided bids, the checks, one trial run on berač (its own yes), the evaluation. Out: the final agent's run (its own batch); search targets; separate networks (D246).

## Acceptance criteria

### Part 1: the hand score (CPU)

1. The prize tool writes, on request, each spot's hand, the model's bid and each bid's value on the two halves. A seeded run gives the same file twice.
2. The score is fitted on the 40,000 spots and tested on 20,000 fresh ones (another seed). On the hands it passes, berač beats the model's bid by `rule-v0`'s playouts in at least 60% of cases, and it passes at least 0.5% of first bids. If no threshold gives both, the numbers are reported and reading 2 is asked again.
3. The score is the same number in Python and in the test's hand-computed cases. It reads the seat's own hand only.
3a. `new_action_value` takes any contract bid and a rule set (`--bid berac --rules default`). Now it knows only odprti berač and the raise, with the switch on. Without the new arguments it gives the same file as before.

### Part 2: the trainer

4. A section `[guided]` with `share` (0.0 = off), `contract`, `score_file` and `warmup` (updates without the bid's policy loss). With `share = 0.0` a run is bit-equal to one before this spec: weights after 3 updates on the mock and the engine environment.
5. At most one seat per deal is guided, never a frozen or `rule-v0` seat. The bid is made only when legal and only on a hand that passes. A deal without a guided bid is played as before. Tested on 1,000 deals.
6. The stored log-probability of a guided bid is the network's own, and its advantage is computed as for any action. A test with a planted reward for berač raises its probability from below 1e-5 to above 1e-2 on the planted hands in a short run on the mock; with the true behaviour probability stored instead it stays below 1e-4. During the warm-up the bid's own term in the policy loss is exactly zero. A second test plants a berač that loses in the first updates and wins later: with the warm-up the bid rises above 1e-2, without it it does not.
7. The logs hold: guided deals, guided bids made, berač played (guided and own), the declarer's win rate and mean entry in each, and, on hands that pass the score, the mean probability of berač and the share where it is the most likely bid.

### Part 3: the trial (GPU; asked separately, D208)

8. Config: `toggles-check.toml` key by key, except the name, the seed, `[guided]` and the comments. Base: the model of spec 036's check run. 1,000 updates, about 2 hours.
9. **Hypothesis.** By update 1,000 berač is the most likely bid on at least 20% of the passed hands. The yardstick is the most likely bid, because the evaluation plays it (`likely-before-play`). The declarer's win rate in guided deals rises from update 100 to update 300. From update 300 on the mean probability of the bid rises. Strength under the Default does not fall.
10. **Checks that stop the run early**: those of spec 036, criterion 28, with two changes. At least 200 guided bids are made by update 100. The check on the trained seats' mean reward counts only deals without a guided bid, because guided bids may lose at first; the guided deals are logged apart. At update 300 the declarer's mean entry in guided deals is read. If it is still below that of update 100, the warm-up taught nothing and the run stops.
11. **Evaluation**: E1 against the base and against `rule-v0` under the Default (10,000 deals × 8 seatings); E3; the prize tool again on the new model; berač's decision value by `new_action_value` (criterion 3a; the network itself plays on).
12. **Success**, all three: the upper end of h against the base is at least 0; the network's own berač bids have a decision value above 0 with at least 100 decisions; the prize tool's share of missed berač bids falls by at least half.
13. **What each result means**, written now:
    - All met: the final run uses the guided bids, with the same share.
    - The mean probability has risen a hundredfold or more, but berač is the most likely bid on under 20% of the passed hands: it works and is not finished. Criterion 12 cannot pass then, because the tools see only the most likely bid. Next: continue the run (a new yes).
    - The bid stays at zero and berač loses points when played: the network plays it badly. Next: a longer run or a larger share.
    - The bid stays at zero and berač wins points when played: reading 3 does not work. A bug, or the push is too small.
    - Strength falls: the share takes too much training from the rest. Next: half the share.

### All parts

14. Tests pass; a separate review pass over each part's diff; CI green.

## Cost and time

| Step | Claude's working time (estimate, tests included) | Machine time |
|---|---|---|
| Part 1 | under an hour | CPU, measured on the first run |
| Part 2 | one to two hours | – |
| Part 3 | – | about 2 h GPU (spec 036's run: 1 h 56 min). Then on the CPU, as measured there under the Default: 31 min for the match against the base, 16 min against `rule-v0`. E3, the prize tool and `new_action_value` (capped at 6 h) come on top |

The final agent's run was planned from about 21 Dec, the freeze is 5 Jan (D268). The trial fits before it.

## Open points

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | How the network gets to try berač | (a) guided bids on hands a fitted score picks (readings 1 to 5); (b) raise the start probability of berač to about 1% on all hands, once, by its output's bias; (c) train the bid on the prize tool's values as labels | (a) | Berač is right on 1 hand in 100. Under (b) 99 of 100 tries lose, and the network would drop it again before it learns to play it. (c) copies `rule-v0`'s playouts, which are weaker than the network elsewhere. |
| B | The share of passing hands that are guided | (a) one half; (b) one in ten; (c) all | (a) | A run has 512,000 deals with three to four trained seats. If 1% of hands pass, one half gives about 8,000 to 10,000 guided bids, in under 2% of deals. (b) gives under 2,000. Under (c) the network's own bid on those hands is never seen, so the logs cannot show whether it learns. |
| C | Which contracts in the trial | (a) berač only; (b) berač, odprti berač and the raise | (a) | Odprti berač loses on average against good defence. One change per run. |
| D | How the bid survives the updates in which berač still loses | (a) the warm-up of reading 4: 300 updates without the bid's policy loss; (b) a floor: the bid's probability on passed hands may not fall below 1e-6; (c) nothing | (a) | Under (c) the bid can fall so far that 1,000 updates do not bring it back. (b) adds a second loss term with its own weight to tune. (a) is one number, and the logs show at update 300 whether the play was learnt. |
| E | The criteria and readings | (a) approve; (b) correct by number | (a) | – |

## Review of the draft

A separate review pass (2026-12-15) found five faults, corrected above: a losing start could bury the bid (reading 4, open point D); the clip was called a hard bound (reading 3); criterion 11 needed a tool that does not exist (criterion 3a); the hypothesis and the success test used different yardsticks (criteria 9 and 13); the run and match times were wrong.

## Results

The prize tool and its two result files were made as evidence for the draft (2026-12-15).

### Part 1 (2026-12-15)

- The prize tool writes each spot with `--spots`; the same seed gives the same file twice (criterion 1).
- The hand score is fitted on the 40,000 spots and tested on 20,000 fresh first bids. It passes 219 of them (1.1%; 0.5% wanted). Berač beats the model's bid on 71.7% of these (60% wanted), by 15.7 points on average (criterion 2).
- The score gives the numbers computed by hand, and reads the hand only (criterion 3). `new_action_value` takes any bid and a rule set; without the new arguments its file is the same as before (criterion 3a).

### Part 2 (2026-12-15)

- With `share = 0.0` the weights after 3 updates equal those of the code before this spec, on the mock and on the engine (criterion 4).
- Criteria 5 and 7 are tested on 1,000 deals of the mock and on the engine. A dry run on the base model (8,618 deals, CPU, no update) gave 333 candidates and 178 guided bids. That is about 11 guided bids per update at the run's size. The declarers won 63% of them, with a mean entry of +43 points. So the base does not play berač badly, as reading 4 feared.
- **Criterion 6 holds in a weaker form than it was written.** On the mock a planted reward lifts the bid from 1e-6 to above 1e-2 in 20 updates. With the true behaviour probability the bid is at 2.4e-5 then, but it passes 1e-2 about ten updates later: Adam scales a small steady gradient up to a full step. The same holds for the warm-up: without it the bid falls to 1e-38 and still comes back, about ten updates later than with it. The tests read both at a fixed update. So readings 3 and 4 gain time on the mock; they are not the difference between learning and not learning.

Changes after the review pass:

- **The share of Default deals.** It left out the guided deals in the count and kept them in the total, so the check on the rules drawn would have read too low. Fixed.
- **"Own" berači.** After a guided bid another seat may bid berač too, as a reaction to a bid the network would not have made. These are logged apart (`guided/reaction_*`) and are no sign that the network found the contract.
- **The naming.** The log now also holds the network's own probability of naming berač after it won the auction with it (`guided/naming_probability`). On the base it is 16 to 19%.

Known before the start of the run: the policy entropy at the contract choice goes up with the guided bids, because the base is unsure what to name after a guided win. The dry run gives 1.6 to 1.8 times the base run's value, and the check's limit is 2.0. If only this check fails, the number is first compared with `guided/naming_probability` before the run is stopped.
