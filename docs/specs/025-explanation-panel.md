# 025 — The explanation panel, layers 1 and 2

Status: **approved** (2026-12-12, D284). All open points as recommended. **Built** on 2026-12-15 (Results). Batch 65 C and D are answered as built (D305). Open: the user's check on the phone (criterion 21). Any check run is asked separately (D208).

Amended on 2026-12-22 (D365): in card play the panel shows no points per move (column of layer 2) and none of T5, T6 and T7. The certainty, T9, the parts and the measured errors stay.

Tool and model: Claude Code, side session of the main session, claude-opus-5-5 (D152).

## Goal

The app explains a decision with the network's own signals. In Play, a "Namig" button shows what the agent would do at the user's decision, and why, in two layers. After the deal, the same panel opens on any decision of the deal review. Every sentence is a template bound to a signal and a threshold. A test renders 500 decisions and finds every clause backed by its signal (G13).

## Why

- D16: explanations start with intrinsic signals through threshold-bound templates. No LLM narration, ever.
- D33 and D80: the explanation panel (SC-04) with its default and tap layers is T0.
- D196 and D261: 025 comes after spec 036 and before 026. D242 and D266: the T0 product goes on beside the agent work.
- D94: during a deal the app explains only the user's seat. Hints are off by default. "Namig" gives one and marks the deal "s pomočjo". Other seats are explained only after the deal.
- Spec 024 measured what `tarok-c1`'s signals can carry. The partner head is good (G8 met). The card-location head is weak (G9 not met, D202). Q overrates actions with π under 1% by about 58 points. Small Q gaps between reasonable actions are mostly noise.
- D267 and D268: the final agent goes into the app between 5 and 7 Jan. It may read encoding version 2. The app must read version 2 before then, and no spec owns that yet.
- Specs 026 to 029 reuse this panel.

## What exists (checked in the code, 2026-12-12)

- `src/bots/src/net.rs`: `Model`, `SeatAgent`, `pack`. One output array of 550 floats: logits (160, −inf at illegal slots), q (160), value (10 score parts), partner (4), cards (54 × 4). `NetBot::outputs` returns outputs in real slots and cards. For a version 2 network it maps them back from the seat's canonical suit order. `choose` takes the most likely action in every phase at T = 0, and before card play at every T (`Tempered(_)`).
- Spec 020's measurement (Node, the PC): the cached step takes 5.4 ms (median). The whole-prefix pass takes 223 ms at 128 tokens.
- `src/app/engine-wasm/src/wasm.rs`: `NetModel` refuses every encoding version other than 1. `session.rs`: the bots act through `NetMaker`; the user's seat has no agent. `review.rs` rebuilds the review of spec 023 from the record. Its events carry no record index; hidden discards and "done" in the announcements are not events.
- `src/app/src/engine/`: the page talks to a worker by messages. `model.ts` names `models/tarok-c1` and is imported by the worker. `src/game/strength.ts` also imports `models/tarok-c1/strength.json`.
- `src/app/src/components/table/TableView.vue`: the strip shows status text only. `ActionBar.vue` sends a whole discard set in one act; each announcement or kontra is one act. `DealReviewSections.vue` lists the announcements, the bidding, the talon, every trick and the four hands.
- `src/app/src/game/slots.ts`: `slotLabel` names action slots. 144 of the 160 slots are actions (`Action::from_slot`).
- `src/train/tarok_train/ppo.py`, `possible_partners`: which seats can still be a seat's one teammate, from the state alone. It exists only in Python.
- `src/train/tarok_train/signals.py` refuses weights of an encoding version other than 1.
- `models/tarok-c1/signals.json` (spec 024): the weights' SHA-256, G8 per role (decisions after the king call, called partner not yet public, the partner's own not counted), G10's mean absolute error per phase. `models/tarok-c2` has no signals file. The app plays `tarok-c1` (D227).
- `docs/encoding.md`: the partner head has four classes, the three other seats relative to the observer and "none". Q and the value parts are a reward, (own entry − mean of the other three) / 50. Value part 9 (radelc) holds a training-only +70 for a cancelled radelc. Each discard card is its own decision.
- Spec 036 (draft, built before 025 by D261) brings rule toggles into the records, the bots and the app.
- Tests: Vitest in Node with the WASM module, Playwright on the built app, `cargo test` for the WASM crate and `tarok-bots`.

## Readings (Claude's, to be confirmed)

