# Games of people against the agent (G18)

The goal: at least 30 deals against the agent, by at least 2 people, with their results and what they say about it (D363). For example 15 deals each. Deals already played against the agent count too, if they are still on the phone.

Collect them before the final agent comes into the app (5 to 7 January). A new agent closes a session that is under way: the finished deals stay, the deal on the table is lost, and the numbers of two agents do not add up.

## What each person does

Send this to the second person:

> 1. Odpri <https://lukajiglic.github.io/lukaJiglic-acs-project/> v Chromu ali Safariju. Vedno v istem brskalniku in ne v zasebnem oknu.
> 2. Tapni **Igra**. Počakaj, da se agent naloži in je izbran **Agent**, težavnost **Težko**. Ob prvem obisku to lahko traja do ene minute. Pravila pusti na **Default**. Nato tapni **Začni**.
> 3. Odigraj vsaj 15 iger, brez gumba **Namig**. Lahko v več delih: na začetni strani tapni **Nadaljuj**.
> 4. Po vsakem igranju odpri **Nastavitve** in tapni **Izvozi zapise iger**. Pod gumbom piše, koliko sej je izvoženih. Zadnja datoteka vsebuje vse igre.
> 5. Zadnjo datoteko pošlji meni in odgovori na dve vprašanji: Katera poteza agenta se ti je zdela čudna ali slaba? Kaj te je v aplikaciji zmotilo?
>
> V datoteki so karte, poteze in čas shranjevanja, imena ni. Javno objavljeni bodo samo število iger in povprečne točke za osebo A in osebo B ter povzetek odgovorov.
>
> Ne briši podatkov brskalnika, dokler datoteke ne pošlješ. Igre so shranjene samo na tvoji napravi.

## What the user does

1. Put the files, one per person, into the folder `project` of the repository. Git does not track that folder. Do not put them anywhere else in the repository: it is public.
2. From the root of the repository, in cmd:

```
python tools\human_games.py project\A.json project\B.json --out docs\eval\people.json
```

It prints the number of deals, and the points per deal with their standard error, for each person and together. `docs\eval\people.json` holds no name. The numbers go into the row G18 of `docs\goals.md` and into the results of the report, the answers in one or two sentences beside them.

## What counts

- Finished deals at the level "Agent". The points are the person's own less the mean of the three agents.
- The number for the report is the group of the released agent at "Težko" (T = 0), Default rules, without help. Other steps, rules, agents, and deals with "Namig" or the coach count for the 30 and stand in lines of their own.
- Not counted: deals from a link, and deals whose cards were on the table before.
- Radelci are carried from deal to deal, as at a real table. The -70 for a radelc left at the end is not in the numbers.
- 30 deals say little about strength: a few points per deal are lost in the luck of the cards. The report gives the number as an anecdote.
