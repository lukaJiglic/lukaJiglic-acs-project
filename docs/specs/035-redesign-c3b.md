# 035 — The app's new look: template C3-B

Status: **built** 2026-12-10 (approved the same day; D240, D241).

Tool and model: Claude Code 2.1.306, claude-opus-5-5.

## Goal

The app takes the look the user chose (D239): template C3-B, `docs/design/templates/c3b-dodelana.html`, with the principles of `docs/design/README.md` section 8. The user asked for it "soon" (2026-12-10). Behaviour, text and the game do not change.

## In scope

- `src/app/src/styles/`: the tokens, the base styles and the fonts.
- Every component and view of `src/app/src`: Home, Play (table, seats, trick, hand, action bar), the result, the deal review, Settings, the page bar, the cards.
- The style checker `src/app/scripts/check-style.mjs` and the look tests `tests/unit/look.test.ts`, `tests/unit/style.test.ts`.
- The fonts: Atkinson Hyperlegible replaces Playfair Display, Lora and Space Mono.

## Out of scope

- Text, i18n strings, game logic, stores, the engine, the WASM crate, the network.
- New screens or new features. The template's "Kmalu" modes and stats show only what the app already has.
- A dark theme.
- The app icons (`public/icons`). They keep their look until a later spec.

## Readings

1. The template is a picture, not code. Its CSS is a guide; the app's components keep their structure and are restyled.
2. Where the template shows content the app does not have, the app's own content stays and takes the template's styles.
3. Spec 019's look criteria that the new look drops are replaced here, not kept: the craft palette, three serif families, the noise overlay, the clip-path diagonals and the clay shadows (open point B).

## Acceptance criteria

### Tokens and type

1. `src/styles/tokens.css` holds the C3-B roles and nothing of the old palette: `--ground`, `--navy`, `--navy-up`, `--navy-down`, `--tint`, `--line`, `--text`, `--text-soft`, `--on-navy`, `--on-navy-soft`, `--gold`, `--gold-dark`, `--red`, `--slot`, with the template's values. It stays the only file with colour literals (spec 019 criterion 19).
2. Five type sizes as tokens (14, 16, 19, 23, 34 px), three radii (4, 8, 14 px), two shadows (one for floating panels, one for cards).
3. A unit test computes the WCAG contrast of every text pair the app uses: text and text-soft on ground and tint, on-navy and on-navy-soft on navy, red on ground and on the card face. Each is at least 4.5:1. Gold on navy, gold-dark on ground and slot on navy are at least 3:1.
4. One family, Atkinson Hyperlegible 400 and 700, from `@fontsource/atkinson-hyperlegible` (OFL), Latin and Latin Extended woff2 files only, with its licence. The old three families, their files, licences and npm packages are removed.
5. The style checker: only `--font` in `tokens.css` names a font family; a `font-size` outside the five tokens fails; a `font-weight` other than 400 or 700 fails. Spec 019 criterion 20 (no sans-serif) is replaced by this criterion.

### Look

6. No noise overlay, no clip-path diagonals, no clay shadows. `NoiseOverlay.vue` is removed.
7. Shadows only on things that float (the session panel on Home, dialogs and sheets) and on cards. Separation by space first, then tint, then `--line`.
8. Buttons are 48 px high; text buttons and links reach 44 px. Each screen has at most one primary (navy) button. Every button has hover, focus-visible, pressed and disabled styles. Focus is a 3 px ring, `--gold-dark` on light ground and `--gold` on navy.
9. Gold appears only on navy: your turn, playable cards, the partner. Red only for red suits and negative scores. Colour is never the only signal: playable cards are also raised, negative scores have a minus sign, the partner has a ring and a word.

### Screens

10. Home as the template: a navy header with the title and a card fan, the session panel floating over it with the four scores (yours on tint, negatives in red, radelci as dots), the modes as a list with dividers, the stats on tint, the footer links.
11. Play as the template: a navy bar, the line of who plays what, the navy table with the seats, the trick in the middle and empty slots in `--slot`, the hand below on white, the action bar with one primary button.
12. The result, the deal review, Settings and the page bar take the tokens, the type scale and the button and panel styles. Their layout changes only in spacing.
13. Cards: a white face, navy index, red suits in `--red`, tarok cards with a navy band and the roman numeral left-aligned (as the template). Index-only cards stay (D60). The red on the card face is at least 4.5:1.

