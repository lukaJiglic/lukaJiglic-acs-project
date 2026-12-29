# 046 — The numbers of the search

Status: **changed** 2026-12-29 (D393). Planned under D385 and D389 (the agent session improves the agents). The screening of 28 December was never run. In its place stands "Hands drawn straight from the guess" below: built and tested, its comparison in play is planned. The app changes only on the user's word.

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
4. Before a release: criterion 17 of spec 044 (against `rule-v0`) with the same rule, the time of a card and of "Zakaj?" in the app, the text of "Zakaj?" (it names a pool today), and the user's word.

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