1. **Unit.** Every number is in relative points: Q or a value part × 50. That is the seat's entry minus the mean of the other three, the unit of spec 024 and of the strength line (spec 022). Whole numbers, labelled "točke glede na povprečje ostalih treh" (open point K).
2. **The policy shown.** π is the softmax over the legal logits at T = 1, as trained and as spec 024 measured it. The level's temperature (D218) does not change the panel.
3. **The agent's choice** is `most_likely` on the legal logits, in the network's own order, as `NetBot` chooses. Ties then match the bot (open point B).
4. **Value parts belong to the deal, not to the action.** The value head estimates the ten parts of the deal's final result, from this position, under the agent's own play. The panel says so. Part 9 is training-only and not shown. A model trained with the failed-claim penalty (D210) carries it in its announcement parts; the final agent's spec words that line.
5. **Facts are not beliefs.** What follows from the user's view is shown as a fact, apart from the network's guesses: taroks still out; where the pagat, mond and škis are; a partner already public. The engine supplies the facts. TypeScript only reads them, as in spec 023.
6. **One decision, one hint.** A tap on "Namig" explains the user's current decision. Acting closes the panel. Each tap counts. Discards are the exception of open point J.
7. **A cache for the user's seat.** The session gives the user's seat its own `SeatAgent`. `explain` steps it at the decision, so only the new tokens are computed. The result is deterministic and bit-for-bit equal to the whole-prefix pass.
8. **The model is data.** The panel reads the model's name, outputs and measured numbers at run time. One file names the shipped model's folder.
9. **The same inputs as the bots.** `explain` observes the seat with the same encoder call, rules included, as the net bot does after spec 036.

## Departures from SC-04 (put to the user in open point A)

- SC-04 says "numbers are in game points". Here they are relative points (reading 1, open point K).
- SC-04 shows "reward parts for the chosen card". The network has no per-action parts; the panel shows the value head's parts for the deal (reading 4).
- SC-04's layer 2 has the three cards whose swap changes the decision most. That is attribution; it waits for G11's check in spec 027.
- SC-04's belief strip includes where the pagat and mond are. The card-location head failed G9; the panel shows the counted facts instead (open point E).

## In scope

- One function in `tarok-bots` for the outputs of one decision of one seat, in real slots and cards, for encoding versions 1 and 2.
- A Rust port of `possible_partners`.
- Two worker requests: the user's live decision, and decision k of a finished deal's record.
- Record indices in the deal review, so its rows can open the panel.
- The panel, layers 1 and 2, its templates and their Slovenian text (drafted by Claude, corrected by the user, D35).
- "Namig" in Play and the "s pomočjo" mark (D94).
- "Zakaj?" in the deal review (open point F).
- The template audit G13.
- The app reading encoding version 2, if open point H is (b).

## Out of scope

- Layer 3: the contrast with the learner's move, attribution, the counterfactual, concept probes (spec 027).
- The coach, the grades and any "you lost N points" sentence (spec 026). The review panel marks the played action and states no loss.
- Lesson and Adviser modes (specs 028, 029).
- English text. The keys exist (D40).
- `signals.py` reading encoding version 2. That belongs to the spec that ships the final agent (open point I).
- Any change to the network or its training.

## The templates (draft; open point G)

Each template has an id, a signal, a condition and a text. Conditions compare unrounded values. c is the close-call threshold (open point D). "Other actions" means the other legal actions with π ≥ 1%.

