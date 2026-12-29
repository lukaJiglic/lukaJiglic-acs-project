# English texts of the lessons and the rule cards

**These are drafts, translated on 2026-12-28 from `028-texts.md` as it stood, before the user's corrections of the Slovenian texts** (spec 053, reading 4). After a correction there, correct the same line here.

The format and the keys are those of `028-texts.md`; only the text after the colon is English. After a change run, in cmd, from the project folder:

```
cd src\app
node scripts\lesson-texts.mjs
```

## Kartice

### klop

- naslov: Klop
- stavek 1: In klop everybody plays alone and tries to take as few points as possible, but you must beat the highest card on the table if you can.
- stavek 2 [S28=a]: A player with more than 35 points writes −70, a player without a trick writes +70, and the others then write 0.
- stavek 2 [S28=b]: A player with 35 points or more writes −70, a player without a trick writes +70, and the others then write 0.
- stavek 3 [S25=a]: If there is no such player, each writes their own points as a minus, rounded to 5.
- stavek 3 [S25=b]: If there is no such player, each writes their own points as a minus.

### berac

- naslov: Berač
- stavek 1: The declarer plays alone against three, without the talon, and must not take a single trick.
- stavek 2: As in klop, everybody must beat the highest card on the table if they can.
- stavek 3 [S6=a]: Berač is worth 70 points and odprti berač 90: in it the declarer shows their cards after the first trick.
- stavek 3 [S6=b]: Berač is worth 70 points; when the declarer takes a trick, the game is lost and over.

### kralj-v-talonu

- naslov: Called king in the talon
- stavek 1: If the called king lies in the talon, the declarer plays alone against three.
- stavek 2: If the declarer takes the packet with the king and later takes a trick with this king, the rest of the talon is theirs too.
- stavek 3: If the declarer takes another packet, the king goes to the opponents.

### ostanek-talona

- naslov: The rest of the talon
- stavek 1: The cards the declarer leaves in the talon go to the opponents, with their points.
- stavek 2: They also count for the opponents' trula and their kings.
- stavek 3 [S29=a]: If the mond is among them, the declarer writes −20 points, as if it had been lost in a trick.
- stavek 3 [S29=b]: If the mond is among them, the declarer writes −21 points, as if it had been lost in a trick.

### kontra

- naslov: Kontra
- stavek 1: Kontra doubles the game with its difference, or a single announcement; the other side says it.
- stavek 2 [S18=a]: Then the sides take turns: re means ×4, sub ×8, mort ×16.
- stavek 2 [S18=b]: The other side can answer with re, which means ×4; it goes no higher.
- stavek 3: Kontra does not multiply silent bonuses or a lost mond.

### trula-v-stihu

- naslov: Trula in one trick
- stavek 1: Škis, mond and pagat are the trula.
- stavek 2 [S40=a]: If all three fall in one trick, the pagat takes it, but only when it falls after the škis and after the mond.
- stavek 2 [S40=b]: If all three fall in one trick, the pagat takes it, in any order.
- stavek 3 [S40=a]: If the pagat falls earlier, the škis takes the trick.
- stavek 3 [S40=b]: In every other trick the pagat is the lowest tarok and the škis the highest.

### mondfang

- naslov: Lost mond (mondfang)
- stavek 1 [S29=a]: If škis and mond fall in the same trick, the player of the mond writes −20 points.
- stavek 1 [S29=b]: If škis and mond fall in the same trick, the player of the mond writes −21 points.
- stavek 2 [S22=a]: This also holds when the partner's škis takes it, or when the pagat takes the trick with the trula.
- stavek 2 [S22=b]: This also holds when the partner's škis takes it, but not when the pagat takes the trick with the trula.
- stavek 3: Kontra and radelc do not double this penalty, and klop, berač and valat do not have it at all.

### kralj-ultimo

- naslov: Kralj ultimo
- stavek 1: Kralj ultimo is a bonus for the called king in the last trick: the declarer's side wins it by taking this trick, else it loses it.
- stavek 2 [S15=a]: Silent it is worth 10 points, announced 20.
- stavek 2 [S15=b]: Silent it is worth 10 points, announced 20; if the declarer holds the king, 25 and 50.
- stavek 3: Only the holder of the called king can announce it; if the king falls earlier, the announcement is lost.

