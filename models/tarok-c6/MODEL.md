# tarok-c6

Written by `python -m tarok_train.export` on 2026-12-22 (spec 020, criterion 39). The sections "Training", "The steps of the app", "Evaluation", "Signals", "The coach's numbers" and "Licence" were filled in at the release: "Signals" from `signals.json`, the others from spec 043.

`tarok-c5` with new bids (spec 043). Released on 2026-12-22 and the app's agent since then (D350), in place of `tarok-c5`. Only the 13 bid rows of the policy head learned: pass and the 12 contracts. Nine of them changed (rows 0, 3 to 9 and 12); rows 1, 2, 10 and 11 are those of `tarok-c5`. The card play, the talon, the king call, the announcements, the Q outputs and the auxiliary heads are the numbers of `tarok-c5`.

**How the app plays it** (spec 040): the suit of the called king is read as pik, and at the step "Težko" the cards are chosen with redraws of the hidden hands, played out by `rule-v0`. Since 2026-12-23 (D384, spec 044) 512 hands are dealt, each is weighted by this network's own card-location head (power 0.5), and 128 are taken by weight; one hand can be taken more than once. In klop and berač 128 even hands are used, as before (D343). The weights of the model did not change.

**The coach keeps the old estimates of bids** (D351). The Q outputs of the bids did not learn, so in 12.8% of its bids with a choice the most likely bid is not the one Q rates best (`tarok-c5`: 9.6%).

## Weights

- Network: transformer (width 256, layers 4, heads 4, feed_forward 1024); 3,767,590 parameters.
- File: `model.safetensors`, f16, 7,541,644 bytes, SHA-256 `983dde41d28d2a8b6bff7f666c93d0dd0332d33a93f5a4a4f379cc26dfd31428`.
- Format: safetensors, metadata `format` = tarok-weights, version 1 (spec 020, criterion 2).

## Source

- Checkpoint: `main.safetensors` in `s043-r2/weights`, SHA-256 `6989b919a66ee9a0e40c60e4f0ca6844c96d2f863c6f56a1772b9e7ae0f9a897`.
- Config file: `s043-r2`.
- Engine version 0.6.0, encoding version 1, module fingerprint `None`.
- Rules (spec 036): trained `S6=b,S14=ab,S15=ab,S18=ab,S22=ab,S25=ab,S26=ab,S28=ab,S29=ab,S31=ab,S32=abc,S33=ab,S40=ab,S41=a`; measured `S6=b,S14=ab,S15=a,S18=ab,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=ab,S41=a`.
- Only the 13 bid rows of the policy differ from the weight file the run started from, SHA-256 `dbf099fc6e4e851695b282bac84a19d1edef73289fe9ce25e768c362083022a1` (spec 043). That file is the network of round 1 (`s043-r1`). Every other tensor equals `models/tarok-c5/model.safetensors`.
- `S41=a` is the list of `tarok-c5`. The announcements were not trained under the new pagat rule (S41 b), so the app keeps its note on that rule. The matches under the Default above used S41 b.
- The measured rules S14 b, S18 b and S40 b were added at this export (`--measured`), after the matches below. The tensors are the same bytes as the file the checks ran on, `src/train/runs/release-c6/model.safetensors` (SHA-256 `019430d0f6a79f90438664f24a7d4af06f23f96b198bdad17b02a3e7b6918afb`); only the metadata `measured_rules` differs. `coach.json` was measured on that file. `signals.json` was measured again on the released file (see Signals).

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

The Rust arena on engine 0.7.0, 10,000 deals x 8 seatings, seed 40100, the same deals as `tarok-c5`'s files. Files in `src/bots/results/`; `strength.json` is written from them. The matches of spec 043 ran on `src/train/runs/tarok-c6/model.safetensors`, the same tensors as this release; the match of spec 044 ran on the released file.

- Steps of the app (spec 032, D217 to D224; spec 040), against `rule-v0`, 10,000 deals, seed 40100. Each step takes the most likely action before the first card. "Težko" searches its cards with likely hands (`likely-512-0.5`); the other two draw them at temperature T. The called suit is read as pik. The app shows T divided by the weakest step's T.
  - Težko, T = 0 (shown 0): h +0.174 (+0.169 to +0.179), a +0.194 (+0.188 to +0.200). File `s044-tarok-c6-likely-512-0.5-vs-rule-v0-40100.json`, played on the released file on 2026-12-23. With the even draws before D384: h +0.172 (+0.167 to +0.177), file `s043-tarok-c6-search-vs-rule-v0-40100.json`.
  - Srednje, T = 1.5 (shown 0.5): h +0.117 (+0.111 to +0.122), a +0.134 (+0.128 to +0.140). File `s043-tarok-c6-tempered-1.5-vs-rule-v0-40100.json`.
  - Lažje, T = 3 (shown 1): h +0.072 (+0.067 to +0.078), a +0.087 (+0.080 to +0.093). File `s043-tarok-c6-tempered-3-vs-rule-v0-40100.json`.
- In points per deal: +8.71, +5.83 and +3.62. With the even draws Težko had +8.59, and `tarok-c5` +8.60, +5.86 and +3.51. Against `rule-v0` neither the new bids nor the likely hands show a gain; the gains show against the agent before.
- The likely hands against the even draws, this model in every seat, 20,000 deals x 8 seatings, seed 4440001: +0.19 points per deal (+0.07 to +0.31). File `src/bots/results/spec-044/match-4440001.json`.

