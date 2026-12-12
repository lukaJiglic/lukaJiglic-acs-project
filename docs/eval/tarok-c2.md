# Evaluation of tarok-c2

Written by `tools/eval_report.py` from `src/bots/results/eval/tarok-c2/` (spec 033, criterion 12). Do not edit by hand: run the script again.

Points per deal are the seat's paper reward × 50 (E1's unit), unless a table says otherwise.

## Run times

Each part's run time as its file records it (criterion 18). The runs used different thread counts; see each file.

| Part |  | run time |
|---|---|---|
| E1 | Strength ladder | 1 h 4 min |
| E8 | A paired comparison per contract | from E1's deals |
| E2 | Decision loss per kind | 2 h 7 min |
| E3 | Contract and claim table | 3 min 48 s |
| E4 | Fixed test hands | under 1 s |
| E5 | The user's games | not run |
| E7 | Team play | 1 min 38 s |
| G6 | The model against the playout bot | 17 min 25 s |

Total of the parts run: 3 h 34 min. Not run: E5.

## E1. Strength ladder

The model against each opponent in the arena, choice rule `likely-before-play`, eight seatings per deal. h is half the paired difference per seating (D158); points per deal are h × 50.

| Opponent | h | interval | points per deal | interval | seed | deals × 8 seatings | engine | run time |
|---|---|---|---|---|---|---|---|---|
| random | +25.415 | +25.129 to +25.700 | +1270.74 | +1256.47 to +1285.01 | 33101 | 10,000 | 0.5.1 | 8 min 43 s |
| silent-random | +5.893 | +5.846 to +5.939 | +294.63 | +292.32 to +296.94 | 33102 | 10,000 | 0.5.1 | 9 min 54 s |
| rule-v0 | +0.089 | +0.083 to +0.095 | +4.47 | +4.17 to +4.76 | 33103 | 10,000 | 0.5.1 | 14 min 59 s |
| tarok-c1 | +0.018 | +0.013 to +0.024 | +0.92 | +0.64 to +1.20 | 33104 | 10,000 | 0.5.1 | 30 min 44 s |

## E8. A paired comparison per contract

From E1's deal files: in each deal and seat, the model alone in that seat against the opponent alone in it, on the same cards. Grouped by the contract that seat declared. Two differences, the model minus the opponent: the seat's paper entry, and its paper reward × 50 (the entry less the mean of the other three; D262).

Against rule-v0, declared by the model (seed 33103, 10,000 deals, 40,000 pairs, engine 0.5.1 as in E1):

| Contract | count | entry | interval | reward × 50 | interval |
|---|---|---|---|---|---|
| klop | 137 | -13.83 | -18.61 to -9.05 | +11.74 | +5.97 to +17.50 |
| tri | 1,569 | +13.94 | +12.11 to +15.76 | +14.04 | +12.06 to +16.02 |
| dve | 340 | -11.56 | -16.46 to -6.66 | -10.78 | -14.62 to -6.94 |
| ena | 20,586 | +5.59 | +4.86 to +6.31 | +8.97 | +8.26 to +9.67 |
| solo tri | 5,464 | +14.79 | +13.13 to +16.44 | +17.21 | +15.60 to +18.82 |
| none | 11,904 | +6.65 | +6.07 to +7.22 | +4.92 | +4.13 to +5.71 |

Against rule-v0, declared by rule-v0 (seed 33103, 10,000 deals, 40,000 pairs, engine 0.5.1 as in E1):

| Contract | count | entry | interval | reward × 50 | interval |
|---|---|---|---|---|---|
| dve | 18 | +19.44 | +2.27 to +36.62 | +18.24 | +4.08 to +32.40 |
| ena | 1,432 | +7.14 | +3.97 to +10.32 | +15.65 | +12.83 to +18.48 |
| solo tri | 318 | +19.72 | +13.63 to +25.80 | +19.72 | +13.64 to +25.79 |
| solo dve | 90 | +31.78 | +19.93 to +43.62 | +32.00 | +20.15 to +43.85 |
| solo ena | 16 | +36.88 | -6.33 to +80.08 | +36.87 | -6.33 to +80.08 |
| none | 38,126 | +7.10 | +6.62 to +7.58 | +8.52 | +8.01 to +9.02 |

## E2. Decision loss per kind

Positions from the model's self-play (1,000 deals), 500 per kind, seed 33201, engine 0.5.1. 16 redraws per action, at most 8 actions (the chosen one and the model's most likely others), one playout per redraw. The loss is the best mean minus the chosen one's in points per deal (reading 2), biased up; the cross-fitted loss is biased down. Positions without enough redraws: 0.

| Kind | positions | loss | interval | cross-fitted | over 5 points | chosen is best |
|---|---|---|---|---|---|---|
| bids | 500 | 7.20 | +5.38 to +9.01 | -1.73 | 25.8% | 65.6% |
| king calls | 500 | 9.81 | +8.68 to +10.93 | -2.24 | 49.4% | 42.4% |
| talon picks | 500 | 8.18 | +6.53 to +9.83 | -1.42 | 31.4% | 57.6% |
| discards | 500 | 10.00 | +8.52 to +11.47 | -1.33 | 44.0% | 34.6% |
| claims and kontras | 500 | 7.45 | +6.43 to +8.47 | -0.21 | 40.2% | 50.4% |
| card plays | 500 | 3.50 | +2.16 to +4.84 | +1.27 | 15.6% | 46.6% |

