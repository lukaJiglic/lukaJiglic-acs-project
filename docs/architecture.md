# Architecture

Status: **built**, as of 2026-12-31: every part this file describes exists. This file follows the code: each spec that builds a part updates its section. Decisions: D51–D64, D106–D111.

## Parts

```
                      +---------------------------+
                      |  tarok-engine (Rust)      |
                      |  rules, scoring, seeding, |
                      |  records, encoding        |
                      +-----+-----------+---------+
                            |           |
              native + PyO3 |           | wasm32 + wasm-bindgen
                            v           v
   +-------------------------------+   +--------------------------------+
   | src/train (Python, PyTorch)   |   | src/app (Vue 3, Pinia, PWA)    |
   | vectorised self-play, PPO     |   | engine and model run in the    |
   | learner on the GPU, export    |   | browser; no server             |
   +---------------+---------------+   +----------------+---------------+
                   |  weights (f16 file, versioned)     ^
                   +------------------------------------+
```

## tarok-engine (`src/engine`) — built (specs 002, 005, 006, 009, 010, 013)

One Rust crate. Rules of four-player Slovenian tarok on the Default preset, toggles, scoring, seeded deals, JSON game records, the observation and action encoding. Built natively for training and tests, and as WASM for the browser. The hand-written forward pass of the network (D54) is in it too (`src/net`, below).

Built: every contract of the Default preset (klop, the six normal contracts, berač, solo brez, valat), the round of announcements and kontra, radelci, scoring, seeded deals, JSON game records with replay, the encoding of `docs/encoding.md` and the vectorised environment. The crate is at 0.7.0. Pagat ultimo is written by its player only, with its own sign, also when that is an opponent (switch S41 b, the Default, spec 041; under S41 a the side writes it as every other bonus). `Rules::parse_stored` reads a rule text without S41 as a, so older records and sessions keep their scores. In training only, the announcer of a failed trula, kralji, kralj ultimo or pagat ultimo pays the value one declarer-side seat writes for it, kontra and radelc included (`score::FailedClaims`, spec 032, D210). It is in `training_entries()` and in the reward part of its bonus (`Rewards::training_parts`); the paper entries, `entry_parts` and the records do not hold it. The declarer's side wins on card points with 35 points plus a card: 106 thirds of a point or more (`score::THIRDS_TO_WIN`, D197, spec 031), in the normal contracts, the radelc's "won" and solo brez; `Score::won_on_a_card` marks a win at exactly 106 thirds. Odprti berač and barvni valat are built behind one switch (`Rules::extra_contracts`), off in the Default preset and in training (spec 010, criteria 46 to 60; D165, D168). The twelve T0 toggles of spec 036 are built in the engine (part 1, 0.6.0): `Rules` holds each as a typed field next to the switch, with the presets default, pagat, majority and taroknet and a text form such as `S14=b,S25=b` (`rules.rs`). They change the discard (S14), kontra (S18), the trula trick (S40) and scoring (S15, S22, S25, S26, S28, S29, S31, S32, S33). The observation writes them in G1 and G2 (`docs/encoding.md`); the reward potential of spec 038 follows S26. Records are version 2: they hold the preset and every toggle, and a version 1 record reads as the Default of before S41 (S41 a). Part 2: the environment draws each run's rules by a rules plan (`rules_plan.rs`, `Tables::with_plan`); the binding, `tarok_train/env.py` and the trainer's `[rules]` table pass the plan on, and every config so far plays the Default. A checkpoint and a weight file hold `trained_rules` and `measured_rules` (`tarok_train/rules.py`); `tarok_train/rule_inputs.py` sets a checkpoint's rule inputs before a fine-tune. Part 3: the bots, the arena, E3, E7 and `tools/eval_ladder.py` play under any rules (`--rules PRESET|SPEC`) and name them in their output. A network reads the rule inputs of the values it was trained on and the Default's for the rest, and takes slots 10 and 89 only if trained with the switch (`src/bots/src/model_rules.rs`). `rule_probe` measures how far each rule input moves a model's choices (`src/bots/src/rule_probe.rs`). Part 4: the WASM session takes the rules and keeps them; its snapshot holds them (versions 4 and 5; versions 1 and 3 hold no rules and are read as the Default of before S41). The app's rules screen SC-07 (`RulesView.vue`, `lib/rules.ts`, the `rules` store, `tarok.rules` in localStorage) picks the next session's rules; the setup sheet and the table menu name them. The WASM build is spec 019's crate `src/app/engine-wasm`.

