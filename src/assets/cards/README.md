# src/assets/cards

The 54 index-only SVG cards of Tarok trener (D11, D60, spec 019).

- `generate.py` writes all 54 files into `svg/` from one template and one data table. Standard library only.
- File names start with the card index of `docs/encoding.md` section 1: `00-tarok-01.svg` is tarok I, `21-skis.svg` is škis, `22-srce-4.svg` to `53-kriz-kralj.svg` are the suit cards.
- Index marks: taroks I to XXI, škis "Š", suit cards K, D, C, F (kralj, dama, kaval, fant) and the numbers. Srce and karo are red, pik and križ navy; taroks have a navy band with a light numeral (spec 035, template C3-B). The suits also differ by shape (D176 E, F).
- The index lies in the left 35% and top 35% of the card, so it shows when the next card overlaps.
- The app inlines the cards, so their text uses the app's fonts. A card opened alone falls back to Verdana or another sans-serif font.

## Licence

The cards are licensed CC BY 4.0. See `LICENSE-assets` at the repository root. They are own work, drawn by the script. No third-party art.

## Commands

Write the cards:

```
python src\assets\cards\generate.py
```

Check that the committed cards match the script (exit code 1 if not):

```
python src\assets\cards\generate.py --check
```

Run the tests:

```
python -m unittest discover -s src\assets\cards -v
```
