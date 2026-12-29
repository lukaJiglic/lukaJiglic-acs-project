# Demo, 10 minutes (D83)

Demo Day, 2027-01-11. The phone in hand; the laptop is the fallback. Seeds: **92** for play, **18** for coached play.

The addresses work once this version is on Pages.

The app also speaks English: open `https://lukajiglic.github.io/lukaJiglic-acs-project/?jezik=en` once, or choose it in Nastavitve. The buttons are named here in Slovenian.

The seeds fit `tarok-c6` (D350). They were picked again for it on 2026-12-22. **After the final agent is in the app, pick them again** (`docs/final-agent.md`, step 5; the network may choose differently).

## The evening before (D296)

1. Open `https://lukajiglic.github.io/lukaJiglic-acs-project/` on the phone and on the laptop.
2. Wait until the line at the bottom names the model. The app is then stored.
3. Play one whole deal against "Agent", step "Težko".
4. Turn Wi-Fi off and open the app again. It must start.
5. Turn on "do not disturb". Charge the phone.
6. Rehearse the parts below once, with a clock.

## 1. Intro (1 minute)

Screen: the home screen.

Say:

- Tarok is played at the table. Nobody explains why a move was good.
- A network learned tarok by playing against itself, on one PC.
- The app plays against you, teaches you and advises you at a real table.
- Every explanation is a fixed sentence with the model's numbers. No language model writes it.

## 2. Play with explanations (3 minutes)

Address: `#/igra?seme=92`. Step "Težko", then "Začni".

1. At your bid, tap "Namig". The agent says "Ena". Say: the agent's move and the expected result of the deal.
2. Tap "Več". Say: these are the cards the choice depends on. The app removes one card and asks the network again.
3. Show the list of the other moves with their shares.
4. Follow the hint through the king call, the talon and the discard.
5. At the first card, tap "Namig" again. Say: here the app deals the hidden cards again many times, takes 128 deals that fit what the network guesses, and plays each card to the end.
6. Play one or two tricks.

A scan on the PC found this deal: following every hint declares "Ena" with a called partner and wins. The browser test checks only the first hint. Rehearse the whole deal.

## 3. Coached play and the counterfactual (2 minutes)

Address: `#/vodena-igra?seme=18`. Step "Težko", then "Začni".

1. At your bid the agent would say "Solo tri". Choose "Naprej". The agent stops you.
2. Tap "Zakaj?" in the box. Show your move against the agent's.
3. Show the sentence "Če bi namesto karte škis imel tarok XVI, …". Say: the app swapped one card until the agent chose your move, and checked it.
4. Tap "Vzemi nazaj" and play the agent's move.

## 4. Adviser at a real table (2 minutes)

Screen: home, "Svetovalec".

1. Before the talk, take 12 cards from a real deck. Keep them in your pocket.
2. Enter the 12 cards.
3. Enter the bids before yours, then pick your own bid before the agent shows its.
4. Say: it sees only your cards and what was played.

## 5. Numbers (2 minutes)

On the laptop:

- `docs/goals.md`: the 19 goals, what was met and what was not.
- The Actions page of the repository: CI is green.
- The commit history: each commit names the tool and the model.
- `docs/planning/decisions.md`: every decision, and who made it.
- `docs/planning/ai-log.md`: one row per session.

## If something fails

- No network: the app works offline once it was stored.
- The phone fails: the same addresses on the laptop, full screen (F11), zoom 100 %.
- The model does not load: play the level "Pravila" and show a finished deal's review.
- All fails: the screenshots in `docs/design/`.
