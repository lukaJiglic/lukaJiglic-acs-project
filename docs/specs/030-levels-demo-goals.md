# 030 — Levels screen, demo, goals measured

Status: **approved** (2026-12-22, D362; drafted 2026-12-21). Criteria 1 to 6 built on 2026-12-22, criterion 7 measured but for the phone, criterion 10 drafted. Open: 7 on the phone, 8 and 9 (the user's tests and deals), and the final numbers.

Tool and model: Claude Code, side session, claude-sonnet-5-6.

## Goal

The last parts of T0 that no spec owns: the levels screen (SC-08), a demo that repeats, and a measured status for every goal. The report is filled along the way (D85).

## Why

- D253 puts SC-08 into spec 030. D80 lists Levels as a T0 screen. Home still shows "Stopnje · kmalu".
- D83: the demo runs on a seeded deal, with the script in `docs/demo.md`. The app reads a seed only in its test builds today.
- D196: 030 covers G14, G18 and the report.

## What exists (checked, 2026-12-21)

- The setup sheet of "Igra" lists Naključni, Pravila and Agent with the steps Težko, Srednje, Lažje, each with a strength line from `models/tarok-c5/strength.json`.
- `stores/game.ts` reads a known seed in test builds only (`VITE_TEST_SEEDS=1`).
- `src/bots/src/bin/user_games.rs` (spec 033, E5) reads the app's export of kept records.
- The report has its skeleton (spec 021). Every section is TODO.

## Readings (Claude's, to be confirmed)

1. The "released checkpoints" of SC-08 are the three steps of the one shipped network. More networks in the app would break the 15 MB of G14: the weights of `tarok-c5` are 7.5 MB.
2. A seed comes in with the address: `#/igra?seme=1234`. It starts a new session with that seed. Without it, nothing changes.
3. The user measures what needs the phone and people.

## Acceptance criteria

### The levels screen

1. `#/stopnje` lists Naključni, Pravila, Lažje, Srednje, Težko, each with one sentence; the network's steps with their measured line (points per deal against Pravila, interval, deals, model, date) from `strength.json`; no number typed by hand.
2. "Izberi" on a level makes it the default of the next setup sheet. A running session is not changed.
3. Home and the setup sheet link to it. The look follows spec 035; look tests from these criteria.

### The demo

4. `#/igra?seme=N` starts a session with seed N. The router (`lib/router.ts`) learns this one parameter; today it matches the whole hash. A test: two starts with one seed give the same hands and, at the same level, the same bids. A bad value is ignored.
5. `docs/demo.md`: the script of D83 (10 minutes) with the address and seed of each part, what to tap and what to say. Phone in hand, the laptop as fallback (D83), with the preparation steps of D296 (stored for offline use the evening before). The seed is picked by Claude from deals where the parts show something; the user rehearses it once.

### The goals

6. `docs/goals.md`: G1 to G19, each with met, not met or not measured, the number, and where it was measured. A check fails if the file misses a goal.
7. G14 on the Pages build: size of the app and weights; first load with a throttled 4G profile; move time under CPU throttling ×4. The user repeats load and move time on the phone.
8. G15 and G16: the user runs the manual tests (`docs/manual-tests/`).
9. G18: the user collects at least 30 deals from at least 2 people, if they choose to. The export goes through `user_games`. If there are none, the report says so.

### The report

10. Every section of `report/` is filled. Numbers come from result files. `python tools\check_report.py --final` passes after the demo tag exists. The user types name and e-mail and reads the whole report.
11. All suites, the repo checks, a separate review pass, CI green.

## Out of scope

- Mixed tables and playing styles (T2).
- English texts.
- Any change to a network.

## Order

Levels and the seed first (before the freeze on 5 Jan), then the demo script, then the goals table. The report's stable sections are drafted before 5 Jan; results after the final agent is in (8 to 10 Jan, D268).

## Results (2026-12-22, parallel session, claude-sonnet-5-6)

| Criterion | Result |
|---|---|
| 1 to 4 | Met. `views/LevelsView.vue`, `lib/router.ts`; `tests/unit/levels.test.ts`, `seed.test.ts`, `tests/e2e/levels.spec.ts`; screenshot in `docs/design/app-030/`. |
| 5 | Written: `docs/demo.md`, seeds 92 (play) and 18 (coached), checked with `tarok-c6` in `tests/e2e/why.spec.ts` (2026-12-22; 98 and 48 fitted `tarok-c5`). Pick them again for the final agent. The user rehearses. |
| 6 | Met. `docs/goals.md`, checked by `tools/tests/test_goals.py`. |
| 7 | Partly (2026-12-28, claude-opus-5-6). Size: precache 9.26 MB. First load of the published app (`tarok-c6`) through `src/app/scripts/measure-load.mjs`, five loads with an empty cache, medians (range): fast 4G, home 1.5 s (1.5 to 1.8), playable 1.6 s (1.5 to 1.8), agent 8.6 s (8.4 to 9.4), offline 10.7 s (10.5 to 11.0); slow 4G, 4.3 s (3.9 to 7.2), 4.3 s (3.9 to 7.6), 49.1 s (46.6 to 63.8), 56.2 s (51.9 to 87.1). 7.58 MB come down. Move time on a quiet PC (2026-12-28, 18:12, load 7 to 9%): `tests/e2e/net.spec.ts` in Chromium, 60 moves, median 7 to 8 ms, p95 30 to 45 ms; with the page slowed four times, p95 times 4 is 140 to 212 ms, limit 500 ms. `scripts/time-play.mjs 60`, 529 cards with a choice: median 13 ms, p95 42 ms, most 72 ms. Open: the phone (`docs/manual-tests/phone-checks.md`, part C), and all of it again for the final agent. |
| 8, 9 | Open: the user's tests and deals. For 9 the instructions (`docs/manual-tests/people.md`) and `tools/human_games.py` are ready since 2026-12-29: `user_games` gives the cost of single moves, but not the points of a person per deal. |
| 10 | Drafted: introduction, goals, stack, method, results, limitations, AI-use. The abstract is drafted too, and since 2026-12-31 a paragraph on how the agent learned, the next steps and four references. Open: the final numbers, the name and e-mail, the demo tag. |
| 11 | Suites and CI: in `docs/progress.md`. |
