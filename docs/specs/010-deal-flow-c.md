# 010 — Deal flow C: klop, berač, solo brez, valat, radelci

Status: **approved** (2026-11-29, D167): criteria 1 to 45 and 25a, with the answers D160 to D166. Criteria 46 to 61 are a **draft** waiting for the user's approval: odprti berač and barvni valat (D165), and the training check (D166).

Build-plan row 010. Tool and model: Claude Code, `claude-opus-5-5` (D152).

## Goal

The last rule slice of the Default preset (D108): klop, berač, solo brez and valat as a contract, and radelci. After it the engine plays every contract the first full run trains on (D107). Odprti berač and barvni valat are built too, behind a switch that stays off in the Default preset and in training (D44, D165).

Rules source: pagat.com, Slovenian Tarok (`https://www.pagat.com/tarot/sltarok.html`), read again on 2026-11-29 for klop, the high contracts and radelci. `docs/planning/research/01` sections B3 and C. The Default preset in `docs/planning/rule-switches.md` section 7: S4 a, S17 a, S24 a, S25 a, S28 b, S31 a, S32 a, S33 a, S40 a. No code from other tarok engines (D9).

## In scope

- The auction and the contract choice with the whole ladder: klop, tri, dve, ena, solo tri, solo dve, solo ena, berač, solo brez, valat. With the switch off, odprti berač and barvni valat are never legal.
- Klop: the six talon cards given to the first six tricks, the duty to beat, the pagat rule, the klop score.
- Berač, solo brez, valat as a contract: no king call, no talon pick, the declarer leads, kontra on the game (D162), their scores.
- Odprti berač and barvni valat behind a switch, off by default (D165; criteria 46 to 60).
- Radelci: given, used for doubling, cancelled. Carried across the deals of a run in the environment (D117 C).
- `score()`: klop entries in part 8, the cancelled radelc in part 9 (D121), the doubling.
- The observation: block A8, the klop talon tokens (213–266), B3 and B4 in klop, G3 radelci, the mask. The critic input does not change in size.
- The environment reports the contract of each finished deal, so spec 012 can log the contract shares.
- The game record holds the radelci at the start of the deal. `engine_version` becomes `0.4.0`.
- The binding module is rebuilt; the Python tests pass; the CI smoke of spec 008 runs with flow C.
- `docs/encoding.md` gets the readings of this spec. The version stays 1: no slot moves.

## Out of scope

Barvni valat as a bid of its own (S7 b) and with a partner (S9 b). Non-default values of S1 to S40. Kontra in klop (S19 a). Unused radelci at the end of an app session (D88): that is app code. The bots (spec 011). The full run (spec 012).

## Order of work

No GPU run is going on, so the work is on `main` in this session, one commit per stage (D77). Stages:

- (a) Bidding and the contract choice with the whole ladder. Rust only.
- (b) The play rules of klop and berač; the klop talon. Rust only.
- (c) The scores of the four contracts and the radelci. Rust only.
- (d) Observation, record, environment, binding rebuild, Python tests.
- (e) The training check (D166, criterion 61).

Criteria 46 to 60 are built once the user approves them. Until then the stages build criteria 1 to 45 and 25a only.

## Source check

Read on the page on 2026-11-29 (quotes in the progress entry of that day):

- Klop: a player who takes more than 35 card points scores −70; a player who takes no tricks wins. "If any player wins or loses, then only the winners and losers score." Otherwise each writes minus their points, rounded to the nearest 5.
- Klop talon: in each of the first six tricks a card is turned up from the top of the talon and added to the trick as a gift to its winner. The page does not say whether it is turned before or after the trick is played (open point A; answered: after, D160).
- Klop and tri are for forehand only, when the other three pass. Forehand may then name any contract.
- The declarer names the last bid or any higher contract.
- Klop, berač, odprti berač: a player must beat the highest card on the table if able; the pagat may be played only when it is the only legal card.
- Berač: alone, take no tricks, no bonuses. Solo brez: alone, no talon cards, at least 36 points, no bonuses; the talon, unseen, goes to the opponents. Valat brez: alone, no talon, all tricks, 500, no bonuses.
- From berač upward the declarer leads the first trick.
- Mondfang applies in the six normal contracts and in solo brez, not in the other contracts. In solo brez a mond in the talon costs nothing.
- Kontra is described for the normal game only. The page says nothing about kontra in berač, solo brez or valat brez (open point C; answered: kontra on the game, D162).
- Radelci: all four players get one when a klop is played, when a contract of berač or higher is played, and when any kind of valat is won or lost. A declarer with a radelc has the hand doubled, the partner's score too. The mondfang is not doubled. A win cancels one of the declarer's radelci; a loss cancels none. Each unused radelc costs 100 at the end (Default: −70, D44).
- Klop and radelci: "Any player with an uncancelled radl who wins a klop scores double (140) and cancels a radl." This contradicts the old baseline of `rule-switches.md`: klop never doubled (TZS10, TN, LUS). Open point B; answered: doubled, D161.