**The forward pass** (spec 020, D54), in `src/net`: the MLP and the transformer of `model.py` by hand, weights from a safetensors file (f16 converted to f32 at load), one cache per seat. The prefix path is the cached path on a new cache, so the two are equal bit for bit. Native and WASM give the same bits: sums in a fixed order and `libm` for exp and erf. Checked against PyTorch on golden states and against ONNX Runtime. A seeded random network gets strict limits (1e-4 in f32, 1e-2 for f16 weights against f32); a trained network gets the release limits of D186 and D187 (relative 2e-3; the same most likely action in 99.9% of the states; a play check of the f16-rounded network against the original on 10,000 deals). The golden file names which limits apply. Two added dependencies, `libm` and `wide` (D386). Python writes and reads the same file format (`tarok_train/weights.py`), exports a checkpoint's actor (`export.py`) and writes the golden files (`golden.py`). The workflow `forward.yml` runs it all; `tools/check_models.py` checks the releases in `models/`.

## Bots and arena — built (spec 011), with the net bot (spec 022)

A Rust crate, `tarok-bots` in `src/bots`, with its own workspace. It reads the engine by path. Since spec 012 the binding compiles it in, and its source fingerprint counts it: a bot change makes the installed `tarok_env` stale.

- **Bots.** `random`, `silent-random` and the rule bot `rule-v0` (34 numbered lines, spec 011). A bot gets a `BotView`: the public view, its own seat's private view and the legal set. Only the arena holds the `Game`. A source scan and a swap test of hidden cards check that a bot reads nothing else.
- **Arena.** Deal d with seed S is the first deal at table d of a `VecEnv` with base seed S, with zero radelci. Each deal is played in eight seatings (D25). A match scores by the paper reward (`Rewards::paper_reward`), without the failed-claim penalty (spec 032, P6). The arena reports a, b, the half difference h that decides (D158) and the half sum s, with 95% intervals, and writes a summary file, a deals file and game records. The result does not depend on the number of threads.
- **Feature `arena`.** On by default; it brings the thread pool and the engine's `vecenv`. Without it the bots build with no threads, for a later WASM build (D24: the app's levels).
- **Net bot** (spec 022, `net.rs`). The released network as a bot: the engine's encoder writes the seat's tokens, state and mask from its `BotView` (view-based entry points, so a bot still never gets the game), the seat's cache steps the forward pass, and the action is a seeded draw from the softmax of the masked logits (D188 A). The draw uses its own exp (`exp_neg`, only +, ×, ÷ and exact scaling), so native and WASM draw the same. Its stream is the key's stream at letter NA or NB; letters A and B stay the random bots'. The arena takes `--model PATH` and the bot `net`. Against `rule-v0` (10,000 deals, seed 22100) it measured h +0.0634 (+0.0573 to +0.0694), the same as spec 012's evaluation of `tarok-c1`.
- **Choice rule** (spec 032, D204). A net bot picks its action by one of four rules: `draw` (as above; the crate's default), `likely-before-play` (the most likely action from bidding to the announcements and kontra, drawn in card play), `likely-everywhere`, `drop-under-10` (drawn after actions under 10% are dropped). A tie goes to the lowest slot. Every decision counts toward the stream, so decision n uses the same uniform number under every rule. The app's level "Agent" takes the most likely action before the first card; its cards are searched at "Težko" and drawn at a temperature at the two weaker steps. The arena takes `--a-choice` and `--b-choice` and writes the rule into the bot's name.
- **The agent's card** (specs 040 and 044, `play_choice.rs`). `agent_card` is the one function that the bots of the strongest step, the hint, the coach, the adviser, the review, "Zakaj?" and the lessons ask; it takes the draws of the next point (D384), or with a belief network hands dealt straight from that network's guess (`exact-0.67-128-2`, spec 046; none is in the app yet). The choice rule `search` on even draws, which the app played before: in card play with two or more legal cards the hidden cards are dealt again 128 times (D343; 32 before), every legal card is played on every draw, and `rule-v0` finishes the deal. The network's card gives way to the best mean + 2 × ln(the network's probability). Where only the points are left to decide, the card of the points rule is the base and gives way only to a card better by more than two standard errors. The random numbers come from a hash of the seat's view, so every caller gets the same card. Before the first card nothing is searched without a belief network. `search:N` is the same rule with N draws; the labels of specs 042 and 043 use 32.
- **Before the first card** (spec 047, `agent_ahead`, `agent_choice`). With a belief network the agent also searches at the talon pick and the discards: 256 even hands, every option the network may choose played out by `rule-v0`, the best mean + ln(the network's probability). The king call, the bids and the kontras stay with the network. The app ships no belief network yet.
- **Likely hands** (spec 044, `likely_hands.rs`). The choice rule `likely-512-0.5` is the same choice on other draws: 512 even draws are made, each is weighted by the network's shares for the places of the unseen cards to the power 0.5, and 128 are taken by weight. Klop and berač keep the even draws. The app plays it since D384 (`ChoiceRule::AGENT` without a belief network).
- **The belief network** (spec 044, part 2; the app can load it, spec 054, and ships none yet). `belief_deals.rs` plays deals of agents and other players, `belief.py` and `belief_data.py` in `src/train/tarok_train` train a network that guesses the place of every hidden card, `belief_judge.rs` measures it on the search's own draws.
- **The end of a drawn deal** (spec 045; not in the app). `finisher.rs` reads an open position, the four hands included, and says how the playing network would end it. `Model::with_finisher` puts it into the search in place of `rule-v0`; it only sees hands the search has drawn. `open_value.rs` and the program `value_labels` write its labels, `open_value.py` trains it.
- **Quick comparison** (`one_step.rs`). Every candidate is asked for its card in the same positions of one game; where a card differs, the deal is finished once after each card, by the network alone or by a search. It chooses between candidates. A release still needs the table and the match.
- **Forward pass, many at once** (spec 045). `Network::step_many` answers many seats in one pass with the bits of `Network::step`. The matrix product uses the library `wide` for eight lanes.
- **Home suits** (spec 040 part 2, D332, `Model::with_home_suits`). A network of encoding version 1 reads the called suit as pik. At the king call it is asked once per legal king with that suit in the place of pik, and the other suits in the order of the hand. The app loads every network this way; in the arena the bot's name says `:home-suits`.
- **One decision** (spec 025, `one_decision.rs`). `OneDecision` holds the network's answer at one decision: the 550 outputs in real slots and cards, the most likely action, the policy at T = 1. The net bot acts from it and the app's explanation reads it. It has a cached form (a `SeatAgent`) and a whole-prefix form with the same bits. `possible_partners` is the port of `ppo.possible_partners`.
- **Python.** Since spec 012 the binding `tarok_env` compiles the bots in (without the feature `arena`) as `tarok_env.Bots`, and its fingerprint counts `src/bots`. `evaluate.py --seatings 8` plays a checkpoint against a bot or another checkpoint in the eight seatings, with the arena's deals, letters, keys and statistics: with bots on both sides (`evaluate.match()`) it gives the arena's deals, entries and rewards to the digit, and its statistics within 1e-12.

- **Evaluation suite** (spec 033, built 2026-12-10 to 2026-12-12). `redraw.rs` redraws the cards hidden from a seat: exact over the states that agree with what the seat saw (voids, the klop and berač rules, the taken packet), each draw checked by replaying the game. It is the base of the decision loss, the test hands, the user's games and the playout bot. `tools/eval_ladder.py` runs the strength ladder (E1) and the paired comparison per contract (E8) through the arena. `src/bin/contract_table.rs` (E3, with `eval_tables.rs`) counts contracts, claims and kontras in self-play. `src/bin/team_play.rs` (E7, with `team_play.rs`) measures smearing and taking a teammate's trick for every team: declarer and partner, the seats not called, and the defenders of a declarer alone (D263). `src/bin/team_cost.rs` (spec 038 part 1, with `team_cost.rs`) measures what a seat's card choice costs at E7's spots: every legal card is played on the same redraws of the hidden cards and the deal is finished by the model. Results go to `src/bots/results/eval/<model>/`. The redraw reads only a seat's views (`Redrawer::from_view`), so a bot can use it. The playout bot (`search.rs`, D251) is such a bot: `SearchBot` with a budget `search:R:K` plays `rule-v0` playouts on R redraws for at most K candidates, `rule-v0`'s choice first, and takes the best mean; `src/bin/g6.rs` plays it against the model (G6). It is a separate type, not a `BotKind`, because the training binding matches `BotKind` without a catch-all arm. `src/bin/decision_loss.rs` (E2, with `decision_loss.rs`) measures the loss of the model's choice per kind of decision on redrawn deals finished by the model. `tests/test_hands/` and `src/bin/test_hands.rs` (E4, with `test_hands.rs`) hold hand-built positions with a named best action and count how often each bot takes it. `src/bin/user_games.rs` (E5, with `user_games.rs`) reads the app's export of kept records and gives E2's loss for the agent's moves and the user's. `tools/eval_report.py` (E6) writes `docs/eval/<model>.md` from these files.

## Report (`report/`, `tools/`) — built (spec 021)

The LaTeX source of the course report, on the course's ERK template. Nine section files; each names the course requirements it covers in a `% covers:` line. `tools/report_data.py` writes `report/generated/` from the AI log, the decisions, the spec status lines, the commit trailers and the README goals. `tools/check_report.py` checks coverage, order, limits and that the generated files are current (`--skeleton` in CI; `--final` before the hand-in). `tools/build_report.py` runs `pdflatex` twice; the `report` workflow builds the PDF in CI and keeps it as an artifact. The PDF is not committed (D175).

## Training (`src/train`) — built (specs 007, 008, 012; later runs: 014 to 018, 034, 036, 038, 039, 042, 043)

A Python package. The Rust engine steps many games at once through a PyO3 module; the network runs in PyTorch on the GPU in batches (D111). PPO with a full-information critic (D14). A transformer over play and bid tokens with a state token (D18, D30), and an MLP control. Native Windows, pinned CUDA wheel (D55).

### The signals of a release — built (spec 024)

`tarok_train/signals.py` measures a released weight file: the partner head (G8), the card-location head (G9), Q and the value head against the deal's result (G10), and Q of actions not taken by playouts. A playout forks a deal: the environment is replayed to the decision once and checked against the recorded seat and a checksum of state and mask, its `get_state` is restored into new environments of the same size and seed, the action is forced and the network plays on with a new actor per copy (the acting cache is keyed by the deal counter, which a fork keeps). Four actions are played out per decision: the best and second by Q, a random other and the rule bot's. `--record` writes the full per-decision arrays to an `.npz` file. The output is `models/<release>/signals.json`; `tools/report_data.py` turns its main numbers into `report/generated/signals.tex`.

### The collection of an update — built (spec 016)

`tarok_train/train.py`, class `Trainer`. One update collects seat-deals, then runs PPO on them. The config key `[ppo] collection` picks one of two ways to collect (D146):

- `rolling`: every table acts at every step. The collection ends when `seat_deals_per_update` seat-deals have finished that began under the current weights. Rows of deals still running are dropped at the update.
- `aligned`: every collection starts with every table at a deal's first decision. A round plays the lowest-numbered tables whose trained seats reach what is still missing (`Trainer.play_round`). Each plays one deal; a table whose deal has ended is held until the round ends. Nothing is dropped. A round that has not ended after `ROUND_STEP_LIMIT` steps stops the run. The limit is 512 steps. That is about 4× the longest deal measured (123 decisions, spec 009). It is about twice a hand count of the longest possible deal (under 250, not proven). A held table that the environment reports as done also stops the run.

A held table goes through the environment's hold flag: `step(actions, hold)` of the engine (spec 009) and of the mock (`tarok_train/mock_env.py`). A held table does not move and gets no row in the actor's batch. The engine's deals depend only on the seed, the table and the deal, so holding never changes what a table plays. The mock gets the same property from one random stream per table (`table_streams=True`), which the trainer sets for `aligned`. `rolling` keeps the mock's single stream, so its numbers are those of the code before spec 016.

```
aligned collection, one update
  every table at a first decision
  round: tables 0..k-1 play one deal each      k: the fewest tables whose trained seats reach what is missing
         step: the active tables act; the rest are held (no network row, no move)
         a table whose deal ends is held to the round's end
         a round longer than ROUND_STEP_LIMIT steps stops the run
  another round while seat-deals are missing    only with seats of a past checkpoint
  PPO on every stored seat-deal; nothing dropped
```

### Training improvements — built (spec 034)

Three changes before the bigger networks, each a config key that is off in the older configs:

- The suit order (`[model] encoding_version = 2`, D238): each seat reads its suits in a canonical order from its dealt hand (`docs/encoding.md` section 9a). The trainer maps the rows after `observe` with `tarok_train/suits.py` and stores them mapped; the slot it sends to the engine is mapped back. Evaluation and export read the version from the checkpoint; the bots from the weight file.
- `rule-v0` in the opponent pool (`[opponents] rule_share`, `max_rule_seats`, D234): a share of the deals gets 1 to 3 seats played by `rule-v0` through `tarok_env.Bots`. Those deals have no frozen seats. Rule seats are not stored and not trained.
- Learning-rate decay (`[ppo] lr_decay_share`, `lr_final_factor`, D235): the rate is fixed, then falls linearly over the last share of the run's updates. A resume with more updates recomputes it.

### Reward shaping for team play — built (spec 038 part 2)

`[ppo] shaping_weight` w, 0.0 in every config but `team-shaping-c2.toml` (1.0). The engine writes, with each observation, the acting seat's potential (`src/engine/src/encode/potential.rs`): the lead L of the declarer's side from completed tricks (half of the card-point difference, in thirds as `points.rs` counts), entered for the seats of the true declarer's side, then own − mean of the other three. L is 0 where card points do not decide the score. The rollout keeps it per decision. `ppo.prepare` adds S_k = Σ (γλ)^(j−k) F_j to the policy's advantage, with F_k = Φ_(k+1) − Φ_k, Φ = w × potential / 50 and Φ = 0 after the seat's last decision (D274). The critic, the value heads, the Q head and the realised return stay unshaped. Monitors: `shaping/mean_abs`, `sum_abs_max`, `adv_mean_abs`, `push_mean_abs`, `loss/critic_difference`.

## App (`src/app`) — built (spec 019), with the network in its module (spec 020) and as a level (spec 022)

Vue 3, Pinia, Vite, TypeScript, custom CSS variables, PWA (D52). The engine and the model run in the browser inside the WASM module. Weights are a versioned f16 file cached by the service worker (D53, D64). Hosted on GitHub Pages (D57). Storage in IndexedDB and localStorage (D58). Built by spec 019: the app on GitHub Pages plays against the bots with the engine as WASM (`src/app/engine-wasm`). Spec 020 added the network to that module (`NetModel`, `SeatAgent`). Spec 022 made it the level "Agent": the build copies the shipped model's `model.safetensors` (`models/tarok-c6` since 2026-12-22, D350; before it `tarok-c5`, D341, and `tarok-c4`, D325) under a hashed name and the service worker precaches it (a build check enforces it and the 15 MB total). The worker fetches the bytes once, hashes them (SHA-256) and loads them; the page gets only the name and hash, and nothing waits for the load (D64). A session at "net" stores snapshot version 5 (3 before S41) with the rules, the model's name, its hash and the temperature T of card play (spec 032; version 2 is read as T = 1). It resumes only with the same hash; with no model it waits, and with another it is closed and kept. The setup sheet shows the level's temperature steps (Težko, Srednje, Lažje: T = 0, 1.5 and 3, shown as 0, 0.5 and 1), each with its measured line from the shipped model's `strength.json`, which `tools/write_strength.py` writes from one match file per step. The chosen step is kept in local storage; a session keeps its T. Spec 023 added the review of a finished deal: the binding's `review(record)` replays the D59 record and returns the starting hands, the talon packets, the discards, every event and trick, and the card points. Each row of the session table opens its deal: the record is read from the session's snapshot, which has kept every booked deal's record since spec 019. Settings has "Izvozi zapise iger" (spec 033, E5): one JSON file with the kept sessions as stored (`src/lib/records.ts`), read by `src/bots/src/bin/user_games.rs`.

### The explanation of a decision — built (spec 025)

`engine-wasm/src/explain.rs` builds one JSON for a decision: the policy and Q per legal action, the choice, the value parts, the partner head, the teams and facts the seat knows, and in the discard phase the chain of discards. It reads the seat's views only (D94). `Session.explain` is for the user's current decision and keeps a cache for that seat; `explainRecord` takes decision k of a finished deal's record. The worker answers both as `explain` and `explainRecord`; the type is `Explanation` in `src/engine/types.ts`. `review` gives the record's decision index of each row. `src/model/shipped.ts` is the only file that names the shipped model. The worker sends the page the model's measured signals from `signals.json`; the build stops if that file is missing, lacks a field or was measured on other weights (`shipped-check.ts`). The module loads networks of encoding versions 1 and 2.

The coach and the grades (spec 026): `engine-wasm/src/judge.rs` returns π and Q of an intended action and of the agent's choice (`Session.judge`), and the same for every decision of a seat in a finished record (`judgeRecord`). `src/explain/judge.ts` holds the rules: when the coach stops, the grade borders, the 1% limit. The game store judges before it applies in a coached session; a held action lives in the store only, so a reload drops it. The session's snapshot holds the strictness, the stops and the moves taken back. Grades are computed from the record; since spec 051 they are kept on the device (below).

In card play the choice is the one of `play_choice.rs` everywhere: the bots of the level "Agent" at T = 0, "Namig", the coach, the grades, the key moments, the adviser and the review (spec 040, D326). `Explanation.play` says who decided (the network, the points rule or the draws), what the network alone would play, and on how many draws the card was better and worse; the sentences T10 and T11 repeat these numbers. The coach and the grades judge a card by the same draws: a loss counts only above two standard errors.

Before the first card the choice is `agent_choice` everywhere too, also for every card of a discard set. With a belief network the agent also searches at the talon pick and the discards (spec 047). `Explanation.play` then holds the numbers of that search too, the sentence T12 names them, and the coach and the grades judge these moves by the dealt hands as they judge a card. In a discard set each card has its own loss (`Step.against`), and a card that the agent lays away too costs nothing. `why.rs` alone asks for the network's own choice: the cards that an answer depends on are read from the network's probabilities, so they are shown only where the two agree.

The panel: `src/explain/clauses.ts` turns the JSON and the model's measured signals into clauses (an id, an i18n key, its values). `ExplainPanel.vue` only renders them. "Namig" asks `explain` at the user's turn; the session counts the decisions with a hint and keeps the count in the snapshot. "Zakaj?" in the deal review asks `explainRecord`. At each turn of the user the page sends `warm`: the worker's model reads the deal so far, so a first hint late in a deal is quick. `tests/unit/explain-audit.test.ts` is the audit G13.

### The adviser at a real table — built (spec 029)

The learner enters a deal played with real cards. `src/bots` finds a stand-in deal: a whole deal that fits every entry so far. The engine plays it, so the rules, the views and the network's input are the engine's own. Hidden cards differ from the true ones, and the learner's view does not depend on them (tested on 1,000 deals). `engine-wasm/src/adviser.rs` holds the evening: the hand, the list of entries, the possible cards, the refusals with the entries they contradict, undo, and the record with a mark and the cards nobody saw.

- The worker keeps the evening beside the session of play, with its own messages (`adviserStart`, `adviserEnter`, `adviserJudge` and others).
- `src/stores/adviser.ts` is the fourth store: the order "intended move, the agent's move, the real move", the correction of an earlier entry with the rest entered again, and saving after every entry. The open evening and the finished ones lie in IndexedDB under their own keys.
- `views/AdviserView.vue` and `components/adviser/` are the screens A-1 to A-8. `game/entries.ts` writes an entry as text.
- The names the learner gives the seats replace "Levi", "Zgornji" and "Desni" while the page is open (`seatNames` in `i18n`). They stay on the device.
- The explanation, the grades and the review are those of play. `explainRecord` gets no bot level for an entered deal.

In card play the coach, the grades and the adviser give a word and no number (D318), and the panel "Zakaj?" no points per move (D365).

### What the choice depends on — built (spec 027)

`src/bots/src/attribution.rs` removes one card of the hand at a time from what the seat saw and asks the network again (occlusion). The same asker swaps one card for a card the seat does not hold and repeats the whole choice, search included; a swap is shown only if the choice then equals the learner's move. `engine-wasm/src/why.rs` answers both for a live decision, an adviser entry and a finished record; the worker's requests are `why`, `whyRecord` and `adviserWhy`. The panel asks only when it shows them and writes "računam" meanwhile (`whyClauses` in `explain/clauses.ts`; clauses A0 to A2, K1 to K3, C1). The check against random weights and random order (G11) is `src/bots/src/bin/attribution.rs`; its run is `docs/eval/attribution-tarok-c6.json`.

### Levels and the seeded deal — built (spec 030)

`views/LevelsView.vue` at `#/stopnje` lists the five levels with the measured line of each network step, read from `strength.json`. "Izberi" sets the default of the next setup sheet. `#/igra?seme=N` and `#/vodena-igra?seme=N` start a session with that seed, so the demo repeats (`docs/demo.md`). The goals and what each reached are in `docs/goals.md`.

### Lessons and rule cards — built (spec 028)

- `src/bots/src/lessons.rs` finds steps for lessons in seeded deals and checks the lesson files with a model. The files are in `src/app/src/lessons/`.
- `engine-wasm/src/lesson.rs` (`LessonDeal`) replays one record move by move. The page gets the learner's view only. The worker keeps it beside the session and the evening (`lessonOpen`, `lessonStep`, `lessonJudge`, `lessonClose`).
- `src/stores/lesson.ts` is the fifth store. `views/LessonView.vue` and `components/lesson/` are the screen, at `#/lekcija/<id>`. The done marks are in `tarok.lessons` on the device.
- `game/rule-cards.ts` says which rule card a step of the table fires: a pure function of the table before and after. The game store queues the cards; the bots wait while one is open.
- All texts are in `docs/lessons/028-texts.md`. `scripts/lesson-texts.mjs` writes `src/i18n/lesson-texts.ts`; a test fails when the two differ.

### Single deals — built (spec 050)

A single deal is played outside a session: `Session::single` in `engine-wasm/src/session.rs` takes the cards' seed, the dealer, the radelci, the rules, the level and, for "Kaj če", the moves made so far. It has no next deal and no total.

- `src/lib/single.ts` builds the three kinds: a shared deal from a link (`#/deljena-igra?…`), the deal of a date (`#/igra-dneva`, the same on every device, from `daily_deal` in `engine-wasm/src/single.rs`), and "Kaj če" from a decision of a finished record (`#/kaj-ce`).
- The game store keeps shared and daily deals in IndexedDB under their own keys, beside the open session. A "Kaj če" exercise is not kept.
- `AgentDeal` plays the daily deal with the agent in the learner's seat. `src/stores/daily.ts` is the sixth store: the results of the last seven days, on the device.
- `src/lib/rules-code.ts` writes the rules as a code (a version, a letter per toggle, a check sign) and as a link (`#/pravila?koda=…`).
- `src/lib/records.ts` reads the export back. `src/lib/erase.ts` deletes everything the learner stored on the device; the precached files stay.

### Learning from the own deals — built (spec 051)

- `RecordJudge` in `engine-wasm/src/judge.rs` judges the learner's decisions of a finished record one at a time (`gradeOpen`, `gradeStep`), so the worker answers other requests in between. `src/stores/grades.ts` computes the missing grades, the newest deal first, and stops while a deal or an evening at a real table is open. The grades lie in IndexedDB by deal, with the model's SHA-256 and `GRADES_VERSION`; another model or version computes them again (`src/explain/stored-grades.ts`).
- `src/lib/study.ts` makes the puzzles and the progress out of the stored deals and grades. `src/stores/puzzle.ts` and `views/PuzzlesView.vue` (`#/uganke`) ask a graded mistake again at the lesson's table.
- `LessonDeal::bidding` deals a hand and lets the agents before the learner bid. `src/stores/bidding.ts` and `views/BiddingView.vue` (`#/vadba-licitiranja`) are a round of ten.
- `views/ProgressView.vue` (`#/napredek`) shows the numbers and `components/ProgressChart.vue` the mistakes per ten deals.
- `components/lesson/LessonBoard.vue` is the one table of the lessons, the puzzles and the bidding practice.

### The scoring calculator — built (spec 052)

`engine-wasm/src/calculator.rs` computes what each player writes from what players count at a table: the contract, the points of a side, the bonuses, the kontras. It is apart from the engine's scorer, which needs every trick, and is held to it by 50,000 random deals, 10,000 of each preset and 10,000 under random rules (`tests/calculator.rs`). The worker's request is `calculate`; it needs no model and no session. `src/lib/calculator.ts` holds the form, `src/stores/calculator.ts` the evening (`tarok.calculator` on the device), `views/CalculatorView.vue` the screen (`#/racunalo`).

### A second weight file — built, switched off (spec 054)

A release may hold `belief.safetensors` beside `model.safetensors`: the network of spec 044 that guesses the hidden cards. `src/model/shipped.ts` names it or says `null`. `src/engine/load-agent.ts` loads both in the worker; without the second the agent plays as the first alone. The SHA-256 that a stored session holds is then `model+belief`, so it does not go on with another pair. The build check and the precache check know both files.

### Two languages — built (spec 053)

- `src/i18n/sl.ts` is the source of the keys. `en.ts` is typed `Record<keyof typeof sl, string>`, so a missing text does not compile; `tests/unit/english.test.ts` compares the parameters. `t()` and `tn()` read the ref `language`, so every text changes at once. Number forms, decimals, percent and dates follow it too.
- `src/lib/language.ts` keeps the choice in the settings, takes `?jezik=en` out of the address at the start (`lib/language-start.ts`, the first import of `main.ts`) and sets `<html lang>`.
- The rules screen has its English in `src/i18n/rules-en.ts`, read through `src/i18n/rules.ts`. The lessons and rule cards are generated from `docs/lessons/028-texts.md` and `docs/lessons/053-texts-en.md` by `scripts/lesson-texts.mjs`.
- `src/lib/glossary.ts` and `views/GlossaryView.vue` (`#/slovar`) explain the terms, which stay Slovenian in both languages (D40).
- `tests/e2e/english.spec.ts` walks every screen in English and looks for Slovenian words and cut-off texts. `tests/unit/explain-audit.test.ts` audits the explanations in both languages (G13).

## Shared formats — built (specs 004, 006, 009)

- One JSON game-record schema for self-play logs, app games, adviser sessions and lessons (D59).
- The encoding contract `docs/encoding.md` (spec 004): card indices, tokens, state features, action vector.