### pagat-ultimo

- naslov: Pagat ultimo
- stavek 1: Pagat ultimo is a bonus for the pagat in the last trick: silent it is worth 25 points, announced 50.
- stavek 2: It is made if the side that played the pagat takes this trick, else the points are taken off.
- stavek 3 [S41=a]: The declarer's side writes the points: what the opponents win is a minus for it, what they lose a plus.
- stavek 3 [S41=b]: Only the player of the pagat writes the points.

### valat

- naslov: Valat
- stavek 1: Valat means that one side takes all twelve tricks.
- stavek 2: Silent it is worth 250 points, announced or bid 500.
- stavek 3: With a valat no other points count; only a silent or an announced one still has a lost mond written.

### radelc

- naslov: Radelc
- stavek 1 [S32=a]: After klop, after the contracts from berač up and after every valat all four players get a radelc.
- stavek 1 [S32=b]: After every klop all four players get a radelc.
- stavek 1 [S32=c]: These rules have no radelci.
- stavek 2 [S32=ab]: A declarer with a radelc writes double points, and so does the partner; only a lost mond is not doubled.
- stavek 2 [S32=c]: You can switch them on in the rules of play, in the row "Radelci".
- stavek 3 [S32=ab, S33=a]: A win cancels one radelc, and each unused one costs 70 points at the end of the session.
- stavek 3 [S32=ab, S33=b]: Every such deal cancels one radelc, and each unused one costs 70 points at the end of the session.
- stavek 3 [S32=c]: —

## Lekcije

### stetje-tarokov

- naslov: Counting taroks
- opis: How many taroks are still out, and what this tells you.
- vprašanje 1: How many taroks are still out? There are 22 in all; take off your own, the played ones, the discarded ones and those left in the talon.
- odgovor 1: Out are the taroks that the others hold in their hands.
- vprašanje 2: You lead. What do you play when two more taroks are out?
- odgovor 2: Tarok XVI is now the highest, so it takes the trick and draws a tarok from every hand that still has one.
- vprašanje 3: A new deal: only one tarok is still out, and you have two cards left. Which one do you lead?
- odgovor 3: Nobody has clubs any more, so the last tarok must fall on your nine of clubs, and your tarok stays for the last trick.
- vprašanje 4: One more deal. How many taroks are out now?
- odgovor 4: When none is out, nobody can take your tarok.
- vprašanje 5: You still hold the pagat and the eight of spades. What do you lead?
- odgovor 5: No tarok is out, so the pagat is sure to take the last trick: that is pagat ultimo.
- poanta: Count the taroks from the first trick on. When you know how many and which ones are still out, you also know when your tarok holds.

### kje-je-kralj

- naslov: Where is the king?
- opis: Who plays with whom, before the called king shows itself.
- vprašanje 1: You are the declarer and the called king is the king of hearts. Left played a tarok on your heart earlier; what do you lead now?
- odgovor 1: Left has no hearts, and so not the king; a new trick in hearts shows which of the other two is your partner.
- vprašanje 2: A new deal, now you play against the declarer. Top called the king of spades, which has not fallen yet; what do you lead?
- odgovor 2: If you lead spades, the called king can take the trick for the declarer's side.
- vprašanje 3: A new deal: Left called the king of spades, but Top played a tarok on spades earlier. Right is winning the trick now; what do you play?
- odgovor 3: Top has no spades, so the king is with Right, or the declarer Left holds it: give this trick a card without value.
- vprašanje 4: Right is taking the trick with the mond, and nobody plays after you. Which diamond do you play?
- odgovor 4: Right can be the declarer's partner, so neither the queen nor the jack belongs in this trick.
- poanta: A player who puts a tarok on the called suit does not have the king. Give points to a trick only when you know that your side takes it.

### varovanje-monda