Not on the page: whether berač and valat brez stop early (D, answered by D163). Kontra in the high contracts (C, D162). The partner's own radelc. How often two radelci double. When the klop talon card is turned (A, D160).

## Acceptance criteria

The user approves these before tests are written (D73). Seats: A is forehand, then B, C, D in order of play; D is the dealer. Each numbered scenario is one named test.

**Auction and contract choice**
1. The ladder is klop, tri, dve, ena, solo tri, solo dve, solo ena, berač, solo brez, valat. With the switch of D165 off, odprti berač (slot 10) and barvni valat (slot 11) are never legal.
2. A seat other than forehand may open with dve or any higher contract on the ladder, berač, solo brez and valat included. The rules of priority of spec 005 hold for every contract.
3. When B, C and D pass, forehand may name klop, tri or any higher contract. Klop and tri are never legal in any other position.
4. Klop has no contract choice. Every other auction ends with the contract choice: the winning bid or any higher contract up to valat (S3 a).
5. A test walks every auction and checks that the longest has no more calls than the limit in `bidding.rs`.

**Klop: play**
6. No king call, no talon pick, no discard, no round of announcements. Forehand leads.
7. The duty to beat. Start from the cards legal under spec 002: follow suit, else tarok, else any. If one of them beats the highest card in the trick, the seat must play one that does. A card beats it when it would win the trick if played now.
8. The pagat rule: the pagat is legal only when it is the only card legal under spec 002. It is removed first; the duty to beat applies to the rest (reading 1). Test: škis and mond in the trick, seat holds the pagat and the tarok 7: only the 7 is legal.
9. Trula in one trick: S40 a holds in klop as in the normal contracts.
10. The klop talon: tricks 1 to 6 each get one talon card, in talon order. It is turned after the fourth card of its trick and is public from then on (D160). It goes to the winner of the trick. It is not a card of the trick: it does not count for the duty to beat or for who wins.

**Klop: score.** Each seat's points are the count of its pile, talon cards included, as in `points.rs`.
11. A seat with 35 points or more writes −70 (S28 b). A seat that won no trick writes +70.
12. If any seat writes −70 or +70, only those seats score; the others write 0. Both kinds can stand in one deal (reading 2).
13. Otherwise each seat writes minus its points rounded to the nearest 5 (S25 a).
14. Klop entries are in part 8. Parts 0 to 7 are zero. No mondfang. No kontra.
15. Four whole klop deals written out by hand: one full seat; one empty seat; one full and one empty; nobody full or empty.

**Berač**
16. Declarer alone. No king call, no talon pick, no discard. A round with kontra on the game only (criterion 25a; D162). The talon is never shown. The declarer leads.
17. Duty to beat and pagat rule as in criteria 7 and 8.
18. The declarer wins with no trick taken: +70. Otherwise −70. Part 0. No difference, no bonus, no mondfang.
19. The deal ends when the declarer takes a trick (D163).

**Solo brez**
20. Declarer alone. No king call, no talon pick, no discard. A round with kontra on the game only (criterion 25a). The talon is never shown. It counts for the opponents at scoring only; E3 does not count it. The declarer leads. Normal play rules of spec 002.
21. Win with 36 points or more (S24 a): +80 flat (S31 a), else −80. Part 0. No difference. No bonus, silent valat included (S17 a; reading 3).
22. Mondfang applies to a mond captured in play. A mond in the talon costs nothing.

**Valat as a contract**
23. Declarer alone. No king call, no talon pick, no discard. A round with kontra on the game only (criterion 25a). The talon is never shown. The declarer leads. Normal play rules.
24. All twelve tricks: +500. Otherwise −500. In part 0 (reading 4). No mondfang. No other part.
25. The deal ends when the declarer loses a trick (D163).

**Kontra in the high contracts (D162)**
25a. In berač, solo brez and valat as a contract the round of spec 009 has one target: the game (slot 82). The declarer has the first turn, then the seats in order of play. Kontra and sub by an opponent, re and mort by the declarer (S18 a). No announcement is legal. The multiplier 2, 4, 8, 16 applies to part 0. Example: berač won under kontra writes +140; lost under re writes −280.

