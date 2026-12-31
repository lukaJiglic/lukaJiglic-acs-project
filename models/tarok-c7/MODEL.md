# tarok-c7

`tarok-c6` with a second network that guesses the hidden cards (specs 044 and 046). Put together on 2026-12-31. The playing network is that of `tarok-c6`, the same file, exported by `python -m tarok_train.export` on 2026-12-22 (spec 020, criterion 39). New are `belief.safetensors` and the way the search deals its hands.

**Not released yet** (2026-12-31): the app plays `tarok-c6` until the user says so. This line goes at the release.

**How the app plays it**: the suit of the called king is read as pik. At the step "Težko" the cards are chosen by a search (spec 040): 128 hands of the other players are dealt, each legal card is played on each hand, and `rule-v0` ends the deal. The hands are dealt straight from the guess of the belief network, each filling with its exact chance (`exact-0.67-128-2`, spec 046; power 0.67). In klop and berač 128 even hands are used, as before. If `belief.safetensors` does not load, the search is that of `tarok-c6` (`likely-512-0.5`). Before the first card, and at the steps "Srednje" and "Lažje", it plays as `tarok-c6`.

**The coach keeps the old estimates of bids** (D351), as with `tarok-c6`.

## Weights

- Network: transformer (width 256, layers 4, heads 4, feed_forward 1024); 3,767,590 parameters.
- File: `model.safetensors`, f16, 7,541,644 bytes, SHA-256 `983dde41d28d2a8b6bff7f666c93d0dd0332d33a93f5a4a4f379cc26dfd31428`. The same bytes as `models/tarok-c6/model.safetensors`.
- Format: safetensors, metadata `format` = tarok-weights, version 1 (spec 020, criterion 2).

## The belief network

- File: `belief.safetensors`, 3,324,184 bytes, SHA-256 `6703c11749fc3312d41f815e3f8de993284a7594fd243005afb1012ac153dc3a`. 8 bits a weight: each matrix as whole numbers from -127 to 127 with one f32 scale per row, the rest in f32 (`python -m tarok_train.belief pack`).
- Network: one row per card, form "cards" (spec 044, part 2): transformer, width 256, layers 4, heads 8, feed_forward 1024; 3,232,772 weights.
- Run: `s044-large/cards-46`, config `src/train/configs/belief/s044-cards-large.toml`, seed 46, 200,000 deals of the engine, eight passes, 2026-12-28 and 29. It was stopped at step 6,500 of 25,000 and went on with an empty optimiser.
- The guess on 10,000 held-back deals: 0.219 bits saved per hidden card against an even guess (0.217 to 0.221); the output of `tarok-c5`, which `tarok-c6` shares, saves 0.075. Brier 16.1% better than an even guess, against 7.8%. On 1,997 deals with a player that is in no training deal: 0.111 (0.105 to 0.118) and 10.9%.
- Packed against full precision, 300 deals: the same guess (at the power the app uses the difference is under 0.0001 bits).

## Source

- Checkpoint: `main.safetensors` in `s043-r2/weights`, SHA-256 `6989b919a66ee9a0e40c60e4f0ca6844c96d2f863c6f56a1772b9e7ae0f9a897`.
- Config file: `s043-r2`.
- Engine version 0.6.0, encoding version 1, module fingerprint `None`.
- Rules (spec 036): trained `S6=b,S14=ab,S15=ab,S18=ab,S22=ab,S25=ab,S26=ab,S28=ab,S29=ab,S31=ab,S32=abc,S33=ab,S40=ab,S41=a`; measured `S6=b,S14=ab,S15=a,S18=ab,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=ab,S41=a`.
- Only the 13 bid rows of the policy differ from the weight file the run started from, SHA-256 `dbf099fc6e4e851695b282bac84a19d1edef73289fe9ce25e768c362083022a1` (spec 043). That file is the network of round 1 (`s043-r1`). Every other tensor equals `models/tarok-c5/model.safetensors`.
- `S41=a` is the list of `tarok-c5`. The announcements were not trained under the new pagat rule (S41 b), so the app keeps its note on that rule. The matches under the Default below used S41 b.
- The measured rules S14 b, S18 b and S40 b were added at this export (`--measured`), after the matches in `models/tarok-c6/MODEL.md`. The tensors are the same bytes as the file the checks ran on, `src/train/runs/release-c6/model.safetensors` (SHA-256 `019430d0f6a79f90438664f24a7d4af06f23f96b198bdad17b02a3e7b6918afb`); only the metadata `measured_rules` differs. `coach.json` was measured on that file. `signals.json` was measured again on the released file (see Signals).

## Golden check (criteria 19 to 21)

- 10,000 golden states, seed 20020, plus 3 synthetic; per phase: bidding 924, contract choice 164, king call 93, talon pick 102, discard 101, announcements 4053, play 4563; the longest has 94 tokens.
- Limits: release (D186, D187).
- Rust f32 against PyTorch f32: largest difference 0.00404; relative 0.00123 (relative limit 2e-3: difference / max(1, |value|)).
- Rust f16 against PyTorch with f16 weights: 0.00404; relative 0.00123 (relative limit 2e-3).
- Rust f16 against PyTorch f32: 0.00404; same most likely action in 100.00% of the states (at least 99.9%); largest probability difference 3.53e-05.

## Play check (D186 B)

- Not played: the source's weights are f16 already, so the release and its source are the same numbers.

## Training

- The first run of spec 043 (D346), then two rounds of D347; this is the network of round 2. Each started from the network before it. For each one, deals were played with the search in all four seats, and for one open bid per deal each legal bid was played out: 100,000 training decisions and 20,000 held back. Only the 13 bid rows learned from those labels. In the rounds each row was weighted by its deal's number of open decisions; in the first run it was not.
- Criteria 3 and 5 of spec 043 were met. Criterion 6 (at most half the weak enas of `tarok-c5`) was missed: 410 enas with at most 3 taroks in 20,000 deals, against 605. The match of criterion 4 was played all the same (D348).

