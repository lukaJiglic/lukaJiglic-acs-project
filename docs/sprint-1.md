# Sprint 1: Tarok trener

Milestone deliverable for the sprint-1 checkpoint. Sun 13 Dec 2026: sprint-1 milestone self-submitted. Mon 14 Dec: a 5-minute lightning talk and this written deliverable (`docs/planning/course-requirements.md`). Content as decided in D84.

**Draft 3, 2026-12-13.** Sections 1 to 8 are Draft 2 of 12 Dec. Their counts and files are at commit `7a8a029`, frozen after that refresh (D193). Draft 3 adds three things: the status at a glance below, the work of 12 and 13 Dec (section 12), and a live demo on a laptop (sections 9 and 11). The team-play work begun on 11 Dec (spec 038) is left out (D287). Drafts 1 (5 Dec, `32e31c1`) and 2 are in the git history.

How to read the numbers. Every number names the file it comes from. "Not measured" means no file holds a measurement.

Terms used below:

- **h**: the half difference of the two one-against-three directions, with its paired 95% interval (D158). It decides who is ahead.
- **a**: one seat of a network among three seats of the other side (`models/tarok-c1/MODEL.md`).
- **Units**: h and a are in reward units. Reward 1 is 50 points of the paper score (`docs/progress.md`, spec 008 entry). "Points per deal" is h × 50 (D188).
- **Flow A, B, C**: the engine's rule set in three steps. A: six normal contracts. B: adds announcements and kontra. C: adds klop, berač, solo brez, valat and radelci (specs 005, 009, 010).
- **Default preset**: the rule set of the first model (D43). **T0 toggles**: the 12 rule switches of tier 0 (`docs/planning/rule-switches.md`).
- **`likely-before-play`**: the agent takes its most likely action before the first card and draws from its policy in card play (D204, D217). Every match since spec 032 uses it unless named otherwise.
- **Seat-deal**: one seat in one deal (spec 033, E8).

## Status at a glance (13 Dec)

| Area | Solved | Still open |
|---|---|---|
| Engine | Four-player tarok on the Default preset with every contract, announcements, kontra, radelci and scoring; JSON records with replay; the encoding; a vectorised environment. Since 13 Dec: all 12 T0 rule toggles in the engine, and all but S6 in the training environment (section 12). | The toggles in the bots and the app; odprti berač and barvni valat through training and the app; the speed goal G3. |
| Training | The pipeline (PyO3, PPO, transformer and MLP); four full runs and a fine-tune, each with 0 illegal actions (section 5). Releases `tarok-c1` and `tarok-c2`. | The final agent with the toggles and the extra contracts, frozen on 5 Jan (D268). Team play (D245, D267; section 6). Each run is asked first (D208). |
| Evaluation | The redraw of hidden cards; E1, E3, E7, E8. Since 12 Dec: the playout bot and G6, E2, E4, E6 (section 12). | E5 needs the user's own games from the app. E1 to E6 again on the final agent, 8 to 10 Jan. |
| App | A PWA on GitHub Pages: levels Naključni, Pravila and Agent; the network in WASM, offline; the review after a deal; the new look. | The rules screen; the explanation panel (spec 025); the coach (026); Learn and the adviser (027 to 030). |
| Report and process | The ERK skeleton and the scripts that fill it; specs, decisions, progress file and AI log; seven CI workflows. | The report text (due 11 Jan); G19 misses one early commit without a trailer. |

Goals (section 3, with G6 from section 12): met G4, G8. Met (reported, no pass or fail) G6, G7, G10. Partly met G1, G2, G5, G14. Not met G3, G9, G19. Not started G11 to G13 and G15 to G18.

## 1. Summary

