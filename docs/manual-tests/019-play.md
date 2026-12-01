# Manual test 019: Play on a phone

Spec 019, criterion 61 and goal G15. One session of three deals against the bots, on the reference phone (Honor 200, D66), from the Pages address. Write what you see in the last column. A step passes when "Expected" is what you saw.

Before the test: the app is deployed to `https://lukajiglic.github.io/lukaJiglic-acs-project/` (`app.yml` green on `main`). The phone has a network connection for part A.

## A. Open and install (online)

| # | Step | Expected | Seen |
|---|------|----------|------|
| A1 | Open the Pages address in Chrome on the phone. | Home: carbon band "Tarok trener", "na spletu", the intro sentence, tiles Učenje (kmalu), Igra, Svetovalec (kmalu), links Pravila (kmalu), Stopnje (kmalu), Nastavitve. Footer "aplikacija …", "pogon 0.4.0", "brez modela". No sideways scroll. | |
| A2 | Wait for the install hint, or open Chrome's menu, "Add to home screen" / "Install app". | The app installs with the two-card icon. | |
| A3 | Open the installed app from the home screen. | It opens standalone, portrait, without the browser bar. | |
| A4 | Open Nastavitve. Set speed "počasi", leave "Potrdi pred igranjem" on. Back. | The choices stay after closing and opening the app again. | |

## B. Start offline

| # | Step | Expected | Seen |
|---|------|----------|------|
| B1 | Close the app. Switch on airplane mode. Open the app. | Home opens; the mark says "brez povezave". | |
| B2 | Tap Igra. | The setup sheet: "Pravila" preselected, rules line "Default", "Začni". | |
| B3 | Tap Začni. | The table: you at the bottom, Levi, Zgornji, Desni; your 12 cards in two rows, taroks above, suits below. The strip says whose turn it is. | |

## C. Deal 1 (offline)

| # | Step | Expected | Seen |
|---|------|----------|------|
| C1 | Watch the bidding. | The bots bid one at a time with a pause; each bid shows as a bubble at its seat. Only legal bids are enabled for you. | |
| C2 | Bid or pass; play the deal through. Tap a card once, then again (or tap Igraj). | A first tap lifts the card; a second tap plays it. Illegal cards are dimmed and do not react. | |
| C3 | At the end of a trick (speed počasi). | The winning card is marked; the trick waits for a tap ("Tapni za naprej"). | |
| C4 | Tap "Zadnji štih" during play. | The last trick with its winner. | |
| C5 | Play to the end of the deal. | The result: contract, declarer, partner, card points, the lines of each seat and its entry; the session table below with one row. | |

## D. Reload and resume

| # | Step | Expected | Seen |
|---|------|----------|------|
| D1 | Tap "Naslednja igra". Play two or three cards of deal 2. | Deal 2 starts; the dealer is the next seat. | |
| D2 | Close the app fully (swipe it away). Open it again. | Home shows "Nadaljuj" with "Igra · igra 2 · …". | |
| D3 | Tap Nadaljuj. | The same table: the same cards, the same trick, the same score. The bots go on. | |

## E. Deal 3 and the end of the session

| # | Step | Expected | Seen |
|---|------|----------|------|
| E1 | Finish deal 2, tap "Naslednja igra", play deal 3 to the end. | Three rows in the session table; radelci as dots under the names, if any. | |
| E2 | Tap "Končaj sejo". | A question: "Končaj sejo? Neporabljeni radelci se štejejo po −70." | |
| E3 | Tap "Končaj". | The final table: a row "radelci −70" and the final totals. "Domov". | |
| E4 | Tap Domov. | Home without a "Nadaljuj" card. | |
| E5 | Switch off airplane mode. | The mark says "na spletu". | |

## Result

Date, phone, Android and Chrome versions, app version (footer), what failed and how.
