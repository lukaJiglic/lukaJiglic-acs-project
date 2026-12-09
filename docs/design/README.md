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

## 8. Principles for C3-B: buttons, panels, borders, type, colour (2026-12-09)

The user chose C3-B (D239) and asked for research on good practice. Sources are listed per rule. "Checked" means the source says it; "inferred" means it is my reading.

### Buttons

| Rule | Source | In C3-B |
|---|---|---|
| One primary button per screen; secondary and tertiary support it, never compete. | Checked: [Toyota design system](https://dx-playbook.toyota-europe.com/cds/components/buttons/main-button-pages/design/), [Meta](https://developers.meta.com/horizon/design/buttons_bp/) | Home: "Nadaljuj sejo". Play: "Igraj 8 ♣". The rest are outlined or text buttons. |
| Touch targets at least 44 × 44 px (WCAG), 48 is safer. | Checked: [uxdesign.cc](https://uxdesign.cc/85243b6736c7), [Meta](https://developers.meta.com/vr/design/buttons_bp/) | Buttons 48 px high. Text links get padding up to 44 px. |
| Every button has enabled, hover, focus, pressed and disabled states. | Checked: [Clay](https://clay.global/blog/buttons-web-design) | Shown on the component sheet. |
| The label says what happens. | Checked: [Smashing](https://smashingmagazine.com/2016/11/a-quick-guide-for-designing-better-buttons) | "Igraj 8 ♣", "Nadaljuj sejo". |

### Panels and borders

| Rule | Source | In C3-B |
|---|---|---|
| Separate with space first, then a background tint, then a light border. Borders are a last resort. | Checked: [Genesys](https://spark.genesys.com/latest/foundations/line-density/overview-ymryVg4I) | Stats and the last trick sit on a tint. The modes list keeps thin dividers only. |
| Shadows only on things that float above the page. | Checked: [Siemens iX](https://ix.siemens.io/docs/styles/elevation), [Windmill](https://www.windmill.dev/brand-guidelines/visual_identity/elevation) | Only the session panel floats over the header and has a shadow. It has no border. Playing cards keep a small shadow, because they are objects. |
| Avoid boxing every element and putting shadows on static elements. | Inferred from a [Refactoring UI summary](https://skillsmp.com/skills/gnurio-refactoring-ui-plugin-skills-06-eliminate-visual-clutter-skill-md) | Borders removed from the session panel and the list. |
| Three corner radii by size: 4 (small), 8 (buttons, panels), 14 (the table). | Inferred | Applied throughout. |

### Dark surfaces

| Rule | Source | In C3-B |
|---|---|---|
| Use a dark grey or dark colour, not pure black. Raised surfaces get lighter, not more shadow. | Checked: [Material dark theme](https://m2.material.io/design/color/dark-theme) | Navy `#1b2a41`; raised parts on the table use `#2b3d5a`. |
| Light text on dark: slightly off-white, not pure white. Accents less saturated. | Checked: [Material](https://m2.material.io/design/color/dark-theme), [uxplanet](https://uxplanet.org/8-tips-for-dark-theme-design-8dfc2f8f7ab6) | Text on navy is `#f4f6fa`. |

### Type

| Rule | Source | In C3-B |
|---|---|---|
| A fixed scale from a 16 px base with one ratio (1.2 to 1.25). Few sizes. | Checked: [uxdesign.cc](https://uxdesign.cc/10-principles-for-typography-usage-in-ui-design-a8f038f43ffd) | Five sizes: 14, 16, 19, 23, 34. Before: nine. |
| Body line height 1.4 to 1.6, headings 1.1 to 1.25. Body weight 400 to 500, no light weights at small sizes. | Checked: [uxdesign.cc](https://uxdesign.cc/10-principles-for-typography-usage-in-ui-design-a8f038f43ffd), [Colorado](https://dcs.colorado.gov/ids/digital-guidelines/design-tokens/typography-fonts-spacing) | 1.45 and 1.15; weights 400 and 700. |
| Atkinson Hyperlegible was made by the Braille Institute for legibility. | Checked: [Colorado](https://dcs.colorado.gov/ids/digital-guidelines/design-tokens/typography-fonts-spacing) | One family for everything. Scores use tabular figures. |

### Colour

| Rule | Source | In C3-B |
|---|---|---|
| Text at least 4.5 : 1 against its background. | Checked: [WCAG 1.4.3](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) | Navy on white 14.4; grey text `#5b667a` on white 5.8, on tint 5.2; red 5.3. |
| Controls, their edges and state marks at least 3 : 1. | Checked: [WCAG 1.4.11](https://www.w3.org/WAI/WCAG21/Understanding/non-text-contrast) | The bright gold `#e3a92b` is 2.1 on white and fails, so the playable-card ring sits on the navy table (6.9). Focus on white uses dark gold `#b7821a` (3.4). |
| Colour is never the only signal. | Checked: [WCAG 1.4.1](https://www.w3.org/WAI/WCAG21/Understanding/non-text-contrast) | Playable cards are raised and ringed; negative scores have a minus sign; the partner has a ring and the word "partner". |
| A small set with fixed roles: a dominant ground, a secondary, one accent. | Inferred (the 60-30-10 heuristic; no source found) | White ground, navy structure, gold only for "your turn, playable, partner, focus", red only for red suits and negative scores. |

The result is `templates/c3b-dodelana.html`: Home, Play, and a component sheet with the colours, the type scale, the button states, the panels and the cards.
