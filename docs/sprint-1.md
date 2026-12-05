# Sprint 1: Tarok trener

Milestone deliverable for the sprint-1 checkpoint. Sun 13 Dec 2026: sprint-1 milestone self-submitted. Mon 14 Dec: a 5-minute lightning talk and this written deliverable (`docs/planning/course-requirements.md`). Content as decided in D84.

**Draft 1, 2026-12-05.** State at commit `32e31c1`. Spec 022 is being built at the time of writing; its results are not in this draft. The choices still open are listed at the end.

How to read the numbers. Every number names the file it comes from. "Not measured" means no file holds a measurement.

Terms used below:

- **h**: the half difference of the two one-against-three directions, with its paired 95% interval (D158). It decides who is ahead.
- **a**: one seat of a network among three seats of the other side (`models/tarok-c1/MODEL.md`).
- **Units**: h and a are in reward units. Reward 1 is 50 points of the paper score (`docs/progress.md`, spec 008 entry).
- **Flow A, B, C**: the engine's rule set in three steps. A: six normal contracts. B: adds announcements and kontra. C: adds klop, berač, solo brez, valat and radelci (specs 005, 009, 010).
- **Default preset**: the rule set of the first model (D43). **T0 toggles**: the 12 rule switches of tier 0 (`docs/planning/rule-switches.md`).

## 1. Summary

- Aim for this checkpoint (D84): order-of-work steps 0 to 3 of D82 (`docs/planning/plan.md`, section 5), shown as it stands.
- Reached: steps 0, 2 and 3; step 1 except the T0 toggles and the speed gate; part of step 4 (the engine and the forward pass in WASM).
- 21 of 22 specs are done; spec 022 is approved (`report/generated/counts.tex`) and in build since D188.
- The first released network, `tarok-c1`, beats the rule bot: h +0.070 (+0.064 to +0.076) on 10,000 deals (`models/tarok-c1/MODEL.md`). That is +3.5 points per deal (+3.2 to +3.8) (`docs/progress.md`, 2026-12-05).
- The app runs on GitHub Pages and plays full sessions against the bots on a phone (spec 019). The network is not in the app yet; spec 022 puts it there.
- Explanations, Learn, the adviser and the search benchmark are not started.

## 2. Order of work (D82) against what exists

| Step | Content (D82) | State | Specs |
|---|---|---|---|
| 0 | Repo skeleton: README with goals, `CLAUDE.md`, progress file, CI, licences | done | 001 |
| 1 | Engine stage 0: rules, Default preset, T0 toggles, tests, CLI, records, random and rule bots, seeded deals, speed harness and gate | done, except 11 of the 12 T0 toggles and the speed gate (G3); the CLI is the arena's (`src/bots/src/bin/arena.rs`) | 002, 004, 005, 009, 010, 011, 013 |
| 2 | Training pipeline: PyO3 actors, learner, stage-1 run | done | 003, 006, 007, 008, 012, 014 to 018 |
| 3 | App shell while training runs: table, play vs the rule bot, cards, PWA, Pages | done | 019 |
| 4 | WASM export of engine and forward pass, first checkpoint in the browser, levels | part done: engine and forward pass in WASM. The weights are not loaded in the app yet (spec 020, criterion 47). | 020; 022 (approved) |
| 5 | Stage-2 training with monitors | see the note below | — |
| 6 to 10 | Explanations, Learn, adviser entry, evaluation, report and demo | not started; the report skeleton was built early (D85) | 021 |

Note on step 5, a reading by Claude: D107 trains every phase from the first run, so the stage-2 phases are already in training. D107 replaces the curriculum of D21; it does not name step 5. G5's ranges "set in stage 2" are not set.

Sprint 1 started on Mon 23 Nov (`plan.md`, section 7). Specs 001 to 007 and 013 were done by 12 Nov. Spec 008 ran on 12 Nov and was committed on 23 Nov (`docs/progress.md`). 123 of the 174 commits are from 23 Nov on (`git rev-list --count --since=2026-11-23 HEAD`).

## 3. Goals table (G1 to G19)

Goal text: `README.md`. Status words: met, partly met, not met, not measured, not started.

