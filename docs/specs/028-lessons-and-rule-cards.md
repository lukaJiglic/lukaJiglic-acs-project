# 028 — Lessons and rule cards

Status: **approved** 2026-12-16 (D319 to D322). Not started; it follows spec 029 (D317).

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