## Evaluation (spec 043; eight seatings of D25)

- Criterion 4, against `tarok-c5` under the Default, both with the search, 20,000 deals x 8 seatings, seed 4343201: +0.56 points per deal (+0.42 to +0.69). File `src/bots/results/s043-r2-vs-tarok-c5-4343201.json`.

The other rules: the Rust arena on engine 0.7.0, 10,000 deals x 8 seatings per match, home suits on, the most likely action in every seat and no search. Files in `src/bots/results/eval/spec-043/`, seeds 4343211 to 4343219. Points per deal with 95% intervals:

| Rules | Against `tarok-c5` | Against `rule-v0` |
|---|---|---|
| S14 b | +0.18 (-0.01 to +0.37) | +6.92 (+6.66 to +7.18) |
| S18 b | +0.31 (+0.15 to +0.48) | +6.80 (+6.54 to +7.05) |
| S40 b | +0.20 (+0.02 to +0.38) | +6.81 (+6.55 to +7.07) |
| pagat.com | +0.22 (+0.04 to +0.41) | not measured |
| Majority | +0.44 (+0.24 to +0.64) | not measured |
| Tarok.net | +0.07 (-0.07 to +0.22) | not measured |

- The three single values in the table are the ones measured for this model (D98, spec 036, criterion 31).
- Under no rule set is it worse than `tarok-c5`. Under S14 b and Tarok.net the interval includes 0.
- Speed, idle processor, 100 deals, 862 cards: median 16.8 ms, p95 37.4 ms; four times p95 is 149 ms, the limit is 300 ms. This is with the even draws; the likely hands take about a tenth to a fifth longer (spec 044).
- The lessons (spec 028): the six lessons of the app replay, and this model plays the taught move at every step, also with the likely hands (`lessons check --model tarok-c6`).

## Signals (spec 024)

Measured on 2026-12-22 by `python -m tarok_train.signals` on the released file, engine 0.7.0. It ran on the CPU with 4 threads. 5,000 held-out self-play deals at seed base 24000; the network samples at all four seats, without the search and without reading the called suit as pik. All numbers are in `signals.json` next to this file. Relative points = reward x 50. Intervals 95%, bootstrap over deals.

- G8, the partner head before the called king falls: declarer 66.9% (65.8 to 68.0), chance 33.3%; opponent 84.5% (83.8 to 85.2), chance 50%. Met for both roles. The head is that of `tarok-c5` (71.1% and 87.2%); the bids, and so the declarers' hands, are others. This cause is inferred, not measured.
- G9, the card-location head: 6.4% (6.3 to 6.4). Not met (needs 10%). Calibration error 0.015.
- G10, Q of the action taken against the deal's result: mean error +1.2 (+0.8 to +1.5), mean absolute error 26.5 (25.6 to 27.5), correlation 0.58 (0.54 to 0.63), over 242,054 decisions with a choice. Per phase the mean error is largest in contract choice, +7.3.
- Q of actions not taken, against 32 playouts for each of 1,000 decisions: Q does not follow the playouts for any kind of action, as with `tarok-c5`. It is above them by +9.7 (+7.0 to +12.4) for the best action by Q.
- The first measurement, on 2026-12-21 on the GPU with 5 threads on the file of the checks (same tensors), gave numbers inside these intervals: G8 67.9% and 85.0%, G10 mean absolute error 26.1. The network samples its moves, and the device and the thread count differed, so the deals differ. This cause is inferred, not measured.

## The coach's numbers

Measured on 2026-12-21 by `python -m tarok_train.coach_rates` (spec 026), 5,000 deals: what a move costs that the coach would stop, by playouts on the true cards. The phase costs are in `coach.json`; the bid shares are in spec 043, and the card-play limits, measured again on 2026-12-23, in spec 044 (`src/bots/results/spec-044/coach-89001.txt`). The phase costs and bid shares are of the network without the search and without reading the called suit as pik, which the app does.

- Before the first card, a move the network plays under 1% of the time costs: bidding 283 points (249 to 318), contract choice 152 (121 to 184), king call 17 (8 to 25), talon 21 (12 to 30), discard 10 (5 to 14), announcements 366 (278 to 469). Each interval lies above 0, so the coach keeps stopping there.
- In card play the coach judges by the redraws (spec 040), since D384 by the likely hands. 600 deals, seed 89001, each card turned down by the search played out on 16 fresh draws: cards surely worse by 3 to 6 points cost 2.60 (1.80 to 3.41), 6 to 9 cost 4.01 (2.61 to 5.42), 9 to 13 cost 5.45 (3.04 to 7.86), 13 to 22 cost 9.25 (5.20 to 13.31), 22 and more 27.53 (18.84 to 36.22). The limits of 13, 9 and 6 points stay, and 6 stays the lowest (D345). With the even draws the same groups cost 3.17, 5.39, 6.69, 11.74 and 25.89; all intervals overlap.
- In the bidding the coach judges by the Q gap to the old estimates (D351). The most likely bid is not the Q-best one in 12.8% of 23,515 bids with a choice, in the records of the first signals measurement (2026-12-21); Q rates another bid at least 9 points higher in 3.5% (`tarok-c5`: 9.6% and 2.3%). There "Zakaj?" can show a higher estimate for a bid the agent does not play.

## Licence

- CC BY 4.0 (D185), as the cards and the texts of the app.