| Goal | Threshold (short) | Measured | Status | Source |
|---|---|---|---|---|
| G1 | ≥ 150 rule-scenario tests over the baseline and every T0 toggle value; property tests on 10,000 random deals; `cargo test` in CI | Every contract of the Default preset has scenario tests per rule. 287 engine tests passed on 2026-11-30, before spec 020. Property tests run 10,000 cases each. A second scorer agrees on 10,000 random deals. Of the 12 T0 toggles, only S6 (odprti berač) is built, behind a switch, off. Scenario tests are not counted apart from the other tests. | partly met | `docs/progress.md` (specs 002, 005, 010); `docs/architecture.md`; `docs/planning/rule-switches.md` |
| G2 | Native, WASM and PyTorch agree on legal sets and scores for 1,000 games; forward pass within 1e-4 f32 / 1e-2 f16 on 1,000 states; in CI | Legal sets, encoding arrays, records and scores agree on 1,000 games on all three sides. On CI's random networks the forward pass is within the limits: f32 1.8e-6, f16 9.2e-4 against f32. The released network misses 1e-4: 0.00245 absolute. It passes the release limits of D186 and D187 instead (relative 1.18e-3, limit 2e-3). | partly met | `docs/specs/019-app-shell-and-play.md` criterion 8; `docs/specs/020-forward-pass-and-wasm.md` Results; `models/tarok-c1/MODEL.md` |
| G3 | ≥ 10,000 steps/s end to end on the training PC | Transformer 4,817 decisions played per second over 6,000 updates. MLP 22,530 over 3,000 updates. D128 lowers G3 to a figure the transformer can reach. That figure is not set yet (C13 open). | not met | `docs/progress.md` (spec 012 run logs); `docs/planning/decisions.md` D128; `docs/planning/open-questions.md` C13 |
| G4 | Agent beats the rule bot: mean > 0, 95% CI excludes 0, ≥ 1,000 deals | `tarok-c1` against `rule-v0`, 10,000 deals, eight seatings: h +0.070 (+0.064 to +0.076); a +0.054 (+0.047 to +0.062). | met | `models/tarok-c1/MODEL.md`; `docs/specs/012-first-full-training-run.md` stage (h) |
| G5 | 0 illegal moves in 10,000 self-play deals; declare, pass and announcement rates per contract logged and within ranges set in stage 2 | 0 illegal actions in all four full runs, 215,638,486 decisions in the released run alone. Declare, pass and win rates are logged per update. Announcement rates are logged overall, not per contract. No decision sets the ranges. | partly met | `docs/progress.md` (spec 012 run logs); `docs/planning/decisions.md` |
| G6 | Agent vs the search benchmark, 95% CI, ≥ 1,000 deals | No search bot exists and no spec builds one. | not started | `docs/architecture.md`; `docs/specs/` |
| G7 | Transformer vs MLP control, same step budget, 95% CI, ≥ 1,000 deals, reported | At 3,000 updates (107.0 to 107.6 million decisions each): transformer 12 vs MLP 12, h +0.011 (+0.004 to +0.019), 10,000 deals. Transformer 13 vs MLP 12, h −0.040 (−0.058 to −0.022), 2,000 deals. Who is ahead depends on the opponent; the order is not settled. | met (reported) | `docs/specs/012-first-full-training-run.md` Results |
| G8 | Partner prediction before the called king falls ≥ 50% on 5,000 held-out deals | Not measured as defined. The training monitor `aux/partner_accuracy` reads 0.92 at update 6,000; a uniform guess over the possible places reads 0.76. Both count training decisions, not held-out deals before the king falls. | not measured | `docs/progress.md` (transformer 12 run log); `src/train/README.md` |
| G9 to G13 | Belief Brier score, Q-head calibration, attribution sanity, counterfactual consistency, template audit | Explanations are not built (D82 step 6). | not started | — |
| G14 | Move ≤ 500 ms on a Honor 200; shell plus weights ≤ 15 MB; first load ≤ 5 s on 4G | Parts only, without the weights in the app. Weights: 7,541,428 bytes. App precache: 914 KiB unpacked, measured on 2026-12-02, before spec 020. A cached transformer decision in Node on the training PC: median 5.44 ms, p95 12.13 ms. "Začni" usable at 2.73 s on simulated slow 4G with the page's CPU ×4; the worker's CPU is not slowed by that method. Spec 022 measures move time and size. First load on 4G is reported only if the user measures it. | not measured | `models/tarok-c1/MODEL.md`; `docs/specs/019-app-shell-and-play.md` criterion 62; `docs/specs/020-forward-pass-and-wasm.md` criterion 34; `docs/specs/022-network-level-in-app.md` |
| G15 to G17 | Coached play, review and adviser end to end; adviser entry ≤ 6 min; ≥ 3 lessons and ≥ 8 rule cards | Not built (D82 steps 7 and 8). | not started | — |
| G18 (T1) | ≥ 30 deals against the agent by ≥ 2 people | Not started. | not started | — |
| G19 | 100% of commits on `main` carry the trailer; an AI-log row per session; README lists every tool with a pinned tag | 173 of 174 commits carry `Produced-by:`. The one without is `5b6c1f1` (2026-11-09, gitattributes and gitignore). 0 trailers name a tag missing from the AI log. The AI log has 43 rows; no script checks that every session has one. The README stack table lists all three model tags. | not met (1 commit) | `tools/report_data.py`, run on 2026-12-05 up to `32e31c1` (output not committed); `git log`; `README.md` |

