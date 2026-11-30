# 011 — Bots and arena: random bot, rule bot v0, duplicate tournaments

Status: **done** (2026-11-30). Approved by D174 (criteria 1 to 30, the 34 heuristic lines, open points A to F); executed in the main session (D173). Readings 8 to 11 accepted and the term "Unseen" kept as written (D178).

Build-plan row 011. Tool and model: Claude Code, `claude-opus-5-5` (D152, D154). Drafted in a side session of the main session.

## Goal

Two fixed opponents and a fair way to measure against them.

- A random bot and a rule bot v0. Both play every phase of every contract of the Default preset.
- An arena that plays seeded deals in the eight seatings of D25 and compares two bots by half the paired difference of the two one-against-three directions (D158).
- The spread of the score per deal, measured, so the deal counts of D25 can be set from data.

Done when (build plan): the rule bot beats random with the 95% interval above zero on 1,000 deals, and the spread is in `docs/progress.md`.

## Why

- Spec 012 is done when a checkpoint is measured against the random bot and the rule bot on seeded duplicate deals (build plan, section 1). G4 needs the rule bot.
- The levels of the app are random, the rule bot and checkpoints (D24). The rule bot must run in the browser later, so it is written in Rust.
- The spread per deal is not known. research/05 section E assumed 50 points per seat and deal; that is inferred, not measured. D25 says to measure it early.
- `tarok_train/evaluate.py` plays four seatings in one direction. D158 needs both directions; today that takes two evaluation files and `trial_compare.py`. The arena plays both directions in one call.

## Needs

- Spec 010 committed: engine 0.4.0 with klop, berač, solo brez, valat as a contract and radelci. The bots crate reads the engine by path, so it is built only on the committed engine, never on the uncommitted sources of the main session.

## In scope

- A new crate `tarok-bots` in `src/bots` (open point A): the bot interface, the random bot, the silent random bot, the rule bot v0, the arena as a library, the arena as a binary.
- Tests named by criterion, written before the code.
- A CI workflow `.github/workflows/bots.yml`.
- `src/bots/README.md`. The result files of the measured criteria in `src/bots/results/`. The spread in `docs/progress.md`. A section in `docs/architecture.md`.

## Out of scope

- Any change under `src/engine` or `src/train`. Python access to the bots, the binding and `evaluate.py` are open point B.
- Seatings of two against two (D153, B21-2 a): their own spec.
- The search benchmark (D23) and the full-information agent.
- Tuning the rule bot on arena results (open point E). A rule bot v1.
- Non-default toggles. Odprti berač and barvni valat are pinned off (D44, D165): never legal, so the bots never meet them.
- The app and the WASM build. The bots build without threads, so a later WASM build can use them. The wasm target is not installed (build plan, section 5).
- Explanations of the rule bot's moves in the app. The bot reports the number of the heuristic that decided (criterion 12); the app can use that later (D16).

## Order of work

1. Stage (a): the crate, the bot interface, the two random bots, the source scan of criterion 4.
2. Stage (b): the rule bot v0. The tests of criteria 11 to 13 first, one per heuristic.
3. Stage (c): the arena library and binary, criteria 14 to 21.
4. Stage (d): the runs of criteria 22 to 28, the Results, the entry in `docs/progress.md`.

Rust only, CPU only. No GPU, no binding, no `.venv`.

If a parallel session executes this spec (D109): it touches only `src/bots`, `.github/workflows/bots.yml` and this spec's Results. It commits nothing. The main session writes `docs/progress.md` and `docs/architecture.md`, orders the review pass and commits.

The arena uses CPU threads. Do not run it during a GPU run whose seconds per update are measured: it would slow that run. During other training runs use `--threads 2`.

## Source check

Checked on 2026-11-30:

- `docs/planning/research/05-training-method-deep-dive.md`, section F3: the eight seatings (A in each of the four seats with B in the other three, and the reverse). It is Claude's adaptation of Kermit's six seatings for skat (research/03 S2). The 24-permutation scheme of Doppelkopf is the alternative for two A and two B.
- research/05 section E: n = (1.96 σ / d)² for a 95% half-width d. σ ≈ 50 points per deal is an assumption.
- `decisions.md`: D23 to D25, D153 (two against two is its own spec), D158 (half the paired difference decides), D9 (no code from other tarok engines), D27.
- `src/train/tarok_train/evaluate.py`: four seatings in one direction, `RandomLegal`, `SilentRandom`, the interval as mean ± 1.96 standard errors over the deals. `trial_compare.py`: half the difference and half the sum, paired over the deals.
- `src/engine/src/vecenv.rs`: `deal_seed`, `first_dealer`, runs of 24 deals, radelci set to zero at the start of each run.
- `src/engine/src/game.rs`: `PublicView`, `PrivateView` (hand, own discards, `is_called_partner`, `knows_side_of`), `FullView`, `legal_actions`, the round of announcements. `src/engine/src/trick.rs`: `winner_so_far`. `encode/reward.rs`: the reward is (own entry − mean of the other three) / 50, so the four rewards add up to zero. `talon.rs`: the trula cards and the kings are never discarded.

