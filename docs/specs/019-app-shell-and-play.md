# 019 — App shell and Play against the rule bot

Status: **done** (2026-12-04): criteria 1 to 66; criterion 61 by the user's phone run. Approved 2026-12-01 (D180). Open points A to I as D176; J (a), `silent-random` plays "Naključni". Aligned with the built spec 011 on 2026-12-01: the section "The bots of spec 011, as built" replaces the assumption of the first draft.

Build-plan section 8: "app shell with Play against the rule bot". Order-of-work step 3 of D82. Tool and model: Claude Code, `claude-opus-5-5` (D152).

## Goal

The first slice of the app (D52, D80). A phone-first PWA on GitHub Pages where the user plays whole deals of the Default preset against three bots, random or rule bot, with a running session and radelci. The engine runs in the browser. The slice brings the parts every later screen needs: the shell, the craft look, the cards, i18n, storage, the service worker, the Pages deploy.

No model runs in this slice. The agent's features (hint, coach, explanations, Learn, Adviser) come in later specs.

## Sources

Read for this draft on 2026-11-30:

- `docs/build-plan.md` sections 4 and 8; `docs/planning/plan.md` sections 1, 2, 4, 7, 8.
- `docs/planning/screen-spec.md` draft 2: SC-01, SC-03 (Play mode, T-1 to T-8, klop and berač variants), SC-05, SC-08, SC-09, flows F1 and F7.
- The wireframe overview `docs/wireframe/wireframe-overview.png`: frames SC-01, T-2 to T-6, SC-05, the end-session dialog, the styled sample of T-6.
- `docs/planning/decisions.md`: D11, D16, D24, D32, D33, D40, D44, D51–D64, D66, D80–D101, D104, D105, D145, D160–D165.
- `docs/planning/research/04` sections (e) to (h); `research/06` section (d) and "Deployment to the browser".
- `docs/architecture.md` (App section), `src/app/README.md`, `src/assets/cards/README.md`, `docs/encoding.md` sections 4c and 5.
- `src/engine/Cargo.toml` and the public API in `src/engine/src/lib.rs`, `game.rs`, `score.rs`, `record.rs` (read only).
- The house style of `docs/specs/009-deal-flow-b.md`.
- Read again for the alignment on 2026-12-01: `docs/specs/011-bots-and-arena.md` and the built crate `src/bots` (`src/lib.rs`, `src/view.rs`, `src/random.rs`, `Cargo.toml`); `docs/specs/012-first-full-training-run.md` (its rule on the shared folders and reading 5); `src/train/tarok_env/src/lib.rs`, the PyO3 binding of the bots, as a pattern.

Checked on this PC today (read only): Node 24.14.0 and npm 11.9.0 are installed. The `wasm32-unknown-unknown` target, `wasm-bindgen-cli` and `wasm-pack` are not. The engine has a `vecenv` feature that pulls in rayon; with it off the crate needs only `rand_chacha` (no OS randomness), `serde` and `serde_json` (from `Cargo.toml`). The repo is `lukaJiglic/lukaJiglic-acs-project`, so the Pages address is `https://lukajiglic.github.io/lukaJiglic-acs-project/`.

Inferred, not checked: the engine builds for `wasm32-unknown-unknown` with `vecenv` off; nobody has tried it. GitHub Pages cannot set the COOP and COEP headers that WASM threads need (from memory), so the browser build is single-threaded. research/06 says threads are not needed for this size of work.

## Depends on

- **Spec 010** (deal flow C) committed: the whole Default preset in the engine, at 0.4.0 or later.
- **Spec 011** (bots and arena), done 2026-11-30: the crate `tarok-bots` in `src/bots`. Its interface is listed under "The bots of spec 011, as built".
- **Spec 012** (the first full training run), in execution since 2026-12-01. Until its last evaluation, no file under `src/engine`, `src/bots` or `src/train/tarok_env` changes (spec 012, "Needs" and reading 5). This spec only reads those folders. If the WASM build needs a change in one of them, the session stops and reports, and the change waits for spec 012.

## User actions (not done by the agent)

This spec builds the WASM crate first (D176), so it needs the WASM tools before spec 020 does. The agent installs no toolchain and never runs `rustup`. Before stage 1 the user runs steps 1 and 2 of the section "User actions" of spec 020 in cmd: the target `wasm32-unknown-unknown` for the GNU toolchain, and `wasm-bindgen-cli` at the version this spec pins, 0.2.130 (D177 C; the crate `wasm-bindgen` is pinned to the same number). Node 24 is already installed.

## The engine in the browser (open point A)

D51 and D53 put the engine and later the model in one WASM module; no server. D54 and D111 put the hand-written forward pass after training has started. The forward pass is not needed here: the rule bot is plain Rust.

Three ways to run the engine for this slice:

- **(a) WASM build of `tarok-engine` in this spec.** A thin binding crate with wasm-bindgen wraps the engine and the bots of spec 011 (the crate `tarok-bots`). It is the first stage of this spec. The forward pass and its parity test stay in their own later spec (D54). **Recommended.**
- **(b) WASM build in its own spec first.** The same binding, specified and approved apart; this spec waits for it, or starts with the cards and the shell.
- **(c) A stand-in.** A TypeScript interface with a fake behind it, until the WASM spec is done. The fake can only replay game records made by the native engine. It cannot let the user choose freely unless it re-implements the rules in TypeScript, which D51 rules out (one rules implementation, B5-1). So under (c) this slice has no real play against the rule bot.

The criteria below are written for (a). Under (b), criteria 1 to 11 move to the WASM spec. Under (c), they are replaced by the fake, and criteria 33 to 45 hold only on replayed deals.

## In scope

- A wasm-bindgen binding crate around `tarok-engine` and the bots of spec 011 (open points A, B). Parity tests against the native engine for legal sets, scores and bot actions.
- The 54 index-only SVG cards from one script and one template (D11, D60, D61).
- The app scaffold: Vue 3, Pinia, Vite, TypeScript, VueUse, vite-plugin-pwa (D52); custom CSS variables in the craft palette (D60); i18n keys from the first screen (D40).
- SC-01 Home, as far as this slice reaches (open point C).
- SC-03 Table in Play mode: the setup sheet, states T-1 to T-8, the klop and berač variants, the high contracts.
- SC-05 Deal result and session sheet, with "Končaj sejo" and the −70 settlement (D44, D88; open point D).
- SC-09 Settings: speed, confirm before playing, language (open point G), About.
- Storage: settings in localStorage, sessions in IndexedDB (D58); "Nadaljuj" after a reload (open point D).
- PWA: manifest, icons, service worker, offline start (D32, D64).
- GitHub Pages deploy by Actions on push to `main` (D57), in a new workflow `app.yml`.
- A manual test script for this slice and one run on the reference phone (D66, G15).

## Out of scope

- The model in any form: the forward pass (D54), weights, the "nalaganje modela" line beyond a static "brez modela", "Namig", the coach, SC-04 explanations.
- SC-02 Learn hub, lessons, rule cards and their popover (D100, D101).
- SC-03 in Lesson and Adviser modes. SC-06 review; "Pregled igre" is not shown.
- SC-07 Rules and presets. The engine has no toggles yet; the slice plays the Default preset only and says so.
- SC-08 Levels as a screen. The setup sheet picks the level (Naključni or Pravila, D24; open point J). Spec 011 measured the rule bot against both random bots; the levels screen with measured strengths is a later spec.
- Data export and import (D58), the session list, the English text (open point G).
- Any change under `src/engine`, `src/bots`, `src/train`, `docs/encoding.md`, `docs/planning/`. If the binding needs a change in the engine or the bots, the session stops and reports.

## Order of work

Specs 010 and 011 are done. Stages (b) and (c) need neither the WASM tools nor the bots. Each stage ends with its tests green.

- **(a) Binding.** The crate, its native tests, the WASM build, the parity test with seeded random choices. Criteria 1 to 11 except the bot parts. Needs the user actions above.
- **(b) Cards.** The generator and the 54 files. Criteria 12 to 17.
- **(c) Shell.** Scaffold, tokens, fonts, i18n, router, Home, Settings, PWA, `app.yml` with the Pages deploy. Criteria 18 to 32 and 55 to 60.
- **(d) Bots.** Wire `tarok-bots` into the binding; bot parity. Criterion 6 and the bot parts of criteria 7, 8 and 11. Spec 011 is on `main`; the WASM build of `tarok-bots` without its feature `arena` is the first build of that crate for `wasm32` (inferred to work: without `arena` it depends on the engine alone).
- **(e) Play.** The table, the result, the session, storage and resume. Criteria 33 to 54.
- **(f) Checks.** The phone run, measurements, end-to-end tests, the check of the tests. Criteria 61 to 66.

## The bots of spec 011, as built

