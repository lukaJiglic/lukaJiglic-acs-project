# 026 — Coached play and review grades

Status: **built** 2026-12-15 (approved D306 to D308). Open: criterion 3 on the final agent, the phone check (`docs/manual-tests/026-coach.md`).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

"Vodena igra": the learner plays a normal deal and the coach stops a move that likely costs points. The learner takes it back or plays on. After every deal the review grades each of the learner's decisions in five classes and names the three worst ones.

## Why

- D34, D36 and D80: coached play and the review with grades are T0. G15 asks for both, end to end.
- D93: the coach is a banner with "Vzemi nazaj", "Vseeno igraj", "Zakaj?". It works in every phase and has three levels.
- D95: five grades by points lost against the agent's choice. The number is shown. Reading 3 leaves it out for rare moves, as D284 decided for the panel.
- D201: the measure is the Q gap. An action with π under 1% is always flagged. Open point B asks to change this for card play. It can also narrow D93 (no stop in card play) if criterion 1 finds no loss there.
- D83: the demo shows one stop of the coach.

## What exists (checked in the code, 2026-12-15)

- Spec 025: `explain` at the user's decision (π and Q of every legal action, the agent's choice), `explainRecord` for a finished deal, the panel, the record index of every review row, the worker's `warm` step. `explain` counts a hint.
- Every user action reaches `act` in `src/app/src/stores/game.ts`. `TableView.vue` has three callers of it. Cards do not go through the view's own `act`. The view clears the lifted card and the discard tray before it calls the store.
- `ActionBar.vue` sends a whole discard set in one act. A bid, a king, a packet, an announcement and a kontra are one act each.
- `resume` in the store waits for the model only when the bots play at level "Mreža".
- The home screen's tile "Učenje" leads nowhere (D176 C).
- Spec 024's record of `tarok-c1`: 316,079 decisions with every Q and π, and 1,000 decisions with playouts.

## What the numbers say (measured 2026-12-15 on spec 024's record)

The gap is Q(agent's choice) − Q(learner's action). The agent's choice is its most likely action, as in the panel. Points are relative. The playouts cover 1,877 pairs of choice and other action, in 921 decisions. The sample is spread evenly over the phases, so most pairs come from before the first card.

**Loss in the playouts for an action with π under 1%:**

| Phase | Loss (95% interval) | Pairs |
|---|---|---|
| Bidding | +331 (+289 to +378) | 236 |
| Contract choice | +201 (+161 to +246) | 265 |
| Announcements and kontra | +218 (+170 to +267) | 170 |
| Talon packet | +36 (+28 to +45) | 115 |
| King call | +26 (+19 to +33) | 173 |
| Discard | +17 (+13 to +21) | 186 |
| **Card play** | **+1 (−6 to +8)** | **54** |

**Loss for an action with π of 1% or more, by gap:**

| Gap | Loss (95% interval) | Pairs |
|---|---|---|
| under 0 | +3.6 (−0.4 to +6.9) | 164 |
| 0 to 3 | −1.7 (−4.7 to +1.4) | 121 |
| 3 to 6 | +4.4 (−0.3 to +8.8) | 104 |
| 6 to 9 | +5.5 (−2.9 to +13.4) | 67 |
| 9 to 13 | +17.5 (+8.6 to +27.9) | 89 |
| 13 to 22 | +7.5 (+2.4 to +12.1) | 107 |
| 22 and more | +11.4 (−4.0 to +25.8) | 26 |

What follows:

- **Before the first card the 1% flag works.** Such moves are expensive in every phase.
- **A gap of 9 or more marks a real loss on average.** Its size is not reliable: a gap of 19 goes with a loss of about 8. A larger gap does not mean a larger loss.
- **A gap of 6 to 9 is not separated from 0.**
- **In card play nothing is shown yet, for either rule.** The sample holds no card-play pair with π of 1% or more and a gap of 9 or more. It holds 9 pairs with π under 1% and such a gap.

**Stops per deal**, with the rule bot `rule-v0` as the stand-in learner. In brackets: the stops in card play.

| Rule | T = 13 | T = 9 | T = 6 |
|---|---|---|---|
| D201 as written: gap ≥ T, or π under 1% | 1.97 (1.52) | 2.07 (1.54) | 2.31 (1.70) |
| Gap ≥ T, or π under 1% outside card play | 0.57 (0.11) | 0.79 (0.27) | 1.24 (0.62) |
| Gap ≥ T alone | 0.35 (0.11) | 0.62 (0.27) | 1.14 (0.62) |

Spec 024's proposal (0.5, 0.9 and 1.8 stops) used the best action by Q and no 1% flag.

