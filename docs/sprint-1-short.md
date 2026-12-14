---
title: "Sprint 1: Tarok trener"
subtitle: "Sprint-1 checkpoint, 14 Dec 2026 (short version)"
---

A self-play-trained Slovenian tarok agent with a phone app around it. UL FRI course project.

This is a shortened version of `docs/sprint-1.md` (Draft 3, 13 Dec). The full file names the source of every number. The numbers of sections 1 to 6 are frozen at commit `7a8a029` (12 Dec, D193). Section 7 adds 12 and 13 Dec.

**Terms.** *h* is the half difference of the two one-against-three directions, with its paired 95% interval (D158). Reward 1 is 50 points of the paper score, so "points per deal" is h × 50. *Default preset* is the rule set of the first model. *T0 toggles* are the 12 rule switches of tier 0.

## Status at a glance (13 Dec)

| Area | Solved | Still open |
|---------|----------------------------------------|------------------------------|
| Engine | Four-player tarok on the Default preset: every contract, announcements, kontra, radelci, scoring; JSON records with replay; a vectorised environment. Since 13 Dec: all 12 T0 toggles in the engine. | The toggles in the bots and the app; odprti berač and barvni valat through training and the app; the speed goal G3. |
| Training | PyO3 and PPO pipeline, transformer and MLP; four full runs and a fine-tune, each with 0 illegal actions. Releases `tarok-c1` and `tarok-c2`. | The final agent with the toggles and the extra contracts, frozen on 5 Jan. Team play. |
| Evaluation | Redraw of hidden cards; E1, E3, E7, E8. Since 12 Dec: the playout bot (G6), E2, E4, E6. | E5 needs the user's own games. E1 to E6 again on the final agent, 8 to 10 Jan. |
| App | PWA on GitHub Pages: levels Naključni, Pravila, Agent; the network in WASM, offline; the review after a deal; the new look. | Rules screen; explanation panel; coach; Learn and the adviser. |
| Report and process | ERK skeleton and the scripts that fill it; specs, decisions, progress file, AI log; seven CI workflows. | The report text (due 11 Jan). |

Goals: met G4, G8. Met (reported) G6, G7, G10. Partly met G1, G2, G5, G14. Not met G3, G9, G19. Not started G11 to G13, G15 to G18.

## 1. Summary

- Aim for this checkpoint (D84): steps 0 to 3 of the order of work (D82). Reached: steps 0 to 4, except 11 of the 12 T0 toggles and the speed gate. Steps 6 and 9 are started.
- 27 of 30 spec files are done.
- The app on GitHub Pages plays against the trained network `tarok-c1` as the level "Agent", in three strength steps. Phone test on 6 Dec: p95 move time 121 ms online, 99 ms offline (goal 500 ms).
- `tarok-c2`, a fine-tune of `tarok-c1`, beats every opponent in the ladder. Against the rule bot: +4.47 points per deal (+4.17 to +4.76) on 10,000 deals. Against `tarok-c1`: +0.52 to +0.92 on two seeds.
- Two new runs with the spec 034 changes lost to `tarok-c2`, by 4.8 and 5.8 points per deal. Neither is released.
- The models are weak in team play. `tarok-c2` gives a winning teammate its highest-point card a little less often than random play.

## 2. Order of work (D82)

| Step | Content | State |
|-----|----------------------------------|----------------------------------|
| 0 | Repo skeleton, README with goals, CI, licences | done |
| 1 | Engine: rules, Default preset, T0 toggles, tests, records, random and rule bots, speed gate | done, except 11 T0 toggles (spec 036) and the speed gate (G3) |
| 2 | Training pipeline: PyO3 actors, learner, first run | done |
| 3 | App shell: table, play against the rule bot, PWA, Pages | done; new look (template C3-B) |
| 4 | WASM forward pass, first checkpoint in the browser, levels | done: `tarok-c1` is the level "Agent" |
| 5 | Stage-2 training with monitors | every phase is trained from the first run (D107) |
| 6 | Explanations | started: the network's signals are measured (G8 to G10) |
| 7, 8 | Learn; adviser | not started |
| 9 | Evaluation | started: E1, E3, E7, E8 built and run |
| 10 | Report and demo | report skeleton built early |

Beside the D82 steps, the user added training work to make the agent stronger (specs 032, 034). Sprint 1 started on 23 Nov. 186 of the 237 commits are from 23 Nov on.

## 3. Goals (G1 to G19)