### Behaviour and checks

14. Every existing unit and browser test that checks behaviour passes unchanged. Tests that check the old look are rewritten from these criteria, before the code.
15. Screenshots at 390 × 800 of Home, Play (your turn, a trick on the table), the result and Settings, next to the template, in `docs/design/app-035/`. Sent to the user.
16. Planted faults, each caught by a named test: a colour literal in a component, a second font family, a font size outside the scale, a text pair under 4.5:1 in the tokens.
17. `npm run build`, `test`, `lint`, `typecheck`, `check:style` and the Playwright suite pass. The precache check passes with the new font files.
18. A separate Opus review pass over the diff before each commit.

## Checks

| Criterion | Check |
|---|---|
| 1, 2, 6 | `look.test.ts` reads `tokens.css` and the source tree |
| 3 | `look.test.ts`, contrast by the WCAG formula |
| 4 | `look.test.ts`: the font files, the licence, `package.json` |
| 5, 16 | `style.test.ts` on good and bad samples; `check:style` on the tree |
| 7 to 13 | screenshots (15) read by Claude against the template; Playwright checks the button height, the focus ring and one primary button per screen |
| 14, 17 | the suites |
| 18 | the review's notes in Results |

## Files expected to change

`src/app/src/styles/*`, `src/app/src/components/**`, `src/app/src/views/*`, `src/app/src/App.vue`, `src/app/src/fonts/*`, `src/app/scripts/check-style.mjs`, `src/app/scripts/copy-fonts.mjs`, `src/app/package.json`, `src/app/package-lock.json`, `src/app/tests/unit/look.test.ts`, `src/app/tests/unit/style.test.ts`, `docs/design/app-035/*`.

## Commits

One `feat(app)` commit with the tests, tokens, fonts, checker, components, cards and screenshots. The tests were written first, but a commit of them alone would fail CI, so they go in with the code (changed from the four commits of the draft).

## Open points for the user (Batch 45)

- A. Approve criteria 1 to 18 and readings 1 to 3.
- B. Drop spec 019's craft look (palette, serif families, noise, diagonals, clay shadows).
- C. The sans-serif font Atkinson Hyperlegible.
- D. When it goes live.

Answered 2026-12-10: A, B, C as recommended (D240); D (a), live when CI passes (D241).

## Results

### The build (2026-12-10)

Tests first: `look.test.ts` (criteria 1 to 4, 6), `style.test.ts` (5, 16), `pwa.test.ts` (the theme colours), `tests/e2e/look.spec.ts` (8, 15) and `test_cards.py` (13) were written before the code and failed on the old look (the checker found 125 problems). Then the tokens, the font, the checker and the base styles; then three subagents restyled the components in parallel, one group of files each: Home, PageBar and Settings; the table components and `CardFace`; PlayView, the result and the deal review.

| Criterion | Met by |
|---|---|
| 1, 2 | `src/app/src/styles/tokens.css`; `look.test.ts` |
| 3 | `look.test.ts`: twelve pairs by the WCAG formula; the lowest text pair is `text-soft` on `tint`, 5.2:1 |
| 4 | `@fontsource/atkinson-hyperlegible` 5.3.1; four woff2 files and `OFL.txt` copied by `scripts/copy-fonts.mjs`; the three old packages removed |
| 5 | `check-style.mjs` `fontProblems`; `style.test.ts` |
| 6, 7 | `NoiseOverlay.vue` removed; shadows only from `--shadow-*` tokens (`look.test.ts` reads every `box-shadow`) |
| 8 | `base.css` `.btn`, `.btn-primary`, `.btn-secondary`, `.link`; `look.spec.ts` on Home, Settings, the Play setup, the table and the result: no control under 44 px, no `.btn` under 48 px, at most one primary, a 3 px gold focus ring |
| 9 | gold only on the navy table and bars; partner ring plus the word; negatives keep their minus sign |
| 10 to 12 | the components; screenshots |
| 13 | `src/assets/cards/generate.py`: white face, navy and red indices, a navy band behind a tarok's index, the turned corner index in navy; the names of pagat, mond and škis; `test_cards.py` |
| 14, 17 | the suites below |
| 15 | `docs/design/app-035/`: `home.png`, `setup.png`, `table.png`, `result.png`, `settings.png` at 390 × 800 (`SHOTS=1 npx playwright test tests/e2e/look.spec.ts --project=chromium`) |
| 16 | planted faults, each caught by a named test: a colour literal in a component, a second family, a size outside the scale (`style.test.ts`), a text pair under 4.5:1 (`look.test.ts`) |

