#!/bin/sh
# Spec 032, criterion 26: the tempered rule of tarok-c1 against rule-v0, 10,000 deals in eight seatings each.
# T = 0 and T = 1 reuse the likely-everywhere and likely-before-play matches of criterion 5.
# Run from src/bots with the release arena built, in Git Bash (sh), as s032-matches.sh.
set -e
A=target/release/arena
M=../../models/tarok-c1/model.safetensors
for t in 0.5 1.5 2 3; do
  $A --a net --a-choice tempered:$t --b rule-v0 --model $M --deals 10000 --seed 32100 --out results/s032-tempered-$t-vs-rule-v0-32100 --overwrite
done
echo ALL DONE