## 4. What was built

- **Engine** (`src/engine`, crate `tarok-engine` 0.4.0). Four-player rules of the Default preset with every contract: klop, tri to solo ena, berač, solo brez and valat. Also the round of announcements and kontra, radelci and scoring. Seeded deals, JSON records with replay, the encoding of `docs/encoding.md` and a vectorised environment. Odprti berač and barvni valat sit behind one switch, off. Three rulings of the user are built in (spec 013). Source: `docs/architecture.md`.
- **Bots and arena** (`src/bots`, crate `tarok-bots`). `random`, `silent-random`, the rule bot `rule-v0` with 34 numbered lines, and a duplicate arena in eight seatings (D25). A bot sees only its own view. Source: spec 011.
- **Training** (`src/train`). A PyO3 binding to the engine. A transformer (3,767,590 parameters) and an MLP control. PPO with a full-information critic and aligned collection (spec 016). An entropy controller per phase. Evaluation in eight seatings. Source: specs 007, 008, 012, 016; `models/tarok-c1/MODEL.md`.
- **Forward pass in Rust and WASM.** The networks by hand in Rust, and a safetensors weight format. Golden tests against PyTorch and an ONNX cross-check. An export that runs a golden check and a play check. WASM equals native bit for bit. Source: spec 020.
- **First release** `models/tarok-c1`: transformer 12 at update 6,000, f16. Source: `models/tarok-c1/MODEL.md`.
- **App** (`src/app`). A Vue 3 PWA on GitHub Pages (`https://lukajiglic.github.io/lukaJiglic-acs-project/`). 54 cards from one script, the table in every state, sessions with radelci, storage and resume. It plays offline against the bots. The user ran the manual phone test and confirmed it on 2026-12-04. Source: spec 019; `docs/progress.md`.
- **Report tooling** (`report/`, `tools/`). The ERK skeleton with nine section files. Scripts generate the counts, the model table and the goals from the repo, check coverage and build the PDF. Source: spec 021.
- **Process.** 22 specs, 188 decisions, seven CI workflows (`app`, `bots`, `ci`, `engine`, `forward`, `report`, `train`). Sources: `report/generated/counts.tex`; `.github/workflows/`.

## 5. Stage-0 measurements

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

**The full training runs** (spec 012; all on flow C, the whole Default preset):

| Run | Updates | Decisions played | Hours of updates | Illegal actions |
|---|---|---|---|---|
| MLP 12 | 3,000 | 107,517,411 | 1.33 | 0 |
| MLP 13 | 3,000 | 107,566,345 | 1.40 | 0 |
| Transformer 12 (released) | 6,000 | 215,638,486 | 12.44 | 0 |
| Transformer 13 | 6,000 | 214,756,296 | 12.43 | 0 |

Source: `docs/progress.md`, spec 012 run logs.

**Strength** (eight seatings; h with its 95% interval):

