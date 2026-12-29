# 054 — A second weight file for the app's agent

Status: **done** (2026-12-29; D405: decided by agent under D379, open to correction). Switched off until a release brings the file.

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

The app can load a belief network beside the playing network, so that a release that brings one needs a changed line and no new code after the freeze of 7 January (D377). Until a release brings one, the app plays exactly as today.

## Why

Spec 044 trained a network that guesses where the hidden cards lie. The search then draws hands by its guess. The first comparison in play favours it (+0.60 points per seat and deal, 0.26 to 0.95; from the agents session, 2026-12-29); the deciding match is under way. The release needs the user's word.

## Readings (Claude's, to be corrected)

1. The file is `belief.safetensors` in the folder of the release. `src/app/src/model/shipped.ts` names it, or says `null`.
2. How many hands are drawn, and with what power, is a number of the search in `src/bots`. It belongs to the agents session and is no part of this.
3. An agent with the second file is another agent: its bots play other cards. So a session stored with it does not go on without it, and the other way round. The app already has the words for another model.

## Acceptance criteria

1. With `null` nothing changes: the same requests, the same cards, the same precache.
2. With the file, the bots of "Težko", the hint, the coach, the adviser, the review and "Zakaj?" all use it. WASM plays the same cards with it as the native build, over at least 12 deals, and not the same as without it.
3. If the file is missing, broken or does not come within 20 seconds of the first, the agent is there all the same and plays as without it. The console says why.
4. The identity of the agent holds both files. A session stored with other files is refused as one of another model. If only the belief network is missing this time, the stored session stays open for the next start.
5. The size of the file is not fixed anywhere but in the limit of 15 MB for the whole app (G14).
6. The build fails if the folder holds a `belief.safetensors` that `shipped.ts` does not name, or the other way round, or if `MODEL.md` does not name its SHA-256. The precache check wants every weight file of the release, byte for byte.
7. `tools/change_agent.py` writes the line, and takes it away for a release without the file.
8. Measured on the PC with a trained file: the time of a card, and of "Zakaj?".

## Out of scope

- Whether the network is released, and the numbers of the search.
- The finisher of spec 045.

## Results (2026-12-29, parallel session, claude-opus-5-6)

| Criterion | Result |
|---|---|
| 1 | `SHIPPED_BELIEF` is `null`; `tests/unit/load-agent.test.ts`. The precache stays at 21 files. |
| 2 | `golden/belief-parity.json`, 16 deals with the small untrained network of the bots' tests, written by `tests/net_level.rs` and played in WASM by `load-agent.test.ts`. The hint is tested too. All other places ask the same `Model`. |
| 3, 4 | `src/engine/load-agent.ts`; the same test file. With a second file the SHA-256 of the agent is `model+belief`. |
| 5 | The limit is that of G14. The app has 9.54 MB, so a second file may have 5.4 MB. The larger network in training (about 6.4 MB in f16) would not fit. |
| 6 | `shipped-check.ts`, `scripts/check-precache.mjs` and their tests. |
| 7 | `tools/change_agent.py`, `tools/tests/test_change_agent.py`. |
| 8 | Below. |

**A trial with a trained file** (`s044-stage1/cards`, 2.5 MB in f32, taken out again): a whole build, in Chromium and WebKit. The file loads and is used, also offline after one visit. With its request blocked the agent plays without it, and a session stored with it goes on at the next start with it. The app then has 12.07 MB.

**Times** in the module under Node, on the PC at 100% load, so only the ratios count. A card, 131 decisions, the search with 512 draws: median 19 ms without and 31 ms with the file, p95 60 and 75 ms. "Zakaj?", 26 decisions: the cards median 68 and 321 ms, because the network was asked for every changed hand. Now it is asked only before the agent's full choice (`cached_by_order` in `src/bots/src/one_decision.rs`, agreed with the agents session); a decision read without the guess refuses to feed the search. With that the cards take 76 ms in place of 321, against 71 without the file, on the same decisions.

**The other way round is not covered:** a session begun while the belief network was missing is closed, and kept, once it is there.

**Suites:** app 785 passed and 2 skipped; `src/bots` 276 passed and 12 ignored; `src/app/engine-wasm` 113 passed and 3 ignored; `tools/tests` 153 passed. Clippy, format, types and style are clean.

## The draws of spec 046 in the module (2026-12-29)

Measured for the agents session, which chooses the next search. A throwaway build of its commit `8c2cb44` with a clock inside, the module still built for size, on a quiet PC, under Node. Small is `s044-long/cards-44`, large is `s044-large/cards-46`, both in f32. In ms, 40 deals, the same decisions for every line; the two lines `exact-0.67-512-2` come from another run of 15 deals.

| Way, belief network | Median | p95 | Most | Belief pass, mean |
|---|---|---|---|---|
| `likely-512-0.5`, none (today) | 21 | 44 | 62 | 0 |
| `likely-512-0.5`, small | 26 | 47 | 67 | 6.1 |
| `likely-512-0.5`, large | 43 | 65 | 84 | 22.7 |
| `exact-0.67-128-2`, small | 24 | 46 | 58 | 6.1 |
| `exact-0.67-128-2`, large | 41 | 62 | 75 | 22.7 |
| `exact-0.67-512-2`, small | 40 | 152 | 161 | 6.0 |
| `exact-0.67-512-2`, large | 61 | 170 | 195 | 22.5 |

The first reading of the deal so far comes on top: median 12, p95 22. With `exact-0.67-128-2` and the large network the six lessons hold.

**Built for speed (D407).** The module was compiled for size. With `opt-level = 3` it has 1,099,548 bytes in place of 1,075,678 (gzipped 400,852 and 362,246). `time-play.mjs` over 30 deals, three runs of each build in turn, today's agent: median 11.1 to 12.5 ms before and 7.8 to 8.2 after, p95 34 to 41 and 22 to 25. The line `exact-0.67-128-2`, large: median 32 and p95 41, the first reading 10.1 and 18.5. Times 4 for a phone that is 0.24 s at p95, if both fall together. "Zakaj?" gains little, 6 to 12% at the median. The phone itself is not measured.

## Ready for the draws from the guess and the 8-bit file (2026-12-29)

The search of spec 046 (`exact-0.67-128-2`) deals its hands straight from the guess, without a pool. `PlayView` says so with `guessed`, and "Zakaj?" has a sentence for it in both languages (`explain.T10.guess`, `explain.K2.guess`). Today's agent takes its hands from a pool, so its sentences stay.

The release would hold the belief network with 8 bits a weight. `BeliefNet::from_bytes` reads it, and the app hands over the bytes as before. `golden/belief-packed-parity.json`: 16 whole deals with the packed small network of the bots' tests, native and in WASM. They are the same deals, card for card, as with the full file.
