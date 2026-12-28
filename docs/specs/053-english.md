# 053 — The app in English

Status: **approved** (2026-12-28, D374).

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
