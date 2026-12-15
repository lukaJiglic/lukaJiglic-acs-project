# 037 — odprti berač and barvni valat through training, bots and the app

Status: **approved** (2026-12-12, D286). All open points as recommended. Any check run is asked separately (D208). **Parts 1 and 2 built, part 4 not run** (D304): part 1 built on branch `spec-037-part1`: the Rust side and E8 on 2026-12-14, criteria 3, 4 and 5 (the binding, the trainer, `rule_inputs.py`) on 2026-12-15. Batch 64 (the F4 block under the open hand) is answered: the engine stays, the encoding text is amended (D302). Part 2 (WASM and the app) built on 2026-12-15. Part 4 is prepared and is not run (D304): both contracts stay playable, the network does not bid them, the note of D98 stays. Part 3 to come.

Tool and model: Claude Code, side session from the main session, claude-opus-5-5 (D152).

## Goal

Odprti berač (90) and barvni valat (125) can be played everywhere. That holds in training, the binding, the bots, the arena and the evaluation, the records and reviews, the WASM build and the app. Both stay behind the one switch `Rules::extra_contracts` (D247), off in the Default preset (D44 amended). A check fine-tune shows that the network learns when to take them and when not to, without loss with the switch off. The final agent's run (D267) then trains with the switch on in part of its sessions.

## Why

- D247 (Batch 46 F): both move to T0. Spec 037, after spec 036, takes the switch through the environment, binding, bots, arena, records, WASM and app. The agent carries the D98 note until it is trained on them. S6 and S7 stay one switch. Amends D44.
- D267: the final agent has the two contracts. D282: the best model possible, no shortcuts.
- The engine has both since spec 010 (criteria 46 to 60, D165, D168), pinned off. Nothing outside the engine core passes the switch.

## What exists (checked in the code, 2026-12-12)

- Engine (spec 010, criteria 46 to 60; tests in `src/engine/tests/flow_c_extra.rs`):
  - `src/engine/src/rules.rs`: `Rules::extra_contracts`; `may_bid` adds odprti berač (slot 10). Slot 11, a bid of barvni valat, is never legal (S7 b out of scope).
  - `src/engine/src/game.rs`: `Game::with_rules`. `may_raise` makes slot 89 legal as the declarer's first action of the round, after the last discard, in solo tri, solo dve and solo ena (spec 010, readings 8 and 11). After the raise the contract is barvni valat.
  - `src/engine/src/trick.rs`: `winner_colour`. A suit is led: the highest card of that suit wins, and a void seat's tarok does not win. A tarok is led: `winner_so_far`, with the trula rule of S40.
  - Odprti berač: `EventKind::HandShown` (token 267) after the first trick; `PublicView::shown_hand`; F2 and F3 hold the shown hand. Barvni valat: `EventKind::BarvniValat` (token 158) and block D3 (868).
  - Scoring: odprti berač ±90, barvni valat ±125, part 0, times the kontra on the game (D162); early end (D163); radelci (S32 a).
  - `src/engine/src/record.rs`: refuses a deal with the switch on (spec 010, reading 10). Spec 036 criterion 9 removes the refusal.
- Inputs that no network has seen used: bid token 12 (odprti berač), contract tokens 25 and 26 (odprti berač, barvni valat), event tokens 158 and 267, B2 slots 720 and 721, D3 (868), and from spec 036 G2 slot 1368. The policy and Q outputs of slots 10 and 89 never got a gradient. (`docs/encoding.md` sections 2, 3 and 5; `model.py` `Heads`.)
- Python: `tarok_train/contract.py` has `HAND_SHOWN` and the slot group `ANNOUNCE_BARVNI_VALAT` (89). Slot 89 is in the phase "announcements" of the entropy controller. `possible_places` treats a raised barvni valat as its solo contract (spec 010, review pass).
- Bots: `src/bots/src/rule_v0.rs` has lines 1 to 34. Line 2 (`is_berac_hand`) bids berač; line 32 plays the berač declarer by the klop lines; `berac_opponent` defends berač. Odprti berač and barvni valat fall to `normal_play`, which ignores the shown hand. `wins_now` uses `winner_so_far`, not the colour rule. `rule-v0` never raises. `redraw.rs` keeps the shown hand as known. `team_play.rs` counts odprti berač in its berač group and has no spots in barvni valat.
- Spec 038 reading 6: the shaping's lead L is 0 in odprti berač and barvni valat.
- WASM: `src/app/engine-wasm/src/view.rs` already sends `shown_hand` and the event `handShown`. `table.rs`, `session.rs` and `review.rs` start games with the Default rules (spec 036 part 4 adds the rules).
- App: `src/app/src/game/slots.ts`, `bubbles.ts`, `result.ts` and the table components name the ten Default contracts. No button for odprti berač or the raise; no view of a shown hand.
- Spec 010's check run (criterion 61) ran with the switch off.

