# 038 — team play: what its errors cost, and a first run with reward shaping

Status: **approved** (2026-12-11, D274 to D278), from Batch 50 (D270 to D273). Open points: A (b), the shaping in the policy's advantage only (D274); w = 1.0 (D275); 400 spots per row and 32 redraws if the timing allows (D276); the gate at 0.5 points per seat-deal (D277). Batch 52 (2026-12-12): the gate is met (D279); success amended (D280); yes for the run after part 2's checks (D281). Run and evaluation done 2026-12-12: success (criterion 16) missed on smearing, both strength conditions met. Batch 58 answered (D289 to D291): released as `tarok-c3`. Control run (part 4) done 2026-12-12, evaluated 2026-12-13: no strength and no lower part 1 cost from the shaping shown; the extra takes are consistent with the shaping. Batch 59 answered (D292 to D294): team play paused, not closed; spec 036 starts from `tarok-c3`; the control's weights stay unreleased.

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

Find out how many points `tarok-c2`'s team-play errors cost (part 1). Then test one change in training that should fix them: reward shaping by the team's card-point lead (parts 2 and 3). The run is planned before it starts (D269): what it tests, what each result would mean, and the checks that catch a broken run early.

## Why

- D263: the user saw the agents not cooperate in team play. E7 (spec 033 Results) confirms one part of it: `tarok-c2` gives a winning teammate its highest-point card in 26% to 34% of spots with a choice; `rule-v0` does it in 37% to 66%.
- E7's criterion 14 casts doubt on the size of the cost. With a partner known, `tarok-c2`'s opponents smear in 27% of spots, `rule-v0`'s in 63%. Yet the declarer side gets only 0.6 card points more under `tarok-c2`'s play than when `rule-v0` plays the same deals out. Part 1 measures the cost directly (D270).
- D271 to D273: the first run is a fine-tune of `tarok-c2` with shaping, 1,000 updates, with success fixed before the run.
- D266, D267: the final agent, frozen on 5 Jan (D268), has team play.

## What exists (checked in the code, 2026-12-11)

- `src/bots/src/team_play.rs`: E7's spots (a teammate wins the trick so far, the seat has more than one legal card), the three groups, the true teams, `rule-v0`'s choice in the same view. `src/bots/src/bin/team_play.rs` runs it on a model's self-play with the choice rule `likely-before-play` (cards drawn from the policy at temperature 1).
- `src/bots/src/redraw.rs`: `redraw(game, seat, stream)` deals the hidden cards again with the seat's knowledge kept; the public actions replay as legal on the draw (spec 033, criteria 1 to 3).
- `src/bots/src/net.rs`: the network as a bot in Rust (f32 or f16 weights), as the arena plays it.
- `src/engine/src/encode/reward.rs`: one reward per seat at the end of the deal, (own entry − mean of the other three) / 50, in ten parts; the part at index 1 is the difference (card points − 35, rounded to 5).
- `src/engine/src/points.rs`: a card is worth its value − 2/3; a pile is counted in thirds and rounded once.
- `src/train/tarok_train/ppo.py`: `gae` pays the reward of each part once, after the seat's last decision (gamma 1.0, lambda 0.95). The critic predicts each part; the policy uses the sum of the parts' advantages. `realised_return` trains the actor's value head and Q head and gives `critic/explained_variance`.
- `src/train/tarok_train/train.py`: `LATER_KEYS` lets a checkpoint made before a new config key be resumed.
- `src/engine/src/vecenv.rs`: rewards arrive in the step where the deal ends; nothing per trick reaches the trainer. Every decision is a step, forced ones too, so every seat bids before the first trick.
- `tarok-c2`: `src/train/runs/finetune-c1-early-transformer-20261208-234949/checkpoint-001000.pt`, config `finetune-c1-early.toml` (`models/tarok-c2/MODEL.md`).

## Readings (Claude's, to be confirmed)

