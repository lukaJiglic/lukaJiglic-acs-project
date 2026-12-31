# 044 — The search draws likely hands, and a network that guesses the hidden cards

Status: **approved** 2026-12-22 (D380 to D383). Part 1 is built and passed criteria 4 and 16 to 18 on 23 December. The app plays with it since D384, in `main` since 28 December (D388). Part 2 is built. Its first stage is done: "cards" guesses best. The five long runs are done (28 December, D385): criterion 11 is met, one row per card is the better input. In play the new guess is ahead of today's search by 0.60 points per seat and deal (29 December); in a match of 16,000 deals by 0.36 (0.21 to 0.50), so criterion 16 is met. A larger network guesses better still, but is too sure of itself beside a player it has never seen; new deals with more kinds of players follow (criteria 20 and 21).

Tool and model: drafted by Claude Code, side session, claude-opus-5-6. The measurements behind it are in [research note 08](../planning/research/08-card-inputs-and-inference.md).

## Goal

1. The agent's card takes into account what the other seats have bid and played, and not only what is certain.
2. A small network guesses where each hidden card lies. Its input is the user's idea: every card has a fixed place, with everything known about it.
3. A clean test says whether that input is better than today's. The answer decides whether the playing network is rebuilt the same way after the course.

## Why

- The user, 2026-12-21: every card should have a fixed place at the input, with whether we hold it, whether it has fallen, who played it and when. And the inference must get better, because none is visible.
- The card at "Težko" is chosen by the search of spec 040. Its 128 draws agree with the certain facts (voids that were shown, the taken packet, the announcements) and are even otherwise. A bid, a talon pick or a card that was not played changes nothing in them.
- The network knows more than its search uses. Where the called king is hidden, the network's likeliest seat is right in 85% of the positions, and the likeliest seat of the draws in 54% (note 08).
- With the true hands in place of the draws the defence does 5.25 points better than with 32 draws (4.45 to 6.05; spec 042, 20,000 deals). That is the most that better draws can give with this finisher.
- D342 weighed the draws by the bids alone, and no gain was shown. The cards played were never used.
- **The gain will be small.** Note 08 infers about 0 to 0.4 points per deal in defence; one of its three measures shows a gain. So the table for the defence is eight times larger than that of D342.

## In scope

- Part 1, no training: the search takes its draws from a larger pool, weighted by the outputs the network already has.
- Part 2, training: the belief network in two forms of input, and as a third form only today's card rows fitted again. The three are compared.
- The search on the draws of the best form, if it passes.

## Out of scope

- The playing network. Its weights do not change in this spec, so nothing that works now can be lost.
- Showing the guess in the app (Batch 85 C; an app spec of its own).
- A playing network with one row per card (Batch 85 D; after the course).
- Klop and berač: the search there stays as it is, because the network was not measured on them here.

## Readings (approved with the spec, D380)