Checked in `src/bots` on 2026-12-01. The first draft assumed bots inside `tarok-engine` with `act(&Game, Seat)`; the built crate is different, and this section replaces that assumption.

1. **A crate of its own.** `tarok-bots` in `src/bots` (spec 011, open point A), with its own workspace. It reads the engine by path. The binding of this spec depends on it by path with `default-features = false`, as the PyO3 binding does since spec 012. Without the feature `arena` it has no thread pool, no `serde` of its own and no `vecenv`: only the engine without its default features (which itself needs `rand_chacha`, `serde` and `serde_json`).
2. **The interface.** `trait Bot { fn act(&mut self, view: &BotView<'_>) -> Choice; }`. `BotView::new(public, own, legal)` takes the public view, the acting seat's private view and the legal set. `Choice` holds the action and, for the rule bot, the number of the line that decided it. A bot never gets the `Game`.
3. **The bots.** `BotKind` names three: `random`, `silent-random` (as `random`, but "done" at every turn of the round of announcements) and `rule-v0` (the 34 numbered lines of spec 011). `BotKind::make(key)` gives a fresh bot for one seat of one game. Each takes every decision of every phase, also in klop and the high contracts.
4. **The information rule (D94).** A bot reads only its `BotView`. Spec 011 checks this with a scan of the sources and a swap test of hidden cards (its criteria 4 and 5). The binding builds the view the same way as the arena: `game.public()`, `game.private(seat)`, `game.legal_actions()`.
5. **Determinism.** The rule bot draws no random numbers. A random bot draws from a key (seed, deal, seat, letter) and counts its own decisions: the same key and the same decisions before give the same choice. In the app: the session's seed, the deal's number in the session, the seat, letter A. No OS randomness. The counter is private, so a restored snapshot rebuilds the bots by replaying the deal's actions from its seed (criteria 2 and 49).
6. **Not in this slice.** The rule bot's line numbers are not shown; explanations come later and are templates (D16).

## Acceptance criteria

The user approves these before tests are written (D73). "The user" is the person at the bottom seat. "View" is what the binding gives to JavaScript during a deal. Each numbered item is one named test or one recorded check.

**The engine in the browser (open points A and B)**

1. A crate `tarok-wasm` in `src/app/engine-wasm` depends on `tarok-engine` and `tarok-bots` by path, both with default features off. It builds for `wasm32-unknown-unknown` on Rust 1.94.1 with wasm-bindgen. No file under `src/engine` or `src/bots` changes.
2. The binding exports a table: create it from a seed, a dealer, the radelci and the level of each bot seat; read the user's view; read the legal actions; apply the user's action; let the next bot act; read the result after the deal; take and restore a snapshot. A restored snapshot replays the deal's actions from its seed, so the bots' state is rebuilt too. Its exact names are in the Results.
3. Actions cross the boundary as the slots of `docs/encoding.md` section 5 (160 slots). An illegal slot is refused with an error and changes nothing.
4. The app takes every legal set from the binding. Test: on 300 positions from seeded deals, in every phase, the enabled controls on the table are exactly the legal slots of the user's seat.
5. Information rule (D94). Before the deal is over, no view holds a card the user's seat cannot see: another seat's hand, another declarer's hidden discards, the talon in berač, solo brez and valat (`docs/encoding.md` 4c), a bot's private state. Test, natively on 1,000 seeded deals: at every decision the view is the same when the other three hands are swapped among themselves and everything the user saw stays the same.
6. The three bot seats are played inside the module by the `tarok-bots` bot of their level (open point J), through a `BotView` built as the arena builds it. A random bot's key is (session seed, deal number in the session, seat, letter A). An illegal bot action is refused with an error, as in the arena (spec 011, criterion 6).
7. The same seed, dealer, levels and user actions give the same deal, the same bot actions and the same entries, natively and in the WASM build.
8. Parity of the rules (part of G2). 1,000 seeded deals with seeded random legal choices at all four seats run natively and in the WASM build under Node. The legal slot sets agree at every decision. The entries and the ten score parts of every seat agree. The same for 200 deals with the rule bot at three seats, and 200 with the random bot of open point J: the bot actions agree.
9. After the deal the binding gives the JSON game record of D59 (spec 006). It replays natively to the same entries. `engine_version` is the engine's.
10. The session lives in the binding, not in TypeScript. Running totals per seat. Radelci per seat after each deal from the engine (`radelci_after`). The dealer moves one seat in order of play per deal. Ending the session settles each leftover radelc at −70 (D88). Test: a hand-written session of three deals that ends with radelci left.
11. Reported, no threshold: the `.wasm` size raw and gzipped; a rule-bot decision in Node on this PC, median and largest over 1,000 deals; a whole deal with three rule bots.

**Cards (D11, D60, D61; open points E and F)**

12. `src/assets/cards/generate.py`, standard library only, writes 54 SVG files from one template and one data table. File names follow the card index of `docs/encoding.md` section 1.
13. Running the script twice gives identical bytes. A check fails when a committed card differs from the script's output.
14. Taroks show their Roman numeral I to XXI; the škis and the suit cards follow open point F. Suit cards show the suit symbol: srce ♥, karo ♦, pik ♠, križ ♣.
15. Each card's index lies in the card's left 35% and top 35%. A card covered by its right neighbour (D92, slight overlap) still shows it.
16. Each index has a contrast of at least 4.5:1 against the card face. The four suits differ by shape. Test: in a greyscale render the four suit marks are told apart by shape alone.
17. The cards are CC BY 4.0 (`LICENSE-assets`). `src/assets/cards/README.md` says so and names the script. No third-party art.

