#!/bin/sh
# Spec 032, criterion 5: the choice rules of tarok-c1, 10,000 deals in eight seatings each.
# Run from src/bots with the release arena built.
set -e
A=target/release/arena
M=../../models/tarok-c1/model.safetensors
for r in draw likely-before-play likely-everywhere drop-under-10; do
  $A --a net --a-choice $r --b rule-v0 --model $M --deals 10000 --seed 32100 --out results/s032-$r-vs-rule-v0-32100 --overwrite
done
for r in likely-before-play likely-everywhere drop-under-10; do
  $A --a net --a-choice $r --b net --b-choice draw --model $M --deals 10000 --seed 32200 --out results/s032-$r-vs-draw-32200 --overwrite
done
# Criterion 6: likely-everywhere scored above likely-before-play, so the two meet directly.
$A --a net --a-choice likely-everywhere --b net --b-choice likely-before-play --model $M --deals 10000 --seed 32300 --out results/s032-likely-everywhere-vs-likely-before-play-32300 --overwrite
echo ALL DONE
