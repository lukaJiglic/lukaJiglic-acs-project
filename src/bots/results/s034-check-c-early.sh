#!/bin/sh
# D265: the check run's checkpoints 1,500 and 2,000 against tarok-c2, on the seed of
# s034-check-c-matches.sh, so the three lines compare. f32 exports made with --no-golden.
# Run from src/bots with the release arena built, in Git Bash (sh).
set -e
A=target/release/arena
R=../train/runs/check-c-4x256-improved-transformer-20261210-195930
C2=../../models/tarok-c2/model.safetensors
for K in 1500 2000; do
  $A --a net --a-choice likely-before-play --b net --b-choice likely-before-play --model $R/export-$K/model.safetensors --b-model $C2 --deals 10000 --seed 34400 --out results/s034-check-c-$K-vs-c2-34400 --overwrite
done
echo ALL DONE
