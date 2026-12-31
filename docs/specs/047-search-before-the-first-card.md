# 047 — The search before the first card

Status: **won its match, part of the agent** 2026-12-31 (D398); the checks before a release are open. Under D385 and D389, and on the user's word of 31 December: "objavili bomo najboljsega, do takrat ga probaj cim bolj izboljsati". The app changes only on the user's word.

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

Find out whether the agent gets stronger if it also searches at the king call, the talon pick, the discards and the kontras. Today the playing network decides there alone. No training.

## Why

- The search in card play is worth 4 to 11 points a deal against `rule-v0` (specs 040, 044, 046). Before the first card nothing checks the network.
- On the 20 test hands a search with 128 even hands finds all talon picks and claims; the agent misses one talon pick and two claims (spec 033, `test-hands`).
- One more try is cheap: there are few such decisions in a deal, with few options.
- Against it: E2 (spec 033) showed no sure loss at these decisions, with `tarok-c2`, 16 hands and the network as the finisher. Its noise was as large as the loss.

## Form

1. `choose_ahead` (`src/bots/src/play_choice.rs`): N even hands, every option the network may choose played out by `rule-v0` in all seats, then the best mean plus L times ln(the network's probability). The belief network is not asked: it learned from card play only.
2. In the announcements only the kontras are weighed against saying nothing. `rule-v0` throws an announced pagat away, so its playouts say nothing about a bonus.
3. The rule `ahead-PHASES-N-L` plays the app's agent with this search; the letters are k (king call), t (talon pick), d (discards), o (kontras).
4. `ahead_step` measures one changed decision at a time: where the search takes another option than the network, the deal is finished on the true hands by the agent in all seats, after both.

## Criteria

1. With no phase searched the agent plays as `tarok-c7`. The search reads the seat's own view only. The names of the rule read back.
2. **A look** of 100 deals (seed 4409031), for the time. It said: kontras lose much at every weight (-38 to -4 points a deal), so they are left out. The other three are not judged on it.
3. **The screening**, fixed before it runs: `ahead_step`, 3,000 deals, seed 4470001, 256 hands, phases k, t and d, weights 0.5, 1, 2, 4 and 8. A phase goes on if its best weight has a mean above 0. If neighbouring weights lie within 0.2 points, the larger one is taken, because it changes less.
4. **The match**: `tarok-c7` with the phases that go on, against `tarok-c7`, new seeds 4470011 and up, parts of 1,000 deals x 8 seatings with a look after each, at most 12, and 2.6 standard errors (Pocock's limit for 12 looks at 5%; D397). It passes at the first look with the whole interval above 0. It stops without a result if after 4 parts the mean is not above 0.
5. Before a release: the checks of spec 046, criterion 5, and the time of these decisions in the app.

## Results

**The screening** (2026-12-31, `ahead-4470001`, 3,000 deals, 256 hands). Points per deal, one changed decision at a time, 95% intervals:

| Weight | King call | Talon pick | Discards |
|---|---|---|---|
| 0.5 | -1.10 (-3.01 to 0.80) | +0.71 (0.01 to 1.40) | +1.14 (-0.04 to 2.32) |
| 1 | -1.10 (-3.01 to 0.80) | +0.63 (0.03 to 1.23) | **+1.13 (0.06 to 2.21)** |
| 2 | -1.11 (-3.01 to 0.80) | +0.59 (0.04 to 1.14) | +0.65 (-0.31 to 1.61) |
| 4 | -1.01 (-2.91 to 0.89) | **+0.60 (0.15 to 1.04)** | +0.37 (-0.45 to 1.19) |
| 8 | -0.97 (-2.86 to 0.93) | +0.11 (-0.07 to 0.29) | +0.46 (-0.09 to 1.01) |

- The discards count too much here: a card that the search would rather keep can count at each of up to three discards, and in play it changes once. So the match will show less.
- The king call does not go on: the search changes half of the calls and the mean is below 0.
- The talon pick and the discards go on. The rule would give weight 4 to the talon and 1 to the discards. The match takes weight 1 for both, because the rule has one weight and the talon's gain is the same from 0.5 to 4.

**The match** (2026-12-31, `ahead-td`, seeds from 4470011): `ahead-td-256-1` against `exact-0.67-128-2`, both with the files of `tarok-c7`. **+0.24 points per seat and deal (0.02 to 0.46)** after 9,000 deals x 8 seatings, at the ninth look, 2.6 standard errors. Passed. The looks before it lay between 0.13 and 0.25. A match that stops at the first look above 0 shows a little too much, so the true gain is probably nearer 0.2.

**What changed in the code** (D398): `agent_choice` and `ChoiceRule::Agent` search at the talon pick and the discards if the model has a belief network (`AGENT_AHEAD`). Without one the agent plays as before. `ChoiceRule::agent_of` names it `ahead-td-256-1`. The bids of spec 048 are learned from deals that this agent plays.

**Open for the app**: the hint, the coach and "Zakaj?" take the network's choice before the first card (`explain.rs`, `judge.rs`, `why.rs` in `src/app/engine-wasm/src`). They must ask `agent_choice` there, or they would name another card than the agent plays. `agent_ahead` gives the numbers of every option in the form of `agent_card`.