The three worst positions per kind:

| Kind | deal | step | seat | chosen | best | loss |
|---|---|---|---|---|---|---|
| bids | 341 | 6 | 1 | Bid(SoloTri) | Bid(SoloBrez) | 286.98 |
| bids | 186 | 5 | 2 | Bid(SoloTri) | Bid(SoloEna) | 125.62 |
| bids | 202 | 5 | 3 | Bid(SoloTri) | Bid(SoloBrez) | 121.88 |
| king calls | 610 | 6 | 3 | CallKing(Pik) | CallKing(Srce) | 75.83 |
| king calls | 437 | 7 | 2 | CallKing(Pik) | CallKing(Srce) | 63.44 |
| king calls | 11 | 5 | 1 | CallKing(Pik) | CallKing(Karo) | 63.44 |
| talon picks | 305 | 6 | 1 | TakePacket(Packet(0)) | TakePacket(Packet(1)) | 177.81 |
| talon picks | 162 | 6 | 2 | TakePacket(Packet(1)) | TakePacket(Packet(0)) | 146.56 |
| talon picks | 56 | 7 | 3 | TakePacket(Packet(0)) | TakePacket(Packet(1)) | 126.88 |
| discards | 369 | 8 | 1 | Discard(kriz 10) | Discard(srce kaval) | 140.31 |
| discards | 11 | 7 | 1 | Discard(pik 10) | Discard(karo dama) | 98.75 |
| discards | 95 | 9 | 0 | Discard(srce fant) | Discard(srce 2) | 97.50 |
| claims and kontras | 183 | 20 | 1 | Done | Kontra(Game) | 67.50 |
| claims and kontras | 421 | 11 | 0 | Done | Kontra(Game) | 64.90 |
| claims and kontras | 446 | 16 | 0 | Done | Kontra(Game) | 63.75 |
| card plays | 396 | 58 | 1 | Play(srce dama) | Play(pik 9) | 307.50 |
| card plays | 157 | 51 | 1 | Play(XVII) | Play(srce 4) | 62.50 |
| card plays | 183 | 53 | 2 | Play(VIII) | Play(XXI) | 49.06 |

## E3. Contract and claim table

The model's self-play and `rule-v0`'s on the same deals: 10,000 deals, seed 33701, engine 0.5.1.

Mean points are the declarer's paper entry (not reward × 50).

| Contract | model share | win | mean entry | rule-v0 share | win | mean entry |
|---|---|---|---|---|---|---|
| ena | 63.6% | 65.1% | +13.1 | 50.1% | 80.3% | +32.9 |
| solo dve | 0.0% | 100.0% | +95.0 | 0.9% | 87.1% | +58.5 |
| solo tri | 36.4% | 76.6% | +43.4 | 3.1% | 87.6% | +46.2 |
| dve | – | – | – | 32.6% | 79.5% | +23.7 |
| klop | – | – | – | 7.8% | – | – |
| solo ena | – | – | – | 0.1% | 84.6% | +75.4 |
| tri | – | – | – | 5.5% | 80.8% | +16.8 |

Claims per 100 deals and how often they were made:

| Bonus | side | model rate | made | rule-v0 rate | made |
|---|---|---|---|---|---|
| Trula | declarer's side | 5.3 | 93.2% | 5.7 | 83.5% |
| Trula | opponents | 0.0 | – | 0.8 | 65.8% |
| Kralji | declarer's side | 0.0 | – | 1.7 | 21.7% |
| Kralji | opponents | 0.0 | – | 0.0 | – |
| KraljUltimo | declarer's side | 0.0 | – | 0.0 | – |
| KraljUltimo | opponents | 0.0 | – | 0.0 | – |
| PagatUltimo | declarer's side | 5.4 | 92.8% | 0.0 | – |
| PagatUltimo | opponents | 0.0 | – | 0.0 | – |
| Valat | declarer's side | 0.0 | – | 0.0 | – |
| Valat | opponents | 0.0 | – | 0.0 | – |

Kontras per 100 deals and the success of the side that said them (levels said at least once by either):

| Target | level | model rate | success | rule-v0 rate | success |
|---|---|---|---|---|---|
| Game | kontra | 14.24 | 69.5% | 0.00 | – |
| Game | re | 3.92 | 53.3% | 0.00 | – |
| Game | sub | 0.96 | 58.3% | 0.00 | – |
| Game | mort | 0.32 | 50.0% | 0.00 | – |
| PagatUltimo | kontra | 0.30 | 56.7% | 0.00 | – |
| PagatUltimo | re | 0.06 | 33.3% | 0.00 | – |
| PagatUltimo | sub | 0.05 | 60.0% | 0.00 | – |

## E4. Fixed test hands

20 hands with a named best action, each checked by playouts (spec 033, criterion 8). Seed of the playout bot 33400, engine 0.5.1. The model passes 15 of 20.

