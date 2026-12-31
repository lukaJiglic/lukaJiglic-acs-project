# Build plan — shortest path to the first training run

Status: **draft 2, 2026-11-10, updated the same day.** Batch 10 answered (D107–D113). Specs 001 and 002 are done; 003 is committed and waits for the GPU-free benchmark run; the layout is L2 (D116). Specs 004, 005 and 007 are drafts waiting for approval. Priority set by the user (D106): get model training running as soon as possible.

This file orders the work. The decisions behind it are in `docs/planning/decisions.md`; the design is in `docs/planning/plan.md`. Each row below becomes a spec in `docs/specs/` that the user approves before an agent executes it (D70, D73).

## 1. What "first training run" means (D107)

The user chose to train **everything from the start**. No phase-by-phase curriculum for the first run.

- Self-play on the Default preset (D43). Four seats, all the same network; 20% of games with past checkpoints once checkpoints exist (D14).
- The network makes **every decision**: bids, king call, talon packet, discards, announcements, kontra, cards.
- Contracts: klop, tri, dve, ena, solo tri, solo dve, solo ena, berač, solo brez, valat. Odprti berač and barvni valat stay pinned off (D44).
- Reward: the deal score per seat, divided by a constant, at the end of the deal only (research/05 C4).
- Monitors from the first step, because training all phases at once is where the documented failures sit (research/05 e1, e1b, e2): declare rate and pass rate per contract, klop rate, announcement and kontra rates, policy entropy per phase, partner-prediction accuracy, illegal-move count (must be zero).
- Done when: a run of at least 10^7 steps completes, checkpoints are saved, the monitors are logged, and the checkpoint is measured against the random bot and the rule bot on seeded duplicate deals.

Consequence: the engine needs the whole Default-preset rule set before this run. That makes the path longer than the stage-1 path of draft 1. Section 3 adds a short pipeline test on partial rules so the training code is proven early.

## 2. Critical path

```
001 repo skeleton
 ├─ 002 engine core ─ 005 deal flow A ─ 006 bindings ─────────┬─ 008 pipeline smoke run ─┐
 │                         └─ 009 flow B ─ 010 flow C ─ 011 bots ───────────────────────┤
 ├─ 004 encoding contract (document) ─────┬───────────────────┤                          ├─ 012 first full training run
 └─ 003 environment and benchmark ─ 007 model and learner ────┘──────────────────────────┘
```

Two tracks run side by side in separate sessions (D109): Rust (002, 005, 006, 009, 010, 011) and Python (003, 007). They touch different folders. 004 is the contract between them.

| # | Spec | Track | Needs | Output | Done when |
|---|------|-------|-------|--------|-----------|
| 001 | Repo skeleton | — | — | README with goals, `CLAUDE.md`, progress and architecture files, licences, layout, first CI job | **approved**; see the spec |
| 002 | Engine core | Rust | 001 | Crate `tarok-engine`: cards, card sets, card points, seeded deal, trick winner, legal cards for normal contracts, card-play state machine | **approved**; see the spec |
| 003 | Training environment and benchmark | Python | 001 | Pinned venv with the CUDA wheel; GPU check; PyO3 probe on this toolchain; throughput numbers for the transformer in both sequence layouts (D110) and for the MLP | **approved**; see the spec |
| 004 | Encoding contract | doc | — | `docs/encoding.md`: card indices, token vocabulary and action vector for **all** phases, state-token features with the exact inference bits (D30), critic features, reward scale, how radelci enter | the user approves the document |
| 005 | Deal flow A | Rust | 002 | Bidding with priority, king call (incl. king in the talon, S12 a), talon packets and discards (S14 a), scoring of tri to solo ena with silent bonuses, mondfang, rounding (S25 a) | scenario tests per rule; property tests on 10,000 random deals; hand-written example deals score correctly |
| 006 | Python bindings, vectorised environment | Rust + Python | 004, 005 | PyO3 module: N games at once; observations, masks, critic features, rewards as NumPy arrays; actions for rules not built yet are masked off; the JSON game record, first version (moved here from 005, since it follows the encoding) | parity with the Rust API; seat-relative encoding tests; episode-boundary tests; environment-only steps/s measured |
| 007 | Model and PPO learner | Python | 003, 004 | Transformer (D18) in layout L2 (D116), MLP control, PPO with the full-information critic, all heads, checkpoints, TensorBoard logs; built against a mock environment | unit tests: masking, GAE at episode ends, loss shapes, checkpoint round trip; a short mock run moves the loss |
| 008 | Pipeline smoke run | both | 006, 007 | A short run (about 10^6 steps) on flow A only: six contracts, forehand plays tri if all pass. **A test of the pipeline, not the first training run.** | the run finishes; no illegal moves; the agent beats the random bot; end-to-end steps/s measured against G3 |
| 009 | Deal flow B | Rust | 005 | Announcements (trula, kralji, kralj ultimo, pagat ultimo, valat) and kontra, four levels (S18 a), their scoring | scenario tests per announcement and kontra level; property tests |
| 010 | Deal flow C | Rust | 009 | Klop (talon cards on the first six tricks, must overtake, pagat last, S28 b), berač, solo brez, valat, radelci (S32 a, S33 a) | scenario tests per contract; property tests; Default preset complete |
| 011 | Bots and arena | Rust | 010 | Random bot; rule bot v0 (heuristics listed in the spec for the user to correct); seeded duplicate tournaments (8 seatings, D25); per-deal score spread | rule bot beats random with the 95% interval above zero on 1,000 deals; spread in `docs/progress.md` |
| 012 | First full training run | both | 006–011 | Run config in `src/train/configs/`; a 10^7-step run with every phase learned; evaluation; monitors | as in section 1; results and failures in `docs/progress.md`; then longer runs |