1. **The cost of a card (part 1).** Spots come from `tarok-c2`'s self-play with E7's rule `likely-before-play`. At a spot, redraw the hidden cards R times from the seat's knowledge. On each draw, play each legal card, then finish the deal with `tarok-c2` in all four seats by the rule `likely` (the most likely action everywhere). A card's value is the mean of the seat's paper reward × 50 over the draws. Every card of a spot uses the same draws, so the differences are paired.
2. **The best card, cross-fitted.** The best card is picked on one half of the draws and its value measured on the other half; then the halves swap and the two results are averaged. A maximum over noisy means is biased upwards; the split removes that. It errs the other way: the measured best is at or below the true best, so the losses come out low. The estimate is conservative.
3. **Loss.** The loss of a choice is the best card's value minus that choice's value, as in reading 2. It is measured for the card the model played, for the model's expected choice (each legal card's loss weighted by the policy's probability), for `rule-v0`'s card and for the highest-point card (ties broken on each fold's picking half; in the true-deal check, by the mean over all draws). A loss can come out below zero; it is reported as measured.
4. **Cost per seat-deal, in E1's unit.** The mean loss per spot times the spots per seat-deal (spots per deal / 4), halved. Halved because E1's h is half of the difference between two seats (spec 033, E8 notes). So the cost reads like E1's points per deal and can be set against `tarok-c2`'s +4.47 over `rule-v0`. Losses at successive spots of a deal do not simply add; the sum is an estimate, not a bound.
5. **The prior of the draws.** A redraw is uniform over the deals that fit the public actions; it ignores what the bids and plays suggest. So "best" is relative to that prior. A second check uses the true hidden deal: the paired loss of the model's card against `rule-v0`'s card and the highest-point card, one playout per card on the true cards. It picks no best, so it has no selection bias.
6. **The lead.** For a seat in tri, dve, ena or solo (with or without the talon), the lead L is half of (its team's card points − the other team's card points), from completed tricks only, with the true teams, counted as `points.rs` counts (value − 2/3 per card, not rounded; 6L is a whole number). The discard and the rest of the talon are not in L. L is 0 before the first trick and in klop, berač, odprti berač, valat and barvni valat, where card points do not decide the score.
7. **The potential.** Φ is the difference part's formula applied to the running lead. The seats of the declarer's side enter L, the others 0; then Φ_i = w × (own entry − mean of the other three) / 50. With a partner that gives each seat of the declarer's side (2/3) × L / 50 and each opponent −(2/3) × L / 50; in a solo the declarer L / 50 and each defender −L / 150, as the difference part pays. Kontra, which multiplies the difference, is left out.
8. **The shaping term.** At each of a seat's decisions k the trainer records Φ_k. The seat gets F_k = Φ_{k+1} − Φ_k after decision k, with Φ after its last decision set to 0. Every seat bids before the first trick, so Φ at its first decision is 0 and the F of a seat-deal sum to zero. The deal's total reward is unchanged.
9. **What the shaping can and cannot do.** Open point A.
   - (a) F enters the difference part of `gae`, and the critic learns the shaped values. Once the critic has learned them, the advantages equal the unshaped ones exactly. The push exists only while the critic lags, which in a fine-tune is a short transient. Ng, Harada and Russell (ICML 1999; known result, not re-read here) give an unchanged goal; that holds here trivially, since every deal's F sum to zero. Their result says nothing about faster learning.
   - (b) F enters only the policy's advantage, as its own term with no critic: S_k = Σ_{j≥k} λ^{j−k} F_j. The critic, the value heads, the Q head and `realised_return` stay as they are. With lambda 1, S_k = −Φ_k, a pure state baseline with no effect. With lambda 0.95, S_k = −Φ_k + 0.05 × Σ_{j≥k} 0.95^{j−k} Φ_{j+1}: it rewards holding a lead over the next tricks. This is a real push, but it values card points a little beyond their effect on the score. The deal's total is unchanged; what the policy is pushed toward is not quite. w sets how much.
   - **Amended by D283 (2026-12-12):** the advantage gains S_k + Φ_k, the push alone. The −Φ_k part depends on the state alone; its expected gradient is 0 before normalisation and clipping, but it adds noise.

## Acceptance criteria

### Part 1: what team-play errors cost (D270), on the CPU

1. `src/bots/src/team_cost.rs` and `src/bots/src/bin/team_cost.rs`: readings 1 to 5. A sample of N spots per E7 row (open point C), seeded. The playouts run `tarok-c2` with f32 weights.
2. Output: `src/bots/results/eval/tarok-c2/team-cost.json` with, per E7 row and in all: spots, spots per seat-deal; the mean loss of the played card, of the expected choice, of `rule-v0`'s card and of the highest-point card, each with a 95% interval over spots; the cost per seat-deal (reading 4); the share of spots where the played card is the measured best; the same split for spots where the values differ and where some card takes the trick and some leaves it; the true-deal check of reading 5.
3. Tests, written first, in `src/bots/tests/team_cost.rs`: (a) with R draws, every legal card of a spot gets the same R draws; (b) on a spot with one card that wins the deal and others that lose it, that card is the best and the others' losses are positive; (c) the best card is picked on one half and measured on the other (a planted pick on all draws fails a test); (d) the playouts of a card replay the public actions as in the redraw; (e) the expected loss weights the losses by the policy's probabilities; (f) a seeded run gives the same file twice.
4. A timing sample of 50 spots first; the full run is started only if its estimate fits open point C. Its run time, seed and engine version are in the Results.
5. Results in this spec: the table, and a reading of what the numbers say about the size of the problem and where it sits. Then the gate of open point D.

### Part 2: the shaping in training (D271)

6. `src/engine/src/vecenv.rs` gives, after every step, each seat's 6L (reading 6) as a new output, 4 integers per table. Tests in Rust: 0 before the first trick and in every contract listed in reading 6; on a hand-written dve deal, 6L after each trick matches a hand count for all four seats; the two teams' values are opposite; the discard and the talon are left out; the true teams are used while the partner is hidden; in a solo the three defenders share one value.
7. `src/train/tarok_train`: the rollout stores Φ (reading 7) at each decision; `ppo.prepare` adds the shaping where open point A puts it. `realised_return` stays unshaped. A new key `shaping_weight` (w) in `[ppo]`, also in `LATER_KEYS` with the value 0.0, so older checkpoints resume. Every existing config gets `shaping_weight = 0.0`, so its runs are unchanged.
8. Tests in Python, written first: (a) with w = 0 the advantages and returns equal the current code's on a stored batch; (b) the F of each seat-deal sum to zero within 1e-6; (c) Φ after the last decision is 0 (a planted fault that leaves it out fails); (d) a seat's Φ uses its own side and reading 7's formula (a planted fault with the declarer's value for all seats fails); (e) `realised_return` is the same with w = 0 and w = 1; (f) the monitors of criterion 9 are computed on a mock batch as by hand.
9. New monitors per update: `shaping/mean_abs` (the mean |F|); `shaping/sum_abs_max` (the largest |sum of F| of a seat-deal, at most 1e-6); `shaping/adv_mean_abs` (the mean |shaped advantage − unshaped advantage|, which shows whether the push is there; since D283 the push is read from `shaping/push_mean_abs`, the mean |S + Φ|); the value loss of the difference part on its own.
10. A smoke run of 20 updates with the run's config on the GPU: no error, `shaping/sum_abs_max` at most 1e-6, the deal sums of the reward 0 (spec 012's check).

### Part 3: the run (D272, D273); only after the gate of open point D and an explicit yes (D208)