| Goal | Threshold (short) | Measured | Status |
|----|----------------------|----------------------------------------|----------|
| G1 | ≥ 150 rule-scenario tests over every T0 value; property tests on 10,000 deals; in CI | 333 engine tests; property tests of 10,000 cases; a second scorer agrees on 10,000 deals. At 12 Dec only S6 of the 12 T0 toggles is built. | partly met |
| G2 | Native, WASM and PyTorch agree on 1,000 games; forward pass within 1e-4 f32 | All three agree on 1,000 games. CI's random networks pass (f32 1.8e-6). The released networks miss 1e-4 (0.00245, 0.00156) and pass the release limits of D186 and D187. | partly met |
| G3 | ≥ 10,000 steps/s end to end | Transformer at most 6,506; MLP 22,530 to 34,743. A lower figure is not set yet. | not met |
| G4 | Agent beats the rule bot, ≥ 1,000 deals | `tarok-c2`: h +0.0893 (+0.0833 to +0.0953) on 10,000 deals, +4.47 points per deal. | met |
| G5 | 0 illegal moves; bid and claim rates logged, in set ranges | 0 illegal actions in every run (215.6 million decisions in `tarok-c1`'s). Rates logged; no ranges set. | partly met |
| G6 | Agent vs a search benchmark, ≥ 1,000 deals | Measured on 12 Dec (section 7). | met (reported) |
| G7 | Transformer vs MLP, same budget, reported | h +0.011 (+0.004 to +0.019) against one MLP, −0.040 (−0.058 to −0.022) against the other. Not settled. | met (reported) |
| G8 | Partner prediction ≥ 50% | Declarer 76.8% (chance 33.3%); opponent 89.4% (chance 50%). | met |
| G9 | Belief Brier score ≥ 10% better than uniform | 6.3% better. No training change for it (D202). | not met |
| G10 | Q-head calibration reported | Mean error +0.1, mean absolute error 25.9 relative points, correlation 0.61. | met (reported) |
| G11–G13 | Explanation checks | Explanations not built. | not started |
| G14 | Move ≤ 500 ms on the phone; app ≤ 15 MB; first load ≤ 5 s on 4G | p95 121 ms online, 99 ms offline. Precache 8.57 MB. First load with the weights not measured. | partly met |
| G15–G18 | Coach, adviser, lessons, user tests | Not built. | not started |
| G19 | Every commit carries the model trailer | 236 of 237. The one without is from 9 Nov. | not met (1 commit) |

## 4. What was built

- **Engine** (Rust, `tarok-engine` 0.5.1). Four-player rules of the Default preset with every contract, announcements, kontra, radelci and scoring. Seeded deals, JSON records with replay, the encoding and a vectorised environment.
- **Bots and arena.** Random bots, the rule bot `rule-v0` (34 numbered lines), the net bot, and a duplicate arena in eight seatings. A bot sees only its own view.
- **Evaluation.** A redraw of hidden cards. The strength ladder (E1), the contract and claim table (E3), team play (E7) and a comparison per contract (E8).
- **Training** (Python). A PyO3 binding to the engine; a transformer (3.77 million parameters) and an MLP control; PPO with a full-information critic; an entropy controller per phase; fine-tuning from a checkpoint; suit symmetry.
- **Forward pass in Rust and WASM.** Golden tests against PyTorch. WASM equals native bit for bit.
- **Releases.** `tarok-c1` (in the app) and `tarok-c2` (a 1,000-update fine-tune; `models/` only).
- **App** (Vue 3 PWA, `https://lukajiglic.github.io/lukaJiglic-acs-project/`). Levels Naključni, Pravila and Agent. The network runs in a worker and plays offline. A review after each deal.
- **Report tooling.** The ERK skeleton; scripts generate counts, tables and goals from the repo.
- **Process.** 30 spec files, 278 decisions, seven CI workflows.

## 5. Measurements

**Training runs** (whole Default preset, GTX 1660 SUPER):

| Run | Updates | Decisions | Hours | Illegal |
|------------------|------|---------------|------|----|
| MLP 12 | 3,000 | 107,517,411 | 1.33 | 0 |
| MLP 13 | 3,000 | 107,566,345 | 1.40 | 0 |
| Transformer 12 (`tarok-c1`) | 6,000 | 215,638,486 | 12.44 | 0 |
| Transformer 13 | 6,000 | 214,756,296 | 12.43 | 0 |
| Fine-tune (`tarok-c2`) | 1,000 | 35,433,520 | 2.00 | 0 |

Speed: the engine plays about 350,000 whole random deals per second on one thread. The training pipeline plays 4,817 to 6,506 decisions per second with the transformer.

**Strength** (eight seatings, 10,000 deals unless named):

| Match | h (95% interval) | Points per deal |
|----------------------------|--------------------------|--------|
| `rule-v0` vs random (1,000 deals) | +26.91 (+25.84 to +27.97) | — |
| `tarok-c1` vs `rule-v0` | +0.0987 (+0.0931 to +0.1044) | +4.94 |
| `tarok-c2` vs `rule-v0` | +0.0893 (+0.0833 to +0.0953) | +4.47 |
| `tarok-c2` vs `tarok-c1` | +0.0184 (+0.0128 to +0.0240) | +0.92 |
| 6 × 256 run vs `tarok-c2` | −0.096 (−0.104 to −0.088) | −4.8 |
| Check run (2,500) vs `tarok-c2` | −0.116 (−0.126 to −0.106) | −5.8 |

`tarok-c2` beats `tarok-c1` directly but scores less against `rule-v0` on the same deals. The app's steps (`tarok-c1` vs `rule-v0`): Težko +5.3, Srednje +4.2, Lažje +2.4 points per deal.

**How the agent plays** (`tarok-c2`):

- Contracts: ena 63.6%, solo tri 36.4%; never klop, tri or dve.
- Team play: it gives a winning teammate its highest-point card in 26% to 34% of spots. Random play: 34% to 38%. `rule-v0`: 37% to 66%.
- King calls: `tarok-c2` calls the king of pik in 98.8%. With suit symmetry the 6 × 256 net calls each king in 24% to 26%.

**App:** the phone at "Agent", p95 121 ms online and 99 ms offline. Precache 8.57 MB, of which the weights are 7.5 MB.

**Tests:** engine 333, bots 83, WASM crate 43, training 498 of 499, app unit 200, app browser 90, report tools 108.

## 6. What broke

- **G3 is not met.** The transformer reached at most 6,506 steps/s against a goal of 10,000.
- **GPU memory and CUDA faults.** The transformer ran out of memory on a 6 GB card. Memory limits fixed it. CUDA faults stopped runs; the run script resumes from the last checkpoint.
- **Exactly 35 card points was scored as a loss.** The user found it. D197 makes 35 points plus a card a win; 0.79% of deals change their result.
- **Failed opponent claims.** `tarok-c1` made 198 opponent trula claims; 158 failed. The fix was the most likely action before the first card and a training penalty. Failed claims fell from 302 to 14.
- **King of pik.** `tarok-c1` calls it in 86.5% of king calls. The fix went into training as suit symmetry.
- **The bigger network lost**, by 4.8 points per deal. It never bid solo tri. The 4 × 256 check run lost by 5.8 and stopped at update 2,540; the cause was not seen.
- **Team play.** The models do not cooperate (section 5).
- **Process slips.** The repo went public one day late. Two specs had code before tests. One commit has no model trailer. A review agent installed a 588 MB toolchain; it was removed.
- **Flaky tests.** One app test fails about one run in three in engine teardown. One machine-bound Python test is stale.

## 7. After the freeze: 12 and 13 Dec

**Evaluation (spec 033).**

- **G6, the search benchmark.** A playout bot plays out up to 8 candidate actions with `rule-v0` in all seats, on redraws of the hidden cards. `tarok-c2` against it, 1,000 deals × 8 seatings:

  | Redraws | h | Interval | Points per deal |
  |------|-------|-----------------|------|
  | 32 | +0.237 | +0.088 to +0.385 | +11.8 |
  | 128 | +0.223 | +0.066 to +0.380 | +11.1 |

  The agent is ahead at both budgets. The playout bot does not look stronger than `rule-v0`.
- **E2, decision loss per kind.** About 0 to 10 points per decision before card play, 1 to 3.5 in card play (inferred band; the playout noise is as large as the loss).
- **E4, 20 fixed test hands.** Passed: `rule-v0` 15, `tarok-c2` 15, `tarok-c1` 12, the playout bot 20.
- **E5** is built and waits for the user's own games. **E6**: one report per model in `docs/eval/`.

**Rule toggles (spec 036, parts 1 and 2).**

- Engine 0.6.0 has all 12 T0 toggles and four presets: Default, pagat.com, Majority and Tarok.net. The Default plays exactly as before.
- 52 new engine tests. A second scorer agrees on 6,000 deals per rule set. 14 wrong rules planted one at a time: all 14 caught.
- The training environment draws each run's rules by a plan. No training run has used the toggles yet.

## 8. Next sprint

Fixed dates: sprint review 21 Dec; exam 4 Jan; final agent frozen 5 Jan; into the app 5 to 7 Jan; evaluation again 8 to 10 Jan; report, code and demo 11 Jan.

1. Spec 036: the toggles in the bots, the app (rules screen) and a check training run.
2. Spec 037: odprti berač and barvni valat in training and the app.
3. Specs 025 and 026: the explanation panel and the coach.
4. Team play, if time is left.
5. The report and the demo.

Each training run is planned with a hypothesis and early checks, and asked first (D208, D269).

## 9. AI use

The AI log has 65 rows; 44 name a separate review pass. Models by tag, commits up to `7a8a029`:

| Model | First use | Last use | Commits |
|----------------|----------|----------|-----|
| `claude-fable-5-1` | 6 Nov | 10 Nov | 10 |
| `claude-fable-5-2` | 10 Nov | 25 Nov | 79 |
| `claude-opus-5-5` | 25 Nov | 11 Dec | 147 |

Agents write specs, code and tests. The user decides every item: 278 decisions by 12 Dec. At least 24 of them went against Claude's recommendation.