Limits: one model, `tarok-c1`. The stand-in learner is a rule bot, not a person. The rates come from positions the network reached. They count single discards, not whole sets. The script is a throwaway; criterion 1 builds the real one.

## Readings (Claude's, to be confirmed)

1. **One measure.** Coach, grades and the number on the screen use the same gap, against the agent's choice. Then the number always belongs to the move the banner names.
2. **A negative gap counts as 0.** No loss is shown.
3. **No number for a move with π under 1%, in any phase.** Q is not reliable there (spec 024; spec 025 says "ocena ni zanesljiva"). The banner and the review say "redka poteza". Before the first card a rare move is at least "napaka" (open point D). In card play it has no grade word, unless criterion 2 lets the coach stop there; then it is "napaka" too.
4. **The number is an estimate.** The text says "približno {n} točk".
5. **A discard is judged as one set.** If the set equals the agent's set, it is the same move. Otherwise the app goes through the learner's cards one at a time, the most likely first, and adds up the gaps. The set is rare if one of its cards is. It gets one grade.
6. **The order of announcements does not matter.** If the agent itself would also make this announcement later in the same turn, the coach does not stop and the grade is "najboljša".
7. **A forced move has no grade** and never stops. The same holds for an action the network was never trained on (slots 10 and 89, `choosable: false`).
8. **The coach is the shipped model at T = 0**, whatever the bots' level (D81). If the model did not load, "Vodena igra" says so and does not start. If it fails on a resumed session, the deal goes on without the coach and says so.
9. **Under rules the network was not trained on** the coach works and the note of D98 stays on the screen.
10. **Every finished deal gets grades**, also in Play (SC-06).
11. **A coached deal has its own mark**, "vodena igra". The banner's "Zakaj?" does not count as a hint. "Namig" counts as before.
12. **Information rule (D94).** The banner and its "Zakaj?" read the learner's seat only.

## Departures from the screen spec

- SC-03: "Zakaj?" opens spec 025's panel, layers 1 and 2. The contrast layer is spec 027.
- SC-03: the banner shows no number for rare moves (reading 3).
- SC-06: no scrubber, no "Odkrij karte" switch (open point E).
- SC-02: "Pregledi" lists the deals of the stored sessions with contract, result and mistakes. A deal record has no date, so the list shows the session and the deal's number.

## In scope

- The measurement of criterion 1.
- `judge` for an intended action, `judgeRecord` for a finished deal.
- The coach rule and the grade rule, in one file.
- The hub "Učenje" with "Vodena igra" and "Pregledi". Lessons and rule cards are spec 028.
- The banner in every phase. Strictness in Settings and on the setup sheet.
- Grades in the deal review, the total, "Ključni trenutki".
- A manual test script for G15.

## Out of scope

- Layer 3 and the counterfactual (027), lessons (028), the adviser (029), what-if replays (T1).
- Any training.

## Acceptance criteria

### The measurement

1. A tested script repeats the three tables from a decision record. Its intervals resample whole decisions. It adds playouts on `tarok-c1` in card play: 400 decisions with a move under 1% π and a gap under 9; 400 with one under 1% and a gap of 9 or more; 400 with a move of 1% or more and a gap of 6 to 9; 400 with such a move and a gap of 9 or more. 32 playouts per action. The time is measured on 20 decisions first and reported. The record names engine 0.4.0; the script replays it on the installed engine and stops if one policy differs from the record.
2. The results decide the card-play rule, by a rule fixed now. Each of the four groups stands alone. The coach stops moves of a group in card play only if the group's mean loss is above 3 points and its interval is above 0. The grades show points in card play only for groups that pass. If none passes, the coach does not stop in card play (this changes D93), and the user is asked again before the app part is built.
3. The script runs again on the final agent (D268) before it ships. The user gets both tables.

### The engine

4. `Session.judge(slots)` takes the intended action, or a whole discard set. It returns per step: the slot, π, Q, `choosable`, the agent's choice and its Q. For a discard it also returns the agent's own set. For an announcement it returns whether the agent makes the same one later in the turn. The answer holds what spec 025's panel needs, so "Zakaj?" opens it without a call to `explain`. The game, the snapshot and the hint count do not change. An illegal set is refused.
5. For one slot the numbers equal `explain`'s at the same decision, bit for bit. For a discard set, a test compares each step with `explain` on a copy that made the earlier discards.
6. `judgeRecord(record, seat)` returns the same for every decision of that seat in a finished deal. A test: on three deals it equals `judge` live. It takes at most 2 s times 4 for a whole deal.
7. Two deals that differ only in hidden cards give the same answer.

### The rules