| Id | Layer | Signal | Condition | Text (draft) |
|---|---|---|---|---|
| T1 | 1 | the choice (reading 3) | more than one legal action | "Agent bi {dejanje}." |
| T2 | 1 | legal set | one legal action | "Edina možnost: {dejanje}." |
| T3 | 1 | π of the choice | π ≥ 0.90 | "Agent je tu odločen: {π} %." |
| T4 | 1 | π of the choice | π < 0.50 | "Agent ni odločen: tej potezi da le {π} %." |
| — | 1 | π of the choice | 0.50 ≤ π < 0.90 | No sentence. |
| T5 | 1 | margin m = Q(choice) − max Q of the other actions | other actions exist; m ≥ c; not card play (D365) | "Po oceni agenta je to za {m} točk bolje od {dejanje2}." |
| T6 | 1 | margin m | other actions exist; −c < m < c; not card play (D365) | "Tesna odločitev: {dejanje2} je po oceni skoraj enako dobro." |
| T7 | 1 | margin m | other actions exist; m ≤ −c; not card play (D365) | "Ocena vrednosti daje prednost {dejanje2} za {−m} točk, agent pa vseeno izbere to." |
| T8 | 1 | π of the other legal actions | more than one legal action; no other action | "Drugih možnosti agent skoraj nikoli ne izbere." |
| T9 | 1 | Q(choice); MAE of the phase from the signals file | with T1 or T2 | "Pričakovani izid: {q} točk (običajna napaka ±{mae})." |
| P1 | 1 | partner head over the possible seats | the user's teammate is not known from the view; two or more seats possible | A bar per possible seat. If the top share ≥ 0.50: "Partner je najverjetneje {igralec}." (declarer) or "Soigralec je najverjetneje {igralec}." (opponent). Else: "Agent še ne ve, kdo je {partner/soigralec}." |
| P2 | 1 | the head's "none" class | the user is an opponent; P1 shown | "Igralec je morda sam: {p} %." |
| F1 | 1 | the view (fact) | the user's teammate is known | "Partner: {igralec}." or "Igralec igra sam." The called partner sees "Ti si partner." |
| F2 | 1 | the view (fact) | once the contract is fixed | "Tarokov zunaj: {n}." |
| F3 | 1 | the view (fact) | once the contract is fixed | "Pagat / mond / škis: {v tvoji roki / odigran / založen / v talonu / še zunaj}." |
| B1 | 2 | Q and π of every legal action with π ≥ 1% | always | A bar per action: its Q and its π; in card play its π only (D365). The choice is marked by a word, not by colour only. |
| B2 | 2 | π < 1% | an action under 1% | Listed last under "Redke poteze", flagged "ocena ni zanesljiva" (open point C). |
| B3 | 2 | value parts 0 to 8 | parts with |v| ≥ 1 point | "Kako agent oceni končni izid te igre, po delih:" a row per part, then the sum of the rows shown. |
| M1 | 2 | the signals file, G8 for the user's role | with P1, where G8 measured that role | "Agent ugane {partnerja/soigralca} v {acc} % primerov (merjeno na {n} igrah)." |
| M2 | 2 | the signals file, G10 for the phase | with B1 | "Ocena izida se v tej fazi v povprečju zmoti za {mae} točk." |

The thresholds 0.90, 0.50, 1% and c are Claude's. 1% follows spec 024 and D201. The texts are drafts for the user to correct (D35).

## Acceptance criteria

### The outputs of one decision

1. `tarok-bots` gets one function: a model, a seat's views and its legal set in; the 550 outputs out, in real slots and cards. It works for encoding versions 1 and 2, with the mapping of `NetBot::outputs`. It has a cached form (a `SeatAgent`) and a whole-prefix form.
2. `possible_partners` is ported to Rust from the seat's view. A parity test compares it with `ppo.py` on 1,000 recorded decisions.
3. Tests in Rust: (a) for `tarok-c1`, on every decision of three seeded deals, the cached and the whole-prefix forms are equal bit for bit, and equal to `NetBot::outputs`; (b) for a version 2 network made from `tarok-c1`'s bytes (as in `tests/suit_order.rs`), a deal and its suit-permuted twin give the same outputs after the permutation.
4. The WASM crate exports `explain`, on the live session, for the user's seat only, and `explainRecord(record, k)`, for decision k of a finished deal and the seat that took it. Both return JSON: phase, seat, legal slots, π, Q and value parts in relative points, the raw partner head and the possible seats, the action taken (record only), the facts of reading 5, and the seat's level. No card-location output (open point E).
5. The information rule, tested in `explain.rs`: two deals that differ only in the other seats' hidden cards, with the same public actions, give the same `explain` JSON. A planted fault that reads another seat's private view fails it.
6. `explain` refuses when the user's seat is not to act or the deal is over. It takes no seat argument. A test checks both refusals.
7. `explainRecord` replays the record as `review` does and refuses only a record that does not replay (D135). A test: for every user decision of three seeded deals, `explainRecord` equals what `explain` gave live.
8. The review JSON gets the record's decision index for every bid, king call, talon pick, discard, announcement, kontra and trick card it lists. A seat whose round of announcements lists nothing gets one row "brez napovedi" with the index of its first decision there.

### The worker and the model