| Match | Deals | h | Source |
|---|---|---|---|
| `rule-v0` vs `random` | 1,000 | +26.91 (+25.84 to +27.97) | `docs/progress.md`, spec 011 |
| `tarok-c1` vs `rule-v0` | 10,000 | +0.070 (+0.064 to +0.076) | `models/tarok-c1/MODEL.md` |
| `tarok-c1` vs `random` | 2,000 | +25.753 (+25.115 to +26.390) | `models/tarok-c1/MODEL.md` |
| `tarok-c1` vs itself at update 3,000 | 10,000 | +0.078 (+0.072 to +0.085) | `models/tarok-c1/MODEL.md` |
| `tarok-c1` vs transformer 13 at 6,000 | 10,000 | +0.014 (+0.008 to +0.021) | `models/tarok-c1/MODEL.md` |

**Forward pass and app** (spec 020 Results, spec 019 criterion 62):

- Native, 6 threads: transformer 3,800 decisions per second, MLP 38,967.
- WASM in Node, SIMD, f16: cached transformer decision median 5.44 ms (gate 20 ms); `.wasm` 444,805 bytes.
- Lighthouse on the Pages build, mobile, CPU ×4: performance 98, accessibility 100, interactive at 1.9 s. Without the weights.

**Tests**, latest count in each file; not recounted for this document:

| Suite | Count | Source |
|---|---|---|
| Engine, `cargo test` | 287, before spec 020's forward tests | `docs/progress.md`, spec 010 (2026-11-30) |
| Training, `pytest -m "not slow"` | 424 | `docs/progress.md`, spec 012 (2026-12-01) |
| App unit tests | 134, before spec 020's forward tests | `docs/progress.md`, spec 019 stage (f) |
| App browser runs, Chromium | 38 | `docs/progress.md`, spec 019 stage (f) |
| Report tools | 92 | `docs/progress.md`, spec 021 |

## 6. What broke

Each item names its entry in `docs/progress.md` or its spec.

- **G3 is not met for the transformer.** It never reached 10,000 steps/s. It ran at 4,817 to 6,506 in the three runs of section 5. D128 lowers the goal; the new figure is still open (C13).
- **GPU memory.** On flow A the transformer's allocator reserved 6,484 MiB on a 6,144 MiB card. The run was 24% slower (spec 014). A limit of 5,000 MiB fixed it (spec 015). On flow B the transformer ran out of memory in update 3. Freeing the acting cache during the update fixed it (spec 018, D155).
- **CUDA faults.** "Misaligned address" and "unspecified launch failure" stopped transformer runs (spec 016). The fault stopped the released run twice more. The run script went on from the last checkpoint and lost up to 100 updates each time (spec 012, stage h).
- **Another program on the GPU.** A video render of another project took 3 to 5 GB of the card in bursts. The speed of the seven runs of spec 017 is not used for that reason.
- **Evaluation defect.** The evaluation seeded its sampling anew in every seating and chunk. Its intervals were too narrow for weak policies. A review pass found it; it was fixed before the commit (spec 015).
- **The comparison rule changed.** A lone seat among three of another network scores about 0.055 less, whichever network it is. The user changed the rule to h (D158). The rule was changed after the result was seen; spec 016's Results say so.
- **G4 was not met at first.** At 3,000 updates transformer 12 showed no difference from the rule bot: h +0.004 (−0.002 to +0.010). Transformer 13 was ahead by h (+0.010) but behind by a (−0.009). Both met G4 in both readings at 6,000 updates (spec 012).
- **The release export failed twice.** The first failed on 1e-4: f32 rounding alone exceeds it on a trained network. The second failed on D186's relative 1e-3, with one entry at 1.18e-3. The user set the release limits (D186, D187).
- **CI failures.** The first `engine` run failed on a newer clippy lint; the compiler is now pinned in the workflow (D115). An app test ran 5.2 s on the runner, over the 5 s limit. A WebKit reload test failed once on a race. It was fixed on 2026-12-05 and passed 40 of 40 runs.
- **Toolchain incident.** The review agent of spec 003 ran `rustup`. Through the repo's toolchain file it installed a 588 MB MSVC toolchain. The toolchain was removed and the file disabled (ai-log row 5d; `docs/progress.md`, spec 002 entry).
- **Usage limits** stopped sessions several times from 11 Nov, most on 24 and 25 Nov. The work moved to Opus 5.5 (D152).
- **Process slips.** The repo went public on 24 Nov, one day after the R5 date (D145). Two specs had code before tests, against D73 (specs 010, 011). The first Results of spec 017 said its checkpoints do not depend on the GPU load. That was wrong and was withdrawn: GPU runs do not repeat bit for bit.