**Radelci**
26. Every seat gets one radelc after a klop, a berač, a solo brez or a valat contract (S32 a). The same after a normal contract with an announced valat, won or lost, or a silent valat taken (D164). They are added after the deal is scored.
27. A declarer with at least one radelc has the hand doubled once, however many radelci it holds (reading 5). The partner's entry is doubled with it. The partner's own radelci play no part.
28. The doubling covers parts 0 to 6 with kontra applied. Not the mondfang (part 7).
29. A declarer who wins loses one radelc. A loss cancels none (S33 a). In training the cancelled radelc adds +70 to the declarer's entry, in part 9 (D117 B).
30. Klop and radelci (D161). A seat with a radelc that writes +70 in klop writes +140 and loses one radelc. In training that adds +70 in part 9. The −70 and the minus-points entries are not doubled and cancel nothing.
31. Radelci are public. G3 shows each seat's count / 3, capped at 1, from the observer's view.
32. The environment carries the counts across the 24 deals of a run and resets them with the run (D117 C). A test plays a run with a fixed seed and checks the counts after each deal against a count kept by hand.
33. Examples. Tri won with a difference of 25 and a radelc writes 2 × 35 = 70 and cancels one. Tri lost with a difference of −25 and a radelc writes −70 and cancels none. A mondfang next to a radelc is −20.

**Observation, record, environment**
34. Klop: B3 is zero, B4 is "no teams", A8 holds the talon cards given so far, each turned card writes one KLOP_TALON token.
35. Berač, solo brez, valat contract: B4 shows declarer or opponent. B6 is zero; the partner target is "none".
36. No legal deal has more than 128 tokens. Test: 10,000 random deals and a built klop deal with the longest auction.
37. Hidden cards stay hidden: the talon of berač, solo brez and valat is never in an actor's observation. Test as in spec 006.
38. The record holds the radelci at the start. A record replays to the same entries and parts. `engine_version` is `0.4.0`. Replay of a 0.3.0 record follows D135.
39. The environment returns the contract of each finished deal.

**Whole deals (property tests, 10,000 random deals)**
40. Every deal reaches "over". The legal set is never empty before that. Every contract of the ladder occurs.
41. A second scorer in the tests, written from criteria 11 to 33 and 25a, agrees with `score()` on every part of every seat.
42. The four rewards of a deal sum to zero and the ten parts of a seat add up to its reward, as in `docs/encoding.md` section 4.
43. Wrong rules: at least 15 planted errors, one per rule of this spec, each caught by a test (as in spec 009 criterion 49).

**Earlier tests and the trainer**
44. The tests of specs 002 to 009 and 013 pass. A test that has to change is listed in the Results with the reason.
45. The binding is rebuilt; `pytest` passes; CI passes on all three workflows.

## Readings chosen by Claude

1. Pagat rule before the duty to beat (criterion 8). The other order would force the pagat onto škis and mond: that is S39, a 3-player rule, off.
2. A full seat and an empty seat in the same klop both score (criterion 12). The page says "only the winners and losers score".
3. Solo brez has no silent valat (criterion 21). The page says "no bonuses".
4. The 500 of a valat contract is in part 0, the game. Part 6 stays for the valat bonus of normal contracts.
5. Two radelci double once, not four times (criterion 27). The page speaks of "a radelc"; no source doubles twice.

## Checks

`cargo test`, `cargo clippy -D warnings`, `cargo fmt --check`, `pytest`, `python tools/check_encoding.py`, `python tools/check_skeleton.py`, `python tools/check_trailers.py`. A separate review pass over each stage's diff.

## Files expected to change

`src/engine/src/`: `bidding.rs`, `contract.rs`, `announce.rs`, `action.rs`, `game.rs`, `trick.rs`, `play.rs`, `score.rs`, `talon.rs`, `record.rs`, `vecenv.rs`, `encode/*`, `lib.rs`. A config in `src/train/configs/` for each run of criterion 61 (D79). New tests in `src/engine/tests/`. `src/train/tarok_env/` (the contract output), `src/train/tests/`. `docs/encoding.md`, `docs/architecture.md`, `src/engine/README.md`.

## Commits

One per stage, type `feat(engine)` for (a) to (c), `feat(env)` for (d), `train` for (e), and `docs(specs)` for the Results.

## Answers to Batch 23 (D160 to D167)

A b: the klop talon card is turned after the fourth card (D160). B b: a won klop is doubled by a radelc and cancels it (D161). C: kontra on the game in every contract with a declarer (D162). D a: early end (D163). E a: any valat gives radelci (D164). F b: odprti berač and barvni valat now, pinned off (D165). G a: the training check (D166). Criteria 1 to 45 approved (D167).

