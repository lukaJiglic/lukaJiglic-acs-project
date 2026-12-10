# src/app

The Vue 3 web app of Tarok trener (PWA, spec 019). Phone first, Slovenian first. Deployed to GitHub Pages at `https://lukajiglic.github.io/lukaJiglic-acs-project/`.

Built: spec 019 (Home, Settings with About, the setup sheet, the table, the C3-B look (spec 035), i18n, the engine worker, the service worker and the manifest), spec 022 (the trained network as the level "Agent") and spec 023 (the review of a finished deal).

## Layout

- `src/views/`: Home (SC-01), Settings (SC-09), Play (SC-03).
- `src/components/`: the page bar, the card face and the table.
- `src/stores/`: two Pinia stores. `game` holds the game and session data and talks to the engine worker. `table` holds the table's UI state.
- `src/engine/`: the engine worker and its message protocol. Only the worker loads the WASM module (criterion 26) and the weights (`model.ts`; spec 022).
- `src/game/strength.ts`: the temperature steps of the level "Agent" and their lines, from `models/tarok-c1/strength.json`.
- `src/game/review.ts` and `components/table/DealReviewSections.vue`: the review of a finished deal (spec 023). The engine rebuilds it from the deal's record (`review` in the binding); the page only lays it out.
- `src/lib/`: hash router, settings (localStorage through VueUse), speeds, motion rules, install hint, service worker registration.
- `src/i18n/`: `t(key)` and the Slovenian texts. Every visible string has a key.
- `src/styles/tokens.css`: the C3-B colours (navy, white, gold, red), five type sizes, three radii, three shadows. The only file with colour literals.
- `src/fonts/`: Atkinson Hyperlegible (400 and 700, latin and latin-ext) as woff2, with `OFL.txt`. Copied from the pinned `@fontsource` package by `scripts/copy-fonts.mjs`.
- `public/icons/`: the PWA icons, drawn by `scripts/make-icons.py` (standard library).
- `pwa.config.ts`: the manifest and the service worker options. The weights are precached (`.safetensors`, files up to 16 MiB).
- `scripts/check-precache.mjs`: after a build, checks that the weights are in the precache and the total is at most 15 MB.
- `scripts/check-tests.mjs`: the planted wrong changes of spec 019 (rows 1 to 20), spec 022 (rows 21 to 27) and spec 023 (rows 28 to 31).
- `tests/unit/`: Vitest unit and component tests. `tests/e2e/`: Playwright tests in Chromium and WebKit.

## Commands

Run these in cmd from `src\app`. Node 24 is pinned in `.nvmrc` and `package.json`.

Install:

```
npm ci
```

Develop (opens at `http://localhost:5173/lukaJiglic-acs-project/`):

```
npm run dev
```

Checks:

```
npm run lint
npm run typecheck
npm run check:style
npm test
```

Browser tests. Once per machine, Playwright downloads its browsers (about 250 MB):

```
npx playwright install chromium webkit
npm run e2e:build
npm run e2e
```

Build for Pages, then the precache check:

```
npm run build
node scripts\check-precache.mjs
```

## Notes

- Hash routes (`#/igra`, `#/nastavitve`): Pages has no fallback for deep links.
- A row number in the session table opens that deal's review. The record comes from the session's snapshot, which keeps every booked deal's record and is what IndexedDB stores. A record that no longer replays shows the deal's entries and says the review is not available.
- The level "Agent" needs the weights. Until the worker has loaded them the level shows "nalaganje modela" and Pravila is preselected; "Začni" never waits.
- After a new release, write its line file: `python tools\write_strength.py --model models\<name> --step T NAME FILE` from the repository root, one `--step` per step.
- The service worker never reloads an open page. A new version waits and takes over at the next start of the app.
- Licences: code MIT (`LICENSE`), cards CC BY 4.0 (`LICENSE-assets`), fonts OFL 1.1 (`src/fonts/OFL.txt`).
