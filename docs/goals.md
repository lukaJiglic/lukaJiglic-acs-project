# Goals G1 to G19, as measured

The goal texts and thresholds are in `README.md` and `docs/planning/plan.md`, section 4. This table says what each one reached. `tools/tests/test_goals.py` fails if a goal is missing.

State: 2026-12-22. The network is `tarok-c6` (D350). The final agent is frozen on 2027-01-05; G4 and G8 to G14 are read again for it.

Status is `met`, `not met` or `not measured`.

| Goal | Threshold (short) | Status | Measured | Where |
|---|---|---|---|---|
| G1 | ≥ 150 rule-scenario tests, every T0 toggle value; property tests on 10,000 deals; in CI | met | 439 test functions in the engine. Every value of the T0 toggles has a case it changes and one it leaves alone. Property tests run 10,000 cases. A second scorer agrees on 10,000 deals. | `src/engine/tests/`; `docs/specs/036-rule-toggles.md` Results |
| G2 | Native, WASM and PyTorch agree on 1,000 games; forward pass within 1e-4 f32 / 1e-2 f16 | not met | Legal sets and scores agree on 1,000 games. f16 is within the limit. f32 misses 1e-4 absolute on released weights (`tarok-c2` 0.00156); they pass the release limit of D186 and D187 instead. | `docs/specs/020-forward-pass-and-wasm.md` Results; `models/tarok-c2/MODEL.md` |
| G3 | ≥ 10,000 steps/s end to end | not met | Transformer at most 6,506 decisions played per second. MLP 34,743. D128 lowers the figure for the transformer; the new figure was never set (C13). | `docs/progress.md` (spec 008) |
| G4 | Agent beats the rule bot: mean > 0, 95 % CI excludes 0, ≥ 1,000 deals | met | `tarok-c6` with the search on likely hands (D384): +8.71 points per deal (+8.45 to +8.96), 10,000 deals in eight seatings, seed 40100. | `models/tarok-c6/strength.json` |
| G5 | 0 illegal moves in 10,000 self-play deals; declare, pass and announcement rates per contract within set ranges | not met | 0 illegal actions in the training runs (215,638,486 decisions for `tarok-c1`). Rates are logged per update. No decision ever set the ranges, so "within ranges" cannot be checked. | `docs/progress.md`; `docs/specs/033-evaluation-suite.md` (E3) |
| G6 | Agent against the search benchmark, 95 % CI, ≥ 1,000 deals, reported | met | `tarok-c2` against the playout bot: h +0.237 (+0.088 to +0.385) at 32 redraws, +0.223 (+0.066 to +0.380) at 128. 1,000 deals in eight seatings. Not run for `tarok-c5` or `tarok-c6`. | `docs/specs/033-evaluation-suite.md` |
| G7 | Transformer against MLP control, same step budget, reported | met | At 3,000 updates each: transformer 12 against MLP 12, h +0.011 (+0.004 to +0.019); transformer 13 against MLP 12, h −0.040 (−0.058 to −0.022). The order depends on the opponent. | `docs/specs/012-first-full-training-run.md` Results |
| G8 | Partner prediction before the called king ≥ 50 % on 5,000 held-out deals | met | `tarok-c6`: declarer 66.9 % (65.8 to 68.0) against chance 33.3 %; opponent 84.5 % (83.8 to 85.2) against 50 %. 5,000 held-out deals, 3,764 of them with such a decision. | `models/tarok-c6/signals.json` |
| G9 | Belief Brier score ≥ 10 % better than uniform | not met | `tarok-c6`: 6.4 % (6.3 to 6.4) better. Recorded as not met, no training change for the head (D202). | `models/tarok-c6/signals.json` |
| G10 | Q head calibration reported on held-out deals | met | `tarok-c6`, Q of the action taken: mean error +1.2, mean absolute error 26.5 relative points, correlation 0.58. | `models/tarok-c6/signals.json` |
| G11 | Attribution sanity: rank correlation with random weights < 0.3; deletion better than random order, ≥ 500 decisions | met | `tarok-c6`, 680 decisions: mean Spearman 0.076 ± 0.031; area under the deletion curve lower by 0.111 ± 0.016 than for a random order. | `docs/eval/attribution-tarok-c6.json` |
| G12 | The model plays the stated card in ≥ 95 % of shown counterfactuals | met | `tarok-c6`: 100 % of the 80 counterfactuals found on 200 decisions, each confirmed on a new seat. A counterfactual is shown only after the agent's full choice confirmed it. | `src/bots/tests/attribution.rs` (criterion 3 of spec 027) |
| G13 | 100 % of rendered clauses backed by their signal and threshold on 500 decisions | met | `tarok-c6`, 500 decisions: 10,444 clauses of spec 025 and 2,000 of spec 027, 0 without their signal (2026-12-22). | `src/app/tests/unit/explain-audit.test.ts`; `docs/progress.md` |
| G14 | Move ≤ 500 ms on a Honor 200; shell and weights ≤ 15 MB; first load ≤ 5 s on 4G | not measured | Move on the phone: p95 121 ms online, 99 ms offline (D194, an earlier network). Size: precache 9.26 MB with the weights of `tarok-c6` (`scripts/check-precache.mjs`, 2026-12-22). First load on 4G with the weights: not measured. | `docs/specs/022-network-level-in-app.md` criterion 33; `src/app/scripts/check-precache.mjs` |
| G15 | Coached play, review and adviser each complete a full deal in the app | not measured | Built. The manual tests on the phone are open. | `docs/manual-tests/phone-checks.md` |
| G16 | A full deal entered in the adviser in at most 6 minutes | not measured | Built. The timed test on the phone is open. | `docs/manual-tests/029-adviser.md` |
| G17 | ≥ 3 lessons and ≥ 8 rule cards in Slovenian | met | 6 lessons and 11 rule cards. The texts wait for the user's corrections (criterion 13 of spec 028). | `docs/specs/028-lessons-and-rule-cards.md` |
| G18 | ≥ 30 deals against the agent by ≥ 2 people | not measured | Not started. The user collects the deals over the winter break (D363). | — |
| G19 | 100 % of commits on `main` carry the trailer; an AI-log row per session; README lists every tool with a pinned tag | not met | 376 of 377 commits carry `Produced-by:`; the one without is `5b6c1f1` of 2026-11-09. The README lists every model tag with its dates. | `git log origin/main`; `tools/check_trailers.py` |
