# tarok-c4

Written by `python -m tarok_train.export` on 2026-12-16 (spec 020, criterion 39). The sections "Training", "Evaluation" and "Licence" were filled in at the release, from spec 036 part 5.

The fine-tune of `tarok-c3` that was trained with the rule inputs of spec 036, released in `models/` only (D313). The app keeps `tarok-c1` until the final agent, so this folder has no `strength.json`. It is the fallback for the final agent (D312).

**One condition of its plan was missed.** Spec 036, criterion 30, third part: S26, S31 and S32 should each change at least 1% of bidding positions. S26 changes 3.2%, S31 0.45% and S32 0.50%. It also asks for more solo brez under S31 b; solo brez is never the most likely bid, under a or b. See Evaluation.

## Weights

- Network: transformer (width 256, layers 4, heads 4, feed_forward 1024); 3,767,590 parameters.
- File: `model.safetensors`, f16, 7,541,636 bytes, SHA-256 `3d5ecee1b5ba9c0a2d08d8e1e003517de1072d02980a8b482af3457408d82f02`.
- Format: safetensors, metadata `format` = tarok-weights, version 1 (spec 020, criterion 2).

## Source

- Checkpoint: `checkpoint-001000.pt` in `toggles-check-transformer-20261214-143316`, SHA-256 `4e377aa0d1c55cd67fe4ee8a753a70860a98865943f777aa61e514a52f750f8c`.
- Config file: `toggles-check.toml`.
- Engine version 0.6.0, encoding version 1, module fingerprint `433c3196d8cff51d`.
- Rules (spec 036): trained `S6=b,S14=ab,S15=ab,S18=ab,S22=ab,S25=ab,S26=ab,S28=ab,S29=ab,S31=ab,S32=abc,S33=ab,S40=ab`; measured `S6=b,S14=ab,S15=a,S18=ab,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=ab`.
- Updates: 1,000. Decisions of the trained network's seats: 31,894,573; of past checkpoints' seats: 3,527,520.

## Golden check (criteria 19 to 21)

- 10,000 golden states, seed 20020, plus 3 synthetic; per phase: bidding 924, contract choice 164, king call 93, talon pick 102, discard 101, announcements 4053, play 4563; the longest has 94 tokens.
- Limits: release (D186, D187).
- Rust f32 against PyTorch f32: largest difference 0.00223; relative 0.00108 (relative limit 2e-3: difference / max(1, |value|)).
- Rust f16 against PyTorch with f16 weights: 0.00177; relative 0.000478 (relative limit 2e-3).
- Rust f16 against PyTorch f32: 1.21; same most likely action in 100.00% of the states (at least 99.9%); largest probability difference 0.0386.

## Play check (D186 B)

- The f16-rounded network against the original: 10,000 deals in eight seatings, seed 12900. h +0.0041 (-0.0015 to +0.0097): no difference shown.

## Training

- Engine 0.6.0, encoding version 1, odprti berač (S6) off.
- Started from `tarok-c3` (update 1,000 of `team-shaping-c2-transformer`), with the weights of the rule inputs set at the start (those of the Default copied, the others zero); 1,000 more updates (config `toggles-check.toml`, seed 36). 35,422,093 decisions in 1 h 56 min.
- Half of the deals under the Default preset, half under toggles drawn per session (spec 036, part 5).

## Evaluation (spec 036 part 5; h of D158, eight seatings of D25)

The Rust arena, 10,000 deals × 8 seatings per match, seeds 36901 to 36914. The matches ran on the f32 export of the same checkpoint (SHA-256 `454cbccc…6211731`); the play check above shows no difference between f16 and f32. Files in `src/bots/results/eval/toggles-check/`. All matches ran with S6 off (no odprti berač, no barvni valat), also under the presets pagat.com and Majority, which have it on in the app. Points per seat-deal with 95% intervals:

| Rules | against `tarok-c3` | against `rule-v0` |
|---|---|---|
| Default | +1.05 (+0.77 to +1.32) | +5.68 (+5.39 to +5.98) |
| pagat.com | +0.85 (+0.59 to +1.12) | +5.77 (+5.47 to +6.07) |
| Majority | +0.58 (+0.31 to +0.86) | +5.74 (+5.44 to +6.03) |
| Tarok.net | +0.78 (+0.56 to +0.99) | +5.42 (+5.12 to +5.71) |
| Default, S14 b | +0.88 (+0.61 to +1.15) | +5.82 (+5.52 to +6.11) |
| Default, S18 b | +0.59 (+0.35 to +0.83) | +6.06 (+5.77 to +6.35) |
| Default, S40 b | +0.69 (+0.42 to +0.96) | +5.79 (+5.49 to +6.09) |

- The three single values in the table are the ones measured for this model beside the presets (D98).
- The probe (2,000 positions per phase, seed 36201): S26 changes 3.2% of bidding positions, S31 0.45%, S32 0.50%. The limit was 1% for each. Solo brez is never its most likely bid under S31 a or b.
- The gain over `tarok-c3` is not shown to come from the rule inputs. There was no control run without them.
- It plays almost only ena and solo tri (76.7% and 23.3% of games under the Default, E3, 10,000 deals).

## Licence

- CC BY 4.0 (D185), as the cards and the texts of the app.