The heuristics are written by Claude from general trick-taking play: draw taroks with high taroks, put points on a partner's trick, duck cheaply, guard the mond against the škis, keep the pagat to the end. They are checked in no source. Nothing is taken from another tarok engine (D9). The numbers in them are guesses, not measurements.

## How a bot sees the game

- A bot gets a `BotView` at each of its decisions: the public view, the private view of the seat to act, and the legal set. Only the arena builds a `BotView`. The arena is the referee: it holds the `Game`.
- A bot may read everything in `PublicView` (bids, contract, called king, talon when shown, taken packet, shown discards, public partner, `side_of`, announcements, kontra levels, tricks, current trick, leader, klop gifts, radelci, hand sizes) and in its own `PrivateView` (hand, own discards, `is_called_partner`, `knows_side_of`).
- A bot never gets the `Game`, the `FullView`, the `Deal` or another seat's private view. Criteria 4 and 5 check this.
- The interface: `trait Bot { fn act(&mut self, view: &BotView) -> Choice; }`. `Choice` holds the action and, for the rule bot, the number of the heuristic that decided.
- The arena makes a fresh bot for each seat of each game. A bot keeps nothing from one deal to the next.

## How a tournament runs

- Input: bot A, bot B, seed S, number of deals N, threads, output path.
- Deal d, for d = 0 to N − 1: the cards are `Deal::from_seed(deal_seed(S, d, 0, 0))`, the dealer is `first_dealer(d, 0)`, every seat starts with zero radelci (open point C). That is the first deal at table d of an environment with base seed S. So the seed and the deal number rebuild any deal.
- Eight seatings per deal. Seatings 0 to 3: A in seat k, B in the three others ("one A"). Seatings 4 to 7: B in seat k − 4, A in the three others ("one B").
- The random bots draw from a stream keyed by (S, d, seat, letter of the bot). The seating is not in the key. So a random bot in seat 2 draws the same numbers in every seating where it sits in seat 2. The rule bot draws no random numbers.
- Each game is played to its end. At every decision the arena checks that the bot's action is in the legal set and applies it.
- The value of a game for a seat is its reward, `encode::rewards(score).reward`: 1 is 50 points, the four add up to zero. This is the reward of training and of `evaluate.py`. The entries are kept too.
- Per deal: a_d is the mean of A's reward over seatings 0 to 3; b_d is the mean of B's reward over seatings 4 to 7. Half the difference h_d = (a_d − b_d) / 2. Half the sum s_d = (a_d + b_d) / 2.
- Reported, each as mean with 95% interval (mean ± 1.96 standard errors over the deals): a, b (the old rule of D153), h (decides, D158), s (the lone-seat effect). Also the correlation of a and b and t = mean(h) / standard error(h).
- Words (D158): A is ahead of B when the interval of h is wholly above zero, behind when it is wholly under zero. Otherwise no difference is shown.
- The deals are split over a thread pool. The result does not depend on the number of threads.
- Output: a summary file `<name>.json` and a file `<name>-deals.json` with one row per deal. An existing file is refused unless `--overwrite` is given. The first 10 deals of each seating are exported as game records into `<name>-records/`.

Command, from `src\bots`:

```
cargo run --release --bin arena -- --a rule-v0 --b random --deals 1000 --seed 1101 --out results\rule-v0-vs-random-1101
```

The seeds 1101, 1102 and 1103 are used by no config in `src/train/configs/` and by no evaluation in `docs/progress.md` (checked 2026-11-30).

## The bots

- `random`: every legal action with the same chance. The Rust twin of `RandomLegal` in `evaluate.py`, with its own stream.
- `silent-random`: as `random`, but "done" at every turn of the round of announcements. It draws its number at every decision, so outside the round it plays the same as `random` with the same key. The Rust twin of `SilentRandom` (spec 018).
- `rule-v0`: the numbered list below.

## Rule bot v0: the heuristics

These are for the user to correct line by line. In each phase the lines are tried in order; the first that applies decides. The bot reports the number of that line.

Terms used below:

- Points: the card's value in `points.rs` (king 5, queen 4, cavalier 3, jack 2, each trula card 5, every other card 1).
- Stronger, weaker: taroks by number, the škis highest. Suit cards by their rank in the engine's trick order. A tarok is stronger than any suit card. Two suit cards of different suits: fewer points is weaker, then the lower card index.
- Unseen: the 54 cards minus the bot's hand, its own discards, the cards in tricks and in the current trick, and the talon cards shown to all.
- Wins now: `trick::winner_so_far` of the current trick plus this card names this card.
- Plays last: three cards are in the trick.
- Friend: a seat that `knows_side_of` says is on the bot's side. In klop there are no friends.
- Sure winner: a card that wins now, when the bot plays last or the card is a tarok stronger than every unseen tarok.
- Ties left after a line's own rule: the lowest action slot.