9. `protocol.ts` and `host.ts` get `explain` and `explainRecord`. Without a loaded model both answer `noModel`. Host tests in Node cover both and the refusals.
10. One file, `src/app/src/model/shipped.ts`, names the shipped model's folder. `model.ts`, `strength.ts` and the panel import from it. A unit test fails if any other file under `src/app/src` names a model folder or `tarok-c`.
11. The worker reads the shipped model's signals file through that file. The build fails if the file is missing, lacks a field the panel uses, or names another SHA-256 than the shipped weights (open point I).
12. If open point H is (b): `NetModel` loads encoding versions 1 and 2. A Node test loads `tarok-c1`'s bytes marked as version 2. A seeded session plays a whole deal with it, and `explain` returns real cards that match the hand.

### The panel

13. `ExplainPanel.vue` shows layer 1 (T1 to T9, P1, P2, F1 to F3). "Več" opens layer 2 (B1 to B3, M1, M2) as a bottom sheet. Above 900 px the panel sits beside the table (SC-04). Layer 1 never covers the hand or the action bar.
14. Templates are functions of the explain JSON, in `src/app/src/explain/`. Each returns clauses: template id, i18n key, the values it used, its condition. The component only renders clauses.
15. Action labels extend `slotLabel` in `src/game/slots.ts`. A test checks a Slovenian label for each of the 144 action slots.
16. The agent's choice is marked where the user acts: its card in the hand, or its button in the action bar. The mark is a ring and a word, not colour only (spec 035, criterion 9).
17. The look follows spec 035: tokens only, the type scale, one primary button per screen. The style checker passes. Look tests are written from these criteria first.

### Namig in Play

18. On the user's turn, in every phase, the strip shows "Namig" once the model is loaded. Before that it shows "nalaganje modela" (D64). The panel starts closed (D94).
19. A tap opens layer 1 for the current decision. Acting closes it. The next decision needs a new tap. Discards follow open point J.
20. A deal with at least one hint is marked "s pomočjo", with the number of hints, on the result sheet and in its row of the session table. The mark is kept in the snapshot and survives a reload. An older snapshot reads as no hints.
21. Latency: `explain`'s time in the module, times 4, is at most 500 ms at p95 over a seeded deal (D189's method: the worker is not throttled, so its time is multiplied). The user checks one deal with hints on the phone, as for spec 022 criterion 33.

### After the deal (open point F)

22. In the deal review, every row of criterion 8 gets "Zakaj?". It opens the panel at that decision for the seat that took it, layers 1 and 2. The panel shows the seat's level and two lines: "Agent bi …" and "Odigrano: …". No loss is stated.
23. The review panel reads only the record. It works for earlier deals of the session (D195 B) and offline.

### The template audit (G13)

24. An audit test samples 500 decisions from seeded self-play of the shipped model, at least 30 per phase where the phase has that many. It renders layers 1 and 2 with the app's template code. A checker written apart in the test recomputes each clause from the raw explain JSON: its condition, its numbers and its i18n key. G13 is met if 100% of clauses pass. The count goes into the Results.
25. Planted faults, each caught by a named test: (a) T5's condition inverted; (b) T9 reads another action's Q; (c) P1 shown when the teammate is known; (d) an action with π under 1% shown with a number in B1; (e) T5's margin taken over an action with π under 1%; (f) a value part rendered under the chosen action's label; (g) the partner bars not renormalised over the possible seats; (h) part 9 shown. Later faults: (i), (j) of spec 040, and (k) a Q shown in card play (D365).
26. Unit tests on hand-made explain JSON, written before the code: each template on both sides of each threshold; the forced decision; klop; berač; solo; an opponent in a two-against-two game; the declarer who holds the called king; the called partner.

### Browser tests

27. Playwright on a seeded deal: "Namig" appears on the user's turn; layer 1 shows T1 and T9; the agent's card is marked; layer 2 has one bar per legal action; acting closes the panel; the result sheet shows "s pomočjo"; "Zakaj?" in the review opens the panel at another seat's trick card.

### All parts

28. `cargo test` (WASM crate and bots), `npm run build`, `test`, `lint`, `typecheck`, `check:style`, the Playwright suite, `python tools/check_skeleton.py` and `python tools/check_trailers.py` pass. A separate review pass over each part's diff before its commit. CI green after the push. Screenshots of layers 1 and 2 at 390 × 800 are sent to the user.

## Files expected to change

