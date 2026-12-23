# Encoding contract

Status: **approved by the user on 2026-11-10 (D117).** Encoding version: **1**, and **2** since spec 034 (section 9a). Changes follow section 9.

This document fixes what the network sees and what it can do. The Rust engine produces these arrays; the Python learner consumes them. Both tracks build against this file (D109). It covers **every phase and every Default-preset contract from the start** (D107). Slots for things not built yet are reserved and masked, so a checkpoint stays loadable when they arrive.

Decisions behind it: D15, D18, D19, D21, D30, D47, D107, D110. Sources for the starting point: `docs/planning/research/06` section (g) and `research/05` sections C2–C4. Everything beyond those is Claude's proposal for the user to correct. Items marked * are pinned off in the first release (D44).

The sequence layout is L2 (D116): play and bid tokens attend causally to each other; each decision's state token attends to the tokens before it and to itself. The arrays below do not depend on the layout.

## 1. Cards and seats

- **Card index 0–53** (frozen by spec 002): taroks I–XXI are 0–20, škis is 21. Then srce 22–29, karo 30–37, pik 38–45, križ 46–53, each low to high (srce and karo: 4, 3, 2, 1, fant, kaval, dama, kralj; pik and križ: 7, 8, 9, 10, fant, kaval, dama, kralj).
- **Seats are relative to the acting seat:** 0 = self, 1 = next to play, 2 = across, 3 = previous. Every "per seat" block and every token's seat field uses this order. The same deal seen from two seats differs only by this rotation.
- Card sets are 54 bits in card-index order.

## 2. One decision

At every decision the engine gives, for the acting seat:

| Array | Shape | Type | Content |
|-------|-------|------|---------|
| `tokens` | up to 128 × 5 | small integers | the public events so far (section 3) |
| `state` | 1382 | numbers in 0–1 | the state-token features (section 4) |
| `mask` | 160 | bits | which actions are legal now (section 5) |
| `critic` | 1382 + 274 | numbers in 0–1 | training only: the state plus the hidden information (section 6) |
| `targets` | section 7 | | training only: labels for the auxiliary heads |

At the end of the deal it gives one reward per seat and the same reward split into ten score parts, 4 seats × 10 numbers (section 8).

The MLP control (D18) reads `state` only. The transformer reads `tokens` and `state`.

## 3. Tokens

One token per public event, in the order it happened. Private events (the declarer's hidden discards, anyone's hand) are never tokens; they live in `state`.

Each token has five fields. The network adds up one learned embedding per field (D30).

| Field | Values | Meaning |
|-------|--------|---------|
| event | 0–287 | what happened (table below) |
| seat | 0–3, or 4 for "no seat" | who did it, relative to the acting seat |
| trick | 0–12 | 0 before card play, then the trick number |
| position in trick | 0–4 | 0 outside card play; 1–4 for the first to fourth card |
| index | 0–127 | position in the sequence |

Event vocabulary (288 ids):

| Id | Count | Name | Meaning |
|----|-------|------|---------|
| 0 | 1 | `PAD` | padding |
| 1 | 1 | `BOS` | start of the deal |
| 2–14 | 13 | `BID_x` | a bid: naprej (pass), klop, tri, dve, ena, solo tri, solo dve, solo ena, berač, solo brez, odprti berač*, barvni valat*, valat |
| 15–27 | 13 | `CONTRACT_x` | the contract the declarer finally plays (same 13 values; may be higher than the winning bid, S3 a) |
| 28–31 | 4 | `KING_suit` | called king: srce, karo, pik, križ |
| 32–85 | 54 | `TALON_SHOWN_card` | one token per talon card when the talon is turned up |
| 86–91 | 6 | `TALON_TAKEN_group` | which packet the declarer took (index 0–5) |
| 92–145 | 54 | `DISCARD_SHOWN_card` | a discarded tarok, shown to all (S14) |
| 146–150 | 5 | `ANNOUNCE_x` | trula, kralji, kralj ultimo, pagat ultimo, valat |
| 151–156 | 6 | `KONTRA_target` | raises the kontra level by one on: game, trula, kralji, kralj ultimo, pagat ultimo, valat |
| 157 | 1 | `ANNOUNCE_DONE` | never written: "done" is an action, not an event (section 4b, spec 009) |
| 158 | 1 | `ANNOUNCE_BARVNI_VALAT`* | the declarer raises solo tri, dve or ena to barvni valat (S7 a; switch on only, spec 010 criterion 52) |
| 159–212 | 54 | `PLAY_card` | a card played to a trick |
| 213–266 | 54 | `KLOP_TALON_card` | a talon card added to a trick in klop |
| 267 | 1 | `HAND_SHOWN`* | odprti berač: the declarer's hand is laid open after the first trick; seat of the declarer, trick 1 (switch on only, spec 010 criterion 49) |
| 268–287 | 20 | reserved | for later toggles |

