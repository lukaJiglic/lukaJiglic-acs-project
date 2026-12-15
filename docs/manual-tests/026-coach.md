# Manual test 026: coached play and the review on a phone

Spec 026, criterion 26 and goal G15. One coached deal and one review, on the reference phone (Honor 200, D66), from the Pages address. Write what you see in the last column. A step passes when "Expected" is what you saw.

Before the test: the app is deployed to `https://lukajiglic.github.io/lukaJiglic-acs-project/` (`app.yml` green on `main`). Open it once with a network connection, so that the new version and the model are stored.

## A. Start

| # | Step | Expected | Seen |
|---|------|----------|------|
| A1 | Open the app. Tap Učenje. | The hub with "Vodena igra" and "Pregledi". | |
| A2 | Tap Vodena igra. | One sentence, "Strogost" with blago, srednje, strogo (srednje is chosen), then the setup sheet of Igra. | |
| A3 | Choose "strogo". Tap Začni. | The table. The mark at the top says "Vodena". | |

## B. One coached deal

| # | Step | Expected | Seen |
|---|------|----------|------|
| B1 | Bid something you think is bad, for example "Solo brez" with a weak hand. | A white banner above your hand: what the agent would do, and your move with points or "skoraj nikoli ne izbere". Nothing was made. | |
| B2 | Tap Zakaj? | The explanation panel. Under "Več", your move has the word "tvoja" and the agent's the word "agent". | |
| B3 | Close it. Tap Vzemi nazaj. | The banner is gone. You can choose again. | |
| B4 | Tap Namig, then do what the agent would do. | The move is made at once. The strip says "✓ kot agent". | |
| B5 | Make another bad move. While the banner is open, close the app and open it again. Tap Nadaljuj. | The same decision is open, without the banner. Your move was not made. | |
| B6 | Make the bad move again. Tap Vseeno igraj. | The move is made without a second question. | |
| B7 | Play to the end. | The answer of the coach never takes more than a moment. | |

## C. The review

| # | Step | Expected | Seen |
|---|------|----------|------|
| C1 | Look at the result sheet. | "vodena igra · ustavljen: … · vzeto nazaj: …" and "Tvoje poteze" with the mistakes, the estimated loss and the rare moves. | |
| C2 | Tap the first line under "Ključni trenutki". | The section opens and the panel explains that decision. | |
| C3 | Open Štihi. | Each of your cards with a choice has a sign and a word, some with points. | |
| C4 | Back to Učenje, Pregledi. | The deal is in the list with its contract, result and mistakes. | |
| C5 | Tap it. | The same review opens. | |
| C6 | Do the numbers and the words sound right for the moves you made? | Your opinion, in one or two sentences. | |