- `src/bots/src/net.rs` or a new module beside it (criteria 1, 2); tests in `src/bots/tests/`.
- New `src/app/engine-wasm/src/explain.rs`; changed `wasm.rs`, `session.rs`, `review.rs`, `view.rs`; tests in `engine-wasm/tests/`.
- New `src/app/src/model/shipped.ts`, `src/app/src/explain/`, `src/app/src/components/ExplainPanel.vue`.
- Changed `src/app/src/engine/` (protocol, host, worker, model, types), `src/game/strength.ts`, `src/game/slots.ts`, `src/stores/game.ts`, `TableView.vue`, `HandView.vue`, `ActionBar.vue`, `ResultView.vue`, `SessionTable.vue`, `DealReviewSections.vue`, `src/i18n/sl.ts`.
- New tests `tests/unit/explain-*.test.ts`, `tests/e2e/explain.spec.ts`.
- `docs/architecture.md`, `docs/progress.md`, `docs/planning/ai-log.md`, this spec.

## Commits

- `feat(bots): the outputs of one decision in real slots and cards` (criteria 1 to 3).
- `feat(app): explain requests and record indices` (criteria 4 to 12).
- `feat(app): the explanation panel, Namig and the review` (criteria 13 to 23, 26, 27).
- `test(app): the template audit G13` (criteria 24, 25).
- `docs(spec): spec 025 done`.

## Open points

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve criteria 1 to 28, readings 1 to 9 and the departures from SC-04? | (a) approve; (b) correct by number | (a) | They follow D16, D94 and SC-04, limited by what spec 024 measured. Each departure has its reason in the list. |
| B | What is "the agent's choice"? | (a) the most likely action by π; (b) the best action by Q | (a) | It is what the agent plays at T = 0 and before card play at every step. Spec 024: where π ≥ 0.5 and the action is not Q's best, the playouts rate it 7 points above Q's best. |
| C | Actions with π under 1% in the bars | (a) listed last, flagged, no number; (b) with number and flag; (c) not listed | (a) | Q overrates them by about 58 points (spec 024). A number misleads. Hiding them hides that the move is legal. Matches D201's flag. |
| D | The close-call threshold c | (a) 6 points; (b) 3; (c) 9 | (a) | The network's own action has a Q gap under 5.3 in 90% of decisions. From π ≥ 1% up, Q gaps exceed the playout loss by 4 to 12. Spec 026 sets the coach's thresholds on its own. |
| E | The card-location head (G9 not met) | (a) not shown; the counted facts F2, F3 instead; (b) layer 2 bars for pagat, mond, škis and the called king, with the even guess beside; (c) everywhere | (a) | It beats an even guess by 6.3%; 10% was needed. SC-04 says a layer whose check failed is not shown. A later model that meets G9 can add (b). |
| F | "Zakaj?" after the deal | (a) every decision the review lists, any seat; (b) only the user's decisions; (c) none until 026 | (a) | D94 allows other seats after the deal. One engine call serves all. The panel always explains the network, also for a seat played by `rule-v0`; it shows the seat's level and what was played. |
| G | The template texts and the thresholds 0.90 and 0.50 | (a) approve the drafts; the user corrects the wording on the screenshots (D35); (b) correct now | (a) | Text is easier to judge on the screen. A correction changes only `sl.ts`. |
| H | Encoding version 2 in the app | (a) not in 025; the panel is order-safe and tested natively; (b) 025 also lifts the app's refusal, with criterion 12 | (b) | D267 needs the app to read version 2 before the final agent goes in, and no spec owns it. A version 2 test network made from `tarok-c1`'s bytes loads in WASM, so it can be tested now. The bots already map the order. |
| I | The shipped model needs a signals file | (a) yes: the build fails without it or with another SHA-256; (b) no: M1, M2 and T9's ±mae are hidden without it | (a) | The measured numbers keep the panel honest. Verified risk: `signals.py` refuses encoding version 2. The final agent's spec must change it and run it (about 12 min on the GPU). |
| J | One hint for a discard | (a) one tap shows the agent's whole discard set, as a chain of most likely choices on a copy of the game; layer 2 explains the first card; (b) the app discards one card at a time, one hint per card | (a) | The app sends the discard set in one act today. (a) keeps that. Each card of the chain is the network's own choice after the previous one. |
| K | The unit on screen | (a) relative points, labelled "glede na povprečje ostalih treh"; (b) paper points of the user's side | (a) | Q is a relative reward. The conversion to paper points depends on the teams, which an opponent may not know. The strength line already uses (a). |

## Verified and inferred