1. **The pool.** The redraws of spec 033 are made as today, but P of them in place of 128 (P is 512 at the start). Each gets a weight. 128 draws are then taken from the pool by weight, by systematic resampling. The rest of spec 040 stays: every legal card on every draw, `rule-v0` finishes, the score mean + 2 × ln(the network's share), the points rule.
2. **The weight** of a draw is the product, over the unseen cards (block F4), of the network's share for the place where the draw puts the card, to the power a. Cards of the taken packet do not count: the network's output is not trained on them (`docs/encoding.md`). The shares are first limited to the places that are possible. a makes up for counting the same hint several times. In note 08 a = 0.5 was better than a = 1. It is picked on positions that are used for nothing else.
3. **Only the seat's view goes in.** The weight, the pool and the random numbers come from the `BotView`, as in reading 2 of spec 040. So the bot, the hint, the coach, the adviser and the review still choose the same card.
4. **The belief network's input, form "cards".** One token per card, 54 in all. Each holds: the card; my hand, played, on the table, in the shown talon, in the taken packet, my discard; who played it, in which trick, at which place in the trick, and whether it won; for each other seat whether it certainly holds it or certainly cannot; whether it is the called king or of the called suit. Four tokens for the seats: role, bids, announcements and kontra, cards left, suits shown void. One token for the table: contract, rules, trick, points, whose turn.
5. **Form "flat".** Today's input: the state vector through one linear layer, and the event tokens. The same number of layers, about the same number of weights (within 5%), the same data, steps and seeds. The flat input layer alone needs a share of the weights, so the width differs; both widths stand in the configs. The two forms get the same facts. Only the shape differs.
   **Form "rows".** The released network stays as it is, and only its 54 × 4 card rows are fitted again on the same deals. The same was done for the bid rows in spec 043. It amends D202, which chose no training change for that output. It costs nothing in the browser and changes no card the network plays alone. It shows whether a new network is needed at all.
6. **The target** is the true place of every unseen card: one of the other seats or out of play. The loss is the cross-entropy per unseen card.
7. **Size.** Form "cards": 3 layers, width 128, about 0.65 million weights, about 1.3 MB in f16. That is a calculation, not a measurement.
8. **The data are mixed.** Half of the deals: the agent of the app in all four seats, with the search, one card in four the network's own draw, as in spec 042. The other half: one to three seats are played by others, drawn from `tarok-c1` to `tarok-c4`, the present network at T = 1, and `rule-v0`. The reason is note 08: today's guess is good among players that play like the network. One `rule-v0` among three agents costs it a quarter, and at a table of three `rule-v0` it is worth about nothing. No labels from the search are needed, only the deals. The held-back deals are kept in the same two halves. A third held-back set of 2,000 deals has a player that is in no training deal: `rule-v0` that plays a random legal card in one trick out of four.

## Acceptance criteria

### Part 1: the pool and the weights (no training)

1. With a = 0 and P = 128 the search chooses the same card as today on 10,000 decisions.
2. The weight uses the seat's view only. A test swaps the hidden cards of the other seats and gets the same choice.
3. a is picked out of 0.25, 0.5 and 1 on 2,000 deals that no other count uses, by the bits saved per unseen card.
4. The table "one side's cards" with the released network, against the present search on the same new deals (seeds of 4400001 and up): **160,000 deals for the defence**, 40,000 for the declarer's side. The interval for the defence is then about ±0.24 points (calculated from ±0.67 with 20,000 deals in D342). **Part 1 goes on to a release only if** the defence is better with its whole 95% interval. Then the declarer's side decides where the weights are used: on both sides if its interval is not wholly below 0, else in defence alone. Lines for a declarer with a partner and alone.
5. Speed in the app's module under Node: 4 × p95 per card is at most 300 ms (criterion 10 of spec 040). If not, P goes down to 256.
6. The table is counted once, with the number of deals fixed above. It is not made longer after a look at the result. If criterion 4 is missed, the app's search stays as it is. The number is reported, and part 2 goes on: it brings better shares to the same machine.

### Part 2: the belief network

7. The deals: 200,000 for training and 10,000 held back, from seeds of 4400001 and up that nothing else used. The same deals for any number of threads.
8. The input is built from the seat's view only. The test of criterion 2 covers it. A test builds the card facts of form "cards" back from the state vector and the tokens of form "flat", so both hold the same facts.
9. The three forms of readings 4 and 5, with a config each. A trial of 50 steps gives time and memory. Then **a first stage on 20,000 deals**, one seed per form, read on the held-back deals. If "cards" is worse there than "flat" with its whole 95% interval, its long runs do not start. If one long run would take more than 6 hours, it does not start and the user is asked.
10. On the held-back deals, per unseen card, in bits saved against the present draws: "cards", "flat", "rows" and the released network's own card output. Each is measured twice: as shares per card, and as weights on 256 draws, which is how the search uses them. Intervals by deal, and each half of the data on its own line.
11. **"cards" counts as the better input only if** it saves more than "flat" with its whole 95% interval, on two training seeds. The deciding number is the bits saved as shares per card, over all deals held back in criterion 7. The rest is reported. Otherwise the result is "no difference shown".
12. G9 (at least 10% better in Brier than an even guess over the possible places) is reported for all forms. `tarok-c5` has 6.2% on the deals of its `MODEL.md` and 8.3% on those of note 08. Both sets are counted again here.
13. **The inference positions.** A fixed file of at least 500 held-back positions in each of five groups: a suit another seat led, a king that did not come when its suit was played, the XX, the mond and the škis, the declarer's taroks, the called king. Each model gets one number per group. The file stays for later models.
14. (For the belief network the match of criterion 16 takes the place of the table, D391.) The best form goes into the search in place of the network's own card output, with a picked as in criterion 3. "rows" is taken if no new network beats it with the whole interval, because it costs nothing. The table of criterion 4 on new deals, against the search that is released then. The same rule decides.

### Before a release

15. The forward pass in Rust equals PyTorch on golden states. Weights at most 3 MB, the whole model download at most 15 MB (G14). The speed limit of criterion 5 holds with the belief network.
16. A match over all seats against the released agent, 20,000 new deals with 8 seatings. For part 1 alone: not worse (the interval is not wholly below 0), because a gain of 0.25 in defence is probably under 0.1 over all seats and such a match sees about 0.14. For part 2: above 0 with the whole 95% interval.
17. **Against players who play differently.** In the held-back deals with other players the guess is not worse than the present draws: the bits saved are not wholly below 0. The table of criterion 4 with `rule-v0` on the other side, 40,000 deals: the new search is not worse than the present one there. The agent also meets people, who do not play like it.
18. The coach's limits, the 20 test hands and the three steps are measured as for `tarok-c5`.
19. Tests before the code, a separate review, all suites, CI green, a run log with the hypothesis and the checks written before the run (D269).

### More kinds of players (added 2026-12-29, D392)

20. **The wide deals.** Every third deal has four agents of the app (`tarok-c6` with the search on likely hands). In the others one to three seats have another player, with the same chance for each of 16 places in a list: `tarok-c1` to `tarok-c4` with their most likely action and drawn at T = 1, `tarok-c5` with its most likely action, drawn at T = 1 and with the old search, the network of `tarok-c6` drawn at T = 1 and, in the card play, at T = 2, and `rule-v0` three times. In every second deal the agents play their own cards only. The player of the strangers' deals is in none of them. The old sets stay bit for bit as they were. The judge counts the guesses of both agents with a search.
21. A training run can read a second folder of deals and start from the weights of a finished run. It measures the strangers' deals beside the held-back ones; nothing inside the run depends on them.

## Plan of the run (D269)

| Step | Where | Time | Needs a yes |
|---|---|---|---|
| Part 1: code, tests, choice of a, the table | processor | 2 days of work, one or two nights of counting (estimated; about 7 to 9 hours if 10 threads are free) | the approval of this spec |
| The deals of criterion 7 | processor | about 5 hours, from 40,000 deals per hour on 7 threads (spec 043) | the approval of this spec |
| The trial of 50 steps and the first stage on 20,000 deals, three forms | graphics card | about half an hour of deals, then under an hour per form (estimated) | yes (Batch 85 B) |
| The long runs: "cards" and "flat" × two seeds, "rows" once | graphics card | 1 to 3 hours each, estimated from the speeds of spec 003; the trial gives the true number | yes (Batch 85 B) |
| The table and the match | processor | two nights (estimated) | no |

**Hypothesis.** Among four agents the released network's own output saves 0.083 bits per unseen card against the present draws (note 08). "cards" saves at least 0.123, what the weighted actions reach there, and "flat" saves less than "cards". At a table with three `rule-v0` today's output saves about nothing, and "cards" saves more than 0. In the search the present output gives the defence about 0.25 points per deal (0 to 0.4), the best form up to 1.

**The chance of part 1.** If the true gain is 0.25, a table with ±0.24 shows it about every second time. A miss therefore does not prove that there is no gain.

**What each result means.**

- "cards" beats "flat": the user's input form carries over. A playing network with one row per card is planned after the course.
- No difference: today's input holds enough, and the weak guess came from the low weight of that output in the training.
- Better guesses but no gain in the search: the limit is the finisher `rule-v0` and not the draws. Then the next step is a better finisher.

**Checks on the way,** every 500 steps on 1,000 held-back deals. The run stops if the loss is not a number, if after a quarter of the steps the network is not better than an even guess over the possible places, or if the graphics card needs more than twice the time of the trial. A stopped run gets a written review.

**Dates.** Part 1 by 26 December. The runs by 29 December. Tables and match by 1 January. If criterion 14 or 16 is not met by **2 January**, the released agent stays and is frozen on 5 January (D268).

## Checks

Criteria 1, 2, 7 and 8 by tests in `src/bots/tests/` and `src/train/tests/`. Criteria 4, 14 and 16 by `side_table` and `arena`. Criteria 5 and 15 by the measurement script of spec 040. Criteria 10 to 13 by a new script that reads the held-back deals.

## Files expected to change

- `src/bots/src/play_choice.rs`, `src/bots/src/search.rs`, a new `src/bots/src/likely_hands.rs`, their tests
- `src/bots/src/bin/side_table.rs` (the style with weights)
- Part 2: a new `src/train/tarok_train/belief.py`, two configs, tests; a new forward pass in `src/engine`
- `docs/encoding.md`: a section on the card tokens
- `models/`: the belief network with its `MODEL.md`

## Commits

One per part and one per released weight file, with the trailers of D74.

## Open points for the user

None. Batches 85 to 87 are answered (D380 to D385, D390).

## Results

### Part 1 (2026-12-22)

**Built.** `likely_hands.rs` holds the weight and the resampling, `choose_card_likely` the choice. The choice rule is called `likely-512-0.5`: the pool and the power a. The app played `search` until D384. A draw that is taken more than once counts as often, and the standard error of the points rule goes by the number of different draws. No share counts as less than 0.001 in the weight, as in note 08, so one card cannot rule out a draw. Reading 2 did not say this.

| Criterion | Result |
|---|---|
| 1, a = 0 and P = 128 | met: the same card, counts, losses and errors on 10,153 decisions |
| 2, the seat's view only | met by test, with the bot's own card |
| 3, the choice of a | **a = 0.5**, on 2,000 deals, seed 4410001 (`src/bots/results/spec-044/`) |
| 4, the table | **met**: the defence is better by 0.47 points per deal (0.25 to 0.70). The declarer's side is better by 0.44 (0.04 to 0.83), so the weights are used on both sides |
| 5, speed in the module under Node | met with P = 512: 4 × p95 is 181 ms (limit 300). Today's search has 160 ms, P = 256 has 145 ms. One measurement each, 100 deals; that 256 comes out under today's search shows how much one measurement varies |

Criterion 3, bits saved per unseen card against the even draws, 68,730 positions of four agents:

| Draws | All | Declarer's side | Defence | Likeliest seat of the called king right |
|---|---|---|---|---|
| even | 0 | 0 | 0 | 46.6% |
| a = 0.25 | 0.043 (0.042 to 0.044) | 0.027 | 0.054 | 84.7% |
| **a = 0.5** | **0.066 (0.064 to 0.067)** | 0.043 | 0.082 | 85.2% |
| a = 1 | 0.044 (0.041 to 0.046) | 0.040 | 0.046 | 85.0% |
| the network's own shares | 0.077 (0.074 to 0.080) | 0.048 | 0.099 | 84.8% |

**The table of criterion 4, fixed before it runs.** Base and network `tarok-c5`. Defence: 160,000 deals, seed 4420001. Declarer's side: 40,000 deals, seed 4420002. Lines `search` and `likely-512-0.5`. Each is counted once, when its last deal is played. The deciding line is "all", the second line minus the first; the number is the declarer's mean entry, so below 0 is better for the defence. The program was tried on 2,500 other deals (seed 4409001) for its time; that number is not used.

**The result** (counted once, 2026-12-23; files `defence-4420001` and `declarer-4420002` in `src/bots/results/spec-044/`). `likely-512-0.5` minus `search`, in points of the declarer's entry per deal:

| Side with the search | Declarer with a partner | Declarer alone | **All** |
|---|---|---|---|
| defence, 160,000 deals; below 0 is better | −0.39 (−0.63 to −0.15) | −0.63 (−1.10 to −0.16) | **−0.47 (−0.70 to −0.25)** |
| declarer's side, 40,000 deals; above 0 is better | +0.74 (+0.30 to +1.18) | −0.15 (−0.95 to +0.65) | **+0.44 (+0.04 to +0.83)** |

- The other side plays the network's own cards without a search, as in the tables of spec 042.
- Against that same side, the whole search was worth 5.34 points in defence and 4.56 for the declarer's side. The weighted draws make that 5.81 and 5.00.
- The defence was expected to gain about 0.25 (0 to 0.4). It gained more. The lower end of the interval is at 0.25.
- When a declarer who plays alone has the search, no gain is shown. The defence against such a declarer does gain.

**`tarok-c6` was released while the table ran** (D350). Its card play is that of `tarok-c5`: of 68 tensors only nine bid rows of the policy differ, checked number by number. So the choice of a and the table hold for the same card outputs; only the deals that reach a contract differ. The checks below run on `tarok-c6`.

**Criteria 16 and 17, fixed before they run** (2026-12-23). Network `tarok-c6` in every seat, home suits, Default rules. Each is counted once, at its last deal. The programs were tried on 200 and 40 other deals (seed 4409002) for their time; those numbers are not used.

- Criterion 16: `arena`, `likely-512-0.5` against `search`, 20,000 deals × 8 seatings, seed 4440001. It passes if the interval of h is not wholly below 0.
- Criterion 17, the tables: `side_table` with `other=rule`, so `rule-v0` plays the cards of the other side; the network bids for all. 40,000 deals for the defence, seed 4440002, and 40,000 for the declarer's side, seed 4440003. The line "all" decides. The defence fails if its interval is wholly above 0, the declarer's side if it is wholly below 0. Both must pass; if one fails, the new search is not released as it is and the user is asked.
- Criterion 17, the guess: `belief_judge` on the held-back deals of seed 4430002, 256 draws, on the processor. The line that decides is the half with other players, the network's shares as weights with a = 0.5, because that is what the search plays. It fails if the bits saved are wholly below 0. The shares as they are and the third set (seed 4430003) are reported.

**Criterion 17, the guess: passed** (2026-12-23, `src/bots/results/spec-044/guess-4430002` and `guess-4430003`). Bits saved per unseen card against the even draws, with 95% intervals. Above 0 is better. The bold number decides:

| Deals | Weights, a = 0.5 | The shares as they are |
|---|---|---|
| four agents, 5,000 | +0.059 (0.059 to 0.060) | +0.078 (0.077 to 0.080) |
| with other players, 5,000 | **+0.055 (0.054 to 0.057)** | +0.069 (0.067 to 0.071) |
| the third set (`rule-v0` that plays one trick in four at random), 1,997 | +0.030 (0.029 to 0.032) | +0.021 (0.018 to 0.025) |

- In the third set the guess as weights is worth about half, and the shares as they are less than a third. The declarer's side gets +0.017 there with weights, and the shares as they are show nothing (+0.001, −0.002 to +0.005).
- In the third set weights with a = 1 cost bits: −0.025 (−0.029 to −0.021). a = 0.5 is the safer power with players the network does not know.

**Criterion 16: passed** (counted once, 2026-12-23, `match-4440001`). `likely-512-0.5` against `search`, `tarok-c6` in every seat, 20,000 deals × 8 seatings: h = +0.0038 (+0.0013 to +0.0062). That is +0.19 points per deal (0.07 to 0.31). The criterion asked only for "not worse"; the match shows the new search ahead.

**Criterion 17, the tables: passed** (counted once, 2026-12-23, `defence-rule-4440002` and `declarer-rule-4440003`). `rule-v0` plays the cards of the other side. `likely-512-0.5` minus `search`, in points of the declarer's entry per deal, 40,000 deals each:

| Side with the search | Declarer with a partner | Declarer alone | **All** |
|---|---|---|---|
| defence; below 0 is better | −0.60 (−0.97 to −0.23) | −1.08 (−1.91 to −0.25) | **−0.72 (−1.07 to −0.37)** |
| declarer's side; above 0 is better | +0.59 (+0.21 to +0.97) | −0.33 (−1.26 to +0.59) | **+0.36 (−0.01 to +0.73)** |

- Against `rule-v0` the defence gains with its whole interval. For the declarer's side no loss is shown, and a gain is not certain.
- A declarer who plays alone again shows no gain, as in the table of criterion 4.

**Criterion 18, fixed before it runs** (2026-12-23). `tarok-c6`, home suits, on the processor. Each is run once.

- The coach's limits: `play_search coach`, 600 deals, seed 89001, with `likely-512-0.5` as the search that plays and turns down. The fresh draws stay even and the network finishes, as for `tarok-c5` and `tarok-c6`. The limits of 6, 9 and 13 points stay if the groups "6 to 9", "9 to 13" and "13 to 22" each have a mean above 3 and an interval above 0 (the limit of spec 026). If a group fails, the user is asked.
- The 20 test hands: `test_hands` with `--choice likely-512-0.5`. No fewer hands pass than with `search`.
- The steps: only Težko searches, so Srednje and Lažje stay as measured for `tarok-c6` (+5.83 and +3.62). Težko is played against `rule-v0`, 10,000 deals × 8 seatings, seed 40100, the same deals. The steps keep their order: its interval lies wholly above that of Srednje (6.09).

Added after the review, when the run had started and before the result was read: a group of the coach that is not printed (under 20 cards) counts as not passed. The user is asked if any of the three fails. Težko is reported beside +8.59 (+8.34 to +8.85), its number with `search` on the same deals, because the bar of 6.09 is low.

**Criterion 18: passed** (2026-12-23, `coach-89001`, `test-hands-search`, `test-hands-likely-512-0.5` and `steps-40100`).

The coach's limits: the cost on fresh draws of a card that the search finds surely worse, in points, with 95% intervals. The columns for `search` are `tarok-c6` with the present search, from the results of spec 043 on `main`.

| Surely worse by | `likely-512-0.5` | Cards | `search` | Cards |
|---|---|---|---|---|
| 3 to 6 points (no limit there) | +2.60 (1.80 to 3.41) | 173 | +3.17 (2.39 to 3.94) | 148 |
| 6 to 9 | **+4.01 (2.61 to 5.42)** | 99 | +5.39 (3.62 to 7.16) | 77 |
| 9 to 13 | **+5.45 (3.04 to 7.86)** | 56 | +6.69 (4.19 to 9.20) | 70 |
| 13 to 22 | **+9.25 (5.20 to 13.31)** | 73 | +11.74 (7.44 to 16.05) | 60 |
| 22 and more | +27.53 (18.84 to 36.22) | 67 | +25.89 (19.01 to 32.78) | 73 |

- The limits of 6, 9 and 13 points stay. Each of their groups has a mean above 3 and an interval above 0.
- The mean is lower than with `search` in the four groups from 3 to 22 points and higher at 22 and more. All intervals overlap, so no difference is shown.
- The 20 test hands: 16 pass with `likely-512-0.5` and 16 with `search`, and the same four are missed. Only the 5 card plays could differ, and all 5 pass with both, so this check says little about the new search.
- Težko against `rule-v0`: +8.71 points per deal (8.45 to 8.96), h = +0.1741 (+0.1690 to +0.1793). With `search` it was +8.59 (8.34 to 8.85) on the same deals. The two runs were not compared deal by deal, so this shows no gain. The gain is shown by criteria 4 and 16. The order of the steps holds: 8.45 is above 6.09.

**What a release changes.** The weights of `tarok-c6` do not change. The table (Težko), the hint, the coach, the adviser, the review, "Zakaj?" and the lessons must all choose by the same search (reading 3). The app's present code is on `main`, which this branch does not have yet. After the merge:

**Done on this branch on 2026-12-23 (D384);** the results stand under "The switch" below. The list as it was planned:

- The new search goes into `choose_card` in `explain.rs`, `full_choice` in `attribution.rs` (the changed card of spec 027), `choice_of` in `lessons.rs` and `ChoiceRule::Search` in `table.rs`. One shared function for "the app's card" would keep them together.
- The check of the lessons runs again (spec 028, criterion 4). A position that no longer fits is replaced.
- The changed card of "Zakaj?" is checked and timed again. It searches up to 8 times for one question, and its time limit is already missed (spec 027, criterion 9).
- `strength.json` and `MODEL.md` are written again from `steps-40100.json`, and `docs/architecture.md` names the new search.
- The texts that say how often the cards were dealt again are read once more, because a draw can now count more than once.
- The speed is measured once more in the app's module.

**The switch** (2026-12-23, D384). `agent_card` and `agent_choice` in `play_choice.rs` and `ChoiceRule::AGENT` in `net.rs` hold the app's choice. The bots of Težko, the hint, the coach, the adviser, the review, "Zakaj?" with its changed card and the check of the lessons go through them. Labels, the deals for the belief network and earlier measurements keep the even draws, so they can be repeated.

- The lessons: `tarok-c6`, `tarok-c5` and `tarok-c3` play every taught step. `tarok-c1` plays another card at one step ("Kje je kralj?", deal 1, decision 26). That step breaks reading 8 of spec 028, not its criterion 4. It stays (D390); the test names it as the one exception.
- "Zakaj?": on the 200 decisions of the test of spec 027, criterion 3, a changed card is found 80 times and confirmed each time (82 before). With the old search planted in that one place the test fails.
- The files of whole deals for the module: 43 of the 200 deals at T = 0 changed, none of the 50 at T = 1.5.
- The texts were read again and not changed on 23 December. T10 and K2 say that the cards were dealt again 128 times. Now 512 hands are dealt and 128 are taken, and one hand can count more than once. The counts in the sentences are right as counts of the hands taken. The wording was corrected on 2026-12-28 (D387): both sentences now name the 512 hands dealt and the 128 likelier ones taken. In klop and berač they stay as they were.
- The strength line of Težko comes from a match on the released file (`s044-tarok-c6-likely-512-0.5-vs-rule-v0-40100`). It gives the numbers of `steps-40100` again: +8.71 (8.45 to 8.96).
- One card in the app's module under Node, 60 deals, twice each in turn, beside Blender: 4 × p95 is 263 and 273 ms, with the old search 221 and 240 ms. The limit is 300. On an idle computer it was 181 against 160.
- The changed card of "Zakaj?" (three deals, 37 decisions, twice each in turn, the same load): p95 1.7 and 1.8 s, with the old search 1.7 and 1.5 s. No clear difference shows. The time limit of spec 027, criterion 9, was not met before and is not met now.
- **A stored session** of Težko from before the switch can refuse to continue: the bots are asked again, and one that now plays another card stops it. The app says "Shranjene seje ni mogoče prebrati" and keeps the session. The version of the engine and the model did not change, so the better notices for those do not come. It affects a session that is open at the moment of the release.

### Part 2 (2026-12-22)

**Built.** `belief_deals` plays the deals of reading 8, `belief.py` and `belief_data.py` hold the three forms and their training, `belief_judge` compares the guesses in Rust on the same draws the search makes. The rows of form "cards" are in section 9b of [encoding.md](../encoding.md).

**Details that the readings left open:**

- A deal is learned at all 48 card decisions, from all four seats. The guess is judged where the search uses it: at the decisions of an agent with two or more legal cards, outside klop and berač.
- In the mixed half the number of other players is one, two or three with the same chance, and so is each of the six kinds. The older networks play their most likely action. The agents there also draw one card in four from the network.
- One step is 64 whole deals, about 3,000 decisions. It goes through the card in parts of about 1,000, because 3,000 at once did not fit beside the desktop on 6 GB. The gradient is the same.
- A place that is certainly impossible gets no share in any form: also "out of play" for a king or a tarok once the talon is shown, and for every unseen card of the declarer then.
- Reading 5 says that both forms get the same facts. "cards" does not get the order of the bids and a seat's earlier bids. In 14 of 200 deals one seat bid twice.
- The five groups of criterion 13 count single cards. The fourth group is all unseen taroks, seen by the defence.

**Seeds.** Training 4430001, held back 4430002, the third set 4430003, fixture and trial 4430009.

**Trial of 50 steps** (criterion 9), beside other work on the computer. With the card free "cards" took 0.60 s:

| Form | Learned weights | Width | Seconds per step | Memory at the peak | 12,500 steps, calculated |
|---|---|---|---|---|---|
| cards | 631,684 | 128 | 0.81 | 1.7 GB | 2.8 hours |
| flat | 644,760 (2.1% more) | 108 | 0.18 | not over 1.7 GB | 40 minutes |
| rows | 55,512 | the released network | 0.13 | not over 1.7 GB | half an hour |

**The plan of the runs, written before they start (D269).** The hypothesis and the checks are those of "Plan of the run".

- First stage: 20,000 deals, 2,500 steps (eight passes), seed 44, each form once. "cards" is stopped only if it is worse than "flat" with its whole interval on all held-back deals, as shares.
- Long runs: 200,000 deals, 12,500 steps (four passes). "cards" and "flat" with seeds 44 and 45, "rows" with seed 44.
- The first stage runs "flat" twice: its token embeddings start at the playing network's size, or at 0.02 as those of "cards". The better one on the held-back deals is taken for the long runs, so "flat" does not lose for its start.
- A run starts only when the user has said that the graphics card may be used (their word of 2026-12-22, evening). A run that its time check stops starts again from the beginning with the same seed.
- The sizes and the learning rate are the same for all forms and are not changed after a look at the held-back deals.

**The separate review of part 2** found nothing that makes the comparison wrong. It checked 53,323 targets against the seat that really played the card, with no error. Worked in: the time stop counts the graphics card alone and not a busy processor; the even guess no longer allows places that are impossible, so the check at a quarter of the steps can fail; a run does not write over another one; the fixed positions name their deals.

**First stage, the training** (2026-12-22 and 23). "cards" was stopped once, when the user asked that the graphics card not be used, and ran again from the start after their word of 23 December. Bits per unseen card on 1,000 held-back deals, less is better; an even guess has 1.668:

| Form | Steps | Bits |
|---|---|---|
| flat, embeddings at 1 | 2,500 of 2,500 | 1.4818 |
| flat, embeddings at 0.02 | 2,500 of 2,500 | 1.4777 |
| rows | 2,500 of 2,500 | 1.5082 |
| cards | 2,500 of 2,500 | 1.4507 |

**First stage, the result** (2026-12-23, `stage1-4430002`): all 10,000 held-back deals, 5.26 million unseen cards at the decisions where the search would ask. Bits saved per unseen card against an even draw of the search, as shares, with 95% intervals by deal. One seed per form:

| Guess | All | Four agents | With other players | Brier, all (G9 asks 10%) |
|---|---|---|---|---|
| the released network's output | 0.075 (0.074 to 0.076) | 0.078 | 0.069 | 7.8% |
| rows, fitted again | 0.084 (0.083 to 0.086) | 0.088 | 0.077 | 8.3% |
| flat, embeddings at 1 | 0.112 (0.110 to 0.113) | 0.118 | 0.098 | 9.9% |
| flat, embeddings at 0.02 | 0.115 (0.114 to 0.117) | 0.123 | 0.101 | 10.2% |
| **cards** | **0.140 (0.139 to 0.142)** | **0.148** | **0.125** | **11.7%** |

- "cards" saves 0.0251 more than the better "flat" (0.0243 to 0.0259). So its long runs may start. It is ahead among four agents, with other players, on the declarer's side, in the defence and in all five groups of criterion 13 on the whole set. On the 500 fixed positions of a group two of the leads hold with the whole interval and three do not.
- As weights in the search (a = 0.5) "cards" saves 0.092 and the released output 0.058. Whether that wins points is not measured.
- This is not yet criterion 11: that asks for the long runs on two seeds.
- By the rule written before, the start at 0.02 goes into `s044-flat.toml`.
- The time: 0.81 s a step for "cards". By the steps of this stage the five long runs take about 7 hours on a card that is free for them, and the predictions a little more.
 The time check stopped five runs because Blender used the card at the same time; each was started again with the same seed.

**The long runs** (started 2026-12-28, 11:43, D385), in this order: "cards" seed 44, "flat" 44, "rows" 44, "cards" 45, "flat" 45. The plan, the hypothesis and the stops are those written above. On a free card "cards" takes about 0.45 s a step.

**The forward pass in Rust** (criterion 15, first half; 2026-12-28). `src/engine/src/net/belief.rs` reads the weight file and builds the rows of form "cards" from the state and the tokens. `Model::with_belief` adds the network to a playing network, and the draws of the search then go by its guess. On the golden decisions of four deals it differs from PyTorch by less than 0.0001 (`src/bots/tests/belief_net.rs`). The app does not load it.

**A quicker comparison, for choosing between candidates** (`one_step`, 2026-12-28). The table of criterion 4 took 16 hours for an interval of ±0.24. For a chain of candidates that is too slow. `one_step` asks every candidate for its card in the same positions of one game. Where a card differs from the first candidate's, the deal is finished on the true hands once after each card, by the network alone or by a search in all seats. The sum over the four seats is the gain when one card changes at a time. It leaves out how changed cards work together. So it chooses candidates; criteria 14 and 16 still decide a release.

**Pilot, fixed before it runs** (2026-12-28). `one_step`, 8,000 deals, seed 4450001, `tarok-c6`. First `likely-512-0.5`, then: `search`; `likely-512-0.5` and `likely-512-1` with the "cards" network of the first stage. Two questions:

- Does the tool agree with the match of criterion 16? There `likely-512-0.5` was ahead of `search` by 0.19 points per deal (0.07 to 0.31). It agrees if `search` is behind with the whole interval below 0.
- Does a better guess win points at all? Hypothesis: with the first-stage network the gain is 0.1 to 0.3 points per seat and deal at a = 0.5. If it is not above 0, the draws are no longer the limit, and the next step is the finisher.

The pilot was stopped after about two fifths, without a look at its numbers: the processor was shared with other work, and the labels of spec 045 came first. Its two questions move to the comparison of the long runs' networks.

**The judging of the long runs, fixed before it runs** (2026-12-28).

- Criteria 10 to 13: `belief_judge` on the 10,000 held-back deals (seed 4430002), 256 draws, with the released network, the five long runs and the positions file of the first stage. The strangers' deals (seed 4430003) the same way, reported.
- Criterion 11 is met if "cards" minus "flat", as shares, over all deals, lies wholly above 0 for seed 44 and for seed 45.
- The network for the search is "cards" of seed 44, the first one, whichever of the two seeds guesses better. If criterion 11 fails, it is the long run with the most bits saved.
- The power a: 2,000 new mixed deals, seed 4430004. The a with the most bits saved over all deals.
- Then `one_step`: 8,000 new deals, seed 4450003, every deal finished by `likely-512-0.5` in all seats. The first way is `likely-512-0.5`; the others are `search` (the check of the tool, see the pilot) and `likely-512-a` with the belief network. The table of criterion 14 runs only if the whole interval of the belief network lies above 0. (Replaced on the same day before the run, see "The comparison in play", D391.)
- Hypothesis: "cards" saves at least 0.02 bits more than "flat" on both seeds, and the search gains 0.1 to 0.3 points per seat and deal.

**The five long runs are done** (28 December, 11:43 to 17:57). No run was stopped by its checks; "rows" was cut off by an app update and ran again from the start. On the 1,000 held-back deals of the log, bits per hidden card at the last step (an even guess needs 1.6676; fewer is better):

| Form | Seed 44 | Seed 45 | Seconds a step |
|---|---|---|---|
| "cards" | 1.4091 | 1.4051 | 0.78 (shared card), 0.50 |
| "flat" | 1.4235 | 1.4259 | 0.13, 0.11 |
| "rows" | 1.5045 | - | 0.13 |

**Criterion 11 is met** (`long-4430002`, 10,000 held-back deals, 5.26 million hidden cards). Bits saved per hidden card against the even guess, as shares, with 95% intervals by deal:

| Network | Seed 44 | Seed 45 |
|---|---|---|
| "cards" | 0.1809 (0.1793 to 0.1825) | 0.1853 (0.1837 to 0.1870) |
| "flat" | 0.1675 (0.1660 to 0.1691) | 0.1646 (0.1630 to 0.1661) |
| "cards" minus "flat" | **0.0134** (0.0127 to 0.0140) | **0.0208** (0.0201 to 0.0214) |
| "rows" | 0.0881 (0.0868 to 0.0894) | - |
| the released network | 0.0751 (0.0738 to 0.0764) | |

One row per card is the better input for this guess, on both seeds. The hypothesis of at least 0.02 holds for one seed only. Criterion 12: "cards" is 13.9% better in Brier than an even guess, so it reaches the 10% of G9; seed 45 has 14.2%, "flat" 13.2% and 13.0%, "rows" 8.5%, the released network 7.8%. On the strangers' deals "cards" has 9.7% and 10.1%, so there the 10% is not safe. The two older sets that criterion 12 names were not counted again.

**Criterion 13, the five groups** at 500 fixed positions each (bits saved per hidden card, as shares, seed 44):

| Group | Released | "cards" | "flat" | "cards" minus "flat" |
|---|---|---|---|---|
| a suit another seat led | 0.070 (0.044 to 0.096) | 0.273 (0.237 to 0.309) | 0.255 (0.223 to 0.288) | 0.018 (0.000 to 0.035) |
| a king that stayed out | 0.181 (0.126 to 0.237) | 0.335 (0.270 to 0.401) | 0.291 (0.230 to 0.351) | 0.045 (0.003 to 0.087) |
| the XX, the mond and the škis | 0.208 (0.159 to 0.258) | 0.358 (0.303 to 0.413) | 0.325 (0.269 to 0.381) | 0.034 (0.011 to 0.056) |
| taroks, seen by the defence | 0.103 (0.086 to 0.120) | 0.218 (0.194 to 0.241) | 0.206 (0.183 to 0.228) | 0.012 (0.002 to 0.023) |
| the called king | 0.842 (0.755 to 0.929) | 1.062 (0.997 to 1.126) | 1.034 (0.965 to 1.103) | 0.028 (0.003 to 0.053) |

In every group both new networks guess better than the released one.

**The strangers' deals** (`long-4430003`, 1,997 deals with a player that is in no training deal, seed 44):

| Network | Shares | Weights, a = 0.5 |
|---|---|---|
| released | 0.022 (0.018 to 0.025) | 0.030 (0.029 to 0.032) |
| "cards" | 0.105 (0.100 to 0.110) | 0.077 (0.075 to 0.080) |
| "flat" | 0.098 (0.094 to 0.102) | 0.076 (0.073 to 0.078) |

They save less there than on the usual deals, but still much more than the released network.

**The power** (`power-4430004`, 2,000 new deals, 256 draws): a = 0.5 saves most, 0.114 bits for "cards" and 0.058 for the released network.

**Much of the guess is lost on the way into the search.** The network saves 0.18 bits; weights on a few hundred even draws carry only 0.11. With more draws more of it arrives (100 deals of the same set, "cards"; a look, not a result):

| Draws | a = 0.5 | a = 1 |
|---|---|---|
| 256 | 0.115 (0.106 to 0.124) | 0.010 (-0.012 to 0.032) |
| 2,048 | 0.143 (0.133 to 0.153) | 0.134 (0.119 to 0.150) |
| 16,384 | 0.148 (0.137 to 0.159) | 0.169 (0.152 to 0.186) |

Files: `draws-256`, `draws-2048` and `draws-16384` in `src/bots/results/spec-044/`.

The pool of 512 was chosen for the speed in the app. D389 lifts that limit.

**The comparison in play, changed before it ran** (2026-12-28, 18:19; the last list after the start, before any number was seen). `one_step`, 8,000 new deals, seed 4450003, finished by `likely-512-0.5` in all seats. The first way is `likely-512-0.5` of `tarok-c6`; the others:

1. `search`: the check of the tool.
2. `likely-512-0.5` with "cards" of seed 44: the new guess in today's search.
3. `tuned-8192-1-128-2` with it: a pool of 8,192 and full trust.
4. `tuned-8192-1-512-2` with it: and four times the draws taken.

The line "all" counts. What follows, and what the run cannot say:

- 8,000 deals give an interval of about ±0.34 (from the ±0.70 of 2,000 deals in spec 045). A true gain of 0.2 is shown by it only about one time in five. So this run only picks: the best of 2, 3 and 4, if its mean is above 0, goes straight to the match of criterion 16, 20,000 new deals x 8 seatings, seed 4450005, which sees about ±0.12. New deals there take away the luck of the pick. If no mean is above 0, there is no match; the result is written down as "not shown", and the next step is the ending of the drawn deals (spec 045).
- The match takes the place of the table of criterion 14 (D391). It does not say on which side the guess helps; `one_step` gives a hint of that. The table against `rule-v0` of criterion 17 stays and comes before a release.
- For `search` the same holds: an interval over 0 does not show that the tool is wrong.
- Ways 3 and 4 change the pool and the power at once, and none has the released guess with the larger pool. Only way 2 answers whether a better guess alone wins points.
- 8,192 draws with a = 1 lie between two measured points of the look above; they were not looked at themselves.
- The time of a card with the winner is measured and reported before a release (D389).

**The larger network, planned before it runs** (2026-12-28, D385 and D389).

- Why: the smaller network shows no sign of learning its deals by heart, so there may be room for more size and more passes. (Its curve is flat at the end, but there the learning rate is almost 0 as well.) D389 lifts the 6 hours of criterion 9 and D381 for this run. While the processor judges, the graphics card is free.
- What: the same form and the same 200,000 deals, width 256 in place of 128, 4 layers in place of 3, 8 heads in place of 4, feed-forward 1,024 in place of 512, eight passes in place of four, seed 46. About 3.2 million weights, about 6.4 MB in half precision. Config: `src/train/configs/belief/s044-cards-large.toml`.
- Hypothesis: 0.01 to 0.02 bits fewer per hidden card than the smaller "cards" (1.4071, the mean of its two seeds, which differ by 0.004).
- Checks: a trial of 50 steps gives time and memory; the run stops at twice that time per step or when a number is lost. It is judged on the same held-back deals.
- The trial (50 steps, 2026-12-28): 1.60 s a step, 4.4 GB of the card's memory. The run takes about 11 hours; it started at 18:02.
- What the result means. At least 0.01 bits: size and passes were a limit, and it takes the place of the smaller one if the search gains with it. Less than 0.005: the input or the number of deals is the limit, and more size is no use. Between the two, a second seed is needed before anything is said. It is one seed only.
- The file would be larger than the 3 MB of criterion 15. That limit came from the download (15 MB in all, G14); the released network has 7.2 MB, so both still fit. It is decided at a release, not now.

**Paused** (2026-12-28, 21:04, on the user's word: "pavziraj vse"). Nothing runs. No result of the two stopped runs may be read as a result.

| Run | Stopped at | What is kept | To go on |
|---|---|---|---|
| The larger network, seed 46 | step 6,600 of 25,000 | `src/train/runs/s044-large/cards-46/weights.safetensors`, the weights of step 6,500 (1.4054 bits on the 1,000 held-back deals of the log), and `log.jsonl` | It cannot go on from there: the optimiser is not saved. It starts again from step 0, about 11 hours |
| The comparison in play, seed 4450003 | about 7,500 of 8,000 deals | nothing: the program writes its results at the end only, and no number was seen | From the start, the same deals and the same plan, about 3 hours |
| Labels of spec 045, seed 4450010 | 13,500 of 60,000 deals; stopped at 18:07 already, for the quiet window | 27 files in `src/train/runs/s045/labels` | It goes on with the next file, about 6 hours on a free processor |

The commands at the time of the pause, replaced below (they start from the beginning). In cmd, from the root of this worktree:

```
cd src\train
"C:\Users\Bush\Desktop\agentic project\.venv\Scripts\python.exe" -m tarok_train.belief train configs\belief\s044-cards-large.toml --out runs\s044-large\cards-46-try2
```

```
%TEMP%\s044\r5\one_step.exe 8000 4450003 11 src\bots\results\spec-044\one-step-4450003.json likely-512-0.5 likely-512-0.5:models/tarok-c6/model.safetensors search:models/tarok-c6/model.safetensors likely-512-0.5:models/tarok-c6/model.safetensors+src/train/runs/s044-long/cards-44/weights.safetensors tuned-8192-1-128-2:models/tarok-c6/model.safetensors+src/train/runs/s044-long/cards-44/weights.safetensors tuned-8192-1-512-2:models/tarok-c6/model.safetensors+src/train/runs/s044-long/cards-44/weights.safetensors > src\bots\results\spec-044\one-step-4450003.txt
```

```
%TEMP%\s044\r3\value_labels.exe models\tarok-c6\model.safetensors src\train\runs\s045\labels 4450010 0 60000 9 0
```

A lesson: a run of hours must be able to go on after a stop.

**Resumed** (2026-12-29, 01:40, on the user's word: "nadaljuj"). First both programs learned to go on after a stop. `belief.py` saves its optimiser at every measure (`--resume`); a test stops a run and gets the same end as an unbroken one, within 0.0001 bits. `one_step` keeps its rows in `OUT.rows`; a killed and resumed run of 1,000 deals printed the same numbers as an unbroken one.

- The larger network goes on from step 6,500, not from step 0. Its weights are exact and the deals of every step are the same as planned. The averages of the optimiser start empty, and the first 200 steps have a linear start of the learning rate. So it is not quite the run that was planned; its `summary.json` says so (`restarted_without_optimiser_at`). A second seed is needed anyway before a small difference counts.
- The comparison in play started again from deal 0, the same deals and the same plan.
- The labels of spec 045 go on after it, because both need the whole processor.

If they stop again, these commands go on where they stopped (cmd, from the root of this worktree; the second must stay as it is, or its rows are refused):

```
cd src\train
"C:\Users\Bush\Desktop\agentic project\.venv\Scripts\python.exe" -m tarok_train.belief train configs/belief/s044-cards-large.toml --out runs\s044-large\cards-46 --resume
```

```
%TEMP%\s044\r6\one_step.exe 8000 4450003 11 src/bots/results/spec-044/one-step-4450003.json likely-512-0.5 likely-512-0.5:models/tarok-c6/model.safetensors search:models/tarok-c6/model.safetensors likely-512-0.5:models/tarok-c6/model.safetensors+src/train/runs/s044-long/cards-44/weights.safetensors tuned-8192-1-128-2:models/tarok-c6/model.safetensors+src/train/runs/s044-long/cards-44/weights.safetensors tuned-8192-1-512-2:models/tarok-c6/model.safetensors+src/train/runs/s044-long/cards-44/weights.safetensors > src\bots\results\spec-044\one-step-4450003.txt
```

After the start of both runs a review made the code stricter: one run per folder at a time, the stop rules are checked again before a run goes on, a finished run is refused, and the rows name their deal and the program that made them. The comparison that runs now was started before that.

**The comparison in play: the new guess wins points** (2026-12-29, `one-step-4450003`, 8,000 deals, 274,781 decisions, 9,427 s). Points per seat and deal against `likely-512-0.5` of the released agent, 95% intervals:

| Way | All | Declarer's side | Defence |
|---|---|---|---|
| `search` | -0.22 (-0.61 to +0.16) | -0.05 | -0.17 |
| `likely-512-0.5` with "cards" | **+0.60** (+0.26 to +0.95) | +0.37 (-0.01 to +0.75) | +0.23 (-0.08 to +0.55) |
| `tuned-8192-1-128-2` with "cards" | **+0.54** (+0.06 to +1.02) | +0.51 (-0.04 to +1.06) | +0.03 (-0.33 to +0.39) |
| `tuned-8192-1-512-2` with "cards" | **+0.72** (+0.26 to +1.18) | +0.60 (+0.06 to +1.14) | +0.12 (-0.23 to +0.46) |

- A better guess alone wins points: way 2 differs from today's search only in the guess.
- Nothing is shown for the larger pool: way 4 minus way 2 is +0.12 (-0.37 to +0.60).
- The means are above the hypothesis (0.1 to 0.3), but the intervals still reach into it. The tool changes one card at a time, and the best of three is picked, so the match may show less.
- By tricks, way 4: 1 to 4 +0.15 (-0.17 to +0.47), 5 to 8 +0.37 (+0.12 to +0.62), 9 to 12 +0.20 (+0.08 to +0.32).

By the rule fixed before the run, `tuned-8192-1-512-2` goes to the match.

**The match of criterion 16, fixed before it runs** (2026-12-29, started 04:21). `tuned-8192-1-512-2` with "cards" of seed 44 against `likely-512-0.5`, the playing network `tarok-c6` in every seat, 20,000 new deals x 8 seatings, `--home-suits`.

- One change to the plan: ten parts of 2,000 deals, seeds 4450021 to 4450030, in place of one run with seed 4450005. A trial of 40 deals (seed 4409020) needs 2.0 s a deal, so about 11 hours, and `arena` cannot go on after a stop. The parts are pooled by deal. Nobody looks before all ten are done.
- It passes if the interval of h lies wholly above 0.
- If it passes: the table against `rule-v0` (criterion 17), the time of a card, and the user's word before a release. If it does not: "not shown", and no second match with another way on the strength of this comparison alone.
- The same command goes on after a stop (Git Bash): `bash src/train/runs/s044-match/match.sh`. After it: `python src/train/runs/s044-match/pool.py`. After a power cut or a hard stop, first make sure that no `arena.exe` runs, then remove the folder `src/train/runs/s044-match/lock`.

**The larger network is done** (2026-12-29, 10:06; `s044-large/cards-46`). On the 1,000 held-back deals of the log it needs 1.3682 bits per hidden card. The two smaller ones need 1.4091 and 1.4051. That is 0.039 bits better than their mean, twice the upper end of the hypothesis (0.01 to 0.02). It had an empty optimiser at step 6,500, so an unbroken run may be a little better still.

- By the rule written before: size and passes were a limit. Which of the two is not known, because the run changed both.
- A new sign: in the last tenth of the run it saves about 0.316 bits on its training deals and 0.299 on the held-back ones. For the smaller networks the two differ by 0.006. So more deals should help the larger network now.
- The file in half precision has 6.5 MB. The app has about 5.5 MB left under the limit of G14 (9.54 MB of 15, measured by the app session on its branch).

**The judge on the larger network** (`large-4430002`, `large-4430003`, `large-power-4430004`). Bits saved per hidden card, as shares, with 95% intervals by deal:

| Deals | "cards", seed 44 | The larger one, seed 46 | Difference |
|---|---|---|---|
| 10,000 held-back deals | 0.181 | **0.219** (0.217 to 0.221) | 0.038 (0.037 to 0.039) |
| of these, four agents | 0.191 | 0.232 | 0.040 (0.039 to 0.041) |
| of these, with other players of the training deals | 0.160 | 0.195 | 0.035 (0.033 to 0.036) |
| the strangers' deals (1,997) | 0.105 | 0.111 (0.105 to 0.118) | **0.007** (0.002 to 0.011) |
| of these, seen by the declarer's side | 0.076 | 0.076 | 0.000 (-0.005 to 0.005) |

The other small network (seed 45) saves 0.111 on the strangers' deals as well. So by this number the larger one is not better there than the spread of two seeds.

**But the larger network is too sure of itself among strangers.** Three signs:

- Its Brier gain on the strangers' deals is 10.9%, against 9.7% and 10.1% of the small ones.
- With the draws weighted at a = 0.25, which trusts the guess less, it saves 0.087 there and the small one 0.066. At a = 0.5 it is 0.082 and 0.077. On the held-back deals a = 0.5 stays the best of the three powers at 256 draws, on the strangers' deals a = 0.25 is better for the larger network.
- Its logits divided by T, 1,000 deals of each set (`sure.py`, a look; bits saved against an even guess over the places a card may lie at, so the numbers are higher than those of the judge):

| T | Strangers: seed 44 | seed 45 | larger | Held-back: seed 44 | seed 45 | larger |
|---|---|---|---|---|---|---|
| 1 | 0.157 | 0.162 | 0.166 | 0.249 | 0.252 | 0.288 |
| 1.3 | 0.166 | 0.170 | 0.184 | 0.242 | 0.245 | 0.283 |
| 1.5 | 0.164 | 0.168 | 0.187 | 0.234 | 0.237 | 0.274 |
| 2 | 0.153 | 0.156 | 0.180 | 0.210 | 0.213 | 0.249 |

With the best T of each, the larger network is about 0.02 bits better among strangers too, half of its gain on the held-back deals. The best T was read off the same deals, so it is a little too good.

**What was missing.** The training deals have few kinds of players, so the network learns to trust their habits. The stranger plays one trick in four at random, and people do not play like the agent either. This also warns against full trust in the search. At a = 1 and 256 draws the weights are worse than even draws on the strangers' deals: -0.034 for the small network and -0.092 for the larger one. The way in the match has a = 1 with a pool of 8,192, where a = 1 does better, but that pool was not measured among strangers, and the match has four agents at the table. Criterion 17 has to be judged with the same a that a release would have.

**The wide run, planned before it runs** (2026-12-29, D392).

- Deals: 150,000 of the wide set, seed 4450040, on the processor. D394 had cut them to 60,000 by an estimate of 210 s per 1,000 deals. On 31 December they take 40 s, so all 150,000 cost less than two hours and are made (before the run, no number seen).
- Run: the larger network goes on from `cards-46` with 60,000 of the old deals and the 150,000 new ones, 7,500 steps (2.3 passes), learning rate from 3e-4 down to 1e-5, seed 48. About 3.5 hours at 1.6 s a step. It has seen the old deals eight times already; they stay in so that it does not forget them.
- Judged on new deals: 2,000 wide ones (seed 4450041), 2,000 of the stranger (seed 4450042), and the 10,000 held-back ones. The wide ones also show how the guess does among agents that play on likely draws, as the app does; until now no judge deal had them.
- The new network is read as it is (T = 1). Hypothesis: on the strangers' deals 0.03 bits better than `cards-46` as it is, so about 0.01 better than `cards-46` at T = 1.5.
- The cheap rival: `cards-46` with its logits divided by T = 1.5 costs nothing (`predict --over 1.5`). The run is worth its place only if it beats that too.
- What the result means. It takes the place of `cards-46` if two things hold. On the new strangers' deals the interval of its lead over `cards-46` at T = 1.5 lies wholly above 0. On the held-back deals it is at most 0.003 behind `cards-46` at T = 1. Otherwise `cards-46` stays, with a T or a lower power for the search.

**The wide run, judged** (2026-12-31, `wide-*.json`). It ran all 7,500 steps on 210,000 deals. `cards-48` does not take the place of `cards-46`: the first condition failed. Bits per hidden card over an even guess, the difference with 95% intervals by whole deals:

| Deals | `cards-48` | minus `cards-46` | minus `cards-46` at T = 1.5 |
|---|---|---|---|
| new strangers (2,000) | 0.120 | +0.0092 (0.0077 to 0.0107) | **-0.0124 (-0.0149 to -0.0099)** |
| wide deals (2,000) | 0.224 | +0.0067 (0.0060 to 0.0075) | +0.0199 (0.0187 to 0.0210) |
| held-back deals (10,000) | 0.229 | +0.0030 (0.0027 to 0.0033) | +0.0177 (0.0172 to 0.0182) |

- The hypothesis was 0.03 on the strangers' deals; it is 0.009. More kinds of players made the network a little better everywhere. They did not cure its trust in itself among strangers.
- The rule compares the shares as they are. The agent takes them to the power 0.67, and in that form `cards-48` leads both rivals on all three sets: by 0.0063, 0.0047 and 0.0021 over `cards-46`. This was seen after the fact and does not change the outcome of the rule.
- No match is played for it. The step from the small to the larger network was about 0.04 bits. A lead of 0.002 to 0.006 is too small to show in a match of 12,000 deals (about 0.2 points either way).
- What was missing: the network still learns whom it sits with only from the play itself. More deals of the same kind will not change that much, so this line of runs ends here.

**The small network with eight passes, planned before it runs** (2026-12-29).

- Why: the app has room for the small network, not for the larger one in half precision (reading of G14; the user may change the limit). If the passes made most of the gain, the small one with more passes is nearly as good and four times cheaper to run.
- What: the config of the small "cards" with 25,000 steps in place of 12,500, seed 47. Config: `src/train/configs/belief/s044-cards-8-passes.toml`. About 3.5 hours on the free graphics card.
- Hypothesis: about 0.01 bits better than 1.4071, so size made most of the gain.
- What the result means. At most 1.385: the passes made more than half of the gain, and the small network stays the first choice for the app. Above 1.395: size is what counts, and the larger one has to fit into the app in another way (8 bits a weight instead of 16, about 3.3 MB). Between: both.
- Checks: as for the other runs (twice the time per step of the trial, lost numbers). One seed only.

**The match is cut to eight parts** (2026-12-29, 12:41, written before any look at a part; D394). The user's word: the PC will not be free all the time, so what matters for strength goes first. The way in this match is out of date: the exact draws of spec 046 bring more of the guess over at a third of the cost, so it would not be released. Eight of ten parts are done, 16,000 deals; the other two would cost two more hours. They are pooled as they are. The interval will be about ±0.13. The rule stays: above 0 with the whole interval.

**Criterion 16 for part 2: met** (`match-4450021`, 16,000 deals x 8 seatings). The search with the belief network against today's search: h = **+0.36 points per seat and deal** (0.21 to 0.50). The likely draws of part 1 had won 0.19 (0.07 to 0.31) over the search before them. So a better guess of the hidden cards wins points in the whole game, not only one card at a time.

**Cut on the same day** (D394): the small network with eight passes was stopped at step 17,100 of 25,000 (it can go on, `state.pt`), and a deeper network, planned for the night, does not start. Both answer how large a network has to be, not how strong the agent gets; 8 bits a weight solve the size of the file. The wide run gets 7,500 steps in place of 16,400.

**A second weight file in the app** (asked by the app session, 2026-12-29). App features freeze on 7 January in the evening (D377), so the app must know early whether it has to load a belief network or a finisher. The match after the comparison in play gives the first sign. The app session is told as soon as one of them is likely, and on 3 January in any case: which file, its format and size, and how the search uses it.