## Readings (Claude's, to be confirmed)

1. **One switch, drawn per session.** The switch is a rule of the session, like the toggles of spec 036 (its reading 1). In the plan of spec 036 criterion 11, the switch is drawn in the non-Default runs with probability `switch_share` (open point A). The Default runs keep it off.
2. **The new inputs and outputs start from their neighbours** (open point B). Before the fine-tune, each new input copies the input of the closest decision the network knows; where none fits, it starts at zero:

| New | Copied from |
|---|---|
| bid token 12, odprti berač | bid token 10, berač |
| contract token 25, odprti berač | contract token 23, berač |
| contract token 26, barvni valat | contract token 27, valat |
| event token 158, the raise | event token 150, valat announced |
| event token 267, hand shown | zero |
| B2 720, odprti berač | B2 718, berač |
| B2 721, barvni valat | B2 722, valat |
| D3 868, G2 1368 | zero columns |
| policy output, slot 10 | slot 8 (berač), bias −ln 10 |
| policy output, slot 89 | slot 81 (announce valat), bias −ln 10 |
| Q output, slots 10 and 89 | slots 8 and 81, no change |

   The state columns change in the actor's first layer and in the critic's. The bias of −ln 10 makes each new action a tenth as likely as its source at the start. Slot 10 is also legal where slot 8 is not: after a bid of solo brez, and in some contract choices. There slot 8's output was never trained either. There the copy is no guarantee; criterion 22 measures it.
3. **`rule-v0` gets new lines 35 to 40.** They extend spec 011's list; the user may correct them line by line (open point D).
    - 35, bid: odprti berač when the hand has no tarok and, in every suit it holds, it holds the lowest cards with no gap (black 7, 8, …; red 4, 3, …). Such a hand can never be made to beat, so it wins. The test is a sure one and fires very rarely; criterion 6 measures the rate. Otherwise line 2 as now.
    - 36, declarer of odprti berač: as line 32 (the klop lines).
    - 37, defender of odprti berač, leading: if the declarer plays fourth in this trick, the lowest card of a suit in which the shown hand holds a higher card. Otherwise as `berac_opponent`. Reason: every seat must beat if able, so a defender after the declarer would rescue it.
    - 38, defender of odprti berač, following: the lowest legal card. The duty to beat still applies through the legal set.
    - 39, the raise: raise only if every card of the hand is a sure winner. Out of play are the seat's discards and the talon packets the opponents keep. A suit card is sure when every other card of its suit still in play is lower. A tarok is sure when every other tarok still in play is lower, with one exception for the trula rule (S40): the škis is sure only if the seat holds the mond or the pagat, or one of them is out of play. Otherwise pass on the raise.
    - 40, barvni valat: the declarer leads a sure winner, the highest first. A defender plays the lowest card that beats the trick so far, if any; else the lowest legal card by points. `wins_now` uses `winner_colour` in barvni valat.
4. **The D98 note** for the switch is lifted only where part 4's criterion 25 allows it (spec 036 readings 14 and 15: `measured_rules`).
5. **E7 and spec 038's shaping.** Odprti berač stays in E7's berač group. Barvni valat's defenders are measured as a team by the colour trick rule, as spec 036 part 3 built it (amended by D300; the first text said barvni valat has no team spots). Its deals count in E3 and E8.
6. **The app shows the open hand** (open point F). After the first trick of odprti berač, the declarer's remaining cards lie face up at its seat, in a compact row. A user who is the declarer sees the mark "tvoje karte so odprte".

## Acceptance criteria

Tests are written from these criteria before the code (D73). Each new path gets scenario tests. The planted-error run of spec 010 gets one wrong rule per new rule line or path (D62, D72).

### Part 1: environment, binding, trainer, bots and evaluation (CPU)

Starts after spec 036 parts 1 to 3 (shared files, D109).

