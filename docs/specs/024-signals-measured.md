# 024 — The network's signals measured

Status: **done** (2026-12-07): criteria 1 to 25 met; G8 met, G9 not met; pooled by π, Q overrates only actions the network plays with π under 1%; its gaps overstate the smaller losses. Approved 2026-12-07 (D196): criteria 1 to 25 and the five readings; B (a), C (c), D (a), E (a).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

Measure how far the released network's own signals can be trusted, before the app explains anything with them. The signals are the Q head, the value head's ten score parts, the partner head and the card-location head of `tarok-c1`. The output is a set of numbers with intervals, one file of them next to the weights, and a proposal of the coach and review thresholds for the user to decide.

## Why

- D82 puts explanations next (step 6). Specs 001 to 023 cover steps 0 to 4.
- D16 builds explanations on the network's signals and templates. `research/07` (f) puts "intrinsic signals" first and says explanations built on Q are only as faithful as Q is accurate (check D6).
- D93 (coach) and D95 (review grades) set their thresholds "after Q calibration (G10)". Nothing measures that yet.
- G8, G9 and G10 are "not measured" or "not started" in `docs/sprint-1.md`. The numbers are refreshed on 12 Dec (D193). This spec can finish before then.
- A known risk, inferred from the training code: the Q head learns only the return of the action taken (`ppo.py`, D119 C). The coach compares the learner's action with the network's. The learner's action is often one the network rarely takes, so its Q is trained on few samples. Criteria 10 to 14 check Q on such actions by playing the deal out.

## What exists (checked in the code, 2026-12-07)

- `src/train/tarok_train/model.py`, `Heads`: policy (160), q (160), value (10 score parts), partner (4 classes), cards (54 × location classes).
- `ppo.py`: gamma is 1.0 (`full-c-transformer.toml`), so the target of Q and the value head is the deal's final reward. The partner loss skips the class "none". The card loss counts only unseen cards. The monitors `aux/partner_accuracy`, `aux/partner_accuracy_hidden`, `aux/partner_guess`, `aux/card_accuracy` and `aux/card_guess` count training decisions, not held-out deals.
- `ppo.py`, `possible_places` and `possible_partners`: the places a card or partner can be, from the seat's view, worked out from the state's features. They give the uniform baselines. For an opponent two partner seats remain (chance 50%); for the declarer three (33%).
- `weights.py`, `load_network`: loads the release file `models/tarok-c1/model.safetensors` (f16 values) into a PyTorch network in f32 on the CPU. Spec 020 found this within 0.003 of the Rust f16 forward pass that the app runs.
- The f32 checkpoint is only on this PC (`src/train/runs/` is ignored by git). Spec 020 measured up to 0.864 reward between Rust f16 and PyTorch f32 over all 160 q values; whether that sits on a legal slot is not known.
- `env.py` and `src/engine/src/vecenv.rs`, `get_state` and `set_state`: they save and restore every table of an environment at once. A state restores only into an environment with the same base seed; a table's cards depend on its index. So a deal is forked by restoring one saved state into several environments of the same size and seed.
- `model.py`, the acting cache: keyed by the deal counter of each table. After `set_state` the counter is the same, so an actor reused across forks would read tokens of another branch.
- `evaluate.py`: loads networks, plays seeded matches in eight seatings, writes JSON with h and intervals. It refuses another engine or encoding version.
- `encoding.md` section 8: reward of a seat = (its entry − mean of the other three entries) / 50, with the training-only radelc part. The ten score parts sum to the reward.
- The app's forward pass (`src/app/engine-wasm/src/agent.rs`) already returns logits, q, value, partner and cards. The app uses only the policy today (spec 022).
- A deal has about 70 decisions (215.6 million decisions over 6,000 updates of 512 deals, `MODEL.md`).

## Readings (decided items this spec applies)

1. The network measured is the release file `models/tarok-c1/model.safetensors` (D184 C, spec 020), loaded with `weights.load_network`. That is the network the app runs. The f32 checkpoint is compared where it is present (criterion 19).
2. Held-out deals are self-play deals of `tarok-c1` at seed base 24000. No run or match of specs 012 to 022 used that base.
3. Unit: **relative points** = reward × 50, that is, a seat's entry minus the mean of the other three. Every number for the user is in relative points. A paper score of 5 for the declarer's side is about 3.3 relative points for the declarer.
4. "Before the called king falls" (G8): decisions after the king call, in a deal with a called partner, until the called king is played or the partner is public by block B6. The king call itself is not counted. The called partner's own decisions are not counted, because the partner knows.
5. Intervals: 95%, bootstrap over deals, 2,000 resamples. Deals are the independent unit, not decisions.

