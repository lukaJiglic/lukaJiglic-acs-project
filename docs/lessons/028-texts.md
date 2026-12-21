# Besedila lekcij in kartic s pravili

**To so osnutki. Popravi jih kar v tej datoteki.** Aplikacija pokaže natanko to, kar piše tukaj.

Kako popravljaš:

- Vsako besedilo je v vrstici, ki se začne s pomišljajem: `- ključ: besedilo`. Popravi samo besedilo za dvopičjem. Ključ pusti pri miru.
- Oklepaj za ključem pove, pri katerih pravilih stavek velja. `[S28=b]` pomeni: ko je pravilo S28 na črki b. `[S32=ab]` pomeni: na črki a ali b.
- Vrstica `> Preveri:` pove, kaj je na kartici izpuščeno ali pri čem sem v dvomih. Odloči ti; vrstico lahko pobrišeš.
- Kaj pomenijo črke, piše v vrstici, ki se začne z `>`. Te vrstice so samo razlaga in ne pridejo v aplikacijo.
- Besedilo `—` pomeni, da tam ni stavka.
- Kartica ima dva ali tri kratke stavke.

Po popravku zaženi v oknu cmd, iz mape projekta:

```
cd src\app
node scripts\lesson-texts.mjs
```

## Kartice

### klop

> Preveri: kartica ne omenja pagata, kart talona, ki pridejo k štihom, in +140 za igralca z radelcem brez štiha.

> S28, kdaj je igralec poln: a = več kot 35 točk, b = 35 točk ali več.
> S25, zaokroževanje: a = na 5, b = točno.

- naslov: Klop
- stavek 1: V klopu igra vsak zase in skuša dobiti čim manj točk, najvišjo karto na mizi pa mora pobiti, če le more.
- stavek 2 [S28=a]: Kdor zbere več kot 35 točk, zapiše −70, kdor ne pobere nobenega štiha, zapiše +70, drugi takrat 0.
- stavek 2 [S28=b]: Kdor zbere 35 točk ali več, zapiše −70, kdor ne pobere nobenega štiha, zapiše +70, drugi takrat 0.
- stavek 3 [S25=a]: Če takega igralca ni, vsak zapiše minus svoje točke, zaokrožene na 5.
- stavek 3 [S25=b]: Če takega igralca ni, vsak zapiše minus svoje točke.

### berac

> S6, odprti berač in barvni valat: a = vključeno, b = izključeno.

- naslov: Berač
- stavek 1: Igralec igra sam proti trem, brez talona, in ne sme pobrati nobenega štiha.
- stavek 2: Kot v klopu mora vsak pobiti najvišjo karto na mizi, če le more.
- stavek 3 [S6=a]: Berač velja 70 točk, odprti berač pa 90: pri njem igralec po prvem štihu odkrije svoje karte.
- stavek 3 [S6=b]: Berač velja 70 točk; ko igralec pobere štih, je igra izgubljena in končana.

### kralj-v-talonu

> Preveri: kartica ne omenja, da igralec dobi preostanek talona tudi, če pobere vseh dvanajst štihov.

- naslov: Klicani kralj v talonu
- stavek 1: Če je klicani kralj v talonu, igra igralec sam proti trem.
- stavek 2: Če vzame kupček s kraljem in pozneje s tem kraljem pobere štih, dobi še preostale karte talona.
- stavek 3: Če vzame drug kupček, gre kralj nasprotnikom.

### ostanek-talona

> Preveri: izjemi sta štih s kraljem iz talona in vseh dvanajst štihov; takrat ostanek dobi igralec.

> S29, izgubljeni mond: a = −20, b = −21.

- naslov: Ostanek talona
- stavek 1: Karte, ki jih igralec pusti v talonu, dobijo nasprotniki skupaj s točkami.
- stavek 2: Štejejo tudi za njihovo trulo in njihove kralje.
- stavek 3 [S29=a]: Če je med njimi mond, igralec zapiše −20 točk, kot da bi ga izgubil v štihu.
- stavek 3 [S29=b]: Če je med njimi mond, igralec zapiše −21 točk, kot da bi ga izgubil v štihu.

### kontra

> Preveri: je »igro z razliko vred« prav povedano?

> S18, stopnje kontre: a = štiri, do ×16, b = dve, do ×4.

- naslov: Kontra
- stavek 1: Kontra podvoji igro z razliko vred ali posamezno napoved; reče jo nasprotna stran.
- stavek 2 [S18=a]: Strani se potem izmenjujeta: re pomeni ×4, sub ×8, mort ×16.
- stavek 2 [S18=b]: Druga stran lahko odgovori z re, kar pomeni ×4, višje pa ne gre.
- stavek 3: Tihih bonusov in izgubljenega monda kontra ne množi.

### trula-v-stihu

> S40, kdaj pagat pobere štih s škisom in mondom: a = samo, če pade za obema, b = v vsakem vrstnem redu.

