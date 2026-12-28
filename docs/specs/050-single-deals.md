# 050 — Single deals: share, daily deal, what if, import and delete

Status: **done** (2026-12-28; approved the same day, D374).

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

Deals that stand beside the session: one from a link, one per day, and one that goes on from a moment of a finished deal. Rules can be passed on as a code. The settings get the two data actions that SC-09 names and the app lacks.

## Why

- D38: the daily deal and sharing a deal by code are T1. D39, D48: the share code for house rules is T1 and encodes every toggle. D36: what-if replays are T1.
- D58 and SC-09 name JSON import and deletion. Only the export is built (spec 033).

## What exists (checked, 2026-12-28)

- A session's cards follow from its seed and the deal's number. A record holds the seed of its cards, the dealer, the radelci and the rules.
- `#/igra?seme=N` starts a session with a seed (spec 030).
- The lesson mode replays a record up to a decision (spec 028).
- The worker holds one session. The store keeps one unfinished session.

## Readings (Claude's, to be confirmed)

1. A **single deal** is one deal with its own cards, dealer, radelci and rules, and a list of moves already made. It has no next deal and settles no radelci.
2. It never touches the unfinished session. "Nadaljuj" on Home still opens that session.
3. The moves already made are replayed as they were. From there the bots decide with what their seat knows (D94).
4. A what-if deal is an exercise. It is not listed in Pregledi, is not in the export and does not count anywhere. A deal from a link and the daily deal are kept like a session of one deal.
5. The agent's result on the same cards is the agent (step Težko) in the user's seat, against the same bots. It is one deal, so luck decides much of it. The app says so.
6. Every address works offline. Nothing is sent to a server.

## Acceptance criteria

### Single deals

1. The binding starts a single deal from the seed of the cards, dealer, radelci, rules, level, temperature and a list of moves. An illegal move in the list is refused and nothing starts. Its snapshot restores to the same state. "Next deal" is refused.
2. While a single deal is open, finished or left, the stored unfinished session stays byte for byte the same.
3. After a reload a deal from a link and the daily deal go on where they were.

### Share a deal

4. The result sheet and the review have "Deli igro". It copies an address with the seed of the cards, dealer, radelci and rules, and uses the phone's share sheet where there is one. The address holds no move and no name.
5. Opening the address shows a sheet with the rules and the level, then deals exactly those cards to the same seats. A bad address shows one line and starts nothing.
6. A deal entered in the adviser has no button: its cards are not all known.

### Daily deal ("Igra dneva")

7. Home has the entry "Igra dneva" with the date. The same date gives the same cards, dealer, rules (Default) and level (Agent, Težko) on every device. The date is the local one.
8. A finished daily deal is shown with the user's entry, the agent's entry on the same cards and the note of reading 5. It is not dealt again that day.
9. The last seven days are listed: date, own entry, agent's entry, or "ni odigrana". A missed day can be played later.

### What if ("Kaj če")

10. In a finished deal, "Zakaj?" at one of the user's own decisions has "Igraj od tu". It opens a single deal at that decision, with every earlier move as it was.
11. At its end the sheet shows the entry then and now, and the note of reading 5. "Še enkrat" starts again from the same decision.
12. A deal entered in the adviser has no such button.

### Share the rules

13. "Pravila igre" shows the code of the rules in force. It holds a version, one letter per toggle and a check sign. Every rule set of the engine goes to a code and back unchanged (test over all presets and 1,000 random sets).
14. A typed or opened code (`#/pravila?koda=…`) shows the toggles that would change. Nothing changes before "Uporabi". A wrong code gives one line: unreadable, or from a newer version.

### Data

15. "Uvozi zapise" reads a file of "Izvozi zapise iger", says how many sessions are new, and adds only those. The same file twice adds nothing. A broken or foreign file changes nothing and gives one line.
16. "Izbriši vse podatke" asks first and names what goes: sessions, evenings, marks, settings. After it the app is as on the first start. The stored model and app files stay.

### All parts

17. Tests come before the code. Look tests as in spec 035, texts in `sl.ts`, all suites green, a separate review pass, CI green.

## Out of scope

- A ranking of players, a server, online play (T3).
- The adviser's evenings in the import (they are not in the export).

## Order

1 to 3, then 10 to 12, 4 to 6, 7 to 9, 13 and 14, 15 and 16.

## Results (2026-12-28, parallel session, claude-opus-5-6)

| Criterion | Result |
|---|---|
| 1 | `Session::single` and its snapshot, `engine-wasm/tests/single.rs` (12 tests). |
| 2, 3 | `stores/game.ts` keeps single deals under their own keys in IndexedDB; `tests/unit/single-store.test.ts`, `tests/e2e/single.spec.ts`. |
| 4 to 6 | `lib/single.ts`, `components/ShareButton.vue`, `views/SharedView.vue` (`#/deljena-igra?…`). |
| 7 to 9 | `daily_deal` in `engine-wasm/src/single.rs`, `stores/daily.ts`, `views/DailyView.vue` (`#/igra-dneva`). |
| 10 to 12 | `whatIfDeal` in `lib/single.ts`, `views/WhatIfView.vue`, `components/table/SingleEnd.vue`. |
| 13, 14 | `lib/rules-code.ts`, `components/RulesCode.vue`, on "Pravila igre". |
| 15, 16 | `lib/records.ts`, `lib/erase.ts`, `views/SettingsView.vue`. |
| 17 | Two review passes, their findings fixed. Suites: in `docs/progress.md`. |

As built, where the text left it open:

- The daily deal is a function of the date alone. A change of `daily_deal` or of the engine's shuffle would give two versions of the app two deals on one day.
- The agent plays its copy of the daily deal in the background, one move at a time, once the user has finished. Without the model the row says so.
- The code of the rules has one letter per toggle in the engine's order. A toggle that is added later raises the version.
- An imported session keeps its id. One that is already here is not replaced. An unfinished one comes in as closed, so the session under way on this device stays the only one to go on with.
