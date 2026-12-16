# 039 — Training the contracts the network has dropped

Status: **approved** (2026-12-15, D303). Parts 1 to 4 done: runs 1 and 2 (D309) were stopped by their checks, and criterion 12 is missed. Part 5 is built (2026-12-16, D310, D311); its replay test stopped on its first rule, so the new loss was not tried and run 3 did not start (Results). Next: Batch 69.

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

### Part 4: the second run (GPU; D309)

Planned by Claude after the review of run 1 (Results, part 3), under the user's yes of D309 for two runs. Written before the start.

15. Config `rare-berac-2.toml`: `rare-berac.toml` key by key, except the name, the seed (40) and `warmup = 0`. It starts with `--init-from` at run 1's checkpoint of update 300, where the warm-up ended. 1,000 updates. `--init-from` keeps the two networks. The optimiser, the entropy weights, the counters and the random generators start afresh, and the opponent pool holds checkpoint 300 only. So the entropy needs some updates to settle, as in run 1.
16. The log holds the mean advantage at the guided bids and at the guided namings, in points, with their counts.
17. **Checks that stop the run early**: those of criterion 10, but the check on the declarer's entry is replaced by two:
    - At update 100 the mean advantage at the guided bids over updates 51 to 100 is above 0.
    - At update 300 the network's own probability of berač on passing hands (updates 251 to 300) is at least ten times that of updates 1 to 50.
    - A bid with a probability of 0.01 or more passes both, because the critic then expects it and the advantage goes to 0.
    - The exception for the entropy at the contract choice (Results, part 2) stays.
    - A second exception, for `loss/critic` (limit 1.5 times the base). Berač has large results, so each one played raises this loss. In run 1 it was at 1.34 at the end and reached 1.55 over updates 51 to 100. If it is the only check that fails, stays under 2.0, and the berači played per update have risen since updates 1 to 50, the run goes on.
    - The tenfold check says that the bid moves. It does not say that the run will reach criterion 18.
18. **Hypothesis.** The advantage at the bid is about +35 points at the start, so the bid's probability rises from about 5e-7 from the first updates on. By update 1,000 berač is the most likely bid on at least 20% of the passing hands. Strength under the Default does not fall. Evaluation, success and what each result means: criteria 11 to 13, against the same base.

### Part 5: a loss that holds a rare bid (approved 2026-12-16, D310; the yes for the test and one run: D311)

19. **The anchored loss**, for guided actions only (the bid and the naming): −A·Δ + ½·Δ². Δ is the new minus the stored log-probability, and A is the normalised advantage, cut to ±3. The loss is lowest at Δ = A, so it pulls the bid towards a move of at most 3 nats per update, with the same strength from both sides. This is a pull, not a limit: steps can overshoot, and the next update starts from where the last step ended. On picked hands that were not guided, the term ½·Δ² on the slot of berač is added, so the bid is held there too. A key `loss` in `[guided]`: `"clipped"` (as before, bit-equal) or `"anchored"`.
20. Only hands with a score of 1 or more above the threshold are guided. A key `margin`, 0 in the older configs. The logs read the picked hands by the same margin.
21. **A floor** as insurance: on every picked hand, `floor_weight` × max(0, log `floor` − log-probability of berač) is added to the loss. `floor` = 0.01 and `floor_weight` = 1; 0 switches it off. The log holds the share of picked hands under the floor.
22. The log also holds, per update: the lowest and the mean log-probability of berač on the picked hands, its change since the update before, and the largest ratio at a guided action.
23. **A replay test before the run**, with the floor off. It takes optimiser steps, so it needs a yes. All of it runs on copies that are thrown away.
    - 40 single updates from run 2's checkpoint 200 with its saved Adam state, with each loss. The old loss must show at least 3 falls of the mean log-probability of more than 5 nats (run 2 had 12 in the 50 updates after that checkpoint). If it does not, cause 1 is not confirmed, and the work stops there with a report.
    - The new loss must show no fall of more than 5 nats, and a mean change above 0.
    - Then 100 updates in a row from the same checkpoint with the new loss. The cumulative rule of criterion 24 must not fire.
    - **Fixed before the test ran** (2026-12-16), because the text above leaves it open:
      - Each of the 40 updates starts at the checkpoint again and collects its own deals from its own seed. Both losses get the same 40 seeds.
      - Judged is the mean log-probability of berač on one fixed set of hands, before and after the update. These are the hands that pass with the margin of 1 in six collections no update trains on. The change on each update's own hands is reported next to it.
      - The old loss runs as in run 2 (margin 0), the new one as in run 3 (margin 1), both with the floor off.
      - The old loss is tested first. With fewer than 3 falls the test ends there.
      - In the 100 updates in a row the rule of criterion 24 reads the log, as it will in the run. The log's mean is over about 14 other hands at every update. A review found that this alone can fire the rule at checkpoint 200: in 4% of cases at a rise of 0.4 nats per update, in 24% at 0.2. So the fixed hands are read at every update too and reported. The verdict stays with the log, as approved.
      - Known before the test: at checkpoint 200 the mean log-probability is about −30 (six collections, no update), while the four largest falls of run 2 over updates 201 to 250 started between −2.4 and −4.5. In its log 11 of the 99 updates that started under −20 fell by more than 5 (there it is the log of the mean probability). At that rate about 4 falls are expected in 40 updates, and fewer than 3 come up with a probability of about 0.16 although the cause is right.
      - If the test is interrupted, the single updates already made are kept. Interrupted updates in a row are not started again without a new yes, because the total would pass the 180 of D311.
