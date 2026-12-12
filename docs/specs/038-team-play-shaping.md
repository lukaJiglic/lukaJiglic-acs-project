# 038 — team play: what its errors cost, and a first run with reward shaping

Status: **approved** (2026-12-11, D274 to D278), from Batch 50 (D270 to D273). Open points: A (b), the shaping in the policy's advantage only (D274); w = 1.0 (D275); 400 spots per row and 32 redraws if the timing allows (D276); the gate at 0.5 points per seat-deal (D277). Batch 52 (2026-12-12): the gate is met (D279); success amended (D280); yes for the run after part 2's checks (D281).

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