11. Config `src/train/configs/team-shaping-c2.toml`: `finetune-c1-early.toml` key by key, except the run name, a new seed, `shaping_weight` (open point B), and the comments. Started with `--init-from` on `tarok-c2`'s checkpoint, 1,000 updates.
12. **Hypothesis.** Card points won or lost in a trick reach the seat's advantage soon after the trick, not only through the final score. So a card that gives a teammate points gets its own push. The agent should give a winning teammate its highest-point card more often and take a teammate's trick less often, with no loss of strength. Under open point A (a) the push lasts only while the critic lags; under (b) it lasts the whole run.
13. **Checks that catch a broken run early**, read at update 100 and at each checkpoint: `shaping/sum_abs_max` at most 1e-6; the deal sums of the reward 0; `shaping/adv_mean_abs` above 0; no NaN; each phase's entropy within half and twice of `tarok-c2`'s mean over its last 100 updates. Under (b) the value loss of each part also stays under 1.5 times that same level (the critic's targets do not change). Under (a) the difference part's value loss jumps at the start; it must fall back under twice `tarok-c2`'s level by update 200. A failed check stops the run and is reported.
14. **E7 at checkpoints 500 and 1,000** (about 2 min each on the CPU), to see the direction during the run. Not a stop rule.
15. **Evaluation of checkpoint 1,000**, f32 export: E1 against `rule-v0` (seed 33103, the deals of `tarok-c2`'s E1) and against `tarok-c2` (10,000 deals × 8 seatings, new seed); E7 (seed 33801, as for `tarok-c2`); E8 against `tarok-c2`; part 1's measurement on the new model.
16. **Success (D273, amended by D280)**, all three:
    - in E7's two rows where the partner is known, the smearing share rises by 10 percentage points or more; the other three rows are reported (D280, amends D273);
    - against `tarok-c2`, the upper end of the interval of h is at least 0;
    - against `rule-v0`, the upper end of the new model's interval is at least +4.47.
17. **What each result means**, written now:
    - All three met: the shaping works. A batch on whether it goes into the final agent's run and whether the model is released.
    - Smearing rises, strength falls: w too high, or the shaping values card points beyond the score. Next: a smaller w, read with part 1.
    - Smearing does not rise: the push is too weak or gone (`shaping/adv_mean_abs` shows which). Next: open point A (b) if (a) ran, or a larger w.
    - Smearing rises, strength unchanged, part 1's cost falls: a partial success; the batch says whether to keep it.
    - The share of takes from a teammate (E7, 52% to 81% now) is read beside smearing. It should fall; if it rises while smearing rises, the seat may be giving points but taking tricks it should leave.
    - Any miss: a written review of bugs, settings and measurement before the next variant (D269). The variants are another w, the other form of open point A, part 1 redone on the new model, or the shaping in the final agent's run from scratch (D267).
18. Results: the run log in `docs/progress.md`, the numbers and the reading in this spec. Weights go to `models/` only after a separate decision.

### All parts

19. Tests pass: `cargo test` (engine and bots), `pytest`, `python tools/check_skeleton.py`. A separate review pass over each part's diff before its commit. CI green after the push.

## Open points (Batch 51, answered: D274 to D278, all as recommended)

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Where the shaping enters (reading 9) | (a) in the difference part, learned by the critic; (b) its own term in the policy's advantage, no critic | (b) | Under (a) the push fades once the critic learns the shaped values, which a fine-tune does quickly. (b) keeps the push for the whole run and leaves the critic alone. It values card points a little beyond the score; the strength criteria guard that. |
| B | The weight w | (a) 1.0: Φ on the difference part's own scale (reading 7); (b) 0.5; (c) 2.0 | (a) | Under (b) of A, the push is then about half the lead held over the next tricks. |
| C | Part 1's sample | (a) 400 spots per E7 row (2,000 spots), 32 draws per spot, if the timing says at most 12 h; (b) 200 spots, 16 draws | (a) | An interval per row in one night on the CPU. |
| D | The gate before the run | (a) the run is asked for if the cost at team spots is at least 0.5 points per seat-deal in E1's unit (reading 4); below that, a new batch; (b) the run regardless | (a) | If the errors cost little, the run would fix the wrong thing. 0.5 is about a tenth of `tarok-c2`'s +4.47 over `rule-v0`. |
| E | The criteria above | (a) approved; (b) changes | (a) | They follow Batch 50, with A as amended here. |

## Results

### Part 1 (2026-12-12): what team-play errors cost

Run: `team_cost` with `tarok-c2`'s f32 export (`src/train/runs/finetune-c1-early-transformer-20261208-234949/export-f32/model.safetensors`), 400 spots per E7 row, 32 draws per spot, seed 38100, engine 0.5.1. The spots come from 1,000 deals of self-play. 2,000 spots measured in 4,542 s (76 min) on the CPU; no spot ran out of draws; 2 spots fell outside the five rows. Output: `src/bots/results/eval/tarok-c2/team-cost.json`.

The f32 export is the training run's export, not the f16 release file in `models/tarok-c2`. The two differ only in rounding.

Losses are per spot, in the seat's paper reward × 50, cross-fitted (readings 2 and 3). The cost is per seat-deal in E1's unit (reading 4). 95% intervals, clustered by deal.

| E7 row | spots per seat-deal | loss of the played card | expected loss | loss of `rule-v0`'s card | loss of the highest card | played card is best | true deal: `rule-v0` − played | cost per seat-deal |
|---|---|---|---|---|---|---|---|---|
| partner, declarer's side, hidden | 0.28 | +0.29 (−0.12 to +0.70) | +0.36 | +0.52 | +2.57 | 39% | −2.10 (−3.34 to −0.86) | +0.05 (−0.00 to +0.10) |
| partner, declarer's side, known | 0.35 | +1.39 (+0.45 to +2.34) | +1.32 | +1.60 | +1.20 | 39% | +0.91 (−0.42 to +2.24) | +0.23 (+0.07 to +0.39) |
| partner, opponents, hidden | 0.18 | −0.00 (−0.31 to +0.31) | −0.01 | +0.25 | +0.31 | 37% | +0.44 (−1.85 to +2.74) | −0.00 (−0.03 to +0.03) |
| partner, opponents, known | 0.30 | +1.10 (+0.14 to +2.07) | +1.17 | +0.54 | +0.92 | 42% | −2.31 (−3.71 to −0.91) | +0.18 (+0.03 to +0.32) |
| declarer alone, opponents | 0.79 | +0.17 (−0.04 to +0.38) | +0.17 | +0.03 | +0.31 | 38% | −1.48 (−3.93 to +0.97) | +0.07 (−0.01 to +0.15) |
| all spots (rows weighted equally; cost weighted by rate) | 1.91 | +0.59 (+0.26 to +0.92) | +0.60 | +0.59 | +1.06 | 39% | −0.91 (−1.66 to −0.15) | **+0.53 (+0.29 to +0.76)** |

The cost column uses the expected loss. With the played card's loss it is nearly the same (+0.52 over all rows). The true-deal column is a value difference: negative means the played card scored more on the real cards. Per row, the true-deal highest card minus played is −2.28, −1.15, +1.27, −1.62 and −0.74. The all-rows cost interval treats the rows as independent; they share the 1,000 deals, so it may be a little narrow.

**Reading.**

- Size: the errors at team spots cost about half a point per seat-deal. That is about an eighth of `tarok-c2`'s +4.47 against `rule-v0`. The interval is wide: +0.29 to +0.76.
- Where by row: about three quarters (0.41 of 0.53) sits in the two rows where the partner is known. Where the partner is hidden, the cost is near zero. The defenders of a declarer alone add 0.07.
- Where by spot: the cost is in which card to give when the trick's winner is already fixed (+0.52). Spots where a card could take the teammate's trick cost nothing measurable (+0.00). So the problem is what the seat gives, not that it takes a teammate's trick.
- `rule-v0`'s card is level with the played card over all spots (paired difference −0.01, −0.25 to +0.24). Per row the differences are within noise.
- The highest card is clearly worse only where the partner is hidden: +2.28 per spot on the declarer's side (paired, +1.55 to +3.02). Where the partner is known it is level with the played card (−0.20 and −0.19, intervals across zero). In the fixed-winner spots of those two rows it loses less than the played card (1.23 against 2.09; 0.81 against 1.41), but the paired intervals cross zero. This weakly supports giving more points where the partner is known.
- The true-deal check compares the played card only with `rule-v0`'s card and the highest card, never with the best card. Over all spots, on the real cards, the played card beats `rule-v0`'s card by 0.91 points per spot (0.15 to 1.66). It beats the highest card by 0.90 (0.04 to 1.77). The redraw sees no gap to `rule-v0`'s card. So the redraw may misjudge the model's card. It does not confirm the cost in the largest row either: there `rule-v0`'s card does better on the real cards (+0.91, −0.42 to +2.24).
- Two causes of a gap between the redraw and the real cards are possible; neither is tested. The redraw draws hidden hands uniformly, while the model reads the bidding and play. In a redraw, the other seats may hold cards that do not fit their own past play.
- The played card is counted best in 39% of spots. Exact ties go to the first legal card, so this share understates how often the played card is a best card.

**Gate (D277).** The point estimate, +0.53, is at the gate of 0.5. The interval reaches down to +0.29, and the true-deal check says the redraw may misjudge the model's card. Whether the gate is met is a reading the user makes: Batch 52.

**What this means for the hypothesis (criterion 12) and for success (criterion 16).** Giving the highest card is clearly costly where the partner is hidden and level or slightly better where the partner is known. D273's smearing condition asks for a rise in all five rows, including the hidden-partner rows where smearing costs. The shaping uses the true teams while the partner is hidden too (reading 6), so it also pushes there. The take share that criterion 17 reads beside smearing costs nothing measurable now. Batch 52 asks whether the success criteria change.

### Part 2 (2026-12-12): the shaping in training

Built: `src/engine/src/encode/potential.rs` (the lead and the potential), a new observation field `potential` in `src/engine/src/vecenv.rs` and the binding `src/train/tarok_env/src/lib.rs`, the rollout field and `ppo.shaping_terms` / `ppo.shaping_stats` in `src/train/tarok_train/`, the key `shaping_weight` in every config (0.0) and in `LATER_KEYS`, and the run config `src/train/configs/team-shaping-c2.toml` (criterion 11: `finetune-c1-early.toml` with another name, seed 38 and w = 1.0).

Tests written first: 7 Rust tests (5 in `potential.rs`, 1 in `src/engine/tests/vecenv.rs`) and 20 Python tests in `src/train/tests/test_spec038.py`. Planted faults, each caught: another seat's potential in the observation; valat counted as a card-point contract; only the declarer's tricks counted; the partner left out; Φ after the last decision left out; the potential dropped in `train.py`.

Departures from the criteria as written:

- Criterion 6 asked for each seat's 6L, 4 integers per table. The engine gives one float per table instead: the acting seat's potential, reading 7's formula already applied. The trainer needs only that seat's Φ, and the formula is tested once in Rust.
- Criterion 6's hand-written dve deal is replaced by a count by hand on 300 seeded deals of tri, dve, ena and solo tri, after tricks 1, 4, 8 and 12. The count uses its own card values and finds the partner from the dealt hands, not from the engine's teams.
- Odprti berač and barvni valat cannot be reached while their switch is off (D44, D247). Their zero is in the code (`counts_card_points`) but not reached by a test; klop, berač and valat are.
- Criterion 9 has one more monitor, `shaping/push_mean_abs`: the mean |S + Φ|. S holds −Φ, a term of the state alone that moves no expected gradient (reading 9 b). So `shaping/adv_mean_abs` stays above 0 even with no push; criterion 17's "push too weak or gone" is read from `push_mean_abs`.
- A config with w above 0 must have gamma 1.0: F has no discount.

Smoke run (criterion 10): `team-shaping-c2.toml` with `--init-from` `tarok-c2`'s checkpoint, 20 updates on the GPU, 707,003 decisions in 145 s, run folder `src/train/runs/smoke-team-shaping-c2-transformer-20261212-124647`. No error, no illegal action. `shaping/sum_abs_max` at most 1.1e-16; the deal sums of the reward at most 7.2e-7 (spec 012's check). `shaping/mean_abs` 0.028; `shaping/adv_mean_abs` 0.046 to 0.050; `shaping/push_mean_abs` 0.018 to 0.020. So about 60% of |S| is the −Φ term. The difference part's critic loss fell from 0.0099 to 0.0044 over the 20 updates. This smoke run used S; after D283 it was repeated with S + Φ (below).

D283 (Batch 53): the advantage gains S + Φ. `ppo.prepare` adds both; `ppo.shaping_phi` gives Φ to both places. A test at w = 1 and w = 2 checks the term and fails on the code before D283. The second smoke run, with S + Φ (run folder `src/train/runs/smoke-team-shaping-c2-transformer-20261212-133556`): 20 updates, 703,366 decisions in 155 s, exit 0, no illegal action. `shaping/sum_abs_max` at most 8.3e-17; deal sums at most 7.2e-7; `shaping/push_mean_abs`, now the term the advantage gains, 0.018 to 0.020; `shaping/adv_mean_abs` 0.046 to 0.050. An Opus review of the change found no blocking issue; its five minor points are applied.

The review pass (Opus) found 8 points. Fixed: the test of spec 016 that lists config names; the missing tests of criterion 6; a lost potential that would switch the shaping off unseen (now a test and an error in `prepare`); gamma; the precision of `sum_abs_max`. Point 4, the −Φ term in S, is a choice for the user: Batch 53.

### Part 3 (2026-12-12): the run and its evaluation

Run: `src/train/configs/team-shaping-c2.toml`, `--init-from` `tarok-c2`'s checkpoint, started at commit `4959492`. 1,000 updates, 35,478,766 decisions in 7,715 s (2 h 9 min), exit 0. Run folder `src/train/runs/team-shaping-c2-transformer-20261212-133909`, log `src/train/runs/team-shaping-c2.log`.

Early checks (criterion 13), at update 100 and at checkpoints 500 and 1,000: all pass. `shaping/sum_abs_max` at most 1e-16; deal sums at most 1e-5; no NaN; each phase's entropy within 0.79 and 1.15 times `tarok-c2`'s level; `loss/critic` 0.107 at the end, limit 0.151. The push was steady: `shaping/push_mean_abs` 0.0197 over updates 1 to 100, 0.0190 over 401 to 500, 0.0192 over 901 to 1,000. `loss/critic_difference` 0.0053, 0.0066, 0.0058 over the same windows.

Evaluation (criterion 15), on the f32 export `src/train/runs/team-shaping-c2-transformer-20261212-133909/export-1000-f32/model.safetensors` (the golden check passes). Files in `src/bots/results/eval/team-shaping-c2/`: `ladder.json`, `paired.json`, `team-play.json`, `team-cost.json`, one JSON per E1 opponent. E7 at checkpoints 500 and 1,000 (f16 exports) is in `src/bots/results/eval/team-shaping-c2-500/` and `-1000/`.

**E1** (10,000 deals, eight seatings, points per seat-deal, 95% interval):

| Opponent | seed | `tarok-c2` | `team-shaping-c2` |
|---|---|---|---|
| random | 33101 | +1,270.7 | +1,338.3 (+1,323.4 to +1,353.2) |
| silent-random | 33102 | +294.6 | +315.3 (+312.9 to +317.7) |
| `rule-v0` | 33103 | +4.47 (+4.17 to +4.76) | **+5.80 (+5.51 to +6.09)** |
| `tarok-c1` | 33104 | +0.92 (+0.64 to +1.20) | +1.46 (+1.19 to +1.74) |
| `tarok-c2` | 33105 | — | **+0.75 (+0.50 to +1.00)** |

**E8 against `tarok-c2`** (seed 33105, by the contract the seat declared, relative unit): where the new model declared solo tri, +5.78 (+3.00 to +8.56; 3,547 seat-deals); where it declared ena, +1.39 (+0.23 to +2.56); where the seat declared nothing, +1.03 (+0.59 to +1.47). Where `tarok-c2` declared solo tri from the same seat, the new model in that seat scored +5.47 (+2.61 to +8.32). The gain sits in solo tri and in the seats that do not declare.

**E7** (seed 33801, f32; smearing share of the model's choices, `tarok-c2` → new, difference with a 95% interval; then the share of takes from a teammate):

| Row | smearing | difference | takes from a teammate |
|---|---|---|---|
| with a partner, declarer's side, partner known | 31.0% → 35.1% | +4.1 (+1.7 to +6.6) | 80.8% → 76.0% |
| with a partner, the seats not called, partner known | 27.1% → 35.0% | +7.8 (+5.1 to +10.5) | 58.0% → 68.9% |
| with a partner, declarer's side, partner hidden | 31.8% → 31.3% | −0.5 (−2.7 to +1.8) | 66.5% → 66.1% |
| with a partner, the seats not called, partner hidden | 26.4% → 33.7% | +7.4 (+4.3 to +10.5) | 58.9% → 59.7% |
| defenders of a declarer alone | 34.4% → 44.5% | +10.1 (+8.5 to +11.8) | 51.9% → 61.4% |

Over the run, the two partner-known rows went 31.0 → 32.9 → 35.1 and 27.1 → 33.8 → 34.9 (`tarok-c2`, checkpoint 500, checkpoint 1,000; f16 exports). Card points of the model's side against the same deals played out by `rule-v0`: +0.53 with a partner (`tarok-c2` +0.56), +1.53 with a declarer alone (`tarok-c2` +1.97).

**Part 1's measurement on the new model** (`team_cost`, 400 spots per row, 32 draws, seed 38100, 2,000 spots in 6,425 s). The spots come from the new model's self-play, and its playouts use the new model. So the yardstick moved with the model; the two columns are not one scale.

| Row | `tarok-c2`: expected loss / cost | new: expected loss / cost | new: loss of the highest card | new: played loss at take-or-keep spots |
|---|---|---|---|---|
| declarer's side, partner hidden | 0.36 / 0.05 | 0.41 / 0.06 | 2.56 | 0.00 (−0.56 to +0.56) |
| declarer's side, partner known | 1.32 / 0.23 | 0.69 / 0.13 | 2.05 | 0.82 (−0.02 to +1.65) |
| the seats not called, partner hidden | −0.01 / −0.00 | 0.00 / 0.00 | 0.49 | −0.05 (−0.68 to +0.58) |
| the seats not called, partner known | 1.17 / 0.18 | 0.60 / 0.09 | 0.93 | 0.86 (+0.09 to +1.63) |
| defenders of a declarer alone | 0.17 / 0.07 | 0.28 / 0.11 | 0.39 | 0.51 (+0.15 to +0.88) |
| all rows, cost per seat-deal | **+0.53 (+0.29 to +0.76)** | **+0.39 (+0.29 to +0.50)** | | |

Under `tarok-c2` the take-or-keep spots cost nothing measurable: −1.15, −0.01 and +0.26 per spot in the two partner-known rows and the defenders' row. On the real cards (reading 5), the new model's card scores more than `rule-v0`'s card in every row's point estimate (by 0.43 to 1.49 per spot), but every interval crosses 0. It scores more than the highest card in every row (by 0.45 to 2.95); in the last three rows the interval crosses 0.

**Success (criterion 16, D280): not met.**

- Smearing in the two partner-known rows: +4.1 and +7.8. Neither reaches +10. **Missed.**
- Against `tarok-c2`, the upper end of h's interval is at least 0: +1.00. **Met**; the whole interval is above 0.
- Against `rule-v0`, the upper end is at least +4.47: +6.09. **Met**; the point estimate +5.80 is above `tarok-c2`'s whole interval.

Of criterion 17's readings, the nearest is "smearing rises, strength unchanged, part 1's cost falls: a partial success". Here strength rose.

**Review (D269).** Bugs, settings, measurement.

- Bugs: none found. The monitors held for the whole run; the push was the same at the end as at the start. Smearing did not rise in the one row where part 1 says it costs most (declarer's side, partner hidden, highest-card loss +2.56). So the push likely did not override the score there (inferred).
- Settings: w = 1 gave a push of 0.019 per decision in the reward's unit, about 1 point of the score. It was steady over the run. Between checkpoints 500 and 1,000 the partner-known rows moved +2.2 and +1.1, both within noise (about ±2.4). The run does not show whether more updates would raise them.
- Measurement, the target: the +10 points were set before the run, as a proxy for better team play. Part 1 on the new model says that, at the declarer's side's partner-known spots, the highest card loses 2.05 per spot and the played card 0.63. More smearing there would cost points by this measure, though the yardstick is the new model's own play.
- Measurement, the takes: the share of takes from a teammate rose in two rows (+10.9 and +9.5), and those spots now cost a little (0.86 and 0.51 per spot). This is criterion 17's warning. A likely cause (inferred, not tested): the potential counts the team's card points. A point card that overtakes a teammate's trick adds the same points to the team as the same card given to it. The shaping cannot tell the two apart; only the next lead differs.
- The strength gain has a confound: the new model also had 1,000 more updates than `tarok-c2`. `tarok-c2` gained +0.92 over `tarok-c1` from 1,000 updates without shaping, though that run also changed the entropy targets (D211). Only a run with w = 0 and everything else the same can split the gain between the shaping and the extra training. Batch 58 asks for it.

Weights are not in `models/` (criterion 18): Batch 58.

### Part 4 (2026-12-12): the control run (D289) and its plan (D269)

Batch 58 answered (D289 to D291). The new model is released as `tarok-c3` (D290, criterion 18).

**Run.** `src/train/configs/team-control-c2.toml`: `team-shaping-c2.toml` key by key, except the name and `shaping_weight = 0.0`. Same seed (38), same start (`tarok-c2`), 1,000 updates. Started 2026-12-12 20:45, folder `src/train/runs/team-control-c2-transformer-20261212-204510`. This plan was written during its first 100 updates.

**What it tests.** Spec 038's gain has two possible causes: the shaping, and 1,000 more updates. The control run has only the second.

**Early checks.** Criterion 13's checks, read at update 100 and at each checkpoint, with one change: the shaping monitors (`shaping/push_mean_abs`, `shaping/adv_mean_abs`, `shaping/mean_abs`, `shaping/sum_abs_max`) are 0 at every update. Each phase's entropy stays within half and twice `tarok-c2`'s level. `loss/critic` stays under 1.5 times `tarok-c2`'s level. No NaN. A failed check stops the run. For comparison, spec 038's run had 100-update window means of `loss/critic` 0.087 to 0.113 and `loss/critic_difference` 0.005 to 0.007.

Checks at update 643: shaping monitors 0; entropy per phase 0.87 to 1.22 times `tarok-c2`'s level; `loss/critic` 0.98 to 1.06 times (window means 0.097 to 0.109); `loss/critic_difference` window means 0.005 to 0.007; no NaN.

**Evaluation**, f32 export of checkpoint 1,000, all 10,000 deals × 8 seatings:

- E1 against `tarok-c2` on spec 038's deals (seed 33105) and against `rule-v0` (seed 33103; added to D289's list): the control's numbers beside `tarok-c3`'s.
- `tarok-c3` against the control, new seed 38901: the direct test of the shaping.
- E7, seed 33801: smearing and take shares beside `tarok-c2` and `tarok-c3`.

**What each result means.**

"Near" means the 95% interval of the difference covers 0, on the same E7 deals. There is one run per arm. Same seed and start do not give the same path once the gradients differ. So a gap between the two runs also holds run-to-run training noise; each reading below is consistent with its cause, not a proof of it.

| Result | Reading |
|---|---|
| `tarok-c3` against the control: interval of h above 0 | Consistent with the shaping adding strength beyond the extra updates. |
| interval across 0, and the control against `tarok-c2` well above 0 (near `tarok-c3`'s +0.75) | No strength from the shaping shown; the gain is consistent with the extra training. |
| interval across 0, and the control against `tarok-c2` near 0 | Inconclusive: neither cause is shown. |
| interval below 0 | The shaping is consistent with costing strength. If the control is also above `tarok-c2`, the gain came from the extra updates despite the shaping. |
| control's take shares near `tarok-c2`'s | The extra takes are consistent with the shaping causing them; next variant per D291: a potential that does not pay for overtaking a teammate. |
| control's take shares near `tarok-c3`'s | The extra takes are consistent with more training, not the shaping. |
| control's smearing near `tarok-c3`'s | The smearing rise is not shown to be the shaping's. |
| control's smearing near `tarok-c2`'s | The smearing rise is consistent with the shaping's. |
| in between (near neither) | Both causes may add to it; reported as it is. |

### Part 4 results (2026-12-13)

**Run.** Finished 2026-12-12 at 22:52 with exit 0: 1,000 updates, 35,435,115 decisions in 7,621 s (2 h 7 min). Final checks over the last 100 updates, against `tarok-c2`'s last 100: entropy ratio per phase 0.90 (bidding), 0.97 (contract choice), 0.94 (king call), 1.06 (talon pick), 0.96 (discard), 1.00 (announcements), 0.92 (play); `loss/critic` 0.109, 1.08 times; shaping monitors 0 at every update; no NaN. All pass.

**Strength.** f32 export of checkpoint 1,000 (`src/train/runs/team-control-c2-transformer-20261212-204510/export-1000-f32/model.safetensors`, not in `models/`). Results in `src/bots/results/eval/team-control-c2/`.

E1, points per seat-deal with a 95% interval:

| Opponent | Seed | control | `tarok-c3` |
|---|---|---|---|
| random | 33101 | +1,313.4 (+1,298.6 to +1,328.2) | +1,338.3 (+1,323.4 to +1,353.2) |
| silent-random | 33102 | +309.8 (+307.4 to +312.3) | +315.3 (+312.9 to +317.7) |
| `rule-v0` | 33103 | +5.82 (+5.52 to +6.12) | +5.80 (+5.51 to +6.09) |
| `tarok-c1` | 33104 | +1.20 (+0.93 to +1.46) | +1.46 (+1.19 to +1.74) |
| `tarok-c2` | 33105 | **+0.78 (+0.52 to +1.05)** | +0.75 (+0.50 to +1.00) |

`tarok-c3` against the control (seed 38901, 10,000 deals × 8 seatings, 1,800 s): h −0.0014 (−0.0066 to +0.0037), that is **−0.07 points per seat-deal (−0.33 to +0.19)**. No difference shown. 80 of 80 exported records replay to the same entries.

E8 against `tarok-c2` (seed 33105, relative unit, by the contract the control declared): solo tri +4.11 (+0.85 to +7.38), ena +2.05 (+0.84 to +3.26), no contract +1.23 (+0.72 to +1.75). `tarok-c3`'s gain sat in the same places: solo tri +5.78, ena +1.39, no contract +1.03.

**E7** (seed 33801, f32). Shares of the model's choices; each difference with a 95% interval for two independent shares. The deal seeds are the same, but each model bids its own contracts, so the spots differ in number and kind. One deal gives several spots, so the true intervals are somewhat wider. Two calls of "not near" below are close to the edge: smearing at the declarer's side, partner known (+1.2 at the low end), and takes at the seats not called, partner known (+1.5).

Smearing (the highest-point card given to a winning teammate):

| Row | `tarok-c2` | control | `tarok-c3` | control − `tarok-c2` | `tarok-c3` − control |
|---|---|---|---|---|---|
| declarer's side, partner known | 31.0% | 31.5% | 35.1% | +0.5 (−2.0 to +2.9) | +3.7 (+1.2 to +6.2) |
| the seats not called, partner known | 27.1% | 33.8% | 35.0% | +6.7 (+3.9 to +9.4) | +1.2 (−1.8 to +4.1) |
| declarer's side, partner hidden | 31.8% | 27.1% | 31.3% | −4.7 (−6.9 to −2.5) | +4.2 (+2.1 to +6.3) |
| the seats not called, partner hidden | 26.4% | 32.6% | 33.7% | +6.2 (+3.1 to +9.3) | +1.2 (−2.0 to +4.3) |
| defenders of a declarer alone | 34.4% | 38.5% | 44.5% | +4.1 (+2.4 to +5.9) | +6.0 (+4.1 to +7.8) |

Takes from a teammate (at spots where some card takes the trick and some leaves it):

| Row | `tarok-c2` | control | `tarok-c3` | control − `tarok-c2` | `tarok-c3` − control |
|---|---|---|---|---|---|
| declarer's side, partner known | 80.8% | 74.2% | 76.0% | −6.6 (−10.8 to −2.5) | +1.9 (−2.5 to +6.3) |
| the seats not called, partner known | 58.0% | 62.3% | 68.9% | +4.3 (−0.7 to +9.3) | +6.6 (+1.5 to +11.6) |
| declarer's side, partner hidden | 66.5% | 57.0% | 66.1% | −9.6 (−12.7 to −6.4) | +9.2 (+6.1 to +12.2) |
| the seats not called, partner hidden | 58.9% | 62.1% | 59.7% | +3.1 (−1.8 to +8.1) | −2.4 (−7.1 to +2.4) |
| defenders of a declarer alone | 51.9% | 52.9% | 61.4% | +1.1 (−1.8 to +3.9) | +8.4 (+5.6 to +11.3) |

Card points of the model's side against the same deals played out by `rule-v0`: with a partner +0.86 (+0.53 to +1.19), with a declarer alone +1.84 (+1.42 to +2.26). `tarok-c3`: +0.53 (+0.22 to +0.85) and +1.53 (+1.16 to +1.90). `tarok-c2`: +0.56 (+0.22 to +0.89) and +1.97 (+1.57 to +2.36).

**Reading, by part 4's table.**

- Strength: the interval of `tarok-c3` against the control crosses 0. The control against `tarok-c2` is +0.78, near `tarok-c3`'s +0.75. Row 2 applies: no strength from the shaping shown; the gain is consistent with the extra 1,000 updates.
- Takes, the two rows where `tarok-c3`'s takes rose (the seats not called with the partner known; the defenders of a declarer alone): the control is near `tarok-c2` and below `tarok-c3`. Row 5 applies: the extra takes are consistent with the shaping causing them. By D291 the next variant is then a potential that does not pay for overtaking a teammate.
- Takes, the other rows. Declarer's side, partner known: the control is near `tarok-c3`, so by row 6 this fall is consistent with more training. Declarer's side, partner hidden: the control fell to 57.0%, below both models (66.5% and 66.1%); no row of the table covers this. The seats not called, partner hidden: the control is near both; no reading applies.
- Smearing, the two partner-known rows of criterion 16. At the declarer's side the control is near `tarok-c2`: the rise is consistent with the shaping's. At the seats not called the control is near `tarok-c3`: the rise is not shown to be the shaping's.
- Smearing, the other rows. The seats not called, partner hidden: near `tarok-c3`. The defenders: in between (near neither), so both causes may add to it. Declarer's side, partner hidden: the control fell below both models; no row of the table covers this.
- In short: the shaping at w = 1 showed no strength gain. In two rows `tarok-c3` smears more than both other models, and in two it takes more from a teammate than both. This is consistent with the shaping. In a third row (declarer's side, partner hidden) the control fell below both. The control showed no strength difference from `tarok-c3` (−0.07, −0.33 to +0.19). Whether the shaping lowered part 1's cost is read from the control's own measurement below; part 3's numbers were measured with `tarok-c3`'s own play.

**Part 1's cost on the control** (`team_cost`, as in part 3: 400 spots per row, 32 draws, seed 38100; 2,000 spots in 4,158 s; output `src/bots/results/eval/team-control-c2/team-cost.json`). The spots came from 500 deals of self-play (`tarok-c3`: 1,000); the tool stops once every row is full. Each model is measured on spots from its own self-play, with its own playouts. So each column has its own yardstick; the columns are not one scale.

| Row | `tarok-c3`: expected loss / cost | control: expected loss / cost | control: loss of the highest card | control: played loss at take-or-keep spots (spots) | `tarok-c3`: the same |
|---|---|---|---|---|---|
| declarer's side, partner hidden | 0.41 / 0.06 | 0.48 / 0.10 | 2.64 | 0.68 (−0.09 to +1.46) (136) | 0.00 (−0.56 to +0.56) (167) |
| declarer's side, partner known | 0.69 / 0.13 | 0.64 / 0.11 | 1.42 | 0.53 (−1.01 to +2.08) (75) | 0.82 (−0.02 to +1.65) (88) |
| the seats not called, partner hidden | 0.00 / 0.00 | 0.05 / 0.01 | 0.51 | −0.38 (−0.90 to +0.13) (118) | −0.05 (−0.68 to +0.58) (113) |
| the seats not called, partner known | 0.60 / 0.09 | 0.70 / 0.10 | 1.24 | 1.01 (+0.18 to +1.84) (81) | 0.86 (+0.09 to +1.63) (67) |
| defenders of a declarer alone | 0.28 / 0.11 | 0.24 / 0.08 | 0.27 | 0.36 (−0.07 to +0.79) (116) | 0.51 (+0.15 to +0.88) (94) |
| all rows, cost per seat-deal | **+0.39 (+0.29 to +0.50)** | **+0.39 (+0.24 to +0.55)** | | | |

`tarok-c2` measured +0.53 (+0.29 to +0.76) on its own yardstick.

**Reading, with part 1's cost (D291: strength and part 1's cost).**

- Both models measure +0.39 per seat-deal, each on its own yardstick. No difference is shown. Both are below `tarok-c2`'s +0.53, but the intervals overlap, so no fall is shown either.
- At the take-or-keep spots no difference is shown between the models. The intervals are wide (67 to 167 spots per row); a difference of the size seen in part 3 would not be detected.
- On D291's yardstick the shaping at w = 1 showed no gain. E7's shares differ between the two runs, but no difference in points is shown. With one run per arm, the run-to-run spread of E7's shares is not known; the control itself moved up to 9.6 points from `tarok-c2`.

**Review (D269).** Bugs: none found. The control's shaping monitors were 0, its checks passed, and 80 of 80 records replay. Settings: one weight (w = 1) and one run per arm; a different w or a longer run is not tested. Measurement: the own-play yardstick differs between the arms, so the cost columns are not one scale. The E7 intervals treat spots as independent, though one deal gives several. Improvements this suggests:

- Measure both models' costs on one shared set of spots with one fixed finisher, so the columns are one scale.
- A second seed per arm, to size the run-to-run spread of E7's shares and of strength.
- E7 intervals clustered by deal.
- Part 1 covers only card play where a teammate already wins the trick. Leads, partner finding, the king call and bidding are not measured. A wider cost measure would show where the room for team play is.

These were options for Batch 59. Batch 59 decided (D292): a team-play batch from these follows if time is left before 5 Jan.