24. **The run**: 1,000 updates from run 1's checkpoint 300, about 2 hours. It stops early if a check of criterion 17 fails, or if the mean log-probability of berač on the picked hands lies more than 5 nats below its best 10-update mean so far. On run 2's log this rule fires at update 89. The floor holds the bid at about 1%, so the exception of criterion 17 for a learned bid counts from 5% here, not from 1%.
25. **Success**, all four: the first two parts of criterion 12; berač is the most likely bid on at least half of the picked hands over the last 100 updates; the share of missed berač bids falls by at least a quarter. Criterion 12 asks for a half. The score without a margin passes only 47% of the hands where berač is better, and the margin keeps about 56% of the passing hands. So a half would need the bid to spread to hands that are never guided.

Expected, to compare with: with the cut at ±3 the mean advantage is +0.74 ± 0.10 on these hands (run 1's checkpoint 300). Half of them are guided and the other half are held, so the bid can rise by about 0.4 nats per update. From 5e-7 to 1% that is about 27 updates, the floor not counted. Run 2 took about 33.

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

### Part 3: run 1, stopped at update 300 (2026-12-15)

`rare-berac-transformer-20261215-2045-transformer`, from spec 036's check run, engine and code as of commit `b7a9e46`. 42 of 43 checks passed at update 300. The one that failed is criterion 10's: the mean entry of the guided declarers was +29.9 points over updates 251 to 300, and +35.5 over updates 51 to 100. The run was stopped by that rule, shortly after update 300. Checkpoint 300 is kept.

**The check could not see what it asks.** The standard error of one 50-update mean is 6 to 19 points. The difference of −5.6 has a standard error of about 23. A few deals with stacked kontras carry the mean.

| Updates | Guided berači | Mean entry | Standard error |
|---|---|---|---|
| 1–50 | 547 | +23.0 | 6.4 |
| 51–100 | 467 | +35.5 | 13.9 |
| 101–150 | 485 | +35.1 | 10.5 |
| 151–200 | 481 | +13.8 | 13.9 |
| 201–250 | 480 | +23.0 | 10.5 |
| 251–300 | 487 | +29.9 | 18.9 |

**What the warm-up did teach.** The loss does not learn from the entry. It learns from the advantage: how much better the deal went than the critic expected, summed over the later decisions with a discount (GAE, lambda 0.95), so that early corrections count more than the final result. That was measured on the base and on checkpoint 300 by self-play with every passing hand guided (60 batches of 2,048 seat-deals, seed 4039, no update step). Files: `src/train/bench_results/039-advantage-base.json` and `039-advantage-300.json`, by `tarok_train.guided_advantage`.

| At the guided bid | Base | Checkpoint 300 |
|---|---|---|
| Guided bids | 1,390 | 1,370 |
| Mean advantage, points | −27.0 ± 9.2 | **+34.7 ± 4.3** |
| Share with an advantage above 0 | 13% | 59% |
| Advantage in the units of the loss (normalised) | −0.90 | +0.85 |
| Guided declarers' win rate | 57.1% | 56.9% |
| Results of at most 80 points | 1% | 61% |

The base's −27.0 mixes two groups. Where the guided seat won the auction (1,313 bids) the advantage was −84.8 ± 2.0, with a mean result of +24. Where another seat overbid (77 bids) it was +959 ± 115: rare deals with very large results. At checkpoint 300 both groups are positive: +36.8 ± 4.7 and +15.7 ± 7.4.

1. The base's critic expected about −87 points right after the bid, and the true mean result was positive. With the bid's loss on from the start, the bid would have been pushed down. Reading 4 was right to hold the loss back, for another reason than the one it gives: the base plays berač well, its critic did not know it.
2. After 300 updates the critic knows. A guided bid now gets a push upwards.
3. The entry did not rise because the stakes fell. At the base almost every guided berač ended at 140 points or more, so a kontra had been said. At checkpoint 300, 61% end at 70. The win rate is the same. The likely reading: the defenders learned that their kontra does not pay.

So the last check of criterion 10 stopped a run in which the critic had learned what it had to. Better play of berač by the declarers is **not** shown: their win rate was 57% over updates 51 to 100 and 54% over 251 to 300, and criterion 9 expected a rise. The check is replaced by criterion 17.

**Not known.** The strength of checkpoint 300 was not measured. Whether the push is enough to bring the bid from 5e-7 to the top is the question of run 2.

### Part 4: run 2, stopped at update 300 (2026-12-15)

`rare-berac-2-20261215-2154-transformer`, from run 1's checkpoint 300, commit `68e3426`. At update 100, 40 of 41 checks passed. Only `loss/critic` failed, at 1.59 times the base; the second exception of criterion 17 covers that. At update 300, 43 of 44 passed, and the probability of the bid failed. The run was stopped by that rule. Checkpoints 100, 200 and 300 are kept.

**The bid was learned, and lost again.** Means over 50 updates, on the hands that pass the score:

| Updates | Probability of berač | Most likely bid on | The network's own berači | Their win rate | Mean advantage at the guided bid |
|---|---|---|---|---|---|
| 1–50 | 6.3% | 5% | 286 | 30% | +39.8 |
| 51–100 | 19.4% | 19% | 597 | 41% | +35.6 |
| 101–150 | 7.4% | 7% | 159 | 45% | +46.0 |
| 151–200 | 1.0% | 1% | 11 | 18% | +50.9 |
| 201–250 | 1.1% | 1% | 11 | 27% | +38.5 |
| 251–300 | 2e-9 | 0% | 0 | – | +62.8 |

The probability peaked at 60% (update 59). Then it fell and came back about four times, with later peaks of 0.4, 0.4 and 0.3, and ended near 1e-39. The mean advantage at the guided bids was above 0 in every one of these windows (below 0 in 46 of the 305 updates). So the push has the right sign on average, and something else takes the bid away.

**Cause 1, the likely one: the clipped loss takes a rising bid down and never repairs a fall.** A separate review found this; the first draft of this section called it a random walk. PPO multiplies a sample's push by the ratio of the new to the stored probability, and clips on one side only:

- The bid rises within an update. The ratio of a guided bid is then far above 1, because the stored probability is tiny. Its push up is clipped. A guided bid with a negative advantage is not clipped, and its push down grows with the ratio. Between a quarter and a half of the guided bids have a negative advantage.
- The bid falls within an update. The ratio goes to 0, and the push up of the good bids goes to 0 with it.

Measured on gradients, without a training step: how far one minibatch moves the mean log-probability of berač on the picked hands, in nats, its momentum included, when the bid has already moved by so much in the update (22 minibatches per checkpoint, with the saved state of Adam; to first order; `src/train/bench_results/039-loss-gradients.json`). "Proposed" is the loss of part 5.

| Already moved by | Old loss, checkpoint 100 | Old, 200 | Proposed, 100 | Proposed, 200 |
|---|---|---|---|---|
| −4 | 0.0 | +0.1 | +1.8 | +2.7 |
| −2 | +0.1 | +0.3 | +1.0 | +1.6 |
| 0 | +0.7 | +1.0 | +0.3 | +0.4 |
| +2 | −2.0 | −4.4 | −0.4 | −0.7 |
| +4 | −5.0 | −6.3 | −1.2 | −1.9 |

The steps are also large for this bid. One coherent step moves berač by 1.4 nats at run 1's checkpoint 300, and by 3.4 and 4.5 at run 2's checkpoints 100 and 200. "Naprej" on the same hands moves by 0.01 at run 1's checkpoint. From update 227 to 228 the mean probability fell from 0.087 to 1e-15. `ppo/approx_kl` stayed at 0.005, because the bid is rare. `loss/policy` showed two large spikes (updates 181 and 231), and no check read them.

Not settled: the estimates are linear. They do not give the largest single falls (30 to 50 nats), and most of those show no spike of the loss. The replay test of part 5 is there to settle it.

**Cause 2: the network bids berač on weaker hands too, and loses there.** Most of its own berači are on hands the score does not pass: over updates 41 to 70 it played about 22 of them per update, while the 11 passing hands left to it, at a probability of 0.3, account for about 3. They won 30 to 45%, the guided ones 50 to 58%. The value falls quickly with the score. Checkpoint 300 of run 1, 50 batches, all hands guided down to 3 below the threshold (`src/train/bench_results/039-value-by-score-run1-300.json`):

| Score above the threshold | Bids | Mean advantage | Result when played | Won |
|---|---|---|---|---|
| under −2 | 1,988 | −17 ± 6 | −105 ± 12 | 27% |
| −2 to −1.5 | 681 | −7 ± 10 | −95 ± 19 | 36% |
| −1.5 to −1 | 558 | +19 ± 11 | −40 ± 20 | 35% |
| −1 to 0 | 769 | +29 ± 10 | −21 ± 18 | 42% |
| 0 to 1 | 483 | +31 ± 12 | −38 ± 28 | 48% |
| 1 and more | 619 | +83 ± 12 | +71 ± 24 | 58% |

Against what the network does by itself on the same kind of hand, the review measured a gain of +66 ± 10 points at 1 and above, and +18 ± 12 between 0 and 1 (four checkpoints together). So the clear gain is on 56% of the picked hands. The likely link: to the network the hands are similar, so a loss on the weak ones also takes the bid from the good ones. This was not tested apart from cause 1. It can have played a part in the decline over updates 69 to 93. It cannot explain the final collapse: after update 154 the network played only 11 berači of its own.

**What this means** (criterion 13). No case written there fits: the bid rose a hundred-thousandfold, was the most likely bid on a third of the passing hands over updates 51 to 70, and did not stay. Criterion 12 is missed, because the network of checkpoint 300 bids no berač. Nothing is released from runs 1 and 2.

**Strength.** Checkpoint 300, f32 export, 10,000 deals × 8 seatings under the Default against the base (seed 39311): +0.02 points per deal (−0.23 to +0.28). Against `rule-v0` (seed 36905): +6.61 (+6.33 to +6.90); the base on the same deals +5.68 (+5.39 to +5.98). The difference is +0.93 ± 0.41, the two intervals taken as independent. It plays ena and solo tri only (E3: 7,102 and 2,897 of 10,000 deals; the base 7,670 and 2,330). So after 600 more updates, with guided bids in them, the network is stronger against the rule bot and no difference shows against the base. Against the rule bot it plays dve again (4.0% of deal-plays, the base under 0.1%). It was measured under the Default only. Files: `src/bots/results/eval/rare-berac-2-300/`.

**To watch.** The gain of a guided berač over the network's own bid fell over the checkpoints: +64, +52, +38, +20 points (± 12 to 21). The defenders may be learning to play against it.

### Part 5: the build (2026-12-16)

| Criterion | What was built | Result |
|---|---|---|
| 19 | `ppo.guided_policy_loss`, key `loss`. Values and slopes computed by hand. With `"clipped"` and no floor the weights equal those of the code before, bit for bit, on the mock and on the engine | pass |
| 20 | Key `margin`, for the guided bids and for the logs | pass |
| 21 | Keys `floor` and `floor_weight`. A floor together with a warm-up is refused: it would raise the bid before the loss is on | pass |
| 22 | `guided/logp_mean`, `guided/logp_min`, `guided/logp_change`, `guided/under_floor`, `guided/log_ratio_max`, `loss/guided`. The largest ratio is logged as its logarithm, because the ratio itself can overflow and a number that is not finite stops a run | pass |
| 23 | `tarok_train.replay` | built and run: **stopped, not passed** (below) |
| 24 | `rare-berac-3.toml`; `rules_check.bid_fall`; the 5% limit in a run with a floor | built. The run did not start (D311) |

A gap the review found: with the floor on, a learnt bid can fall from 60% back to 1% and the rule of criterion 24 does not fire, because that is a fall of 4 nats. The check now prints a line "REPORT: the bid was learnt and has fallen back". It does not stop the run; criterion 25 decides at the end.

### Part 5: the replay test, stopped (2026-12-16)

**The result.** The test of criterion 23 did not pass. The old loss showed 2 falls of more than 5 nats in 40 updates; 3 were required. So by the rule fixed before the test, cause 1 is not confirmed and the work stops. The new loss was not run. Run 3 did not start, and D311 gives no further run. File: `src/train/bench_results/039-replay.json`.

Measured with the old loss, 40 single updates from run 2's checkpoint 200, on 72 fixed hands that no update trains on. The unit is nats of the mean log-probability of berač. On each update's own guided hands the picture is the same: mean −0.97 ± 0.35, 16 rises, and 3 falls of more than 5 nats (−5.38, −6.03, −6.23). The criterion names the fixed hands, so the verdict stays:

| | Updates | Mean change | Updates with a rise |
|---|---|---|---|
| All | 40 | −0.84 (± 0.32, standard error) | 16 |
| Mean advantage of the guided bids above 0 | 30 | −0.64 (± 0.39) | 16 |
| Mean advantage 0 or below | 10 | −1.45 (± 0.49) | 0 |

- The two largest falls are −5.12 and −5.07. The largest rise is +4.44.
- The mean advantage of the guided bids was +35 points, and above 0 in 30 of the 40 updates.
- The start lies at −30.0. At that value berač is never bid.

**The review** (D269).

- *What the numbers say for cause 1.* The old loss takes the bid down on average although the advantage asks for it to go up. That is the direction cause 1 predicts. But the 10 updates with an advantage of 0 or below give 43% of the whole fall. In the 30 others the 95% interval is about −1.43 to +0.16, so a fall is not shown there.
- *What they say against it.* The large falls are rarer than expected: 2 and not about 4. Both lie just over the limit. One of them (seed 43028, −5.07) had a mean advantage of −88 points, so the bid was meant to fall. Only the other (seed 43027, −5.12, advantage +46) fits cause 1.
- *The test was weak.* It counted rare large falls, at a start where the bid is already lost. Before the test, the chance of fewer than 3 falls with a right diagnosis was put at 0.16. The mean change over all 40 updates uses every update and not two of them.
- *The mistake.* The main criterion should have been the mean change, and the test should have run both losses. As it was built, a stop on the old loss says nothing about the new one.
- *Not known.* Whether the new loss holds the bid. No update with it has been made on the real network.

**Ways on** (Batch 69 A). Run the half that was not tested, with a criterion on the mean; leave berač out of the final agent; or teach the bid from played-out deals as labels. The first changes a criterion after its numbers were seen. This is said openly in the batch, and it needs a new yes (D208).