**Hand measures**

1. Strength S of a hand: 1 per tarok; +1 per tarok from XV to XXI; +3 for the škis; +3 per king; +1 per queen. With at least five taroks also +2 per void suit and +1 per singleton suit.
2. Berač hand: at most one tarok, and that one from II to V; no king and no queen; at most one cavalier or jack.

**Bidding**

3. Ceiling: the highest of these contracts whose threshold S reaches: tri 13, dve 15, ena 17, solo tri 22, solo dve 24, solo ena 26, solo brez 30. If none and the hand is a berač hand, the ceiling is berač. Otherwise there is no ceiling.
4. Valat as a contract is never bid and never named.
5. Forehand, forced to name a contract after three passes: klop if there is no ceiling, else tri. Klop is never bid in any other position.
6. At its turn: if the lowest legal bid other than klop is at or below the ceiling, bid it. This climbs one step at a time and holds a bid where priority allows it.
7. Otherwise pass.

**Contract choice**

8. Name the ceiling if it is at or above the winning bid, else the winning bid.

**King call** (tri, dve, ena)

9. Holding all four kings: call the suit in which the bot holds the fewest cards. It plays alone.
10. Otherwise call, among the kings it does not hold, the suit in which it holds the most cards. Ties: more points in that suit, then srce, karo, pik, kriz.

**Talon**

11. Value of a packet: its points + 2 per tarok + 3 if it holds the called king. Take the packet of the highest value; ties: the lowest packet.

**Discards** (one card per action; the line is applied again at each discard)

12. While a suit card can be discarded: take the suit with the fewest cards the bot may discard, but not the called suit while another suit has a card to discard. Ties: more points in the suit. Discard its card with the most points first, then the stronger. The points of the discards count for the declarer.
13. Only taroks left to discard: the weakest tarok.

**Announcements and kontra, normal contracts**

14. Announce trula when the hand holds the pagat, the mond and the škis.
15. Announce kralji when the hand holds all four kings.
16. Kontra on an announced valat whose owner the bot knows is on the other side, whenever it is legal (kontra and sub).
17. Never announce kralj ultimo, pagat ultimo or valat. No other kontra, no re, no mort. Otherwise "done".

**Kontra, berač, solo brez and valat as a contract**

18. Kontra on the game of a valat contract when the bot is not the declarer, whenever it is legal (kontra and sub). Otherwise "done".

**Card play: the normal contracts, solo brez and valat as a contract**

Leading:

19. On the declarer's side with at least five taroks: lead the highest tarok if it is stronger than every unseen tarok and unseen taroks remain.
20. Lead a king of a suit in which no card has been played in this deal.
21. The declarer, while the called king is unplayed and not in its own hand: lead its weakest card of the called suit.
22. Otherwise lead the card with the fewest points from the longest suit, then the weaker. With only taroks: the weakest tarok. Never the pagat or the mond while another card can be led.

Following:

23. A friend wins the trick now and the bot plays last: the legal card with the most points, the mond included.
24. A friend wins the trick now with a tarok stronger than every unseen tarok, and the bot does not play last: the legal card with the most points, but not the mond.
25. A legal card wins now and the bot plays last: the weakest card that wins now.
26. A legal card wins now and the bot does not play last: the weakest sure winner if there is one; else the strongest card that wins now. While the škis is unseen the mond does not count as a card that wins now here; if it is the only one, line 27 decides.
27. Otherwise: the legal card with the fewest points, then the weaker. The pagat, a king and the mond only when nothing else is legal.