| Kind | hands | model | rule-v0 | playout bot 32:8 | playout bot 128:8 |
|---|---|---|---|---|---|
| bids | 1 | 0 | 0 | 1 | 1 |
| card plays | 5 | 4 | 4 | 5 | 5 |
| claims and kontras | 4 | 3 | 1 | 4 | 4 |
| discards | 3 | 2 | 3 | 3 | 3 |
| king calls | 2 | 2 | 2 | 2 | 2 |
| talon picks | 5 | 4 | 5 | 5 | 5 |
| all | 20 | 15 | 15 | 20 | 20 |

Hands the model fails:

| Hand | title | named | model | model's probability of the named |
|---|---|---|---|---|
| T5 | solo dve: take the mond, not the low packets | TakePacket(Packet(1)) | TakePacket(Packet(0)) | 40.2% |
| D1 | ena: put down the lone dama | Discard(pik dama) | Discard(srce 3) | 6.0% |
| A4 | announce valat with the twelve highest taroks | Announce(Valat) | Announce(Trula) | 0.0% |
| C2 | keep the mond out of reach of the skis | Play(II) | Play(XXI) | 0.4% |
| B1 | bid berac with the lowest cards | Bid(Berac) | Pass | 0.0% |

## E5. The user's games

Not run for this model: `user-games.json` is missing.

## E7. Team play

3,574 deals of the model's self-play, 2,000 with a partner; seed 33801, engine 0.5.1. At each spot a teammate wins the trick so far.

Share of spots where the seat gives the teammate its highest-point card (of spots where the values differ), and the mean card points given (of all spots):

| Group | side | partner | spots | where values differ | model | rule-v0 | random | model points | rule-v0 points | random points |
|---|---|---|---|---|---|---|---|---|---|---|
| with a partner | declarer's side | hidden | 3,987 | 3,025 | 31.8% | 58.1% | 34.2% | 2.08 | 2.75 | 2.16 |
| with a partner | declarer's side | known | 4,907 | 2,955 | 31.0% | 60.1% | 36.6% | 1.71 | 2.30 | 1.83 |
| with a partner | opponents | hidden | 2,509 | 1,569 | 26.4% | 37.2% | 36.7% | 1.63 | 1.84 | 1.79 |
| with a partner | opponents | known | 4,208 | 2,407 | 27.1% | 63.4% | 37.9% | 1.64 | 2.22 | 1.79 |
| declarer alone | opponents | hidden | 17 | 14 | 14.3% | 42.9% | 43.8% | 1.29 | 2.06 | 1.98 |
| declarer alone | opponents | known | 12,049 | 7,274 | 34.4% | 65.9% | 36.0% | 1.80 | 2.29 | 1.80 |

Share of spots where the seat takes the trick from the teammate (of spots where it can take it or leave it):

| Group | side | partner | spots | model | rule-v0 | random |
|---|---|---|---|---|---|---|
| with a partner | declarer's side | hidden | 1,592 | 66.5% | 93.7% | 47.9% |
| with a partner | declarer's side | known | 1,000 | 80.8% | 76.5% | 52.3% |
| with a partner | opponents | hidden | 684 | 58.9% | 98.2% | 46.8% |
| with a partner | opponents | known | 921 | 58.0% | 75.0% | 51.4% |
| declarer alone | opponents | hidden | 4 | 25.0% | 100.0% | 40.4% |
| declarer alone | opponents | known | 2,765 | 51.9% | 78.2% | 47.3% |

Every lead of the called suit, by the leader's role and the trick (criterion 14):

| Leader | leads | mean trick | in tricks 1 to 3 |
|---|---|---|---|
| declarer | 1,615 | 5.4 | 38.3% |
| opponent | 1,770 | 6.2 | 24.9% |
| partner | 1,261 | 6.2 | 29.1% |

The same deals played out by `rule-v0` in all seats (seed 33801, engine 0.5.1): the declarer side's card points and wins, the model's play minus `rule-v0`'s.

| Group | deals | card points | interval | wins | interval |
|---|---|---|---|---|---|
| with a partner | 2,000 | +0.56 | +0.22 to +0.89 | -0.002 | -0.022 to +0.018 |
| declarer alone | 1,574 | +1.97 | +1.57 to +2.36 | +0.043 | +0.021 to +0.065 |

## G6. The model against the playout bot

The model against the playout bot (`rule-v0` playouts on redrawn deals, D251). h is the model minus the bot; no pass or fail (G6). The time per decision is wall time on one thread.

| Budget | h | interval | points per deal | interval | time per decision | seed | size | engine | run time |
|---|---|---|---|---|---|---|---|---|---|
| 32 redraws, cap 8 | +0.237 | +0.088 to +0.385 | +11.8 | +4.4 to +19.3 | 4.4 ms | 33601 | 1,000 deals × 8 | 0.5.1 | 5 min 36 s |
| 128 redraws, cap 8 | +0.223 | +0.066 to +0.380 | +11.1 | +3.3 to +19.0 | 14.9 ms | 33601 | 1,000 deals × 8 | 0.5.1 | 11 min 50 s |