- naslov: Trula v enem štihu
- stavek 1: Škis, mond in pagat so trula.
- stavek 2 [S40=a]: Če padejo v isti štih, ga pobere pagat, vendar samo, če pade za škisom in za mondom.
- stavek 2 [S40=b]: Če padejo v isti štih, ga pobere pagat, v katerem koli vrstnem redu.
- stavek 3 [S40=a]: Če pagat pade prej, štih pobere škis.
- stavek 3 [S40=b]: V vseh drugih štihih je pagat najnižji tarok, škis pa najvišji.

### mondfang

> Preveri: kako ti rečeš: »izgubljeni mond« ali »mondfang«?

> S29, izgubljeni mond: a = −20, b = −21.
> S22, mond v štihu s trulo, ki ga pobere pagat: a = kazen velja, b = kazni ni.

- naslov: Izgubljeni mond (mondfang)
- stavek 1 [S29=a]: Če sta v istem štihu škis in mond, zapiše −20 točk, kdor je igral monda.
- stavek 1 [S29=b]: Če sta v istem štihu škis in mond, zapiše −21 točk, kdor je igral monda.
- stavek 2 [S22=a]: To velja tudi, če ga vzame partnerjev škis ali če štih s trulo pobere pagat.
- stavek 2 [S22=b]: To velja tudi, če ga vzame partnerjev škis, ne pa, če štih s trulo pobere pagat.
- stavek 3: Kontra in radelc te kazni ne podvojita, v klopu ter v igrah berač in valat pa je sploh ni.

### kralj-ultimo

> S15, vrednost: a = 10 tihi in 20 napovedani, b = enako, a 25 in 50, če ima klicanega kralja igralec sam.

- naslov: Kralj ultimo
- stavek 1: Kralj ultimo je bonus za klicanega kralja v zadnjem štihu: igralčeva stran ga dobi, če ta štih pobere, sicer ga izgubi.
- stavek 2 [S15=a]: Tihi velja 10 točk, napovedani 20.
- stavek 2 [S15=b]: Tihi velja 10 točk, napovedani 20, če ima kralja igralec sam, pa 25 in 50.
- stavek 3: Napove ga lahko samo, kdor ima klicanega kralja; če kralj pade prej, je napoved izgubljena.

### pagat-ultimo

> Preveri: stavek 3 pri S41=a je težko berljiv.

> S41, kdo zapiše pagat ultimo: a = vsa igralčeva stran, b = samo, kdor ga je igral.

- naslov: Pagat ultimo
- stavek 1: Pagat ultimo je bonus za pagata v zadnjem štihu: tihi velja 25 točk, napovedani 50.
- stavek 2: Uspe, če ta štih pobere stran, ki je pagata igrala, sicer se točke odštejejo.
- stavek 3 [S41=a]: Točke zapiše igralčeva stran: kar dobijo nasprotniki, je zanjo minus, kar izgubijo, pa plus.
- stavek 3 [S41=b]: Točke zapiše samo tisti, ki je pagata igral.

### valat

> Preveri: kartica ne omenja barvnega valata (125 točk).

- naslov: Valat
- stavek 1: Valat pomeni, da ena stran pobere vseh dvanajst štihov.
- stavek 2: Tihi velja 250 točk, napovedani ali licitirani 500.
- stavek 3: Ob valatu se druge točke ne štejejo; le pri tihem in napovedanem se zapiše še izgubljeni mond.

### radelc

> Preveri: kartica ne pove, da v eni igri šteje samo en radelc.

> S32, kdaj vsi dobijo radelc: a = klop, berač in višje, vsak valat, b = samo klop, c = brez radelcev.
> S33, kdaj se radelc izbriše: a = samo ob zmagi, b = po naslednji igri.

- naslov: Radelc
- stavek 1 [S32=a]: Po klopu, po igrah od berača navzgor in po vsakem valatu dobijo vsi štirje radelc.
- stavek 1 [S32=b]: Po vsakem klopu dobijo vsi štirje radelc.
- stavek 1 [S32=c]: Po teh pravilih radelcev ni.
- stavek 2 [S32=ab]: Kdor ima radelc in igra svojo igro, piše dvojne točke, z njim tudi partner; le izgubljeni mond se ne podvoji.
- stavek 2 [S32=c]: Vklopiš jih v pravilih igre, v vrstici »Radelci«.
- stavek 3 [S32=ab, S33=a]: Zmaga izbriše en radelc, vsak neporabljen pa ob koncu seje stane 70 točk.
- stavek 3 [S32=ab, S33=b]: Vsaka taka igra izbriše en radelc, vsak neporabljen pa ob koncu seje stane 70 točk.
- stavek 3 [S32=c]: —

## Lekcije

### stetje-tarokov

> Koraka 1 in 2: ti si igralec, v roki imaš I, XVI, srčno damo, križevo 8 in križevo damo. Zunaj sta 2 taroka, vsi od XVII navzgor so že padli. Agent igra XVI.
> Korak 3: ti si igralec, v roki imaš IX in križevo 9. Zunaj je 1 tarok, drugih križev ni več. Agent igra križevo 9.
> Koraka 4 in 5: ti si igralec, v roki imaš pagata in pikovo 8. Zunaj ni več nobenega taroka. Agent igra pikovo 8.

