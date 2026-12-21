# tarok-c5

Written by `python -m tarok_train.export` on 2026-12-20 (spec 020, criterion 39). The sections "Training", "The steps of the app", "Evaluation", "Signals", "The coach's numbers" and "Licence" were filled in at the release, from spec 042.

`tarok-c4` after it learned its cards from the search (spec 042, variant `one`). Released on 2026-12-20 and the app's agent since then (D341), in place of `tarok-c4`. Its bidding is meant to be that of `tarok-c4`: only the card play was trained. The king call was neither trained nor held, and it has drifted a little: the same king in 90.5% of the calls, no difference in value shown.

**How the app plays it** (spec 040): the suit of the called king is read as pik, and at the step "Težko" the cards are chosen with 128 redraws of the hidden hands, played out by `rule-v0` (D343; 32 until 2026-12-20). The numbers below are from 32 where they do not say 128.

**The hypothesis of its run failed** (spec 042). The gain is real and small: most of the defence still comes from the search.

## Weights

- Network: transformer (width 256, layers 4, heads 4, feed_forward 1024); 3,767,590 parameters.
- File: `model.safetensors`, f16, 7,541,652 bytes, SHA-256 `5e518022c7b88b09ca28cf7ae8bee3b347891083b0a9565087d3966a75c7b3f1`.
- Format: safetensors, metadata `format` = tarok-weights, version 1 (spec 020, criterion 2).

## Source

- Checkpoint: `checkpoint.pt` in `s042-one`, SHA-256 `7666feefa4f7a644fb8fa94eeccf00be02e5a720e52d177007329974b8853cb7`.
- Config file: `src/train/configs/search-learn/s042-one.toml`.
- Engine version 0.6.0, encoding version 1, module fingerprint `None`. These are the base network's; the labels were played on engine 0.7.0.
- Rules (spec 036): trained `S6=b,S14=ab,S15=ab,S18=ab,S22=ab,S25=ab,S26=ab,S28=ab,S29=ab,S31=ab,S32=abc,S33=ab,S40=ab,S41=a`; measured `S6=b,S14=ab,S15=a,S18=ab,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=ab,S41=a`.
- Started from `models/tarok-c4/model.safetensors`, SHA-256 `3d5ecee1b5ba9c0a2d08d8e1e003517de1072d02980a8b482af3457408d82f02`. 11,250 steps on the labels of the search (spec 042).
- `S41=a` is the base network's list too. The cards were learned under the new pagat rule (S41 b), but the announcements were not, so the app keeps its note on that rule.

## Golden check (criteria 19 to 21)

- 10,000 golden states, seed 20020, plus 3 synthetic; per phase: bidding 924, contract choice 164, king call 93, talon pick 102, discard 101, announcements 4053, play 4563; the longest has 94 tokens.
- Limits: release (D186, D187).
- Rust f32 against PyTorch f32: largest difference 0.00196; relative 0.000598 (relative limit 2e-3: difference / max(1, |value|)).
- Rust f16 against PyTorch with f16 weights: 0.00404; relative 0.00123 (relative limit 2e-3).
- Rust f16 against PyTorch f32: 3.08; same most likely action in 99.99% of the states (at least 99.9%); largest probability difference 0.0222.

## Play check (D186 B)

- The f16-rounded network against the original: 10,000 deals in eight seatings, seed 12900. h -0.0008 (-0.0058 to +0.0043): no difference shown.

## Training

- The labels: 240,000 deals played by `tarok-c4` with the search in all four seats, klop and berač among them (spec 042, D338). All under the Default.
- 11,250 steps. The target in card play is the search's choice in a soft form (t = 2). Bids, contract choice, talon, discards and announcements are held at `tarok-c4`'s policy: the same most likely action in 99.7%. The king call is not held (see below).

## The steps of the app

The Rust arena on engine 0.7.0, as for `tarok-c4`. Files in `src/bots/results/`; `strength.json` is written from them.

- Steps of the app (spec 032, D217 to D224; spec 040), against `rule-v0`, 10,000 deals, seed 40100. Each step takes the most likely action before the first card. "Težko" searches its cards; the other two draw them at temperature T. The called suit is read as pik. The app shows T divided by the weakest step's T.
  - Težko, T = 0 (shown 0): h +0.172 (+0.167 to +0.177), a +0.201 (+0.195 to +0.207). With 128 draws, file `s043-search-vs-rule-v0-40100.json`. With 32 draws it was h +0.169 (+0.164 to +0.174), file `s042-search-vs-rule-v0-40100.json`.
  - Srednje, T = 1.5 (shown 0.5): h +0.117 (+0.112 to +0.122), a +0.138 (+0.132 to +0.145). File `s042-tempered-1.5-vs-rule-v0-40100.json`.
  - Lažje, T = 3 (shown 1): h +0.070 (+0.065 to +0.076), a +0.088 (+0.082 to +0.095). File `s042-tempered-3-vs-rule-v0-40100.json`.
