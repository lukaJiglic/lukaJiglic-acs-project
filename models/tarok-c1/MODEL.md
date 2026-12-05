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
- 6,000 updates; 215,638,486 decisions played, 194,178,621 of them by the trained network's seats (about 90%) and 21,459,865 by past checkpoints' seats.
- Updates 1 to 3,000: commit `6748bb8`. The three resumed parts to 6,000 (from updates 3,000, 4,400 and 5,700, after the stops of spec 012 stage (h)): commit `d2ef488`. Their `run-info-from-*.json` name no config file; the config is `src/train/configs/full-c-transformer.toml`.
- Trained with the engine module `0b92f566a760ceef`. This release is run by the Rust forward pass of spec 020, which replaces that module for play (D130).

## Evaluation (spec 012; h of D158, eight seatings of D25)

Each line names its file in `src/train/runs/full-c-transformer-20261201-160545/`. h is the half difference of D158; a is this network alone among three of the other.

- Against `rule-v0`, 10,000 deals, seed 12100: h +0.070 (+0.064 to +0.076), a +0.054 (+0.047 to +0.062). File `match-006000-vs-rule-v0-s12100-d10000.json`.
- Against `random`, 2,000 deals, seed 12200: h +25.753 (+25.115 to +26.390). File `match-006000-vs-random-s12200-d2000.json`.
- Against `silent-random`, 2,000 deals, seed 12300: h +6.106 (+5.998 to +6.213). File `match-006000-vs-silent-random-s12300-d2000.json`.
- Against itself at update 3,000, 10,000 deals, seed 12700: h +0.078 (+0.072 to +0.085). File `match-006000-vs-full-c-transformer-20261201-160545-003000-s12700-d10000.json`.
- Against transformer 13 at update 6,000, 10,000 deals, seed 12800: h +0.014 (+0.008 to +0.021). File `match-006000-vs-full-c-s2-transformer-20261201-234911-006000-s12800-d10000.json`.
- G4 is met in both readings: h is above zero against the rule bot (D184 B fixes h as the reading), and one network seat among three rule bots scores a +0.054, its interval above zero (spec 012, Results of stage (h)).

## Licence

- CC BY 4.0 (D185), as the cards and the texts of the app.