**Where the app departs from the template (reading 2):**

- Home has no card fan, no four scores, no radelci dots and no stats panel: the app has none of that content. The resume card is one button with one score line from i18n, so a negative score there is not red.
- Home has no primary button: the whole resume card is the button; its navy arrow takes that role.
- The hand sits on a navy shelf at the bottom of the table, as in the template's picture, not "below on white" as criterion 11 says: gold rings are allowed only on navy.
- "Your turn" has no i18n string of its own; the existing strip ("… na vrsti: ti") turns gold and bold.
- The table's side margins are 6 px, not 12: criterion 38 of spec 019 needs 338 px for a hand of 12 cards at 360 px.
- The end-session confirmation and the past-deal close are secondary buttons, because the result sheet's "Naslednja igra" stays visible behind them.
- The Settings checkbox is a 48 px row with a drawn box, so every visible input reaches 44 px.
- Atkinson Hyperlegible draws a slashed zero; scores use tabular figures.

**Checks:** app unit tests 200 passed, 2 skipped; `check:style` OK; ESLint and `vue-tsc` clean; build and precache 8.57 MB of 15 MB; Playwright on the test build (`npm run e2e:build`) 90 passed, 2 skipped (Chromium and WebKit, 54 min, after the review fixes); card tests 26 passed and `generate.py --check` OK; `check_skeleton` 10 of 10.

**Review pass (Opus, separate from the writing pass).** No behaviour change found: no `data-test` removed, no store, i18n or game logic changed. Its points and what was done:

| Point | Done |
|---|---|
| `scripts/check-tests.mjs` row 6 no longer found its text (`class="btn"` became `class="btn btn-secondary"`) | fixed; rows 6 to 20 run, each test fails on its planted fault |
| The e2e run used a plain build, so test seeds were ignored | rerun on `npm run e2e:build`; screenshots taken again |
| A focused playable card: the focus ring merged with the gold ring | a hand card's focus ring is light (`--on-navy`) and 6 px out; `look.spec.ts` checks it |
| Windows high contrast drops box-shadows: secondary buttons, the chosen level and the Settings box lost their edges | a `forced-colors` rule draws an outline |
| Missing pressed and hover styles (criterion 8) | a pressed style for every button without one; hover on links; pressed on the levels |
| Dimmed hand cards at opacity 0.45: the navy index at 4.1:1 | opacity 0.6: navy 6.2:1, a tarok numeral 5.8:1; red 3.7:1 (an unplayable card, WCAG exempts inactive controls) |
| The table screenshot showed bidding, not a trick | `look.spec.ts` now waits for the user's turn in play with a card on the trick |
| Checker holes: font in inline styles and SVG attributes, a token redefined in a component, upper-case properties | closed, with planted faults in `style.test.ts` |
| Contrast pairs not tested: gold as text, gold and the soft text on `navy-up`, text on `on-navy`, `gold-dark` on `tint` | added; gold on navy now held to 4.5:1 |
| Criterion 2 says two shadows; there are three (`--shadow-lift` raises a playable card) | the test names three; the unused `--scrim` removed |
| `src/app/README.md` still described the craft look; a wrong ratio in a card comment | fixed |
| Rows 22 and 23 of `check-tests.mjs` (`net.rs`) no longer match | older than this spec; left |

