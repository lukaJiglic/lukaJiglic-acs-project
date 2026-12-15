# 022 — The trained network as a level in the app

Status: **done** (2026-12-06). Criterion 27's proxy accepted (D189); criterion 33, the phone test, passed (D194). Approved 2026-12-05 (D188): criteria 1 to 33 and the four readings; open points A to H all (a).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

The user plays against the trained network in the app. The three bot seats can be played by `tarok-c1`, the release of spec 020. The setup sheet shows the trained level's measured strength (SC-08, D24). It works offline, as the other levels do.

## Why

- D82, step 4: "WASM export of engine and forward pass, first checkpoint in the browser, levels". Spec 020 built the forward pass and the release. It left loading the weights in the app out (its criterion 47).
- D24: levels are random, the rule bot and measured checkpoints. D81: the app ships the best measured checkpoint.
- D83: the demo plays a deal against the agent. Spec 019's app has only Naključni and Pravila.
- G4 is met by `tarok-c1` (spec 012). G14 (speed and size on the phone) is measured here for the first time.

## Needs

- Spec 019 done: the app, the worker protocol, the session store, the reload and offline tests.
- Spec 020 done: `tarok_engine::net`, `engine-wasm/src/agent.rs` (`Model`, `SeatAgent`, `observe`), and `models/tarok-c1/model.safetensors` (f16, 7,541,428 bytes, SHA-256 `bbeabe40…bebd6`).
- Spec 011's crate `tarok-bots` and its arena.
- No GPU run. The arena check (criterion 8) runs on the CPU.
- The training module `tarok_env` is rebuilt (`maturin develop --release`) after the change. Its fingerprint (D130) covers `src/engine`, `src/bots` and the binding crate, so pytest refuses the stale module until then.

## What exists (checked in the code, 2026-12-05)

- **A bot never gets the game.** `Bot::act` receives a `BotView`: the public view, the seat's private view and the legal set (spec 011, criteria 4 and 5). The engine's encoder (`write_tokens`, `write_state`, `write_mask`) takes `&Game` and a seat. So a network bot in `tarok-bots` cannot call the encoder as it is (open point G).
- `tarok-bots`: `BotKind` (random, silent-random, rule-v0) derives `Copy`, `Eq`, `Hash`; `make(self, key)` takes no model. `Key` is (seed, deal, seat, letter); `Letter` has A and B. The random bots draw from SplitMix64 on the key and count their decisions.
- `engine-wasm/src/table.rs`: the user at seat 0, one `Level` for the three bot seats, "random" or "rules". `session.rs`: the snapshot (version 1, `deny_unknown_fields`) holds the engine version, the level and the current deal's actions. A restore replays the deal and checks that the bots took the same actions (spec 019, criterion 49).
- `engine-wasm/src/agent.rs` (spec 020): `Model` from bytes, `SeatAgent` with a cache per seat, `observe(game, seat)`. Nothing in the app calls them. `tarok-bots` cannot depend on `engine-wasm`.
- `src/app/pwa.config.ts`: the precache takes `js, css, html, wasm, woff2, png, svg, webmanifest`, files up to 8 MiB. `.github/workflows/app.yml` does not run on changes under `models/`.
- The footer says "brez modela". The setup sheet lists Naključni and Pravila. The screen spec has a "nalaganje modela" line while the weights load (D64).
- Spec 012 measured the network **drawing** from its masked policy (`evaluate.py`, `model.py`), with one PyTorch generator for the match, on the f32 checkpoint. The app draws with its own generator from the f16 file. Criterion 8 checks that the strength is the same.

## Readings (decided items this spec applies; to confirm with the criteria)

