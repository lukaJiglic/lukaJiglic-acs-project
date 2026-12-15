# 036 — the T0 rule toggles and the rules screen SC-07

Status: **approved** (2026-12-12, D285, D286). All open points as recommended. Any check run is asked separately (D208). Parts 1 to 4 built 2026-12-13 (Results); criterion 3 amended for the scoring values (D295). Part 5, the check run, done 2026-12-15: criterion 30 missed in its third part, the rest met (Results).

Tool and model: Claude Code, side session from the main session, claude-opus-5-5 (D152).

## Goal

Every T0 rule toggle can be set per session. That holds in the engine, the training environment, the binding, the bots, the arena, the records, the WASM build and the app. The rules screen SC-07 sets the toggles, with presets. A check fine-tune shows that the network reads the toggles and loses nothing under any preset. The final agent's run (D267) then trains with the toggles drawn the same way.

The toggles are the eleven of D248 and S40's other value (C14, D248):

| Group | Toggle | Default (D44) | Other values |
|---|---|---|---|
| Play-changing | S14 discarding taroks | a, allowed, shown | b, only when the hand forces it |
| Play-changing | S18 kontra levels | a, four (×16) | b, two (×4) |
| Play-changing | S40 trula in one trick | a, the pagat wins only if it falls last (D131) | b, the pagat wins in any order |
| Scoring (G1, D47) | S15 kralj ultimo | a, 10 / 20 | b, 10 / 20 by the partner, 25 / 50 by the declarer |
| Scoring | S22 mond in a trula trick | a, mondfang applies | b, no mondfang |
| Scoring | S25 rounding | a, nearest 5, klop too | b, exact |
| Scoring | S26 partner's share | a, the same as the declarer | b, half |
| Scoring | S28 klop "full" | b, 35 or more | a, more than 35 |
| Scoring | S29 mondfang | a, −20 | b, −21 |
| Scoring | S31 solo brez | a, 80 flat | b, 80 plus the difference |
| Scoring | S32 radelc triggers | a, klop, berač and up, any valat (D164) | b, klop only; c, off |
| Scoring | S33 radelc cancellation | a, only on a win | b, after the seat's next game as declarer, won or lost |

S6 and S7 (odprti berač and barvni valat, one switch, D247) are spec 037. This spec gives the switch its record field, its G2 slot and its row on SC-07. Spec 037 takes it through training, bots and play.

## Why

- D80: T0 is "the engine on the Default preset with the 12 T0 toggles". D33 and the screen spec put SC-07 in T0.
- D248 (Batch 46 G): the other values of the 11 toggles in the engine, bots and app; SC-07 with presets; a fine-tune with the 9 scoring toggles drawn, as D47 says; S14 and S18 off the Default and S40 b carry the D98 note.
- D267: the final agent has the toggles. D282: the best model possible, no shortcuts. Open point B asks whether the play-changing toggles are trained too, so the D98 note can be lifted where a measurement allows it.
- D48: presets set every toggle; dependent toggles are greyed with the reason; a warning lists what a preset leaves unspecified. The share code stays T1 (D39).

## What exists (checked in the code, 2026-12-12)

- `src/engine/src/rules.rs`: `Rules` has one field, `extra_contracts` (spec 010, criteria 46 to 60). `Rules::DEFAULT` has it off. `Game::with_rules` takes it; `Game::with_radelci` and `Game::from_seed` use the Default.
- Every T0 rule is fixed in the code at its Default value:
  - `src/engine/src/score.rs`: `MONDFANG = -20` (S29 a); `rounded_difference` rounds to 5 (S25 a); the partner writes the declarer's entry (S26 a); `score_klop` with "35 or more" (S28 b) and rounded entries; solo brez flat in `score_high` (S31 a); `apply_radelci` gives radelci after klop, the high contracts and any valat (S32 a, D164) and cancels one on a win (S33 a); kralj ultimo 10 / 20 (S15 a); the mondfang also in a trick the pagat wins (S22 a, D118).
  - `src/engine/src/talon.rs` and `game.rs`: any tarok but the trula may be discarded, shown (S14 a).
  - `src/engine/src/announce.rs`: the kontra slots 82 to 87 are six targets; each use raises that target's level by one, up to `MORT = 4`; `multiplier` is 2 to the level (S18 a).
  - `src/engine/src/trick.rs`: the pagat wins a trula trick only if it falls last (S40 a, D131). `winner_so_far` is used by normal play, by the duty to beat (`legal_cards_negative`) and by a tarok lead in barvni valat (`winner_colour`).
- `src/engine/src/encode/mod.rs`: `SCORING_TOGGLES` lists the 9 scoring toggles with their Default option; `PRESET = "default"`. `encode/state.rs` writes G1 (19 slots, 1346 to 1364) as the Default one-hot for every row. G2 (13 slots, 1365 to 1377) is reserved and stays zero, also with the switch on (spec 010, reading 6). `docs/encoding.md` section 9: a meaning for a reserved slot keeps the version.
- `src/engine/src/record.rs`: a record has `preset` and `toggles` (the 9 scoring toggles). `Record::of_game` refuses a deal with the switch on (spec 010, reading 10). A record whose preset or toggles differ from the engine's is refused. `RECORD_VERSION = 1`.
- `src/engine/src/vecenv.rs`: `Tables::new(tables, base_seed, threads)`; every table plays the Default. A table plays runs of `DEALS_PER_RUN = 24` deals with the radelci carried; they reset at a new run. `deal_seed(base_seed, table, run, deal)` seeds each deal.
- `src/engine/src/encode/potential.rs` (spec 038 part 2, being built in the main session, uncommitted on 2026-12-12): Φ uses the difference part's formula on the unrounded lead (spec 038, readings 6 and 7).
- `src/train/tarok_env/src/lib.rs`: `VecEnv(tables, seed, threads)`, `play_deal`, `record_json`, `replay_record`; no rules argument.
- `src/train/tarok_train/train.py`: `--init-from` starts a fine-tune; the engine version may differ (spec 032, criterion 14). `LATER_KEYS` lets older checkpoints resume past a new config key. `model.py`: the transformer's state vector enters through `state_proj` (a linear layer); the MLP's through the first layer of `trunk`; the critic is an MLP over the same state. `Heads` has a linear `policy` and a linear `q` over the 160 slots.
- `src/bots`: `rule_v0.rs` (lines 1 to 34, written for the Default; `wins_now` uses `winner_so_far`), `random.rs`, `net.rs`, `redraw.rs` (already keeps `public.rules()`), `arena.rs` (no rules flag).
- `src/app/engine-wasm/src/table.rs`, `session.rs`, `review.rs`, `wasm.rs`: games start with `Game::with_radelci` (Default). `wasm.rs` refuses a model of encoding version other than 1.
- `src/app/src`: `PlayView.vue` shows "Pravila igre: Default" with "V tej različici velja samo Default." (`i18n/sl.ts`). `HomeView.vue` has a "Pravila" link with no target. The table menu shows "Pravila: Default". The level of `rule-v0` is also called "Pravila" (`level.rules`).
- Spec 033's tools: `tools/eval_ladder.py` (E1, E8), `src/bots/src/bin/contract_table.rs` (E3), `team_play.rs` (E7); all play the Default.

## Readings (Claude's, to be confirmed)

