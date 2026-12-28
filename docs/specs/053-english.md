# 053 — The app in English

Status: **done** (2026-12-28; approved the same day, D374). The English texts are drafts for the user to correct (reading 3).

Tool and model: Claude Code, side session, claude-opus-5-6.

## Goal

A second language. The report and the demo are in English (D40), and a reader of the repository can then try the app.

## Why

D40: Slovenian first, English as a translation pass, tarok terms stay Slovenian in both. SC-09 names the language setting.

## Readings (Claude's, to be confirmed)

1. Slovenian stays the default for everyone. The language is chosen in Nastavitve and by `?jezik=en` in the address, so a link for a reviewer opens in English.
2. Tarok terms stay Slovenian (klop, berač, solo brez, talon, škis, mond, pagat, trula, valat, radelc, kontra). A short glossary explains them.
3. Claude drafts the English, the user corrects (D35).
4. The lessons are translated last, after the user's corrections of the Slovenian texts. If those do not come before 5 Jan, the drafts as they stand are translated and marked in the file.

## Acceptance criteria

1. Every key of `sl.ts` has an English text with the same parameters. A missing key or parameter fails the type check or a test.
2. Number forms work in both languages (1 point, 2 points; 1 točka, 2 točki, 3 točke, 5 točk).
3. The rules screen, rule cards, explanations, coach, adviser, levels and lessons are translated. No Slovenian sentence is left in English mode: a browser test walks every screen and looks for the letters č, š, ž outside the list of terms.
4. The switch works at once, at the table too, and is remembered. `<html lang>` follows it.
5. Nothing is cut off or overlaps at 360 × 800 in English (look tests of every screen).
6. The explanation audit (G13) passes in English too: every clause has its signal.
7. "Slovar" lists the terms, one sentence each, in both languages. It opens from Učenje.
8. The shell with the second language stays inside the 15 MB of G14.
9. Tests before the code, all suites green, a separate review pass, CI green.

## Order

After specs 050 to 052, so their texts are translated once.

## Results (2026-12-28, parallel session, claude-opus-5-6)

| Criterion | Result |
|---|---|
| 1, 2 | `src/i18n/en.ts`, typed by the keys of `sl.ts`; `tests/unit/english.test.ts`. |
| 3 | `src/i18n/rules-en.ts`, `docs/lessons/053-texts-en.md`; `tests/e2e/english.spec.ts` opens every page, plays a whole deal, and goes through a lesson's answer, the bidding practice, the coach's banner, a rule card, the menus, the delete dialog and the start of an evening. Since the evening of 28 December also a whole deal at a real table, with a refusal, the comparisons and the review, and four lessons to their end. That walk found two buttons lower than the look rule and a title that was cut off, both in "Svetovalec"; they are corrected. |
| 4 | `src/lib/language.ts`, `views/SettingsView.vue`, `?jezik=en`; the same browser test changes the language in the middle of a deal. |
| 5 | The same browser test, at 360 x 800. Screenshots in `docs/design/app-053/`. |
| 6 | `tests/unit/explain-audit.test.ts` runs in both languages; the numbers are in `docs/progress.md`. |
| 7 | `src/lib/glossary.ts`, `views/GlossaryView.vue` (`#/slovar`), from "Učenje". 24 terms. |
| 8 | Precache 9.24 MB of 15. |
| 9 | A separate review pass, its findings fixed. Suites: in `docs/progress.md`. |

As built, where the text left it open:

- The lessons and rule cards are translated now, not after the user's corrections of the Slovenian drafts (reading 4, D401). A correction there has to be made in both files; `scripts/lesson-texts.mjs` refuses a file that lacks a part.
- The installed app's name and description (the web manifest) and the name of the export file stay Slovenian. They are fixed files or are made once.
- Overlap is not measured by a test. The tests find cut-off texts, sideways scroll and small controls; the rest was looked at in the screenshots, which are 390 px wide.
- The letters on the cards (K, D, C, F, Š) stay as they are drawn. A screen reader and the tooltip read the card's name in the chosen language.