## 7. Next sprint

Fixed points: sprint review Mon 21 Dec; report, code and demo Mon 11 Jan (`plan.md`, section 7). Work goes on in D82 order. No spec after 022 is drafted yet.

- Spec 022: the network as the level "Agent" in the app; G14 measured on the phone (D188).
- D82 step 6, explanations: the signals, templates, attributions and counterfactuals; goals G8 to G13.
- Step 7, Learn: coached play, review, lessons and rule cards (G15, G17).
- Step 8, adviser entry (G16).
- Step 9, evaluation: the search benchmark (G6), the MLP control (G7), the faithfulness checks, the phone numbers.
- Step 10: the report and the demo script (D83).
- Open with the user: the new figure of G3 (C13); which entropy mean the controller steers on (C16).

## 8. AI-log excerpt

From `docs/planning/ai-log.md`: 43 rows. 32 of them are sub-rows, and 25 sub-rows name a review pass (`report/generated/counts.tex`). Rows are shortened; the full text is in the file.

| Row | Date | Model | What the AI did | What the user did |
|---|---|---|---|---|
| 1 | 2026-11-06 | `claude-fable-5-1` | Read the course material; four research subagents; planning files; first batch of decisions | Wrote the brief and the planning rules; decides every item |
| 5 | 2026-11-10 | `claude-fable-5-2` | Screen spec; Figma wireframe through the Figma connector; pitch text; build plan; drafts of specs 001 to 004 | Answered Batches 9 and 10; said work can begin (D103); approved specs 001 to 005 and 007 |
| 8a | 2026-11-24 | `claude-fable-5-2` | Review pass over spec 014: two defects in the text, twelve lesser points | — |
| 10 | 2026-11-25 | `claude-opus-5-5` | Continued after a usage-limit stop on a new model; switched the side sessions | Switched the work to Opus 5.5 (D152) |
| 11j | 2026-12-02 to 03 | `claude-opus-5-5` | Ran the transformers on to 6,000 updates through two CUDA faults; an Opus review pass | "All recommended" (D184); "pause it now" |
| 11l | 2026-12-04 to 05 | `claude-opus-5-5` | Built spec 020; two release exports stopped at the limits; exported `tarok-c1` | Answered Batches 30 and 31 (D186, D187) |

Models by tag (`tools/report_data.py`, 2026-12-05). Dates come from the AI log; commit counts are up to `32e31c1`:

| Model tag | First use | Last use | Commits |
|---|---|---|---|
| `claude-fable-5-1` | 2026-11-06 | 2026-11-10 | 10 |
| `claude-fable-5-2` | 2026-11-10 | 2026-11-25 | 79 |
| `claude-opus-5-5` | 2026-11-25 | 2026-12-05 | 84 |

No commit says `Produced-by: user`. At least 19 of 188 decisions went against Claude's recommendation. 16 rows say "Claude had recommended" (`report/generated/counts.tex`). D125, D126 and D128 also went against it (`open-questions.md`, Batch 11; ai-log row 6).

## 9. The talk: one live thing

D84 asks for one live thing. Proposed, not decided (see section 10): a deal on the phone at the Pages address. If spec 022 is done and passes the phone test in time, the deal is against the network ("Agent"). Otherwise it is against the rule bot.

## 10. Open before 13 Dec

Each item goes to the user. Recommendation in bold.

1. **Live thing in the talk.** (a) **A deal against "Agent" on the phone, the rule bot as fallback**; (b) a deal against the rule bot only; (c) the arena on the laptop, `tarok-c1` against `rule-v0`.
2. **Length.** (a) **Keep the full document as it is**; (b) cut it to the summary, the goals table and what broke, about two pages.
3. **Language of the talk notes.** (a) **English, as the rest of the repo**; (b) Slovenian; (c) no talk notes in this file.
4. **When the numbers are frozen.** (a) **Refresh on 12 Dec, after spec 022, then freeze**; (b) freeze at this draft (5 Dec).

To refresh the counts before the freeze, in cmd from the repo root:

```bat
python tools\report_data.py
```
