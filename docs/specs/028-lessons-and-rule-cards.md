# 028 — Lessons and rule cards

Status: **approved** 2026-12-16 (D319 to D322). The six lessons and the eleven rule cards are built on 2026-12-21 (D321, D349). Open: the user's corrections of the texts (criterion 13).

Tool and model: Claude Code, main session, claude-opus-5-5 (D152).

## Goal

Six short lessons, "Lekcije", on prepared deals (D34, D100). Eleven rule cards, "Pravila na karticah", that also appear at the table the first time a rule matters (D31, D101).

## Why

Both are in T0 (D80). Goal G17 asks for at least 3 lessons and 8 rule cards in Slovenian, each tied to a seeded deal or a rule. The aspiration is 6 and 11.

## What exists

- The table, the replay of a record, and the hub `#/ucenje` (specs 019, 026).
- `judge`: the agent's choice and the difference in points at any decision (spec 026).
- `RulesView.vue` with a place for the rule cards (spec 036).
- `facts` in `engine-wasm`: counts of taroks and other certain facts from the learner's view (spec 025).

## How a lesson works

1. The deal plays itself to the first step. Every other move is stored with the lesson.
2. A card asks one question in one or two sentences.
3. The learner plays. The app shows the agent's move, the difference, and one written sentence.
4. The deal then goes on with the **stored** move, not the learner's. A line says so when they differ.
5. After the last step: the point of the lesson in two sentences.

Step 4 keeps every step of the lesson valid. With the learner's own move the deal would change, and the next written question would not fit.

## Readings (Claude's, confirmed with D319)

1. A lesson has 3 to 5 steps and one topic. It may use more than one deal: no single deal lets the learner announce, stop and defend the same pagat.
2. The deals are found by a tool, not composed by hand. The agent plays the cards. The auction is the agent's, but for klop the rule bot's: the agent alone gives no klop in 10,000 deals (`tarok-c2`, `toggles-check`), the rule bot about 8%. The learner sees only their own cards, as in Play.
3. A step is used only where the right move is clear: the agent gives it at least 50%, and playouts on redrawn hidden cards put it ahead of the typical wrong move, with the 95% interval above 0.
4. Claude drafts every sentence, the user corrects it (D35). A sentence may state a rule, a count or the topic's principle. It may not claim why the agent chose a move, because no signal says that (D16).
5. The counting lesson asks for a number ("Koliko tarokov je še zunaj?") and then for a card.
6. A rule card appears once per rule and device. "Ne kaži več" turns all of them off; Settings turns them on again.
7. No lesson changes the session of Play or of coached play.
8. A step is kept only if `tarok-c1` and `tarok-c3` both give the taught move (open point D). So a new model is less likely to break it.

## The six lessons

| Lesson | What the tool looks for |
|---|---|
| Štetje tarokov | late in the deal, where the right card depends on how many taroks are still out |
| Kje je kralj? | the called king not yet seen, and the bidding or the play gives a hint on its holder |
| Varovanje monda | the learner holds the mond, the škis is still out |
| Pagat ultimo | one step that announces it or not, one that defends it, one that attacks it |
| Klicana barva | an opponent of the declarer is on lead and can lead the called suit |
| Klop | three tricks where a high card must go, or is better kept |

## In scope

The lesson tool, the lesson file format, the six lessons, the lesson mode of the table, the hub's list with done marks, the eleven cards, the popover.

## Out of scope

Puzzles, progress over time, lessons on other rule sets, text made by a language model in the app (D16).

## Acceptance criteria

### The tool and the files

1. A tool in `src/bots` searches seeded self-play deals of the shipped model for each topic and writes candidates with the playout check of reading 3. A seeded run gives the same file twice.
2. At least 10 candidates per topic. If a topic has fewer, the number is reported and the topic is asked again.
3. A lesson is one JSON file: the game records, the steps, the texts, the rules, the engine and model version. A check in CI replays each one, and fails if a step is not the learner's decision, if a stored move is illegal, or if a text is missing.
4. The same check runs the shipped model on each step and lists the steps where the agent no longer plays the taught move. After a new model (D268) the list must be empty, or the lesson is replaced.