- Aim for this checkpoint (D84): order-of-work steps 0 to 3 of D82 (`docs/planning/plan.md`, section 5), shown as it stands.
- Reached: steps 0 to 4; step 1 except 11 of the 12 T0 toggles and the speed gate. Steps 6 and 9 are started: the network's signals are measured (spec 024) and four parts of the evaluation suite run (spec 033).
- 27 of 30 spec files are done; 035 is built; 033 is being built; one more is approved (`docs/specs/README.md`).
- The app on GitHub Pages plays against the trained network `tarok-c1` as the level "Agent", in three strength steps. The user's phone test passed on 6 Dec: p95 move time 121 ms online, 99 ms offline (D194). Builds after spec 032 and the new look are not timed on the phone.
- The second release, `tarok-c2` (a fine-tune of `tarok-c1`), beats every opponent in the ladder. Against the rule bot: +4.47 points per deal (+4.17 to +4.76) on 10,000 deals. Against `tarok-c1`: +0.52 to +0.92 on two seeds (`src/bots/results/eval/tarok-c2/ladder.json`; `src/bots/results/eval/tarok-c1/ladder.json`).
- Two new runs with the spec 034 changes lost to `tarok-c2`. The 6 × 256 net lost by 4.8 points per deal; the 4 × 256 check run (`tarok-c1`'s size) by 5.8 (spec 034 Results). Neither is released.
- The models are weak in team play. `tarok-c2` gives a winning teammate its highest-point card a little less often than random play (spec 033, E7).
- Not started: explanations in the app, Learn, the adviser, the search benchmark of G6.

## 2. Order of work (D82) against what exists

| Step | Content (D82) | State | Specs |
|---|---|---|---|
| 0 | Repo skeleton: README with goals, `CLAUDE.md`, progress file, CI, licences | done | 001 |
| 1 | Engine stage 0: rules, Default preset, T0 toggles, tests, CLI, records, random and rule bots, seeded deals, speed harness and gate | done, except 11 of the 12 T0 toggles and the speed gate (G3); the CLI is the arena's (`src/bots/src/bin/arena.rs`). The toggles are planned as spec 036 (D248). | 002, 004, 005, 009, 010, 011, 013, 031 |
| 2 | Training pipeline: PyO3 actors, learner, stage-1 run | done | 003, 006, 007, 008, 012, 014 to 018 |
| 3 | App shell while training runs: table, play vs the rule bot, cards, PWA, Pages | done; a new look from template C3-B (D239, D240) | 019, 023, 035 |
| 4 | WASM export of engine and forward pass, first checkpoint in the browser, levels | done: `tarok-c1` is the level "Agent" in the app, with three steps Težko, Srednje and Lažje (D222, D223). The app keeps `tarok-c1` (D227). | 020, 022, 032 |
| 5 | Stage-2 training with monitors | see the note below | — |
| 6 | Explanations | started: the network's signals are measured (G8 to G10). The explanation specs 025 to 030 are not drafted at `7a8a029`; their order is D261. | 024 |
| 7, 8 | Learn; adviser entry | not started | — |
| 9 | Evaluation | started: the redraw of hidden cards and parts E1, E3, E7 and E8 are built and run. E2, E4 to E6 and the playout bot of G6 (D251) are not built. | 033 |
| 10 | Report and demo | the report skeleton was built early (D85) | 021 |

Note on step 5, a reading by Claude: D107 trains every phase from the first run, so the stage-2 phases are already in training. D107 replaces the curriculum of D21; it does not name step 5. G5's ranges "set in stage 2" are not set.

Work outside the D82 steps, decided by the user: training changes to make the agent stronger (specs 032 and 034; D205, D229, D266). Since D266 (11 Dec) the work on the agent runs beside the evaluation suite. The final agent is frozen on 5 Jan (D268).

Sprint 1 started on Mon 23 Nov (`plan.md`, section 7). Specs 001 to 007 and 013 were done by 12 Nov. Spec 008 ran on 12 Nov and was committed on 23 Nov (`docs/progress.md`). 186 of the 237 commits are from 23 Nov on (`git rev-list --count --since=2026-11-23 7a8a029`).

## 3. Goals table (G1 to G19)

Goal text: `README.md`. Status words: met, partly met, not met, not measured, not started.

| Goal | Threshold (short) | Measured | Status | Source |
|---|---|---|---|---|
| G1 | ≥ 150 rule-scenario tests over the baseline and every T0 toggle value; property tests on 10,000 random deals; `cargo test` in CI | Every contract of the Default preset has scenario tests per rule. 333 engine tests passed on 2026-12-08. Property tests run 10,000 cases each. A second scorer agrees on 10,000 random deals. Of the 12 T0 toggles, only S6 (odprti berač) is built, behind a switch, off. Spec 036 is to build the other 11 (D248). Scenario tests are not counted apart from the other tests. | partly met | `docs/progress.md` (specs 002, 005, 010; spec 032 part 2 entry); `docs/architecture.md`; `docs/planning/rule-switches.md` |
| G2 | Native, WASM and PyTorch agree on legal sets and scores for 1,000 games; forward pass within 1e-4 f32 / 1e-2 f16 on 1,000 states; in CI | Legal sets, encoding arrays, records and scores agree on 1,000 games on all three sides. On CI's random networks the forward pass is within the limits: f32 1.8e-6, f16 9.2e-4 against f32. The released networks miss 1e-4: `tarok-c1` 0.00245 absolute, `tarok-c2` 0.00156. Both pass the release limits of D186 and D187 instead (relative limit 2e-3: `tarok-c1` 1.18e-3, `tarok-c2` 3.67e-4). | partly met | `docs/specs/019-app-shell-and-play.md` criterion 8; `docs/specs/020-forward-pass-and-wasm.md` Results; `models/tarok-c1/MODEL.md`; `models/tarok-c2/MODEL.md` |
| G3 | ≥ 10,000 steps/s end to end on the training PC | Transformer at most 6,506 decisions played per second (smoke run); 4,914 in the fine-tune of `tarok-c2`. MLP 22,530 to 34,743. D128 lowers G3 to a figure the transformer can reach. That figure is not set yet (C13 open). | not met | `docs/progress.md` (specs 008, 012; spec 032 part 3 entry); `docs/planning/decisions.md` D128; `docs/planning/open-questions.md` C13 |
| G4 | Agent beats the rule bot: mean > 0, 95% CI excludes 0, ≥ 1,000 deals | `tarok-c1` against `rule-v0`, 10,000 deals, eight seatings: h +0.070 (+0.064 to +0.076). `tarok-c2`, seed 33103: h +0.0893 (+0.0833 to +0.0953), +4.47 points per deal. | met | `models/tarok-c1/MODEL.md`; `src/bots/results/eval/tarok-c2/ladder.json` |
| G5 | 0 illegal moves in 10,000 self-play deals; declare, pass and announcement rates per contract logged and within ranges set in stage 2 | 0 illegal actions in the runs of `tarok-c1` (215,638,486 decisions) and `tarok-c2` (35,433,520). The four runs of spec 012 also had 0. Declare, pass and win rates are logged per update. Claim rates are measured per bonus and side (E3), not per contract. No decision sets the ranges. | partly met | `docs/progress.md` (spec 012 run logs; spec 032 part 3 entry); `docs/specs/033-evaluation-suite.md` (E3) |
| G6 | Agent vs the search benchmark, 95% CI, ≥ 1,000 deals | No search bot exists yet. A playout bot is planned in spec 033 (D251), measured at 32 and 128 redraws per action (D259). | not started | `docs/specs/033-evaluation-suite.md`; `docs/planning/decisions.md` D251, D259 |
| G7 | Transformer vs MLP control, same step budget, 95% CI, ≥ 1,000 deals, reported | At 3,000 updates (107.0 to 107.6 million decisions each): transformer 12 vs MLP 12, h +0.011 (+0.004 to +0.019), 10,000 deals. Transformer 13 vs MLP 12, h −0.040 (−0.058 to −0.022), 2,000 deals. Who is ahead depends on the opponent; the order is not settled. | met (reported) | `docs/specs/012-first-full-training-run.md` Results |
| G8 | Partner prediction before the called king falls ≥ 50% on 5,000 held-out deals | `tarok-c1` on 5,000 held-out deals: declarer 76.8% (75.7 to 78.0) against chance 33.3%; opponent 89.4% (88.7 to 90.1) against 50%. | met | `docs/specs/024-signals-measured.md` Results; `models/tarok-c1/signals.json` |
| G9 | Belief Brier score ≥ 10% better than uniform | 6.3% (6.3 to 6.4) better than uniform. Recorded as not met; no training change for the head (D202). | not met | `docs/specs/024-signals-measured.md` Results; D202 |
| G10 | Q-head calibration reported on held-out deals | Q of the action taken: mean error +0.1, mean absolute error 25.9 relative points, correlation 0.61. | met (reported) | `docs/specs/024-signals-measured.md` Results |
| G11 to G13 | Attribution sanity, counterfactual consistency, template audit | Explanations are not built (D82 step 6). | not started | — |
| G14 | Move ≤ 500 ms on a Honor 200; shell plus weights ≤ 15 MB; first load ≤ 5 s on 4G | Move: the user's phone at "Agent" on 6 Dec, p95 121 ms online (46 moves), 99 ms offline (54 moves). Size: precache 8.57 MB with the weights, after the new look. First load on 4G: not measured with the weights. Before the weights, "Začni" was usable at 2.73 s on simulated slow 4G (page CPU ×4). | partly met | D194; `docs/specs/022-network-level-in-app.md` criterion 33; `docs/specs/035-redesign-c3b.md` Results; `docs/specs/019-app-shell-and-play.md` criterion 62 |
| G15 to G17 | Coached play, review and adviser end to end; adviser entry ≤ 6 min; ≥ 3 lessons and ≥ 8 rule cards | Not built (D82 steps 7 and 8). The deal review at the end of a deal exists (spec 023); coached review does not. | not started | `docs/specs/023-deal-record-at-the-end.md` |
| G18 (T1) | ≥ 30 deals against the agent by ≥ 2 people | Not started. | not started | — |
| G19 | 100% of commits on `main` carry the trailer; an AI-log row per session; README lists every tool with a pinned tag | 236 of 237 commits carry `Produced-by:`. The one without is `5b6c1f1` (2026-11-09, gitattributes and gitignore). 0 trailers name a tag missing from the AI log. The AI log has 65 rows; no script checks that every session has one. The README stack table lists all three model tags. | not met (1 commit) | `tools/report_data.py`, run on 2026-12-12 up to `7a8a029`; `git log`; `README.md` |

## 4. What was built

- **Engine** (`src/engine`, crate `tarok-engine` 0.5.1). Four-player rules of the Default preset with every contract: klop, tri to solo ena, berač, solo brez and valat. Also the round of announcements and kontra, radelci and scoring. A card-point win at 35 points plus a card (spec 031, D197). A training-only penalty for the announcer of a failed claim; the paper score is unchanged (spec 032 part 2, D210). Seeded deals, JSON records with replay, the encoding of `docs/encoding.md` and a vectorised environment. Encoding version 2 maps suits to a canonical order (spec 034, D238). Odprti berač and barvni valat sit behind one switch, off. Source: `docs/architecture.md`; specs 031, 032, 034.
- **Bots and arena** (`src/bots`, crate `tarok-bots`). `random`, `silent-random`, the rule bot `rule-v0` with 34 numbered lines, the net bot, and a duplicate arena in eight seatings (D25). Four choice rules and temperature steps for the net bot (spec 032). A bot sees only its own view. Source: specs 011, 022, 032.
- **Evaluation** (`src/bots`, `tools/eval_ladder.py`). A redraw of hidden cards that keeps everything a seat has seen. Parts built: the strength ladder (E1), the contract and claim table (E3), the team-play measure (E7) and a paired comparison per contract (E8). Source: spec 033.
- **Training** (`src/train`). A PyO3 binding to the engine. A transformer (3,767,590 parameters) and an MLP control. PPO with a full-information critic and aligned collection (spec 016). An entropy controller per phase. Fine-tuning from a checkpoint (`--init-from`). Suit symmetry, `rule-v0` seats in the opponent pool and learning-rate decay (spec 034). Source: specs 007, 008, 012, 016, 032, 034.
- **Forward pass in Rust and WASM.** The networks by hand in Rust, and a safetensors weight format. Golden tests against PyTorch and an ONNX cross-check. An export that runs a golden check and a play check. WASM equals native bit for bit. Source: spec 020.
- **Releases** in `models/`. `tarok-c1`: transformer 12 at update 6,000, f16, in the app. `tarok-c2`: `tarok-c1` fine-tuned for 1,000 updates with lower early entropy targets and the failed-claim penalty, f16, in `models/` only (D226, D227). Source: `models/tarok-c1/MODEL.md`; `models/tarok-c2/MODEL.md`.
- **App** (`src/app`, version 0.1.0). A Vue 3 PWA on GitHub Pages (`https://lukajiglic.github.io/lukaJiglic-acs-project/`). Levels Naključni, Pravila and Agent; Agent has three steps with a measured line each (D222). The network runs in a worker from precached weights and plays offline. At the end of a deal a review shows the score lines, bidding, talon, tricks and hands; earlier deals open from the session table (spec 023). The look follows template C3-B: one font, Atkinson Hyperlegible, navy and white (spec 035). Source: specs 019, 022, 023, 032, 035.
- **Report tooling** (`report/`, `tools/`). The ERK skeleton with nine section files. Scripts generate the counts, the model table, the goals and the signals from the repo, check coverage and build the PDF. Source: spec 021; spec 024 criterion 20.
- **Process.** 30 spec files, 278 decisions, seven CI workflows (`app`, `bots`, `ci`, `engine`, `forward`, `report`, `train`). Sources: `docs/specs/`; `docs/planning/decisions.md`; `.github/workflows/`.

## 5. Measurements

Stage-0 measurements are the engine speed, the pipeline speed and spec 012's runs. The rest was measured later in the sprint.

**Engine speed** (Ryzen 5 5600; threads and load per row):

| Measure | Value | Source |
|---|---|---|
| Card play only, one thread | 35.8 to 36.6 million plays per second (about 750,000 deals per second) | `docs/progress.md`, spec 002 |
| Whole random deals, flow A, one thread, CPU shared with a training run | 349,000 to 362,000 deals per second | `docs/progress.md`, spec 005 |
| Environment, 1,024 tables, observation written every step, through Python | 396,822 steps/s on 1 thread; 976,682 on 12 | `docs/progress.md`, spec 006 |

**Pipeline end to end (G3)**, decisions played per second on the training PC:

| Run | Transformer | MLP | Source |
|---|---|---|---|
| Smoke run, flow A, 200 updates | 6,506 | 34,743 | `docs/progress.md`, spec 008 |
| Longer run, flow A, 2,000 updates | 4,948 | 33,848 | `docs/progress.md`, spec 014 |
| Full run, flow C, seed 12 (6,000 / 3,000 updates) | 4,817 | 22,530 | `docs/progress.md`, spec 012 run logs |
| Fine-tune of `tarok-c2`, 1,000 updates | 4,914 | — | `docs/progress.md`, 2026-12-09 (spec 032 part 3) |

**Training runs** (all on flow C, the whole Default preset):

| Run | Updates | Decisions played | Hours | Illegal actions | Source |
|---|---|---|---|---|---|
| MLP 12 | 3,000 | 107,517,411 | 1.33 | 0 | `docs/progress.md`, spec 012 run logs |
| MLP 13 | 3,000 | 107,566,345 | 1.40 | 0 | same |
| Transformer 12 (`tarok-c1`) | 6,000 | 215,638,486 | 12.44 | 0 | same |
| Transformer 13 | 6,000 | 214,756,296 | 12.43 | 0 | same |
| Fine-tune (`tarok-c2`) | 1,000 | 35,433,520 | 2.00 | 0 | `docs/progress.md`, 2026-12-09 (spec 032 part 3) |
| 6 × 256, spec 034 improvements | 3,000 | not recorded for the whole run (note) | not recorded | 0 in the last part (note) | `docs/specs/034-training-improvements.md` Results |
| Check run, 4 × 256, spec 034 improvements | 2,540 of 3,000; stopped, cause not seen | not recorded | about 6.5 (19:59 to 02:29) | not recorded | `docs/specs/034-training-improvements.md` Results |

Hours for spec 012's runs are hours of updates. Note on the 6 × 256 run. Spec 034 and `docs/progress.md` (2026-12-10) give 34.2 million decisions for the whole run. That is wrong by arithmetic. The run's `summary.json` (not committed) holds 34,244,000 decisions in 13,084 s and 0 illegal actions. The run was resumed twice, last from checkpoint 2,100. 34,244,000 over 900 updates is 38,049 per update; the fine-tune played 35,434 per update. Over 3,000 updates it would be 11,415. So the summary covers the last 900 updates only.

**Strength** (eight seatings; h with its 95% interval; 10,000 deals unless named):

| Match | Seed | h | Points per deal | Source |
|---|---|---|---|---|
| `rule-v0` vs `random` (1,000 deals) | — | +26.91 (+25.84 to +27.97) | — | `docs/progress.md`, spec 011 |
| `tarok-c1` vs `rule-v0`, draw in every phase | — | +0.070 (+0.064 to +0.076) | +3.5 | `models/tarok-c1/MODEL.md` |
| `tarok-c1` vs itself at update 3,000 | — | +0.078 (+0.072 to +0.085) | — | `models/tarok-c1/MODEL.md` |
| `tarok-c1` vs transformer 13 at 6,000 | — | +0.014 (+0.008 to +0.021) | — | `models/tarok-c1/MODEL.md` |
| `tarok-c2` vs `rule-v0` | 33103 | +0.0893 (+0.0833 to +0.0953) | +4.47 (+4.17 to +4.76) | `src/bots/results/eval/tarok-c2/ladder.json` |
| `tarok-c2` vs `tarok-c1` | 33104 | +0.0184 (+0.0128 to +0.0240) | +0.92 (+0.64 to +1.20) | same |
| `tarok-c2` vs silent random | 33102 | +5.893 (+5.846 to +5.939) | +294.6 | same |
| `tarok-c2` vs random | 33101 | +25.41 (+25.13 to +25.70) | +1,270.7 | same |
| `tarok-c1` vs `rule-v0` | 33103 | +0.0987 (+0.0931 to +0.1044) | +4.94 (+4.65 to +5.22) | `src/bots/results/eval/tarok-c1/ladder.json` |
| `tarok-c1` vs `tarok-c2` | 33105 | −0.0104 (−0.0159 to −0.0049) | −0.52 (−0.79 to −0.25) | same |
| 6 × 256 run vs `tarok-c2` | 34400 | −0.096 (−0.104 to −0.088) | −4.8 | `docs/specs/034-training-improvements.md` Results |
| 6 × 256 run vs `rule-v0` | 32100 | +0.039 (+0.035 to +0.044) | +2.0 | same |
| Check run, checkpoint 2,500, vs `tarok-c2` | 34400 | −0.116 (−0.126 to −0.106) | −5.8 | same |

`tarok-c2` beats `tarok-c1` directly but scores less against `rule-v0` on the same deals (+4.47 against +4.94). Spec 032 found the same order on seed 32100. The paired difference was −0.37 points per deal (h −0.0074, −0.0119 to −0.0029; `docs/progress.md`, 2026-12-09). `tarok-c1` also scores more against random and silent random (+25.68 and +6.16 in h, against +25.41 and +5.89).

**The app's strength steps** (`tarok-c1` against `rule-v0`, seed 32100; D222; `models/tarok-c1/strength.json`): Težko (T = 0) +5.3 points per deal, Srednje (T = 1.5) +4.2, Lažje (T = 3) +2.4.

**What the evaluation found about play** (`tarok-c2`; spec 033 Results):

- Contracts (E3, 10,000 deals of self-play): ena 63.6%, solo tri 36.4%, one solo dve; never klop, tri or dve. `rule-v0` plays dve in 32.6%.
- Per contract (E8, relative column against `rule-v0`): ahead in every group but its own dve (340 seat-deals, −10.8 points). Ahead also where it did not declare (+4.9).
- Team play (E7): it gives a winning teammate its highest-point card in 26.4% to 34.4% of spots with a choice of value. Random play: 34.2% to 37.9%. `rule-v0`: 37.2% to 65.9%.
- King calls (`docs/specs/034-training-improvements.md` Results, 4,000 deals): `tarok-c1` calls the king of pik in 86.5%, `tarok-c2` in 98.8%. With suit symmetry the 6 × 256 net calls each king in 24.1% to 25.6%.

**The network's signals** (`tarok-c1`, 5,000 held-out deals; spec 024 Results): partner head and card-location head as in G8 and G9. Q overrates actions the network plays with π under 1% by +58.4 relative points against playouts. From π 1% up, the playout interval contains 0. There, Q gaps are 4.3 to 12.3 points larger than the playout loss.

**Forward pass and app** (spec 020 Results; spec 022 Results; spec 035 Results; D194):

- Native, 6 threads: transformer 3,800 decisions per second, MLP 38,967.
- WASM in Node, SIMD, f16: cached transformer decision median 5.44 ms (gate 20 ms).
- Net bot native, one thread: median 2.30 ms, p95 4.71 ms per decision.
- The user's phone at "Agent": online median 63 ms, p95 121 ms; offline median 64 ms, p95 99 ms (gate 500 ms).
- Precache: 8.57 MB of 15 MB after the new look; the weights are 7,541,428 bytes of it.
- Lighthouse on the Pages build, mobile, CPU ×4: performance 98, accessibility 100, interactive at 1.9 s. Measured before the weights and the new look (spec 019).

**Tests**, latest count in each file; not recounted for this document:

| Suite | Count | Source |
|---|---|---|
| Engine, `cargo test` | 333 | `docs/progress.md`, 2026-12-08 (spec 032 part 2) |
| Bots, `cargo test` | 83 | `docs/progress.md`, 2026-12-08 (spec 032 part 3) |
| WASM crate | 43 | `docs/progress.md`, 2026-12-08 (spec 032 part 2) |
| Training, `pytest -m "not slow"` | 498 of 499 | `docs/progress.md`, 2026-12-09 (spec 034) |
| App unit tests | 200, 2 skipped | `docs/progress.md`, 2026-12-10 (spec 035) |
| App browser runs, Chromium and WebKit | 90, 2 skipped | `docs/progress.md`, 2026-12-10 (spec 035) |
| Report tools | 108 | `docs/progress.md`, 2026-12-08 (spec 032 part 2) |

Tests added later by spec 033 (redraw 9, ladder 10, E3 4, E7 7) are counted in their spec, not in a suite total.

## 6. What broke

Each item names its entry in `docs/progress.md` or its spec.

**Up to 5 Dec (draft 1):**

- **G3 is not met for the transformer.** It never reached 10,000 steps/s. It ran at 4,817 to 6,506 in the runs of section 5. D128 lowers the goal; the new figure is still open (C13).
- **GPU memory.** On flow A the transformer's allocator reserved 6,484 MiB on a 6,144 MiB card. The run was 24% slower (spec 014). A limit of 5,000 MiB fixed it (spec 015). On flow B the transformer ran out of memory in update 3. Freeing the acting cache before the update step fixed it (spec 018, D155).
- **CUDA faults.** "Misaligned address" and "unspecified launch failure" stopped transformer runs (spec 016). The fault stopped the released run twice more. The run script went on from the last checkpoint and lost 58 and 79 updates (spec 012, stage h).
- **Another program on the GPU.** A video render of another project took 3 to 5 GB of the card in bursts. The speed of the seven runs of spec 017 is not used for that reason.
- **Evaluation defect.** The evaluation seeded its sampling anew in every seating and chunk. Its intervals were too narrow for weak policies. A review pass found it; it was fixed before the commit (spec 015).
- **The comparison rule changed.** A lone seat among three of another network scores about 0.055 less, whichever network it is. The user changed the rule to h (D158). The rule was changed after the result was seen; spec 016's Results say so.
- **G4 was not met at first.** At 3,000 updates transformer 12 showed no difference from the rule bot: h +0.004 (−0.002 to +0.010). Both transformers met G4 at 6,000 updates (spec 012).
- **The release export failed twice.** f32 rounding alone exceeds 1e-4 on a trained network. The user set the release limits (D186, D187).
- **Toolchain incident.** The review agent of spec 003 ran `rustup` and installed a 588 MB MSVC toolchain. It was removed and the toolchain file disabled (ai-log row 5d; `docs/progress.md`, spec 002 entry).
- **Usage limits** stopped sessions several times from 11 Nov, most on 24 and 25 Nov. The work moved to Opus 5.5 (D152). Sources: `docs/progress.md`, 2026-11-24 and 2026-11-25; ai-log rows 6, 9 and 10.
- **Process slips.** The repo went public on 24 Nov, one day after the R5 date (D145). Two specs had code before tests, against D73 (specs 010, 011). The first Results of spec 017 said its checkpoints do not depend on the GPU load. That was wrong and was withdrawn.

**From 5 to 12 Dec:**

- **Exactly 35 card points was scored as a loss.** The user found it. D197 makes 35 points plus a card a win. Spec 031 fixed it: 157 of 20,000 `rule-v0` deals (0.79%) change their result (`docs/progress.md`, 2026-12-07).
- **Failed opponent claims.** The user saw opponents announce bonuses they could not make. `tarok-c1`, drawn from its policy, made 198 opponent trula claims; 158 failed (`docs/progress.md`, 2026-12-07). The fix: the most likely action before the first card (D204) and a training penalty (D210). The fine-tune's failed opponent claims fell from 302 to 14 (spec 032 part 3).
- **King of pik.** `tarok-c1` calls it in 86.5% of king calls; the fine-tune raised it to 98.8%. A suit-fair patch at play time lost 0.99 points per deal, so the fix went into training as suit symmetry (spec 034).
- **`tarok-c2` is a mixed result.** It beats `tarok-c1` directly but scores 0.37 points per deal less against `rule-v0` (spec 032 part 3; section 5). The user released it and kept `tarok-c1` in the app (D226, D227).
- **The bigger network lost.** The 6 × 256 run with the spec 034 improvements lost to `tarok-c2` by 4.8 points per deal. It never bid solo tri; in that match `tarok-c2` plays it in 21% of deals and wins 80% (spec 034 Results). Its f16 export failed the golden check (0.00237 against 2e-3).
- **The check run lost too and stopped.** The 4 × 256 check run took up solo tri but lost by 5.8 points per deal at checkpoint 2,500. It stopped at update 2,540; the cause was not seen. Size alone does not explain the loss (spec 034 Results). Its checkpoints 1,500 and 2,000 lost by 10.7 and 7.2 points per deal. No run has followed yet.
- **Team play.** The models do not cooperate (section 5). The user asked for it first (D245, D266).
- **A paused run lost work.** The trainer ignores Ctrl-C, so a pause closed its terminal and lost the updates since the last checkpoint (spec 034 Results).
- **Export and evaluation scripts.** The first `tarok-c2` export failed its play check: the new engine file made the Python module look stale. An evaluation script stopped with exit code 4 and no message; the cause is not known (`docs/progress.md`, 2026-12-09).
- **Flaky and stale tests.** `net-store.test.ts` fails about one run in three in engine teardown. Spec 012's `machine` test c14 fails since engine 0.5.0; its reference names 0.4.0. Rows 22 and 23 of `scripts/check-tests.mjs` no longer match `net.rs`. None of the three is fixed (`docs/progress.md`, 2026-12-08 and 2026-12-10). WebKit races in spec 019's tests were fixed in the tests (specs 022, 023).
- **Signals for newer networks.** `signals.py` refuses another engine version and encoding version 2. So G8 to G10 are measured for `tarok-c1` only (`docs/progress.md`, 2026-12-07 and 2026-12-09). The WASM crate and the app also refuse encoding version 2 (spec 034, criterion 5).

## 7. Next sprint

Fixed points: sprint review Mon 21 Dec; report, code and demo Mon 11 Jan (`plan.md`, section 7). The exam is on Mon 4 Jan (`docs/planning/course-requirements.md`). The final agent is frozen on 5 Jan (D268). From 5 to 7 Jan it goes into the app. From 8 to 10 Jan E1 to E6 run again for the report.

- Agent: team play first (D245, D266), then the rule toggles and the extra contracts.
- The final agent has team play, the rule toggles and odprti berač with barvni valat (D267). The app must read encoding version 2 before it goes in (D267). Each training run is planned with a hypothesis and early checks, and asked first (D208, D269).
- Spec 033: the playout bot and G6, then E2, E4, E5, E6 (D260).
- Specs in order after 033 (D261):
  - 036: the 12 T0 toggles and the rules screen.
  - 025: the explanation panel.
  - 026: the coach and the grades.
  - 037: odprti berač and barvni valat through the app.
  - 027 to 030: attributions and counterfactuals, Learn, the adviser, evaluation and report.
- T0 scope is checked at the sprint review and cut then if needed (D243).
- Step 10: the report and the demo script (D83).
- Open with the user: the new figure of G3 (C13); which entropy mean the controller steers on (C16).

## 8. AI-log excerpt

From `docs/planning/ai-log.md`: 65 rows. 54 of them are sub-rows, and 44 sub-rows name a review pass (`tools/report_data.py`, 2026-12-12). Rows are shortened; the full text is in the file.

| Row | Date | Model | What the AI did | What the user did |
|---|---|---|---|---|
| 1 | 2026-11-06 | `claude-fable-5-1` | Read the course material; four research subagents; planning files; first batch of decisions | Wrote the brief and the planning rules; decides every item |
| 5 | 2026-11-10 | `claude-fable-5-2` | Screen spec; Figma wireframe through the Figma connector; pitch text; build plan; drafts of specs 001 to 004 | Answered Batches 9 and 10; said work can begin (D103); approved specs 001 to 005 and 007 |
| 10 | 2026-11-25 | `claude-opus-5-5` | Continued after a usage-limit stop on a new model; switched the side sessions | Switched the work to Opus 5.5 (D152) |
| 11l | 2026-12-04 to 05 | `claude-opus-5-5` | Built spec 020; two release exports stopped at the limits; exported `tarok-c1` | Answered Batches 30 and 31 (D186, D187) |
| 11w | 2026-12-07 | `claude-opus-5-5` | Measured the claims of `tarok-c1`; drafted spec 032 and Batch 39 | Reported failed opponent claims; withdrew Batch 37 (D203) |
| 12d | 2026-12-09 | `claude-opus-5-5` | Released `tarok-c2`; measured the king-call bias; searched the literature; chose a canonical suit order (D238); built spec 034 | Asked Claude to find the form of suit symmetry by thinking, measurement or research |
| 12f | 2026-12-10 | `claude-opus-5-5` | Paused, resumed and evaluated the 6 × 256 run; an Opus review fixed three wrong statements | "pause training"; "continue"; "Do the evaluation" |
| 12j | 2026-12-11 | `claude-opus-5-5` | Widened E7 to every team; ran E1, E3, E7, E8 | Set a condition on spec 033's departures (D262, D263); the rule for training runs (D269) |

Models by tag (`tools/report_data.py`, 2026-12-12). Dates come from the AI log; commit counts are up to `7a8a029`:

| Model tag | First use | Last use | Commits |
|---|---|---|---|
| `claude-fable-5-1` | 2026-11-06 | 2026-11-10 | 10 |
| `claude-fable-5-2` | 2026-11-10 | 2026-11-25 | 79 |
| `claude-opus-5-5` | 2026-11-25 | 2026-12-11 | 147 |

No commit says `Produced-by: user`. At least 24 of 278 decisions went against Claude's recommendation. 18 rows say "Claude had recommended" (`tools/report_data.py`, 2026-12-12). D125, D126 and D128 also went against it (`open-questions.md`, Batch 11; ai-log row 6). So did D223, D229 and D241, in other words (`decisions.md`).

## 9. The talk: one live thing

D84 asks for one live thing. D190 chose a deal on the phone at the Pages address, against the network ("Agent"), with the rule bot as the fallback. The talk is now on a laptop. The plan below replaces the phone (D296).

- **What.** A deal against "Agent", step Težko, in Chrome on the laptop at `https://lukajiglic.github.io/lukaJiglic-acs-project/`. The same app and network as on the phone; nothing to install.
- **Screen.** Full screen (F11) at zoom 100%. Checked on 13 Dec in an emulated window of 1366 × 768, not on the demo laptop. There the table, the hand and the bid buttons fit without scrolling. With the browser bar (1366 × 640), and at zoom 125% or 150%, the bid buttons fall below the edge. If they are cut off, zoom out to 90% or 80% (Ctrl and minus). On a 1920 × 1080 screen, zoom 125% may fit; check it.
- **The projector.** Windows often drops the laptop to the projector's resolution, for example 1280 × 720. Check the bid buttons in that mode before the talk.
- **The evening before**, on the demo laptop, in a normal Chrome window (not a private one: it stores nothing). With internet, open the address once. The app stores itself and the weights (8.57 MB) for offline use. Start a session against "Agent", play one whole deal, and stop at the bidding of the second deal. The session is stored in the browser and survives a reload. Then turn Wi-Fi off and reload: the app must start and the Agent must move.
- **In the 90 seconds.** On Home, press "Nadaljuj": the second deal goes on. Do not press "Začni" on the setup sheet: a new session closes the stored one, and its first deal can no longer be reviewed. Bid, let the agents bid, and play three or four tricks. Then open the review of the first deal from the session table.
- **Fallbacks, in order.** No network: the stored app runs offline. The Agent does not load: the level "Pravila" (the rule bot). The laptop or the projector fails: screenshots of the table and the review, taken the evening before.
- **A dry run** with a timer, on the laptop and the projector cable if possible.

## 10. Decided for this file

Answered by the user on 5 Dec ("All recommended").

1. **Live thing in the talk** (D190): a deal against "Agent" on the phone; the rule bot as fallback. Amended on 13 Dec (D296): on a laptop, as in section 9.
2. **Length** (D191): the full document stays.
3. **Language of the talk notes** (D192): English.
4. **When the numbers are frozen** (D193): refreshed on 12 Dec, then frozen.

Answered on 13 Dec (Batch 61, "Accept (a), (a)"): the live demo on a laptop (D296, sections 9 and 11) and section 12 (D297).

The counts above come from this command, run in cmd from the repo root. `--out` keeps the generated files out of `report/`. The script reads `decisions.md` and `docs/specs/` as they are now; the 278 decisions and 30 spec files are the counts at `7a8a029` (`git show 7a8a029:docs/planning/decisions.md`).

```bat
python tools\report_data.py --until 7a8a029 --out %TEMP%\report-data
```

## 11. Talk notes (5 minutes, English, D192)

1. **What it is** (30 s). Tarok trener: a Slovenian tarok agent trained by self-play, and a phone app around it. The agent plays; later it is to explain and coach.
2. **How it is built** (60 s). Rust engine, PPO with a transformer on one GTX 1660 SUPER, the forward pass in WASM in a PWA. Agents write specs, code and tests; the user decides each item: 278 decisions by 12 Dec.
3. **Live** (90 s). A deal against "Agent" on the laptop at the Pages address, full screen (section 9). Press "Nadaljuj" on the session started before the talk, play a few tricks, then open the review of its first deal.
4. **Numbers** (60 s). `tarok-c2` beats the rule bot by 4.47 points per deal on 10,000 deals. It also beats a playout search bot by about 11 points per deal on 1,000 deals (G6, section 12). That bot is no stronger than the rule bot. Phone move time p95 121 ms against a 500 ms goal. 236 of 237 commits carry the model trailer.
5. **What broke** (40 s). Two new training runs lost to `tarok-c2`. The agent gives a winning teammate its best card less often than random play.
6. **Next** (20 s). The rule toggles through the bots and the app; odprti berač and barvni valat; explanations; team play; the final agent frozen on 5 Jan.

## 12. After the freeze: 12 and 13 Dec

Added in Draft 3 (D297). The numbers of sections 1 to 8 are unchanged. Spec 038 is left out (D287). Each item names its source.

**Evaluation, spec 033 built; E5 not run** (12 Dec; `docs/specs/033-evaluation-suite.md` Results):

- **G6, the search benchmark.** A playout bot: at each decision it plays out up to 8 candidate actions with `rule-v0` in all seats, on 32 or 128 redraws of the hidden cards. `tarok-c2` against it, 1,000 deals × 8 seatings, seed 33601:

  | Redraws | h | interval | points per deal |
  |---|---|---|---|
  | 32 | +0.237 | +0.088 to +0.385 | +11.8 |
  | 128 | +0.223 | +0.066 to +0.380 | +11.1 |

  G6 asks for the result with its interval, with no pass or fail. It is reported: the agent is ahead at both budgets. The playout bot does not look stronger than `rule-v0` itself.
- **E2, the decision loss per kind.** 500 positions per kind, 16 redraws each, for `tarok-c2` and `tarok-c1`. At this size the loss is about as large as the playout noise, so it gives a band, not a point. Inferred, not measured: about 0 to 10 points per decision for the five kinds before card play, about 1 to 3.5 for card plays. Card plays have a positive cross-fitted loss for both models: `tarok-c2` +1.27 (−0.12 to +2.67), its only positive kind; `tarok-c1` +0.85 (+0.40 to +1.31), its only kind with the whole interval above 0.
- **E4, 20 fixed test hands** written by Claude, each with a reason from the rules; each named action beats the others by at least 2 points per deal on 1,024 redraws. Passed: `rule-v0` 15, `tarok-c2` 15, `tarok-c1` 12, the playout bot 20. The user still reads the hands (D257).
- **E5.** The app's Settings can export the user's games ("Izvozi zapise iger"), and a tool gives the decision loss of every move. Not run yet: it needs the user's own export.
- **E6.** One report per model: `docs/eval/tarok-c2.md` and `docs/eval/tarok-c1.md`.

**The rule toggles, spec 036 parts 1 and 2** (built 13 Dec; `docs/specs/036-rule-toggles.md` Results):

- **Engine 0.6.0.** The other 11 T0 toggles (S14 discarding taroks, S18 kontra levels, and nine scoring toggles) and S40's other value (the trula trick). With S6 from before, all 12 T0 toggles are in the engine. Four presets: Default, pagat.com, Majority and Tarok.net. The Default plays exactly as before. The golden record changes only in its header. The arena files on 0.6.0 equal the 0.5.1 files deal by deal. Records are version 2 and hold every toggle.
- **Tests.** Part 1: 52 new engine tests; 20 rule sets × 2,000 random deals for the properties; a second scorer agrees on 6,000 deals per rule set. 14 wrong rules planted one at a time: all 14 caught. Part 2: 11 engine tests and 35 Python tests.
- **Training side.** The environment draws each run's rules by a plan; S6 is not drawn. Every config still plays the Default. Checkpoints and weight files list the rules they were trained on. A tool prepares a model's rule inputs for a fine-tune. No training run has used the toggles yet; that run is asked first (D208).
- **G1** stays partly met. G1 asks for at least 150 scenario tests over every T0 value and properties on 10,000 deals. Scenario tests are not counted apart (section 3), and the toggle properties run on 2,000 deals per rule set.

**Plan now** (`docs/build-plan.md`). First spec 036 part 3: the toggles in the bots, the arena and the evaluation. Then spec 037 part 1: odprti berač and barvni valat in training. Then specs 025 and 026: explanations and the coach. The app parts follow, the rules screen among them. Spec 036's check run (part 5) is asked first (D208). Team play follows if time is left. The final agent is frozen on 5 Jan (D268).

