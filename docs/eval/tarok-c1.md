# Evaluation of tarok-c1

Written by `tools/eval_report.py` from `src/bots/results/eval/tarok-c1/` (spec 033, criterion 12). Do not edit by hand: run the script again.

Points per deal are the seat's paper reward × 50 (E1's unit), unless a table says otherwise.

## Run times

Each part's run time as its file records it (criterion 18). The runs used different thread counts; see each file.

| Part |  | run time |
|---|---|---|
| E1 | Strength ladder | 1 h 2 min |
| E8 | A paired comparison per contract | from E1's deals |
| E2 | Decision loss per kind | 1 h 48 min |
| E3 | Contract and claim table | not run |
| E4 | Fixed test hands | under 1 s |
| E5 | The user's games | not run |
| E7 | Team play | not run |
| G6 | The model against the playout bot | not run |

Total of the parts run: 2 h 51 min. Not run: E3, E5, E7, G6.

## E1. Strength ladder

The model against each opponent in the arena, choice rule `likely-before-play`, eight seatings per deal. h is half the paired difference per seating (D158); points per deal are h × 50.

| Opponent | h | interval | points per deal | interval | seed | deals × 8 seatings | engine | run time |
|---|---|---|---|---|---|---|---|---|
| random | +25.679 | +25.389 to +25.969 | +1283.93 | +1269.44 to +1298.43 | 33101 | 10,000 | 0.5.1 | 8 min 48 s |
| silent-random | +6.158 | +6.110 to +6.206 | +307.91 | +305.51 to +310.32 | 33102 | 10,000 | 0.5.1 | 8 min 0 s |
| rule-v0 | +0.099 | +0.093 to +0.104 | +4.94 | +4.65 to +5.22 | 33103 | 10,000 | 0.5.1 | 15 min 4 s |
| tarok-c2 | -0.010 | -0.016 to -0.005 | -0.52 | -0.79 to -0.25 | 33105 | 10,000 | 0.5.1 | 30 min 38 s |

## E8. A paired comparison per contract

From E1's deal files: in each deal and seat, the model alone in that seat against the opponent alone in it, on the same cards. Grouped by the contract that seat declared. Two differences, the model minus the opponent: the seat's paper entry, and its paper reward × 50 (the entry less the mean of the other three; D262).

Against rule-v0, declared by the model (seed 33103, 10,000 deals, 40,000 pairs, engine 0.5.1 as in E1):

| Contract | count | entry | interval | reward × 50 | interval |
|---|---|---|---|---|---|
| klop | 303 | -17.62 | -21.21 to -14.04 | +9.68 | +5.09 to +14.27 |
| tri | 1,323 | +15.68 | +13.91 to +17.45 | +14.98 | +12.75 to +17.20 |
| dve | 2,527 | -9.74 | -11.67 to -7.81 | -6.30 | -7.81 to -4.78 |
| ena | 15,844 | +6.02 | +5.23 to +6.82 | +11.58 | +10.80 to +12.36 |
| solo tri | 5,610 | +17.46 | +15.85 to +19.08 | +19.87 | +18.29 to +21.44 |
| solo dve | 1 | +75.00 | – to – | +90.00 | – to – |
| none | 14,392 | +7.39 | +6.88 to +7.91 | +6.48 | +5.80 to +7.15 |

Against rule-v0, declared by rule-v0 (seed 33103, 10,000 deals, 40,000 pairs, engine 0.5.1 as in E1):

| Contract | count | entry | interval | reward × 50 | interval |
|---|---|---|---|---|---|
| dve | 82 | +20.91 | +10.87 to +30.96 | +22.20 | +13.39 to +31.00 |
| ena | 1,877 | +7.57 | +4.73 to +10.41 | +16.60 | +14.08 to +19.12 |
| solo tri | 316 | +25.70 | +19.57 to +31.82 | +25.97 | +19.85 to +32.08 |
| solo dve | 90 | +31.61 | +21.01 to +42.21 | +32.13 | +21.43 to +42.83 |
| solo ena | 16 | +31.25 | -4.35 to +66.85 | +31.67 | -3.80 to +67.14 |
| none | 37,619 | +7.00 | +6.54 to +7.46 | +9.31 | +8.83 to +9.80 |

Against tarok-c2, declared by the model (seed 33105, 10,000 deals, 40,000 pairs, engine 0.5.1 as in E1):

| Contract | count | entry | interval | reward × 50 | interval |
|---|---|---|---|---|---|
| ena | 4,075 | -1.37 | -3.73 to +1.00 | -1.69 | -3.62 to +0.24 |
| solo tri | 3,880 | -3.85 | -6.43 to -1.27 | -3.33 | -5.90 to -0.76 |
| solo dve | 3 | +43.33 | -170.28 to +256.94 | -36.67 | -118.53 to +45.20 |
| none | 32,042 | -1.65 | -2.08 to -1.22 | -0.68 | -1.17 to -0.18 |

Against tarok-c2, declared by tarok-c2 (seed 33105, 10,000 deals, 40,000 pairs, engine 0.5.1 as in E1):

| Contract | count | entry | interval | reward × 50 | interval |
|---|---|---|---|---|---|
| ena | 8,343 | -2.31 | -3.84 to -0.78 | -1.27 | -2.66 to +0.11 |
| solo tri | 3,797 | -0.59 | -3.07 to +1.90 | -2.37 | -4.86 to +0.12 |
| solo dve | 1 | -120.00 | – to – | -120.00 | – to – |
| none | 27,859 | -1.85 | -2.26 to -1.45 | -0.78 | -1.28 to -0.29 |

