# 033 — the evaluation suite

Status: **approved** (2026-12-10, D255 to D260); **built**, but E5 is not run: the redraw, E1, E3, E7 and E8 built 2026-12-10; E1 and E8 run for `tarok-c2` and `tarok-c1`, E3 and E7 for `tarok-c2`, 2026-12-11. E2: 500 positions per kind, 16 redraws (D256). Test hands by Claude, read by the user (D257). Record export in Settings (D258). G6 at 32 and 128 redraws (D259). Order of the parts as open point F (D260). The playout bot and G6, E2, E4, E5 and E6 built 2026-12-12; G6 and E2 run for `tarok-c2`, E2 for `tarok-c1` (D288 D), E4 run and E6 written for both models, 2026-12-12. E5 waits for the user's export.

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

One set of scripts that says how strong a model is and where it is weak, and writes it into one file per model for the course report. Eight parts: the six of D215 and two of D244. Plus the playout bot of D251, which the suit needs for the redrawn positions and which is G6's search benchmark.

## Why

- D215: spec 033 with all six parts (strength ladder, decision loss per phase, contract and claim table, fixed test hands, the user's games, one report).
- D244: two more parts, team play (D245) and a paired comparison per contract.
- D251: a playout bot in Rust for G6, the first step of search in play (D252).
- D246 decides on separate networks per contract only from this spec's numbers. D245 decides the team-play fixes from them.
- The report's results section (R13, spec 030) needs these tables. G6 is T0 and has no bot yet.

## What exists (checked in the code, 2026-12-10)

- `src/bots/src/arena.rs` and `src/bin/arena.rs`: a match of A against B in eight seatings per deal (A alone in seat k, then B alone in seat k), the paired half-difference h with its interval, behaviour per side (contracts as declarer, win rates), a deal file and replayable records. Bots: `random`, `silent-random`, `rule-v0`, `net` with a weight file and a choice rule.
- `src/bots/tests/claims_measure.rs`: claims and failed claims per bonus and side, three choice modes. `tests/king_calls.rs`: king calls per suit.
- `src/train/tarok_train/signals.py` (spec 024): a playout check of Q on forked states with the true hidden cards. Nothing redraws hidden cards.
- `src/engine`: `Game::with_rules(deal, dealer, radelci, rules)` and `apply` check every action; `record.rs` replays a record. A deal with the hidden cards redrawn can be checked by replaying the public actions on it: an illegal action refuses the draw.
- The app keeps the record of a finished deal for its review (spec 023). It has no export of records.
- Models: `models/tarok-c1`, `models/tarok-c2` (f16 weight files with MODEL.md).

## Readings (Claude's, to be confirmed)

1. A redrawn position keeps everything the seat to act knows: its own cards, every public action, the talon when it was shown, and its own discard. The other hidden cards are dealt again at random, avoiding what the public play rules out (a suit a seat failed to follow; taroks after a seat failed to trump), and the draw is kept only if every public action replays as legal on it. A seat's own earlier choices are its own and stay.
2. Loss of a decision (E2) is in points per deal: the mean deal score of the best action minus that of the chosen action, each by playouts on redrawn positions, all four seats played by the model under test with its likely choice. A loss is never below zero by definition of "best"; the noise of the playouts is reported with it.
3. Team play (E7) is measured on positions from the model's own self-play, for both sides: the declarer with the partner, and the opponents with each other. The model's choice is compared with what `rule-v0` and a random legal play would choose in the same position. Teammates are taken from the true deal; each count is split by whether the partner is public yet.
4. The playout bot (D251) chooses by playouts: for each legal action, a number of redrawn positions, each played to the end by `rule-v0` in all seats; it takes the action with the best mean score for its side. Its budget is fixed per decision, so a match states it.
5. A model is named by its weight file. Every number states the model, the seed and the engine version.

## Acceptance criteria

### The redraw (the base of E2, E4, E5 and the playout bot)

1. `src/bots/src/redraw.rs`: from a game and a seat, a deal with that seat's knowledge kept and the rest redrawn (reading 1), seeded. Tests: 10,000 positions from seeded deals at every phase; every redrawn deal replays the public actions as legal; the seat's own cards, the shown talon and its discard are kept.
2. The redraw is fair: on 10,000 early positions (before the first trick) the share of each hidden card in each other seat is within 1 percentage point of the share by counting.
3. The redraw honours what the play rules out: a test with a seat known to be void in a suit never gives it a card of that suit.

### E1. Strength ladder

4. `tools/eval_ladder.py`: one model against random, silent random, `rule-v0`, `tarok-c1` and `tarok-c2` (the arena, choice rule `likely-before-play`, 10,000 deals × 8 seatings each, evaluation seeds listed in the script, none used in training). It writes one JSON file per match and a table with h, its interval and points per deal.

### E2. Decision loss per phase

5. `src/bots/src/bin/decision_loss.rs`: a fixed set of positions per kind (bids, king calls, talon picks, discards, claims and kontras, card plays), drawn from the model's self-play with a fixed seed. For each: the loss of the chosen action (reading 2), with the count of redraws and playouts per action as arguments.
6. Output per kind: the number of positions, the mean loss with its interval, the share of decisions losing more than 5 points per deal, and the ten worst positions with the chosen and the best action.

### E3. Contract and claim table

7. From the model's self-play (all four seats) and `rule-v0`'s self-play, 10,000 deals each, seed fixed: per contract, how often it is played, the declarer's win rate and mean points; per bonus and side, the claim rate and success rate; per kontra level, the rate and success. Side by side for the two.

### E4. Fixed test hands

8. `src/bots/tests/test_hands/`: at least 20 hand-built positions with a clear best action, each with a source or the reason in a comment, each checked by playouts (at least 64 redraws) that the named action is best by at least 2 points per deal. Examples: a talon packet holding the called king; a kralji claim with all four kings; taking a trick with the škis to save the mond.
9. Output: the pass rate of the model (its likely choice is the named action), per kind of position.

### E5. The user's games

10. The app gets "Izvozi zapise iger" in Settings: one JSON file with the records it keeps. No other app change.
11. `src/bots/src/bin/user_games.rs` reads such a file and gives E2's loss for every move of the agent's seats in it, and the user's own moves as a second table.

### E6. One report

12. `tools/eval_report.py` writes `docs/eval/<model>.md` from the JSON files of E1 to E8 and the playout bot: one section per part, each table with its seed, its size and the engine version. Run for `tarok-c1` and `tarok-c2`.

### E7. Team play (D245)

13. On 2,000 self-play deals of the model with a partner (tri, dve, ena), for every card play where a teammate wins the trick so far and the player has a choice: the mean card points played and the share of plays of the highest-point legal card ("smearing"); for every play where a teammate wins the trick so far and a lower legal card would leave it so: the share of plays that take the trick from the teammate. Both for the model, `rule-v0` and random legal play in the same positions; split by side and by whether the partner is public.
14. On the same deals: who leads the called suit and when (by side, by trick number), and the declarer side's card points against the same deals played by `rule-v0` in all seats.

### E8. A paired comparison per contract (D244)

15. From E1's deal files: for each deal and seat k, A alone in seat k against B alone in seat k (the same cards). Grouped by the contract that seat declared (as A, and as B): the count, and the mean of A's score minus B's score with its interval. Against `rule-v0` and `tarok-c2`.

### The playout bot (D251, G6)

16. `src/bots/src/search.rs`: `BotKind::Search` with a budget (redraws per action, a cap on actions by `rule-v0`'s order when there are more), reading 4. Deterministic with a seed. A test: it never chooses an illegal action in 1,000 seeded deals; on the fixed test hands of criterion 8 it passes more than `rule-v0`.
17. G6: the model against the playout bot at a fixed budget, at least 1,000 deals × 8 seatings, h with its interval, the budget and the time per decision stated. No pass or fail (G6).

### All parts

18. Each script states its run time. The whole suite for one model runs on the CPU while the GPU trains (D232); its total time is measured and reported.
19. Tests are written from the criteria before the code (D73). Planted faults, each caught by a named test: a redraw that gives a void seat a card of its suit; the loss taken against the worst action; a smear counted when an opponent wins the trick; the paired comparison grouped by B's contract for A.
20. `docs/architecture.md` names the suite and the playout bot. A separate Opus review pass over the diff before each commit.

## Open points (Batch 47)

- A. Approve the criteria.
- B. Size of E2: positions per kind, redraws and playouts per action (CPU time).
- C. Who writes the fixed test hands of E4.
- D. The record export of E5 (an app change in T0).
- E. The budget of the playout bot for G6.
- F. Order of the parts.

## Results

### The redraw (criteria 1 to 3), built 2026-12-10

`src/bots/src/redraw.rs`. Tests in `src/bots/tests/redraw.rs`, 9 tests, about 50 s in release.

| Criterion | Test | Result |
|---|---|---|
| 1 | `c01_a_redrawn_game_looks_the_same_to_the_seat_and_replays`: 10,000+ positions at every phase, from `rule-v0`, random play, and random play with the switch for odprti berač and barvni valat on. Every redraw replays as legal, has the same public events and legal actions, and gives the seat the same encoded view (`encode::observe`: tokens, state, mask). | pass |
| 1 | `c01_the_split_of_the_taken_packet_is_not_kept`: an opponent does not know which taken talon cards the declarer put down. Each such card is kept and put down in its redraws. | pass |
| 2 | `c02_the_redraw_is_fair_before_the_first_trick`: 40,000 redraws in the bidding; each hidden card within 1 point of 12/42 per seat and 6/42 in the talon. | pass |
| 2 | `c02_ten_thousand_early_positions_share_by_counting`: 10,000 positions before the talon, 4 redraws each; per card and seat within 1 point of the share by counting. | pass |
| 2, 3 | `c02_…_after_the_talon` and `c03_…_late_in_the_play`: the draw against a reference that applies no rule and keeps a shuffle only if the engine replays the game. Each card's share per place within 5 standard errors, 1,500 draws each, 7 positions. | pass |
| 3 | `c03_a_seat_known_void_in_a_suit_never_gets_it`: 1,000+ redraws with a shown void. | pass |
| 1, 3 | `c01_every_seat_redraws_along_whole_deals_of_every_contract`: 1,500 random deals, every seat; 29,512 redraws, 4,128 of them in klop or berač play. No failed redraw; at most 15 tries. | pass |

Departures from reading 1, found by the review pass:
- The taken packet cards that are neither played nor shown are hidden from the opponents. They may lie only in the declarer's hand or among the hidden discards. The first version kept the true split.
- The draw is exact. The hidden cards are grouped by the places they may take; the fillings are counted and each class's split drawn by its share. The first version fell back to a seat-by-seat deal late in the play, which was off by up to 21 points on one card.
- In klop and berač the play rules out more than voids: a seat that played under the winning card held no legal card that beats it, and a seat that played the pagat held no other legal card. Both are applied before the draw. Without them some late berač positions ran out of tries.
- "Uniform" is over the states that agree with what the seat saw: the deal and, for an opponent, which cards the declarer put down.
- What the round of announcements says about the called king and the pagat is left to the replay. That costs at most 15 tries in the whole-deal test.

Planted faults (criterion 19): the old packet rule fails 3 tests; a split drawn without its count fails 3; voids read from the wrong seat fail `c03_a_seat_known_void…`; the klop and berač bans left out fail the whole-deal test (52 tries).

Three review passes (Opus subagents) read the module; each finding above was fixed and tested.

### E1 and E8: `tools/eval_ladder.py` (criteria 4 and 15), built 2026-12-10

- One model against random, silent random, `rule-v0`, `tarok-c1` and `tarok-c2` in the arena, 10,000 deals × 8 seatings, both nets under `likely-before-play`. Seeds 33101 to 33105, one per opponent. A model is not matched against itself.
- Files go to `src/bots/results/eval/<label>/`: one summary per match, `ladder.json`, `paired.json`. The deals files (12 MB each) stay local.
- E8 reads the deals files of the matches against `rule-v0` and `tarok-c2`. Per deal and seat: A alone in that seat against B alone in it.
- Departure, accepted (D262): E8 gives two columns. "Entry" is A's paper entry minus B's for the seat. An opponent's entry is 0 in a normal contract, so this column shows mostly the declarer's side. "Relative" is the seat's reward difference × 50, E1's unit; it also shows a defender's play. The spec says "score" without a unit.
- Tests: `tools/tests/test_eval_ladder.py`, 10 tests. Smoke run with 20 deals per opponent: all matches ran and all records replayed.
- Run time with 12 threads, measured on the run for `tarok-c2`: 9 to 15 min against a fixed bot, 31 min against a net. In all 64 min; the earlier estimate of 2.5 h was too high.

**Run for `tarok-c2`** (2026-12-11, engine 0.5.1; `src/bots/results/eval/tarok-c2/ladder.json`, `paired.json` and one summary per match). E1, 10,000 deals × 8 seatings per opponent:

| Opponent | Seed | h | Interval of h | Points per deal | Interval |
|---|---|---|---|---|---|
| random | 33101 | +25.41 | +25.13 to +25.70 | +1,270.7 | +1,256.5 to +1,285.0 |
| silent random | 33102 | +5.893 | +5.846 to +5.939 | +294.6 | +292.3 to +296.9 |
| `rule-v0` | 33103 | +0.0893 | +0.0833 to +0.0953 | +4.47 | +4.17 to +4.76 |
| `tarok-c1` | 33104 | +0.0184 | +0.0128 to +0.0240 | +0.92 | +0.64 to +1.20 |

- `tarok-c2` is ahead of every opponent; no interval reaches zero.
- The two net matches repeat spec 032 on new seeds: there +4.3 points against `rule-v0` (seed 32100) and +0.9 against `tarok-c1` (seed 32400).
- Inferred, not checked: random loses so much because it bids high contracts and loses them.

E8, against `rule-v0` (seed 33103), 40,000 seat-deals. Grouped by what the seat declared when `tarok-c2` sat in it alone among three `rule-v0`:

| Contract | Seat-deals | Entry | Interval | Relative | Interval |
|---|---|---|---|---|---|
| klop | 137 | −13.8 | −18.6 to −9.1 | +11.7 | +6.0 to +17.5 |
| tri | 1,569 | +13.9 | +12.1 to +15.8 | +14.0 | +12.1 to +16.0 |
| dve | 340 | −11.6 | −16.5 to −6.7 | −10.8 | −14.6 to −6.9 |
| ena | 20,586 | +5.6 | +4.9 to +6.3 | +9.0 | +8.3 to +9.7 |
| solo tri | 5,464 | +14.8 | +13.1 to +16.4 | +17.2 | +15.6 to +18.8 |
| did not declare | 11,904 | +6.6 | +6.1 to +7.2 | +4.9 | +4.1 to +5.7 |

Grouped by what the seat declared when `rule-v0` sat in it alone among three `tarok-c2`:

| Contract | Seat-deals | Entry | Interval | Relative | Interval |
|---|---|---|---|---|---|
| dve | 18 | +19.4 | +2.3 to +36.6 | +18.2 | +4.1 to +32.4 |
| ena | 1,432 | +7.1 | +4.0 to +10.3 | +15.7 | +12.8 to +18.5 |
| solo tri | 318 | +19.7 | +13.6 to +25.8 | +19.7 | +13.6 to +25.8 |
| solo dve | 90 | +31.8 | +19.9 to +43.6 | +32.0 | +20.2 to +43.8 |
| solo ena | 16 | +36.9 | −6.3 to +80.1 | +36.9 | −6.3 to +80.1 |
| did not declare | 38,126 | +7.1 | +6.6 to +7.6 | +8.5 | +8.0 to +9.0 |

- Both columns are A's result minus B's in the same seat with the same cards; positive favours `tarok-c2`. A group is the contract of one side only. The other side may have bid differently in that seat, so a row is not the value of the contract itself.
- "Relative" is a whole difference, A alone minus B alone. E1's h is half of that difference. So the mean of "relative" over all seat-deals is twice E1's points per deal: 8.93 against 4.47.
- `tarok-c2` declares in 70% of the seats it holds among three `rule-v0`. `rule-v0` declares in 5% of the seats it holds among three `tarok-c2`.
- In the relative column `tarok-c2` is ahead in every group but its 340 dve. `rule-v0`'s 16 solo ena show no difference.
- On the cards of those 340 dve, `rule-v0` in the same seat passes in 332 and plays ena in 8. The seat then scores 10.8 points more.
- Its largest gains are on its solo tri (+17.2) and tri (+14.0). Ena gives about half of the total: 20,586 seat-deals at +9.0.
- It is also ahead where it did not declare (+4.9): as partner or defender. In 11,881 of those 11,904 seat-deals `rule-v0` did not declare there either.
- In the 137 klop seat-deals the seat with `rule-v0` in it never played klop. So the entry column compares a klop entry with a normal one. Too few to read further.

**Run for `tarok-c1`** (2026-12-11, engine 0.5.1, 63 min; `src/bots/results/eval/tarok-c1/`). E1:

| Opponent | Seed | h | Interval of h | Points per deal | Interval |
|---|---|---|---|---|---|
| random | 33101 | +25.68 | +25.39 to +25.97 | +1,283.9 | +1,269.4 to +1,298.4 |
| silent random | 33102 | +6.158 | +6.110 to +6.206 | +307.9 | +305.5 to +310.3 |
| `rule-v0` | 33103 | +0.0987 | +0.0931 to +0.1044 | +4.94 | +4.65 to +5.22 |
| `tarok-c2` | 33105 | −0.0104 | −0.0159 to −0.0049 | −0.52 | −0.79 to −0.25 |

- `tarok-c1` loses to `tarok-c2`, as `tarok-c2`'s own match on seed 33104 shows (+0.92 for `tarok-c2`).
- Against `rule-v0` both models played the same deals (seed 33103). `tarok-c1` scores +4.94, `tarok-c2` +4.47. Spec 032 found the same order on seed 32100. The paired interval of this difference is not computed here.

E8 against `rule-v0`, grouped by `tarok-c1`'s contract (relative column):

| Contract | Seat-deals | Relative | Interval |
|---|---|---|---|
| klop | 303 | +9.7 | +5.1 to +14.3 |
| tri | 1,323 | +15.0 | +12.8 to +17.2 |
| dve | 2,527 | −6.3 | −7.8 to −4.8 |
| ena | 15,844 | +11.6 | +10.8 to +12.4 |
| solo tri | 5,610 | +19.9 | +18.3 to +21.4 |
| did not declare | 14,392 | +6.5 | +5.8 to +7.2 |

- One solo dve is left out of the table. The groups by `rule-v0`'s contract are in `paired.json`; every interval there lies above zero except the 16 solo ena.
- As with `tarok-c2`, its dve is the one group where `rule-v0` in the same seat does better. `tarok-c1` declares dve 7 times as often (2,527 seat-deals against 340).

E8 against `tarok-c2` (seed 33105), relative column:

| Grouped by | Contract | Seat-deals | Relative | Interval |
|---|---|---|---|---|
| `tarok-c1`'s contract | ena | 4,075 | −1.7 | −3.6 to +0.2 |
| `tarok-c1`'s contract | solo tri | 3,880 | −3.3 | −5.9 to −0.8 |
| `tarok-c1`'s contract | did not declare | 32,042 | −0.7 | −1.2 to −0.2 |
| `tarok-c2`'s contract | ena | 8,343 | −1.3 | −2.7 to +0.1 |
| `tarok-c2`'s contract | solo tri | 3,797 | −2.4 | −4.9 to +0.1 |
| `tarok-c2`'s contract | did not declare | 27,859 | −0.8 | −1.3 to −0.3 |

- Solo dve (3 and 1 seat-deals) is left out.
- The loss is small and spread. Only `tarok-c1`'s own solo tri and the seats that did not declare have intervals below zero.

### E3: `src/bin/contract_table.rs` (criterion 7), built 2026-12-10

- The model's self-play and `rule-v0`'s self-play on the same deals: per contract the share, the declarer's win rate and mean points; per bonus and side the claim rate and success rate; per kontra level on each target the rate and the success of the side that said it.
- Claim rates are given per deal and per normal-contract deal, since the two bots play different contract mixes. A bonus wiped out by a valat counts as a claim but in neither success nor failure, and its kontras are left out.
- Tests: `src/bots/tests/contract_table.rs`, 4 tests, about 90 s (the kontra test plays `tarok-c2`). Run time: 300 deals in 7 s, so 10,000 in about 4 min.

**Run for `tarok-c2`** (2026-12-11; 10,000 deals, seed 33701, engine 0.5.1, 228 s; `src/bots/results/eval/tarok-c2/contract-table.json`):

| Contract | `tarok-c2` share | win % | mean points | `rule-v0` share | win % | mean points |
|---|---|---|---|---|---|---|
| ena | 63.6% | 65.1 | 13.1 | 50.1% | 80.3 | 32.9 |
| solo tri | 36.4% | 76.6 | 43.4 | 3.1% | 87.6 | 46.2 |
| dve | – | | | 32.6% | 79.5 | 23.7 |
| tri | – | | | 5.5% | 80.8 | 16.8 |
| klop | – | | | 7.8% | | |
| solo dve, solo ena | 0.01% | | | 1.0% | | |

- `tarok-c2` bids almost only ena and solo tri (one solo dve in 10,000 deals). It never plays klop, tri or dve.
- Its claims: trula 5.3 per 100 deals (93% made) and pagat ultimo 5.4 (93% made), both by the declarer's side. The opponents never claim. `rule-v0` also claims kralji (1.7, 22% made) and never pagat ultimo.
- Kontra on the game in 14.2 of 100 deals, made 69.5%; re 3.9 (53%), sub 1.0, mort 0.3. `rule-v0` never says kontra.

### E7: `src/bin/team_play.rs` (criteria 13 and 14), built 2026-12-10, widened 2026-12-11 (D263)

- Teams in every contract with a declarer (D263), in three groups: with a partner (tri, dve, ena); declarer alone (solo, valat, the called king in the talon or the declarer's hand), where the three defenders are a team; berač, where they are too. The two seats not called are a team in the first group. Klop has no teams.
- Deals are played until 2,000 have a partner; every other deal with a declarer on the way is kept. At each spot (a teammate wins the trick so far, the seat has more than one legal card) three choices: the model's card, `rule-v0`'s card in the same view, and random legal play.
- Accepted departures (D262):
  - The share of highest-point cards counts only spots where the legal cards differ in value (about half of all spots tie).
  - The share of takes from the teammate counts only spots where some legal card takes and some does not (four in five spots have no such choice).
  - Criterion 14 plays the model's own deal out from the first card with `rule-v0` in all seats (same contract, talon, discards and announcements), by group: the declarer side's card points and whether the declarer won. Comparing whole `rule-v0` deals compared different declarers in most deals.
- Berač has no spots: each seat must beat the trick if it can, so no seat can choose to leave it with a teammate. Its deals enter criterion 14 by the declarer's result only. Card points are compared only in deals they decide, so not in valat, barvni valat or berač, which stop early. (Found by the review pass.)
- Tests: `src/bots/tests/team_play.rs`, 7 tests, over `rule-v0` games (klop and the contracts with a called king) and random games (mostly valat, some solo brez, berač and odprti berač). The test states the groups from the start deal: a partner is a seat other than the declarer dealt the called king. Run time: 349 deals in 12 s, so the full run takes about 2 min.
**Run for `tarok-c2`** (2026-12-11; 3,574 deals with a declarer, 2,000 with a partner, seed 33801, engine 0.5.1, 98 s; `src/bots/results/eval/tarok-c2/team-play.json`). Share of spots where the seat gives a winning teammate its highest-point card (of spots where the values differ):

| Group, side | Spots with a choice of value | `tarok-c2` | `rule-v0` | random |
|---|---|---|---|---|
| with a partner, declarer's side, partner hidden | 3,025 | 31.8% | 58.1% | 34.2% |
| with a partner, declarer's side, partner known | 2,955 | 31.0% | 60.1% | 36.6% |
| with a partner, opponents, partner hidden | 1,569 | 26.4% | 37.2% | 36.7% |
| with a partner, opponents, partner known | 2,407 | 27.1% | 63.4% | 37.9% |
| declarer alone, opponents, partner known | 7,274 | 34.4% | 65.9% | 36.0% |

- `tarok-c2` smears at about the rate of random play, slightly below it in every group (by 1.6 to 11 points). The model's share is a sample and its spots cluster within deals; no interval is given. `rule-v0` smears 1.8 to 2.3 times as often, except among opponents with the partner hidden (1.4 times).
- This measures one part of what the user saw (D263): the agent does not give a winning teammate its points. It does not measure the other failures of cooperation (leads, signals, keeping a teammate's trick).
- Where it can either take the trick from the teammate or leave it, `tarok-c2` takes it in 52% to 81% of spots, random 47% to 52%, `rule-v0` 75% to 98%. Taking is not always wrong, so this column is read with the smearing one.
- Criterion 14, the same deals played out by `rule-v0` in all seats from the first card: with a partner the declarer's side gets +0.6 card points (+0.2 to +0.9) under `tarok-c2`'s play and wins as often (−0.2 of 100, −2.2 to +1.8). With the declarer alone it gets +2.0 card points (+1.6 to +2.4) and wins 4.3 more of 100 (+2.1 to +6.5). All four seats change in the play-out, so this does not split declarer from defence: weaker defenders and a stronger lone declarer explain it equally. The group with a partner argues against smearing alone as the cause: there the opponents smear far less than `rule-v0`'s (27% against 63%), yet the difference is only +0.6.
- Model self-play has no berač, so the berač group is empty.

Planted faults (criterion 19): E8 grouped by B's contract for A fails `test_c15_grouped…`; a spot counted when an opponent wins the trick fails `c13_a_spot_is_exactly…`; teams only with a partner fails 2 tests; berač counted as a declarer alone fails 3. Two review passes (Opus subagents); their findings are fixed.

The suite's files read the whole game, as the arena does: they measure games and play no seat. Spec 011's test that no bot source names the game now leaves them out, with that reason. The playout bot (D251) plays a seat, so it must redraw from its own view; its step adds a view-based entry to the redraw, in a file the check scans.

### The playout bot and G6: `src/search.rs`, `src/bin/g6.rs` (criteria 16 and 17), built 2026-12-12

- `SearchBot` with a `Budget` (redraws per action, a cap on actions). The name is `search:R:K`. At each decision with more than one legal action it takes `rule-v0`'s choice first, then asks `rule-v0` again with the earlier answers removed until the cap is reached (slot order when there are no more than the cap). Each candidate is played out by `rule-v0` in all four seats on the same redraws. It takes the best mean of its seat's paper reward; a tie goes to the earlier candidate. A single legal action is played without a search. To ask `rule-v0` again on a narrowed set, `rule_v0::decide` gives its answer without the legality check of `act`; an answer outside the set ends the list in slot order. The debug build's check fired there; release play did not change.
- Departure: criterion 16 names `BotKind::Search`. The bot is a separate type (`SearchBot`, `SearchMaker` for the arena) instead. The training binding matches `BotKind` without a catch-all arm, so a new variant would break its build. This is for the user to confirm.
- The redraw now reads only the seat's views: `Redrawer::from_view(public, private)`. `Redrawer::new(game, seat)` calls it with the game's views. The replay of the public actions is rebuilt from the public event list (the seat's own hidden discards first, then the shown ones). A fingerprint test keeps the draws of the first version: 14,255 draws, the same hash before and after.
- Departure from the note under E7: the redraw and the bot are not in the strict scan of spec 011, because they build and replay their own redrawn games. A new test (`c16_the_playout_bot_never_reads_the_full_view`) bans any call of the full view in both files. Two tests check that two true games that look the same to the seat give the same draws and the same choice.
- Tests: `src/bots/tests/search.rs`, 6 tests (about 2 s): no illegal action in 1,000 seeded deals at budget 2:3 against `rule-v0` and random seats, including berač, odprti berač, valat and klop (8,321 searched decisions); the same seed gives the same play; the best mean is checked against the referee's own playout (`team_cost::playout_value`); candidates stay within the cap with `rule-v0`'s choice first; the choice ignores swapped hidden cards; the budget name. The part "passes more than `rule-v0` on the test hands" is in `tests/test_hands/main.rs` with E4.
- Planted faults: the worst mean taken instead of the best fails `c16_it_takes_the_best…` and the 1,000-deal test; playouts scored for the next seat fail `c16_it_takes_the_best…`; the first legal action first instead of `rule-v0`'s fails the candidate test.
- Cost: about 40 µs per `rule-v0` playout on one thread.

**G6 for `tarok-c2`** (2026-12-12; 1,000 deals × 8 seatings, seed 33601, 6 threads, engine 0.5.1, model choice rule `likely-before-play`; `src/bots/results/eval/tarok-c2/g6-search-*.json`). h is `tarok-c2` minus the playout bot (D158):

| Budget | h | interval | points per deal | time per searched decision | run time |
|---|---|---|---|---|---|
| 32 redraws, cap 8 | +0.237 | +0.088 to +0.385 | +11.8 | 4.4 ms | 336 s |
| 128 redraws, cap 8 | +0.223 | +0.066 to +0.380 | +11.1 | 14.9 ms | 710 s |

- `tarok-c2` is ahead of the playout bot at both budgets. Four times the redraws does not close the gap. For scale: in E1 `tarok-c2` is +4.5 points per deal ahead of `rule-v0` itself (seed 33103). The two matches differ in seed and size, so this is no direct comparison, but the playout bot does not look stronger than `rule-v0`.
- The time per decision is wall time on one thread; six threads ran at once. About 222,000 searched decisions per run; no decision lacked a redraw; 80 of 80 exported records replay.
- The playout bot plays more contracts than `tarok-c2`: berač in 3% of its declarer games (63% to 65% won), solo dve 3% to 4%, solo ena, solo brez. It says kontra 1.9 times per game, `tarok-c2` 0.6. A likely cause, inferred and not measured: `rule-v0` as the finisher defends berač and answers kontras weakly, so the playouts overrate both.


### E2: `src/decision_loss.rs`, `src/bin/decision_loss.rs` (criteria 5 and 6), built 2026-12-12

- Positions: 1,000 deals of the model's self-play (choice rule `likely-before-play`), 500 positions per kind drawn from them with a fixed seed. The chosen action is the model's most likely one in the true view. The candidates are the chosen one and the model's most likely others, at most 8 (`--cap`). Each candidate is played out on the same 16 redraws (`--draws`), the model in all four seats with its most likely action. The value is the seat's paper reward × 50, E1's unit.
- Two readings of the loss per position. The loss: the best mean minus the chosen mean on all redraws (reading 2). It is never below zero and biased up, since the best is picked on the same redraws. The cross-fitted loss: the best picked on one half of the redraws and measured on the other, both ways, averaged. It is biased down and can be below zero. The interval is ±1.96 SE, the SE clustered by deal. Each deal gives at most one position per kind, so here it equals the plain SE.
- Departure: criterion 5 names "redraws and playouts per action" as arguments. There is one playout per redraw: the finisher is the model's most likely action, so a second playout on the same redraw gives the same score. The arguments are `--per-kind`, `--draws`, `--cap`, `--seed` and `--deals`. This is for the user to confirm.
- Tests: `src/bots/tests/decision_loss.rs`, 7 tests (under 1 s, `rule-v0` as the finisher). Planted faults: the loss taken against the worst action (criterion 19) fails `c05_the_loss_is_the_best_mean…`, the cross-fitted test and the playout test; a standard error not clustered by deal fails `c06_a_kind_gives_its_interval_shares_and_ten_worst` (a guard for later runs with several positions per deal).

**E2 for `tarok-c2`** (2026-12-12; the f32 export; seed 33201, 500 positions per kind, 16 redraws, cap 8, engine 0.5.1; `src/bots/results/eval/tarok-c2/decision-loss.json`). Points per deal:

| Kind | legal (mean) | candidates (mean) | loss | interval | cross-fitted | interval | over 5 | over 5, cross-fitted | chosen is best | noise (mean SE) |
|---|---|---|---|---|---|---|---|---|---|---|
| bids | 7.5 | 7.3 | 7.20 | 5.38 to 9.01 | -1.73 | -3.84 to +0.38 | 25.8% | 12.6% | 65.6% | 8.7 |
| king calls | 4.0 | 4.0 | 9.81 | 8.68 to 10.93 | -2.24 | -3.81 to -0.68 | 49.4% | 24.6% | 42.4% | 11.4 |
| talon picks | 4.4 | 4.4 | 8.18 | 6.53 to 9.83 | -1.42 | -3.40 to +0.56 | 31.4% | 15.2% | 57.6% | 8.8 |
| discards | 10.9 | 8.0 | 10.00 | 8.52 to 11.47 | -1.33 | -3.08 to +0.42 | 44.0% | 21.4% | 34.6% | 10.2 |
| claims and kontras | 4.9 | 4.9 | 7.45 | 6.43 to 8.47 | -0.21 | -1.65 to +1.22 | 40.2% | 26.6% | 50.4% | 6.5 |
| card plays | 4.3 | 4.1 | 3.50 | 2.16 to 4.84 | +1.27 | -0.12 to +2.67 | 15.6% | 10.2% | 46.6% | 2.3 |

- No position lacked redraws. The noise is the SE of best minus chosen over the 16 redraws. It is zero where the chosen action is the best, so its mean is diluted by those zeros.
- Reading, inferred and not measured: at 16 redraws the loss is about as large as the noise. For five kinds the cross-fitted loss is at or below zero: the gap between the model's choice and the best candidate is within the playout noise. For king calls it is below zero with its whole interval: a king picked on 8 redraws does worse on the other 8 than the model's own call. Card plays are the only kind with a positive cross-fitted loss, +1.3 (interval -0.1 to +2.7). So E2 at this size gives a band, not a point. In expectation, the loss among the candidates (with the model as finisher) lies between the cross-fitted and the plain loss: about 0 to 10 points per deal per decision for the first five kinds, about 1 to 3.5 for card plays. A tighter number needs more redraws per position, not more positions.
- The worst positions (ten per kind are in the file). A card play in deal 396 (step 58, late in the play): srce dama chosen, pik 9 best, loss 307 (noise 94); both srce cards end near -383, pik 9 near -78. A bid in deal 341: solo tri chosen, solo brez best, loss 287 (noise 183). Most of the worst ten lie within three noise SEs of zero, except card plays: half of those are over 3 SEs (deals 183, 157, 76, 376), and three claims and kontras (deals 183, 421, 357). Loss over noise is inflated by picking the best of up to 8. They are candidates for a look, not proven errors.
- Run time: 7,632 s (2 h 7 min) on 6 threads, 2.5 s of wall time per position; self-play 34 s. The CPU was shared for part of it: the E4 model check (4 threads, 18 min) ran during it, and the spec 038 GPU run may have overlapped it. The time is noisier for that.
- The file names the model by its path in the repository, from `src/bots`: `../train/runs/finetune-c1-early-transformer-20261208-234949/export-f32/model.safetensors`. The run read the same file from the main checkout; the absolute path was replaced after the run.
- Run (cmd, from `src\bots`):

```
set RAYON_NUM_THREADS=6
target\release\decision_loss --model ..\train\runs\finetune-c1-early-transformer-20261208-234949\export-f32\model.safetensors --label tarok-c2 --per-kind 500 --draws 16 --cap 8 --seed 33201 --out results\eval\tarok-c2\decision-loss.json
```

### E4: `src/bots/tests/test_hands/`, `src/bin/test_hands.rs` (criteria 8 and 9), built 2026-12-12

- 20 hands in `src/bots/tests/test_hands/hands.txt`, written by Claude for the user to read (D257): five talon picks, two king calls, three discards, four claims and kontras, one bid, five card plays. Each names one action and gives its reason from the engine's rules (`score.rs`, spec 005, 009, 010). The format is in `src/test_hands.rs`. The builder deals the cards no line names at random (seeded by the hand's id) until every action replays as legal. It refuses a hand without a reason, with an illegal action, with a named action that is not legal, or with an acting seat that does not list twelve different cards.
- The check (criterion 8): each hand's named action beats every other legal action by at least 2 points per deal, on 1,024 redraws (criterion: at least 64), the deal finished by `rule-v0` in all four seats. All 20 pass. The lowest margins: C3 +2.7 (paired SE 0.4), D2 +4.0 (SE 0.5), A1 +5.5 (SE 0.1). The test prints every margin with its SE (`cargo test --release --test test_hands -- --nocapture`, about 3 s).
- The same check with `tarok-c2` (the f32 export) as the finisher, 128 redraws, is an ignored test run by hand (18 min on 4 threads, with E2 running): 16 of 20 pass the 2-point bar. Close to the bar, with a large SE: C3 +2.2 (SE 1.3), C5 +2.2 (SE 2.3), D3 +2.1 (SE 1.8), D1 +4.7 (SE 6.0). Four fail:

| Hand | named | margin with `tarok-c2` finishing | what wins instead | margin with `rule-v0` finishing |
|---|---|---|---|---|
| A1 announce trula | trula | -0.8 (SE 1.3) | pagat ultimo, by 0.8 | +5.5 |
| A2 kontra on an ena (opponent) | kontra | -1,134 (SE 273) | announce valat, mean +1,263 | +19.7 |
| A3 kontra (opponent) | kontra | -659 (SE 246) | announce valat, mean +776 | +18.1 |
| B1 bid berač | berač | -970 (SE 4.7) | pass, -26; every bid from solo ena up is near -970 | +95.2 |

- Reading, inferred and not measured: when the model plays out a deal after an action it rarely sees, the scores swing by hundreds of points. In A2 and A3 an opponent's announced valat is mostly made against the model's declarer side. In B1 every high bid ends near -970 for the bidder, so the model in some seat (the bidder at the contract choice, or a kontra chain) turns a high contract into a large loss. These are weaknesses of the model's play, not of the hands; the criterion's check stays the one with `rule-v0` finishing. A1 is a near tie under the model's play and stays in for the user to judge.
- Changes after the review: B2 (bid valat with the twelve highest taroks) is out. A valat may be announced in every normal contract, so "solo ena, then announce valat" is worth as much; B2 passed only because `rule-v0` as finisher never announces valat. A replacement (discard the lone dama in dve) failed the check, since `rule-v0` puts the dama down as the second discard anyway, and is not in the file. C3 and C4 now list all twelve cards of the acting seat; before, most came from the random fill. C2 and C5 say "II", not "pagat". C5's reason now says the reward is the seat's own: a partner's mondfang raises it. A2's reason now gives the order of the round of announcements (the declarer first). Each hand has its own redraw stream (a hash of its id).
- For the user to read (D257): the 20 hands with their reasons in `hands.txt`. Two need care. B1 (berač with II to V and two low cards per suit) is passed with `rule-v0` finishing, and `rule-v0` defends berač weakly (see G6). C3 is the closest to the bar.

**E4 for `tarok-c2` and `tarok-c1`** (2026-12-12; `src/bots/results/eval/<model>/test-hands.json`; playout bot seed 33400, engine 0.5.1). A hand is passed if the bot's choice is the named action (the model: its most likely action):

| Kind | hands | `tarok-c2` | `tarok-c1` | `rule-v0` | playout bot 32:8 | playout bot 128:8 |
|---|---|---|---|---|---|---|
| talon picks | 5 | 4 | 4 | 5 | 5 | 5 |
| king calls | 2 | 2 | 2 | 2 | 2 | 2 |
| discards | 3 | 2 | 1 | 3 | 3 | 3 |
| claims and kontras | 4 | 3 | 2 | 1 | 4 | 4 |
| bids | 1 | 0 | 0 | 0 | 1 | 1 |
| card plays | 5 | 4 | 3 | 4 | 5 | 5 |
| all | 20 | 15 | 12 | 15 | 20 | 20 |

- Model files: `tarok-c2` is the f32 export (`src/train/runs/finetune-c1-early-transformer-20261208-234949/export-f32/model.safetensors`, untracked), as for E2 and G6. The f16 release file `models/tarok-c2/model.safetensors` gives the same choice on all 20 hands; the probabilities differ by at most 0.0004. `tarok-c1` is `models/tarok-c1/model.safetensors`.
- `tarok-c2` fails T5 (talon), D1 (discard the lone dama in ena), A4 (announce valat with the twelve highest taroks), C2 (keep the mond from the skis) and B1 (berač). `tarok-c1` fails these but C2, and also C3, C5, A1 and D3.
- The playout bot passes all 20. That is expected and says little: the hands were checked with the same `rule-v0` playouts the bot uses. Criterion 16's part ("more than `rule-v0`") holds: 20 against 15.
- The bin runs in under 1 s. Run (cmd, from `src\bots`): `target\release\test_hands --model <model.safetensors> --label tarok-c2 --out results\eval\tarok-c2\test-hands.json`.

### E5: "Izvozi zapise iger" and `src/bin/user_games.rs` (criteria 10 and 11), built 2026-12-12

- App (criterion 10): Settings has a new group "Zapisi iger" with the button "Izvozi zapise iger". It saves one JSON file, `tarok-zapisi-iger-YYYY-MM-DD.json`: the format name `tarok-trener-zapisi-iger`, format version 1, app and engine version, the time, and every kept session (the current one too, once) as the app stores it. A status line says how many sessions were saved, or that the export failed. The button is disabled while it runs. Files: `src/app/src/lib/records.ts`, `src/app/src/views/SettingsView.vue`, `keptRecords()` in `src/app/src/stores/game.ts`, five strings in `src/app/src/i18n/sl.ts`. No other app change. Tests: `src/app/tests/unit/records.test.ts`, 7 tests (planted faults: the store's immediate throw not caught, the double-tap guard removed, the button never disabled; each fails one test); the whole app suite passes (vitest, lint, typecheck, style check). Not checked in a browser: the preview needed an approval that was not given in this session.
- `src/bots/src/user_games.rs` and `src/bin/user_games.rs` (criterion 11): read the export, replay every finished deal's record (D59) with the engine, and give E2's loss for every move. The chosen action is the recorded one; the other candidates are the model's most likely actions (cap 8); the deal is finished by the model in all seats, on 16 redraws per action. A record that does not replay is named and left out; a file that is not an export is refused.
- Tables per kind: the agent (the bot seats of sessions at the level "net"), the user (seat 0, all levels), the bots of the levels "rules" and "random" apart, and the user per level. Departure, for the user to confirm: criterion 11 says "the agent's seats"; at the levels "rules" and "random" the bot seats are not the agent, so they are kept out of the agent's table. The file lists the model and temperature each "net" session was played with, and every deal's id, session and engine version. The model given should be the one in those sessions.
- Tests: `src/bots/tests/user_games.rs`, 7 tests. Planted faults: the user flag swapped fails `c11_every_move_is_the_users_or_the_agents…`; the model's choice used in place of the recorded action fails `c11_the_loss_of_a_move…`; the current session dropped from the export fails the app's records test.
- Not run: it needs the user's own export from the deployed app. Run (cmd, from `src\bots`, after saving the file from Settings):

```
set RAYON_NUM_THREADS=6
target\release\user_games --model ..\..\models\tarok-c1\model.safetensors --label tarok-c1 --records zapisi-iger.json --draws 16 --cap 8 --seed 33501 --out results\eval\tarok-c1\user-games.json
```

**E2 for `tarok-c1`** (2026-12-12, D288 D). The f32 export of update 6,000 of `full-c-transformer`. The same settings and seed as `tarok-c2`'s E2. File: `src/bots/results/eval/tarok-c1/decision-loss.json`. Points per deal:

| Kind | legal (mean) | candidates (mean) | loss | interval | cross-fitted | interval | over 5 | over 5, cross-fitted | chosen is best | noise (mean SE) |
|---|---|---|---|---|---|---|---|---|---|---|
| bids | 7.6 | 7.4 | 5.14 | 3.82 to 6.45 | -2.02 | -3.77 to -0.27 | 22.4% | 12.0% | 71.0% | 5.7 |
| king calls | 4.0 | 4.0 | 12.32 | 10.95 to 13.69 | +0.35 | -1.42 to +2.12 | 52.0% | 28.6% | 36.4% | 12.3 |
| talon picks | 4.3 | 4.3 | 4.43 | 3.58 to 5.28 | -2.08 | -3.26 to -0.90 | 24.6% | 10.8% | 66.0% | 5.2 |
| discards | 10.8 | 8.0 | 9.35 | 7.74 to 10.96 | -0.12 | -1.84 to +1.60 | 46.4% | 23.2% | 33.2% | 8.2 |
| claims and kontras | 5.0 | 5.0 | 7.20 | 6.10 to 8.29 | +0.57 | -0.88 to +2.02 | 37.8% | 28.8% | 52.0% | 5.0 |
| card plays | 4.4 | 4.2 | 2.94 | 2.45 to 3.43 | +0.85 | +0.40 to +1.31 | 19.0% | 11.8% | 39.6% | 2.4 |

- No position lacked redraws. The positions come from each model's own self-play, and each model finishes its own playouts. So the two tables are not paired: the same seed gives different positions.
- Card plays: the cross-fitted loss is +0.85, with the whole interval above 0. For `tarok-c2` it is +1.27, with an interval that crosses 0. The two intervals overlap.
- King calls: `tarok-c1`'s cross-fitted loss is +0.35 (-1.42 to +2.12); `tarok-c2`'s is -2.24, below 0. For context only, not a measured cause: `tarok-c2` calls the king of pik in 98.8% of its calls, `tarok-c1` in 86.5% (spec 034).
- In the cross-fitted loss the other kinds are within the noise of each other. In the plain loss, two kinds have intervals apart: talon picks are lower for `tarok-c1` (4.43 against 8.18), king calls higher (12.32 against 9.81). As for `tarok-c2`, E2 at this size gives a band, not a point.
- Run time: 6,519 s (1 h 48 min) on 6 threads; self-play 25 s. In its last 50 minutes the spec 038 control run (D289) shared the CPU.
- The f32 export, written first (cmd, from `src\train`):

```
python -m tarok_train.export --checkpoint runs\full-c-transformer-20261201-160545\checkpoint-006000.pt --out runs\full-c-transformer-20261201-160545\export-f32 --dtype f32 --name tarok-c1
```

- Run (cmd, from `src\bots`):

```
set RAYON_NUM_THREADS=6
target\release\decision_loss --model ..\train\runs\full-c-transformer-20261201-160545\export-f32\model.safetensors --label tarok-c1 --per-kind 500 --draws 16 --cap 8 --seed 33201 --out results\eval\tarok-c1\decision-loss.json
```

### E6: `tools/eval_report.py` (criteria 12 and 18), built 2026-12-12

- Reads `src/bots/results/eval/<model>/` and writes `docs/eval/<model>.md`: one section per part (E1, E8, E2, E3, E4, E5, E7, G6), each table with its seed, size and engine version, and a table of run times with the total of the parts run. A part without its file is named as not run. Standard library only.
- Written for `tarok-c2` (`docs/eval/tarok-c2.md`) and `tarok-c1` (`docs/eval/tarok-c1.md`). Run (cmd, from the repository root): `python tools\eval_report.py tarok-c2`.
- Tests: `tools/tests/test_eval_report.py`, 8 tests (CI runs them with the other tool tests). They check each table's rows (E8's two sides, E3's two bots side by side, E5's agent, user and other bots apart, E7's called leads), a missing number, a missing part and the run times.
- Run times (criterion 18), `tarok-c2`, as each file records them: E1 1 h 4 min (E8 from E1's deals), E2 2 h 7 min, E3 3 min 48 s, E4 under 1 s, E7 1 min 38 s, G6 17 min 25 s (both budgets). Total of the parts run: 3 h 34 min. E5 is not run. The parts ran on different thread counts (E2 and G6 on 6), some while the GPU trained (D232), so the total is a measure of this run, not a fixed cost.
- `tarok-c1` has E1, E8, E4 and E2 (2 h 51 min with E2); E3, E7 and G6 are not run for it.