**Shell and look (D52, D60, the user's global notes)**

18. Vue 3, Pinia, Vite, TypeScript, VueUse and vite-plugin-pwa, with versions pinned exactly and a committed `package-lock.json`. The Node version is pinned.
19. Colours are CSS variables on `:root`, named by material: cream, parchment, chalk, carbon, ink, stone, clay `#c4532a`, sage `#7a8f6e`, and ink tints `--ink-05`, `--ink-10`, `--ink-20`. Greys lean warm. Check: no colour literal in any `.vue` or `.css` file outside the token file.
20. Fonts: Playfair Display for headings, Lora for body text, Space Mono for numbers, scores and labels. Self-hosted, with their OFL licence. Check: no sans-serif family in any stylesheet.
21. A noise overlay on the page: SVG `feTurbulence` at 3% opacity, fixed, `pointer-events: none`.
22. Home has a carbon header band over a cream body with a clip-path diagonal between them. The table's status bar is carbon. The Home tiles enter staggered, 40 to 70 ms per tile. Shadows are clay-tinted.
23. GSAP moves the cards (hand to trick, trick to winner) and the Home entrance. Hover and press are CSS. No GSAP transform is applied to an element that holds an absolutely positioned child with a z-index. With `prefers-reduced-motion: reduce` the moves become instant.
24. Every visible string comes from an i18n key (D40). The Slovenian file has every key. Tarok terms stay Slovenian. Check: no text literal in a template outside the i18n calls.
25. At 360 × 800, 412 × 915 and 1280 × 800 no page scrolls sideways. Above 900 px the table is centred (screen-spec section 1).
26. The binding runs in a Web Worker. The Pinia stores talk to it by messages; the page thread never calls the WASM module.
27. Two Pinia stores: one for the game and session data, one for the table's UI state.

**Home, SC-01 (open point C)**

28. Header "Tarok trener" and a small offline or online mark. Tiles and links as answered in open point C. The Igra tile opens the setup sheet.
29. The "Nadaljuj" card shows when a session is unfinished: mode, deal number, the user's score. A tap resumes it (criterion 49).
30. Footer: app version, engine version, "brez modela".
31. First run: no "Nadaljuj" card, one intro sentence, and a dismissible install hint when the browser offers install.
32. The routes reload correctly at the Pages address, also offline.

**Play: setup and table, SC-03**

33. Setup sheet: one level for the three bot seats, Naključni or Pravila (open point J), with Pravila preselected (D24). The rules line says "Default" and cannot be changed in this slice. "Začni" starts a session with a fresh seed from `crypto.getRandomValues`.
34. The user sits at the bottom; left, top and right follow. On screen play runs clockwise: user, left, top, right (D91). Test: on 100 seeded deals every bot action appears at the seat the engine names.
35. Status bar: back; the contract chip with the called king when there is one; the mode badge "Igra"; the score button, which opens the session sheet; the menu with the rules in force, Settings and "Zapusti". Leaving keeps the session for "Nadaljuj".
36. Each bot seat shows its level, cards left, tricks taken and its last bid or announcement as a bubble. The declarer mark shows once there is a declarer. The partner mark shows only when the engine makes the partner public.
37. The hand is two rows, taroks above and suits below, sorted (D92). Legal cards are at full strength, the others dimmed. A tap lifts a card; a second tap or "Igraj" plays it. With "Potrdi pred igranjem" off, one tap plays.
38. At 360 × 800 a hand of 12 cards fits with no scroll, also when all 12 are in one row. Each card keeps a tap strip of at least 26 px wide and shows its index.
39. T-1: the dealer and forehand are marked.
40. T-2 bidding: the ladder as buttons, only legal bids enabled, "Naprej" to pass, bids of the other seats as bubbles. When all pass, a klop notice.
41. T-3 king call: four buttons, the user's own kings marked. Skipped where the engine skips it.
42. T-4 talon: where the engine shows the talon, six cards in packets of the contract size. As declarer the user taps a packet, then taps cards into the discard tray until the count is right; a card the engine forbids cannot be chosen; "Potrdi". Discarded taroks are shown to all (S14 a). In berač, solo brez and valat the talon is not shown.
43. T-5 announcements and kontra: a checklist of the legal announcements and the legal kontra levels per target; "Brez napovedi" is slot 88. Other seats' actions show as bubbles. In the high contracts only kontra on the game is offered (D162).
44. T-6 and T-7: each card of the trick lies toward its seat, the lead is marked. At the end of a trick the winning card is marked and the trick moves to the winner. The pause follows the speed setting; at "počasi" a tap continues. "Zadnji štih" shows the last trick.
45. Klop: the talon card of each of the first six tricks appears beside the trick after its fourth card (D160). Berač: no partner mark. Berač and valat that end early (D163) end on the table where the engine ends them, with one line that says why.
46. The explanation strip shows the trick number and whose turn it is. No "Namig".
47. Bots act one at a time with the delay of the speed setting. The user cannot act out of turn.

**Result and session, SC-05 (open point D)**

48. The deal result shows contract, declarer, partner, card points per side, the rounded difference, silent and announced bonuses, kontra multipliers, radelc doubling, mondfang lines and the entry of each seat. Every number comes from the engine's score parts. The lines of a seat add up to its entry. Test: 500 seeded deals in Node against the native score.
49. A reload in any table state, then "Nadaljuj", gives back the same view, the same legal set and the same totals, and the bots then take the same actions as without the reload. Test: reloads at 20 points spread over the phases, in the browser, at both levels.
50. The session sheet has one row per deal, four columns, running totals and radelci as dots under each name. "Naslednja igra" deals the next deal. "Končaj sejo" asks for confirmation, settles leftover radelci at −70 each (D88), shows the final table and stores the session as finished.
51. A klop result shows each seat's klop entry. A valat result says that nothing else is scored, except a lost mond (D125).

**Storage (D58)**

52. Settings are in localStorage through VueUse. The unfinished session is written to IndexedDB after every action. Finished sessions are kept.
53. A stored session of another engine version resumes when its record still replays (D135). Otherwise it is closed with a one-line notice and kept. The app does not fail on it. Test with a record of a made-up version.
54. When storage is not available (private window, quota), the app plays without saving and shows one line that says so.

**Settings, SC-09 (open point G)**

55. Speed: hitro, normalno, počasi. "Potrdi pred igranjem": on or off. Language as answered in open point G.
56. About: app version, engine version, "brez modela", the licences (MIT for code, CC BY 4.0 for cards and texts, OFL for fonts), the repository link, the offline status.

**PWA and Pages (D57, D64)**

57. The manifest: name "Tarok trener", start URL and scope at the Pages base path, display standalone, portrait, colours from the tokens, icons at 192 and 512 px and a maskable icon, drawn for this app.
58. The service worker precaches the shell, the `.wasm`, the fonts and the cards. After one online load the app starts offline and plays a whole deal offline. The UI never waits for the cache (D64).
59. A new deploy never reloads the page during a deal. The new version takes over at the next start of the app.
60. `.github/workflows/app.yml` runs on pushes and pull requests that touch `src/app`, `src/engine`, `src/assets/cards` or the workflow itself. It runs lint, the type check, the unit and component tests, the card check (criterion 13), the WASM build, the parity tests and the browser tests, then builds the app. On a push to `main` with all of these green it deploys to GitHub Pages.
61. The Pages address serves the app. Checked by hand once on the Honor 200 (D66): open, install, start offline, play one deal. The Results say what was seen.
62. Reported, no threshold: the bytes of the first load (shell, `.wasm`, fonts, cards); Lighthouse on the Pages build with ×4 CPU throttling (D66); the first load on simulated 4G. G14 (15 MB, 5 s) counts the shell with the weights and is measured when the weights exist.

**Whole deals and quality gates**

63. Browser test at 360 × 800, in Chromium and WebKit: 20 seeded sessions of 5 deals, the user's choices made by a seeded picker among the enabled controls, each reach SC-05 at every deal with the engine's entries. The seeds are chosen natively so that the set holds at least a normal contract with a called king, a klop, and the user as declarer with a talon.
64. Each table state T-1 to T-8 and the klop, berač and valat variants has a component test on a position restored from a record. Positions the bots rarely reach are built from hand-written records.
65. `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test` pass for the binding crate. No `unsafe`. ESLint and `vue-tsc` report nothing. The `ci`, `engine`, `train` and `app` workflows are green. `python tools/check_skeleton.py` passes.
66. Check of the tests: at least 15 wrong behaviours, put into the code one at a time, each make a numbered test fail. Examples: a hidden card in the view, an illegal control enabled, seats drawn counterclockwise, a radelc not settled at the end, a session not restored, a talon shown in berač. The list is in the Results.

## Readings chosen by Claude

These are machine-side choices, not product or rule decisions. Say so if one should be different.

1. **wasm-bindgen without wasm-pack.** The crate and `wasm-bindgen-cli` are pinned to the same exact version. One tool fewer. The install commands go into the root README in cmd syntax.
2. **A Web Worker from the start** (criterion 26). The rule bot is fast, but the transformer later may take up to 500 ms per decision (G14). A worker now avoids reworking the stores then.
3. **Actions as encoding slots** (criterion 3). Button labels come from i18n keys per slot. The app holds no rule.
4. **The snapshot holds the seed.** A user who reads the browser's storage can rebuild the deal. That is accepted for play against bots. The view objects still hold no hidden card (criterion 5).
5. **Hash routes.** GitHub Pages has no fallback for deep links. Hash routes reload offline without a 404 trick.
6. **Cards inline.** The SVG files are the licensed asset. The app inlines them, so their text uses the app's fonts; an SVG loaded as an image cannot use page fonts. Opened alone, a file falls back to a serif font.
7. **Tests.** Vitest for unit and component tests. Playwright for the browser tests, in Chromium and WebKit; WebKit stands in for iPhone Safari. Playwright downloads its browsers locally and in CI.
8. **Storage.** `idb-keyval` for IndexedDB, VueUse `useStorage` for localStorage. Both are general libraries (D27).
9. **Fonts self-hosted** as woff2 files from the fonts' OFL releases, with `OFL.txt`. No request to Google at run time; offline works.
10. **Speed values.** Bot delay hitro 250 ms, normalno 600 ms, počasi 1,000 ms. Pause at trick end 400 ms, 900 ms, and a tap at počasi. Set in one file.
11. **Dealer.** The first dealer of a session comes from its seed. Then the dealer moves one seat in order of play per deal, as in the engine's runs (`vecenv`).
12. **Node 24**, the current LTS line, pinned in `package.json` (`engines`) and `.nvmrc`. npm with `package-lock.json`.
13. **The service worker updates quietly** (criterion 59): a new version waits for the next start. No prompt.
14. **Things not built are not shown** on the table and in the result ("Namig", "Pregled igre", the coach). The Home tiles follow open point C.

## Checks

- Criteria 1 to 11: `cargo test` in `src/app/engine-wasm` (native); a Vitest file that loads the built `.wasm` in Node for 7, 8 and 11; a golden file of the native results, written by a native test and read by the Node test, for 8.
- 12 to 17: `python src\assets\cards\generate.py --check` and a test file in `src/assets/cards/`.
- 18 to 32: Vitest component tests; a small script for 19, 20 and 24; Playwright for 25, 31 and 32.
- 33 to 51: Vitest component tests on restored positions; Playwright for 34, 38, 47 and 49; the Node test for 48.
- 52 to 59: Vitest with a fake IndexedDB; Playwright with the network switched off for 58 and with a second build for 59.
- 60 to 62: the workflow run on GitHub; the phone run and the measurements in the Results.
- 63 to 66: Playwright, Vitest, command output, and the table of wrong behaviours in the Results.
- A manual test script, `docs/manual-tests/019-play.md`, for G15: one session of three deals on a phone, step by step.

## Files expected to change

New: `src/app/` (the Vue app, `package.json`, `package-lock.json`, `vite.config.ts`, tests), `src/app/engine-wasm/` (the binding crate, its `Cargo.lock` and tests), `src/assets/cards/generate.py`, the 54 SVG files and their test, `.github/workflows/app.yml`, `docs/manual-tests/019-play.md`.
Changed: `src/app/README.md`, `src/assets/cards/README.md`, `.gitignore` (the WASM build output, Playwright reports), this spec (Results).
By the main session: the root `README.md` (Install, Run, Demo), `docs/architecture.md` (App section; `tools/check_skeleton.py` looks for the phrase "planned, not built" in that file), `docs/progress.md`, `docs/planning/ai-log.md`.
Not touched: `src/engine`, `src/bots`, `src/train`, `docs/encoding.md`, `docs/planning/`.

## Commits

(a) the binding crate and its tests; (b) the cards; (c) the shell, the PWA and `app.yml`; (d) the bots in the binding; (e) the table, the result and the session; (f) the browser tests, the manual test script and the Results. Each with `Spec: docs/specs/019-app-shell-and-play.md`. Commits after the tests and a separate review pass (D144). The first Pages deploy follows the commit of stage (c) and open point I.

## Open points for the user

**A. How the browser runs the engine.**
- (a) The WASM build of `tarok-engine` in this spec, as its first stage. The forward pass stays in its own spec (D54, D111). **Recommended.** The rule bot is Rust (spec 011) and reaches the browser only through WASM. The engine already builds without threads. A stand-in cannot play a real deal.
- (b) The WASM build in its own spec first; this spec waits for it or starts with the cards and the shell.
- (c) A stand-in that replays records of the native engine until the WASM spec is done. No free play against the rule bot in this slice; real play would need the rules in TypeScript, which D51 rules out.

**B. Where the binding crate lives.**
- (a) Its own crate `src/app/engine-wasm`, which depends on the engine. **Recommended.** The engine's sources stay untouched, so the Rust track and this spec never edit the same files. It is the same split as the PyO3 binding in `src/train/tarok_env` (D120 B).
- (b) A `wasm` feature inside `src/engine`.

**C. Home in this slice.**
- (a) All three tiles and the three links, laid out as in SC-01. What is not built yet is dimmed with "kmalu" and does nothing. **Recommended.** The Home layout is final from the start and the sprint-1 talk shows what is coming.
- (b) Only the Igra tile and the Nastavitve link.
- (c) All tiles live, leading to placeholder pages.

**D. Session and resume in this slice.**
- (a) The full session of SC-05: running totals, radelci, "Končaj sejo" with the −70 settlement (D88), saved in IndexedDB, "Nadaljuj" after a reload. **Recommended.** Radelci are part of the Default preset's scoring (D44) and the engine already counts them; the game record makes resume cheap.
- (b) Single deals only; the session comes in a later spec.

**E. Suit colours on the cards.**
- (a) Two colour families: srce and karo in clay, pik and križ in carbon. Shape tells the suit apart. **Recommended.** It is what players know, it holds for colour-blind users because colour is not the only cue, and it stays inside the craft palette.
- (b) Four colours, for example clay, ochre, sage and carbon. Quicker to read in a fanned hand, but clay and sage are hard to tell apart for red-green colour blindness.

**F. Index marks on the cards.**
- (a) Slovenian letters K, D, C, F (kralj, dama, kaval, fant), the škis as "Š", taroks I to XXI. **Recommended.** Slovenian first (D40) and "fant" in code and app (D129).
- (b) International letters K, Q, C, J and the škis as "XXII".

**G. Language in this slice.**
- (a) Slovenian only, with keys from the first screen; the English pass later (D40). The language row in Settings is left out until then. **Recommended.** D40 plans English as a pass; the labels are still drafts you correct.
- (b) Slovenian and English now.

**H. "Razveljavi" in Play mode.**
- (a) None in Play mode. **Recommended.** Against bots a take-back changes what the bots saw. Undo is part of the Adviser (D96) and the coach's "Vzemi nazaj" (D93).
- (b) Undo of the user's last card while the trick is still open.

**I. Switching on GitHub Pages.** The repo setting "Pages source: GitHub Actions" must be on before the first deploy.
- (a) Claude switches it on with the GitHub CLI after your yes. **Recommended.** It is one call, as with making the repo public (D145).
- (b) You switch it on in the repository settings.

**J. Which random bot plays the level "Naključni"** (added at the alignment with spec 011, 2026-12-01). Spec 011 built two random bots. Both bid the same way; `silent-random` differs only in the round of announcements, where it says "done" every time. On flow C random play bids high: valat as a contract is 59% of the games of random against the rule bot and 93% with random in all four seats (spec 011, Results). Against the rule bot, random says 0.34 announcements per game. So neither bot gives a person a sensible table: most deals are a random seat's lost valat. A random bot that keeps to low bids would need a change in `src/bots`, which waits until spec 012's last evaluation; it would be its own small spec.
- (a) `silent-random`. **Recommended.** It is a level of D24 and the less noisy one: no announcement bubbles and no kontra. The lost valats stay.
- (b) `random`: every legal action with the same chance, announcements and kontra included.
- (c) Both, as two levels on the setup sheet ("Naključni" and "Naključni, tih").
- (d) No random level in this slice: Pravila only, "Naključni" dimmed with "kmalu" until a low-bidding random bot exists.

| # | Point | Options | Rec. | Reason |
|---|---|---|---|---|
| A | How the browser runs the engine | a) WASM build in this spec; b) WASM spec first; c) stand-in | a | The rule bot is Rust and reaches the browser only through WASM; a stand-in cannot play a real deal (D51). |
| B | Where the binding crate lives | a) `src/app/engine-wasm`; b) a feature in `src/engine` | a | Engine sources stay untouched; same split as the PyO3 binding (D120 B). |
| C | Home in this slice | a) all tiles, unbuilt dimmed "kmalu"; b) Igra and Nastavitve only; c) all live with placeholders | a | Final layout from the start; shows what is coming. |
| D | Session and resume | a) full session, radelci, −70, IndexedDB, "Nadaljuj"; b) single deals | a | Radelci are Default scoring and already in the engine; records make resume cheap. |
| E | Suit colours | a) clay for srce, karo; carbon for pik, križ; b) four colours | a | Familiar, colour-blind safe by shape, inside the palette. |
| F | Index marks | a) K D C F, škis "Š"; b) K Q C J, škis "XXII" | a | Slovenian first (D40); "fant" (D129). |
| G | Language | a) Slovenian only, keys ready; b) Slovenian and English | a | English is a later pass (D40); labels are still drafts. |
| H | "Razveljavi" in Play | a) none; b) undo the last card in an open trick | a | A take-back changes what the bots saw; undo belongs to Adviser and coach. |
| I | Switching on Pages | a) Claude with the GitHub CLI after your yes; b) you in the settings | a | One call, as for D145. |
| J | Which random bot plays "Naključni" | a) `silent-random`; b) `random`; c) both; d) none yet, Pravila only | a | Both bid valat in most deals on flow C; the silent one at least adds no announcements or kontra. |