- Checked in the code: the output layout, the version 2 mapping and `choose` in `src/bots/src/net.rs`; the version 1 refusal in `wasm.rs`; the review's events without indices; the single discard act and the one-slot announcement acts in `ActionBar.vue`; `possible_partners` in `ppo.py`; the version 1 check in `signals.py`; the imports of `models/tarok-c1` in `model.ts` and `strength.ts`; the fields of `models/tarok-c1/signals.json`; spec 020's forward-pass times.
- From spec 024's Results, not re-measured: the π < 1% bias, the Q gap percentiles, G8 and G9.
- Inferred, not measured: that the cached step keeps `explain` far under 500 ms on the phone (criterion 21 measures it); the audit's run time in CI.

## Review of the draft

A separate Opus review pass read the first draft against the code on 2026-12-12. Its 15 points are worked in:

- Latency: the whole-prefix pass would miss 500 ms on the proxy; the user's seat gets a cache (reading 7, criterion 21 with D189's real method).
- Discards are one act in the app (open point J). The review had no record indices (criterion 8).
- `possible_partners` exists only in Python (criterion 2). P1's condition uses only the view; the "none" class is shown to an opponent (P2); the called partner gets a fact (F1).
- D135 was miscited (criterion 7). SC-04's changes are listed and put to the user (open points A, K).
- Value part 9 is training-only; the heading said "from this position on" (reading 4, B3).
- Template gaps: T4's wording, the band 0.50 to 0.90, the "other actions" condition, unrounded comparisons, F2 and F3 in klop and solo, F3's states, ties in the choice.
- `strength.ts` also names the model (criterion 10). Test sizes and places (criteria 3, 5, 7, 25). Open point H's reason was wrong; the recommendation is now (b).
- Spec 036 comes first (reading 9). Labels extend `slotLabel` (criterion 15). M1 reads its numbers from the file and shows only for measured roles.

## Results

### Engine half (criteria 1 to 12)

Built 2026-12-15 on the branch `spec-025-engine`, in two commits. The panel (criteria 13 to 28) is not part of it.

| Criterion | Test | Result |
|---|---|---|
| 1 | `src/bots/tests/one_decision.rs`, all three tests; the suites `net_bot`, `suit_order`, `rules` | met. `OneDecision::cached` and `OneDecision::whole`. `NetBot` now acts from `OneDecision`; its older tests pass unchanged |
| 2 | `c02_possible_partners_equals_ppo_on_recorded_decisions`; `src/train/tests/test_spec025.py` | met. 1,530 decisions of 24 deals. The pytest writes the fixture from `ppo.possible_partners` and checks that it still holds |
| 3a | `c03a_the_cached_and_the_whole_form_are_equal_bit_for_bit` | met. All seven phases, over 150 decisions; also equal to the plain forward pass and to a cache that skips decisions |
| 3b | `c03b_a_version_2_network_answers_a_permuted_deal_the_same_way` | met. Two planted faults failed it and were removed: the outputs not put back to real slots, and the choice not put back |
| 4 | `engine-wasm/tests/explain.rs`, the four `c04_` tests; `tests/unit/explain-engine.test.ts`, "criterion 4" | met. The Node test checks the real JSON against the TypeScript type, key by key, in all seven phases |
| 5 | `c05_explain_does_not_depend_on_hidden_cards` | met. All seven phases. Two planted faults failed it and were removed: the facts read from the next seat's private view, and "alone" read from the whole deal. The pair keeps a bot declarer's hidden discards and the unseen talon where they are; that `explain.rs` reads only a `BotView` covers those |
| 6 | `c06_explain_refuses_when_the_user_is_not_to_act_or_the_deal_is_over`; the host test of criterion 9 | met |
| 7 | the five `c07_` tests | met. Three deals at the level "net", one of them under the rules of the preset `taroknet`. At the bots' seats the choice equals what the bot played. Also a deal with radelci, and hints at some decisions only |
| 8 | `c08_the_review_names_the_decision_of_every_row`; the Node test "criterion 8" | met for the JSON, on 120 deals. The row "brez napovedi" itself is drawn with the panel |
| 9 | the four Node tests "criterion 9" | met |
| 10 | `tests/unit/shipped-model.test.ts`, "criterion 10" | met |
| 11 | the same file, "criterion 11"; a real `vite build` with a field of `signals.json` renamed | met. The build stopped with "signals.json lacks g10.q_taken.per_phase.king call". The file was put back |
| 12 | the two Node tests "criterion 12" | met |

