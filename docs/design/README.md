# App redesign: research and four templates (2026-12-09)

The user found the app's design "not as expected" and asked for research, a few entirely new designs, and no giveaways of AI design. This file holds the research and the four templates. The user picks one; the pick becomes a decision and a spec.

Open the templates with a local server (any folder server works):

```
cd docs\design
python -m http.server 5180
```

Then open `http://localhost:5180/` in a browser.

## 1. How the design work was done

1. Looked at the current app (Home, the level picker, bidding) in the browser.
2. Collected the common tells of generated design (section 2).
3. Took the visual material from tarok itself: the squared notebook the score is kept in, the card table, the printed tarok pack, Slovenian graphic design. Each template starts from one of these.
4. For each, set a small token set: 4 to 6 named colours, one or two typefaces, one layout idea, one memorable element.
5. Checked each plan against the tell list before building, and again on screenshots after.
6. Built two screens per template with real content: Home and a trick in play (Desni plays tri with the heart king; you must follow clubs; the agent suggests 8 ♣ at 71 %).

## 2. What reads as AI-made design

Sources are design blogs and practitioner write-ups, not measurements. Treat them as heuristics.

| Tell | Where it was named |
|---|---|
| Blue-to-purple or indigo gradients; Tailwind's default indigo | [925studios](https://www.925studios.co/blog/ai-slop-design-tells), [utsubo](https://www.utsubo.com/blog/built-with-ai-trust-signals-2026) |
| Inter or another system sans everywhere; the default type scale 12/14/16/18/24/30/36/48 | [925studios](https://www.925studios.co/blog/ai-slop-design-tells), [21st.dev](https://21st.dev/blog/website-not-look-ai-generated) |
| A centred hero, then three equal cards; glassmorphism; emoji as icons; 3D blobs | [uxplanet](https://uxplanet.org/how-to-spot-ai-generated-design-697aaabe76c8), [Laith0003 ban list](https://github.com/Laith0003/ux-skill/wiki/Anti-AI-slop-ban-list.md) |
| Everything in identical rounded cards with the same soft grey shadow | [Laith0003](https://github.com/Laith0003/ux-skill/wiki/How-to-detect-AI-slop-in-your-design) |
| Copy that would fit any product ("Unlock your potential") | [utsubo](https://www.utsubo.com/blog/built-with-ai-trust-signals-2026) |
| Warm cream ground, serif display, terracotta accent ("beige AI sludge") | [superdesign](https://superdesign.dev/library/foundry-your-saas-site-designed-before-you-write-a-line), [creativebloq](https://www.creativebloq.com/ai/everything-looks-the-same-now-what) |
| Template chrome: tracked all-caps labels over headings, "A · B · C" meta strings, small monospace labels, "→" on every button | Claude's design guidance (frontend-design skill) |

Inferred, not from a source: the cause is that generators return the most common choice for each axis. A design looks made by hand when its choices come from the subject, not from the average web page.

**The current app** hits two of these: the cream, serif and terracotta look, and the template chrome (mono labels, pill chips, "Licitiranje · na vrsti: ti"). That look came from the craft brief in the global preferences. It was a real brief, but it is now one of the most common generated looks.

## 3. Rules every template follows

- Colours come from a real object in the tarok world, not from a palette generator.
- No gradients as decoration (B uses them only for brass and wood, as material).
- No all-caps labels, no middle-dot strings, no arrows on buttons, no monospace labels.
- No identical card grid. Hierarchy comes from size and position, not from boxes.
- Copy says what happens, in plain Slovenian: "Igraj 8 ♣", not "Potrdi".
- Cards stay index-only (D60). Taroks show Roman numerals; škis is Š.
- Motion: none on load. Only answers to the user's action (a card lifts when picked).

## 4. The four templates

| | A. Zvezek | B. Gostilna | C. Gravura | D. Plakat |
|---|---|---|---|---|
| Source | The squared school notebook the score is kept in | The card table in a village inn | A 19th-century printed tarok pack | A 1960s Ljubljana exhibition poster |
| Colours | Paper white, grid blue, fountain-pen blue, red pencil, one highlighter yellow | Baize green, dark wood, brass, ivory cards | Pale paper, prussian blue, red ink only for red suits and advice | Off-white, cobalt, tomato, mustard |
| Type | Alegreya | Vollkorn | Old Standard TT | Archivo, narrow and wide cuts (sans) |
| Memorable element | The real score sheet with radelci drawn as circles; legal cards underlined with highlighter | Home deals the three modes as cards; the hand is a fan; the agent's advice is a paper slip | Trula (pagat, mond, škis) as the emblems of the modes; a tarok ladder shows which taroks are out | Four suits as flat colour fields; the contract word set huge ("tri") |
| Feel | Calm, personal, a player's own notes | Warm, social, the real table | Traditional, precise, a bit formal | Bold, modern, Slovenian design history |
| Risk | Grid paper can feel busy on small screens | Skeuomorphic; more drawing work; dark felt is heavy for long reading | Thin rules need a sharp screen; formal tone | Breaks the "no sans-serif" preference; loud |
| Useful extra | Score sheet always visible | The table reads at a glance | Tarok ladder is a real counting aid | Clear blocks are easy to tap |

C's tarok ladder works in any template. It can be carried over whatever the pick.

## 5. What happens after the pick

1. The pick goes into `decisions.md`.
2. A spec for the redesign: tokens, the components that change (CardFace, SeatBox, TrickArea, HandView, ActionBar, PageBar, Home), the style checker rules, and the screens to check.
3. Fonts are bundled with the app (as D181 did), not loaded from Google.

## 6. Second pass: three calmer variants of C (2026-12-09)

The user liked none of A to D; C came closest. The fonts, the colours and details that distract the eye were the likely problem.

Kept from C: the title, the three modes marked by the trula (XXI, I, Š), the tarok ladder, one row of cards.
Removed: the double frame and corner ornaments, the hatching, dotted borders, small italic grey text, struck-through numerals, the thin high-contrast typeface, the pale green paper.

File: `templates/c2-variante.html`. The three variants share one layout and differ only in typeface and colour:

| | Typeface | Ground | Accent (buttons, the agent, your taroks) |
|---|---|---|---|
| C1 | Literata (serif made for screen reading) | white | deep green |
| C2 | Source Serif 4 | light grey | blue |
| C3 | Atkinson Hyperlegible (sans, made for legibility) | white | dark navy |

Red is used only for the red suits.

## 7. Third pass: C3 with more content (2026-12-09)

The user: C3 is closest but too plain and empty. File: `templates/c3-bogatejsa.html`.

The space is filled with content that helps the player, not with ornament:

- Home: a fan of cards (pagat, kings, mond, škis) in the header; the waiting session with the four scores and radelci; the modes; your result against the agent over recent games.
- Play: who your partner is; your team's points out of 70 with the mark at 36; the agent's two best moves as bars; the last trick.
- Cards are larger. Taroks carry a navy band with the numeral; suit cards show a large suit sign.

Two variants: C3-A with a light table and header, C3-B with a dark (navy) table and header.