## In scope

- A script `src/train/tarok_train/signals.py` with a command line, its tests, and one run on `tarok-c1`.
- G8, G9, G10 as defined in `plan.md` section 4, plus the playout check of Q on actions the network did not take.
- The distribution of Q gaps for a stand-in learner, and a proposal of the D93 and D95 thresholds.
- The numbers in a JSON file and a section of `MODEL.md` (open point D).

## Out of scope

- Any change to the app. Spec 025 (proposed) shows the signals.
- Post-hoc probes (check D4 of `research/07`), attribution (G11) and counterfactuals (G12). Proposed for spec 027.
- Playouts on hidden cards drawn again from the seat's view. The playouts here use the true deal (criterion 12 says what that measures).
- Retraining. If a signal fails, the next step comes as a batch.
- Deciding the thresholds. This spec proposes; the user decides.

## Acceptance criteria

### The data

1. `signals.py` plays N held-out self-play deals (N = 5,000 by default) at seed base 24000. The network samples from its policy at all four seats, as it plays in the app (D188 A). It stores, per decision: seat, role, phase, legal actions, the network's outputs (q of every legal action, value parts, partner, cards), the action taken, and the labels (final reward and its ten parts, partner target, card targets, unseen mask).
2. The run is seeded. On the CPU, two runs with the same arguments give the same JSON, byte for byte. A run on the GPU names the device in the JSON.
3. The script refuses a weight file whose engine version or encoding version differs from the installed module, naming both. A different module fingerprint gives a warning, and both fingerprints go into the JSON.

### G8, the partner head

4. The counted decisions are those of reading 4. The head's answer is its most likely seat among `possible_partners` for that decision. Accuracy is reported per role (declarer, opponent) and pooled, each with its interval and the number of decisions and deals.
5. Two baselines on the same decisions: a uniform guess over `possible_partners` (expected about 33% for the declarer and 50% for an opponent), and the majority answer per role. G8's verdict is given per role: met if the accuracy is at least 50% and its interval lies above both baselines of that role. The aspiration (60%) is reported too.

### G9, the card-location head

6. For every unseen card at every decision with at least one: the head's distribution renormalised over the places in `possible_places`. The Brier score summed over those places, against the true place. Also the Brier score of a uniform guess over the same places. If the true place is not in `possible_places`, the card counts with the head's full distribution and is counted apart; that count is reported.
7. G9 is met if the lower end of the interval of 1 − Brier(head) / Brier(uniform) is at least 0.10. The aspiration (0.20) is reported too. Expected calibration error on the top-class probability, 10 bins, with a reliability table (mean predicted against observed share per bin).

### G10, Q on the action taken

8. For every decision with at least two legal actions: Q of the action taken against the realised reward, in relative points. Mean absolute error, mean error (bias) and correlation, per phase and overall, with intervals.
9. The same for the value head's sum and for each of its ten parts. A calibration table: decisions binned by Q into 10 equal-count bins, mean Q against mean realised reward per bin.

### Q on actions not taken (the playout check)

10. A sample of M decisions (open point B) with at least two legal actions, the same number per phase where the phase has enough; a phase with fewer gives all it has, and the counts are reported. For each decision, up to three actions: the best by Q, the second best by Q, and one other legal action drawn at random from the rest. With two legal actions there is no third.
11. The fork: the saved state of the environment at that decision is restored into 3·K environments of the same table count and base seed. In each, the chosen action is forced at that table, and the deal is played out by the network at all four seats, each copy with its own sampling seed. Each copy has a new actor (no shared acting cache). The cards are the true deal's.
12. What the playouts measure: Q estimates the mean over the hidden cards the seat cannot see; the playout uses the one true deal. So the error of a single decision includes the spread of the hidden cards, and only averages over many decisions are compared. Reported per action kind: the mean error Q − playout mean (bias) with its interval, the mean absolute error, and the paired difference MAE(second) − MAE(best) and MAE(other) − MAE(best) with paired bootstrap intervals. Also the correlation of the Q gap (best minus other) with the playout gap.
13. Ranking: among decisions where the playouts separate the best and the second action (their playout means differ by more than twice the standard error of the difference), the share where Q orders them the same way.
14. A plain verdict line per action kind, with its rule written in the JSON: "Q follows the playouts" if the bias interval lies within ±5 relative points and the gap correlation is at least 0.5; else "Q does not follow the playouts". The limits are Claude's and open to correction.