## Results

Executed by a parallel session (D109) from 2026-12-01, Claude Code with `claude-opus-5-5`. The session commits nothing; the main session commits per stage.

### Decisions taken by the user during the execution

- **2026-12-01, fonts:** download Playfair Display, Lora and Space Mono through the npm packages `@fontsource/playfair-display`, `@fontsource/lora` and `@fontsource/space-mono` 5.3.0 (OFL). Only the Latin and Latin Extended woff2 files and the licences are copied into the app. Answer to: "May I download their woff2 files? … via @fontsource".
- **2026-12-01, Playwright:** run `npx playwright install chromium webkit`. Answer: "Yes, both".
- **2026-12-01, WASM tools:** the user ran both install commands of "User actions". Answer: "Yes, both done".
- **2026-12-01, red suits on the cards:** clay `#c4532a` reaches only 4.22:1 on the card face, below criterion 16. The user chose "fired clay" `#a5421f` (5.73:1) for srce and karo on the cards, kept as the token `--fired-clay`. Clay stays the accent elsewhere. Answer: "Fired clay #a5421f".

The main session records these in `decisions.md`.

### Stage (b), cards: criteria 12 to 17

Built: `src/assets/cards/generate.py` (standard library), `src/assets/cards/test_cards.py` (25 tests, `unittest`), the 54 files in `src/assets/cards/svg/`, the README.