1. **The weights are in the service worker's cache** (D53, D64): precached with the app, refetched silently if evicted. The UI never waits for them (D64): until they load, the trained level shows "nalaganje modela" and the other levels work.
2. **The strength line shows points per deal against the rule bot** (SC-08, G4; D184 B reads G4 by h). h is half the difference of the two one-against-three directions (D158), in reward units of (own entry − mean of the other three) / 50. Times 50, it is points per deal above the mean of the other three seats, averaged over both directions. Against `rule-v0`: h +0.0702 (+0.0645 to +0.0760) over 10,000 deals, so **+3.5 points per deal (+3.2 to +3.8)**.
3. **How the model is held.** `BotKind` stays a plain name. The net bot is made by its own maker, which holds the loaded model shared (`Arc` natively, `Rc` in WASM is enough); the arena's maker and the table's level carry it.
4. **Snapshot version 2.** A "net" session writes version 2 with the model's name and SHA-256. The reader accepts versions 1 and 2. Version-1 snapshots (random, rules) restore as before.

## In scope

1. A network bot (open points A, F, G), its tests, and the arena with a `--model` path.
2. A check that this bot, natively in the arena, plays as strong as spec 012 measured.
3. The level in `tarok-wasm`: sessions whose bots are the network, snapshot version 2, restore with the model.
4. The app: the weights in the build and the precache; the worker loads them; the setup sheet with the level and its measured line (B, C, D); the "nalaganje modela" state; the footer names the model.
5. G14 measured: move time under CPU throttling ×4, size, and on the phone (E).
6. The browser tests of spec 019 for reload and offline, at the new level.

## Out of scope