## Draft: odprti berač, barvni valat (D165) and the training check (D166), criteria 46 to 61

Not yet approved. Source: pagat.com, read on 2026-11-29. A switch in the engine's rules turns both on. It is off in the Default preset, in the environment and in every test that does not name it.

**The switch**
46. One switch for both, off by default. With it off, every criterion of 1 to 45 holds and slots 10, 11 and 89 are never legal. The G2 rule slots stay zero (reading 6).

**Odprti berač (90)**
47. On the ladder between solo brez and barvni valat (`contract.rs` order). Bid and chosen like berač.
48. Played like berač: alone, no talon, declarer leads, duty to beat, pagat rule, kontra on the game (D162), early end (D163).
49. After the first trick the declarer's hand is shown to all seats for the rest of the deal. It writes one token (reserved id 267, reading 7). F3 gets a bit for every card the declarer still holds.
50. Score: +90 with no trick taken, otherwise −90. Part 0. Radelci as berač.

**Barvni valat (125), reached by a raise (S7 a)**
51. Only from solo tri, solo dve or solo ena. After the last discard and before the round, the declarer may take slot 89 or pass on it (reading 8). Never by a bid; slot 11 stays never legal (S7 b out of scope).
52. After the raise the contract is barvni valat; D3 is set; token 158 is written.
53. The declarer leads the first trick.
54. Trick rule: the highest card of the led suit wins. A seat must follow suit. A seat void in the led suit must play a tarok if it has one. That tarok does not win. When a tarok is led, seats follow with taroks and the highest tarok wins.
55. Trula: when a suit is led and the other three cards are škis, mond and pagat, the led card wins. When a tarok is led, S40 a holds.
56. The round of announcements has kontra on the game only (D162).
57. The deal ends when the declarer loses a trick (D163).
58. Score: +125 when the declarer takes all twelve tricks, otherwise −125. Part 0. No difference, no bonus, no mondfang. The talon packets not taken go to the opponents.
59. Radelci: every seat gets one (S32 a).
60. Tests: a whole deal of each contract written out by hand; the planted-error test of criterion 43 gets one wrong rule per criterion 47 to 58.

Readings for this draft:
6. One switch for both contracts, not one each. Both are pinned off until T1 (D44) and are switched on together in the rule vector later.

**The training check (D166)**
61. After stage (d), 200 updates of each network on flow C, with `collection = "aligned"` (D159), one config each in `src/train/configs/` and a run log in `docs/progress.md` (D79). Reported: the share of each contract, the klop rate and the radelci per deal. It passes when both runs end without error and every contract of the ladder is played at least once. It is a check, not a measurement: no comparison with flow B.
7. The shown hand gets the first reserved token id, 267 (`HAND_SHOWN`). The version stays 1 (section 9 of `docs/encoding.md`).
8. The raise comes before the round, as the page orders it: talon exchange, then announcements.

## Open points for the user (Batch 23, answered: D160 to D166)

- **A. When the klop talon card is turned.** (a) Before the first card of its trick: all seats see the gift while they play. (b) After the fourth card. Recommended: (a). It gives the seats something to play for; ask whether your table does it.
- **B. Klop and radelci.** (a) Not doubled, nothing cancelled (baseline: TZS10, TN, LUS). (b) A seat with a radelc that writes +70 writes +140 and loses one radelc; −70 is not doubled (PAG, read today). Recommended: (a). Three sources against one, and it was the baseline.
- **C. Kontra in berač, solo brez and valat contract.** (a) None: no round of announcements in these contracts. (b) A round with kontra on the game only, four levels. Recommended: (a). The source shows kontra for normal games only; (b) can come later as a toggle.
- **D. Early end.** (a) Berač ends when the declarer takes a trick; valat contract ends when the declarer loses one. (b) All twelve tricks are played. Recommended: (a). The score is fixed at that moment, and shorter deals train faster.
- **E. A valat inside a normal contract gives radelci.** (a) Yes, when it is announced, won or lost, and when a silent valat is taken. (b) No, only the contracts of S32 a. Recommended: (a). The page says "any kind of valat is won or lost".
- **F. Odprti berač and barvni valat.** (a) Later, with tier T1. (b) Now, in the engine, pinned off. Recommended: (a). Nothing trains on them, and D44's "the engine implements it" has no date.
- **G. A training check on flow C.** (a) 200 updates per network on flow C, with the share of each contract, the klop rate and the radelci per deal. (b) None; spec 012 is the first run. Recommended: (a). It finds a problem with the new contracts before the long run, at about half an hour of GPU time.