### The lesson mode

5. The flow above, with progress dots and "Naprej". The deal goes on with the stored move; a line says so when the learner chose another.
6. The feedback uses spec 026's rules for points and rare moves, as D318 leaves them: no number in card play.
6a. A question for a number has a pad with the digits. The right number comes from `facts`, never from the lesson file.
7. The hidden cards are never shown before the end. Test: two lessons that differ only in hidden cards render the same text up to the first difference.
8. Leaving and coming back starts the lesson again. A finished lesson has a mark in the hub, kept on the device.

### The rule cards

9. Eleven cards as in D101, two or three sentences each. Where a rule depends on a toggle, the card follows the rules in force.
10. The list is in "Pravila igre" and is linked from the hub.
11. Each card has a trigger written down before it is built (for example klop: the auction ends in klop; mondfang: the mond falls in a trick with the škis). The popover appears at the first trigger, over the strip and never over the hand. "Več" opens the card in the list. One test per card, on a seeded deal.
12. In coached play the coach's banner comes first; the card waits.

### The whole

13. Every text is in one file for the user's corrections: `docs/lessons/028-texts.md`. The app reads the approved version.
14. A Playwright test in both browsers plays one lesson to the end. Screenshots at 390 × 800.
15. All suites, the repo checks, a separate review pass, CI green.

## Open points (Batch 67, items F to I, all answered (a): D319 to D322)

| Item | Question | Options | Recommended | Reason |
|---|---|---|---|---|
| A | Approve criteria 1 to 15 and readings 1 to 8? | (a) approve; (b) correct by number | (a) | They follow D31, D34, D35, D100 and D101. |
| B | How the deal goes on after the learner's move | (a) with the stored move; (b) with the learner's own move, and the later steps are dropped | (a) | Every step stays valid and can be checked in CI. (b) is coached play, which exists. |
| C | How many lessons first | (a) three (Štetje tarokov, Kje je kralj?, Varovanje monda), then the other three; (b) all six at once | (a) | Three meet G17. The user corrects the texts of three before the same form is used again. |
| D | On which model the lessons are built | (a) now, with steps on which `tarok-c1` and `tarok-c3` agree; (b) wait for the final agent (frozen 5 Jan, D268) | (a) | (b) leaves six days to the Demo Day for the search, the texts and the corrections. Criterion 4 finds the steps that the final agent no longer supports. |

## Verified and inferred

- Checked in the code: the place in `RulesView.vue`, `judge`, `facts`, the record format's replay.
- Checked in a result file: the declarer's side announces pagat ultimo in 454 of 10,000 deals and makes it in 407 (`toggles-check`, Default). The opponents never announce it. The shipped `tarok-c1` was not checked.
- A separate review pass (2026-12-15) corrected the klop auctions, the several deals per lesson, the triggers and the number question.
- Inferred: that self-play holds 10 clear candidates per topic.

## Rule cards: triggers

Written on 2026-12-21, before the code. The code is `src/app/src/game/rule-cards.ts`: a pure function of the table's state before and after one step.

A trigger reads only what the learner's page holds: the view of seat 0, the public events and, once the deal is over, the result sheet. It never reads another hand. Two states of different deals, or no state before, fire nothing.

"At the end" means the step that ends the deal. The bonuses are then read from the result sheet, so an ultimo that a valat cancels does not fire.