- "Lažje" is weaker than with `tarok-c4` (h +0.087). The cause was not looked for; a target with t = 2 is soft, so the shares of the cards may be closer together.

## Evaluation (spec 042; eight seatings of D25)

The Rust arena on engine 0.7.0, 10,000 deals x 8 seatings per match, home suits on, the most likely action in every seat and no search. The matches ran on the run's own export, whose weights are the same f16 numbers as in this release. Files in `src/bots/results/eval/spec-042/`. Points per deal with 95% intervals:

| Rules | Against `tarok-c4` | Against `rule-v0` |
|---|---|---|
| S14 b | +0.70 (+0.48 to +0.93) | +6.80 (+6.54 to +7.06) |
| S18 b | +0.34 (+0.16 to +0.52) | +6.57 (+6.31 to +6.83) |
| S40 b | +0.36 (+0.17 to +0.55) | +6.66 (+6.40 to +6.92) |
| pagat.com | +0.50 (+0.32 to +0.69) | not measured |
| Majority | +0.57 (+0.34 to +0.80) | not measured |
| Tarok.net | +0.33 (+0.16 to +0.49) | not measured |

- The three single values in the table are the ones measured for this model (D98, spec 036, criterion 31).
- Under the Default over all seats, against `tarok-c4`: h +0.0097 (+0.0058 to +0.0135) without the search, +0.0064 (+0.0024 to +0.0105) with the search in both.
- The king call, 2,296 calls (3,000 deals, seed 88231): the same king as `tarok-c4` in 90.5%. Srce, karo, pik, križ: 23.2%, 22.1%, 31.5%, 23.2%. The value against `tarok-c4`'s king: -0.045 points per call (-0.129 to +0.039).

## Signals (spec 024)

Measured on 2026-12-20 by `python -m tarok_train.signals` on this file (f16 weights in PyTorch f32), engine 0.7.0, 5,000 held-out self-play deals at seed base 24000, the network sampling at all four seats, without the search and without reading the called suit as pik. All numbers are in `signals.json` next to this file. Relative points = reward x 50. Intervals 95%, bootstrap over deals.

- G8, the partner head before the called king falls: declarer 71.1% (70.0 to 72.1), chance 33.3%; opponent 87.2% (86.5 to 87.8), chance 50%. Met for both roles.
- G9, the card-location head: 6.2% (6.2 to 6.3). Not met (needs 10%). Calibration error 0.016.
- G10, Q of the action taken against the deal's result: mean error +0.7 (+0.4 to +1.1), mean absolute error 25.5 (24.8 to 26.4), correlation 0.60 (0.55 to 0.65), over 243,070 decisions with a choice. Per phase the mean error is largest in contract choice, +5.6.
- Q of actions not taken, against 32 playouts for each of 1,000 decisions: Q does not follow the playouts for any kind of action, as with `tarok-c4`. It is above them by +8.0 (+5.2 to +10.8) for the best action by Q.

## The coach's numbers

Measured on 2026-12-20 by `python -m tarok_train.coach_rates` on this file (spec 026): what a move costs that the coach would stop, by playouts on the true cards. All numbers are in `coach.json`. They are of the network without the search and without reading the called suit as pik, which the app does.

- Before the first card, a move the network plays under 1% of the time costs: bidding 255 points, contract choice 202, king call 15, talon 23, discard 18, announcements 331. Each interval lies above 0, so the coach keeps stopping there.
- In card play the coach judges by the redraws (spec 040). With this network, 600 deals, seed 89001: cards that are surely worse by 6 to 9 points cost 3.2 on fresh draws (1.5 to 4.8), 9 to 13 cost 7.3 (2.1 to 12.5), 13 to 22 cost 10.3 (5.5 to 15.0), 22 and more 35.6 (25.6 to 45.5). So the limits of 13, 9 and 6 points stay. The limit of 6 passes narrowly; the rule asks for a mean above 3. Cards worse by 3 to 6 points cost 3.8 (1.7 to 5.9), so they pass the rule too. With `tarok-c4` they cost 1.9. The limit is not lowered on this one measurement. With 128 draws (same deals and seed): 6 to 9 points cost 4.6 (2.7 to 6.6), 9 to 13 cost 6.2 (3.3 to 9.1), 13 to 22 cost 13.1 (7.6 to 18.6), 22 and more 33.3; 3 to 6 cost 3.6 (2.6 to 4.5). The limits hold, and 6 stays the lowest (D345).

## Licence

- CC BY 4.0 (D185), as the cards and the texts of the app.