1. `Tables` draws the switch per run by reading 1 (`switch_share`). Tests: the same seeds give the same switch; `set_state` keeps it; over 10,000 runs the share is within 1% of the plan. With the switch on, slots 10 and 89 come up as legal; slot 11 never.
2. Every observation of a table with the switch on sets G2 slot 1368. Test: two equal games differ only in that slot and in what the switch makes legal.
3. The binding passes the switch in spec 036's rules dict (criterion 13). `play_deal`, `record_json` and `replay_record` handle deals of both contracts. `pytest`: a whole deal of each through `play_deal`, its record and its replay.
4. The trainer: `[rules]` gets `switch_share`. Every existing config gets 0.0, also in `LATER_KEYS`. The run logs per update: the share of switch-on deals; the count of deals of odprti berač and barvni valat; their declarer wins. `possible_places`, the critic's targets and the reward parts agree with the engine on 1,000 random deals of each contract.
5. `tarok_train/rule_inputs.py` (spec 036 criterion 16) also applies reading 2, for the transformer and the MLP. Tests on 500 stored states: the logits of slots 10 and 89 equal those of slots 8 and 81 minus ln 10 where both are unmasked; the Q of 10 and 89 equals that of 8 and 81; with the switch on, every other output equals the base's output on the state with each new input replaced by its source.
6. `rule-v0`'s lines 35 to 40 (reading 3), with `wins_now` reading `winner_colour` in barvni valat. Tests, written first: a hand for each line where it decides, with the expected action. A hand where line 2 bids berač and line 35 does not bid odprti berač. A raise hand of all sure winners; one a single card short; one whose škis is sure only through the held pagat. 2,000 random deals with the switch on: every choice legal, and line 34 ("no line applies") decides nothing. The rate of line 35 and line 39 on 10^6 random deals goes into the Results.
7. Every other bot (random, silent-random, net) plays legal actions in 2,000 random deals with the switch on, in all seats. A net with the switch outside its `trained_rules` never takes slot 10 or 89 (spec 036 reading 16).
8. The arena, `eval_ladder.py`, `contract_table` (E3) and E8 run with the switch on, through spec 036's `--rules` flag. E3 and E8 list both contracts. `team_play` (E7) counts odprti berač in its berač group (reading 5).
9. E4 fixed test hands (D257, open point E): six per contract, each with its seat and auction written out. Odprti berač: three hands that win against best defence, and three berač hands that lose with the hand open. The raise: three hands of sure winners and three solo hands that miss. Each is checked by the playout bot of D251 as defenders; a hand of line 35's kind is sure by its own test. A tool reports the model's choice and its probability at each hand.
10. A decision-value tool `src/bots/src/bin/new_action_value.rs`. It runs switch-on self-play of a model, with a CPU cap of 6 hours. It collects up to 500 decisions where the model bids odprti berač, and up to 500 where it raises. At each, it plays the deal out twice on the true cards: once with that action, once with the model's most likely other action. The rest is played by the model, most likely everywhere. Output: the count and the mean paired difference in the seat's reward × 50, with a 95% interval. Tests: a seeded run gives the same file twice; a planted model that always bids odprti berač on a losing hand gets a negative mean.
11. Records: a whole deal of each contract round-trips through `Record::of_game` and `replay` in spec 036's record format. A golden record of each contract is added beside the Default golden record.

### Part 2: WASM and the app

12. The WASM session plays both contracts under rules with the switch on (spec 036 criterion 21). The bot levels choose legal actions in them. The review replays them.
13. Bidding (T-2): with the switch on, "Odprti berač" is a bid button between solo brez and valat, enabled only when legal. The contract choice offers it too.
14. The raise: with the switch on, after the last discard of solo tri, solo dve or solo ena, the declarer sees "Barvni valat" in the action bar. It sits beside the announcements and "Brez napovedi". A bot's raise appears as a bubble. The contract chip changes to "Barvni valat".
15. The open hand (reading 6, open point F), after the first trick of odprti berač, at every seat, for the rest of the deal.
16. Barvni valat in play: the trick winner is the engine's (the colour rule). A rule card popover for the colour rule is a slot for spec 028.
17. Results and review: the deal-end sheet and the review show both contracts with their values (±90, ±125, kontra), radelci and early ends.
18. SC-07: the row "Odprti berač in barvni valat" becomes a switch (spec 036 criterion 22). The presets pagat.com and Majority set it on (spec 036 reading 19). The D98 note follows spec 036 reading 15.
19. Tests: Playwright, with a seeded session under the pagat.com preset. A deal of odprti berač to its end, the open hand visible after trick 1. A deal of barvni valat raised by the user, with the colour trick winner. Unit tests for the slot names and the result texts. Screenshots of both on 360 × 800 go into the Results.

