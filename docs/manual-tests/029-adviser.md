# Manual test 029: the adviser at a real table

Spec 029, criterion 17 and goal G16. One real deal with cards and four people, on the reference phone (Honor 200, D66), from the Pages address. Write what you see in the last column. A step passes when "Expected" is what you saw.

Before the test: the app is deployed to `https://lukajiglic.github.io/lukaJiglic-acs-project/` (`app.yml` green on `main`). Open it once with a network connection, so that the new version and the model are stored. Have a watch ready: G16 allows at most 6 minutes of entry in one deal.

No four people at hand? Deal four hands face down and play them all yourself. Write that in the first row.

## A. Setup

| # | Step | Expected | Seen |
|---|------|----------|------|
| A1 | Open the app. Tap Svetovalec. | The page asks who dealt, the names and the radelci. | |
| A2 | Choose the dealer. Write one name. Tap Začni vnos. | All 54 cards on one screen. | |
| A3 | Tap your 12 cards. Tap Potrdi. Start the watch. | The count goes to 12 / 12. Then the first question of the bidding. | |

## B. The deal

| # | Step | Expected | Seen |
|---|------|----------|------|
| B1 | Enter each bid as it is said. | One tap per bid. The question names the next seat, with the name you wrote. | |
| B2 | At your turn, tap what you would do. | "✓ kot agent", or a white box with the agent's move and yours. | |
| B3 | When the box is open, tap Zakaj?, close it, then tap what you really did. | The panel explains. The entry goes on only after the last tap. | |
| B4 | Enter the talon, the packet and the announcements. | A seat that announces nothing is one tap. | |
| B5 | Play. Enter each card. | Cards that cannot be there are dimmed. The grid shows the suit that was led. | |
| B6 | Once, tap a dimmed card on purpose. | The app says why and names the entry it does not fit. Nothing was entered. | |
| B7 | Once, enter a wrong card, then tap Razveljavi. | The entry is gone. The same question is back. | |
| B8 | Once, close the app and open it again. Tap Svetovalec. | The same question. Nothing is lost. | |

## C. After the deal

| # | Step | Expected | Seen |
|---|------|----------|------|
| C1 | Enter the last card. Stop the watch. | The result and the score of each seat. | |
| C2 | Count the score by hand. | The same numbers. | |
| C3 | Write down the time of the watch. | At most 6 minutes of entry. Take off the time people were thinking, as far as you can tell. | |
| C4 | Look at Tvoje poteze and open Štihi. | Grades on your moves only. All 48 cards. | |
| C5 | Tap Nova igra. | The dealer moved by one seat. The radelci are kept. | |
| C6 | Open the menu, tap Končaj sejo, then yes. | The final table of the evening. | |
| C7 | Učenje, Pregledi. | The deal is in the list, marked Svetovalec. | |
| C8 | Was anything too slow or unclear at the table? | Your opinion, in one or two sentences. | |
