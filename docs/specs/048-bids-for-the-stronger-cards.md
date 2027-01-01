# 048 — Bids for the stronger card play

Status: **done, the old bids stay** 2027-01-01. Under D385, D389 and D397. The app changes only on the user's word.

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

The bids of `tarok-c7` were learned while the cards were played by the older search on 32 even draws (spec 043). Now both sides play better, the defence most of all (2.9 points a deal against `rule-v0`, the declarer's side 1.5). So some bids may be worth less than they were, others more. The 13 bid rows learn again.

## What changes against spec 043

1. The labels are made by the agent as the app would play it, with its belief network and 128 hands (`card_rule` in `src/bots/src/bid_labels.rs`).
2. New labels: 100,000 training decisions (seed 4480001) and 20,000 held back (seed 4480002), from the network of `tarok-c7`. About 4 to 7 hours on the processor.
3. Two smaller ridges (0.01 and 0.03), because the smallest one won every time in spec 043.

Config: `src/train/configs/bid-learn/s048.toml`. The fit takes about 20 minutes on the graphics card. Nothing but the 13 rows changes.

## Criteria

1. Hypothesis: 0.1 to 0.5 points per seat and deal. The rounds of spec 043 together brought 0.56 (0.42 to 0.69).
2. The fit goes on to the match if its gain on the held-back labels has a mean above 0.
3. The match: `tarok-c7` with the new rows against `tarok-c7`, both with the search of spec 047 (`ahead-td-256-1`), parts of 1,000 new deals x 8 seatings from seed 4480011, a look after each, 2.6 standard errors, at most 12 (D397). It replaces the old bids if the interval lies wholly above 0.

## Results

**The fit** (2027-01-01, `src/train/runs/s048`, 41 minutes): gain on the held-back labels **+0.43 points per open decision (0.03 to 0.84)**, each row weighted by its deal's open decisions; unweighted +0.48 (0.10 to 0.85). Cross-validation chose the smallest ridge, 0.01, again. 14.4% of the open decisions change: 1,163 bid less (+5.98, 1.24 to 10.73) and 1,716 bid more (+1.51, -1.48 to 4.49). The share of passes falls from 43.7 to 40.0%. So better card play makes more bids worth it. Criterion 2 is met and the match follows.

**The match** (2027-01-01, `bids-s048`, all 12 looks, 12,000 deals x 8 seatings from seed 4480011, 4.6 hours of playing): **+0.02 points per seat and deal (-0.11 to 0.14)**. The interval is not above 0, so criterion 3 is not met and the bids of `tarok-c7` stay. The mean was highest at look 3 (+0.22) and fell after it.

**What this says.** The hypothesis of 0.1 to 0.5 points is not borne out; a gain above 0.14 is unlikely. The gain on the labels did not carry over to whole games. Two likely reasons, neither tested: a label changes one bid while every later bid stays as the old network makes it, and the larger part of the changes (bid more) had a gain whose interval included 0. No second round of labels follows: it would cost about 9.5 hours of processor time and a match for a gain this small. The time goes to the search (spec 049).
