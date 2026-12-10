# 033 — the evaluation suite

Status: **approved** (2026-12-10, D255 to D260). E2: 500 positions per kind, 16 redraws (D256). Test hands by Claude, read by the user (D257). Record export in Settings (D258). G6 at 32 and 128 redraws (D259). Order of the parts as open point F (D260).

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
