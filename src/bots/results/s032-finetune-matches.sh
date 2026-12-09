#!/bin/sh
# Spec 032, criterion 18: the fine-tune finetune-c1-early against tarok-c1 and rule-v0,
# 10,000 deals in eight seatings each, both sides under likely-before-play, then the claim count.
# Run from src/bots with the release arena built, in Git Bash (sh).
set -e
A=target/release/arena
N=../train/runs/finetune-c1-early-transformer-20261208-234949/export/model.safetensors
C1=../../models/tarok-c1/model.safetensors
$A --a net --a-choice likely-before-play --b net --b-choice likely-before-play --model $N --b-model $C1 --deals 10000 --seed 32400 --out results/s032-finetune-vs-c1-32400 --overwrite
$A --a net --a-choice likely-before-play --b rule-v0 --model $N --deals 10000 --seed 32100 --out results/s032-finetune-vs-rule-v0-32100 --overwrite
TAROK_CLAIMS_MODEL=$N cargo test --release --features arena --test claims_measure -- --ignored --nocapture
echo ALL DONE
