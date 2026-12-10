#!/bin/sh
# Spec 034, the evaluation of the 3,000-update run of full-c-6x256.toml.
# The f32 export of checkpoint-003000.pt (its f16 file fails the golden limit of D187) against tarok-c2, tarok-c1 and rule-v0,
# 10,000 deals in eight seatings each, both sides under likely-before-play.
# Then the king calls (the bias spec 034 set out to remove) and the claim count.
# Seeds: 32100 and 32400 as in spec 032, so the lines compare; 34400 is new.
# Run from src/bots with the release arena built, in Git Bash (sh).
set -e
A=target/release/arena
N=../train/runs/full-c-6x256-transformer-20261209-123637/export/model.safetensors
C1=../../models/tarok-c1/model.safetensors
C2=../../models/tarok-c2/model.safetensors
$A --a net --a-choice likely-before-play --b net --b-choice likely-before-play --model $N --b-model $C2 --deals 10000 --seed 34400 --out results/s034-6x256-vs-c2-34400 --overwrite
$A --a net --a-choice likely-before-play --b net --b-choice likely-before-play --model $N --b-model $C1 --deals 10000 --seed 32400 --out results/s034-6x256-vs-c1-32400 --overwrite
$A --a net --a-choice likely-before-play --b rule-v0 --model $N --deals 10000 --seed 32100 --out results/s034-6x256-vs-rule-v0-32100 --overwrite
TAROK_KING_MODEL=$N cargo test --release --features arena --test king_calls measure_king_calls -- --ignored --nocapture --exact
TAROK_CLAIMS_MODEL=$N cargo test --release --features arena --test claims_measure -- --ignored --nocapture
echo ALL DONE
