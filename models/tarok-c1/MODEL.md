# tarok-c1

Written by `python -m tarok_train.export` on 2026-12-05 (spec 020, criterion 39). The sections "Training", "Evaluation" and "Licence" were filled in at the release, from the run's files and spec 012 (criteria 45 and 46).

The first released weights of Tarok trener: transformer 12 of spec 012 at update 6,000 (D184 A, spec 012 criterion 35).

## Weights

- Network: transformer (width 256, layers 4, heads 4, feed_forward 1024); 3,767,590 parameters.
- File: `model.safetensors`, f16, 7,541,428 bytes, SHA-256 `bbeabe40945001e0593516659c923ad98a950592a7dbc5044d92d74d1e8bebd6`.
- Format: safetensors, metadata `format` = tarok-weights, version 1 (spec 020, criterion 2).

## Source

- Checkpoint: `checkpoint-006000.pt` in `full-c-transformer-20261201-160545`, SHA-256 `fee1b0c72489fcaa714035ebf09edd478d98225e12c92eae46f3d1e125307348`.
- Config file: `full-c-transformer.toml`.
- Engine version 0.4.0, encoding version 1, module fingerprint `0b92f566a760ceef`.
- Updates: 6,000. Decisions of the trained network's seats: 194,178,621; of past checkpoints' seats: 21,459,865.

## Golden check (criteria 19 to 21)

- 10,000 golden states, seed 20020, plus 3 synthetic; per phase: bidding 924, contract choice 164, king call 93, talon pick 102, discard 101, announcements 4053, play 4563; the longest has 94 tokens.
- Limits: release (D186, D187).
- Rust f32 against PyTorch f32: largest difference 0.00245; relative 0.00118 (relative limit 2e-3: difference / max(1, |value|)).
- Rust f16 against PyTorch with f16 weights: 0.0031; relative 0.000907 (relative limit 2e-3).
- Rust f16 against PyTorch f32: 0.864; same most likely action in 99.98% of the states (at least 99.9%); largest probability difference 0.0311.

## Play check (D186 B)

- The f16-rounded network against the original: 10,000 deals in eight seatings, seed 12900. h +0.0003 (-0.0051 to +0.0058): no difference shown.

## Training

- Engine 0.4.0, the Default preset with odprti berač and barvni valat off, encoding version 1.
- Since engine 0.5.0 (spec 031, D197) 35 points plus a card wins; this network was trained when 35 was always a loss. It is kept as the release (D200). In 20,000 rule-v0 deals at seed 31000, 157 (0.79%) change their result under the new rule. `tools/check_models.py` warns about the older engine.
- 6,000 updates; 215,638,486 decisions played, 194,178,621 of them by the trained network's seats (about 90%) and 21,459,865 by past checkpoints' seats.
- Updates 1 to 3,000: commit `6748bb8`. The three resumed parts to 6,000 (from updates 3,000, 4,400 and 5,700, after the stops of spec 012 stage (h)): commit `d2ef488`. Their `run-info-from-*.json` name no config file; the config is `src/train/configs/full-c-transformer.toml`.
- Trained with the engine module `0b92f566a760ceef`. This release is run by the Rust forward pass of spec 020, which replaces that module for play (D130).

## Evaluation (spec 012; h of D158, eight seatings of D25)

Each line names its file in `src/train/runs/full-c-transformer-20261201-160545/`, unless it gives a full path. h is the half difference of D158; a is this network alone among three of the other.

- Steps of the app (spec 032, D217 to D224), against `rule-v0`, 10,000 deals, seed 32100. Each step takes the most likely action before the first card and plays its cards at temperature T. The app shows T divided by the weakest step's T. The Rust arena; files in `src/bots/results/`. `strength.json` is written from them.
  - Težko, T = 0 (shown 0): h +0.106 (+0.100 to +0.111), a +0.096 (+0.089 to +0.104). File `s032-likely-everywhere-vs-rule-v0-32100.json`.
  - Srednje, T = 1.5 (shown 0.5): h +0.084 (+0.078 to +0.089), a +0.070 (+0.063 to +0.078). File `s032-tempered-1.5-vs-rule-v0-32100.json`.
  - Lažje, T = 3 (shown 1): h +0.049 (+0.043 to +0.054), a +0.027 (+0.019 to +0.035). File `s032-tempered-3-vs-rule-v0-32100.json`.