1. **A session fixes the rules.** In the app a session has one set of rules (SC-07). In the environment a table's run of 24 deals is its session. Its rules are drawn at the start of the run from `(base_seed, table, run)`. A resumed run draws the same rules without new state.
2. **S14 b.** A discard is one card per action. Under S14 b a tarok (not the trula) is legal at a discard step only when no other card may go. That is, the hand holds no suit card but kings. A discarded tarok is shown, as under a.
3. **S15 b.** When the partner wins the last trick with the called king, the declarer's side writes 10 silent or 20 announced, as under a. When the declarer wins it with the called king, the side writes 25 silent or 50 announced. That covers its own king called and the king taken from the talon (D118). A failed kralj ultimo costs the amount of the seat that held the king (Claude's reading: Tarok.net gives the values of a win only).
4. **S18 b.** Two levels: kontra and re, multiplier at most 4. A target's kontra slot is not legal once that target's level is 2.
5. **S22 b.** In a trick that the pagat wins as a trula trick, the seat that played the mond pays no mondfang. Every other capture of the mond pays as under a.
6. **S25 b.** The difference is card points minus 35 from the count of `points.rs` (rounded once from the thirds), with no rounding to 5. A win at 35 1/3 has difference 0 (D197). Klop entries are minus the exact points.
7. **S26 b.** The partner writes half of the declarer's entry (open point E for the rounding). The mondfang stays the payer's own. The radelc doubling applies first, then the half.
8. **S28 a.** "More than 35" in the whole points of the klop count: full at 36 or more.
9. **S31 b.** Solo brez scores as a normal contract of value 80. Won: 80 plus the difference. Lost: −80 minus the difference's size. Both are multiplied by kontra. The threshold is as now (D197).
10. **S32 b and c.** Under b only klop gives radelci. Under c no deal gives one; G3 stays zero and S33 has no effect (greyed on SC-07, D48).
11. **S33 b.** A radelc is used up by the seat's next game as declarer, won or lost, one per game. A klop won with a radelc still writes +140 and cancels one (D161). In training a cancelled radelc adds +70 in part 9 (D117 B), also when the game was lost. D117 B's reason holds: the seat loses the doubling it would have had.
12. **S40 b.** The pagat wins a trick with the škis and the mond in any order (D113's reading of the sources). It applies wherever `winner_so_far` decides: normal play, the duty to beat in klop and the berač contracts, and a tarok lead in barvni valat.
13. **The network's inputs.** G1 holds the one-hot of the table's scoring toggles. Four G2 slots get a meaning: 1365 S14 b, 1366 S18 b, 1367 S40 b, 1368 the switch of spec 037. Each is 1 when that value is in force. The encoding version stays 1 (2 for a suit-ordered network); `docs/encoding.md` is amended.
14. **What a model was trained on, and what was measured.** A weight file and `MODEL.md` hold two lists. `trained_rules`: the rule values the run's plan could draw. `measured_rules`: the play-changing values and the switch that passed criterion 31. A bot or the app feeds a value outside `trained_rules` as its Default input. The legal actions and the score still follow the rules in force. So `tarok-c1` and `tarok-c2` see exactly the inputs they were trained on.
15. **The D98 note.** A scoring value carries it when it is outside `trained_rules` (D47: a trained network covers the scoring toggles). A play-changing value and the switch carry it when they are outside `measured_rules` (D98).
16. **The switch before spec 037.** Until spec 037 lands, every preset sets the switch off, and pagat.com's and Majority's warnings say so. A network never takes slot 10 or 89 unless its `trained_rules` holds the switch: `net.rs` and the WASM agent mask both slots. So no model plays an untrained, random output there.
17. **The base model reads Default inputs.** In every comparison the base model of part 5 reads Default inputs (reading 14). That is how the app plays it today.
18. **The spec 038 potential.** Φ uses the unrounded lead, so S25 does not change it. S26 b halves the partner's share of Φ. Under S31 b solo brez counts the difference, so its lead enters Φ as in a solo; under S31 a it stays as spec 038 built it.
19. **Presets** (open point F). Each sets every T0 toggle. A "?" cell of `rule-switches.md` section 4 falls back to the Default. The switch follows S6, from spec 037 on (reading 16). Each preset has a warning with two lists, taken from `rule-switches.md` section 4: its "?" cells, and its T1 or T2 values that differ from the Default ("not in the app; the Default holds"). For pagat.com the second list is S1 a, S24 a, S34 a and S35 a.

| Toggle | Default | pagat.com | Majority | Tarok.net (open point F) |
|---|---|---|---|---|
| S6/S7 switch | off | on (from 037) | on (from 037) | off |
| S14 | a | a | b | b |
| S15 | a | a | a | b |
| S18 | a | a | a | b |
| S22 | a | a | a (? → Default) | a (? → Default) |
| S25 | a | a | b | b |
| S26 | a | a | a | b |
| S28 | b | a | b | b |
| S29 | a | a | b | b |
| S31 | a | a | a (? → Default) | b |
| S32 | a | a | a | a |
| S33 | a | a | a | a |
| S40 | a | b | b | b (D113) |

## Acceptance criteria

Tests are written from these criteria before the code (D73). Every value of every toggle gets a scenario test. The planted-error run of spec 010 (criteria 43 and 60) gets one wrong rule per value (D62, D72).

### Part 1: the rules in the engine (CPU)

Starts only after spec 038 part 2 is committed. Both change `vecenv.rs` and `encode/` (D109).

1. `Rules` holds every T0 toggle as its own typed field, plus `extra_contracts`. `Rules::DEFAULT` is the user's table (D44, D131, D197). `Rules::preset(name)` gives the presets of reading 19. A text form `S14=b,S25=b,...` parses and prints. An unknown toggle or letter is an error naming it.
2. With `Rules::DEFAULT` every existing test passes unchanged. The golden record is unchanged and the golden forward-pass test passes.
3. Each value of readings 2 to 12 is built, with a scenario test per value. Each test is a deal or a scoring case written out by hand. Amended 2026-12-13 (D295) for the nine scoring values (S15, S22, S25, S26, S28, S29, S31, S32, S33). Their tests may instead replay the first 25 seeded flow C deals that show the case. Each deal is played under the Default and under the value, with the same actions. Its legal actions or entries differ from the Default's exactly as the reading says. Where a value leaves a case unchanged, a second case shows that too. S40 b gets three cases: normal play, the duty to beat in klop, and a tarok lead in barvni valat.
4. The planted-error run: one wrong rule per value of criterion 3, put into the code one at a time. Each is caught by at least one test. The table of wrong rules and failed tests goes into the Results, as in spec 010.
5. Property tests: 2,000 random deals per rule set, for the presets and 16 rule sets drawn from a fixed seed. Every deal ends. Cards are conserved; the 70 points hold. The rewards sum to zero within the bound of `docs/encoding.md` section 4. Every legal action maps to a slot of the current phase.
6. `encode/state.rs` writes G1 and the four G2 slots of reading 13 from the game's rules. A test per toggle: two otherwise equal games differ in exactly that toggle's slots. `docs/encoding.md` is amended (sections 3 and 9).
7. The second scorer (`tests/flow_c_second_scorer.rs`) takes the rules. It agrees with `score.rs` on 6,000 random deals per preset and per rule set of criterion 5.
8. The spec 038 potential follows reading 18, with a test for S26 b and S31 b and one showing S25 b changes nothing.
9. Records: `RECORD_VERSION` 2. A record holds the preset name ("default", "pagat", "majority", "taroknet" or "custom") and every T0 toggle with its letter, the switch included. A record of version 1 reads as the Default. `Record::of_game` records a deal under any rules; the refusal of spec 010 reading 10 goes. `replay` plays under the record's rules and must come out the same. A record with an unknown toggle or letter is refused with the name. Tests: a round trip per preset; a version 1 file; a planted record whose toggles do not match its entries fails.
10. The engine version rises to 0.6.0, in `Cargo.toml` and `docs/architecture.md`. The checkpoint guard of D148 still refuses a `--resume` across versions; `--init-from` takes it (spec 032).

### Part 2: environment, binding and trainer (CPU)

11. `Tables::new` takes a rules plan: the Default for every run (the old behaviour), or a draw per run (reading 1). With probability `default_share` a run is exactly the Default. Otherwise each scoring toggle is drawn uniformly over its values. Each play-changing toggle then takes its other value with probability `play_share`, on its own (open points B and C). The switch stays off until spec 037. Tests: the same seeds give the same rules; `set_state` gives the same rules; over 10,000 runs each share is within 1% of the plan.
12. `get_state` and `set_state` round-trip. An old state without a plan reads as the Default plan.
13. The binding: `VecEnv(tables, seed, threads, rules=None)`, where `rules` is the plan of criterion 11 as a dict. `play_deal`, `record_json` and `replay_record` take rules. `pytest` covers each argument and the error for an unknown toggle.
14. The trainer: a config section `[rules]` with `default_share`, `play_share` and the list of toggles drawn. Every existing config gets `default_share = 1.0`, so its runs are unchanged. The keys go into `LATER_KEYS` with those values, so older checkpoints resume. The run logs per update the share of seat-deals under each toggle value, and the trained seats' mean reward in the Default runs.
15. A checkpoint and an export hold `trained_rules` and `measured_rules` (reading 14). For `tarok-c1` and `tarok-c2` both hold the Default only; a test reads them from both.
16. A tool `tarok_train/rule_inputs.py` sets the rule inputs of a checkpoint as open point D says. For each toggle, every non-Default G1 value's column is copied from its Default value's column. The four G2 columns are set to zero. This holds for the transformer's `state_proj`, the MLP's first `trunk` layer and the critic's first layer. Test: on 500 stored states the actor's and the critic's outputs are equal within 1e-6 under the Default and under each preset.

### Part 3: bots, arena, records and evaluation (CPU)

17. Every bot chooses a legal action under any rules. A property test plays 2,000 deals per rule set of criterion 5, each bot in all seats. `rule-v0`'s lines stay as written. Where a line reads a rule (the kontra levels, the tarok discard, who wins a trick in `wins_now`), it reads the rules in force.
18. `net.rs` fills G1 and G2 by reading 14 and masks slots 10 and 89 by reading 16. Tests: `tarok-c2` under the pagat.com preset reads the Default inputs; a model whose `trained_rules` holds S25 b reads S25 b.
19. `arena` and `tools/eval_ladder.py` take `--rules PRESET|SPEC` (default: the Default). The output names the rules. `contract_table` (E3) and `team_play` (E7) take the same flag.
20. A probe `src/bots/src/bin/rule_probe.rs`. It takes 2,000 positions per phase from self-play of a model under random rules. For each toggle it sets that toggle's input to each value, the rest unchanged, and records the most likely action. Output, per toggle and phase: the share of positions whose action changes, and for S31 the share of solo brez bids under a and b. Tests: a model whose rule columns are copies (criterion 16) changes nothing; a seeded run gives the same file twice.

### Part 4: WASM and the rules screen SC-07 (app)

21. The WASM session takes the rules and keeps them for the session. The snapshot holds them (format version raised; an old snapshot reads as the Default). The review replays a deal under its record's rules. The record export of D258 holds them. The WASM agent applies readings 14 to 16.
22. SC-07 is titled "Pravila igre", since the level of `rule-v0` is already "Pravila". It has:
    - a preset picker with the presets of open point F; a changed preset shows "Po meri";
    - the toggle groups of `rule-switches.md`: dealing, bidding, talon, announcements, play, scoring, session. Each toggle has a one-line description in Slovenian and its values. T0 toggles can be changed. Later-tier toggles show the value the app plays and the tag "še ni na voljo". The 3-player toggles (S36 to S39) are not listed;
    - dependencies (D48): S33 is greyed with the reason when S32 is c. S6 and S7 are one row (D247), shown off and greyed with "pride kmalu" until spec 037;
    - the D98 note "agent ni učen s tem pravilom" by reading 15, read from the loaded model, not from a fixed list;
    - each preset's warning (reading 19);
    - a slot for the rule cards (D101), filled by spec 028.
23. SC-07 is reached from the "Pravila" link of Home, from the rules line of the Play setup, and from the table menu (read-only during a session). The rules line shows the preset name or "Po meri". A change applies to the next session, and the setup sheet says so. The chosen rules persist between visits.
24. The level lines on the setup sheet (D218) are measured on the Default. Under other rules the sheet says so, unless part 5 measured them under that preset.
25. Tests: unit tests for the store (a preset sets every toggle; a change gives "Po meri"; S32 c greys S33; persistence). A Playwright test picks pagat.com, starts a session, checks the rules line and the menu, reloads and finds the same rules. WASM tests: under S18 b a target's kontra slot is never offered at level 2; under S14 b a tarok discard is offered only when forced. The look follows spec 035. Screenshots of SC-07 on 360 × 800 go into the Results.

### Part 5: the check fine-tune (GPU; asked separately, D208)

26. **Config** `src/train/configs/toggles-check.toml`: the base model's config key by key, except the run name, a new seed, the `[rules]` section (open points B and C) and the comments. Every other key follows the base, `shaping_weight` included if the base is spec 038's model. Started with `--init-from` on the base (open point A), after `rule_inputs.py` (criterion 16, open point D). 1,000 updates, about 2 hours for a 4 × 256 network at 7.1 to 7.3 s per update. Its run log goes to `docs/progress.md` (D79).
27. **Hypothesis.** The network reads G1 and G2. It changes its choices where the rules change the payoff or the legal set, most of all in bidding. It loses nothing under the Default. Under the other presets it is at least as strong as the base, which reads Default inputs there. A gain under other presets is likely small in 1,000 updates, so it is reported, not required.
28. **Checks that catch a broken run early**, at update 0, 100 and every checkpoint:
    - at update 0, the actor's and the critic's outputs equal the base's under every preset, on 500 states (criterion 16);
    - no NaN; the deal sums of the reward zero; no illegal action;
    - each phase's entropy within half and twice the base's mean over the last 100 updates of its run;
    - each part's value loss under 1.5 times that same level of the base (as spec 038, criterion 13). The critic's targets change under S26, S31 and S32, and this catches a rule input the critic does not read;
    - the trained seats' mean reward in the Default runs, over updates 51 to 100 and each later 100: not below zero by more than three standard errors. The pool starts as copies of the base;
    - the cumulative share of each plan value lies within four binomial standard errors of its planned share (D298; was three).
    A failed check stops the run and is reported.
29. **Evaluation of checkpoint 1,000**, f32 export, on the CPU, 10,000 deals × 8 seatings per match:
    - E1 against the base under the Default;
    - E1 against the base under each other preset;
    - E1 against `rule-v0` under each preset;
    - E3 per preset;
    - the probe of criterion 20 for the new model;
    - for each play-changing value trained (open point B): E1 against `rule-v0` and against the base under the Default with only that value changed.
    That is 12 to 16 matches by open points B and F. Their CPU time is measured on the first and given before the rest start.
30. **Success**, all three:
    - under the Default, the upper end of the interval of h against the base is at least 0;
    - under each other preset, the same;
    - the probe: for S26, S31 and S32, at least 1% of bidding positions change their action; under S31 b the share of solo brez bids rises. The other toggles are reported; rare ones (S15, S22, S29) may not move in 1,000 updates.
31. **The D98 note is lifted** for a play-changing value only under two conditions, both measured by criterion 29 with that value in force. Against `rule-v0` the interval of h lies above zero. Against the base its upper end is at least 0. Those values go into `measured_rules`. Every other play-changing value keeps the note.
32. **What each result means**, written now:
    - All met: the toggles train without harm. The final run draws the rules by the same plan.
    - Default strength falls: the draws take too much of the training. Next: a higher `default_share`, or a longer run.
    - Other presets fall behind the base: a rule input pushes decisions the wrong way. Read the probe for that toggle; check criterion 16's tool first (a bug).
    - The probe moves nothing: the rule inputs do not reach the decisions. Check the tool and the inputs first (a bug), then the first layer's learning.
    - A play-changing value loses to `rule-v0`: it keeps the D98 note. Its share in the final run is asked in the batch after this run.
    - Any miss: a written review of bugs, settings and measurement before the next variant (D269).
33. Results: the run log, the numbers and the reading in this spec. Weights go to `models/` only after a separate decision.

### All parts

34. Tests pass: `cargo test` (engine, bots, engine-wasm), `pytest`, the app's unit and Playwright tests, `python tools/check_skeleton.py`. A separate review pass over each part's diff before its commit. CI green after the push.

## Place in the plan to the final agent

The final agent is frozen on 5 Jan (D268). It has team play (spec 038), these toggles and the two contracts (spec 037) (D267). The user's goal is the best model possible, with no shortcut (D282). So each change gets its own check run first, and the final run combines what passed. A failure then shows in a 2-hour run, not in the final one.

The twelve toggles share one check run. They enter the network by one path, the rule inputs drawn per session. Twelve runs would take a day of GPU time for little: the probe and the per-preset matches already show each toggle's effect. Spec 037's switch gets its own run, because it adds new actions and a new trick rule.

Proposed order (open point G):

| When (estimate) | GPU | CPU and code |
|---|---|---|
| 12 to 13 Dec | spec 038's run (about 2 h) and its evaluation | spec 038 part 2 is committed; then 036 parts 1 to 3 start |
| 13 to 17 Dec | free | 036 parts 1 to 3 (about 20 criteria); 037 part 1 after them (shared files) |
| about 17 Dec | 036's check run, from the base of open point A | 037 part 1; 036's evaluation (CPU, hours measured) |
| about 19 Dec | 037's check run | 036 part 4 (SC-07) |
| from about 21 Dec | the final agent's run. Its own batch decides from scratch or a fine-tune (D272), with team play if 038 passed, the rules plan and the switch | 037 part 2 (WASM and app); specs 025 and 026 |
| to 5 Jan | a second final run if the first misses (D269), evaluation | the app reads encoding version 2 (D267, outside this spec); the final agent into the app 5 to 7 Jan |

The final run starts about two weeks before the freeze. That leaves room for one review and a second run if the first misses. The dates are estimates; a later 038 or a failed check moves them.

What carries over to a final run from scratch, and what does not: the rules plan, the G2 meanings and the evaluation carry over. The column copy of criterion 16 is for a fine-tune only. A run from scratch learns every input from the start, so its `default_share` may be lower; its batch asks that.

## Open points

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Base of the check run (amends D248, which names `tarok-c2`) | (a) the better of `tarok-c2` and spec 038's model, by 038's success criteria; (b) `tarok-c2` always | (a) | The check should start from the model the final run would build on. If 038 fails, (a) is `tarok-c2`. |
| B | The play-changing toggles in training (amends D248, which trains the 9 scoring toggles only) | (a) S14 b, S18 b and S40 b are drawn too (`play_share` 0.5 in the non-Default runs); the D98 note is lifted only where criterion 31 measures it; (b) the scoring toggles only; S14 b, S18 b and S40 b keep the note | (a) | D267 and D282 ask for the best agent with the toggles. Every preset but the Default uses S14 b, S18 b or S40 b, so under (b) they all carry the note. The G2 slots exist: no new shape. |
| C | How much of the training stays the Default | (a) half the runs exactly the Default, the rest drawn; (b) every run drawn uniformly; (c) a quarter the Default | (a) | The Default is what the user plays. Drawn uniformly, the exact Default is 1 run in 768 for the scoring toggles alone. |
| D | The start of the rule inputs | (a) before the fine-tune, the columns of the non-Default G1 values copied from the Default's, the G2 columns zero: the model starts as the base under every preset; (b) as trained: those columns never got a gradient and hold their first random values | (a) | Under (b) a non-Default value adds an untrained push to every decision at update 0. (a) gives an exact start and a clean base comparison. |
| E | S26 b: the partner's half | (a) half, rounded to a whole point, halves away from zero; (b) half, then rounded to 5 under S25 a | (a) | No source covers half with rounding to 5. (b) needs its own tie rule: 12.5 is equally near 10 and 15. |
| F | Presets on SC-07 | (a) the three of the screen spec: Default, pagat.com, Majority; (b) also Tarok.net | (b) | Tarok.net is the only preset with S15 b, S18 b, S26 b and S31 b. It costs one column of data and two more matches. |
| G | Order (amends D261: 036, 025, 026, 037, 027 to 030) | (a) as the table above: 036 parts 1 to 3, then 037 part 1, before 025 and 026; the app parts after; (b) D261 as decided | (a) | The final run needs the training side of both specs. Under (b) 037 lands after 025 and 026, too late for a final run with room for a second try. |
| H | The failed-claim penalty (D210) under S26 b | (a) the value the declarer writes for the bonus; (b) the value the announcer's own seat writes | (a) | One value per claim, whichever seat made it. Under (b) a partner's failed claim would cost half, which weakens D210's push for the partner alone. |
| I | The criteria and readings 1 to 19 | (a) approve; (b) correct by number | (a) | They follow D44, D47, D48, D98, D248 and `rule-switches.md`. Readings 2 to 12 are Claude's where the sources leave a gap; reading 3's failed kralj ultimo has no source. |

## Results

### Part 1: the rules in the engine (2026-12-13, ai-log row 12j)

Built in `src/engine` on the Default-only engine 0.5.1; the crate is now 0.6.0.

| # | Evidence | Result |
|---|---|---|
| 1 | `tests/rules_toggles.rs` (10 tests): the Default, the four presets, the text form both ways, unknown toggles and letters named in the error | pass |
| 2 | every test of the engine, the bots, the binding, the WASM crate and Python passes under `Rules::DEFAULT`. `tests/golden/record_seed_42.json` differs from the version 1 file (kept as `record_seed_42_v1.json`) only in the header: record version, engine version, the four new toggles. Every decision, entry and part is the same. Existing tests edited, and why: the engine version 0.5.1 → 0.6.0 in `tests/record.rs`, `tests/flow_c.rs` and the WASM golden files (`parity.json`, `net-parity.json`: only the version string changed); the record version 1 → 2 in `tests/record.rs` (the toggle list) and `test_spec006.py`; the G2 check of `c46_c47_c51_with_the_switch_on` (reading 13); `a_record_holds_default_rules_only` (criterion 9); the arena files of `test_spec012.py` (below) | pass |
| 3 | `tests/toggles_play.rs` (12 tests: S14; S18 in a normal and in the high contracts; S40 with its three cases) and `tests/toggles_scoring.rs` (16 tests: S15, S22, S25, S26, S28, S29, S31, S32, S33), each value with a case it changes and a case it leaves alone | pass |
| 4 | the wrong rules below | 14 wrong rules, 14 caught |
| 5 | `tests/toggles_properties.rs`: 20 rule sets (the four presets and 16 drawn from seed 36) × 2,000 deals. Every deal ends; 54 cards are conserved; the 70 points hold; the rewards sum to zero within the bound; every legal action maps to a slot of its phase; no kontra level passes the top of S18 | pass |
| 6 | `tests/toggles_encoding.rs` (3 tests): per toggle, two games that differ only in it differ only in its G1 or G2 slots; `docs/encoding.md` amended (the G2 row of section 3, the G1 and G2 notes of section 4d, the switch notes, section 9) | pass |
| 7 | `tests/flow_c_second_scorer.rs`, `second_scorer_agrees_under_every_rule_set`: 6,000 deals per rule set of criterion 5, every part and the radelci after the deal | pass |
| 8 | `tests/toggles_potential.rs` (2 tests): S26 b halves the partner's share; S25 b and S31 b change nothing | pass |
| 9 | `tests/toggles_record.rs` (6 tests): version 2, a round trip per rule set, the switch, a version 1 file read as the Default, a planted record whose toggles do not match its entries, bad headers named | pass |
| 10 | `Cargo.toml` and `docs/architecture.md` at 0.6.0. The guard of D148 is `check_engine_version` in `train.py`, unchanged; its tests in `test_spec032.py` pass | pass |

**Choices made while building** (no decision changed; for the user to read):

- **Criterion 3, the scoring values: a departure, accepted by the user (D295).** The criterion asks for a deal or scoring case written out by hand. The scoring tests (S15, S22, S25, S26, S28, S29, S31, S32, S33) do not write deals card by card. Each takes the first 25 seeded flow C deals that show the case, replays each under the Default and under the value with the same actions, and checks every part of every seat and the radelci against the reading. The play values (S14, S18, S40) have hands written out by hand. With one deal per case the S22 b wrong rule was caught only by the second scorer; with 25 the scenario test catches it too.
- **S26 b, how the half is split over the parts.** Reading 7 and open point E fix the partner's entry: half the declarer's entry without the mondfang, after the radelc doubling, rounded away from zero. The parts need a split too. Each part is halved toward zero; what is left of the rounding goes into the declarer's first nonzero part in the order game, difference, trula, kralji, kralj ultimo, pagat ultimo, valat. The second scorer computes the partner's whole half on its own, but its split copies this rule: the split is a choice, not a reading.
- **S15 b, who held the king.** "The declarer held the called king" is read from the trick in which the king was played: the declarer played it. That covers a king taken from the talon (D118).
- **The failed-claim penalty under S26 b** (open point H, a): `charge_failed_claims` reads the declarer's value, so a partner's failed claim costs the declarer's full amount.
- **`flow_c_extra.rs`, `c46_c47_c51_with_the_switch_on`.** It expected every G2 slot to be zero with the switch on (spec 010, reading 6). Reading 13 gives the switch slot 1368, so the test now expects slot 1368 at 1 and the rest at zero.
- **`a_record_holds_default_rules_only`** (spec 010, reading 10) is now `a_record_holds_the_switch`: the deal is recorded and replays.
- **The arena files of spec 012.** Two Python tests compare a match with arena files written on the running engine version. The arena was run again on 0.6.0 into `rule-v0-vs-random-1101-e060` and `rule-v0-vs-silent-random-1102-e060`. Every deal and every summary number equals the `-e051` files; each record differs only in its header (record version, engine version, the toggles). `test_spec012.py` now reads the `-e060` files.

### Wrong rules (criterion 4)

**14 wrong rules, each put into the code alone. 14 caught. None was missed.** How: as in spec 010. A copy of `src/engine` outside the repo, with `docs/encoding.md` next to it and its own target folder. One rule at a time, as a text replacement; the whole `cargo test`; the file restored after. The clean copy passes every test before the first rule and after the last. No rule failed to compile. This is the second run. The first (13 rules) was on the code before the review. There the S22 b rule was caught only by the second scorer, and nothing tested the kontra rule of the high contracts. The review fixes added 25 deals per scoring case, a test of S18 b in the high contracts and a kontra check in the property test; rule 4 is new. The second run used the code after the review, before the last comment-only edits.

| # | Value | Wrong rule | Tests that failed |
|---|---|---|---|
| 1 | S14 b | A tarok may be discarded freely | `s14_b_keeps_taroks_while_a_suit_card_may_go`, `s14_discardable_under_each_value` |
| 2 | S15 b | 25 and 50 when the partner held the called king | `s15_b_keeps_10_and_20_when_the_partner_held_the_king`, `s15_b_pays_25_and_50_when_the_declarer_held_the_king`, `second_scorer_agrees_under_every_rule_set` |
| 3 | S18 b | Three kontra levels, not two | `s18_b_stops_at_re`, `s18_b_stops_at_re_in_the_high_contracts` |
| 4 | S18 b | In the high contracts kontra goes on to mort under b | `every_rule_set_plays_whole_deals`, `s18_b_stops_at_re_in_the_high_contracts` |
| 5 | S22 b | No mondfang in any trick with the trula | `s22_b_keeps_any_other_mondfang`, `second_scorer_agrees_under_every_rule_set` |
| 6 | S25 b | The difference still rounded to 5 | `s25_b_writes_exact_klop_entries`, `s25_b_writes_the_exact_difference`, `second_scorer_agrees_under_every_rule_set` |
| 7 | S26 b | A negative half rounded toward zero | `s26_b_the_partner_writes_half`, `second_scorer_agrees_under_every_rule_set` |
| 8 | S28 a | Full at 35 under a | `s28_a_is_full_from_36`, `second_scorer_agrees_under_every_rule_set` |
| 9 | S29 b | Mondfang -20 under b | `s29_b_the_mondfang_is_21`, `second_scorer_agrees_under_every_rule_set`, `the_toggles_must_match_the_entries` |
| 10 | S31 b | The solo brez difference not times the kontra | `s31_b_solo_brez_adds_the_difference`, `second_scorer_agrees_under_every_rule_set` |
| 11 | S32 b | A high contract gives radelci under b | `s32_who_gives_radelci`, `second_scorer_agrees_under_every_rule_set` |
| 12 | S32 c | Klop gives radelci under c | `s32_who_gives_radelci`, `second_scorer_agrees_under_every_rule_set` |
| 13 | S33 b | A lost game keeps its radelc under b | `s33_b_a_lost_game_uses_a_radelc`, `second_scorer_agrees_under_every_rule_set` |
| 14 | S40 b | Under b a led pagat does not win the trula trick | `s40_b_in_normal_play`, `s40_winner_of_the_trick`, `second_scorer_agrees_under_every_rule_set` |


### Part 2: environment, binding and trainer (2026-12-13, ai-log row 12j)

Built on engine 0.6.0; the engine version stays 0.6.0, since no rule changed. CPU only; no run was made.

| # | Evidence | Result |
|---|---|---|
| 11 | `src/engine/src/rules_plan.rs`: `RulesPlan` (default share, play share, the toggles drawn). `Tables::with_plan` and `VecEnv::with_plan` draw each run's rules at its start from `(base_seed, table, run)`; `Tables::new` is the Default plan. `tests/rules_plan.rs` (10 tests): the same seeds give the same rules; each table plays its runs under the drawn rules; `set_state` gives the same rules; over 10,000 runs each value's share is within 1% of the plan; only the listed toggles move; a bad plan is refused with its reason; under the Default plan each table's first game equals `Game::from_seed` of its deal seed, built without the environment. That the Default is unchanged over many deals is shown by the existing environment, golden and arena tests, which pass unchanged | pass |
| 12 | `EnvState` holds the plan; `set_state` refuses a state of another plan. The binding's `get_state` gives `rules_plan`; `set_state` without it reads the Default plan. `test_spec036.py`: `test_c12_*` (3 tests) | pass |
| 13 | The binding: `Tables(tables, seed, threads, rules=None)` with the plan as a dict; `play_deal`, `record_json` and `replay_record` take `rules` (a preset name or the text form). New: `rules(table)`, `finished_rules()`, `rules_text()`, `rule_slots()`, `RULE_TOGGLES`, `RULE_PRESETS`. `EngineEnv` and `env.make` take the plan. `test_spec036.py`: `test_c13_*` (11 tests), each argument and the errors for an unknown toggle, a bad letter, S6, a toggle twice, a share out of range, a missing or unknown key | pass |
| 14 | `[rules]` in `train.py` (`default_share`, `play_share`, `toggles`), checked; all 28 configs have the Default plan; `LATER_KEYS` and `LATER_SECTIONS` let a checkpoint from before resume. With a drawing plan the run logs per update `rules/<toggle>_<letter>` (share of trained seat-deals), `rules/seat_deals`, `rules/default_share`, `rules/default_seat_deals` and `rules/default_reward` (the trained seats' mean reward in deals under the exact Default). `test_spec036.py`: `test_c14_*` (9 tests; one gives `_count_rules` two ended deals with known rules, seats and rewards and checks every count) | pass |
| 15 | A checkpoint holds `trained_rules` and `measured_rules`; an export writes both into the weight file's metadata and `MODEL.md`. `tarok_train/rules.py` reads them; a file without them reads as the Default. `test_spec036.py`: `test_c15_*` (5 tests), including `tarok-c1` and `tarok-c2` read as the Default and an export's metadata. The `MODEL.md` line is not tested | pass |
| 16 | `tarok_train/rule_inputs.py`, run as `python -m tarok_train.rule_inputs --checkpoint IN --out OUT`. `test_spec036.py`: `test_c16_*` (4 tests). On 500 stored states, after the tool, every output of the actor (policy, Q, value, partner, cards) and the critic under each preset, and under each preset with S6 a and S32 c, is within 1e-6 of the Default's, for the transformer and the MLP. Before the tool a preset moves the outputs by more than 1e-3 | pass |

**Choices made while building** (no decision changed; for the user to read):

- **The draw.** A run's rules come from their own random stream, seeded from the deal seed of `(base_seed, table, run, 2^64 − 1)`. The deal seeds are not touched, so the Default plan deals exactly the cards it dealt before. A drawn run may come out equal to the Default by chance (1 drawn run in 6,144 under the full plan with `play_share` 0.5). The logs count it as a Default run.
- **A state of another plan is refused**, as a state of another base seed is. A run resumed with a changed `[rules]` stops with an error.
- **`replay_record(text, rules)`** replays under the record's own rules. With `rules` it also checks them: a record under other rules raises `ValueError`.
- **What the logs count.** Only the trained seats of stored deals, so the shares are those of the training data. The plan's shares are of runs, so the logged shares follow the plan only over many updates (criterion 28 checks the cumulative share).
- **`trained_rules` of a fine-tune** is the union of its plan's values and the start checkpoint's list. `measured_rules` is carried from the start; a run measures nothing. Criterion 31 sets it after part 5's evaluation.
- **`trained_rules` always lists each toggle's Default value**, also under a plan that never draws it (`default_share` 0 with `play_share` 1 still lists S40 a). Reading 14 says "the values the plan could draw"; the Default is kept since every fine-tune so far starts from a Default-trained base.
- **The mock environment** takes only a plan that is the Default in every run; any other plan in a mock config is a config error.
- **`rule_inputs.py`** writes a new checkpoint and never changes its input. It notes the source and its SHA-256 under `rule_inputs`.
- **The criterion's `VecEnv`** is the binding's `Tables` class and `tarok_train.env.EngineEnv`; both take `rules`.

### Part 3: bots, arena, records and evaluation (2026-12-13, ai-log row 12j)

Built in `src/bots` and `tools/eval_ladder.py` on engine 0.6.0. CPU only; no training. The tests are in `src/bots/tests/rules.rs` (23 tests; one runs by hand with `--ignored`).

| # | Evidence | Result |
|---|---|---|
| 17 | The 20 rule sets of criterion 5 (copied from the engine's `tests/common`) plus the Default and pagat.com with S6 a: 2,000 deals each, the bot in all four seats, the arena as referee. Random, silent random and `rule-v0` (`c17_the_fixed_bots_*`); the playout bot at budget 2:3 (`c17_the_playout_bot_*`); `tarok-c2` for 10 deals per set in every run and 2,000 per set by hand, which passed (`c17_the_net_bot_*`). No illegal action. Who takes a trula trick now follows S40 in force in `rule-v0` (`wins_now`), in the redraw's duty-to-beat bans and in the team-play measure; in barvni valat both `rule-v0` and the team-play measure use the suit rule, as the engine does (`c17_rule_v0_reads_*`, `c17_rule_v0_and_team_play_read_barvni_valat`, `c17_the_team_play_measure_*`, `c17_the_redraw_*`, 5 tests). `rule-v0`'s kontra and discard lines choose from the legal set, which the engine builds by S14 and S18 | pass |
| 18 | `src/bots/src/model_rules.rs`: the model's `trained_rules` and `measured_rules` read from the weight file; a missing key is the Default; a bad list is refused. `net.rs` writes the rule inputs of the rules the model knows (each value it was not trained on reads as the Default, reading 14) and takes slots 10 and 89 out of the choice unless `trained_rules` holds S6 a (reading 16). Tests: `tarok-c2` under pagat.com reads the Default inputs and the rest of the state is unchanged; a `tarok-c2` copy with S25 ab in `trained_rules` reads S25 b and not S29 b; over 300 deals under S6 a the net bot never takes slot 10 or 89, legal at more than 300 decisions; the lists' text form and its errors (`c18_*`, 7 tests) | pass |
| 19 | `--rules PRESET|SPEC` in `arena`, `contract_table`, `team_play` and `tools/eval_ladder.py` (default: the Default). The output JSON holds `"rules": {"preset", "text"}`; the summary, the deal file and the records are under the rules; eval_ladder adds `-rules-<name>` to its file names when the rules are not the Default, so the Default's files keep their names. Tests: `c19_*` (4 tests: the argument, the arena's files and records, E3 and E7 run as programs, E3's numbers differ under S25 b) and 3 tests in `tools/tests/test_eval_ladder.py` | pass |
| 20 | `src/bots/src/rule_probe.rs` and the program `rule_probe`. Positions come from the model's self-play under rules drawn per deal by a plan of all twelve toggles (`default_share` 0, `play_share` 0.5); one position per phase per deal, only where the model has a choice. Output per toggle and phase: the share of positions whose most likely action changes; for S31 the share of solo brez bids under a and b. Tests: a `tarok-c1` copy whose rule columns are copies changes nothing; `tarok-c1` itself changes something; a seeded run gives the same file on 1 and on 4 threads, and another seed other positions (`c20_*`, 3 tests). Baseline runs, 2,000 positions per phase, seed 36201: `src/bots/results/eval/tarok-c2/rule-probe.json` and `src/bots/results/eval/tarok-c1/rule-probe.json` (below) | pass |

Planted-fault run: 9 faults, one at a time (the trick winner of `rule-v0`, the redraw and team play under the Default; the net reading the rules in force; slots 10 and 89 not taken out; `trained_rules` ignored; the arena and E3 playing the Default; the probe not setting the inputs). The first run caught 7. The redraw fault and the slot fault were missed; two tests were added (`c17_the_redraw_does_not_ban_*`, and a check in `c18_a_model_trained_on_the_switch_*`). The second run caught both.

**Choices made while building** (no decision changed; for the user to read):

- **Where the model's rule lists live.** In the bots crate (`model_rules.rs`), not in `net.rs`, so the WASM agent of part 4 can use the same code.
- **The legal set the network sees.** A model without the switch sees slots 10 and 89 as illegal, in the mask too, so its policy is spread over the other actions. The engine always offers another action there.
- **The probe's positions.** Each deal gives at most one position per phase, picked by a seeded hash, so positions of one deal do not crowd a phase. The rules of the position are the ones drawn for its deal; the probe sets one toggle's inputs on top of them. It reads the network's inputs directly (not `trained_rules`), since it asks what the network does with each input.
- **The probe's size.** `--max-deals` defaults to 100 × `--positions`. The file holds no time, so two seeded runs give the same file; the thread count does not change it.
- **The arena's old functions** (`run`, `play_deal`, `play_seating`) stay and play the Default; the new `*_under` functions take the rules.

**The probe on the released models** (2,000 positions per phase, seed 36201; about 8 minutes each on 6 threads). Neither model was trained on a rule input, so this is the floor part 5's check run is read against. The share of positions whose most likely action changes, in %, for the largest toggle in each phase:

| Model | Bidding | Contract choice | King call | Talon pick | Discard | Announcements | Card play |
|---|---|---|---|---|---|---|---|
| `tarok-c2` | 0.40 (S33) | 0.15 (S15) | 0.05 (S15) | 0.25 (S32) | 0.65 (S32, S33) | 0.60 (S29) | 0.90 (S26, S32) |
| `tarok-c1` | 0.35 (S33) | 0.20 (S29) | 0.35 (S6) | 0.30 (S29) | 0.75 (S29, S33) | 0.35 (S22) | 0.85 (S22, S26) |

Every toggle stays under 1% in every phase. Under S31 a and b neither model bids solo brez at any of the 2,000 bidding positions. Criterion 29 asks for at least 1% in bidding for S26, S31 and S32 after the check run; the floor in bidding is 0.30% or less for those three.

**The review pass** (Opus, over the diff) found no bug that blocks. It found 2 gaps and 6 smaller points:

- Barvni valat: `rule-v0` and the team-play measure used the normal trick rule there. Fixed; a test added, and two more planted faults (each module ignoring barvni valat), both caught. Barvni valat is played only with S6 a.
- The 2,000-deal net-bot run of criterion 17 is `#[ignore]`d. It was run by hand: 44,000 games (22 rule sets × 2,000 deals, `tarok-c2` in all four seats) in 18.5 minutes, no illegal action.
- The determinism test now runs the probe on 1 and on 4 threads.
- `mask_switch` was a second, redundant mask of slots 10 and 89; removed, since the choosable set already builds the mask.
- `eval_ladder.py`'s file tag: one rule set now gives one name (toggle order, Default values dropped); a bad `--rules` stops with a message.
- `RuleValues::contains` no longer panics on a letter past h.
- Left as they are: `decision_loss`, `team_cost` and `test_hands` read the full legal set; they run under the Default only, so slots 10 and 89 are never legal there. The WASM agent is part 4.

### Part 4: WASM and the rules screen SC-07 (2026-12-13, ai-log row 12j)

Built in `src/app/engine-wasm` and `src/app/src` on engine 0.6.0. The WASM tests are in `src/app/engine-wasm/tests/rules.rs` (10 tests), the app's unit tests in `src/app/tests/unit/rules.test.ts` (19 tests), the browser test in `src/app/tests/e2e/rules.spec.ts` (Chromium and WebKit). The WASM layer was written just before its tests, not strictly tests first; the app's tests were written before the app code.

| # | Evidence | Result |
|---|---|---|
| 21 | `Session` takes the rules (`new_under`; the JS constructor and `startWithModel` take a preset name or the text form) and keeps them for every deal. The snapshot holds them: versions 4 (no model) and 5 (model) with a `rules` text; a Default session still writes the old versions 1 and 3 without the key, so an older app reads it. Versions 1 to 3 read as the Default; a 4 or 5 without readable rules is refused. The review replays a deal under its record's rules. Each deal's record (version 2) holds the preset and the toggles, so the export of D258 holds them. The WASM agent is the net bot of the bots crate, which applies readings 14 to 16 since part 3. Tests: `c21_*` (8 tests: a taroknet session's records replay under taroknet; snapshot and restore under pagat.com; the Default's snapshot has no `rules` key; bad snapshots refused; the model and the temperature kept with the rules; the review under S25 b, S28 a, S29 b; no entry of a first deal marked doubled under S25 b; slots 10 and 89 never taken under S6 a); in the app, a session started from the setup sheet under pagat.com keeps pagat.com after a change on SC-07, and its record holds it | pass |
| 22 | `src/app/src/views/RulesView.vue` with the data in `src/app/src/lib/rules.ts`. Title "Pravila igre". The four presets of open point F; a changed preset shows "Po meri". The seven groups of `rule-switches.md`, every toggle but S7 (one row with S6) and S36 to S39, each with one line in Slovenian and its values. The twelve T0 toggles can be changed. Later toggles show the value the app plays and "še ni na voljo". S33 is greyed with its reason when S32 is c. The S6/S7 row is off and greyed with "pride kmalu". The D98 note is read from the loaded model's lists (`NetModel.rules()`): a scoring value outside `trained_rules`, or another value outside `measured_rules`. Before the model loads there is no note; in the read-only view, only for a session of the level Agent; not on a greyed toggle. Each preset's warning names what its source does not say and what the app does not have (section 4 of `rule-switches.md`), and the switch. An empty slot for the rule cards (D101). A unit test checks the toggles, letters, Defaults and presets against the engine's `rulesCatalog()` | pass |
| 23 | Routes `#/pravila` (the next session's rules) and `#/pravila-seje` (the session's rules, read-only). Home's "Pravila" link is live. The setup sheet's rules line shows the preset name or "Po meri", opens SC-07 and says that a change applies to the next session. The table menu names the session's rules and opens the read-only view; after a reload it reads them from the stored snapshot. Without a session it shows the next session's rules. The choice is kept in localStorage (`tarok.rules`); an unknown stored value falls back to the Default | pass |
| 24 | Under rules other than the Default the setup sheet says "Opisi stopenj so izmerjeni po pravilih Default." Part 5 has measured nothing yet, so the line shows for every preset but the Default | pass |
| 25 | Unit tests for the store: a preset sets every toggle; a change gives "Po meri" and going back the preset; S32 c greys S33; only T0 toggles change; persistence; an old stored value. The Playwright test picks pagat.com, starts a session, checks the rules line and the menu, picks Tarok.net for the next session, reloads, and finds pagat.com in the session's view and Tarok.net as the choice (Chromium and WebKit pass). WASM: under S18 b a target's kontra is never legal at level 2 or above (`c25_*`, random speaking bots, over 50 cases); under S14 b a tarok discard is offered only when forced (steered hands, at least 3 forced and over 10 free cases). The look follows spec 035: tint panels, segments with the chosen value in navy, the tokens only (`look.test.ts` passes). Screenshots below | pass |

Screenshots at 360 × 800 (Chromium), in `docs/design/app-036/`: `sc07-default-top.png` (the Default), `sc07-pagat-top.png` (pagat.com with its warning), `sc07-pagat-play.png` (the play group, with the D98 note at S40 b), `sc07-pagat-session.png` (the session group).

**Choices made while building** (no decision changed; for the user to read):

- **The old snapshot format stays for the Default.** A session under the Default writes version 1 or 3 as before, so a page of the previous version can still resume it. Versions 4 and 5 are used only for other rules.
- **A third Pinia store.** Criterion 25 asks for a rules store; spec 019's criterion 27 allowed two stores. The architecture test now lists `game`, `rules` and `table`, one per concern.
- **The read-only view after a reload.** The table menu's view reads the live session's rules; after a reload, before the session resumes, it reads them from the stored snapshot.
- **The D98 note before the model loads** is not shown: there is no list to read yet.
- **Tarok.net's S40** is b, as in the approved preset table (readings, D113). Section 4 of `rule-switches.md` has no S40 row; the table of this spec is the one built.
- **The raw game of spec 020** (`RawGame`, the parity tests) stays under the Default; it is not part of play.
- **A flaky test found, not caused here.** `net-store.test.ts`, "Nadaljuj on a net session …", fails about half the time when its file runs whole, in the cleanup after the test ("attempted to take ownership of Rust value while it was borrowed"). It fails at the last commit too (5 of 10 runs), so it predates this part.

**The review pass** (Opus, over the diff) found no bug that blocks. It ran the WASM tests, the unit tests, the type check and the style check. It found 2 test gaps and 5 smaller points:

- The reload check could pass with a view that reads the chosen rules instead of the session's. The Playwright test now picks Tarok.net for the next session before the reload.
- The review test compared the result with itself, so the "plain" score under the Default would pass. A new test checks that no entry of a first deal is marked doubled under S25 b. Planted fault (the plain score under the Default): caught. The review's start position (`review.rs`) differs only in the rules, which do not change the dealt hands; no test can see it.
- Tarok.net's S40: noted above; no change.
- The read-only view without a session showed the Default as the session's rules; it now shows the next session's rules.
- The D98 note no longer shows before the model loads, in a session the agent does not play, or on a greyed toggle.
- Left as it is: a version 4 or 5 snapshot whose rules equal the Default is read and written back as version 1 or 3.

### Part 5: the check fine-tune (preparation, 2026-12-13, ai-log row 12j)

Prepared, not run. The run waits for the user's explicit yes (D208).

- **Config** `src/train/configs/toggles-check.toml`: `team-shaping-c2.toml` key by key, except the name, the seed (36) and `[rules]`: `default_share` 0.5 (open point C), `play_share` 0.5 (open point B), the nine scoring toggles and S14, S18, S40. `shaping_weight` stays 1.0, since the base is `tarok-c3` (D293). A test checks this key by key (`test_c26_*`).
- **Start** (criterion 16 on the real checkpoint): `rule_inputs.py` on `tarok-c3`'s source checkpoint (`checkpoint-001000.pt` of `team-shaping-c2-transformer-20261212-133909`, SHA-256 `e26d5cb2…`, as in `MODEL.md`) wrote `runs/toggles-check-start/checkpoint-001000-rules.pt`. On 500 states the start's actor and critic outputs under each preset equal the base's under the Default: largest difference 0. Without the tool the presets move them by up to 1.04 (pagat.com), 2.64 (Majority) and 5.94 (Tarok.net).
- **The checks of criterion 28** are a tool, `tarok_train/rules_check.py`: `--start` for the start, and the run's log against the base run's. Tests: `tests/test_spec036_part5.py` (18 tests: a healthy log passes; nine planted faults, one per check, each fail their check; a losing Default window fails alone; a log that stops early fails; a log without the illegal-action monitor fails; with the plan's sampling noise a healthy run passes the share checks at four standard errors at every checkpoint; the start check passes after the tool and fails without it or with a moved Default output; the read check below). The base levels over the last 100 updates of `tarok-c3`'s run: entropy bidding 0.097, contract choice 0.025, king call 0.203, talon pick 0.232, discard 0.389, announcements 0.126, play 0.318; `loss/critic` 0.097; `loss/critic_difference` 0.0058.
- **Readings of the checks** (Claude's): the entropy and the losses are read over the last 100 updates logged. "Each part's value loss" is `loss/critic` and `loss/critic_difference`, as in spec 038; the trainer logs no other part. The binomial standard error of a share counts runs of 24 deals, not seat-deals, since the plan draws once per run.
- **One check added** (review of this preparation): at each checkpoint the network must read the rule inputs. Under each preset but the Default its outputs differ from its own Default outputs by more than 1e-4 somewhere (`--checkpoint`). A run whose observation kept the Default features would otherwise pass every log check. The log must also reach the checkpoint's update (`--until`), so a run that crashed does not pass on a short log.
- **Time**: the base run took 7,715 s (2 h 9 min) for 1,000 updates.
- **The review pass** (Opus) found no error in the plan's shares, the tag names or the config. It found that the 26 share checks at three standard errors, read at ten checkpoints, stop about one healthy run in seven (its simulation: 3.1% at update 100, 14.4% over the run). The limit was a decision: Batch 62 A, answered as four (D298). The tool's `--share-sigmas` defaults to four. It also found the two gaps closed above. The NaN check cannot fail on a real log, since the trainer stops on a non-finite number before it logs it; it stays as a guard.

### Part 5: the check run (2026-12-14 and 15, ai-log row 12j)

**The run** (D299). `toggles-check`, 1,000 updates from `tarok-c3`'s checkpoint with the rule inputs: 35,422,093 decisions in 6,937 s (1 h 56 min), exit 0, no illegal action. Every checkpoint from 100 to 1,000 passed every check of criterion 28. The run's log lines are in `docs/progress.md`. The switch S6 was off in the run and in all matches.

**The evaluation** (criterion 29). The f32 export at update 1,000 (SHA-256 `454cbccc…6211731`), on the CPU, 10,000 deals × 8 seatings per match, seeds 36901 to 36914. Points per deal for the new model's seat, with 95% intervals. Files: `src/bots/results/eval/toggles-check/`.

| Rules | against the base (`tarok-c3`) | against `rule-v0` |
|---|---|---|
| Default | +1.05 (+0.77 to +1.32) | +5.68 (+5.39 to +5.98) |
| pagat.com | +0.85 (+0.59 to +1.12) | +5.77 (+5.47 to +6.07) |
| Majority | +0.58 (+0.31 to +0.86) | +5.74 (+5.44 to +6.03) |
| Tarok.net | +0.78 (+0.56 to +0.99) | +5.42 (+5.12 to +5.71) |
| Default, S14 b | +0.88 (+0.61 to +1.15) | +5.82 (+5.52 to +6.11) |
| Default, S18 b | +0.59 (+0.35 to +0.83) | +6.06 (+5.77 to +6.35) |
| Default, S40 b | +0.69 (+0.42 to +0.96) | +5.79 (+5.49 to +6.09) |

**The contract tables** (E3, self-play, 10,000 deals per preset, seed 36920). The new model plays two contracts under every preset:

| Rules | ena: share, won, points | solo tri: share, won, points |
|---|---|---|
| Default | 76.7%, 68.9%, +20.1 | 23.3%, 77.1%, +42.2 |
| pagat.com | 76.1%, 68.8%, +19.8 | 23.9%, 77.1%, +41.9 |
| Majority | 74.9%, 69.1%, +20.3 | 25.1%, 76.8%, +41.2 |
| Tarok.net | 72.1%, 69.3%, +20.3 | 27.9%, 75.2%, +38.4 |

**The probe** (criterion 20, 2,000 positions per phase, seed 36201). The share of positions whose most likely action changes when only that toggle's input changes:

| Toggle | bidding | contract choice | king call | talon pick | discard | announcements | card play |
|---|---|---|---|---|---|---|---|
| S6 | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% |
| S14 | 0.50% | 0.15% | 0.20% | 0.05% | 0.40% | 0.10% | 0.50% |
| S15 | 0.10% | 0.15% | 0.25% | 0.15% | 0.45% | 0.15% | 0.95% |
| S18 | 0.15% | 0.05% | 0.20% | 0.05% | 0.30% | 0.15% | 0.85% |
| S22 | 0.35% | 0.20% | 0.05% | 0.30% | 1.15% | 0.15% | 0.65% |
| S25 | 0.40% | 0.05% | 0.10% | 0.10% | 0.50% | 0.15% | 0.50% |
| S26 | 3.20% | 0.55% | 1.80% | 1.55% | 3.65% | 0.85% | 4.50% |
| S28 | 0.15% | 0.00% | 0.35% | 0.15% | 0.90% | 0.25% | 0.70% |
| S29 | 0.25% | 0.25% | 0.15% | 0.00% | 0.40% | 0.20% | 0.75% |
| S31 | 0.45% | 0.25% | 0.25% | 0.25% | 0.60% | 0.45% | 0.60% |
| S32 | 0.50% | 0.25% | 0.65% | 0.20% | 1.55% | 0.45% | 1.20% |
| S33 | 0.15% | 0.00% | 0.25% | 0.10% | 0.90% | 0.15% | 1.30% |
| S40 | 0.30% | 0.05% | 0.00% | 0.10% | 0.90% | 0.15% | 0.55% |

The run's base copied the Default's columns for the toggles and set the new ones to zero (criterion 16). So at update 0 no toggle could move a position (inferred; no probe was run at update 0), and the shares above are what 1,000 updates added. S6 is 0 because its input started neutral and the run never drew it. For scale: `tarok-c1` and `tarok-c2` hold random columns there that were never trained. They reach 0.40% in bidding and 0.90% in card play by noise alone.

| Criterion | Condition | Result |
|---|---|---|
| 30, first | against the base under the Default, upper end at least 0 | **met**, +1.05 |
| 30, second | the same under pagat.com, Majority and Tarok.net | **met**, +0.85, +0.58, +0.78 |
| 30, third | S26, S31 and S32 each move at least 1% of bidding positions; more solo brez under S31 b | **missed**. S26 moves 3.2%. S31 moves 0.45% and S32 0.50%. Solo brez is never the most likely bid, under a or b |
| 31 | S14 b, S18 b, S40 b: above 0 against `rule-v0`, upper end at least 0 against the base | **met** for all three. Against `rule-v0` +5.82, +6.06, +5.79; against the base +0.88, +0.59, +0.69 |

So the success of criterion 30 is **missed in its third part**. The run lost nothing against `tarok-c3` under any preset. What the toggles alone cost or gave was not measured (Limits).

**The review of the miss** (D269).

- *A bug?* No sign of one. S26 goes through the same inputs and moves 3.2% of bidding and 4.5% of card play. From the first checkpoint on, the outputs move under every preset other than the Default.
- *S31.* The condition was probably set too high. The contract-prize tool (spec 039) looked at 40,000 first bids afterwards. Under S31 b solo brez is the best first bid in 0.03% of them, under S31 a in 0.01%. In the second look it lost 18.6 points (−36.4 to −0.8) in the 4 spots where it was picked twice. This is evidence, not proof. The tool finishes the deals with the rule bot and the playout bot, not with the network. It looks at first bids only, and 4 spots are few.
- *S32.* We cannot tell. S32 says which games give a radelc: berač and higher, any valat, and klop. The network almost never plays the high contracts, and about 0.5% of the training deals gave a radelc (inferred from the log's mean of 0.0205 per deal). The prize tool counts one deal and does not see radelci, so it cannot say whether S32 should change a bid.
- *The settings.* A likely cause for S32 is the one of spec 039: the network gives the rare contracts almost no probability, so it hardly meets the rule (inference). This run did not test it. It does not explain S31 if solo brez should not be bid anyway.

**What it means** (criterion 32). The criterion names no case for a probe that moves part of the toggles, so this is the session's reading. Default strength did not fall, no preset fell behind, and the rule inputs reach the decisions (S26). The recommendation is to take the plan of draws into the final run as it is. The user decides that in the batch on the final agent (D267). The probe's condition for that run needs a new text. S26 in bidding can stay; it is named after seeing these numbers. S31 should be judged against what the prize tool finds. For S32 and S33 the probe needs positions where a seat holds a radelc. Today every probed deal starts with none, so its numbers for S33 say nothing about the rule.

**Limits.**

- The gain over the base is not a gain from the toggles. The new model had 1,000 more updates. A control run without toggles was not made, so the toggles may also have cost part of a larger gain.
- One seed, one run.
- Both models play almost only ena and solo tri. The new one plays less solo tri (11.3% of seat-deals against 18.3% under the Default) and wins more of its games.

**The D98 note** (criterion 31). All three values meet both conditions: S14 b, S18 b and S40 b may go into `measured_rules`. The app ships `tarok-c1` (D227), so nothing changes on the screen now. The values belong to the model file of whatever is released.

**How it was made.** The session that started the evaluation stopped before it was done. Another one finished it on 15 Dec with the same list of matches. The probe ran beside the matches. No weights were released.