- naslov: Štetje tarokov
- opis: Koliko tarokov je še zunaj in kaj ti to pove.
- vprašanje 1: Koliko tarokov je še zunaj? Vseh je 22; odštej svoje, odigrane, založene in tiste, ki so ostali v talonu.
- odgovor 1: Zunaj so taroki, ki jih imajo v rokah drugi.
- vprašanje 2: Začneš ti. Kaj igraš, ko sta zunaj še dva taroka?
- odgovor 2: Tarok XVI je zdaj najvišji, zato pobere štih in izvabi tarok iz vsake roke, ki ga še ima.
- vprašanje 3: Nova igra: zunaj je samo še en tarok, tebi pa sta ostali dve karti. S katero začneš?
- odgovor 3: Križa nima nihče več, zato mora zadnji tarok pasti na tvojo križevo devetko, tvoj tarok pa ostane za zadnji štih.
- vprašanje 4: Še ena igra. Koliko tarokov je zunaj zdaj?
- odgovor 4: Ko zunaj ni nobenega, tvojega taroka ne more pobrati nihče.
- vprašanje 5: V roki imaš še pagata in pikovo osmico. S čim začneš?
- odgovor 5: Zunaj ni nobenega taroka, zato pagat v zadnjem štihu gotovo pobere: to je pagat ultimo.
- poanta: Štej taroke od prvega štiha naprej. Ko veš, koliko in kateri so še zunaj, veš tudi, kdaj tvoj tarok drži.

### kje-je-kralj

> Korak 1: ti si igralec in si klical srčnega kralja. Na tvojo srčno damo je Levi prej dal tarok. Agent igra srčnega fanta.
> Korak 2: igralec je Zgornji, klical je pikovega kralja. Agent igra križevega kralja, ne pikove 9.
> Koraka 3 in 4: igralec je Levi, klical je pikovega kralja. Na pik je Zgornji prej dal tarok. Agent da pikovo 8 in potem karo 1, ne karo dame.

- naslov: Kje je kralj?
- opis: Kdo igra s kom, preden se klicani kralj pokaže.
- vprašanje 1: Igraš ti, klicani kralj je srčni. Na tvoje srce je Levi prej dal tarok; s čim začneš zdaj?
- odgovor 1: Levi nima srca, torej nima kralja; nov srčni štih pokaže, kateri od drugih dveh je tvoj partner.
- vprašanje 2: Nova igra, zdaj igraš proti igralcu. Zgornji je klical pikovega kralja, ki ga še ni bilo; s čim začneš?
- odgovor 2: Če začneš s pikom, lahko štih pobere klicani kralj za igralčevo stran.
- vprašanje 3: Nova igra: Levi je klical pikovega kralja, na pik pa je Zgornji prej dal tarok. Štih zdaj vodi Desni; kaj daš?
- odgovor 3: Zgornji nima pika, zato je kralj pri Desnem ali pri Leviju samem: temu štihu daj karto brez vrednosti.
- vprašanje 4: Štih pobira Desni z mondom, za tabo ne igra nihče več. Kateri karo daš?
- odgovor 4: Desni je lahko igralčev partner, zato v ta štih ne spadata ne dama ne fant.
- poanta: Kdor na klicano barvo da tarok, kralja nima. Točke dajaj v štih šele, ko veš, da ga pobira tvoja stran.

### varovanje-monda

> Koraki 1, 2 in 3: ti si igralec z mondom, škis je zunaj. Najprej začneš (agent: pikova 9), nato si drugi v štihu z II (agent: IV), v 10. štihu si zadnji in škisa ni na mizi (agent: mond).
> Korak 4: ostala sta ti XX in mond, zunaj sta še 2 taroka in eden je škis. Agent začne z XX.

- naslov: Varovanje monda
- opis: Kdaj mond počaka in kdaj ga lahko igraš.
- vprašanje 1: V roki imaš monda, škis pa je še zunaj. Začneš ti; s čim?
- odgovor 1: Če začneš z mondom, ga lahko škis še pobere, izgubljeni mond pa stane 20 točk.
- vprašanje 2: Desni je začel s tarokom II, za tabo pa igrata še dva. Kateri tarok daš?
- odgovor 2: Za tabo lahko pade škis, zato mond počaka.
- vprašanje 3: Drugi trije so že igrali in škisa na mizi ni. Kateri tarok daš?
- odgovor 3: Škis v tem štihu ne more več pasti, zato je mond tu varen in štih je tvoj.
- vprašanje 4: Nova igra: ostala sta ti XX in mond, škis pa je še zunaj. S čim začneš?
- odgovor 4: Če škis pade na XX, je mond v zadnjem štihu varen.
- poanta: Mond je varen, ko za tabo v štihu ne igra nihče več in škisa ni na mizi. Dokler je škis zunaj, z mondom ne začenjaj.
