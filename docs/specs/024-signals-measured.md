# 024 — The network's signals measured

Status: **draft** (2026-12-07). Waits for the user's approval of the criteria and open points A to E (Batch 35).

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

## Open points for the user (Batch 35)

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

Not executed.
