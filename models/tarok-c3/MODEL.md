# tarok-c3

Written by `python -m tarok_train.export` on 2026-12-12 (spec 020, criterion 39). The sections "Training", "Evaluation" and "Licence" were filled in at the release, from spec 038 part 3.

The fine-tune of `tarok-c2` with team-play reward shaping (spec 038, D272 to D283), released in `models/` only (D290). The app keeps `tarok-c1` (D227), so this folder has no `strength.json`. Spec 036's check run starts from it (D285 A a).

## Weights

- Network: transformer (width 256, layers 4, heads 4, feed_forward 1024); 3,767,590 parameters.
- File: `model.safetensors`, f16, 7,541,428 bytes, SHA-256 `e926bc224ab8da5d45001465de73da3346f8b9f151011063bdc87f8446ed1119`.
- Format: safetensors, metadata `format` = tarok-weights, version 1 (spec 020, criterion 2).

## Source

- Checkpoint: `checkpoint-001000.pt` in `team-shaping-c2-transformer-20261212-133909`, SHA-256 `e26d5cb28d954e86a9f886f84fedb9bc3ee475a5c3603427dbf16c32e2ca6c41`.
- Config file: `team-shaping-c2.toml`.
- Engine version 0.5.1, encoding version 1, module fingerprint `68c905ac2a880c26`.
- Updates: 1,000. Decisions of the trained network's seats: 31,922,835; of past checkpoints' seats: 3,555,931.

## Golden check (criteria 19 to 21)

- 10,000 golden states, seed 20020, plus 3 synthetic; per phase: bidding 924, contract choice 164, king call 93, talon pick 102, discard 101, announcements 4053, play 4563; the longest has 94 tokens.
- Limits: release (D186, D187).
- Rust f32 against PyTorch f32: largest difference 0.00146; relative 0.000392 (relative limit 2e-3: difference / max(1, |value|)).
- Rust f16 against PyTorch with f16 weights: 0.00307; relative 0.000825 (relative limit 2e-3).
- Rust f16 against PyTorch f32: 1.41; same most likely action in 99.99% of the states (at least 99.9%); largest probability difference 0.0185.

## Play check (D186 B)

- The f16-rounded network against the original: 10,000 deals in eight seatings, seed 12900. h +0.0012 (-0.0036 to +0.0059): no difference shown.

## Training

- Engine 0.5.1, the Default preset with odprti berač and barvni valat off, encoding version 1.
- Started from `tarok-c2` (update 1,000 of `finetune-c1-early-transformer`) with `--init-from`; 1,000 more updates (config `team-shaping-c2.toml`, seed 38).
- Reward shaping in the policy's advantage only (D274, D283): after each trick, w = 1.0 times the change in a potential of the team's card-point lead (D275). The critic, the value heads and the Q head stay unshaped, so the value head predicts the paper score as before.
- The failed-claim penalty of spec 032 part 2 (D206) stays on, as for `tarok-c2`.

## Evaluation (spec 038 part 3; h of D158, eight seatings of D25)

The Rust arena, `likely-before-play` (T = 1 in card play). E1 ran on the f32 export of the same checkpoint (`src/train/runs/team-shaping-c2-transformer-20261212-133909/export-1000-f32/model.safetensors`); the play check above shows no difference between f16 and f32. The E7 check at checkpoint 1,000 ran on this file (the same SHA-256). Files in `src/bots/results/eval/team-shaping-c2/`.

- Points per seat-deal, 10,000 deals × 8 seatings: against `rule-v0` +5.80 (+5.51 to +6.09; seed 33103; `tarok-c2` +4.47); against `tarok-c1` +1.46 (+1.19 to +1.74; seed 33104; `tarok-c2` +0.92); against `tarok-c2` +0.75 (+0.50 to +1.00; seed 33105).
- E7 (seed 33801, on the f32 export): it gives a winning teammate its highest-point card in 35.1% of spots on the declarer's side with the partner known (`tarok-c2` 31.0%) and 35.0% for the seats not called with the partner known (27.1%). On this f16 file: 35.1% and 34.9%. Spec 038's success criterion (+10 points, D280) was missed.
- Part 1's cost of team-play errors: +0.39 points per seat-deal (+0.29 to +0.50; `tarok-c2` +0.53), on its own self-play.
- The gain may come partly from the 1,000 extra updates and not from the shaping. The control run of D289 tests this.

## Licence

- CC BY 4.0 (D185), as the cards and the texts of the app.