## 3. The pipeline smoke run (Claude's addition, open to veto)

With everything trained from the start, the first real run waits for the whole rule set. Spec 008 runs the training code on the rules that exist after flow A, for about an hour. It is not counted as a result. It answers early: does the Rust to Python loop work, are seats and rewards wired correctly (research/05 e10), how many steps per second does the whole loop reach. The encoding reserves every later action from the start, so nothing built for 008 is thrown away.

## 4. Deferred until training is running

- Non-default values of the T0 toggles; odprti berač and barvni valat; session handling in the app.
- The full G1 test count beyond what the specs above bring.
- Hand-written Rust forward pass and its golden test (D54, D111), WASM build, parity tests (G2).
- Search benchmark, Deep Monte Carlo control run, rule vector.
- The app shell, cards, PWA, Pages.
- The report skeleton (D85): a small spec right after 001.

## 5. What was found on the training PC (read-only checks, 2026-11-10)

| Item | Found | Consequence |
|------|-------|-------------|
| GPU | GTX 1660 SUPER, driver 610.88, 6144 MiB, 2836 MiB in use by the desktop | CUDA 13 wheels are usable (research/06 f). About 3.3 GB is free while the desktop is in use; close other GPU apps for long runs. |
| PyTorch | 2.12.0+cpu in the global Python 3.12.10; `cuda.is_available()` is False | Spec 003 makes a project venv with a pinned CUDA wheel. The global install is left alone. |
| Rust | cargo 1.94.1, toolchain `x86_64-pc-windows-gnu` only | PyO3 and maturin are usually run with the MSVC toolchain on Windows (research/06 f, from memory). Spec 003 tests the GNU toolchain first. If it fails: install the MSVC build tools, or use file hand-off. The user decides then. |
| Missing tools | maturin, wasm-pack, the `wasm32-unknown-unknown` target | maturin comes with spec 003. The WASM tools come with the WASM spec. |

## 6. Risk: transformer cost against the speed gate

All numbers here are **inferred by arithmetic**, not measured. Spec 003 measures both layouts; the choice follows the measurement (D110).

- A 4-layer, 256-wide transformer with a 1024-wide feed-forward has about 3.1 M parameters, so about 6 MFLOP per token.
- A deal has about 60 decisions and a sequence that grows to about 70 tokens.
- **Layout L1:** every decision recomputes the whole sequence. Acting costs about 250 MFLOP per decision, a PPO update with 4 epochs about 3,000 MFLOP per step. On this GPU that is roughly 600 steps/s, far under G3's 10,000.
- **Layout L2:** play and bid tokens are computed once per seat and deal; each decision adds only its state token, which reads the tokens before it through a mask. Roughly 5,000 steps/s, more with fewer epochs or half precision.

The MLP control costs about 100 times less per step and is not at risk.

## 7. How each spec runs (D70–D79, short form)

1. Claude drafts the spec with acceptance criteria. The user approves the criteria.
2. An agent writes the tests from the criteria, then the code.
3. Before each commit: criteria met, tests pass locally, the user reads the diff, a separate agent review pass, CI green after push.
4. Commit with `Spec:`, `Produced-by:` and `Session:` trailers. Update `docs/progress.md` and the spec status.

Parallel sessions (D109) share one checkout. Each touches only its own spec's files and commits nothing; results go into a "Results" section of its own spec file. The main session collects the results into `docs/progress.md` and commits after the user has read the diff. Each track has its own CI workflow file (`ci.yml` for the repo checks, `engine.yml`, `train.yml`) so the tracks never edit the same file.

## 8. After the first full run (order, not dates)

Long runs and monitors · Rust forward pass and golden test · WASM build and parity · app shell with Play against the rule bot · explanations · Learn · Adviser · evaluation · report (D82).

## 9. Order from 2026-12-07 (D207, D216)