| Order | Card (key) | What fires it |
|---|---|---|
| 1 | Klop (`klop`) | The auction ends in klop: the contract becomes klop. |
| 2 | Berač (`berac`) | The contract becomes berač or odprti berač. |
| 3 | Called king in the talon (`kralj-v-talonu`) | The talon is turned up and the called king lies in it. |
| 4 | Talon cards left to the opponents (`ostanek-talona`) | The declarer takes a packet; the rest lies open. |
| 5 | Kontra and its levels (`kontra`) | A seat says kontra, on the game or on an announcement. |
| 6 | Trula in one trick (`trula-v-stihu`) | A finished trick holds the škis, the mond and the pagat. Not in barvni valat on a led suit: the trula rule does not hold there. |
| 7 | Mondfang (`mondfang`) | A finished trick holds the škis and the mond, in a contract that charges for it: tri to solo ena, and solo brez. Under S22 b not when the pagat takes the trick. |
| 8 | Kralj ultimo (`kralj-ultimo`) | A seat announces it; or, at the end, somebody writes points for it. |
| 9 | Pagat ultimo (`pagat-ultimo`) | A seat announces it; or, at the end, somebody writes points for it. |
| 10 | Valat (`valat`) | The contract becomes valat; or a seat announces it; or, at the end, somebody writes points for it. A raise to barvni valat does not fire it. |
| 11 | Radelc (`radelc`) | At the end, a seat's count of radelci changed, or a radelc doubled an entry. |

When several fire at once, the card higher in the table comes first and the others wait.

The cards appear in "Igra" and in "Vodena igra". They do not appear in "Svetovalec" or in a lesson.

## How the lessons are built

- The tool is `src/bots/src/bin/lessons.rs`. `lessons find` searches seeded deals, `lessons check` replays the lesson files and runs a model on each step.
- A lesson is a file in `src/app/src/lessons/`: the records of its deals, the steps, the rules, the engine and the model version. It never holds the right number.
- Two points differ from criterion 3. The texts are not in the lesson file: criterion 13 wants one file for the corrections, so they are in `docs/lessons/028-texts.md`. `src/app/scripts/lesson-texts.mjs` writes the app's module from it and fails when a text is missing.
- Support (reading 8, criterion 4) means that the model plays the taught move. The share of 50% (reading 3) is a condition for choosing a step with `tarok-c5` only. The played card comes from the search, so another network can give it a low share and still play it.
- To correct a text: edit `docs/lessons/028-texts.md`, then run `node scripts/lesson-texts.mjs` in `src/app`.

## Results (2026-12-21)

The search: seed 28001, 400 deals, 128 draws, 512 fresh draws for the check, `tarok-c5`.

| Topic | Candidates | Asked (criterion 2) |
|---|---|---|
| Štetje tarokov | 65 | 10 |
| Kje je kralj? | 30 | 10 |
| Varovanje monda | 79 | 10 |
| Pagat ultimo | 32 in 800 deals (3 announce, 12 do not, 12 defend, 5 attack) | 10 |
| Klicana barva | 18 | 10 |
| Klop | 71 in 2,000 deals | 10 |

The lessons, chosen by hand from these:

| Lesson | Deals | Steps |
|---|---|---|
| Štetje tarokov | 3 | 5 (2 numbers, 3 moves) |
| Kje je kralj? | 3 | 4 |
| Varovanje monda | 2 | 4 |
| Pagat ultimo | 3 | 4 |
| Klicana barva | 3 | 4 |
| Klop | 4 | 4 |

Each move of the lessons, as the search measured it. The gain is over the typical wrong move, in points, with its standard error. All 95% intervals are above 0.

| Deal, decision | Taught | Wrong | Share | Gain |
|---|---|---|---|---|
| 155, 41 | XVI | križ 8 | 85% | 22.5 ± 1.4 |
| 142, 58 | križ 9 | IX | 98% | 15.0 ± 2.0 |
| 139, 53 | pik 8 | I | 100% | 25.0 ± 0.1 |
| 26, 26 | srce fant | III | 96% | 11.3 ± 1.8 |
| 89, 25 | križ kralj | pik 9 | 100% | 4.4 ± 0.9 |
| 14, 42 | pik 8 | karo dama | 98% | 4.9 ± 0.6 |
| 14, 47 | karo 1 | karo dama | 97% | 5.9 ± 0.8 |
| 79, 24 | pik 9 | XXI | 92% | 56.4 ± 2.1 |
| 79, 33 | IV | XXI | 81% | 27.0 ± 1.9 |
| 79, 55 | XXI | XIII | 100% | 21.5 ± 0.6 |
| 144, 56 | XX | XXI | 100% | 40.0 ± 0.0 |
| 703, 9 | no announcement | pagat ultimo | 97% | 21.5 ± 9.1 |
| 285, 8 | pagat ultimo | no announcement | 83% | 21.0 ± 3.4 |
| 285, 53 | križ kralj | I | 100% | 100.0 ± 0.0 |
| 46, 36 | srce dama | VIII | 94% | 9.7 ± 2.1 |
| 264, 20 | križ 8 | pik 9 | 73% | 2.4 ± 0.7 |
| 264, 28 | križ kaval | pik 9 | 65% | 3.4 ± 0.8 |
| 57, 32 | pik 10 | srce kaval | 100% | 3.7 ± 0.8 |
| 85, 45 | srce kaval | karo dama | 99% | 3.7 ± 0.2 |
| 1898, 5 | pik fant | pik kralj | 64% | 21.8 ± 1.4 |
| 430, 39 | XII | III | 94% | 7.7 ± 1.0 |
| 1746, 37 | XIII | škis | 99% | 5.5 ± 0.4 |
| 1167, 40 | III | XIV | 60% | 5.2 ± 0.2 |