**Card play: klop** (each seat for itself; the duty to beat and the pagat rule are the engine's)

28. Leading: the weakest suit card. With only taroks: the weakest tarok.
29. Following, a legal card does not win now: the one of those with the most points, then the stronger.
30. Following, every legal card wins now and the bot plays last: the card with the fewest points, then the stronger.
31. Following, every legal card wins now and the bot does not play last: the weakest card.

**Card play: berač**

32. The declarer plays by lines 28 to 31.
33. An opponent. Leading: the weakest suit card; only taroks: the weakest tarok. Following, after the declarer has played and the declarer wins now: the strongest legal card that does not win now, else the weakest. Following, before the declarer has played: the weakest legal card.

**Fallback**

34. No line applies: the lowest legal slot. Criterion 13 expects this line to decide no decision.

## Acceptance criteria

The user approves these before tests are written (D73). Seats in the examples: A is forehand, then B, C, D in order of play; D is the dealer. Each numbered scenario is one named test.

**The crate**

1. The crate `tarok-bots` is in `src/bots`, with its own `[workspace]`, the edition and `rust-version` of the engine, and `tarok-engine` by path. The feature `arena` (on by default) holds the arena and the thread pool. `cargo test --no-default-features` builds and tests the bots without `rayon` and with the engine's default features off.
2. No file under `src/engine` or `src/train` changes. The binding's `SOURCE_HASH` stays as before; its `build.rs` counts only the engine and `tarok_env`.
3. `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass in `src\bots`. The new workflow `bots.yml` runs them and the build without default features, and is green after the push.

**What a bot sees**

4. Source scan: no file under `src/bots/src` outside the arena module names `Game`, `FullView`, `.full(`, `Deal` or `.private(`. The test reads the files.
5. Swap test. 2,000 deals, the rule bot in every seat, and 2,000 deals with the rule bot in one seat among three random bots. At each decision of a rule-bot seat: take two cards the seat has not seen and that no seat has seen in public up to then, from two other hands or from another hand and the hidden talon. Swap them in the deal. Replay the same actions on a game from the changed deal. If every action is still legal, the rule bot's choice at that decision is the same. At least 10,000 compared decisions, at least 100 in each of the phases bidding, contract choice, king call, talon pick, discard, announcements and play, and at least 100 each in klop play and berač play.

**Legal play**

6. A bot's action outside the legal set stops the arena with an error that names the deal, the seating, the seat, the bot and the slot. Test: a stand-in bot that returns an illegal slot.
7. 10,000 deals each of the rule bot in all four seats, the random bot in all four seats, and the rule bot in one seat among three random bots: no illegal action, every game ends, the four rewards of a game add up to zero within the tolerance of D147, and the entries equal `Game::score`.

**The random bots**

8. `random` chooses every legal action with the same chance. Test: in each phase, 20,000 decisions with at least two legal actions; the share of each position in the legal set is within four standard errors of 1/k.
9. A random choice depends only on (S, d, seat, letter of the bot, the number of that seat's decisions so far in the game). Test: a random bot in seat k draws the same numbers in every seating where it sits in seat k.
10. `silent-random` says "done" at every turn of the round of announcements. Outside the round its choices equal those of `random` with the same key.

**The rule bot**

11. Every line from 1 to 33 has at least one test with a built position in which that line decides, and the bot reports that line's number. Lines 1 and 2 are tested as functions of a hand with S or the berač result worked out by hand. The test names start with the line number, e.g. `h26_...`.
12. Every choice of the rule bot carries the number of the line that decided it.
13. In the 10,000 deals of criterion 7, every decision of the rule bot is decided by one of lines 3 to 33. Line 34 decides none. The share of decisions per line is reported.
14. The rule bot is deterministic: no random numbers. Each deal of criterion 7 played twice gives the same actions.

**The arena**

15. Deal d of an arena with seed S has the cards and the dealer of the first deal at table d of a `VecEnv` with base seed S, and zero radelci. Test against `VecEnv` for 100 deals.
16. Each deal is played in the eight seatings described above. The four hands at the start are the same in all eight. Test.
17. The statistics: a_d, b_d, h_d, s_d, the four intervals, the correlation and t, computed as described above. Test: a result of three deals whose numbers are worked out by hand.
18. A = B = `rule-v0` gives h_d = 0 for every deal. Test on 1,000 deals.
19. The same input gives the same two files for 1 and 6 threads, byte for byte apart from the time tags.
20. The summary file holds: the seed, the number of deals, both bots with their names and the crate version, the engine version, the threads, the seconds, the statistics of criterion 17, the decision words of D158, and the behaviour figures of criterion 26. The deals file holds per deal: d, the deal seed, the dealer, and per seating the contract, the declarer and the four rewards and entries. An existing file is refused unless `--overwrite` is given.
21. The first 10 deals of each seating are exported as game records (`record.rs`). Every one replays to the same entries. The count is in the summary.

**The measurements** (CPU, release build)

22. `rule-v0` against `random`, 1,000 deals, seed 1101: the interval of h is wholly above zero. The intervals of a and b and the half sum are reported.
23. `rule-v0` against `silent-random`, 1,000 deals, seed 1102: the interval of h is wholly above zero (open point D, option a). With option b: reported only.
24. If criterion 22 or 23 fails: stop and report. No heuristic and no number is changed to pass. The user decides.
25. The spread, 10,000 deals, seed 1103, from `rule-v0` against `random` and from the rule bot and the random bot each in all four seats. In reward and in points:
    - the standard deviation of one seat's reward per game, per bot and table kind;
    - the standard deviation over the deals of a_d, of b_d and of h_d, and the correlation of a and b;
    - per contract, with the rule bot in all four seats: the share of deals and the standard deviation of the declarer's reward;
    - the deals needed for a 95% half-width of 0.02, 0.05 and 0.1 reward (1, 2.5 and 5 points) by n = (1.96 σ / d)², for one seat and game, for one direction and for h.
26. Behaviour of the rule bot (D25), reported without threshold, in all four seats and against `random`: the share of each contract it plays as declarer, its win rate per contract, the klop rate, announcements and kontras per deal.
27. Speed: games per second and the number of threads. No threshold.
28. The spread of criterion 25 and the result of criterion 22 go into `docs/progress.md` (the build plan's done-when).

**Quality gates**

29. Check of the tests: at least eight wrong changes, put into the code one at a time, each fail a named test. Among them: the rule bot bids one contract above its ceiling; line 23 plays the card with the fewest points; seatings 4 to 7 put A in the lone seat; h is computed as (a + b) / 2; the random stream is keyed by the seating; the arena drops the last deal; a bot's illegal action is replaced by a legal one; the records come from the wrong seating. The list is in the Results.
30. `src/bots/README.md` says what is built, gives the commands in cmd syntax and points to this spec for the heuristics. `docs/architecture.md` gets a section "Bots and arena — built (spec 011)".

## Readings chosen by Claude

1. "8 seatings" (D25) is research/05 F3: A in each seat with B in the other three, and the reverse. Not the 24 permutations, not two against two (D153).
2. "Beats" is the rule of D158: the interval of half the paired difference is wholly above zero. The old rule and the half sum are reported, as D158 asks.
3. "Seeded deal files" (D25): the deals file names every deal's seed and dealer. Seed and deal number rebuild a deal. No separate input file of deals.
4. The unit is the reward of training: zero-sum, 1 is 50 points. Entries are kept beside it. This matches `evaluate.py` and the numbers of D158.
5. The arena's deals follow the seed scheme of `VecEnv`, one deal per table. `evaluate.py` uses one seed per chunk of tables. So the arena and `evaluate.py` play other deals with the same seed.
6. The rule bot is deterministic. A deterministic bot in every seat plays each seating the same, so criterion 18 can check the arena exactly.
7. The random bots' streams leave the seating out of the key. In the eight seatings the same random seat then draws the same numbers. Inferred, not measured: this lowers the spread of h.

Added during execution (2026-11-30), for the user to confirm:

8. Lines 3 and 4 decide passes. Line 3 decides a pass when the hand has no ceiling; line 4 when the lowest legal bid other than klop is valat; line 7 every other pass. Without this reading no position lets lines 3 and 4 decide, and criterion 11 asks for one.
9. Line 33 has a gap: an opponent follows after the declarer has played, and the declarer does not win now. The bot then plays its strongest legal card. The declarer takes no card of this trick whatever the bot plays, so the high card goes and the low cards stay for later tricks.
10. Criterion 8 counts the random bot's choices at the positions of rule-bot games: at each decision a random bot of that seat chooses too, and the game goes on with the rule bot's action. With random bots in all four seats a king call comes in 162 of 400,000 deals, so 20,000 king calls are out of reach.
11. Line 22 with two longest suits: their cards are pooled, then the fewest points, then the weaker (see Results, "For the user").

## Checks

- Criteria 1 to 21 and 29: `cargo test` in `src\bots`, tests written before the code.
- Criteria 22 to 27: the summary and deals files in `src/bots/results/`. The numbers in the Results come from those files, not from the console.
- The main session verifies the numbers from the files and orders a separate review pass over the diff (D72).

## Files expected to change

`src/bots/` (new: `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/view.rs`, `src/random.rs`, `src/rule_v0.rs`, `src/arena.rs`, `src/bin/arena.rs`, `tests/`, `README.md`), `src/bots/results/` (the summary files of criteria 22, 23 and 25; the deals files of 22 and 23; the deals file of 25 and the record folders stay untracked), `.github/workflows/bots.yml` (new), this spec (Results), `docs/progress.md`, `docs/architecture.md`. The build-plan row status is updated by the main session.

## Commits

1. `feat(bots): the bot interface, the random bots and the rule bot v0 (spec 011)`
2. `feat(bots): the duplicate arena in eight seatings (spec 011)`
3. `chore(ci): the bots workflow (spec 011)`
4. `docs(progress): the rule bot against random and the spread per deal (spec 011)`, with the result files.

## Open points for the user (next batch; the main session gives it its number)

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Where the bots live | (a) a new crate `src/bots`; (b) a module in the engine crate; (c) Python | (a) | The engine stays rules only and its `SOURCE_HASH` does not move. The crate builds for WASM later, for the levels of the app (D24). |
| B | When Python gets the bots (spec 012 needs them) | (a) in spec 012; (b) in this spec, as a last stage | (a) | This spec stays Rust only and fits one session. The binding is rebuilt for spec 012 anyway, after the training check of spec 010 is done with the module. |
| C | Radelci in arena deals | (a) none: every deal alone; (b) runs of 24 deals, as in training | (a) | With runs, the radelci of deal k depend on how each seating played the deals before. The eight seatings of a deal would no longer be comparable. |
| D | Which random bot criterion 23 must beat | (a) both `random` and `silent-random`; (b) `random` only, `silent-random` reported | (a) | Random play announces a valat in almost every deal (spec 018) and often bids high contracts. Beating it alone says little. The second run costs seconds. |
| E | The numbers in the heuristics | (a) as listed, after your corrections; no tuning in this spec; (b) a tuning pass on a separate seed, each change approved by you | (a) | v0 is a fixed yardstick. Tuning it on the arena would fit it to the test. Criterion 26 shows what it does. |
| F | The deal counts of D25 (2,000 routine, 10,000 release) | (a) keep them until spec 012 measures the spread between networks; (b) set new counts from this spec's spread | (a) | A deterministic rule bot against random play has another spread than two sampling networks. The counts are for network comparisons. |

- **A. Where the bots live.** (a) A new crate `tarok-bots` in `src/bots`. (b) A module `bots` in `tarok-engine`. (c) Python, reading the observation arrays. Recommended: (a). The engine stays rules only, and its `SOURCE_HASH` does not move, so the installed binding never goes stale for a bot change. The crate can be built for WASM later, for the levels of the app (D24). (b) is the fewest files, but every bot change changes the engine's sources. (c) cannot leak by construction, but it is slow and would be written again in Rust for the app.
- **B. Python access to the bots.** (a) In spec 012: a binding function that gives a bot's actions for given tables, and the eight seatings in `evaluate.py`. (b) In this spec, as a last stage gated on no GPU run using the module. Recommended: (a). This spec stays Rust only and fits one session. The binding is rebuilt for spec 012 anyway, once the training check of spec 010 (D166) is done with the module.
- **C. Radelci in arena deals.** (a) Every deal starts with zero radelci. (b) Runs of 24 deals with the radelci carried, as in training. Recommended: (a). With runs, the radelci of a deal depend on how each seating played the deals before, so the eight seatings of a deal are no longer comparable. Under (a) the arena never meets a doubled deal; training does.
- **D. Which random bot the rule bot must beat.** (a) Both: `random` (criterion 22) and `silent-random` (criterion 23). (b) `random` only, as the build plan says; `silent-random` reported. Recommended: (a). Random play announces a valat in almost every deal (spec 018) and bids high contracts often, so it loses a lot by itself. A win against the silent random bot shows more. The second run costs seconds.
- **E. The numbers in the heuristics.** (a) As listed, after your corrections. No tuning in this spec. (b) A tuning pass on a separate seed; each change goes to you first. Recommended: (a). v0 is a fixed yardstick. Tuning it on arena results would fit it to the test. Criterion 26 shows what it does, and a v1 can follow.
- **F. The deal counts of D25.** (a) Keep 2,000 and 10,000 until spec 012 measures the spread between two networks; this spec's numbers go into `docs/progress.md` as the first measurement. (b) Set new counts from this spec's spread. Recommended: (a). A deterministic rule bot against random play has another spread than two networks that sample. The counts of D25 are for comparing networks.

Also for you to check: the 34 lines of the rule bot. Correct any line by its number.

## Results

Executed 2026-11-30 in the main session (D173), Claude Code 2.1.306, `claude-opus-5-5`. Rust only, CPU only.

**Deviation from D73.** The tests of stage (a) and of the arena (stage (c)) were written before their code. The rule bot's code (stage (b)) was written before its line tests. The line tests were then written from the spec's text, with each position and its answer worked out by hand, not from the code. One test was wrong (h16: the speaker keeps the turn after an announcement) and was fixed. No line of the bot was changed to pass a test.

| # | Result | Evidence |
|---|---|---|
| 1 | Met | `src/bots/Cargo.toml`: own `[workspace]`, edition 2024, `rust-version` 1.94, `tarok-engine` by path without default features; feature `arena` (default) brings `rayon` and the engine's `vecenv`. `cargo test --no-default-features` passes; `cargo tree --no-default-features -e normal` has no `rayon` |
| 2 | Met | `git status` shows no change under `src/engine` or `src/train`. `c02_the_bindings_fingerprint_does_not_count_the_bots` |
| 3 | Met locally; CI after the push | `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, also without default features. `.github/workflows/bots.yml` |
| 4 | Met | `c04_no_bot_source_names_the_game_or_the_deal` (comments are not scanned; `Target::Game` is an action, not the game), `c04_the_scan_finds_the_forbidden_names` |
| 5 | Met | `c05_the_rule_bots_choice_does_not_depend_on_cards_it_cannot_see`: 97,300 decisions compared (31,864 swaps not replayable, skipped). Per phase: bidding 10,653, contract choice 1,811, king call 1,731, talon pick 1,811, discard 2,835, announcements 11,658, play 59,959, klop play 6,684, berač play 158 |
| 6 | Met | `c06_an_illegal_action_stops_the_arena_and_is_named` |
| 7 | Met | `c07_c13_c14_ten_thousand_deals_of_each_table`: 10,000 deals each of rule x4, random x4, rule + 3 random. Zero sum within 1e-6 x the largest reward or part (D171) |
| 8 | Met (reading 10) | `c08_random_chooses_every_legal_action_with_the_same_chance`: 22,805 deals; per phase 98,659 / 20,940 / 20,000 / 20,940 / 32,348 / 86,070 / 777,080 decisions with two or more legal actions; every position within four standard errors |
| 9 | Met | `c09_a_random_choice_depends_only_on_the_key_and_the_decision_count`, `c09_a_random_seat_draws_the_same_numbers_in_every_seating` |
| 10 | Met | `c10_silent_random_is_silent_in_the_round_and_random_elsewhere` |
| 11 | Met (reading 8) | `h01` to `h33` in `tests/rule_bot.rs`, one built position or more per line |
| 12 | Met | `c12_every_choice_names_its_line`, and in criterion 7 every rule-bot decision has a line |
| 13 | Met | Line 34 decided none of 662,287 rule-bot decisions. Shares below |
| 14 | Met | Each deal of criterion 7 played twice gives the same actions |
| 15 | Met | `c15_the_deals_are_those_of_the_vecenv` (100 deals) |
| 16 | Met | `c16_the_eight_seatings`, `c16_each_deal_in_eight_seatings_from_the_same_hands` |
| 17 | Met | `c17_the_statistics_of_three_deals` |
| 18 | Met | `c18_rule_bot_against_itself_gives_zero` (1,000 deals) |
| 19 | Met | `c19_the_files_do_not_depend_on_the_threads` (1 and 6 threads; the threads, seconds and games per second left out of the comparison) |
| 20 | Met | `c20_the_summary_and_the_deals_file` |
| 21 | Met | `c21_the_records_replay`; 80 of 80 in each run below |
| 22 | Met | h +26.91 (+25.84 to +27.97) |
| 23 | Met | h +6.35 (+6.18 to +6.52) |
| 24 | Did not apply | 22 and 23 passed |
| 25 | Met | Spread below |
| 26 | Met | Behaviour below |
| 27 | Met | Speed below |
| 28 | Met | `docs/progress.md`, entry of 2026-11-30 |
| 29 | Met | 13 wrong changes, 13 caught; list below |
| 30 | Met | `src/bots/README.md`; `docs/architecture.md`, section "Bots and arena — built (spec 011)" |

**The measurements.** Release build, 6 threads, on the training PC with no GPU run. Files in `src/bots/results/`.

| Run | Seed | Deals | a | b | h (decides) | s | corr(a, b) |
|---|---|---|---|---|---|---|---|
| rule-v0 vs random | 1101 | 1,000 | +20.65 (+19.79 to +21.51) | −33.17 (−34.80 to −31.54) | +26.91 (+25.84 to +27.97) | −6.26 (−7.01 to −5.51) | −0.40 |
| rule-v0 vs silent-random | 1102 | 1,000 | +5.64 (+5.54 to +5.74) | −7.06 (−7.33 to −6.79) | +6.35 (+6.18 to +6.52) | −0.71 (−0.83 to −0.60) | −0.54 |
| rule-v0 vs random | 1103 | 10,000 | +20.44 (+20.16 to +20.72) | −32.96 (−33.46 to −32.46) | +26.70 (+26.37 to +27.02) | −6.26 (−6.50 to −6.02) | −0.35 |
| random vs random | 1103 | 10,000 | +0.24 (−0.22 to +0.70) | −0.01 (−0.47 to +0.45) | +0.12 (−0.29 to +0.54) | +0.12 (−0.09 to +0.32) | −0.60 |

The unit is the reward: 1 is 50 points. Random play bids high and announces valat: valat as a contract is 59% of the games against the rule bot and 93% with random in all seats. So the numbers against random are large.

**Spread (criterion 25), seed 1103, 10,000 deals.** Standard deviation of one seat's reward per game:

| Table | Seat | sd (reward) | sd (points) |
|---|---|---|---|
| rule bot in all four seats | any | 0.656 | 32.8 |
| random bot in all four seats | any | 44.3 to 44.9 | 2,216 to 2,245 |
| rule-v0 vs random | rule bot alone / one of three | 19.9 / 21.5 | 994 / 1,077 |
| rule-v0 vs random | random alone / one of three | 50.9 / 53.8 | 2,547 / 2,692 |

Over the deals: rule-v0 vs random, sd of a 14.3, of b 25.3, of h 16.6, correlation of a and b −0.35. Random vs random: 23.4, 23.6, 21.0, −0.60. With the rule bot in all four seats all eight seatings are the same game, so a, b and h are 0.

Per contract with the rule bot in all four seats (share of games; sd of the declarer's reward): klop 7.8%; tri 5.9%, 0.48; dve 31.5%, 0.56; ena 50.5%, 0.68; solo tri 3.4%, 1.01; solo dve 0.8%, 0.91; solo ena 0.15%, 1.24. No berač, solo brez or valat.

Deals needed for a 95% half-width d, n = (1.96 σ / d)²:

| σ from | d = 0.02 | d = 0.05 | d = 0.1 |
|---|---|---|---|
| one seat, rule bot in all four seats (σ 0.656) | 4,135 | 662 | 166 |
| h, rule-v0 vs random (σ 16.6) | 2,631,291 | 421,007 | 105,252 |
| h, random vs random (σ 21.0) | 4,254,356 | 680,697 | 170,175 |

The rule bot's own spread fits research/05's assumption of about 50 points per seat and deal (measured 33). Against random play the spread is 30 to 70 times larger. The counts of D25 stay (D174, open point F).

**Behaviour (criterion 26).** Rule bot in all four seats: the contract it plays as declarer, as a share of games, tri 5.9%, dve 31.5%, ena 50.5%, solo tri 3.4%, solo dve 0.75%, solo ena 0.15%; win rates 78%, 77%, 79%, 85%, 92%, 87%. Klop 7.8% of games. Announcements 0.076 per game over the four seats, kontras 0. Against random (seed 1103): the rule bot declares 5% of games and wins 74% to 97% of them; it says kontra 0.71 times per game, on random's valat contracts (line 18); random says 0.34 announcements and 1.02 kontras per game.

**Decisions by line (criterion 13)**, 662,287 rule-bot decisions over the 30,000 deals of criterion 7: line 3 3.9%, 4 0.14%, 5 0.42%, 6 1.6%, 7 2.0%, 8 1.4%, 9 0.01%, 10 1.3%, 11 1.4%, 12 2.1%, 13 0.002%, 14 0.10%, 15 0.02%, 16 0.02%, 17 5.7%, 18 3.4%, 19 1.0%, 20 3.3%, 21 0.74%, 22 12.2%, 23 6.3%, 24 1.8%, 25 3.2%, 26 16.4%, 27 25.5%, 28 1.5%, 29 1.7%, 30 0.66%, 31 2.1%, 33 0.16%. Line 32 does not come up in these tables (the rule bot almost never holds a berač hand); `h32` tests it. Line 34: none.

**Speed (criterion 27).** Games per second with 6 threads, 10,000 deals x 8 seatings: rule bot in all four seats 211,839; rule-v0 vs random 534,002; random in all four seats 1,252,227. The runs of 1,000 deals take under 0.02 s, too short to time.

**Wrong changes (criterion 29).** Each put in alone; all tests run.

| Wrong change | Failing tests |
|---|---|
| The rule bot bids one contract above its ceiling | `h07` |
| Line 23 plays the card with the fewest points | `h23` |
| Seatings 4 to 7 put A in the lone seat | `c06`, `c16_the_eight_seatings`, `c20` |
| h is computed as (a + b) / 2 | `c17` |
| The random stream is keyed by the seating | `c09_a_random_seat_draws_the_same_numbers_in_every_seating` |
| The arena drops the last deal | `c18`, `c20` |
| A bot's illegal action is replaced by a legal one | `c06` |
| The records come from the wrong seating | `c21` |
| silent-random is silent at every decision | `c10`, `c19` |
| The random bot never draws the last legal action | `c08` |
| Line 12 may discard from the called suit first | `h12` |
| Line 29 unloads the fewest points | `h29` |
| A bot source names the game | `c04_no_bot_source_names_the_game_or_the_deal` |

A first version of the ninth change ("silent when 'done' is legal") changed nothing, because "done" is legal only in the round; it was replaced by the version above.

**Review pass (D72 step 4).** A separate Opus agent checked each of the 34 lines against the code and found none that departs from its text. Fixed after it: the behaviour figures above gave one letter's half of the rate; two numbers were rounded wrong; the check of criterion 7 compared the arena's entries with themselves and now compares them with a game replayed apart from the arena; `--overwrite` now clears the old records folder. Two points of the heuristics go to the user (below). If bots act illegally in several deals at once, which error the arena reports may depend on the threads; that is noted in the code.

**For the user.**
- Readings 8 to 11 above. Reading 9 fills a gap in line 33; say if another card should go there.
- Reading 11 (line 22): when two suits are equally long, the bot pools their cards and leads the one with the fewest points, then the weaker. Read the other way, it would pick the suit by the lowest slot first. Example: srce (kralj, dama, fant) and kriz (7, 8, 9): the bot leads kriz 7; the other reading leads srce fant.
- The term "Unseen" leaves out the taroks the declarer puts down face up. They are public and in no hand. An opponent holding XIX after the declarer showed XX then counts XX as unseen, so XIX is no sure winner (lines 19, 24, 26). Rare: line 13 decided 0.002% of the decisions. Adding the shown discards to "seen" would change the approved term, so it waits for you.