#### Choices made while building

The spec did not settle these. Each is open to correction.

1. **One code path.** `NetBot` acts from `OneDecision`, so the bot and the panel cannot drift apart. The spec asked only for equal outputs.
2. **The level of a bot's seat.** A record does not hold it. `explainRecord` takes an optional `level`; the caller has it from the session. Without it `level` is null. Seat 0 is always `user`.
3. **The choice** is taken at T = 0 whatever the level's temperature (readings 2 and 3). A bot at "Srednje" or "Lažje" can therefore have played another card than `choice`; `taken` has it.
4. **Slots 10 and 89.** Under rules that make them legal, a network not trained with the switch never takes them. They are listed with π 0 and `choosable: false`; their Q means nothing.
5. **π sums to 1 over the actions the network chooses from.** The cards of the discard chain each have their own π, after the cards before.
6. **The discard chain** holds the discards still to make. After a first discard it starts from there. It runs on a copy of the game; a tarok laid down on the copy is removed from the cache again, with a test.
7. **The partner head** is given raw, and as a softmax over all four classes. The shares over the possible seats are left to the panel, as the template states them.
8. **`possible`** is exactly `ppo.possible_partners`, as G8 was measured. It does not drop a seat that a kontra showed to be an opponent (D150). `sides` holds that knowledge. See the first point under "For the user".
9. **The teammate** has five cases: not fixed, no teams (klop), alone, a seat, hidden. `public` says whether all four seats know it. The declarer who holds the called king is alone and only the declarer knows. An opponent knows the other opponent once the partner is public, or once a kontra showed that seat.
10. **"Taroks out"** counts every tarok the seat cannot place: the other hands, the talon not yet shown, and talon cards another seat took. In a contract without an open talon the hidden talon counts as out. Cards given to tricks in klop count as "talon".
11. **An open hand** (odprti berač) stays "out" in the facts: the cards can still come. This follows D302.
12. **Extra fields**: `declarer`, `contract` and `kontra` (a kontra's label needs its level), `role`, `sides`.
13. **Refusals.** `explain` also refuses once the session has ended. `noModel` is checked before `noSession`. A decision index outside the record is refused.
14. **Review indices** are a separate object, `decisions`, beside the rows. The older fields did not change. Klop has no round of announcements, so `silent` is empty there.
15. **Signals.** The worker sends the page a short extract (`ModelInfo.signals`): G8 per role with its decisions and deals, G10's error per phase. A role that was not measured is null. The game store does not keep it yet; the panel's part adds that.
16. **The build check** is a Vite plugin (`src/app/shipped-check.ts`) that runs in builds only. It also stops when `shipped.ts` names two model folders.
17. **Version 2.** `NetModel` got `encodingVersion()`. Its low-level calls `prefix` and `SeatAgent.step` stay in the network's own suit order, as the golden check needs.
18. **Docs.** `docs/encoding.md` section 9a and `docs/architecture.md` now say that the app reads both versions.

#### For the user

- **P1 and a kontra.** After an opponent says kontra, all know that seat is an opponent. `possible` still lists it for the declarer. Proposal: the panel leaves out seats that `sides` shows on the other side. M1's accuracy was measured without that.
- **P2 has no trained signal.** The partner head's "none" class was never a training target (`ppo.partner_loss` skips it). Measured on opponents' card plays in 600 `rule-v0` deals, partner not public: mean 9e-9 over 1,066 decisions with a partner, 1e-9 over 7 decisions with the declarer truly alone. "Igralec je morda sam: {p} %" would always say 0 %. Proposal: drop P2.
- **`tarok_env` must be rebuilt** after the merge: its fingerprint counts `src/bots`.
- **Another shipped model** needs `strength.json` and `signals.json` in its folder; `tarok-c2` and `tarok-c3` have neither. `scripts/check-precache.mjs` and some tests also name `tarok-c1`; they are outside criterion 10.

### Panel half (criteria 13 to 28)

Built 2026-12-15 on the same branch, after merging spec 037's app part.

| Criterion | Evidence | Result |
|---|---|---|
| 13 | `tests/unit/explain-panel.test.ts`; `tests/e2e/explain.spec.ts`, on 390 × 800 and above 900 px | met. On a phone the panel lies over the other seats and the trick. The hand and the action bar stay free |
| 14, 26 | `src/app/src/explain/clauses.ts`; `tests/unit/explain-templates.test.ts` (47 tests) | met, with one difference: a clause returns its id, key, values and the unrounded numbers behind it. Its condition is in the function, not in the returned object |
| 15 | the label test for all 144 slots | met |
| 16 | the panel tests on the hand, the packets and the action bar | met. A ring and the word "agent" |
| 17 | `check:style`; `tests/unit/look.test.ts`; a look test on the panel's ground and text colour | met |
| 18, 19 | the panel tests; the browser test | met |
| 20 | `c20_hints_are_counted_by_decision_and_survive_a_restore`; the browser test with a reload | met |
| 21 | `tests/unit/explain-audit.test.ts`, "criterion 21" | met on this PC. Times 4, p95: 18 ms with a hint at every decision, 19 ms for one hint alone with two cards left. Without the warm step below that one took 892 ms. The warm step itself takes 128 ms. **The check on the user's phone is open** |
| 22, 23 | the panel tests; the browser test "Zakaj?"; the raise to barvni valat has its own row and opens | met. A second reading by the reviewer: 7,343 buttons over 238 deals each opened the decision their row names |
| 24 | `explain-audit.test.ts` | **G13 met**: 500 decisions, 10,450 clauses, 0 without their signal. Bidding 90, contract choice 30, king call 30, talon pick 30, discard 90, announcements 90, card play 140. Every template came up |
| 25 | the same file, eight named tests (eleven since D365) | met, all eight caught |
| 27 | `tests/e2e/explain.spec.ts`, four tests in Chromium and WebKit | met |
| 28 | the whole browser suite, 57 min: 106 passed, 2 skipped. The bots' suite and clippy pass. `pytest` in CI's selection: 600 passed, 3 failed. The three name every config and did not know spec 037's new one; fixed (`e78c7e4`). The tests marked `slow` and `machine` were not run again. The browser suite ran before the two download fixes below; on 15 Dec the whole suite ran again: 108 passed, 2 skipped, here on the build before the last small fix (`c224855`) and in CI with it. Unit suite, type check, lint, style and the repo checks pass. CI on `main` (`deed01d`): all seven workflows green | met |

Screenshots: `docs/design/app-025/`.

#### The review pass

A separate Opus pass read the panel's diff and ran probes. It found no leak and no threshold that differs from the table. It found these faults, all fixed:

- Tapping "Namig" cleared the discard tray and dropped a lifted card. The cause was an older watcher that fired on every state. The same watcher also kept the button at "Brez napovedi" after an announcement.
- The first hint late in a deal read the whole deal at once. Now the worker reads the deal ahead at each of the user's turns (request `warm`). Nothing is shown and no hint is counted.
- A discard whose first card is forced said "Edina možnost" and named one card of three.
- "Zakaj?" stayed open into the next deal.
- The focus was lost when the panel opened; a marked packet did not say "agent" to a screen reader.
- The row "brez napovedi" read wrong after the user had already announced something.

**Found beside it: the agent sometimes did not load on a first visit in Chromium** ("model ni na voljo"). The engine worker and the service worker download the weights at the same time, and the browser's cache refuses one of them. On this busy PC it hit 13 of 100 first visits. It is probably also why `main`'s CI failed once. The worker now tries once more (`75a17fd`). The review of that fix showed that the service worker can lose the race too; its install then fails and the app is not there offline until a later visit. So the service worker now starts only after the agent has loaded. In 100 starts after that there was no collision, and both were there every time.

Not changed: an app version from before this spec refuses a stored session that holds hints. That needs a device that goes back to an older version.

#### Choices made while building

19. **P2 is left out and P1 leaves out seats that a kontra showed as opponents**, as proposed under "For the user". Both are confirmed (D305).
20. **Hints are counted per decision.** Asking twice at one decision counts once.
21. **A discard of more than one card gets an extra line**, D1: "Ocene spodaj veljajo za prvo karto: …". The numbers belong to the first card only.
22. **Layer 2 lists rare moves without a bar.** Criterion 27 says one bar per legal action; open point C says no number under 1%. The list follows C.
23. **Sentences with a colon** ("Agent bi igral: pik kralj") keep the card in the nominative, so no template needs Slovenian cases.
24. **"Zakaj?" stands under every trick card**, not once per trick.
25. **If the model failed to load** there is neither "Namig" nor "Zakaj?".
26. **The strip says "s pomočjo · namigov: n"** on the result sheet and in the session table.