### Part 3: the evaluation in the report

20. `tools/eval_ladder.py` and spec 033's E6 report name the rules of each match. With the switch on they list both contracts in E3 and E8, and the decision values of criterion 10.

### Part 4: the check fine-tune (GPU; asked separately, D208)

21. **Config** `src/train/configs/contracts-check.toml`: the base's config key by key, except the run name, a new seed, `switch_share` (open point A) and the comments. The base is open point C. Started with `--init-from` after `rule_inputs.py` (criterion 5). 1,000 updates, about 2 hours for a 4 × 256 network. Its run log goes to `docs/progress.md` (D79).
22. **Checks that catch a broken run early**, at update 0, 100 and every checkpoint:
    - at update 0, on 5,000 switch-on deals with the started model: the share of odprti berač bids, overall and where slot 8 was masked, and the share of raises. Each is at most a tenth of berač's or announced valat's share plus three standard errors (reading 2);
    - no NaN; the deal sums of the reward zero; no illegal action;
    - each phase's entropy within half and twice the base's level; each part's value loss under 1.5 times the base's;
    - from update 100, the two new contracts together stay under 5% of switch-on deals. Untrained play bids high contracts and loses them (spec 010, criterion 61); this catches a run that does not learn out of it;
    - once 200 deals of a new contract have been played since the last read, its declarer win rate is logged; a fall over two reads in a row is reported;
    - the trained seats' mean reward in the switch-off runs, as in spec 036 criterion 28.
    A failed check stops the run and is reported.
23. **Hypothesis.** With the switch on, the network learns to bid odprti berač and to raise where these pay, and to pass where they do not. Its defenders use the open hand. Both contracts are rare (at most a few percent of switch-on deals), so whole-deal matches cannot show a gain. The decision values of criterion 10 and E4 measure it where the contracts come up. With the switch off, play is unchanged.
24. **Evaluation of checkpoint 1,000**, f32 export, on the CPU:
    - E1 against the base with the switch off (the Default), 10,000 deals × 8 seatings;
    - E1 against the base under the Default with only the switch on, the same size. The base never takes slot 10 or 89 (spec 036 reading 16), so it is a fair "without the contracts" player;
    - E1 against `rule-v0` under pagat.com, reported;
    - E3 and E8 with the switch on: per contract the count, the win rate and the points with intervals;
    - E7's berač group with the switch on, against the base: the defence of odprti berač;
    - the decision values of criterion 10;
    - E4 (criterion 9).
25. **Success**, all four:
    - with the switch off, the upper end of the interval of h against the base is at least 0;
    - with the switch on, the same: the new actions cost nothing in whole deals;
    - criterion 10: for each new action with at least 100 decisions, the upper end of the interval is at least 0 and the mean is above 0; an action with fewer decisions is reported, not judged;
    - E4: the model's most likely choice is right on at least five of the six hands per contract.
    The D98 note for the switch is lifted only if all four are met.
26. **What each result means**, written now:
    - All met: the switch trains without harm. The final run draws it by the same share.
    - Switch-off strength falls: the new inputs or the draws disturb the rest. Check reading 2's start (a bug) and the switch-off share; a smaller `switch_share` is the next variant.
    - Switch-on whole deals fall: the new actions are taken where they lose. Criterion 10 and E3 show which. Next: the bias of reading 2, or a longer run.
    - A decision value below zero: the network takes the action on the wrong hands. E4 and E3's win rate show whether it is bidding or play.
    - Too few decisions for criterion 10: the action is too rare at this length. The final run's longer training is the test; its batch asks about a larger share.
    - E4 fails for the raise only: the raise comes up only after solo tri, dve or ena. The batch after the run asks whether to train it on more solo deals.
    - Any miss: a written review of bugs, settings and measurement before the next variant (D269).
27. Results: the run log, the numbers and the reading in this spec. Weights go to `models/` only after a separate decision.

### All parts

28. Tests pass: `cargo test` (engine, bots, engine-wasm), `pytest`, the app's unit and Playwright tests, `python tools/check_skeleton.py`. A separate review pass over each part's diff before its commit. CI green after the push.

## Place in the plan to the final agent

Spec 036's section "Place in the plan" holds the whole order. For this spec:

- Part 1 comes right after spec 036 parts 1 to 3 and before specs 025 and 026 (spec 036 open point G). The final run needs it.
- The check run follows spec 036's check run. Its base is the model 036's check ends with, if that met its success (open point C). One change per run, so a failure points to its cause.
- Parts 2 and 3 run beside the GPU work. They are done before the final agent goes into the app (5 to 7 Jan, D268).
- The final agent's run draws the switch as this check run did, adjusted by its result. The start of reading 2 is for a fine-tune only; a run from scratch learns the new inputs from the start.

## Open points

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | How often the switch is on in training | (a) in half of the non-Default runs (a quarter of all, with spec 036's `default_share` 0.5); (b) in every non-Default run (half of all); (c) in a quarter of the non-Default runs | (a) | Both contracts are rare and need exposure. A switch always on outside the Default would never be seen off with other toggles, as Tarok.net plays. (a) keeps the switch independent of the other draws. |
| B | The start of the new inputs and outputs | (a) each from its closest known neighbour, the new actions at a tenth of their source's odds (reading 2); (b) as trained: never updated, first random values | (a) | Under (b) the first bids of odprti berač and raises are random, and early losses may push the network off both for good. (a) starts from the closest decision the network knows, at low odds. |
| C | Base of the check run | (a) the model of spec 036's check run if it met its success, else that run's base; (b) one combined check of 036 and 037 | (a) | One change per run. A combined run saves about 2 hours, but a miss would not say which part caused it (D269, D282). |
| D | `rule-v0`'s lines 35 to 40 (reading 3) | (a) as written: sure tests for the bid and the raise, so `rule-v0` almost never bids odprti berač; (b) also a looser odprti berač test, checked by playouts | (a) | `rule-v0` is a baseline; a sure test needs no tuning. The network's own bids give the contract its deals in the evaluation. (b) can come if E3 shows too few. |
| E | E4 hands for the two contracts | (a) six per contract by Claude, with the auction written out, checked by playouts, read by the user (as D257); (b) the user writes them | (a) | As D257 for the other test hands. |
| F | How the app shows the open hand | (a) face up at the declarer's seat, in a compact row, for all seats (reading 6); (b) behind a button "Pokaži karte" | (a) | The rule shows the hand to everybody. A button would hide public information. |
| G | The criteria and readings 1 to 6 | (a) approve; (b) correct by number | (a) | They follow D247, spec 010 and spec 036. |

## Results

### Part 1: the Rust side (2026-12-14, ai-log row 12j)

Built in a worktree on branch `spec-037-part1`, so the running check run of spec 036 kept its binding and bots. Criteria 3, 4 and 5 (the binding, the trainer, `rule_inputs.py`) need a rebuild of `tarok_env`; they are done after that run and its evaluation end.

| # | Evidence | Result |
|---|---|---|
| 1 | `src/engine/tests/rules_plan.rs` (7 new tests): `RulesPlan::with_switch_share`, drawn last on the run's stream, so a share of 0 gives the rules of before; the same seeds give the same switch; `set_state` keeps it; 10,000 runs at 0.25 give 0.25 ± 0.01; with the switch on slots 10 and 89 come up and 11 never | pass |
| 2 | `src/engine/tests/extra_switch.rs`, `c2_…`: 600 seeds, two equal games with and without the switch differ in the state only at slot 1368 and in the masks only at slots 10 and 89 (added, never removed) | pass |
| 6 | `src/bots/tests/extra_contracts_bot.rs` (12 tests and one ignored): a hand for each of lines 35 to 40; line 35 also at the contract choice; a berač hand line 35 leaves alone; the raise on all sure winners, not a single card short, the škis sure only through the mond or the pagat, the kept talon out of play. 2,000 switch-on deals of `rule-v0` and random in turns: every choice legal, line 34 never; lines 37, 38 and 40 decide 228, 2,017 and 44 times | pass |
| 6 | the rates on 10^6 random deals (ignored test, run by hand): line 35 bid odprti berač 0 times; the raise was offered 41,265 times and line 39 raised 0 times. Both tests are sure ones (open point D, a), so both fire almost never | recorded |
| 7 | covered by spec 036's `src/bots/tests/rules.rs`: c17 plays the fixed bots on 2,000 deals under switch-on rule sets; c18: a net without the switch in its trained rules never takes slot 10 or 89 | pass |
| 8 | `src/bots/tests/extra_contracts_eval.rs` (5 tests): the arena's `--rules` takes the switch, both contracts are in its table per contract, its records replay; E3 lists both; E7 counts odprti berač in its berač group; rule-v0's games under the Default take the same actions, deal by deal, as with the switch on (300 deals, but for new contracts). `src/train/tests/test_spec037.py`: E8 (`eval_ladder.py`) on a switch-on match lists both contracts | pass |
| 9 | `src/bots/tests/test_hands/extra.txt`: 12 hands (O1 to O3, B1 to B3, R1 to R3, M1 to M3), the format's new action `raise`. `src/bots/tests/extra_hands.rs`: the named action best by 2 points or more with the playout bot (32 redraws, cap 8) defending, 64 redraws per hand (ignored test, run by hand: margins O1 to O3 +40 each, B +78/+52/+66, R +445/+347/+415, M +18/+46/+40); and with `rule-v0` finishing on 1,024 redraws for all but B2. Line 35's own test passes the O hands only. The tool is `test_hands --hands tests\test_hands\extra.txt` (below) | pass |
| 10 | `src/bots/src/new_action_value.rs`, `src/bots/src/bin/new_action_value.rs`, `src/bots/tests/new_action_value.rs` (3 tests): a seeded run gives the same file twice (another seed another file); a planted model whose first bid is odprti berač gets a mean of −159 (95% [−180, −138]) on 12 auction bids; `tarok-c2`, without the switch trained, takes neither action. The cap is by the wall clock: collection stops at half of it, the valuation then runs to its end, and the file says when the cap was passed | pass |
| 11 | `src/engine/tests/extra_switch.rs`, `c11_…`: a deal of each contract round-trips and equals its golden record (`tests/golden/record_odprti_berac_seed_42.json`, `record_barvni_valat_seed_42.json`); 400 seeds × 2 round-trip | pass |

Clippy (`-D warnings`) and fmt clean for the engine and the bots; the bots build without the `arena` feature (the WASM path).

**`tarok-c2` on the twelve hands** (`test_hands`, the model's choice and its probability of the named action): it passes 3 of 12, the three M hands (no raise; probabilities 0.88, 1, 1). It names valat at the contract choice of all six O and B hands and declines every raise. The model was never trained with the switch, so it cannot take slots 10 and 89 (spec 036 reading 16), and the switch's input slot 1368 is new to it. `rule-v0` passes all 12, the playout bot (32 and 128 redraws) 11: it names odprti berač on B2.

**Choices made while building** (no decision changed; for the user to read):

- **The B hands.** In klop and both beračs a seat must beat the highest card of the trick when it can. A low card under the declarer's card therefore does not catch it: the seats after it beat it. The declarer is caught when it is fourth in a trick of a suit where it holds only cards above those played. The B hands are built on that: a king or queen with only the 7 under it.
- **B2 and `rule-v0`.** `rule-v0`'s defence does not find B2's trap, so B2 is checked by the playout bot only; criterion 9 names the playout bot.
- **Criterion 6, the škis sure only through the held pagat.** No raise hand can show this. For the held pagat to be sure, every other tarok must be in the hand or out of play: 20 taroks in at most 16 places. The unit test of `sure_winner` covers the case instead (`h39_the_skis_is_sure_only_through_the_mond_or_the_pagat`).
- **Line 35 at the contract choice.** Line 35 now also names odprti berač at the contract choice when the hand is sure, before line 8. Under the Default the slot is not legal, so nothing changes there.
- **The arena's line count** (`LINES = 41`): the decision count per line had 35 slots, and lines 35 to 40 panicked the arena. Found by criterion 8's test.
- **Criterion 10, two kinds of odprti berač.** The tool counts a bid of odprti berač in the auction and the naming of it at the contract choice apart and together; the cap of 500 is on both together. The second is a different question (after winning with a lower bid).
- **Criterion 10, the planted model.** The plant acts on the deal's first bid only, and its seat keeps odprti berač at the contract choice. A plant at every turn would bid it again in the other action's playout and in all four seats.

**Reading 5 and E7 (D300).** Reading 5 said barvni valat has no team spots in E7. Spec 036 part 3 built E7 spots in barvni valat by the colour rule, with a test that wants at least 20. The user kept them; reading 5 is amended.

**Line 37 (D301).** Line 37 (reading 3) leads the weakest card of a suit where the open hand holds a higher one. Under the duty to beat, the second and third seats must beat that card when they can, so the declarer can often play under and escape. The trap works when the declarer is fourth and the seats before it cannot beat (the B hands' note). A sharper line 37 would lead only when the two seats between hold no higher card of the suit, which a defender cannot know of its partners. The user kept the line as written.

### Part 1: the binding and the trainer (2026-12-15, ai-log row 12j)

| Criterion | Test or file | Result |
|---|---|---|
| 3 | `src/train/tarok_env/src/lib.rs`: the plan dict takes an optional `switch_share` (0 when missing, so older dicts and states read as before). `src/train/tests/test_spec037.py`: the plan dict and its range; `get_state`/`set_state` keep the switch plan, and a state saved before spec 037 fits a plan with 0; a whole deal of odprti berač and one of barvni valat through `play_deal`, `record_json` and `replay_record` under `S6=a`, refused under the Default | pass |
| 4 | `[rules] switch_share` in the config schema, in `LATER_KEYS` (0.0) and in all 29 configs (0.0); refused outside 0 to 1. `plan_is_default` and `trained_rules` know the switch. The run logs `rules/switch_deal_share`, `rules/S6_a`/`S6_b`, and per contract `rules/odprti_berac_deals`, `…_declarer_wins` and the same for `barvni_valat`. The declarer wins come from a new engine getter, `finished_declarer_wins` (`vecenv.rs`, `Score::declarer_won`). On 1,000 steered deals of each contract: the true place of every unseen card is a possible place; the critic's hidden features hold it; no partner; after odprti berač's first trick F3 names the declarer's open hand; the parts sum to the reward, the reward is zero-sum, the declarer's game part is 90 or 125 times a power of two with the sign of its win flag | pass |
| 5 | `tarok_train/rule_inputs.py --new-actions` applies reading 2 (the spec 036 mode is unchanged). On 500 switch-on states (each new input in at least ten rows), transformer and MLP: logits of slots 10 and 89 equal those of 8 and 81 minus ln 10, their Q equal; every other output, the critic's too, equals the base's on the rows with each new input replaced by its source (largest difference under 1e-4). The test writes reading 2's table out itself; six broken versions of the tool each fail it | pass |

**Choices made while building:**

- **Token 26 is never written.** Barvni valat comes from the raise, which writes token 158 (`docs/encoding.md`). Token 26's embedding row is copied from valat's as reading 2 says, but no state holds it.
- **Barvni valat wins in the trainer test.** Random play never takes all twelve tricks, so the 1,000 steered deals hold only losses. The won case is checked on the raise hands R1 to R3 (criterion 9).
- **The F4 block and the open hand.** After odprti berač's first trick the declarer's cards are in F2 and F3 for the other seats, but F4 still marks them unseen. `docs/encoding.md` said F4 is "not in own hand, not played, not shown". The user kept the engine (Batch 64, D302); the encoding text now names the exception.

### Part 2: WASM and the app (2026-12-15, ai-log row 12j)

| # | Evidence | Result |
|---|---|---|
| 12 | `src/app/engine-wasm/tests/extra_contracts.rs` (3 tests): whole sessions of both contracts at the levels random, rules and net; every bot choice legal; the review replays the record; under the Default neither action is offered | pass |
| 13 | `tests/unit/extra-contracts.test.ts`: the ladder with the switch on has "Odprti berač" between solo brez and valat, enabled only when legal, at the contract choice too; with the switch off the ladder is as before | pass |
| 14 | the same file: "Barvni valat" beside the announcements and "Brez napovedi"; the chip changes. The bubble of a bot's raise is tested with the user's raise moved to each bot's seat: no bot level raises by chance, and no seed with a sure hand for `rule-v0` is known. Its raise is tested on the hands R1 to R3 in `src/bots/tests` | pass |
| 15 | the same file and the browser test: no open hand before trick 1 ends, then the declarer's cards at every seat until its last card is played | pass |
| 16 | the same file: the winner of every trick shown is the engine's | pass |
| 17 | the same file: lost deals at −90 and −125, a won odprti berač at +90, a won barvni valat at +125 (seed 206451), no partner, no card points, a radelc for every seat, the early end; −90 × 16 and −125 × 16 from the engine's golden records (both lost); the review names the raise | pass |
| 18 | `tests/unit/rules.test.ts`, `src/engine/tests/rules_toggles.rs`, `toggles_record.rs`: the switch is a row of SC-07; pagat.com and Majority have it on | pass |
| 19 | `tests/e2e/extra-contracts.spec.ts`, Chromium and WebKit, 360 × 800, pagat.com: odprti berač by a bot and by the user to the end; barvni valat raised by the user, with a trick where a tarok loses to the led suit | pass |

Screenshots (Chromium, 360 × 800) in `docs/design/app-037/`: `licitacija.png` (the ladder), `odprti-berac.png` (the open hand in trick 2), `odprti-berac-rezultat.png`, `barvni-valat-zvisanje.png` (the raise), `barvni-valat-stihi.png` (tarok XIX loses to the diamond queen).

**Choices made while building** (for the user to read):

- **The open hand is a row across the board** under the trick, with "odprte karte: {seat}". Open point F (a) says "at the declarer's seat". A side seat is about 90 px wide at 360 px; twelve cards do not fit there at a readable size. For the top seat the row lies under that seat.
- **The user as declarer** sees the mark "tvoje karte so odprte" beside the own hand, not a second copy of the cards.
- **pagat.com and Majority now have the switch on** in the engine too (spec 036 reading 19). A record saved under these names before today has the switch off. It is still accepted and its own toggles count. The engine version stays 0.6.0. The same holds for match results: spec 036's files named pagat and majority were played with the switch off (`S6=b` in their `rules.text`); a new match under these names has it on.
- **A device that had stored pagat.com with the switch off** now shows "Po meri".
- **Majority's warning does not list S7.** The source leaves S7 open, and spec 036 reading 19 lists such cells. But S6 and S7 are one switch (D247), and S6 is on there. A line "S7 as in the Default" would be wrong.
- **Barvni valat has its own early-end text**, because it ends when the declarer loses a trick, not when one is taken.
- **The review shows the raise as its own line** after the bids.

### Part 4: the check fine-tune (preparation, 2026-12-15, ai-log row 12j)

Prepared, not run. **The run as specified cannot teach the two contracts; it should not start as it is** (the finding below).

- **Config** `src/train/configs/contracts-check.toml`: `toggles-check.toml` key by key, except the name, the seed (37) and `switch_share` 0.5 (open point A). A test checks this (`test_c21_*`).
- **Start**: `rule_inputs.py --new-actions` on the model of spec 036's check run (`checkpoint-001000.pt` of `toggles-check-transformer-20261214-143316`, SHA-256 `4e377aa0…`) wrote `runs/contracts-check-start/checkpoint-001000-contracts.pt`. On 500 states with the switch off it equals its base at every legal slot: largest difference 0.
- **The checks of criterion 22** are in `tarok_train/rules_check.py`: `--switch-start` for the start, and more checks in `--run` when the config draws the switch. Tests: `tests/test_spec037_part4.py` (13 tests; a planted fault for each check).
- **One check added**: a run must be expected to try each new action at least 200 times. PPO learns only from the actions it samples.

**The finding.** The started model plays 5,000 switch-on deals in all four seats, sampling as in training:

| Action | Legal at | Mean probability | Highest | Tries expected in the run (128,000 switch-on deals) |
|---|---|---|---|---|
| berač (slot 8), the source | 28,955 decisions | 1.1e-6 | 8.6e-4 | – |
| odprti berač (slot 10) | 28,955 | 1.1e-7 | 8.6e-5 | under 0.1 |
| valat said (slot 81), the source | 25,659 | 7.0e-6 | 1.3e-3 | – |
| the raise (slot 89) | 1,239 | 4.0e-7 | 8.3e-6 | 0.01 |

The model plays two contracts only: ena in 75% of those deals, solo tri in 25%. Spec 033 found the same for `tarok-c2` (E3). It gave up berač, klop, tri, dve and the higher solos long ago. A tenth of a probability near zero is zero, so reading 2's start keeps the new actions silent. The run would take about 2 h 10 min and end with no deal of either contract. Criterion 10 would report no decisions, and E4 would fail.

Criterion 22's first check (at most a tenth of the source) passes, because both shares are 0. It guards against too many tries, not too few.

**Is odprti berač worth teaching?** The prize tool of spec 039 says no on average. With `rule-v0` in all seats it gains 19.0 points over the model's bid (all picks). With the playout bot playing the cards in all seats it loses 14.6 (95%: −19.2 to −10.0; the first 300 spots where both halves agree). Plain berač under the Default gains 22.7 (+19.3 to +26.0) and the network never bids it.

The same holds for the final agent's run (D267) if it starts from this family, and for every contract the model has dropped. Spec 039 (draft) proposes the fix; Batch 65 asks.