## The steps of the app

The Rust arena on engine 0.7.0, 10,000 deals x 8 seatings, seed 40100, the same deals as `tarok-c6`'s files. Files in `src/bots/results/`; `strength.json` is written from them.

- Steps of the app (spec 032, D217 to D224; spec 040), against `rule-v0`, 10,000 deals, seed 40100. Each step takes the most likely action before the first card. "Težko" searches its cards on hands dealt from the guess (`exact-0.67-128-2`); the other two draw them at temperature T. The called suit is read as pik. The app shows T divided by the weakest step's T.
  - Težko, T = 0 (shown 0): h +0.189 (+0.184 to +0.194), a +0.209 (+0.204 to +0.215). File `s046-tarok-c7-exact-0.67-128-2-vs-rule-v0-40100.json`.
  - Srednje, T = 1.5 (shown 0.5): h +0.117 (+0.111 to +0.122), a +0.134 (+0.128 to +0.140). File `s046-tarok-c7-tempered-1.5-vs-rule-v0-40100.json`.
  - Lažje, T = 3 (shown 1): h +0.072 (+0.067 to +0.078), a +0.087 (+0.080 to +0.093). File `s046-tarok-c7-tempered-3-vs-rule-v0-40100.json`.
- In points per deal: +9.45, +5.83 and +3.62. `tarok-c6` had +8.71, +5.83 and +3.62.

## Evaluation (specs 044 and 046)

- Against `tarok-c6` as the app plays it (`likely-512-0.5`), under the Default: **+0.73 points per seat and deal** (0.41 to 1.06). 4,000 deals x 8 seatings, seeds 4450061 and 4450062, stopped at the first of three planned looks, so the interval has 2.29 standard errors and the mean is a little too high on average. File `src/bots/results/spec-046/match-4450061.json`.
- With `rule-v0` on the other side, 20,000 deals each: the defence is better by 2.90 points per deal (2.33 to 3.46), the declarer's side by 1.51 (0.95 to 2.07). Files `defence-rule-4450071` and `declarer-rule-4450072` there.
- 16 of the 20 test hands pass, as with `tarok-c6`.
- The other rules were not played again. The playing network is that of `tarok-c6`; its `MODEL.md` has the matches under S14 b, S18 b, S40 b, pagat.com, Majority and Tarok.net.
- Not measured: play against people, and the time of a card on a phone.
- Speed in the module, quiet PC, 40 deals: a card median 41 ms, p95 62 ms (`tarok-c6`: 21 and 44). Four times p95, with the reading of the deal, is 336 ms; the limit is 500 ms. An estimate, not measured on a phone.

## Signals (spec 024)

These are the outputs of the playing network alone, whose file did not change; `signals.json` is that of `tarok-c6`. The guess of the belief network stands above. Measured on 2026-12-22 by `python -m tarok_train.signals` on the released file, engine 0.7.0. It ran on the CPU with 4 threads. 5,000 held-out self-play deals at seed base 24000; the network samples at all four seats, without the search and without reading the called suit as pik. All numbers are in `signals.json` next to this file. Relative points = reward x 50. Intervals 95%, bootstrap over deals.

- G8, the partner head before the called king falls: declarer 66.9% (65.8 to 68.0), chance 33.3%; opponent 84.5% (83.8 to 85.2), chance 50%. Met for both roles. The head is that of `tarok-c5` (71.1% and 87.2%); the bids, and so the declarers' hands, are others. This cause is inferred, not measured.
- G9, the card-location head: 6.4% (6.3 to 6.4). Not met (needs 10%). Calibration error 0.015.
- G9 with the belief network where the agent asks it, else the head: 9.2% (9.1 to 9.3). Not met. In the card play outside klop and berač, where the search uses the guess: 14.0% (13.9 to 14.2), the head 8.1% on the same cards. The same 5,000 deals; `docs/eval/g9-tarok-c7.json`.
- G10, Q of the action taken against the deal's result: mean error +1.2 (+0.8 to +1.5), mean absolute error 26.5 (25.6 to 27.5), correlation 0.58 (0.54 to 0.63), over 242,054 decisions with a choice. Per phase the mean error is largest in contract choice, +7.3.
- Q of actions not taken, against 32 playouts for each of 1,000 decisions: Q does not follow the playouts for any kind of action, as with `tarok-c5`. It is above them by +9.7 (+7.0 to +12.4) for the best action by Q.
- The first measurement, on 2026-12-21 on the GPU with 5 threads on the file of the checks (same tensors), gave numbers inside these intervals: G8 67.9% and 85.0%, G10 mean absolute error 26.1. The network samples its moves, and the device and the thread count differed, so the deals differ. This cause is inferred, not measured.

## The coach's numbers

`coach.json` is that of `tarok-c6`: before the first card the coach judges by the playing network, which did not change. In card play it judges by the search (600 deals, seed 89001; spec 046):

- Cards surely worse by 6 to 9 points cost 2.61 (1.09 to 4.13) on 16 fresh even hands, 9 to 13 cost 3.33 (0.99 to 5.67), 13 to 22 cost 8.90 (5.15 to 12.66). The bar is a mean above 3, so the lowest limit missed it.
- Even hands leave out what the new search knows. On fresh hands dealt from the guess the same cards cost 3.48 (2.06 to 4.89), 4.42 (1.47 to 7.38) and 12.66 (8.54 to 16.79). This check was added after the first result. By it the limits of 13, 9 and 6 points stay.

## Licence

- CC BY 4.0 (D185), as the cards and the texts of the app.