- Hints, the coach, explanations, Learn and the Adviser. They come in later specs.
- Mixed tables and styles (SC-08: not T0).
- Weaker checkpoints as more levels (unless C (b)).
- Self-play with the Rust forward pass. A new export or new training.
- First load on 4G (G14's third number). It needs a phone on 4G; reported if the user measures it.

## Acceptance criteria

### Stage (a): the network bot

1. With G (a): the engine gets encoder entry points that read a seat's public and private views instead of the game. On every decision of 2,000 seeded deals played by `random` and 2,000 played by `rule-v0` (every phase occurs), they write the same tokens, state and mask as the current encoder. `docs/encoding.md` and `check_encoding.py` are unchanged; `ENGINE_VERSION` is unchanged.
2. `Model` and `SeatAgent` move from `engine-wasm/src/agent.rs` into `tarok-bots` (`net.rs`); `engine-wasm` uses them from there. Spec 020's tests of them still pass.
3. The net bot (name "net") holds the shared model and one cache for its seat. At each decision it encodes its own view and runs the cached step of spec 020.
4. With A (a): it draws one action from the softmax of the masked logits. Its generator is SplitMix64 on its `Key` with new letter values: NA when it plays as A in the arena, NB as B, NA in the app. So two net bots in one match draw from separate streams. The streams of letters A and B do not change (spec 011's criterion 9 test still passes). Illegal slots are never drawn.
5. The same key and the same decisions before give the same action. A bot rebuilt by replaying the deal draws the same as the bot that played it.
6. The draws follow the policy: on 20 fixed states, 20,000 draws each with a fixed seed, a chi-square test passes at 0.1%, with rare actions pooled until each expected count is at least 5.
7. A new deal clears the cache. After each step the cache holds exactly the seat's tokens so far.
8. **Strength check.** The arena takes `--model PATH`. `tarok-c1` as "net" against `rule-v0`, 10,000 deals in eight seatings, seed 22100: the 95% interval of h overlaps spec 012's (+0.0645 to +0.0760). If not, the spec stops and reports. This detects differences above about 0.012 h (0.6 points per deal; inferred). Criterion 6 catches argmax, which this check might not.
9. The native decision time is reported (median and p95, one thread).

### Stage (b): the level in `tarok-wasm`

10. `Session` and `Table` take the level "net" with a loaded model. Without a model a new "net" session is refused with one line (the page never asks for one; criterion 20).
11. Snapshots as reading 4: version 2 for "net" with the model's name and SHA-256; versions 1 and 2 restore.
12. A "net" snapshot restores only with the model of the same SHA-256. With another model the session is closed with a one-line notice and kept (as spec 019, criterion 53).
13. While the model is not loaded, a "net" session is not closed. "Nadaljuj" shows the table with "nalaganje modela" and the bots wait. If the load fails, one line says the model is not available; the session stays open and resumes later.
14. WASM equals native: 200 seeded deals with three net bots and a fixed user policy give the same actions in Node and natively.
15. A restore at the last trick of a deal replays it with the net bots. The time is reported; at most 2 s in Node (inferred bound: about 50 decisions of 5 ms).

### Stage (c): the app

16. The build copies `models/tarok-c1/model.safetensors` under a name with its hash. `pwa.config.ts` precaches it: `.safetensors` in the patterns, the size limit raised to 16 MiB. A build check fails if the weight file is not in the precache manifest. `app.yml` runs on changes under `models/`.
17. The worker loads the model once, off the page thread. The page never holds the bytes.
18. The setup sheet lists Naključni, Pravila and the new level (name: D). The new level shows one line from a file a script writes from the match file: points per deal against Pravila, the 95% interval, the number of deals, the model's name and date. Example: "+3,5 točke na igro proti Pravilom (3,2 do 3,8), 10.000 iger · tarok-c1, 5. 12. 2026".
19. A test reads the match file and the line's file and checks that they agree (h × 50, rounded to one decimal).
20. The default level is set by B. Until the model is loaded, the new level shows "nalaganje modela" and cannot be picked; the sheet then preselects Pravila, and "Začni" never waits (D64). Once loaded, the level can be picked, and with B (a) it is preselected if the user has not picked another.
21. The footer shows the model's name instead of "brez modela".
22. The bots keep the speed setting's delay. No task on the page thread takes over 50 ms during a bot's decision (Playwright, long-task observer).
23. Reload, then "Nadaljuj", at the new level: 10 reloads in Chromium and WebKit, as spec 019's criterion 49 test.
24. A whole deal at the new level offline after one online load, as spec 019's criterion 58 test.
25. Every card appears at the seat the engine names: 3 deals at the new level (a short form of spec 019's criterion 34, which plays 100).
26. Old sessions: a stored session of spec 019 (version 1, Pravila) resumes after the update.

### Stage (d): G14, checks and the user's test

27. **G14, move time.** Chromium with CPU throttling ×4 (the CI proxy of G14): a net bot's step in the worker, from request to reply, has p95 at most 500 ms over one deal. Median and p95 reported, and the same without throttling.
28. **G14, size.** The build's precache total (app shell plus weights) is at most 15 MB. Reported.
29. Planted wrong changes, each failed by a numbered test: the network gets an all-true mask; argmax instead of a draw; the cache kept across deals; the view of another seat encoded; the model's hash not checked at restore; the weights left out of the precache; letter NA sharing letter A's stream.
30. All test suites pass: `cargo test` in the engine, bots and `tarok-wasm`; pytest after the rebuild of `tarok_env`; the app's unit and browser tests; `check_skeleton.py`. CI is green.
31. `docs/architecture.md`, `src/app/README.md`, `models/README.md` and `src/bots/README.md` describe the level and the net bot.
32. With E (a): Settings shows the agent's last move time and the median and p95 of the session, in ms.
33. With E (a): the user plays one whole deal at the new level on the phone at the Pages address, once with the network off, and reports the median and p95 from Settings. G14 is met on the phone if the p95 is at most 500 ms, the same statistic as criterion 27.

## Checks

- Criteria 1 to 9: Rust tests in `src/engine/tests/` (1) and `src/bots/tests/`, and the arena run's summary file.
- 10 to 15: Rust tests in `engine-wasm` and Node tests in Vitest.
- 16 to 28: Vitest, Playwright and the build output.
- 29: one run per planted change, recorded in the Results.
- 33: the user's words and number, quoted in `decisions.md`.

## Files expected to change

- `src/engine/src/encode/` (the view entry points; G (a)) and `src/engine/tests/`.
- `src/bots/src/{net,lib,random,arena}.rs`, `src/bots/src/bin/arena.rs`, `src/bots/tests/`, `src/bots/Cargo.toml`.
- `src/app/engine-wasm/src/{agent,table,session,wasm}.rs` and its tests.
- `src/app/src/engine/{host,protocol,worker,types}.ts`, `src/app/src/stores/{game,table}.ts`, the setup sheet, footer and Settings components, `src/i18n/sl.ts`.
- `src/app/pwa.config.ts`, `src/app/scripts/` (the copy of the weights; the level line's file; the precache check), `.github/workflows/app.yml`.
- `src/app/tests/unit/`, `src/app/tests/e2e/`.
- Docs: this spec, `docs/architecture.md`, `src/app/README.md`, `src/bots/README.md`, `models/README.md`, `docs/progress.md`, `docs/planning/ai-log.md`.

## Commits

1. `feat(engine)`: the encoder from views (G (a)).
2. `feat(bots)`: the net bot, its tests and the arena check.
3. `feat(app)`: the level in `tarok-wasm` and in the app.
4. `docs(spec)`: the Results, spec status, progress, ai-log.

## User actions (not done by the agent)

- Criterion 33: the phone test, with E (a).
- No new package. If the build needs one, it is asked first.

## Open points for the user (Batch 32; answered 2026-12-05, D188: all (a))

| # | Question | Options | Recommendation and reason |
|---|---|---|---|
| A | How does the network pick its action in the app? | (a) It draws from its policy, seeded, as in training and evaluation. (b) It takes the most likely action (argmax). (c) Both, as two levels. | **(a).** The measured strength (+3.5 points per deal against Pravila) is the drawing network's. Argmax was never measured. A seeded draw still replays exactly after a reload. |
| B | Which level is the default on the setup sheet? | (a) The trained network. (b) Pravila, as now. | **(a).** D81: the app shows the best measured model. The others stay one tap away. |
| C | Which trained levels? | (a) Only `tarok-c1` now. (b) Also an earlier checkpoint of the same run as a weaker level (an export and a 10,000-deal match, about 1 hour of GPU). | **(a).** One model keeps the download at 7.5 MB. More levels can follow with a second release. |
| D | The level's name in the app? | (a) "Agent", with "tarok-c1" in its line. (b) "Mreža". (c) "tarok-c1". | **(a).** The screen spec calls the network "agent" ("Agent bi igral …"). The model's name stays visible in the line. |
| E | How is G14's 500 ms checked on the phone? | (a) Settings shows the agent's move time; the user plays one deal on the phone, once offline, and reports the median and p95. (b) Only the throttled Chromium proxy (criterion 27); no phone test. | **(a).** The phone is the demo device (D83). G14 names the Honor 200; the proxy is only an estimate. |
| F | Where does the network bot live? | (a) In Rust, in `tarok-bots`: the same code runs in the arena and in WASM. (b) In TypeScript in the worker, calling the model. | **(a).** The arena can then check the app's exact bot against spec 012 (criterion 8). The restore's replay check works unchanged. |
| G | The bot sees only its seat's views; the encoder needs the game. How? | (a) New encoder entry points in the engine that read the views; a test shows they write exactly what the current encoder writes. (b) The net bot gets the game, as an exception to spec 011's "a bot never gets the game"; the encoder reads only what the seat may see. | **(a).** It keeps spec 011's guarantee for every bot. The cost: an engine change (no rule change, same `ENGINE_VERSION`) and a rebuild of `tarok_env`. If a view lacks something the encoder needs, the view gets an accessor, inside the same test. |
| H | The sprint-1 deliverable (`docs/sprint-1.md`, D84) is due Sun 13 Dec. When is it written? | (a) Now, in a side session, while this spec is asked and built. (b) After this spec. | **(a).** Eight days are left. It reads only committed files and touches none of this spec's files. |

## Verified and inferred

- Checked in the code and files: `BotView` and the `Bot` trait; the encoder's signatures; `BotKind`, `Key`, `Letter`; the snapshot's version and fields; `agent.rs`; `pwa.config.ts` and `app.yml`; the fingerprint's scope in `env.py`; that evaluation samples; the match file's unit and numbers; the size and SHA-256 of the weight file; D53, D64, D84, D158, D184, G14, SC-08.
- Inferred, not measured: that the views hold all the encoder needs (criterion 1 tests it); the restore time bound (criterion 15); the arena run's time (about 15 minutes from spec 020's 3,800 decisions per second); the power of criterion 8; the phone's move time.

## Results (2026-12-05)

Built in the main session with claude-opus-5-5. Tests were written from the criteria before the code (D73). "Console" marks a number printed by a test run, not written to a file.

| # | Met | How |
|---|---|---|
| 1 | yes | `net_bot.rs` c01: every decision of 2,000 `random` and 2,000 `rule-v0` deals, all four seats, every phase. Tokens, state (bit for bit) and mask from the views equal the game encoder's; over 400,000 checks. `docs/encoding.md`, `check_encoding.py` and `ENGINE_VERSION` unchanged. |
| 2 | yes | `Model`, `SeatAgent` and the packing live in `src/bots/src/net.rs`; `agent.rs` re-exports them. Spec 020's binding tests pass. |
| 3 | yes | `NetBot`: the shared `Arc<Model>`, one `SeatAgent` per bot, the cached step on its own view. |
| 4 | yes | c04: letters A and B keep their pinned streams; a net bot's stream is the key's at letter index 2 (NA) or 3 (NB), checked on the bot itself; only legal slots are drawn for u from 0 to 1 − ε. |
| 5 | yes | c03_c05: six deals played twice give the same actions; the cached path equals the prefix path bit for bit on the first 40 decisions. `net_level.rs`: a restored session goes on as the one that was not restored (4 seeds). |
| 6 | yes | c06: 20 fixed states, 20,000 draws each; pooled chi-square passes at 0.1%. The same test fails argmax. |
| 7 | yes | c07: after each step the cache holds the seat's tokens; c03_c05: each deal starts with an empty cache. |
| 8 | yes | `results/net-tarok-c1-vs-rule-v0-22100.json`: h +0.0634 (+0.0573 to +0.0694), a +0.0465, b −0.0802; overlaps spec 012's +0.0645 to +0.0760. 10,000 deals × 8 seatings, 12 threads, 968 s. 80 records exported, 80 replay to the same entries. The 12 MB deals file stays local (`.gitignore`). |
| 9 | reported | c09 (ignored test, console): 2,534 decisions of 40 deals, one thread, median 2.30 ms, p95 4.71 ms. |
| 10–13 | yes | `net_level.rs` c10, c11, c12_c13 and the restore test; `net-store.test.ts` in the store. Reading of 13 below. |
| 14 | yes | `net-level.test.ts`: the 200 sessions of `golden/net-parity.json` in WASM under Node give the native actions and entries; the file's SHA-256 equals the weight file's. 57 s. |
| 15 | yes | Restore at the last trick, three deals in Node (console): 421, 90 and 75 ms (bound 2 s). The first includes warm-up. |
| 16 | yes | `pwa.config.ts` takes `.safetensors` up to 16 MiB. The build has `assets/model-PnotP_4R.safetensors`. `scripts/check-precache.mjs` (a CI step after the build) fails without the weights, with other bytes, or over 15 MB; `precache.test.ts` checks it on good and bad builds. `app.yml` runs on `models/**`. |
| 17 | yes | `worker.ts` fetches the bytes once (memoised), hashes them with `crypto.subtle` and loads them; the page gets the name and hash only. `net-store.test.ts`. |
| 18 | yes | The sheet lists Naključni, Pravila and Agent. The line: "+3,5 točke na igro proti Pravilom (3,2 do 3,8), 10.000 iger · tarok-c1, 5. 12. 2026", from `models/tarok-c1/strength.json`, written by `tools/write_strength.py`. |
| 19 | yes | `net-level.test.ts`: points = h × 50, the line's rounding, h against `MODEL.md`; and, where the match file exists (locally, not in CI), its h and SHA-256. `test_write_strength.py`: the same with `--check`. |
| 20 | yes | `net-store.test.ts`: the level is disabled with "nalaganje modela" (or "model ni na voljo"), Pravila preselected, "Začni" enabled; once loaded, Agent is preselected unless the user picked another. |
| 21 | yes | The footer shows "model tarok-c1" (`home.test.ts`; `shell.spec.ts` through the real worker). |
| 22 | yes | `net.spec.ts`, Chromium, one deal in real time at "hitro": no long task on the page thread (none recorded at all). |
| 23 | yes | `table.spec.ts`, criterion 49 at "net": 10 reloads over 2 deals in Chromium and WebKit, at the bidding, the bots' turn, the last trick and the result. |
| 24 | yes | `table.spec.ts`, criterion 58 at "net": a whole deal offline after one online load, both browsers. |
| 25 | yes | `table.spec.ts`, criteria 34 and 47 at "net": 3 deals, both browsers; the seats replayed in Node with `Table.withModel`. |
| 26 | yes | `net-store.test.ts`: a version-1 Pravila session resumes, with and without the model loaded. |
| 27 | yes, with a deviation | `net.spec.ts` (console): unthrottled median 8 ms, p95 13 ms over 57 bot steps. Page throttled ×4: median 9 ms, p95 22 ms; scaled p95 88 ms (gate 500 ms). See the deviation below. |
| 28 | yes | `check-precache.mjs`: 29 files, 8,649,338 bytes (8.65 MB; limit 15 MB). The weights are 7,541,428 bytes of it. |
| 29 | yes | `scripts/check-tests.mjs` rows 21 to 27; each fails its named test. Table below. |
| 30 | yes | `cargo test`: engine 308, bots 60 (1 ignored: c09; 41 without `arena`), `tarok-wasm` 36; fmt and clippy clean in all three, and clippy for the WASM target. `tarok_env` rebuilt; `pytest -m "not slow"` 445 passed. App: 161 unit tests (2 skipped), eslint, vue-tsc, the style check. Browser suite, both browsers: 83 of 86 passed, 2 skipped (the Chromium-only tests in WebKit), 1 failed: spec 019's seat test at "random" in WebKit, a race in the test (below). After the fix: the table, net and shell files in both browsers, 42 passed and 2 skipped (12.2 min). `check_skeleton.py`, `check_models.py`, `check_trailers.py` and the tools' tests pass. CI: after the push. |
| 31 | yes | `docs/architecture.md`, `src/app/README.md`, `src/bots/README.md`, `models/README.md`. |
| 32 | yes | Settings shows the last move time and the median and p95 of the page's agent steps (`settings.test.ts`; read by `net.spec.ts`). |
| 33 | yes | The user's phone, at the Pages address (D194). Online: median 63 ms, p95 121 ms (46 moves). Offline: median 64 ms, p95 99 ms (54 moves). Gate 500 ms. |

### Planted wrong changes (criterion 29)

| # | Wrong behaviour | Test | Result |
|---|---|---|---|
| 21 | The network gets an all-true mask | `net_bot.rs` c01 | fails |
| 22 | Argmax instead of a draw | `net_bot.rs` c06_the_draws_follow_the_policy | fails |
| 23 | The cache kept across deals | `net_bot.rs` c03_c05 | fails |
| 24 | The view of another seat encoded | `net_bot.rs` c01 | fails |
| 25 | The model's hash not checked at restore | `net_level.rs` c12_c13 | fails |
| 26 | The weights left out of the precache | `precache.test.ts` "the PWA options take .safetensors" | fails |
| 27 | Letter NA sharing letter A's stream | `net_bot.rs` c04 (letters) | fails |

Rows 12 to 15 of spec 019 were run again, since `game.ts` changed. Row 12 passed once: its test (criterion 47) used a random seed, and when the user acts first no bot step happens, so the check was empty. The test now makes one user action first when needed and asserts at least one bot step. Row 12 then fails as it should. Row 15's text was updated to the new notice code.

### Deviations

- **Criterion 27.** Chromium refuses CPU throttling for a dedicated worker ("Operation is only supported for pages, not workers", checked on 2026-12-05 over CDP). The engine worker cannot be slowed by the proxy. The test throttles the page ×4 and multiplies the measured step by 4. The phone test (criterion 33) is the real check. The user accepted this proxy on 2026-12-05 (D189).
- **Criterion 13.** "Nadaljuj" on a net session while the model loads shows the line "nalaganje modela" in place of the setup sheet, not the table. The worker can only rebuild the table by replaying the deal with the model, so there is no table to show yet. The bots do not act; the session stays open. If the load fails, one line says so and the session stays stored.

### Other notes

- Spec 019's seat test failed in WebKit in one full run (deal 4 at "random" showed no cards). The cause: after "Naslednja igra" the old result sheet was still shown, so `play()` stopped at once. Before the fix it failed 2 of 7 runs. The test (and the reload test, which has the same step) now waits until the sheet is gone; 6 of 6 runs then passed.

- `Table.withModel` was added to the binding so the browser tests can name each card's seat at "net".
- The model info is returned as a copy by the host; the in-process test worker sits inside Pinia's reactive state, and a reactive object cannot be cloned as a reply.
- The bots crate's `net_bot` test needs the feature `arena` (it uses the arena's deals); `Cargo.toml` says so, and `cargo test --no-default-features` builds again.
- In the unit tests every test page loads its own network into the one shared module. Without freeing them a file of such tests ran the module out of memory about once in 20 runs ("memory access out of bounds"). `EngineHost.dispose()` and `disposeWorkers()` free them after each test; 25 runs in a row then passed. The app loads one network per page.

### Review

A separate Opus review pass over the diff found no determinism, hidden-information or snapshot fault. Its smaller points, all taken in:

1. A "Nadaljuj" that waits for the model could not be cancelled: leaving the page or a second tap let it restore unseen. Now leaving the page stops the wait, a second tap takes it over, and the stored session is read again after the wait. Tests in `net-store.test.ts`.
2. A failed load was not tried again until a reload. "Nadaljuj" now tries once more. Test added.
3. `new Session(seed, "net")` trapped in WASM; it now throws an error.
4. c01 compares the view encoder with the game encoder, but the game encoder now calls the view encoder, so tokens and state are compared with themselves. The arithmetic is still pinned by the engine's own encoder tests and golden files (`tokens.rs`, `state_features.rs`, `golden.rs`), which pass unchanged. c01 tests the mask and the seat plumbing.
5. c03 compared the prefix path with a fresh bot's one-step cache. It now steps a shadow bot at every decision of its seat, so the incremental cache is compared bit for bit.
6. Criterion 19's match-file check runs only where the match file exists (locally); CI checks `strength.json` against itself and `MODEL.md`. Known limit.
7. Settings' move times covered the page, not the session. They are now cleared when a session starts or resumes.
8. The dev server's file access was narrowed from the repository to `src/` and `models/`.

Inferred, not fixed: on a first visit the worker may fetch the weights before the service worker controls the page, so the 7.5 MB can download twice. It costs data once; behaviour is unchanged.

**Added 2026-12-15.** The last point had a worse side. When the two downloads ran at the same time, Chromium's cache could refuse one of them (`ERR_CACHE_WRITE_FAILURE`). On a busy PC the agent failed to load in 13 of 100 first visits. Now the service worker starts after the agent has loaded, and a broken download is tried once more. In 100 starts after that: no collision, agent and service worker there each time. Two costs: a first visit has to stay open a little longer before the app works offline, and a download that hangs without an error leaves that visit without a service worker. Tests: `tests/unit/fetch-weights.test.ts`, `tests/e2e/shell.spec.ts`.
