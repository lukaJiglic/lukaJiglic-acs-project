#!/bin/sh
# Spec 034, D249: the evaluation of the check run check-c-4x256-improved.toml.
# The run stopped at update 2,540 of 3,000 (cause not seen); its last checkpoint is 2,500.
# The f32 export of checkpoint-002500.pt against tarok-c2, tarok-c1 and rule-v0,
# 10,000 deals in eight seatings each, both sides under likely-before-play,
# with the seeds of the 6 x 256 evaluation (s034-6x256-matches.sh) so the lines compare.
# Then the king calls and the claim count.
# Run from src/bots with the release arena built, in Git Bash (sh).
set -e
A=target/release/arena
N=../train/runs/check-c-4x256-improved-transformer-20261210-195930/export/model.safetensors
C1=../../models/tarok-c1/model.safetensors
C2=../../models/tarok-c2/model.safetensors
$A --a net --a-choice likely-before-play --b net --b-choice likely-before-play --model $N --b-model $C2 --deals 10000 --seed 34400 --out results/s034-check-c-vs-c2-34400 --overwrite
$A --a net --a-choice likely-before-play --b rule-v0 --model $N --deals 10000 --seed 32100 --out results/s034-check-c-vs-rule-v0-32100 --overwrite
$A --a net --a-choice likely-before-play --b net --b-choice likely-before-play --model $N --b-model $C1 --deals 10000 --seed 32400 --out results/s034-check-c-vs-c1-32400 --overwrite
TAROK_KING_MODEL=$N cargo test --release --features arena --test king_calls measure_king_calls -- --ignored --nocapture --exact
TAROK_CLAIMS_MODEL=$N cargo test --release --features arena --test claims_measure -- --ignored --nocapture
echo ALL DONE