| # | Result |
|---|---|
| 12 | Met. One template string and one data table write 54 files `00-tarok-01.svg` … `21-skis.svg` … `53-kriz-kralj.svg`, in the order of `docs/encoding.md` section 1. A test checks the imports are standard library only and that the script holds one `<svg` template. |
| 13 | Met. Two runs into two folders give identical bytes. `generate.py --check` exits 1 and names the file when a card differs, is missing, or is not made by the script; tests cover all three. Files are UTF-8 with LF. |
| 14 | Met. Taroks I to XXI, škis "Š", suit cards K D C F and 4 3 2 1 or 7 8 9 10, each with its suit mark (D176 F a). Tested per card against a table written by hand from `encoding.md`. |
| 15 | Met. The index mark and the suit mark lie in the left 35% and top 35% (x ≤ 67 of 70, y ≤ 98 of 105 in a 200 × 300 card). The text width is fixed by `textLength`, so the box does not depend on the font. Long numerals are condensed (XVIII at font size 36, XXI at 52, others at 54). The overlap part is checked in the app at stage (e) (criterion 38). |
| 16 | Met. Contrast on the card face `#faf6ee`: carbon 15.18:1, fired clay 5.73:1. The suit marks are drawn as paths, not glyphs. In a greyscale raster (48 × 48) the largest overlap between two suits is pik and križ at IoU 0.70 (limit 0.75); per-suit shape features (heart notch, empty diamond corners, spade point, gaps between club lobes) are tested too. Swapping any two suit shapes in the generator fails a test (checked for 4 swaps). |
| 17 | Met. README and every SVG say CC BY 4.0 and point to `LICENSE-assets`; the README names the script. No `<image>`, no links, no embedded fonts: all art is drawn by the script. |

Design notes: the face is chalk with a parchment centre panel. The centre numeral of a tarok is a low-contrast watermark (`#d6c6a6`), so a cut-off numeral in an overlapped hand never reads as the card's value; only the index carries it. Court cards have a ringed centre mark. Cards carry no `id` attributes, so many can be inlined in one page. 54 files: 140,553 bytes, 5,911 bytes gzipped together.

Review pass (separate Opus agent): no serious faults. Fixed after it: `id` attributes replaced by `data-part`; the suit shapes tested by features, not only by their `data-suit` label; no colour override below the index group; the missing-file case asserted; `--check` also reports stray files of any type.

### Stage (c), shell: criteria 18 to 32 and 55 to 60

Built: the app in `src/app` (Vue 3.5.46, Pinia 4.1.0, Vite 8.4.0, TypeScript 6.0.3, VueUse 15.1.0, vite-plugin-pwa 2.0.0, GSAP 3.15.1, idb-keyval 6.3.0), Home, Settings with About, the setup sheet (its "Začni" stays disabled until stage e), the engine worker, the manifest and service worker, `.github/workflows/app.yml`. Tests: 61 Vitest unit and component tests (`tests/unit`), 9 Playwright tests run in Chromium and WebKit (18 runs, `tests/e2e`). Lint, `vue-tsc` and `scripts/check-style.mjs` report nothing.