- naslov: Guarding the mond
- opis: When the mond waits and when you can play it.
- vprašanje 1: You hold the mond, and the škis is still out. You lead; what do you play?
- odgovor 1: If you lead the mond, the škis can still take it, and a lost mond costs 20 points.
- vprašanje 2: Right led tarok II, and two more play after you. Which tarok do you play?
- odgovor 2: The škis can fall after you, so the mond waits.
- vprašanje 3: The other three have played, and the škis is not on the table. Which tarok do you play?
- odgovor 3: The škis can no longer fall in this trick, so the mond is safe here and the trick is yours.
- vprašanje 4: A new deal: XX and the mond are left in your hand, and the škis is still out. What do you lead?
- odgovor 4: If the škis falls on the XX, the mond is safe in the last trick.
- poanta: The mond is safe when nobody plays after you in the trick and the škis is not on the table. As long as the škis is out, do not lead the mond.

### pagat-ultimo

- naslov: Pagat ultimo
- opis: When to announce it, how to defend it and how to stop it.
- vprašanje 1: You are the declarer. You hold the pagat and seven more taroks, and twelve are out. Do you announce pagat ultimo?
- odgovor 1: As a rule the pagat takes the last trick only if nobody else has a tarok left by then. If an announced one fails, you lose 50 points.
- vprašanje 2: A new deal: now you have nine taroks, among them XX, XVIII and XVII. What do you announce?
- odgovor 2: For pagat ultimo you need enough taroks to keep the pagat to the end, and a few high ones that take the other taroks.
- vprašanje 3: The same deal, the last trick but one. No tarok is out any more, and you have the pagat and the king of clubs left. What do you lead?
- odgovor 3: The pagat must wait for the last trick. There nobody can take it, because no taroks are out.
- vprašanje 4: A new deal: Left announced pagat ultimo and has already played a tarok on hearts. What do you lead to try to stop it?
- odgovor 4: Left has no hearts, so your queen costs them one more tarok. If their others run out before the last trick, the pagat must fall too early.
- poanta: For pagat ultimo count your taroks and those that are out. Try to stop an opponent's with a suit they do not have: they must spend taroks on it.

### klicana-barva

- naslov: The called suit
- opis: What to lead when you play against the declarer and their partner.
- vprašanje 1: Top called the king of spades, which has not fallen yet. In clubs the king and the queen are gone; what do you lead?
- odgovor 1: If you lead spades, the called king can take the trick for the declarer's side. The king of clubs has already fallen.
- vprašanje 2: You lead again, and the king of spades has still not fallen. What do you lead now?
- odgovor 2: Nobody has clubs any more: whoever still has a tarok must put it on your knight. The nine of spades could be taken by the called king.
- vprašanje 3: A new deal: Right called the king of hearts and has already played a tarok on spades. What do you lead?
- odgovor 3: Right has no spades, so they must put a tarok on your ten if they still have one. The knight of hearts could be taken by the called king.
- vprašanje 4: The last deal: Top called the king of hearts, and only the king and your knight are left in hearts. What do you lead?
- odgovor 4: Now it is different: whoever has the king of hearts must play it to this trick.
- poanta: Against the declarer do not lead the called suit, unless only the king is left in it. Lead a suit whose high cards have fallen, or one the declarer does not have.

### klop

- naslov: Klop
- opis: How to avoid tricks, and when to get rid of a high card.
- vprašanje 1: In klop everybody plays alone and wants no tricks. Right led the nine of spades, and you must play a higher spade; which one?
- odgovor 1: In klop you must beat a card if you can. The jack is enough; if the trick stays with you, your king is not in it.
- vprašanje 2: A new deal: you have no diamonds, so you must play a tarok, and nobody plays after you. Which one do you play?
- odgovor 2: The trick is yours with any tarok. So get rid of a high one now, and keep the low one for the tricks you do not want.
- vprašanje 3: A new deal: Right led tarok VI, and two more play after you. Which tarok do you play?
- odgovor 3: Somebody can still beat XIII, but with the škis the trick almost surely stays with you.
- vprašanje 4: The last deal: only the taroks IV and VI are still out, and you lead. What do you play?
- odgovor 4: Both of them beat the III, and neither beats the XIV.
- poanta: If somebody can still take the trick, play the lowest card that will do. If the trick is surely yours, get rid of a high one.