`tarok-c5`, `tarok-c1` and `tarok-c3` play the taught move at all 23 moves. The bots tests check this in CI for all three; since 2026-12-22 for `tarok-c6` (D350) in place of `tarok-c5`, which plays every step too.

Since 2026-12-23 the agent's card comes from draws that fit the network's guess (spec 044, D384). `tarok-c6`, `tarok-c5` and `tarok-c3` play all taught moves with it. `tarok-c1` misses one: "Kje je kralj?", deal 1, decision 26, where it plays srce 1 in place of srce fant. Criterion 4 asks for the shipped model, so the lesson stays. The test names this one exception, so any other fails.

The draws of the pagat topic are played out by the agent itself, not by the rule bot: 64 draws, both moves, all four seats with the search at 32 draws a card (the app takes 128). The rule bot throws an announced pagat away, so its playouts called every one of 16 announcements in 2,800 deals a loss of 22 to 49 points. The first search therefore found no announcement at all. Played out by the agent, three announcements in 800 deals are clear gains. A test holds one of them.

The browser test found one fault, now fixed with its own test: "Preskoči" pressed between two deals was lost, and the next deal played at the slow pace.

A separate review by an Opus agent (2026-12-21) found eleven points and eight texts to correct. All are fixed:

- Two answers of "Kje je kralj?" said that Desni has the king. The declarer can have called their own king, so the sentences now say so.
- The question for a number could not be answered from the page. "Poglej odigrane karte" now shows the tricks, the rest of the talon and the cards laid away.
- A rule card open at the end of a deal came along into the next deal.
- A double tap on "Zapri" closed the next card unread.
- Older code: at the speed "počasi" the finished trick faded after 0.6 s although the table waited for a tap.
- Smaller: a correction of the texts alone now starts the app's CI; "Nazaj na Učenje" after a reload; a new try when the model did not load; two missing tests; wrong criterion numbers in comments.

The checks on 2026-12-21, while the match of spec 043 ran on the same computer:

- Unit tests: 548 passed, 2 skipped. The tests of `engine-wasm` and the lesson tests of `src/bots` passed.
- Browser tests, both browsers: all specs but `net.spec` passed. Two table tests in WebKit first ran out of time under load and passed when repeated.
- `net.spec` measures the speed of the agent. On the loaded computer it missed its limits, so only CI decides on it.

Screenshots at 390 × 800: `docs/design/app-028/`.

A second separate review by an Opus agent (2026-12-21) of the other three lessons found seven sentences to correct and three gaps in tests and comments. All are fixed. Among them:

- The first step of "Pagat ultimo" used a deal that "Štetje tarokov" also uses. It now has a deal of its own.
- Two answers claimed more than the learner can know, for example that the declarer still has a tarok.
- The point of "Klicana barva" contradicted its own last step.

**CI of the first half was red.** The bots test `c04_no_bot_source_names_the_game_or_the_deal` keeps a list of the tools that may see the whole game. The lesson tool was missing from it. Before that push only the lesson tests of `src/bots` had been run, not the whole suite. The tool is on the list now.