Other npm packages, beside the ones the spec names: `@vitejs/plugin-vue`, `vue-tsc`, `vitest`, `@vue/test-utils`, `happy-dom`, `fake-indexeddb`, `@playwright/test`, `eslint`, `@eslint/js`, `eslint-plugin-vue`, `vue-eslint-parser`, `typescript-eslint`, `globals`, `@types/node`, `@vue/tsconfig`, `workbox-window` (the plugin's peer), and the three `@fontsource` packages. All development only, all pinned. TypeScript is 6.0.3, not 7: typescript-eslint 8.74 accepts TypeScript below 6.1. `npm audit` reports 7 moderate advisories, all in build tooling (minimatch under workbox-build and editorconfig); none ships in the app. Its fix would downgrade vite-plugin-pwa to 1.1.0; not applied.

| # | Result |
|---|---|
| 18 | Met. Every version in `package.json` is exact; `package-lock.json` (lockfile 3) matches it, checked by a test. Node: `engines` `>=24 <25` and `.nvmrc` `24`. |
| 19 | Met. `src/styles/tokens.css` holds cream, parchment, chalk, carbon, ink, stone, clay `#c4532a`, sage `#7a8f6e`, `--ink-05/10/20` (ink with alpha), plus `--fired-clay`, `--ochre`, `--chalk-60` and the clay shadows. A test checks red ≥ green and red > blue in every neutral. The style script finds no colour literal elsewhere (hex, rgb/hsl, named colours anywhere in a value, inline styles, SVG `fill`/`stroke`). |
| 20 | Met. 12 woff2 files (Latin and Latin Extended; Playfair Display 700, Lora 400, 400 italic, 700, Space Mono 400, 700), 202,404 bytes, with one `OFL.txt` holding the three licences. No sans-serif family in any stylesheet or in `index.html`. |
| 21 | Met. `NoiseOverlay.vue`: an inline SVG with `feTurbulence`, `position: fixed`, `opacity: 0.03`, `pointer-events: none`. |
| 22 | Met for Home. Carbon band with a `polygon()` clip-path diagonal over the cream body; tiles enter with a 55 ms stagger; shadows are clay-tinted tokens. The table's carbon status bar is stage (e). |
| 23 | Met for Home. GSAP runs the tile entrance; hover and press are CSS and use the `translate` property, apart from GSAP's `transform`. `assertAnimatable` refuses a target that holds an absolute, fixed or sticky child with a z-index. With `prefers-reduced-motion` no tween runs. Card moves are stage (e). |
| 24 | Met. `t(key)` with `src/i18n/sl.ts`; keys are typed, so a missing key fails `vue-tsc`. The style script finds no text literal in a template, no string literal in a mustache or a bound text attribute, no static `aria-label`/`title`/`alt`. ESLint's `vue/no-bare-strings-in-template` is a second net. |
| 25 | Met for the pages of this stage (Home, setup, Settings). Playwright at 360 × 800, 412 × 915 and 1280 × 800: `scrollWidth ≤ clientWidth`. Above 900 px the column (max 560 px) is centred within 2 px. The table is checked at stage (e). |
| 26 | Met. `src/engine/connect.ts` starts `worker.ts` as a module worker; the store sends `{id, kind}` messages; replies match by id; a worker error rejects every waiting and later request. A test scans the sources: only the worker may import the WASM package. Until stage (a) the worker answers `hello` with the engine version read from `src/engine/Cargo.toml` at build time; a browser test reads it from the footer, through the real worker. |
| 27 | Met. Two `defineStore` calls in the sources: `game` and `table`. Settings are not a store (VueUse, criterion 52). |
| 28 | Met. "Tarok trener" and an online/offline mark ("na spletu", "brez povezave"); tiles Učenje, Igra, Svetovalec in the order of D2, each led by a colour swatch; Učenje and Svetovalec dimmed with "kmalu" and `aria-disabled`; links Pravila and Stopnje dimmed, Nastavitve live (D176 C). Igra opens `#/igra`, the setup sheet. |
| 29 | Met for the card itself: shown when the store has an unfinished session, with mode, deal number and signed score; a tap opens the table. The stored session behind it is stage (e). |
| 30 | Met. Footer: "aplikacija 0.1.0", "pogon 0.4.0", "brez modela". |
| 31 | Met. First run: no "Nadaljuj", one intro sentence. The install hint shows on `beforeinstallprompt`, "Namesti" calls the browser's prompt, "Ne zdaj" hides it for good. |
| 32 | Met. Hash routes (reading 5). Playwright reloads `#/nastavitve` and `#/igra` at `/lukaJiglic-acs-project/`, online and offline. |
| 55 | Met. Speed hitro, normalno, počasi (default normalno); "Potrdi pred igranjem" on by default. Both in localStorage under `tarok.settings`. A stored value of an older version falls back to the default. No language row (D176 G). Speeds are in `src/lib/speed.ts` (reading 10). |
| 56 | Met. About: app version, engine version, "brez modela", "koda: MIT", "karte in besedila: CC BY 4.0", "pisave: OFL 1.1", the repository link, the connection status. |
| 57 | Met. Manifest: "Tarok trener", start URL and scope `/lukaJiglic-acs-project/`, standalone, portrait, theme carbon and background cream (a test compares them with the tokens). Icons 192, 512 and maskable 512 px, plus a 180 px Apple icon, drawn by `scripts/make-icons.py` (standard library; two fanned cards with a clay heart on carbon). |
| 58 | Met for the shell. Workbox precaches `js, css, html, wasm, woff2, png, svg, webmanifest`: 27 files, 399.8 KiB now (the `.wasm` joins at stage a). Playwright: after one online load the routes load with the network off. Playing a whole deal offline is checked at stage (e). The UI never waits for the cache. |
| 59 | Met. `registerType: 'prompt'` with no prompt, no `skipWaiting`, no `clientsClaim`, and `onNeedReload` set to do nothing (the plugin's default would reload the page when a new worker takes control). Playwright: with the app open, the test server switches to a second build; the new worker installs and waits; the page is the same document with the old version; after the page is closed, the next start shows the new version. Chromium and WebKit. |
| 60 | Met for this stage; the WASM build and the parity tests join at stage (a). `app.yml` runs on pushes and pull requests that touch `src/app`, `src/engine`, `src/assets/cards` or the workflow. Order: install, lint, type check, style check, unit tests, the cards (`--check` and their tests), browser tests, build. On a push to `main` the `deploy` job (needs `app`) uploads `src/app/dist` to Pages. Runs on `main` are never cancelled half way. A test reads the workflow. Not yet run on GitHub. |

Build: the app's JavaScript is 163.4 kB (63.6 kB gzipped), CSS 13.2 kB (2.8 kB gzipped), the worker 0.3 kB.

**Before the first push of this stage: GitHub Pages must be switched on** (open point I; Settings → Pages → Source: GitHub Actions). Without it the `deploy` job of `app.yml` fails. D176 I (a): Claude switches it on with the GitHub CLI after the user's yes at that time.

Review pass (separate Opus agent). Fixed after it: the worker's load errors now reject waiting requests; `onNeedReload` set explicitly (criterion 59); the style script now also catches strings in mustaches and bound attributes, named colours anywhere in a value, SVG colour attributes, `<svg><title>`, and no longer misreads `>` inside an attribute; ESLint's bare-strings rule added; GSAP and the CSS hover no longer animate the same property; the GSAP guard covers fixed and sticky children; install buttons 44 px high; the back button returns through history; an unknown stored speed falls back to the default; deploy runs are not cancelled; the workflow pins Python 3.12; weak tests made exact (the "Nadaljuj" line, the precache patterns, the install prompt). Left as is: the `.ts` sources are not scanned for visible strings (texts come from `t()` by type); the build step builds a third time instead of reusing the browser-test build.

### Stages (a) and (d), the binding with the bots: criteria 1 to 3 and 5 to 11

Built as one crate, since the WASM tools and the bots were both ready: `src/app/engine-wasm` (`tarok-wasm` 0.1.0, its `Cargo.lock`, README), `scripts/build-wasm.mjs`, the worker now loads the module, `tests/unit/wasm.test.ts`, and the Rust steps in `app.yml`. Tests: 26 native tests (`tests/binding.rs`), 2 golden tests (`tests/golden.rs`), 9 Node tests on the built module (`tests/unit/wasm.test.ts`; 71 Vitest tests in all). The browser tests (18 runs) pass with the real module in the worker. `cargo fmt --check`, clippy with `-D warnings` (native and wasm32) report nothing. No file under `src/engine` or `src/bots` changed (`git status` shows none).

| # | Result |
|---|---|
| 1 | Met. `tarok-wasm` depends on `tarok-engine` and `tarok-bots` by path, both `default-features = false`, and on `wasm-bindgen = "=0.2.130"`. Builds for `wasm32-unknown-unknown` on Rust 1.94.1 (GNU) with `wasm-bindgen` 0.2.130, `--target web`, no wasm-pack. `#![forbid(unsafe_code)]`. |
| 2 | Met. Exported (JavaScript names): `Table(sessionSeed: bigint, deal: bigint, dealer, radelci: Uint8Array, levels: [3 names])` with `view()`, `legal()`, `toAct()`, `apply(slot)`, `botStep()`, `isOver()`, `actions()`, `result()`; `Session(seed: bigint, level)` with the same deal methods plus `info()`, `nextDeal()`, `end()`, `snapshot()` and `Session.restore(json)`; `RawGame` (parity only); `engineVersion()`, `bindingVersion()`. Views, results and snapshots cross as JSON strings. A restore replays the deal: the user's slots as stored, the bots' by asking the bots again, which must take the stored action (else `NotTheBotsAction`). Tested on 80 deals stopped at varied points, both levels: same view, same legal set, then the same further bot actions and entries. |
| 3 | Met. Actions are the 160 slots of `encoding.md` section 5. An illegal slot, a slot out of range, or a slot sent while a bot is to act throws and changes nothing (native and in the WASM build under Node). Numbers cross as JavaScript numbers and are checked whole and in range first, so 65536, −1, 1.5 or a seat 258 throw instead of wrapping onto another value. |
| 5 | Met. The view is built only from `game.public()` and `game.private(user)`. Swap test, natively on 1,000 seeded deals: at every user decision, three new layouts of the unseen cards (the other seats' unplayed cards and the talon cards the user has not seen; each seat keeps its count, its played cards and its discards) replay the same history; 13,674 views compared, 13,621 with other hidden cards; all equal. A direct test beside it, on 1,000 deals at every decision (31,288 views, 2,534 with a bot declarer's secret discards): no card of another hand, no secret discard and no unseen talon card appears anywhere in the view. Checked by hand: seat 1's hand put into the view fails the swap test; the declarer's discards put into the view fail the direct test. Also tested: no talon in berač, solo brez and valat; own discards only for the declarer. |
| 6 | Met. Seats 1 to 3 are played by `BotKind::make` of their level: "Naključni" `silent-random` (D180 J a), "Pravila" `rule-v0`; key (session seed, deal number, seat, letter A); `BotView::new(public, private(seat), legal)` as in the arena. Test: 60 deals where bots made by hand the arena's way choose the same slot at every bot decision. A bot action outside the legal set is refused (`BotIllegal`) and changes nothing, as in the arena; tested with a stub bot that always passes. |
| 7 | Met. Same seed, dealer, levels and user actions give the same actions and entries natively (test) and in the WASM build: the 400 bot deals of criterion 8 compare every action. |
| 8 | Met. `tests/golden.rs` plays and writes `tests/golden/parity.json` (303,819 bytes); `wasm.test.ts` plays the same deals in the WASM build under Node with the same SplitMix64 picker and FNV-1a digests. 1,000 deals with seeded random choices at all four seats: the digest of every legal set, the chosen slots, the entries and the 10 score parts of every seat agree. Random play at all seats is almost always a valat, so a quarter of the deals choose only pass or klop in the bidding and a quarter only pass to ena and "done" in the round of announcements. The set holds 251 klop deals, 92 with trula, 52 kralji, 28 kralj ultimo, 8 pagat ultimo, 11 valat, 49 mondfang, 13 with the radelc part, radelci at the start in about half. Then 200 deals with three rule bots and 200 with three `silent-random` bots: every action, the user's legal sets and the entries agree. |
| 9 | Met. `result().record` is the JSON record of D59 (`Record::of_game` with the deal's seed). Natively on 60 deals it replays to the same entries; `engine_version` is the engine's (0.4.0); in Node its decisions equal the deal's actions. |
| 10 | Met. The session lives in the crate: totals, radelci after each deal from the engine's `radelci_after`, the first dealer from the seed and then one seat per deal, "Naslednja igra" only after a finished deal, "Končaj sejo" settles each leftover radelc at −70 (D88). Test: a session of three deals (seed found by search, `Level::Random`) that ends with radelci left; totals, radelci and the settlement are recomputed from the engine's scores (the session is found by a search over seeds, not written by hand). "Končaj sejo" drops an unfinished deal; an ended session refuses every action. Snapshot round trip mid-session. A snapshot of a made-up engine version restores when its deal replays, and gives `OtherEngine` with both versions when it does not (D135). A snapshot whose radelci, dealer or deal number do not follow from its rows is refused. |
| 11 | Reported. `.wasm`: 300,906 bytes, 110,319 bytes gzipped (level 9). In Node 24 on this PC, 1,000 deals with three rule bots and the user by the picker: 31,314 rule-bot decisions, median about 0.001 ms (the timer's step), largest 0.031 ms; a whole deal median 0.066 ms, largest 0.29 ms. |

Criterion 4 (the enabled controls equal the legal slots on 300 positions) is a table test of stage (e). The worker now asks the module for the engine version; the build-time stand-in of stage (c) is removed. The precache now holds the `.wasm`: 28 files, 700.3 KiB.

`app.yml` gains: Rust 1.94.1 with the wasm32 target, `wasm-bindgen-cli` 0.2.130 (cached), fmt, clippy (native and wasm32), `cargo test --locked` of the crate (the dev profile, opt-level 2, overflow checks on), the WASM build before lint and the type check (the type check reads the module's types), and the path filter `src/bots/**`, because the binding compiles the bots in. The order of criterion 60 is kept otherwise.

For the main session: reading 1 puts the two install commands into the root README in cmd syntax (a main-session file). They are in `src/app/engine-wasm/README.md`.

Review pass (separate Opus agent). It confirmed: the view reads only the public and own private views; `user_is_partner` is the seat's own knowledge; the replay asks the bots again; the bot key and `BotView` match the arena; the golden comparison is real on both sides; nothing under `src/engine`, `src/bots` or `src/train` changed, so the training run's module is not made stale. Fixed after it: clippy errors in the golden test (`is_multiple_of`); the swap test now also redeals the unseen talon, and the direct test covers a bot declarer's secret discards; numbers are range-checked at the boundary; an ended session refuses actions; tests added for an illegal bot action, D135, an unfinished deal at the end and tampered snapshots; the restore checks deal number, dealer and radelci; CI runs the crate's tests in the dev profile; the Node test compares the record's seed with the deal seed. Left as is: `RawGame` ships in the module. The page never uses it; it is built from a seed, like the stored snapshot (reading 4), so it exposes nothing the stored session does not already hold.

### Stage (e), Play: criteria 4 and 33 to 54

Built: the table (`src/components/table/`: status bar, seats, trick area, hand, action bar, result, session table, menu, last trick, end dialog), the card face (inlined SVG), the setup sheet's "Začni", the game modules (`src/game/`: cards, slots, seats, bubbles, result lines), the engine host behind the worker (`src/engine/host.ts`, also used in-process by the tests), the game store's bot driver, trick pause, storage and resume, IndexedDB storage (`src/lib/storage.ts`, idb-keyval), the manual test script `docs/manual-tests/019-play.md`. The binding gained one field: `DealResult.doubled` (below). Tests: 120 Vitest tests (unit, component, in-process engine), 27 + 2 native tests, 18 Playwright tests in Chromium and WebKit (36 runs). Lint, `vue-tsc`, the style check, fmt and clippy report nothing. Nothing under `src/engine`, `src/bots`, `src/train` changed.

Decision taken by the user during this stage, for `decisions.md`: **2026-12-02, T-5:** the round of announcements keeps one button per legal announcement or kontra; a tap says it at once, the buttons refresh from the engine, then "Končano" (or "Brez napovedi", slot 88) ends the turn. Not a checklist with one "Potrdi". Answer to the question "Keep that, or build a true checklist?": "Keep one-tap buttons".

| # | Result |
|---|---|
| 4 | Met. Component test on 300 positions from seeded deals (at most 60 per phase; bidding, contract choice, king call, talon, discard, round of announcements, play): the set of enabled controls' slots equals the engine's legal set at every one. While a bot is to act, no control is enabled (20 positions). Every control carries the slot it sends; the app holds no rule. |
| 33 | Met. Setup sheet: Naključni or Pravila, Pravila preselected; rules line "Default", fixed. "Začni" starts a session from `crypto.getRandomValues` (64 bits). The browser-test builds (`VITE_TEST_SEEDS=1`, set by `scripts/e2e-build.mjs` only) may read one known seed from localStorage; the Pages build has no such path. |
| 34 | Met for 10 deals: in Chromium and WebKit, 5 deals per level, every card that lands on the table sits at the seat the engine names, checked against a replay of the stored deal in the test runner. The 100 deals of the criterion are run with the sessions of criterion 63 in stage (f). Seats: user bottom, seat 1 left, 2 top, 3 right (unit test). |
| 35 | Met. Back; contract chip with the called king ("Tri · pikov kralj"); badge "Igra"; score button (the session sheet); menu with "Pravila: Default", Nastavitve and Zapusti. Leaving, by the menu, the back button or the browser's back, stops the bots; the session stays for "Nadaljuj". |
| 36 | Met. Each bot seat: level, cards left, tricks taken, its last bid or announcement as a bubble (until card play), declarer mark, partner mark only when the engine makes the partner public (tested over whole deals, also against the events: no mark before the called king is played or the round shows it), dealer and forehand marks. Discarded taroks show at the declarer's seat. |
| 37 | Met. Two rows, taroks above and suits below, each high to low (D92); legal cards full strength, others dimmed and inert. A tap lifts, a second tap or "Igraj" plays; with "Potrdi pred igranjem" off one tap plays. |
| 38 | Met. At 360 × 800 (Chromium, WebKit): no sideways scroll, each card's strip at least 25.5 px measured (26 px by layout), the index in the strip. A row of 12 is shown by the layout function: in the 344 px hand, 52 px cards step 26 px and end at 338 px (unit test); no seeded deal gave 12 cards of one kind in the browser. A row of more than 12 (the declarer holding the talon) splits in two. |
| 39 | Met. Dealer and forehand marked (forehand during the bidding). |
| 40 | Met. The ladder of the Default contracts (odprti berač and barvni valat are pinned off and not shown), only legal ones enabled, "Naprej" first; other seats' bids as bubbles; the strip says "Vsi so rekli naprej: igra se klop." when klop starts. |
| 41 | Met. Four buttons; own kings marked "tvoj"; skipped where the engine skips it. |
| 42 | Met. Packets of the contract size where the engine shows the talon; the declarer taps a packet, then taps cards into the tray (only legal discards react), "Potrdi" sends them one after another. Shown taroks at the declarer. No talon in berač, solo brez, valat. Cards in the tray are not sent until "Potrdi"; a reload drops them back into the hand. |
| 43 | Met as decided above: legal announcements and kontra levels ("Kontra · igra", "Re · trula", …) as one-tap buttons from the engine's legal set; slot 88 is "Brez napovedi", or "Končano" once something was said in this turn. In the high contracts the engine offers only the kontra on the game. |
| 44 | Met. Cards lie toward their seats; the lead is marked; at a trick's end the winning card is ringed and the trick flies to the winner (GSAP; instant with reduced motion); the pause follows the speed (400, 900 ms; at "počasi" a "Tapni za naprej" button); "Zadnji štih" shows the last trick and its winner. |
| 45 | Met. Klop: the trick's talon card lies beside it after the fourth card. Berač: no partner mark. A berač or valat that ends early ends on the table with one line ("… berač je izgubljen po 3. štihu."). The line picks its wording from the contract (berač or valat); the end itself is the engine's. |
| 46 | Met. Strip: "Štih n/12 · na vrsti: …"; no "Namig". |
| 47 | Met. The store's driver: one bot action at a time, each after the speed's delay (unit test counts the delays); the user's controls are off while a bot is to act or a trick pauses. |
| 48 | Met. Result: contract, declarer (won or lost), partner (shown after the deal only), card points per side, kontra lines with their factor, "radelc ×2" where the engine doubled a seat, the lines per seat (game, difference, each bonus silent or announced, valat, mondfang, klop) and the entry. The entry shown is the engine's; on 500 seeded deals in Node the lines of every seat add up to it. The doubling mark is the binding's `DealResult.doubled`: the deal is played again without radelci and a seat whose entry differs was doubled, so the rule stays in the engine (native test on 400 deals). |
| 49 | Met. Chromium and WebKit, 10 reloads per level (20 in all), at: the bidding, the king call, the talon, the discard, the round of announcements, a bot's turn, card play and the result sheet. After each reload and "Nadaljuj": the same hand, trick, talon, seat boxes, strip, enabled slots, score, chip and result. Each deal's actions then replay in the test runner without reloads: the bots took the same actions. A reload during a trick pause ends the pause. The test pauses the page clock, so no bot acts between the read before a reload and the reload (fixed on 2026-12-05 after one failure in WebKit on CI). |
| 50 | Met. Session sheet: one row per deal, four columns, totals, radelci as dots under the names; "Naslednja igra"; "Končaj sejo" asks first, then shows the row "radelci −70" and the final totals, stores the session as finished, "Domov". |
| 51 | Met. Klop: each seat's klop line. Valat: "Valat: drugo se ne šteje, razen izgubljenega monda." and only valat and mondfang lines (tested on 500 deals). |
| 52 | Met. Settings in localStorage (stage c). The unfinished session is written to IndexedDB after every user and bot action; finished and closed sessions are kept. A new session keeps an older unfinished one as closed. |
| 53 | Met. A stored session of a made-up engine version resumes when it replays; otherwise it is closed with "Shranjena seja je iz druge različice pogona …" and kept; the app goes on. A record that cannot be read for another reason gets its own line. |
| 54 | Met. Without storage (probe fails) the app plays and the table says "Shranjevanje ni na voljo: igra se ne shrani." |
| 22, 23, 25 (table) | Met. Carbon status bar; card moves by GSAP on leaf elements; no sideways scroll at the three sizes during play; the table centred at 1280 px. |
| 58 (deal) | Met. Chromium and WebKit: after one online load, a whole deal is played with the network off. |

Build: JavaScript 341.5 kB (82.9 kB gzipped; the 54 cards are inlined), CSS 23.5 kB, worker 11.1 kB, `.wasm` 302.4 kB (111.7 kB gzipped); precache 28 files, 889.7 KiB.

Review pass (separate Opus agent). It confirmed: no legality in TypeScript; nothing hidden reaches the page before the deal ends. Fixed after it: the bot driver now always takes in a reply the worker sent, also after a stop, and a failed step falls back to the worker's state (a unit test holds a reply over a stop); "radelc ×2" came from a rule written in TypeScript, and was wrong for partners and klop: replaced by the engine-derived `doubled`; the partner-mark test walks whole deals; leaving by the browser's back button stops the bots; the test seed hook works only in test builds and cannot fail without storage; the reload test reaches bot turns and the result sheet and compares seat boxes; the entry shown is the engine's; "Končano" only after the user spoke in this turn; separate notices for another engine version and an unreadable record; 44 px score button and tray cards, a real button for "Tapni za naprej", the end dialog modal with focus. Left for stage (f): the 100 deals of criterion 34 (with criterion 63) and the bid bubbles in that check.

### Stage (f), checks: criteria 34 (100 deals) and 61 to 66

Built: `scripts/choose-sessions.mjs` and `tests/e2e/sessions.json` (the 20 sessions), `tests/e2e/sessions.spec.ts`, `scripts/make-positions.mjs` and `tests/unit/positions.json` (15 stored positions), `tests/unit/states.test.ts`, `scripts/check-tests.mjs` (the check of the tests), `scripts/measure.mjs`, the manual test script `docs/manual-tests/019-play.md`. Two UI fixes found by these tests: a bot's call that starts the play at once (a forehand's klop) now shows as a bubble until the first card; the valat note shows also for valat as the contract (scored in the game part).

| # | Result |
|---|---|
| 34 | Met over 100 deals (with criterion 63), Chromium and WebKit: every played card (2,768 in all) is seen on the table, at the seat the engine names (a replay in the test runner), with the matching place class and lying toward its seat by its position on screen; every bot's last bid, king call, announcement or kontra is its bubble. |
| 61 | Met (2026-12-04). The user ran `docs/manual-tests/019-play.md` on the phone at the Pages address and reported: "I tested on the phone and confirm 019 as expected". The Android, Chrome and app versions were not reported. |
| 62 | Reported, on the Pages build of d550b88 (Playwright's Chromium, `scripts/measure.mjs`). Until the engine answers, the page loads 88 KiB of shell (HTML, JS with the 54 cards inlined, CSS, manifest) and 120 KiB of fonts, as sent; the engine worker fetches the `.wasm` (111 KiB as sent). The whole precache: 28 files, 445 KiB as sent (shell 91, `.wasm` 111, fonts 198, icons 45), 914 KiB unpacked. First load on simulated slow 4G (150 ms, 1.6 Mbit/s) with the page's CPU ×4: Home band at 1.85 s, the engine's answer at 2.66 s, "Začni" usable at 2.73 s (without throttling 0.63, 0.83, 1.11 s); the worker's CPU is not slowed by this method. Lighthouse 13.6.0, mobile, simulated throttling with CPU ×4: performance 98, accessibility 100, best practices 100; first contentful paint 1.2 s, largest contentful paint 1.2 s, total blocking time 50 ms, layout shift 0.092, interactive 1.9 s, 323 KiB. G14 (15 MB, 5 s) is measured when the weights exist. |
| 63 | Met in Chromium (1.2 min) and WebKit (37.7 min). 20 sessions of 5 deals at 360 × 800, 10 at Pravila and 10 at Naključni, chosen outside the browser by `scripts/choose-sessions.mjs` with the module under Node. The user's choices are a SplitMix64 picker over the enabled controls in rising slot order (equal to the legal slots, criterion 4); in the discard it takes one card at a time, as the tray does. Every deal reaches SC-05 with the engine's entries, and every action of every deal equals the outside run. The set holds 7 deals of dve or ena with a called king, 1 klop, 15 deals where the user takes a talon packet; contracts: klop 1, dve 3, ena 4, solo tri 3, solo ena 9, berač 10, solo brez 30, valat 40 (random choices bid high). Each deal waits on a time limit, not a count of rounds: a first WebKit run, on a machine busy with the check of the tests, gave up on 3 sessions while the worker's replies were slow. |
| 64 | Met. `states.test.ts`, 14 tests on 15 positions restored through the engine from stored snapshots: T-1 (12 cards, dealer and forehand), T-2 (the ladder; each other seat's bubble text from the events), T-3 (four kings, own marked), T-4 talon (packets of the contract size) and discard (tray, "Potrdi" at the count, kings and trula not choosable), T-5 (legal announcements and kontras, "Brez napovedi"), T-6 (cards at their seats, lead, dimming), T-7 (winner during the pause, last trick), T-8 (SC-05 with the engine's entries), klop before the first card (the forehand's "Klop" bubble) and with a gift, berač (no partner, no talon), berač ending early (the line), valat (no talon; the note). The positions come from a script whose user choices are steered by hand (pass, bid tri, bid berač, bid valat). |
| 65 | Met locally: `cargo fmt --check`, clippy with `-D warnings` (native and wasm32) and `cargo test` for the binding; `#![forbid(unsafe_code)]`; ESLint and `vue-tsc` report nothing; `python tools/check_skeleton.py` 10 of 10. On GitHub: the deploys of 071e2e7 and d550b88 ran green; the main session checks the `ci`, `engine`, `train` and `app` workflows after the push of this stage. |
| 66 | See the table below. |

Criterion 66, the check of the tests (`scripts/check-tests.mjs`, run on 2026-12-02): each wrong behaviour is put into the code alone; the test first passes on the code as it is, then must fail by its own name (a compile error, a timeout or a missing file does not count); the file is put back after each, also on Ctrl+C. 20 of 20 are caught.

| # | Wrong behaviour | Test | Result |
|---|---|---|---|
| 1 | A hidden card in the view: seat 1's hand as a shown hand | binding.rs c05_views_do_not_depend_on_hidden_cards (5) | fails |
| 2 | The talon shown before the engine shows it (also in berač) | binding.rs c05_no_talon_in_berac_solo_brez_and_valat (5) | fails |
| 3 | A radelc not settled at the end of the session | binding.rs c10_three_deals_end_with_radelci_settled (10) | fails |
| 4 | A replay that does not check the bots' actions | binding.rs c02_replay_refuses_actions_the_bots_did_not_take (2) | fails |
| 5 | A slot number wrapped at the boundary (65536 read as 0) | wasm.test.ts "a number the boundary would cut down is refused" (3) | fails |
| 6 | An illegal bid enabled | table.test.ts "on 300 positions from seeded deals" (4) | fails |
| 7 | Seats drawn counterclockwise | game.test.ts "user at the bottom, then left, top, right" (34) | fails |
| 8 | Illegal cards not dimmed | table.test.ts "two rows, taroks above … dimmed" (37) | fails |
| 9 | "Potrdi pred igranjem" ignored: one tap always plays | table.test.ts "a tap lifts, a second tap plays" (37) | fails |
| 10 | The mondfang line left out of the result | result.test.ts "500 deals, both levels" (48) | fails |
| 11 | A second kontra shown as "Kontra" again | game.test.ts "a second kontra on the same target is Re" (36) | fails |
| 12 | The bots act without the speed's delay | session.test.ts "each bot step waits for the bot delay" (47) | fails |
| 13 | The session not written after an action | session.test.ts "each action leaves the store holding the latest snapshot" (52) | fails |
| 14 | A session not restored ("Nadaljuj" does nothing) | session.test.ts "two stores, one restored from the other's storage" (49) | fails |
| 15 | A session of another engine closed without a notice | session.test.ts "otherwise it is closed with a one-line notice" (53) | fails |
| 16 | The partner mark shown before the partner is public | table.test.ts "the partner mark shows only once the engine makes the partner public" (36) | fails |
| 17 | Suit cards sorted low to high | game.test.ts "two rows, taroks above and suits below, sorted" (37) | fails |
| 18 | "Potrdi pred igranjem" off by default | settings.test.ts "switches Potrdi pred igranjem" (55) | fails |
| 19 | Colour literals let through the style check | style.test.ts "finds hex, rgb, hsl and named colours" (19) | fails |
| 20 | Card ranks swapped (dama and kaval) | test_cards.py Criterion14Marks and the --check of criterion 13 | fails |


Review pass (separate Opus agent). It found no blocking faults. Fixed after it: criterion 63 now compares every action of every deal with the outside run, not only the entries, and the session set holds ten sessions per level with fewer short valats; criterion 34 checks that every played card was seen and lies toward its seat by its position on screen; the check of the tests runs a baseline first and requires the named test to fail; the measurements count the precache from the service worker's list and record the time to a usable "Začni"; the state tests check the trula, the places of the trick cards, the dimming and the bubble texts; a test for the klop bubble before the first card.

For the main session: the browser tests now take about 40 minutes in WebKit (the 20 sessions), about 2 minutes in Chromium. `app.yml` runs them all on every push that touches the app; a run on GitHub has not been timed yet.

**Added 2026-12-15: who may start the bots.** "Začni", a move, "Nadaljuj" and "Naslednja igra" wait for the engine or the storage and then start the bots. If the user left in between, the bots played on alone. The store now knows whether the table's page is open (`seated`), and the bots start only then. A first version of this fix could leave them silent with the user at the table; the review and CI both caught it. Tests: "leaving the table and coming back while a step is under way" in `tests/unit/net-store.test.ts`.
