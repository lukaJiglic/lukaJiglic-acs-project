# 046 — The numbers of the search

Status: **on hold** 2026-12-28. Planned under D385 and D389 (the agent session improves the agents; speed is no limit); the rule is built, nothing has been measured. The intervals of `one_step` turned out wide: 4,000 deals see only about ±0.5, 8,000 about ±0.34. The screening below would pick by luck. It is planned again after the comparison in play of spec 044, which already tries a larger pool and more draws. The app changes only on the user's word.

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

## Criteria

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