1. Spec 032: the agent's choices before the first card (choice rule, temperature steps in card play, failed-claim penalty, fine-tune; D204 to D212, D217 to D224). Part 1b, the temperature steps, is built. Parts 2 and 3 are built; the fine-tune ran and is evaluated. Released as `tarok-c2` in `models/` only (D226, D227).
2. Spec 033: the evaluation suite, six parts (D215).
3. Trials, each run asked first (D208): two bigger transformers, 6 × 256 and 6 × 384 with feed-forward 1,536 (D213); search in play for the early decisions, suit symmetry, `rule-v0` in the opponent pool, learning-rate decay, longer training (D214). Spec 034 built the three training improvements (D229); the 6 × 256 run (D230) uses them. Spec 033 is built during that run (D232).
4. Specs 025 to 030 as numbered in D196.
5. Spec 035, the app's new look (template C3-B, D239 to D241), was put ahead of these on 2026-12-10 and goes live when CI passes (D241).
6. Order from 2026-12-10 (Batch 46, D242 to D254): the check run of D249 on the GPU; spec 033 with eight parts and the playout bot (D244, D251); specs 025 to 030 with SC-08 in 030 (D253); spec 036, the rule toggles and SC-07, with a fine-tune (D248); spec 037 after 036, odprti berač and barvni valat (D247); the report. After 033 the order is 036, 025, 026, 037, 027 to 030 (D261). 6 × 384 only if the check run clears the size (D250). Team play and per-contract networks are decided from spec 033's numbers (D245, D246). Items 2 and 3 above are replaced by this item. T0 is checked at the sprint review on 21 Dec (D243). After the course: search in play (D252), a realistic beginner (D254).
7. From 2026-12-11 (Batch 49 and 50, D266 to D273): team play first, beside the rest of spec 033. Spec 038: part 1 measures what the team-play errors cost (CPU); part 2 builds potential-based shaping; part 3 is a 1,000-update fine-tune of `tarok-c2`, asked for first (D208). The final agent (D267) is its own batch after that run; it is frozen on 5 Jan (D268).
8. From 2026-12-12 (Batches 53 to 56, D283 to D286): specs 025, 036 and 037 approved. Order: 036 parts 1 to 3, then 037 part 1, then 025 and 026, then the app parts of 036 and 037, then 027 to 030 (D286, amends D261). Each check run is asked first (D208).
9. From 2026-12-13 (Batch 59, D292 to D294): spec 038's control run showed no gain from the shaping. Team play is paused, not closed. Specs 036 and 037 part 1 come first; spec 036's check run starts from `tarok-c3`. A team-play batch follows if time is left before 5 Jan (D268).
10. State on 2026-12-15: spec 025 and the app part of spec 037 are built ahead of spec 026. Two drafts wait for the user: spec 039, rare contracts (Batch 65), and spec 026, the coach and the grades (Batch 66). Proposed, not decided: 039's GPU trial and 026's app work at the same time, since they share no files; then the batch on the final agent (D267), early enough that a second run fits before the freeze on 5 Jan (D268).
11. State in the night of 2026-12-15: spec 026 is built. Spec 039's two runs (D309) taught berač and lost it again; a corrected loss is approved and built (D310, D311). Its replay test ran on 16 Dec and stopped before that loss was tried; Batch 69 asks what next. The final agent is one more fine-tune with its own plan and yes (D312). Specs 029 and 028 are approved. Order in the app: 029, 028, 027 (D317), beside the GPU work.
12. State on 2026-12-16, evening (spec 042 is approved since 2026-12-18, D333 to D337): specs 040 (the search in card play) and 041 (pagat ultimo by its player) are built. `tarok-c4` is in the app (D325). The test of spec 042 is done on 2026-12-19: one network stays. On 2026-12-20 it is in the app as `tarok-c5` (D341); for the search on draws that fit the bids no gain is shown (D342). Batch 75 is answered: 128 draws in the app (D343) and the final fine-tune (D344, D346). The run of spec 043 missed criterion 6; the network of its round 2 won the match against `tarok-c5` and is in the app as `tarok-c6` (D350). Three more rounds (D347, done 2026-12-21) lowered the weak enas by a third and missed it too. The network of round 2 won its match against `tarok-c5` on 2026-12-21 (D348). Order from here: spec 027 in the app (D317) and spec 044; spec 028 is built. The freeze stays 5 Jan (D268).
13. From 2026-12-28 (D373 to D379): the app's planned features, specs 050 to 053, in this order, built the same day. The ten T1 toggles (D375) and all of T2 (D376) come after the course. After 7 January only fixes, the final agent and the report (D377).
14. State on 2026-12-31: specs 050 to 054 are built. The agents' session improves the agent until 3 January, 20:00 (D396); the best one goes into the app on 4 or 5 January on the user's word (`docs/final-agent.md`), together with three older commits (D409). Then the numbers, the seeds, the report and the demo tag. The app is ready for an agent that also searches at the talon and the discards (spec 047).
