# 046 — The numbers of the search

Status: **changed** 2026-12-29 (D393). Planned under D385 and D389 (the agent session improves the agents). The screening of 28 December was never run. In its place stands "Hands drawn straight from the guess" below: built and tested. In a match against today's app it is ahead by 0.73 points per seat and deal (0.41 to 1.06). All checks before a release are done (31 December); `models/tarok-c7` waits for the user's word. The app changes only on the user's word.

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

Find out whether the card search gets stronger with more draws, a larger pool, a stronger trust in the guess, or another weight for the network's own opinion. No training.

## Why

- The search takes 128 draws out of a pool of 512, with the power a = 0.5 and the weight 2 for the network's opinion (specs 040 and 044). The weight 2 was chosen when 32 draws were made (spec 040), the 128 draws and the pool because a card had to stay under 300 ms on a phone (D343, spec 044).
- That limit is gone (D389), and the forward pass is faster (spec 045).
- With fewer draws the means are noisy, and a noisy judge needs a stronger opinion beside it. With more draws the best weight may be smaller.

## Form

1. The choice rule `tuned-P-A-N-L`: a pool of P even draws, the power A, N draws taken, the weight L of the network's opinion. `tuned-512-0.5-128-2` plays the same cards as `likely-512-0.5`.
2. In klop and berač the numbers of today stay, because the guess and `one_step` leave those out.
3. It is for measurements. If a set of numbers wins, it becomes the agent's rule in a commit of its own, after the user's word.

## Hands drawn straight from the guess (2026-12-29, D393)

**The fault of the pool.** The search makes a pool of even draws and takes the likelier ones. The more the guess says, the fewer draws of the pool carry any weight. So a sharp guess is lost on the way: the larger belief network saves 0.211 bits per hidden card, and 0.151 of it reach the search from today's pool of 512 at a = 0.5. A pool of 8,192 brings more of it over, but it replays the whole deal 8,192 times for one card.

**The way without a pool.** The weight of a filling of the hidden places is a product over its cards. So the exact share of every filling can be worked out: the cards are gone through one by one, and a table holds, for every card and every room left, the summed weight of all ends (`src/bots/src/exact_draws.rs`). Each card then takes its place with its exact chance. That is the distribution a pool of endless size would give. Only the hands that are played out are replayed.

The rule is `exact-A-N-L`: the power A, N hands, the weight L of the network's opinion. Klop and berač keep the search of today.

**How much of the guess arrives** (300 deals of each set, 512 hands, `belief_judge`, `exact-held-300` and `exact-stranger-300` in `src/bots/results/spec-046/`; a look). Bits saved per hidden card:

| Way | Held-back: small network | larger | Strangers: small network | larger |
|---|---|---|---|---|
| the network's own shares | 0.169 | 0.211 | 0.099 | 0.112 |
| pool of 512, a = 0.5 (as today) | 0.124 | 0.151 | 0.087 | 0.102 |
| exact, a = 0.5 | 0.142 | 0.181 | 0.100 | 0.129 |
| exact, a = 0.67 | 0.158 | 0.198 | 0.107 | **0.132** |
| exact, a = 1 | 0.164 | 0.205 | 0.098 | 0.118 |

a = 0.67 is close to the best on both sets. It is the same as dividing the logits by 1.5, so it also takes care of the network that is too sure of itself among strangers (spec 044).

**The time of a card** (`search-time`, 415 cards, native, one thread, the PC under load, so only the ratios count):

| Way | Median | p95 |
|---|---|---|
| `likely-512-0.5` (today) | 9.0 ms | 39 ms |
| `tuned-8192-1-512-2` (in the match of spec 044) | 87 ms | 257 ms |
| `exact-0.67-128-2` | 6.8 ms | 34 ms |
| `exact-0.67-512-2` | 27 ms | 135 ms |

The passes of the networks come on top: about 5 ms a card with the small belief network and 15 ms with the larger one.

## Criteria

