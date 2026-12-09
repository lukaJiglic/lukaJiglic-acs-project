# tarok-c2

Written by `python -m tarok_train.export` on 2026-12-09 (spec 020, criterion 39). The sections "Training", "Evaluation" and "Licence" were filled in at the release, from spec 032 part 3.

The fine-tune of `tarok-c1` (spec 032 part 3, D205), released in `models/` only (D226). The app keeps `tarok-c1` (D227), so this folder has no `strength.json`.

## Weights

- Network: transformer (width 256, layers 4, heads 4, feed_forward 1024); 3,767,590 parameters.
- File: `model.safetensors`, f16, 7,541,428 bytes, SHA-256 `c9bfc9a1eeb336fe8ef387cc31b26d424e2682509d9e92bd538c4584f349f7f0`.
- Format: safetensors, metadata `format` = tarok-weights, version 1 (spec 020, criterion 2).

## Source

- Checkpoint: `checkpoint-001000.pt` in `finetune-c1-early-transformer-20261208-234949`, SHA-256 `a6b2119d8c83020d92743d08327d9fb9c0b0fa3292239e70aaa172b85a8e77c0`.
- Config file: `finetune-c1-early.toml`.
- Engine version 0.5.1, encoding version 1, module fingerprint `cfe7df1a3e8681c8`.
- Updates: 1,000. Decisions of the trained network's seats: 31,897,253; of past checkpoints' seats: 3,536,267.

## Golden check (criteria 19 to 21)

- 10,000 golden states, seed 20020, plus 3 synthetic; per phase: bidding 924, contract choice 164, king call 93, talon pick 102, discard 101, announcements 4053, play 4563; the longest has 94 tokens.
- Limits: release (D186, D187).
- Rust f32 against PyTorch f32: largest difference 0.00156; relative 0.000367 (relative limit 2e-3: difference / max(1, |value|)).
- Rust f16 against PyTorch with f16 weights: 0.00134; relative 0.000486 (relative limit 2e-3).
- Rust f16 against PyTorch f32: 0.962; same most likely action in 99.98% of the states (at least 99.9%); largest probability difference 0.0138.

## Play check (D186 B)

- The f16-rounded network against the original: 10,000 deals in eight seatings, seed 12900. h -0.0031 (-0.0094 to +0.0031): no difference shown.

## Training

- Engine 0.5.1, the Default preset with odprti berač and barvni valat off, encoding version 1.
- Started from `tarok-c1` (update 6,000 of `full-c-transformer`) with `--init-from`; 1,000 more updates (config `finetune-c1-early.toml`).
- Lower entropy targets for the phases before the first card (spec 032, D205).
- The failed-claim penalty of spec 032 part 2 (D206) was on: in training, the announcer of a failed claim pays once more. It goes into the reward parts of its bonus. So this network's value head predicts trula and kralji parts with the penalty in them, not the paper parts. Matches score paper entries.

## Evaluation (spec 032 part 3; h of D158, eight seatings of D25)

The Rust arena, `likely-before-play` (T = 1 in card play). The matches ran on `src/train/runs/finetune-c1-early-transformer-20261208-234949/export/model.safetensors`, byte for byte this file (the same SHA-256). Files in `src/bots/results/`.

- Against `tarok-c1`, 10,000 deals, seed 32400: h +0.018 (+0.013 to +0.024), +0.9 points per deal. File `s032-finetune-vs-c1-32400.json`.
- Against `rule-v0`, 10,000 deals, seed 32100: h +0.087 (+0.081 to +0.093), +4.3 points per deal. `tarok-c1` on the same deals: h +0.094 (+0.089 to +0.100). File `s032-finetune-vs-rule-v0-32100.json`.
- It calls the king of pik in 98.8% of its king calls (`tarok-c1`: 86.5%; spec 034, Results).

## Licence

- CC BY 4.0 (D185), as the cards and the texts of the app.