Longest sequence, counted by hand: 1 start + up to about 24 bids + 1 contract + 1 king + 6 talon cards + 1 packet + up to 3 shown discards + up to about 16 announcement events + 48 plays + 6 klop talon cards. The limit is 128. An engine test must confirm that no legal deal exceeds it.

Counted again with the rules as built (spec 009): at most 13 calls, so at most 26 tokens before the round of announcements; at most 29 in the round (5 announcements, 24 kontras); 48 plays. 103 in all. The engine's tests walk the longest auction, build the longest round and play 10,000 random deals.

## 4. State token (1382 features)

All features are 0 or 1 unless a divisor is given. "Per seat" means four entries in relative seat order; "other seat" means the three seats that are not self.

| Block | Width | Offset | Notes |
|-------|-------|--------|-------|
| **A. Cards** | **702** | | |
| A1 own hand | 54 | 0–53 |  |
| A2 cards played, per seat (4 × 54) | 216 | 54–269 | completed tricks and the current one |
| A3 current trick by play order (3 × 54) | 162 | 270–431 | first, second, third card; zero if not played |
| A4 talon cards shown | 54 | 432–485 | once the talon is turned up |
| A5 talon cards taken by the declarer | 54 | 486–539 |  |
| A6 own discards | 54 | 540–593 | private; only the declarer has them |
| A7 discards shown to all | 54 | 594–647 | taroks (S14) |
| A8 klop talon cards given to tricks so far | 54 | 648–701 |  |
| **B. Contract and roles** | **53** | | |
| B1 phase | 8 | 702–709 | bidding, contract choice, king call, talon pick, discard, announcements, play, over |
| B2 contract | 13 | 710–722 | zero until fixed |
| B3 declarer seat | 4 | 723–726 | zero in klop |
| B4 own role | 4 | 727–730 | declarer, called partner, opponent, no teams (klop) |
| B5 called suit | 4 | 731–734 |  |
| B6 revealed partner seat | 4 | 735–738 | zero until the called king is played or the partner is otherwise public |
| B7 flags | 4 | 739–742 | called king played; called king lies in the shown talon; I hold the called king; declarer is publicly alone |
| B8 dealer seat (4), forehand seat (4) | 8 | 743–750 |  |
| B9 leader of the current trick | 4 | 751–754 |  |
| **C. Bidding** | **73** | | |
| C1 highest bid so far | 13 | 755–767 |  |
| C2 seat of the highest bidder | 4 | 768–771 |  |
| C3 seat has passed | 4 | 772–775 |  |
| C4 last bid per seat (4 × 13) | 52 | 776–827 |  |
| **D. Announcements and kontra** | **41** | | |
| D1 announcement made, per side (2 × 5) | 10 | 828–837 | declarer side, opponents |
| D2 kontra level per target (6 × 5) | 30 | 838–867 | none, kontra, re, sub, mort |
| D3 barvni valat announced* | 1 | 868–868 | 1 after the raise to barvni valat (switch on only, spec 010 criterion 52) |
| **E. Counts (numbers in 0–1)** | **14** | | |
| E1 cards in hand per seat / 15 | 4 | 869–872 |  |
| E2 tricks won per seat / 12 | 4 | 873–876 |  |
| E3 card points in each seat's pile / 70 | 4 | 877–880 | public: every trick is seen |
| E4 trick number / 12; cards in the current trick / 3 | 2 | 881–882 |  |
| **F. Exact inference bits (D30)** | **463** | | |
| F1 other seat is void (3 seats × 5) | 15 | 883–897 | srce, karo, pik, križ, taroks; shown by not following |
| F2 other seat cannot hold the card (3 × 54) | 162 | 898–1059 | seen elsewhere, or the seat is void in its suit |
| F3 other seat certainly holds the card (3 × 54) | 162 | 1060–1221 | by elimination; includes the revealed called king |
| F4 card is unseen | 54 | 1222–1275 | not in own hand, not played, not shown ("shown": the talon and the shown discards; a card of odprti berač's open hand stays unseen here and its place is in F3, D302) |
| F5 own card is the highest unseen of its suit | 54 | 1276–1329 | taroks count as a suit |
| F6 derived counts | 16 | 1330–1345 | taroks unseen / 22 (1); unseen per suit / 8 (4); king unseen (4); škis, mond, pagat unseen (3); card points unseen / 70 (1); most taroks each other seat can still hold / 12 (3) |
| **G. Rules and session** | **36** | | |
| G1 scoring toggles (D47) | 19 | 1346–1364 | S15 (2), S22 (2), S25 (2), S26 (2), S28 (2), S29 (2), S31 (2), S32 (3), S33 (2), one-hot each |
| G2 rule slots | 13 | 1365–1377 | 1365 S14 b, 1366 S18 b, 1367 S40 b, 1368 the switch of odprti berač and barvni valat; 1369–1377 reserved (D20; spec 036, reading 13) |
| G3 radelci per seat / 3, capped | 4 | 1378–1381 | see open point C |
| **Total** | **1382** | | flat features 919, exact inference bits 463 |

Rules for the inference block F:
- It holds only facts that follow with certainty from what this seat has seen. No probabilities. Beliefs are the network's job (the auxiliary heads).
- F2 and F3 use simple elimination: seen cards, shown voids, the shown talon, the called king once revealed. The declarer's hidden discards keep most suit cards uncertain for the others; the bits are then 0.
- Every F feature has a unit test with a hand-built position.

This is larger than the roughly 620 features sketched in research/06, because D30 adds the inference block and D107 adds the bidding and announcement state from the start.

## 4a. Readings fixed on 2026-11-12 (D130)

Spec 006 found places where sections 3 to 7 left a detail open. The user fixed each one (Batch 12). No size and no id changes. The code marks each place with "Reading B12-n".

- **G1.** The 19 bits hold the one-hot of the game's scoring toggles. Before spec 036 the engine had no toggles and wrote the Default preset's values; a game on the Default writes the same bits as before.
- **Critic, true partner seat.** The declarer's true partner, relative to the observing seat, like B6. Zero if there is none.
- **Partner target.** "None" when the acting seat has no single team-mate: the declarer alone, an opponent in a one-against-three game, every seat during the bidding. The loss skips these decisions. An opponent in a two-against-two game has the other opponent as target.
- **F5.** Every own card that no unseen card of its suit beats. King and queen in hand: both.
- **F3.** Sources: a king or a trula card in the packet the declarer took is in the declarer's hand until played; so is a taken tarok that was not shown as a discard; every taken card when the declarer has no hidden discard; plain elimination.
- **F6.** "Card points unseen / 70" counts the unseen cards as one pile. "Most taroks a seat can still hold / 12" is the smaller of its hand size and the taroks it can still hold, capped at 12.
- **F4.** The taken packet and the declarer's own discards count as seen. The card-location head is not trained on a taken card.
- **Token seats.** The start token and the six shown talon cards carry "no seat". Contract, called king, taken packet and shown discard carry the declarer.
- **C4.** A seat's last real bid, kept after it passes. All thirteen entries are zero for a seat that never bid; C3 holds the pass.
- **B7, E3, E4.** "Called king lies in the shown talon" stays set after the king is taken and played. E3 rounds each seat's pile on its own. E4's trick number is 0 before play and 12/12 at the end.
- **Hidden discards.** A hidden discard is no token. Between the declarer's discard decisions the token sequence is the same; only the state token differs.
- **Seeds.** The record stores the seed as a decimal string. The seed of a deal is a SplitMix64 mixing of base seed, table, run and deal. The first dealer of run r at table t is (t + r) mod 4.

## 4b. Readings fixed on 2026-11-24 (spec 009, D141, D143)

Deal flow B (announcements and kontra) fills slots, ids and features that were reserved. No size and no id changes. The first two are readings of Claude that the user did not object to.

- **"Done" writes no token.** An announcement and a kontra write one token each, with the seat that said it. `ANNOUNCE_DONE` (id 157) stays unused. With a token per "done" a legal deal could pass the limit of 128. What a seat did not say is not in the tokens.
- **D1, unknown side.** An announcement is shown on the side of the seat that made it, as far as the observing seat knows that side. It knows it when the announcer is the declarer or the observer itself, when the partner is public (or the declarer is publicly alone), when the announcer is shown as an opponent (D150), or when the observer holds the called king. Otherwise both sides' bits are set. They become one bit when the partner becomes public or the announcer is shown as an opponent.
- **D2 is a one-hot per target.** Six targets in the order of the kontra slots (game, trula, kralji, kralj ultimo, pagat ultimo, valat), five entries each: none, kontra, re, sub, mort. One entry is always set; before the round and for a bonus nobody announced it is "none".
- **B1.** The phase "announcements" is entry 5: after the last discard, before the first lead.
- **B6, B7.** The partner is public when the called king is played, when it lies in the shown talon, and when the round of announcements shows who holds it (D147, D148): kralj ultimo by any seat; re or mort on the game or on a bonus of the declarer by another seat than the declarer; a raise of a bonus of another seat than the declarer by a seat that is not its announcer, while the partner is hidden. A holder that is not the declarer is the partner (B6). A declarer who holds the king plays alone ("declarer is publicly alone" in B7). The engine works out nothing else from what is said.
- **A seat shown as an opponent (D150, D151).** A seat that says kontra or sub on the game, or on a bonus the declarer announced, is an opponent, and every seat knows it from that action on. So is a seat that says re or mort on a bonus of another seat that is shown as an opponent (D151). No feature holds this fact by itself. It shows in three places: block D1 puts that seat's announcements on the opponents' side for every observer; the legal mask lets a seat raise a bonus of such a seat; and when all three other seats are shown as opponents, "declarer is publicly alone" is set in B7. The kontra token carries the seat, so the fact can be read from the tokens. With D150, the last case of the bullet above holds for a bonus of a seat that is not shown as an opponent; on a bonus of a seat that is, kontra and sub by another seat than the declarer show the partner and the declarer's own show nothing.
- **The rule (D151).** The engine shows every fact about the sides that every seat can work out from what was said and from who may say what, and no other. An action shows that its seat holds the called king when a seat without it could not take the action; it shows an opponent when a holder could not. What only one seat can work out from its own cards is not used, neither in the legal mask nor in the state. Example: a declarer without the called king who sees two seats shown as opponents knows that the third is its partner; block D1 still shows that seat's announcements on both sides to the declarer. The legal mask would be the same with it: a bonus of a hidden partner stays at level 0 until the sides are public, since no opponent knows whose it is.
- **Actions.** The declarer speaks first, then the seats in order of play. A turn is any number of announcements and kontras, one per action, then `ANNOUNCE_DONE` (slot 88), which is always legal in the round. The round ends when every seat has had a turn and the last three turns were "done" alone. Slot 89 is never legal with the switch of section 4d off.
- **Score parts.** An announced bonus is in the part of its kind, in place of the silent one. A kontra multiplies its own target: parts 0 and 1 together (game), or one of parts 2 to 6. A multiplied part holds the multiplied amount. Part 7 (mondfang) is never multiplied.
- **Reward size.** The scale of 50 is unchanged. A deal's reward can be large: mort on a won solo ena with full difference is 16 x 95 = 1,520 points, a reward of about 30; mort on an announced valat is 8,000 points. Rewards are 32-bit numbers: the four rewards of a deal sum to zero, and the ten parts of a seat to its reward, within 1e-6 times the largest reward or reward part of the deal (1e-6 when all are up to 1). Since spec 010 the bound names the parts too: a radelc doubles parts that cancel, so a reward of 1.4 can be the sum of parts of 19.2 and −16.0, and a 32-bit sum then misses by a unit in the last place of 19.2.

## 4c. Readings fixed on 2026-11-29 (spec 010, D160 to D167)

Deal flow C fills A8, G3 and the klop talon tokens. No size and no id changes.

- **Klop.** B2 holds klop from the moment forehand names it. B3 is zero: there is no declarer. B4 is "no teams" for every seat. B6 and B7 are zero; "declarer is publicly alone" is not set. The contract token carries no seat.
- **The klop talon (D160).** A talon card is turned after the fourth card of its trick. It writes one token `KLOP_TALON_card` with no seat and the trick's number, and sets its bit in A8. A given card counts as seen: F4 is 0 for it and no seat can hold it (F2). It is in the pile of the trick's winner, so E3 counts it. The critic's "talon cards not yet public" holds the cards not given yet.
- **The high contracts.** In berač, solo brez and valat the talon is never shown: A4 and A5 stay zero and the talon cards stay unseen (F4) to every seat. The critic sees all six. B4 is declarer or opponent; B6 is zero; the partner target is "none". The round of announcements has one target, the game (slot 82, D162); D1 stays zero.
- **G3.** Each seat's radelci at the start of the deal, divided by 3 and capped at 1, in relative seat order. They are public.
- **Reward (D117 B).** Part 9 holds the +70 of a cancelled radelc. The reward is made from the training entries: the paper entry plus part 9, minus the failed-claim penalty of spec 032 (D210) in parts 2 to 5. The ten parts add up to the reward. The first nine paper parts (`entry_parts`) add up to the paper entry; the reward parts come from the training parts (`training_parts`).

## 4d. Odprti berač and barvni valat (spec 010, criteria 46 to 60, D165, D168)

Both come with one switch (`Rules::extra_contracts`), off in the Default preset, in the environment and in training. With it off nothing below happens. No size and no id changes.

- **Odprti berač.** Bid and chosen with slot 10, played like berač. After the first trick the declarer's hand is laid open: one token `HAND_SHOWN` (267) with the declarer's seat and trick 1 (reading 7). From then on F3 of the declarer's seat holds its remaining cards and F2 every other card. The cards stay unseen in F4.
- **Barvni valat.** Reached by slot 89, never by a bid (slot 11 stays never legal). Slot 89 is legal for the declarer of solo tri, dve or ena as the first action of the round (reading 8). It writes token 158 with the declarer's seat and sets D3. The talon stays shown and the packet stays taken. The round goes on with kontra on the game only.
- **G2.** Slot 1368 is 1 when the switch is on (spec 036, reading 13, which replaces reading 6).
- **Records.** A game record of version 2 holds the switch as S6 (spec 036, criterion 9). A deal played with it on is recorded and replays.

## 5. Actions (160 slots)

One output vector for all phases (D19). The engine's `mask` marks the legal slots; the learner masks the logits before sampling and in the loss (research/05 C3).

| Slot | Count | Name | Meaning |
|------|-------|------|---------|
| 0–12 | 13 | `BID_x` | used in bidding and when the declarer chooses the final contract: naprej (pass), klop, tri, dve, ena, solo tri, solo dve, solo ena, berač, solo brez, odprti berač*, barvni valat*, valat |
| 13–16 | 4 | `KING_suit` | srce, karo, pik, križ |
| 17–22 | 6 | `TALON_group` | packet index: two packets of three (tri), three of two (dve), six of one (ena) |
| 23–76 | 54 | `DISCARD_card` | one card per decision, repeated until the hand is back to 12 |
| 77–81 | 5 | `ANNOUNCE_x` | trula, kralji, kralj ultimo, pagat ultimo, valat |
| 82–87 | 6 | `KONTRA_target` | game, trula, kralji, kralj ultimo, pagat ultimo, valat |
| 88 | 1 | `ANNOUNCE_DONE` | end own announcements |
| 89 | 1 | `ANNOUNCE_BARVNI_VALAT`* | the raise to barvni valat: legal only with the switch on, for the declarer of solo tri, dve or ena, as the first action of the round (spec 010 criterion 51) |
| 90–143 | 54 | `PLAY_card` | play a card |
| 144–159 | 16 | reserved | for later toggles (e.g. S13 calling a trula card) |

Notes:
- Discards are single-card decisions, repeated. Kings and trula are never legal discards.
- In the announcement phase a seat may take several actions (announce, kontra) and then `ANNOUNCE_DONE`. The turn order is in section 4b.
- "Klop" as a bid is legal only for forehand after three passes, like "tri" (baseline).

## 6. Critic input (training only)

The actor's `state`, plus 274 features the actor must not see (D14, D15):

| Width | Content |
|-------|---------|
| 162 | the hands of the three other seats (3 × 54) |
| 54 | talon cards not yet public |
| 54 | the declarer's hidden discards |
| 4 | the true partner seat (zero if there is none) |

The critic never runs in the browser. The explanation panel uses the observation-only Q head instead (D15).

## 7. Auxiliary targets (training only)

| Head | Target | Loss |
|------|--------|------|
| Partner seat (D15) | which of the three other seats is on my side: 3 classes, plus "none" | cross-entropy; logged as accuracy before the called king falls (G8) |
| Card location (D15) | for each unseen card: other seat 1, 2, 3, or out of play (talon rest, discards) | cross-entropy per card, only over cards with F4 = 1 (G9) |

## 8. Reward

Decided (D117): a zero-sum form of the paper score.

- Let `e` be the four entries the deal would write on paper under the rules in force: declarer and partner the same score, opponents 0, individual entries for klop and mondfang, radelc doubling applied. In training, a win that cancels a radelc adds 70 to the declarer's entry, because a leftover radelc costs 70 at the end of a session (D44, D88).
- Reward of seat i = ( e_i − mean of the other three e ) / 50.
- It is given once, at the end of the deal. No per-trick shaping (research/05 C4).

Why not the raw paper score: opponents always write 0, so they would get no signal for defending. The relative form pays them the negative of what the declarer's side gains.

**Score parts (D121).** The entry `e` of each seat is a sum of ten parts, in this order:

| Index | Part | Content |
|-------|------|---------|
| 0 | game | the contract's value, with its sign |
| 1 | difference | the rounded difference, with its sign |
| 2 | trula | silent or announced |
| 3 | kralji | silent or announced |
| 4 | kralj ultimo | silent or announced |
| 5 | pagat ultimo | silent or announced |
| 6 | valat | ±250 silent, ±500 announced; when it applies, parts 0–5 are zero; the mondfang of part 7 is still written (D125) |
| 7 | mondfang | the individual −20 |
| 8 | klop | the entries of a klop deal: −70, +70, +140 with a radelc (D161), or minus the rounded points |
| 9 | radelc | the +70 of a cancelled radelc in training (D117 B); not on paper |

In training, parts 2 to 5 of the seat that announced the bonus and failed it also hold the failed-claim penalty: minus the value one declarer-side seat writes for it, kontra and radelc included (spec 032, D210, engine 0.5.1). The paper parts and the records do not hold it.

Kontra and radelc doubling multiply the parts they apply to. The engine emits `reward_parts`: for each seat and part, ( own part − mean of the other three seats' part ) / 50. The ten numbers of a seat add up to its reward. The decomposed value head (D15) and the critic predict these ten numbers.

## 9. Versioning

- The encoding version is stored in every checkpoint, weight file and game record: 1, or 2 for a network of section 9a (checkpoints and weight files only).
- Adding a meaning to a reserved slot keeps the version. Moving or resizing anything raises it.
- Amended on 2026-11-11, before any model was trained on it: ten score parts and the `reward_parts` array (D121). The version stays 1.
- Amended on 2026-11-12, before any model was trained on it: the readings of section 4a (D130) and the valat row of section 8 (D125). The version stays 1.
- Amended on 2026-11-24 with deal flow B (spec 009): the readings of section 4b. Tokens 146 to 156, slots 77 to 88, the phase entry 5 and block D1 and D2 are in use. The version stays 1.
- Amended on 2026-11-29 with deal flow C (spec 010): the readings of section 4c, and the rounding bound of section 4 names the largest part too. Tokens 213 to 266, blocks A8 and G3, and score parts 8 and 9 are in use. The version stays 1.
- Amended on 2026-11-30 with odprti berač and barvni valat (spec 010, criteria 46 to 60): section 4d. Token 158 and 267, slot 89 and block D3 get a meaning, used only with the switch on. The version stays 1.
- Amended on 2026-12-13 with the T0 rule toggles (spec 036): G1 holds the game's scoring toggles, and G2 slots 1365 to 1368 hold S14 b, S18 b, S40 b and the switch. A game on the Default writes the same state as before. The version stays 1.
- The Rust engine exports the sizes (288, 1382, 160, 128, and 10 score parts) as constants; a test on each side checks them against this file.
- Version 2 (spec 034, D238): section 9a. The arrays of this document are version 1. A checkpoint and a weight file say which version their network reads. Game records stay version 1: they hold actions, not observations.

## 9a. Version 2: the seat's canonical suit order (spec 034, D238)

The rules treat the four suits alike. Within a suit a higher card index is a stronger card, red and black alike, and every suit has the same card points. Version 2 is version 1 with the suits of each seat renamed by a fixed order. A network of version 2 never sees which real suit is which. What it learns for one suit holds for all four.

- The order of a seat comes from the twelve cards it was dealt. It is the same at every decision of the deal, so the token cache stays valid. The engine finds the dealt hand from the views: the hand, the own discards and the own played cards, less the talon cards the declarer took (`encode::dealt_hand`).
- The key of a suit, highest first: the number of the seat's cards in it; then the bit pattern of those cards, strongest first; then a hash of the whole hand and the suit. The longest suit gets place 0. The hash decides only between two suits the seat holds the same way (two voids, say). A suit index there would bring back a preference for a real suit. Over random hands each of two tied suits comes first half the time (engine test `c01_a_tie_prefers_no_real_suit`).
- Every card id and suit is mapped: tokens 28–31 (king call), 32–85, 92–145, 159–212 and 213–266 (cards); blocks A1–A8, F2–F5 by card; B5, F1 (the four suits of each seat; taroks stay) and F6 entries 1–8 by suit; the critic's hidden cards; the card-location targets; the mask's slots 13–16 (king call), 23–76 (discard) and 90–143 (play). Taroks, seats and everything else stay.
- The chosen slot is mapped back to the real slot before the engine steps. The outputs of a version 2 network (logits, Q, card location) are mapped back to real slots and cards before anyone reads them. The bot chooses in the network's own order, so a deal and its suit-permuted twin get the same choices, draws and ties included, as long as no seat holds two suits the same way (then the hash may break the tie the other way).
- The engine writes version 1 and gives each row's order as `suit_order`, an index of the 24 orders (`encode::suits::all_orders`, index 0 the identity). The training code maps the rows with the engine's tables (`tarok_env.suit_tables()`, `tarok_train/suits.py`). A test in the engine holds the tables equal to the mapping.
- Version 1 networks (`tarok-c1`, `tarok-c2`) play as before, bit for bit. The app reads both versions (spec 025, criterion 12); it ships `tarok-c6`, version 1 (D350).

## 9b. Card rows of the belief network (spec 044, part 2)

A second network guesses where every hidden card lies. It plays no card. Its form "cards" reads one row per card. The rows are made from the state (section 4) and the tokens (section 3) of the same decision and from nothing else, in the suit order the playing network reads. `src/train/tarok_train/belief_data.py` makes them. Everything is 0 or 1 except the counts of blocks E, F6 and G3.

**One row per card** (54 rows, 46 numbers):

| Numbers | Content | From |
|---|---|---|
| 1 | in the own hand | A1 |
| 4 | played by this seat | A2 |
| 3 | on the table as first, second, third card | A3 |
| 5 | shown in the talon; taken; own discard; shown discard; klop talon card | A4 to A8 |
| 3 + 3 | other seat cannot hold it; other seat certainly holds it | F2, F3 |
| 2 | unseen; own highest of its suit | F4, F5 |
| 12 + 4 | the trick it was played in; its place in that trick | tokens |
| 1 | it won its trick | tokens, B9 |
| 6 | its place among the six talon cards | tokens |
| 2 | of the called suit; the called king | B5 |

**One row per seat** (4 rows, 41 numbers): declarer, revealed partner, dealer, forehand, leader, highest bidder, passed (7); the last bid (13); cards in hand, tricks, points, radelci (4); shown voids (5) and the most taroks it can hold (1), both zero for the observer; its announcements (5) and kontras (6), from the tokens.

**One row for the table** (134 numbers): blocks B1, B2, B4, B5, B7, C1, D1, D2, D3, E4, G1, G2 and the first 13 numbers of F6.

What form "flat" reads and form "cards" does not: the order of the bids and of the announcements, and the level at which a seat said kontra (D2 holds the level the target has now).

The answer is one row of four numbers per card, as in section 7: out of play, then the three other seats. A place that F2 or F3 rules out gets no share. Once the talon is shown, a king, a tarok (unless S14 b is on) and every unseen card of the declarer cannot be out of play.

## 10. Answers to the open points (D117)

- A. Reward: the zero-sum relative score of section 8.
- B. A win that cancels a radelc adds 70 to the declarer's entry in training.
- C. Self-play tables play runs of 24 deals; radelci carry over within a run and reset with it. Built with flow C (spec 010): G3 and the doubling are in use.
- D. The state features are as listed in section 4.
- E. Reward scale 50 and sequence limit 128.