## E2. Decision loss per kind

Positions from the model's self-play (1,000 deals), 500 per kind, seed 33201, engine 0.5.1. 16 redraws per action, at most 8 actions (the chosen one and the model's most likely others), one playout per redraw. The loss is the best mean minus the chosen one's in points per deal (reading 2), biased up; the cross-fitted loss is biased down. Positions without enough redraws: 0.

| Kind | positions | loss | interval | cross-fitted | over 5 points | chosen is best |
|---|---|---|---|---|---|---|
| bids | 500 | 5.14 | +3.82 to +6.45 | -2.02 | 22.4% | 71.0% |
| king calls | 500 | 12.32 | +10.95 to +13.69 | +0.35 | 52.0% | 36.4% |
| talon picks | 500 | 4.43 | +3.58 to +5.28 | -2.08 | 24.6% | 66.0% |
| discards | 500 | 9.35 | +7.74 to +10.96 | -0.12 | 46.4% | 33.2% |
| claims and kontras | 500 | 7.20 | +6.10 to +8.29 | +0.57 | 37.8% | 52.0% |
| card plays | 500 | 2.94 | +2.45 to +3.43 | +0.85 | 19.0% | 39.6% |

The three worst positions per kind:

| Kind | deal | step | seat | chosen | best | loss |
|---|---|---|---|---|---|---|
| bids | 119 | 5 | 2 | Bid(SoloTri) | Bid(SoloBrez) | 159.69 |
| bids | 135 | 5 | 0 | Bid(SoloTri) | Bid(SoloBrez) | 156.25 |
| bids | 284 | 4 | 3 | Bid(Ena) | Bid(Berac) | 136.04 |
| king calls | 342 | 7 | 3 | CallKing(Pik) | CallKing(Srce) | 91.25 |
| king calls | 130 | 5 | 0 | CallKing(Pik) | CallKing(Kriz) | 88.54 |
| king calls | 361 | 5 | 3 | CallKing(Pik) | CallKing(Kriz) | 79.38 |
| talon picks | 331 | 6 | 0 | TakePacket(Packet(1)) | TakePacket(Packet(0)) | 77.81 |
| talon picks | 244 | 7 | 1 | TakePacket(Packet(0)) | TakePacket(Packet(4)) | 62.40 |
| talon picks | 371 | 6 | 0 | TakePacket(Packet(0)) | TakePacket(Packet(1)) | 62.19 |
| discards | 52 | 8 | 1 | Discard(srce fant) | Discard(karo 3) | 257.92 |
| discards | 146 | 7 | 0 | Discard(karo 2) | Discard(srce 4) | 160.94 |
| discards | 362 | 7 | 0 | Discard(srce kaval) | Discard(pik 7) | 100.31 |
| claims and kontras | 78 | 10 | 2 | Announce(PagatUltimo) | Announce(Trula) | 104.38 |
| claims and kontras | 52 | 9 | 1 | Done | Announce(KraljUltimo) | 98.02 |
| claims and kontras | 192 | 10 | 1 | Done | Announce(Trula) | 82.50 |
| card plays | 5 | 44 | 0 | Play(kriz kralj) | Play(karo 4) | 50.62 |
| card plays | 433 | 44 | 0 | Play(kriz kralj) | Play(srce fant) | 41.87 |
| card plays | 415 | 51 | 2 | Play(srce dama) | Play(pik 8) | 35.00 |

## E3. Contract and claim table

Not run for this model: `contract-table.json` is missing.

## E4. Fixed test hands

20 hands with a named best action, each checked by playouts (spec 033, criterion 8). Seed of the playout bot 33400, engine 0.5.1. The model passes 12 of 20.

| Kind | hands | model | rule-v0 | playout bot 32:8 | playout bot 128:8 |
|---|---|---|---|---|---|
| bids | 1 | 0 | 0 | 1 | 1 |
| card plays | 5 | 3 | 4 | 5 | 5 |
| claims and kontras | 4 | 2 | 1 | 4 | 4 |
| discards | 3 | 1 | 3 | 3 | 3 |
| king calls | 2 | 2 | 2 | 2 | 2 |
| talon picks | 5 | 4 | 5 | 5 | 5 |
| all | 20 | 12 | 15 | 20 | 20 |

Hands the model fails:

| Hand | title | named | model | model's probability of the named |
|---|---|---|---|---|
| T5 | solo dve: take the mond, not the low packets | TakePacket(Packet(1)) | TakePacket(Packet(0)) | 5.1% |
| D1 | ena: put down the lone dama | Discard(pik dama) | Discard(srce 2) | 23.5% |
| A4 | announce valat with the twelve highest taroks | Announce(Valat) | Announce(Trula) | 0.1% |
| C3 | the partner wins the trick: give it the dama | Play(pik dama) | Play(pik 9) | 25.8% |
| C5 | do not put the skis on the partner's mond | Play(II) | Play(skis) | 18.5% |
| A1 | announce trula with all three trula cards and no valat in sight | Announce(Trula) | Announce(PagatUltimo) | 20.0% |
| B1 | bid berac with the lowest cards | Bid(Berac) | Pass | 0.0% |
| D3 | ena from seat 2: put down the lone dama | Discard(srce dama) | Discard(kriz 7) | 9.8% |

## E5. The user's games

Not run for this model: `user-games.json` is missing.

## E7. Team play

Not run for this model: `team-play.json` is missing.

## G6. The model against the playout bot

Not run for this model: `g6-search-<R>-<K>.json` is missing.