- Against `rule-v0`, drawn in card play only (`likely-before-play`, T = 1; the app's rule before part 1b of spec 032), 10,000 deals, seed 32100: h +0.094 (+0.089 to +0.100), a +0.082 (+0.074 to +0.089). File `src/bots/results/s032-likely-before-play-vs-rule-v0-32100.json`.
- Against `rule-v0`, drawn in every phase (as in training), 10,000 deals, seed 12100: h +0.070 (+0.064 to +0.076), a +0.054 (+0.047 to +0.062). File `match-006000-vs-rule-v0-s12100-d10000.json`.
- Against `random`, 2,000 deals, seed 12200: h +25.753 (+25.115 to +26.390). File `match-006000-vs-random-s12200-d2000.json`.
- Against `silent-random`, 2,000 deals, seed 12300: h +6.106 (+5.998 to +6.213). File `match-006000-vs-silent-random-s12300-d2000.json`.
- Against itself at update 3,000, 10,000 deals, seed 12700: h +0.078 (+0.072 to +0.085). File `match-006000-vs-full-c-transformer-20261201-160545-003000-s12700-d10000.json`.
- Against transformer 13 at update 6,000, 10,000 deals, seed 12800: h +0.014 (+0.008 to +0.021). File `match-006000-vs-full-c-s2-transformer-20261201-234911-006000-s12800-d10000.json`.
- G4 is met in both readings: h is above zero against the rule bot (D184 B fixes h as the reading), and one network seat among three rule bots scores a +0.054, its interval above zero (spec 012, Results of stage (h)).

## Signals (spec 024)

Measured on 2026-12-07 by `python -m tarok_train.signals` on this file (f16 weights in PyTorch f32), 5,000 held-out self-play deals at seed base 24000, the network sampling at all four seats. All numbers are in `signals.json` next to this file. Relative points = reward x 50 (a seat's entry minus the mean of the other three). Intervals 95%, bootstrap over deals.

- G8, the partner head before the called king falls: declarer 76.8% (75.7 to 78.0), chance 33.3%; opponent 89.4% (88.7 to 90.1), chance 50%. Met for both roles.
- G9, the card-location head: 1 - Brier(head) / Brier(uniform over the possible places) = 6.3% (6.3 to 6.4). Not met (needs 10%). Calibration error 0.014.
- G10, Q of the action taken against the deal's result: mean error +0.1 (-0.2 to +0.3), mean absolute error 25.9 (25.1 to 26.7), correlation 0.61 (0.56 to 0.66), over 249,261 decisions with a choice. Per phase the mean error is not zero: about +4 in contract choice and king call.
- Q of actions not taken, against 32 playouts of the true deal for each of 1,000 decisions. Q is above the playouts by +3.3 (+1.1 to +5.6) for the best action by Q, +9.6 (+6.4 to +13.2) for the second, +75.0 (+62.6 to +87.8) for a random other legal action and -2.6 (-4.6 to -0.5) for the rule bot's action.
- By the network's own probability π of the action: Q is above the playouts by +58.4 (+49.4 to +68.1) where π is under 1%. In the four bins from 1% up the interval contains 0.
- Q gaps against the playout loss: where π is under 1%, Q gap 87 and playout loss 145. From 1% up, the Q gap is 4.3 to 12.3 points larger than the playout loss; each paired interval lies above 0. The rule bot's Q gap overstates its loss by 13.2 (10.0 to 16.4).
- The f32 checkpoint against this file, on 31,582 decisions of 500 deals: Q differs by at most 0.51 relative points over legal actions; the best action by Q differs in 0.10% of the 24,920 decisions with a choice.

## Licence

- CC BY 4.0 (D185), as the cards and the texts of the app.

## The coach's numbers

Measured on 2026-12-15 by `python -m tarok_train.coach_rates` on this file (spec 026, criteria 1 and 2): what a move costs that the coach would stop, by playouts on the true cards. All numbers are in `coach.json` next to this file. In card play, 400 decisions per group and 32 playouts per action, mean loss in points (95%):

| Move in card play | Loss |
|---|---|
| played 1% of the time or more, 9 points or more behind by Q | 4.3 (1.5 to 7.4) |
| played 1% or more, 6 to 9 points behind | 3.1 (1.1 to 5.6) |
| played under 1%, 9 points or more behind | 32.5 (26.2 to 39.4) |
| played under 1%, less than 9 points behind | 4.1 (2.3 to 5.8) |