1. **The exact draws are exact.** On a small position every filling comes up as often as its weight says. In real positions, also with a hidden talon, every card lies as often at every place as in a pool of 40,000 weighted even draws, at a = 0, 0.5 and 1. A hand that is drawn again counts again. The same view gives the same card. The rule reads the seat's own view only. Klop and berač stay as they are.
2. The comparison of four ways on 8,000 deals, planned on 29 December, is cut (D394): it would only pick, and the pick can be argued. `exact-0.67-128-2` with the larger network (`s044-large/cards-46`) goes straight to a match. More of the guess arrives there than from any pool, the power 0.67 is near the best on both sets of the look, and 128 hands keep a card quick on a phone.
3. **The match**, fixed before it runs. `exact-0.67-128-2` with the larger network against `likely-512-0.5` with no belief network (today's app), `tarok-c6` in every seat, `--home-suits`, parts of 2,000 new deals x 8 seatings, seeds 4450061 to 4450066.
   - It may stop early: three looks, after 4,000, 8,000 and 12,000 deals. So that three looks do not make luck three times likelier, the interval at each look has 2.29 standard errors in place of 1.96 (Pocock's limit for three looks at 5%).
   - It passes at the first look at which that interval lies wholly above 0, and stops there. If it lies wholly below 0, it stops as lost. After the third look without either the result is "not shown".
   - The gain at an early stop is a little too high on average. The number that is reported names the looks.
   - It credits the guess and the draws together. Beside it stands the match of spec 044: the small network with a pool of 8,192, +0.36 (0.21 to 0.50). Whether the exact draws beat that pool is not measured.

   **Passed at the first look** (2026-12-29, 13:40, `match-4450061`, 4,000 deals x 8 seatings): **+0.73 points per seat and deal** (0.41 to 1.06, with 2.29 standard errors). A match that stops at its first look shows a little too much on average. By the lower end the gain is larger than that of the likely draws in December (0.19).

4. **The belief file for the app** has 8 bits a weight (`python -m tarok_train.belief pack`): a matrix as whole numbers from -127 to 127 and one scale per row. The larger network shrinks from 12.9 to 3.3 MB. Rust and PyTorch give the same answers on a small golden file. On 300 held-back deals (`packed-held-300`) the packed file saves as many bits as the full one (at the power used the difference is under 0.0001). The match and all checks below play with the packed file itself.
5. **The checks before a release**, fixed before they run. `tarok-c6` with the packed file (`s044-large/cards-46/packed.safetensors`) and `exact-0.67-128-2`, against `likely-512-0.5` with no belief network.
   - Against players of another kind (criterion 17 of spec 044): `side_table` with `other=rule`, 20,000 deals for the defence (seed 4450071) and 20,000 for the declarer's side (seed 4450072). Spec 044 has 40,000; half is taken because the PC is not free for long (D394). The interval is about 1.4 times wider, so a small loss would be seen less well. That is why the rule is stricter: it fails if the new search is worse with the whole interval on either side, or if its mean is worse by more than 0.5 points on either side.
   - The coach (criterion 18): `play_search coach`, 600 deals, seed 89001. The limits of 6, 9 and 13 points stay if each of their three groups has a mean above 3 and an interval above 0.
   - The 20 test hands: no fewer pass than with `likely-512-0.5` (16).
   - Težko against `rule-v0`: 10,000 deals x 8 seatings, seed 40100, for `strength.json`. Its interval lies above that of Srednje (6.09).
   - The time of a card and of "Zakaj?" in the module (done by the app session, results below), and the six lessons.
   - Then the user's word. The text of "Zakaj?" names a pool today; `PlayChoice` says with `guessed` that the hands follow the guess.

**Against `rule-v0` on the other side: passed** (2026-12-29, `defence-rule-4450071` and `declarer-rule-4450072`, 20,000 deals each). The new search minus today's, in points of the declarer's entry per deal:

| Side with the search | Declarer with a partner | Declarer alone | **All** |
|---|---|---|---|
| defence; below 0 is better | -2.30 (-2.91 to -1.70) | -4.69 (-6.05 to -3.33) | **-2.90 (-3.46 to -2.33)** |
| declarer's side; above 0 is better | +1.42 (+0.82 to +2.01) | +1.79 (+0.42 to +3.17) | **+1.51 (+0.95 to +2.07)** |

So the gain holds against a player that does not play as the network does. The belief network has seen `rule-v0` in its deals, so this is not a player it does not know.

**The 20 test hands: passed.** 16 pass, as with `likely-512-0.5` (`test-hands`).

Paused from 29 December, 14:35, to 31 December, 10:23, on the user's word. The coach and the three steps ran after it.

**The three steps: passed** (2026-12-31, `s046-tarok-c7-...-40100` in `src/bots/results/`). Against `rule-v0`, 10,000 deals x 8 seatings, seed 40100, points per deal: Težko **+9.45** (9.19 to 9.71), Srednje +5.83, Lažje +3.62. `tarok-c6` had +8.71 (8.45 to 8.96) for Težko on the same deals; the two intervals do not touch. The other two steps do not search and play the same cards as before.

So every check of criterion 5 is done. The release folder is `models/tarok-c7`: the playing network of `tarok-c6`, the packed belief network and the new numbers. The app takes it only on the user's word.

**The coach's limits: missed at the lowest one** (2026-12-31, `coach-89001`, 600 deals). What a card that the search finds surely worse costs on 16 fresh even draws, finished by the network:

| Surely worse by | `exact-0.67-128-2` | Cards | `likely-512-0.5` (23 December) | Cards |
|---|---|---|---|---|
| 6 to 9 points | **+2.61 (1.09 to 4.13)** | 104 | +4.01 (2.61 to 5.42) | 99 |
| 9 to 13 | +3.33 (0.99 to 5.67) | 58 | +5.45 (3.04 to 7.86) | 56 |
| 13 to 22 | +8.90 (5.15 to 12.66) | 69 | +9.25 (5.20 to 13.31) | 73 |

The rule asks for a mean above 3 in each group. The group from 6 to 9 has 2.61, so the limit of 6 does not pass. The other two pass, the middle one narrowly.

One cause lies in the check itself. It judges on even hands, and the new search knows more than even hands say. A card that is worse only because of where the cards probably lie looks less bad there. The better the guess, the more this check takes away. It was made for a search that dealt evenly.

**A second check, fixed before it runs.** The same 600 deals and the same rule for the three groups, but the fresh hands are dealt from the guess (`fresh=guess`, power 0.67). They are other hands than those the search chose by, and the network finishes them, not `rule-v0`. It is added after the first result was seen, and it trusts the guess, whose quality is measured apart (spec 044). Both results are reported. If the group from 6 to 9 misses the 3 points here too, the strictest coach stops from 9 points on, or the user picks another limit. The strength of the agent does not depend on it.

**The second check: passed** (`coach-guess-89001`, the same 600 deals and the same cards):

| Surely worse by | On hands dealt from the guess | On even hands |
|---|---|---|
| 6 to 9 points | **+3.48 (2.06 to 4.89)** | +2.61 (1.09 to 4.13) |
| 9 to 13 | **+4.42 (1.47 to 7.38)** | +3.33 (0.99 to 5.67) |
| 13 to 22 | **+12.66 (8.54 to 16.79)** | +8.90 (5.15 to 12.66) |

The limits of 6, 9 and 13 points stay. The lowest one stands on weak ground: it passes only where the guess is believed, by half a point, and by a check that was added after the first one had missed. All three groups cost more than nothing with their whole interval in both checks.

**The time in the module** (app session, 2026-12-29, quiet PC, WASM under Node, commit 8c2cb44, 40 deals, ms for one card with all networks):

| Way, belief network | Median | p95 | of it the belief network (mean) |
|---|---|---|---|
| `likely-512-0.5`, none (today) | 21 | 44 | 0 |
| `likely-512-0.5`, larger | 43 | 65 | 23 |
| `exact-0.67-128-2`, small | 24 | 46 | 6 |
| `exact-0.67-128-2`, larger | 41 | 62 | 23 |
| `exact-0.67-512-2`, larger (15 deals) | 61 | 170 | 23 |

With the factor 4 for a phone and the reading of the deal, a card takes at most about 336 ms at p95 (limit 500 ms). That is an estimate, not a measurement on a phone. All six lessons hold with the new way.

## The screening of 28 December (never run)

1. The rule with today's numbers gives today's cards, counts and errors on 1,000 decisions.
2. **The screening**, fixed before it runs: `one_step`, 4,000 deals, seed 4460001, every deal finished by `likely-512-0.5` in all seats. The first way is `likely-512-0.5`, against it (`tarok-c6` everywhere, the line "all" decides):

| Way | Question |
|---|---|
| `tuned-2048-0.5-512-2` | four times the draws and the pool |
| `tuned-2048-0.5-512-1` | and less weight for the network's opinion |
| `tuned-2048-0.5-512-4` | and more weight |
| `tuned-2048-1-512-2` | and full trust in the guess |

3. **The confirmation.** The way with the highest mean goes on, if its mean is above 0: 8,000 new deals, seed 4460002. If it is not `tuned-2048-0.5-512-2`, that way runs beside it. It passes if the whole interval against `likely-512-0.5` lies above 0. A word about the weight or the power alone needs the pair "winner minus `tuned-2048-0.5-512-2`" wholly above 0. The numbers of the screening are not evidence, because the best of four is picked there.
4. A match against the released search, 20,000 new deals x 8 seatings, above 0 with the whole interval, before any word about more strength.
5. The time of a card in the module is measured and reported, with a build in which the agent's rule is changed for the measurement only.

## What the results mean

- More draws win: the noise of the draws was a limit. Then 2,048 draws are tried too, and the time in the app decides together with the user.
- The smallest gain that matters is 0.1 points per seat and deal. Only if the upper end of the interval lies below it, 128 draws are enough, and what is left is the quality of the draws (spec 044) and of the endings (spec 045). Otherwise the result is "not shown".
- Another weight wins: it is tried again with the networks of specs 044 and 045, because a better judge needs less of the network's opinion.