### The stand-in learner and the thresholds

15. On the same held-out deals, at each decision of the network's seat 0, the stand-in learner's action is computed on the same state (open point C). It is recorded, not played: the deal goes on with the network's action. The Q gap is Q(best by Q) − Q(learner's action), in relative points. "Same action" means the learner's action is the best by Q. Reported per phase: the share with the same action, and the 50th, 75th, 90th and 95th percentiles of the gap.
16. The same gap for the network's own sampled action, as the false-alarm rate: how often the coach would stop the network itself.
17. A proposal table from criteria 15 and 16: three coach thresholds (blago, srednje, strogo; D93) and four grade borders (D95: best, good, inaccuracy, mistake, blunder). Each threshold says how often it would fire per deal for the learner and for the network. The rates are approximate, because the learner acts only in states the network reached. The proposal is a table in the spec's Results; the user decides it in a batch. No threshold goes into the app.

### Output

18. One JSON file with every number above, the arguments, the seeds, the weight file's SHA-256, the engine version and the module fingerprints (open point D says where). `MODEL.md` gets a section "Signals (spec 024)" with the main numbers and the file's name.
19. Where the f32 checkpoint is present (its SHA-256 checked against `MODEL.md`), the script runs it on the decisions recorded in criterion 1 and reports, over legal actions only: the largest and mean Q difference in relative points, and the share of decisions where the best action by Q differs. Not run in CI.
20. `python tools\report_data.py` reads the new file, so the report and `docs/sprint-1.md` can cite the numbers.

### Tests (written before the code, D73)