8. `src/app/src/explain/judge.ts` holds the coach rule, the thresholds, the grade borders and the 1% limit, as the user decided them. No component holds a number. A gap equal to the threshold stops.
9. Unit tests on both sides of every border, for: the same action; a negative gap; π just under and over 1%, in card play and outside it; a forced move; an action that is not choosable; a discard set in another order; a set with one other card; two announcements in the other order.

### Coached play

10. "Učenje" opens the hub. "Vodena igra" shows one sentence, the strictness and "Začni". The setup sheet is Play's, with the strictness added.
11. In a coached session the store's `act` judges every user action first. Below the threshold it is made at once. The agent's own move gives a small tick on the strip. At or above the threshold the action is held and the banner replaces the strip.
12. The banner: "Agent bi igral: {a}. Tvoja poteza: {b}, približno −{n} točk." For a rare move: "Agent bi igral: {a}. Poteze {b} skoraj nikoli ne izbere." Its buttons: "Vzemi nazaj" (primary), "Vseeno igraj", "Zakaj?".
13. "Vzemi nazaj" leaves the decision open, with the lifted card or the discard tray as before. The learner may pick any action and is judged again. "Vseeno igraj" makes the held action without a second question.
14. "Zakaj?" opens spec 025's panel at this decision. A word marks the learner's move, next to the agent's. A test checks that the hint count stays the same and the deal is not "s pomočjo".
15. It works in all seven phases (card play as criterion 2 decides), with one test per phase on a seeded deal. Klop, a solo contract and berač are among them.
16. A reload while the banner is open comes back to the open decision. Nothing was made. That stop stays counted.
17. The answer takes at most 500 ms at p95, times 4, over a seeded deal.
18. The snapshot stores whether the session is coached, its strictness, the stops and the moves taken back. Older snapshots still load. The session table and the result sheet show "vodena igra" with both numbers.
19. "Vodena igra" works with bots at level "Pravila" too. A resumed coached session waits for the model (reading 8).

### The review