21. Unit tests on tiny fixed inputs: the Brier score with renormalisation, the calibration bins, the bootstrap interval (a known case), reading 4's counted decisions on a hand-built state, the percentile table, the ranking count of criterion 13, and the verdict rule.
22. A fork test: restore a saved state into a new environment, force an action, and check that the fork's next observation equals the original's after the same action.
23. A stale-cache test: an actor reused after `set_state` would give other outputs than a new actor on the same fork; the script's forks match the new actor.
24. Planted faults: five wrong versions (partner counted after the king falls; Brier over all places, not the possible ones; Q compared with another seat's reward; playout without forcing the action; one actor shared across forks). Each is caught by a named test.
25. The script runs in the CPU test set on a small random network in under 60 s (`pytest`, the `train` workflow).

## Checks

- `pytest` in `src/train` (the CPU set and the slow set where it applies).
- `python tools/check_skeleton.py`, `python tools/check_trailers.py`.
- A separate Opus review pass over the diff and over the Results against the JSON file.
- CI green after the push.

## Files expected to change

- New: `src/train/tarok_train/signals.py`, `src/train/tests/test_signals.py`.
- New: the JSON file (open point D).
- Changed: `models/tarok-c1/MODEL.md`, `tools/report_data.py`, `docs/progress.md`, `docs/planning/ai-log.md`, `docs/architecture.md`, this spec.

## Commits

- `feat(train): signals.py measures the heads of a network` (code and tests).
- `model(train): the signals of tarok-c1` (the JSON file and `MODEL.md`).
- `docs(spec): spec 024 done` (Results, progress, ai-log).

## Proposed order of the next specs (open point E)

| Spec | Content | D82 step | Goals |
|---|---|---|---|
| 024 | The network's signals measured (this spec) | 6 | G8, G9, G10 |
| 025 | Explanation panel, layers 1 and 2, in Play ("Namig") and after the deal: Q bars, score parts, belief strip, templates, the template audit | 6 | G13 |
| 026 | Coached play and review grades: the coach banner in every phase, the review of a deal with grades | 7 | G15 (coach, review) |
| 027 | Attribution by card swaps and one counterfactual, layer 3 | 6 | G11, G12 |
| 028 | Lessons and rule cards | 7 | G17 |
| 029 | Adviser: full entry of a real deal | 8 | G15 (adviser), G16 |
| 030 | Evaluation, demo script, report | 9, 10 | G14, G18, report |

## Open points for the user (Batch 35; answered 2026-12-07, D196: all as recommended)

| # | Question | Options | Recommendation |
|---|---|---|---|
| A | Approve criteria 1 to 25 and the five readings? | (a) approve; (b) correct by number | **(a).** |
| B | Size of the playout check (criteria 10 to 14) | (a) M = 1,000 decisions, K = 32 playouts per action; (b) M = 300, K = 16; (c) M = 2,000, K = 64 | **(a).** About 96,000 playouts of about 50 decisions each, 5 million decisions: roughly 20 minutes on the GPU when batched like training (estimate from the 4,817 decisions/s of the training run). (b) leaves wide intervals; (c) takes hours. |
| C | Stand-in learner for the thresholds (criterion 15) | (a) the rule bot `rule-v0`; (b) random legal play; (c) both, rule bot first | **(c).** No human games exist yet. The rule bot plays like a player who knows the rules; random play shows the upper end. Both cost little. |
| D | Where the numbers go | (a) `models/tarok-c1/signals.json` and a section in `MODEL.md`; (b) the run folder under `src/train/runs/` only | **(a).** The numbers describe the released weights. The app and the report read them from one place. |
| E | Order of the next specs (table above) | (a) as in the table; (b) the adviser (029) before attribution (027); (c) correct by number | **(a).** It follows D82. The coach and the review need the panel of 025 first. Attribution is the riskiest part (G11) and the demo can run without it. |

The criteria are written for the recommendations. Another answer changes criteria 10, 11, 15 or 18 as their text says.

## Review of the draft

A separate Opus review pass read the first draft against the code on 2026-12-07. Its ten points are worked in:

- The release file, not the checkpoint, is measured (reading 1, criterion 19).
- The playout check compares averages and gives a relative verdict, because the playout's true deal is not what Q estimates (criteria 12 to 14).
- The fork mechanism and the stale acting cache are written down (criteria 11, 22, 23).
- The unit is "relative points" (reading 3).
- The thresholds report the network's own gap (criterion 16) and say the rates are approximate.
- The G8 verdict is per role (criterion 5); the G9 computation is fully specified (criteria 6, 7).
- Phases with few decisions (criterion 10), the cost estimate (B), the D184 citation, the fingerprint (criterion 3) and determinism (criterion 2).

## Verified and inferred

- Checked in the code: the heads of `model.py`, the Q and aux losses and gamma in `ppo.py` and the config, the baselines `possible_places` and `possible_partners`, `get_state`/`set_state` in `env.py` and `vecenv.rs` (one base seed, all tables at once), the acting cache key in `model.py`, `load_network` in `weights.py`, the outputs of the app's forward pass.
- Inferred: that Q is weak on actions the network rarely takes (from how it is trained; not measured). The run time of the playout check (arithmetic from the training run's speed and deal length).

## Results

Built and run on 2026-12-07 by the main session (claude-opus-5-5), ai-log row 11u.

### What was built

- `src/train/tarok_train/signals.py`: the script and its statistics. Per decision it keeps the heads' outputs, the best, second and one random other action by Q, the rule bot's action, the network's probability of each, a checksum of state and mask, the partner and card scores, and at seat 0 the Q gaps of the rule bot, random play and the network itself. With `--record` it also writes the full arrays (legal set, q of every legal action, partner and card outputs and targets) to an `.npz` file. The playout check replays each chunk to its sampled decisions once (`replay`), checks seat and checksum, saves the state and restores it into 4 x 32 new environments (`fork`), forces the action and plays on with a new actor per copy (`play_out`).
- `src/train/tests/test_signals.py`: 23 tests. 19 were written before the code; 4 were added after the reviews (see "Review of the build").
- `models/tarok-c1/signals.json` and the section "Signals (spec 024)" in `MODEL.md`.
- `tools/report_data.py` writes `report/generated/signals.tex` (macros such as `\signalsGEightDeclarer`); `tools/check_report.py` checks it with the other generated files.

### The run

`python -m tarok_train.signals --weights ..\..\models\tarok-c1\model.safetensors --out ..\..\models\tarok-c1\signals.json --device cuda --threads 8 --checkpoint runs\full-c-transformer-20261201-160545\checkpoint-006000.pt --compare-deals 500 --record runs\signals-tarok-c1\decisions.npz`, from `src/train`. 715 s on the GTX 1660 SUPER, the checkpoint comparison included. The `.npz` file is 255 MB and stays out of git (criterion 1). The first run, before the review, took 482 s. Its numbers, checked against the first Results text, are the same where both report them. The installed module is `12f5ec12254b6fc4`; the release was trained with `0b92f566a760ceef` (same engine version 0.4.0); the script warned and wrote both into the JSON (criterion 3).

5,000 deals, 316,079 decisions, 249,261 with two or more legal actions. Relative points throughout.

Caveat (checked in `vecenv.rs`): every held-out deal is the first deal of its table, so no radelci are carried into it. The dealer varies by table, so seat 0 does not sit in one fixed position.

### G8, the partner head (criteria 4, 5)

| Role | Accuracy | Decisions | Uniform guess | Majority answer | Met |
|---|---|---|---|---|---|
| Declarer | 76.8% (75.7 to 78.0) | 24,401 in 2,612 deals | 33.3% | 38.5% | yes; aspiration 60% also |
| Opponent | 89.4% (88.7 to 90.1) | 37,148 in 2,607 deals | 50.0% | 36.0% | yes; aspiration 60% also |

### G9, the card-location head (criteria 6, 7)

- 1 - Brier(head) / Brier(uniform) = 6.3% (6.3 to 6.4). **Not met** (G9 needs the lower end at 10% or more).
- Brier per card: head 0.650, uniform over the possible places 0.694; 7,402,720 cards; none outside the possible places.
- Calibration error 0.014: the head is well calibrated but rarely sure. 3,777,551 cards sit in the bin 0.3 to 0.4.
- Reading by Claude, not measured: the uniform baseline already uses every certain fact of the state (block F2: who cannot hold a card). What is left is the hard part of the guess. The partner head does far better because the partner is one of two or three seats and the bidding says a lot about it.

### G10, Q on the action taken (criteria 8, 9)

- Overall: mean error +0.1 (-0.2 to +0.3), mean absolute error 25.9 (25.1 to 26.7), correlation 0.61 (0.56 to 0.66).
- Per phase, mean absolute error: bidding 32.5, contract choice 45.2, king call 38.6, talon pick 40.2, discard 42.9, announcements 35.0, play 21.3. Mean error per phase: bidding +1.3, contract choice +4.0 (+2.2 to +5.9), king call +4.2 (+2.1 to +6.5), talon pick -0.7, discard +0.4, announcements +1.2, play -0.5. The interval excludes 0 in 5 of 7 phases.
- Calibration table (10 bins of Q): the mean result follows the mean Q from -55.7/-47.1 to +89.2/+80.7; the two outer bins are 8 to 9 points too far out.
- Value head, sum of the ten parts: mean error -0.5 (-0.7 to -0.2), mean absolute error 26.3, correlation 0.62. Parts: game 16.5, difference 5.0, trula 4.3, pagat ultimo 4.6, kralji 2.7, the rest under 2.
- Reading by Claude, not measured: most of the 26 points is the deal's own spread (the cards still to come), not a fault of Q.
- Measured: Q on the action taken is unbiased overall (+0.1), but not per phase. It is about 4 points high in contract choice and king call.

### Q on actions not taken (criteria 10 to 14)

1,000 decisions, 143 per phase (142 in play), 32 playouts per action. Four actions per decision: the best and second by Q, one random other legal action, and the rule bot's action. Mean standard error of a playout mean: best 5.7, second 7.9, other 19.0, rule bot 5.8.

| Action | n | Mean π | Q minus playouts (bias) | Mean abs. error | Sq. error minus noise | Correlation | Verdict |
|---|---|---|---|---|---|---|---|
| Best by Q | 1,000 | 0.69 | +3.3 (+1.1 to +5.6) | 23.9 | 1,206 | 0.69 (0.62 to 0.76), Q with playouts | does not follow |
| Second by Q | 1,000 | 0.15 | +9.6 (+6.4 to +13.2) | 31.0 | 2,959 | 0.41 (0.35 to 0.46), gap | does not follow |
| Random other | 900 | 0.035 | +75.0 (+62.6 to +87.8) | 105.4 | 41,864 | 0.86 (0.82 to 0.89), gap | does not follow |
| Rule bot | 1,000 | 0.60 | -2.6 (-4.6 to -0.5) | 22.5 | 966 | 0.00 (-0.12 to +0.12), gap | does not follow |

π is the network's own probability of the action. "Sq. error minus noise" is the mean of (Q - playout mean)² - se², so the playouts' own noise is taken out. The correlation for "best" is of Q with the playout mean, because its gap is zero (criterion 14 names the gap; see the criteria table).

- Mean absolute error minus the best action's: second +7.1 (+4.1 to +10.3), other +81.4 (+69.9 to +93.5), rule bot -1.4 (-2.6 to -0.1). These include the hidden cards' spread and the playout noise, so the bias and the ranking carry more weight.
- Ranking, where the playouts separate the two actions (criterion 13):

| Against best | Separated | Q orders them the same way |
|---|---|---|
| Second | 495 | 381, 77.0% (73.3 to 80.6) |
| Random other | 592 | 541, 91.4% (89.2 to 93.8) |
| Rule bot | 167 | 81, 48.5% (40.7 to 55.7) |

- Bias per phase. Best: discard +14.3 (+9.4 to +19.5); the other phases within about ±5. Second: bidding +46.2. Other: bidding +327, contract choice +82, announcements +71; talon pick, discard and play within ±5. Rule bot: king call -9.6, talon pick -6.6.

Bias by the network's probability of the forced action (each action of a decision once):

| π | n | Q minus playouts |
|---|---|---|
| under 0.01 | 1,340 | +58.4 (+49.4 to +68.1) |
| 0.01 to 0.05 | 305 | +0.3 (-3.1 to +3.7) |
| 0.05 to 0.2 | 325 | +1.0 (-2.6 to +4.8) |
| 0.2 to 0.5 | 238 | +3.3 (-0.3 to +6.9) |
| 0.5 to 1 | 873 | -0.4 (-2.9 to +1.9) |

The loss of an action against the best by Q, by π (actions that differ from the best, each once). Playout loss = playout mean of the best minus that of the action.

| π | n | Playout loss | Q gap | Q gap minus playout loss | Share with playout loss over 10 | Share with Q gap 6 / 9 / 13 or more |
|---|---|---|---|---|---|---|
| under 0.01 | 1,234 | +145.2 (+130.0 to +161.4) | +86.7 (+79.3 to +94.9) | -58.5 (-68.8 to -48.8) | 0.68 | 0.91 / 0.86 / 0.79 |
| 0.01 to 0.05 | 269 | +7.7 (+4.2 to +11.6) | +12.2 (+11.2 to +13.4) | +4.5 (+0.6 to +8.1) | 0.41 | 0.74 / 0.61 / 0.44 |
| 0.05 to 0.2 | 262 | +2.3 (-1.5 to +5.9) | +6.6 (+5.8 to +7.6) | +4.3 (+0.6 to +8.4) | 0.24 | 0.45 / 0.27 / 0.11 |
| 0.2 to 0.5 | 147 | -0.5 (-4.2 to +3.0) | +4.7 (+3.9 to +5.4) | +5.2 (+1.5 to +9.0) | 0.18 | 0.24 / 0.14 / 0.05 |
| 0.5 to 1 | 169 | -7.0 (-11.5 to -2.4) | +5.3 (+4.6 to +6.2) | +12.3 (+7.6 to +17.2) | 0.17 | 0.31 / 0.20 / 0.09 |

The share over 10 includes playout noise. The loss is a difference of two playout means, with a standard error of about 8 to 21, so the share is high even where the mean loss is near 0.

The rule bot's loss (review point 2e): it differs from the best by Q in 450 of the 1,000 decisions. There its Q gap is +12.1 (+10.9 to +13.2) and its playout gap -1.1 (-4.1 to +2.0). The Q gap overstates its loss by 13.2 (10.0 to 16.4). By the playouts its actions do about as well as the best by Q.

What this means:
- Measured, pooled by π: Q is off for actions the network almost never plays (π under 1%). It overrates them by about 58 points. In the four bins from 1% up the bias interval contains 0. By kind, the best and the second action still show a bias (+3.3, +9.6). The second review read the record file: the second action with π under 1% is +21.6 (n 438). That figure is not in the JSON.
- Measured: for actions with π of 1% or more, the Q gap is larger than the playout loss, by +4.3 to +12.3 per bin; every interval of the paired difference lies above 0. Where π is 0.5 or more and the action is not the best by Q, the playouts rate the action 7 points higher than the best by Q.
- Measured: actions with π under 1% are real losses on average. The playouts put them 145 points below the best; Q puts them 87 below. Not every one: 32% have a playout loss of 10 or less, and 21% have a Q gap under 13 (the gentlest proposed threshold).
- Measured: the best action's +3.3 comes mostly from the discard phase (+14.3). The selection effect of taking the maximum was not measured.
- Read by Claude, not measured: Q ranks actions well when one of them is a rare blunder (91% agreement) and poorly between two reasonable actions (77% for the second, 49% for the rule bot). So small Q gaps are mostly noise of the network, not a loss of the learner.
- The verdict rule fails all four kinds: the bias interval reaches outside ±5 for second and other, and the correlation is below 0.5 for second and rule bot. For best the correlation is 0.69, but the bias interval, +1.1 to +5.6, reaches past +5.

### The stand-in learners and the threshold proposal (criteria 15 to 17)

62,415 decisions of seat 0 with a choice. Q gap = Q(best by Q) - Q(action), relative points.

| Who | Same as the best by Q | p50 | p75 | p90 | p95 |
|---|---|---|---|---|---|
| Rule bot `rule-v0` | 44.3% | 0.7 | 3.8 | 7.6 | 11.2 |
| Random legal play | 25.9% | 3.2 | 10.6 | 76.0 | 169.5 |
| The network's own sampled action | 51.8% | 0.0 | 2.7 | 5.3 | 7.3 |

Proposal (Claude's procedure, written in the JSON; the user decides):

| Coach level | Threshold | Stops per deal: rule bot | random | network |
|---|---|---|---|---|
| blago | 13 | 0.47 | 2.86 | 0.16 |
| srednje | 9 | 0.92 | 3.38 | 0.38 |
| strogo | 6 | 1.80 | 4.32 | 0.96 |

| Grade border | best/good | good/inaccuracy | inaccuracy/mistake | mistake/blunder |
|---|---|---|---|---|
| Relative points | 3 | 6 | 11 | 22 |

Per deal for the rule bot: best 8.6, good 2.1, inaccuracy 1.2, mistake 0.5, blunder 0.2. For the network itself: best 9.7, good 1.8, inaccuracy 0.7, mistake 0.2, blunder 0.03.

These numbers rest on Q gaps. The playout check shows that a Q gap overstates the loss of an action the network plays with π of 1% or more, by 4 to 12 points (paired intervals above 0), and that the rule bot's Q gap overstates its loss by 13. So the proposal is not put to the user as it stands; the next step is a batch (see "Next").

### The f32 checkpoint against the release file (criterion 19)

On the recorded decisions of the first 500 deals (31,582 decisions), over legal actions: Q differs by at most 0.51 relative points, 0.012 on average; the best action by Q differs in 0.10% of the 24,920 decisions with a choice. The release file and the checkpoint give the same signals for this purpose.

### Criteria

| # | Met | How |
|---|---|---|
| 1 | yes | the run above; the full arrays go to the `.npz` file of `--record` (review point 6); `test_c01_the_full_record_is_written`, `test_c01_c02_c25` |
| 2 | yes | two CPU runs give the same JSON (`test_c01_c02_c25`); the GPU run names `cuda` |
| 3 | yes | `test_c03`; the run warned on the fingerprint and wrote both |
| 4, 5 | yes | G8 table; `test_c21_reading_4`, `test_c21_the_partner_answer` |
| 6, 7 | yes | G9 section (G9 itself not met); `test_c21_brier_*`, `test_c21_calibration_bins` |
| 8, 9 | yes | G10 section; `test_c21_equal_count_table`, `test_c21_the_realised_reward` |
| 10 | yes | 143 per phase; `test_c10` |
| 11 | yes | `test_c11_*` (three tests), `test_c22`, `test_c23`; the replay checks seat and a checksum of state and mask |
| 12 to 14 | yes | playout tables; `test_c21_ranking`, `test_c21_verdict_rule`. Deviation in 14: for the best action the correlation is of Q with the playout mean, since its gap is zero; the rule in the JSON says so |
| 15 to 17 | yes | learner and proposal tables; `test_c21_percentile_table`, `test_c21_proposal_from_gaps` |
| 18 | yes | `models/tarok-c1/signals.json`, `MODEL.md` section |
| 19 | yes | checkpoint section; the share is over decisions with a choice; the script stops if `MODEL.md` does not name the checkpoint's SHA-256 |
| 20 | yes | `report/generated/signals.tex`; `tools/tests/test_report_data.py` class `Signals` |
| 21 | yes | the `test_c21_*` tests |
| 22, 23 | yes | `test_c22`, `test_c23` |
| 24 | yes | planted faults below |
| 25 | yes | the small run takes about 1 s on the CPU |

### Planted faults (criterion 24)

| Fault | Caught by |
|---|---|
| Partner counted after the king falls | `test_c21_reading_4_counts_the_right_partner_decisions` |
| Brier over all places, not the possible ones | `test_c21_brier_is_renormalised_over_the_possible_places` |
| Q compared with another seat's reward | `test_c21_the_realised_reward_is_the_deciding_seats` |
| Playout that reports the forced action but plays the network's | `test_c11_the_environment_sees_the_forced_action_first` |
| Replay one step past the recorded decision | `test_c11_a_replay_that_misses_the_recorded_decision_is_refused`, `test_c01_the_full_record_is_written`, `test_c01_c02_c25` |
| One actor shared across forks | `test_c23`, `test_c11_the_playout_forces_the_chosen_action`, `test_c11_a_replay_*`, `test_c01_*` (two tests) |

6 of 6 caught. The sixth was added after the review.

### Review of the build (2026-12-07)

A separate Opus pass reviewed the diff and the Results before any commit. It checked every number of the first Results against the JSON and found no mismatch. Its points and what was done:

| # | Point | Done |
|---|---|---|
| 1 | The forced-action fault was not caught: the test never looked at what `play_out` passed to the environment | A spy environment in `test_c11_the_environment_sees_the_forced_action_first`; caught now |
| 2a | "Q is unbiased on the actions taken" holds only overall | Per-phase bias reported; the reading corrected |
| 2b | "+3.3 is partly the selection effect" was not measured | Playout bias per phase added; the +3.3 is mostly the discard phase; the claim dropped |
| 2c | "The rarer the action, the more Q overrates it" was not measured | π recorded per action; bias and loss binned by π |
| 2d | The gap correlation is not an ordering measure | Ranking share reported for every kind |
| 2e | "Q gaps understate the learner's loss" was not measured | The rule bot's action played out; its Q gap overstates its loss by 13.2 |
| 2f | The G10 reading was not marked as not measured | Marked |
| 3 | Mean absolute error and correlation include playout noise | Squared error minus the playouts' own variance reported; bias and ranking carry the readings |
| 4 | The replay guard checked only the seat | A checksum of state and mask checked too; a sixth planted fault |
| 5 | Two checks always passed | `realised_is_own_seat` removed; the test line fixed |
| 6 | Criterion 1 not met: the full arrays were not kept | `--record` writes them to an `.npz` file |
| 7 | Criterion 19: share over all decisions; the SHA check could be skipped | Share over decisions with a choice (0.10%); the script stops without the SHA |
| 8 | The criterion 14 deviation was not in the criteria table | Noted there |
| 9 | `report_data._pts` crashed on a null field | Writes "n/a" |
| 10 | The held-out deals carry no radelci | Caveat under "The run" |

A second Opus pass reviewed the final diff. It recomputed the loss table from the record file and found every number of the Results, `MODEL.md` and the progress entry equal to the JSON. Its points and what was done:

| # | Point | Done |
|---|---|---|
| 1 | "Any threshold catches them" (π under 1%) was not measured, and the record file contradicts it | Replaced by the measured shares: 32% have a playout loss of 10 or less, 21% a Q gap under 13 |
| 2 | "4 to 12 points" was a difference of two estimates | A paired interval per bin in the JSON; all four lie above 0 |
| 3 | The loss table had no test of its logic | `loss_by_probability` is a function with a test on hand-made values |
| 4 | Two report macros could still crash on a missing value | `_corr`, `.get("accuracy")` and a test that every macro writes "n/a" |
| 5 | The status line overgeneralised | "pooled by π"; the by-kind bias named |
| 6 | The run time and "same numbers as the first run" are not in the JSON | The time is from the run log; the comparison is against the first Results text |
| 7 | Noise of a playout loss; `counts.tex` stale at commit | Noise stated as 8 to 21; the report files are regenerated at each commit |

### Suites

- `pytest tests/test_signals.py`: 23 passed.
- `python -m unittest discover -s tools/tests`: SUITE_TOOLS.
- `python tools/check_skeleton.py` SKELETON, `tools/check_report.py` REPORT, `tools/check_models.py` MODELS.

### Next

G9 is not met. Q is close to the playouts for actions the network plays with π of 1% or more, but its gaps there are 4 to 12 points larger than the playout loss. Actions under 1% are big losses either way. The coach (D93) and the review grades (D95) depend on Q gaps. The choices go to the user as Batch 36.