20. Each of the user's decisions with a choice gets a grade: a word, a dot that is not told by colour alone, and the points. A rare move shows "redka poteza" instead of points (reading 3).
21. The head of the review shows the number of mistakes and blunders, the total of the points shown, and the number of rare moves next to it.
22. "Ključni trenutki" lists up to three decisions. Rare moves before the first card come first, in the order they were made. Then the largest losses. A tap opens the section and the panel at that decision.
23. "Pregledi" in the hub lists the finished deals of the stored sessions, newest first. A tap opens the review.
24. The grades are computed from the record and not stored. (Amended on 2026-12-28 by spec 051, reading 5: they are stored by deal with the model's SHA-256, and a new model computes them again.)

### The whole

25. A Playwright test in both browsers: start a coached deal, a planned bad move, the banner, "Zakaj?", "Vzemi nazaj", another move, the end of the deal, a grade in the review.
26. `docs/manual-tests/026-coach.md` is a script for G15: one coached deal and one review, by hand on the phone.
27. All suites, `check:style`, the repo checks and a separate review pass. CI green. Screenshots at 390 × 800 go to the user.

## Open points (Batch 66)

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve criteria 1 to 27 and readings 1 to 12? | (a) approve; (b) correct by number | (a) | They follow D34, D93 and D95, with the number left out for rare moves (reading 3). Item B changes D201 and may narrow D93. |
| B | The coach and the grades in card play | (a) measure first (criterion 1), then the rule of criterion 2 decides; before the first card D201 stays; (b) keep D201 everywhere, no new measurement; (c) no coach in card play | (a) | The 54 pairs show no loss in card play, but they are too few to rule one out. With (b) a fair player is stopped there about 1.5 times a deal, without evidence. (c) gives up most of the game before it is measured. |
| C | The thresholds in points: blago, srednje, strogo | (a) 13, 9, 6; (b) 22, 13, 9; (c) correct | (a) | Spec 024's proposal. Gaps from 9 up cost points on average. 6 to 9 is not proven, so only "strogo" stops there. Default: srednje. |
| D | The grade borders in points | (a) 3, 6, 11, 22 (spec 024), and a rare move before the first card is at least "napaka"; (b) correct | (a) | On the rule bot's decisions the points alone give 82% best, 9% good, 6% inaccuracy, 3% mistake, 1% blunder. "Best" includes moves under 3 points off. |
| E | Where the grades are shown | (a) in the existing review sections, with a head line and "Ključni trenutki"; (b) the scrubber screen of SC-06 | (a) | The sections exist and open the panel already. The scrubber is a new screen and can follow if time is left. |
| F | The labels: najboljša, dobra, netočnost, napaka, groba napaka | (a) as drafted; (b) correct | (a) | D95 leaves the words to the user. |
| G | Spec 039's GPU trial and this spec at the same time? | (a) yes; (b) one after the other | (a) | They share no files. Criterion 1 runs on the CPU, so it slows the trial a little. |

## Verified and inferred

- Checked in the code: spec 025's functions, the callers of `act`, `resume`, the home tile, the fields of spec 024's record.
- Measured today: the three tables. The review pass recomputed them with its own code and got the same values.
- Not known: why rare cards cost nothing in card play. The review pass tested "they are equal cards" and found that it is not the reason.
- Inferred: that a person is stopped about as often as the rule bot.

## Commits

- `feat(train): coach rates from a decision record` (criteria 1 to 3).
- `feat(app): judge an intended action and a whole deal` (4 to 9).
- `feat(app): coached play` (10 to 19).
- `feat(app): grades in the deal review` (20 to 24).
- `docs(spec): spec 026 done` (25 to 27).

## Results

### Criteria 1 to 3: the measurement in card play (2026-12-15)

`tarok_train/coach_rates.py` repeats the three tables above from the record and adds the playouts in card play: `tarok-c1`, 400 decisions per group, 32 playouts per action. File: `models/tarok-c1/coach.json`.

| Group in card play | Mean loss in points (95%) | Mean gap by Q | Passes |
|---|---|---|---|
| π 1% or more, gap 9 or more | 4.3 (1.5 to 7.4) | 11.4 | yes |
| π 1% or more, gap 6 to 9 | 3.1 (1.1 to 5.6) | 7.1 | yes |
| π under 1%, gap 9 or more | 32.5 (26.2 to 39.4) | 16.0 | yes |
| π under 1%, gap under 9 | 4.1 (2.3 to 5.8) | 2.1 | yes |

All four groups pass the rule of criterion 2. So the coach stops in card play as D201 says, and the grades show points there from a gap of 6 up.

- **Three groups pass narrowly.** Their mean is 3.1 to 4.3 points, the limit was 3.
- **In card play the number on the screen is too high for common moves.** A move with a gap of 9 or more costs 4.3 points on average, not 11.4. The word "približno" does not say this. An open question for the user.
- **The 54 pairs of the first sample misled.** They gave 1.1 points for rare cards. The larger sample gives 4.1 and 32.5.
- **Time:** the first 20 decisions took 194 s, start-up included; all 1,600 took 367 s.
- Criterion 3 stays open: the script runs again on the final agent (D268). The group "gap 6 to 9" passes with 3.1 against a limit of 3, so it is then run with a second seed too.

### Criteria 4 to 24: the app (2026-12-15)

- **The engine:** `judge.rs` with `Session.judge` and `judgeRecord`; the session stores coached or not, the strictness, the stops and the moves taken back (format unchanged for older snapshots).
- **The rules:** `src/app/src/explain/judge.ts` holds every number.
- **The screens:** the hub `#/ucenje`, the coached setup and table `#/vodena-igra`, the list `#/pregledi`, the banner, the marks in the review, the head "Tvoje poteze" with "Ključni trenutki".
- **Screenshots:** `docs/design/app-026/`, 390 × 800.

Decided while building, each open to correction:

1. In a discard every negative gap counts as 0 before the sum.
2. "Najboljša" (gap under 3) shows no points. In card play a gap under 6 shows none either; it was not measured.
3. In card play a rare move is at least "napaka" too (reading 3, as criterion 2 decided).
4. A stop and a move taken back count once per decision.
5. The banner uses the panel's verb: "Agent bi licitiral: ena." in the bidding, "Agent bi igral: …" in card play.
6. A new strictness applies from the next coached session on.
7. A coached session continues only under "Vodena igra", a plain one only under "Igra".
8. The signs of the grades are ✓, +, ?!, ?, ??.
9. Leaving the table while the coach thinks drops the move. The decision stays open.
10. The mark at the top of the table says "Vodena", because "Vodena igra" pushed out the contract.

11. Esc on the banner takes the move back.
12. A coached session is continued with "Nadaljuj" on Home. The hub opens the setup sheet, as "Igra" does.

The separate review found six faults, all fixed: graded "naprej" decisions without a line in the review; no note of D98 in a coached session with rule bots; no word about a failed model before the first move; a discard tray that could be changed under the banner; a wrong text in Settings; and a discard wrongly called forced under S14 b.

The browser test found one fault that the unit tests had missed: "Vseeno igraj" did nothing, because the held move could not be sent to the worker. Fixed. The unit tests' worker now refuses the same messages as the browser's.
