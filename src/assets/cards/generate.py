"""Writes the 54 index-only SVG cards of Tarok trener (spec 019, D11, D60).

One template, one data table. Standard library only.
Card index and order: docs/encoding.md section 1.

    python src/assets/cards/generate.py            write the cards to svg/
    python src/assets/cards/generate.py --check    exit 1 if a file in svg/ differs
    python src/assets/cards/generate.py --out DIR  write (or check) another folder

The cards are CC BY 4.0 (LICENSE-assets). The text uses the app's fonts when
the app inlines a card; a card opened alone falls back to Verdana.
"""
from __future__ import annotations

import argparse
import math
import sys
from dataclasses import dataclass
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_OUT = HERE / "svg"

# Card geometry, in viewBox units. The index box is the left 35% and top 35%.
W, H = 200, 300
INDEX_W, INDEX_H = 0.35 * W, 0.35 * H
INDEX_X = 9  # left edge of the index
INDEX_MAX_W = 58  # widest index mark, so x + width stays at most 67 of 70
INDEX_BASE = 56  # baseline of the index mark
INDEX_FS = 54  # font size of the index mark
CONDENSE = 0.62  # long marks (XVIII) are squeezed to at most this share of their width
PIP_Y, PIP_SIZE = 64, 34  # the index pip of suit cards, below the mark

# Colours of template C3-B (spec 035, D240). The app token file holds the same
# values: --ground, --line, --navy, --on-navy, --red, --tint, --text-soft.
FACE = "#ffffff"  # card face
EDGE = "#dfe4ec"  # outer edge
NAVY = "#1b2a41"  # pik, križ, and the band of a tarok
ON_NAVY = "#f4f6fa"  # the numeral on a tarok's band
RED = "#c23b30"  # srce, karo: 5.3:1 on the white face
TINT = "#eef2f7"  # the disc behind a court card's pip
SOFT = "#5b667a"  # the name of pagat, mond and škis

FONT = "'Atkinson Hyperlegible', Verdana, sans-serif"
BAND_H = 100  # a tarok's band across the top: the index box's height

# Approximate advance widths in em of the index glyphs (Atkinson Hyperlegible bold).
# Only used to size textLength; lengthAdjust makes the box exact.
EM = {"I": 0.40, "V": 0.70, "X": 0.70, "Š": 0.58, "K": 0.74, "D": 0.76,
      "C": 0.68, "F": 0.62, "1": 0.58, "2": 0.58, "3": 0.58, "4": 0.60,
      "7": 0.56, "8": 0.58, "9": 0.58, "0": 0.60}

ROMAN = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI",
         "XII", "XIII", "XIV", "XV", "XVI", "XVII", "XVIII", "XIX", "XX", "XXI"]

# The data table: suit key, title name, ink, then (mark, title name) per rank,
# low to high as in docs/encoding.md section 1.
COURTS = [("F", "fant"), ("C", "kaval"), ("D", "dama"), ("K", "kralj")]
SUIT_TABLE = [
    ("srce", "srce", RED, [("4", "4"), ("3", "3"), ("2", "2"), ("1", "1")] + COURTS),
    ("karo", "karo", RED, [("4", "4"), ("3", "3"), ("2", "2"), ("1", "1")] + COURTS),
    ("pik", "pik", NAVY, [("7", "7"), ("8", "8"), ("9", "9"), ("10", "10")] + COURTS),
    ("kriz", "križ", NAVY, [("7", "7"), ("8", "8"), ("9", "9"), ("10", "10")] + COURTS),
]


@dataclass(frozen=True)
class Card:
    index: int
    slug: str
    title: str
    mark: str
    ink: str
    suit: str | None
    court: bool


def cards() -> list[Card]:
    out = [Card(i, f"tarok-{i + 1:02d}", f"tarok {ROMAN[i]}", ROMAN[i], ON_NAVY, None, False)
           for i in range(21)]
    out.append(Card(21, "skis", "škis", "Š", ON_NAVY, None, False))
    for suit, name, ink, ranks in SUIT_TABLE:
        for mark, rank_name in ranks:
            idx = len(out)
            slug = f"{suit}-{rank_name}"
            out.append(Card(idx, slug, f"{name} {rank_name}", mark, ink, suit,
                            mark in "KDCF"))
    return out


CARDS = cards()


# ---- Suit shapes: polygons in a unit box, y down. ----

def _oriented(poly: list[tuple[float, float]]) -> list[tuple[float, float]]:
    """All polygons clockwise on screen, so nonzero fill is their union."""
    area = sum(x1 * y2 - x2 * y1 for (x1, y1), (x2, y2) in zip(poly, poly[1:] + poly[:1]))
    return poly if area > 0 else poly[::-1]


def _heart(top: float = 0.0, bottom: float = 1.0, flip: bool = False) -> list[tuple[float, float]]:
    pts = []
    for k in range(64):
        t = 2 * math.pi * k / 64
        x = 16 * math.sin(t) ** 3
        y = 13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t)
        pts.append((x, y))
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    out = []
    for x, y in pts:
        u = 0.04 + 0.92 * (x - x0) / (x1 - x0)
        v = (y1 - y) / (y1 - y0)  # heart curve has y up; screen has y down
        if flip:
            v = 1 - v
        out.append((u, top + v * (bottom - top)))
    return out


def _circle(cx: float, cy: float, r: float, n: int = 40) -> list[tuple[float, float]]:
    return [(cx + r * math.cos(2 * math.pi * k / n), cy + r * math.sin(2 * math.pi * k / n))
            for k in range(n)]


SHAPES: dict[str, list[list[tuple[float, float]]]] = {
    "srce": [_heart()],
    "karo": [[(0.5, 0.0), (0.86, 0.5), (0.5, 1.0), (0.14, 0.5)]],
    "pik": [_heart(0.0, 0.78, flip=True), [(0.5, 0.52), (0.70, 1.0), (0.30, 1.0)]],
    # Three separate lobes and a thin stem, so the club and the spade differ
    # clearly in a greyscale render (test_cards.py, criterion 16).
    "kriz": [_circle(0.5, 0.21, 0.2), _circle(0.22, 0.6, 0.2), _circle(0.78, 0.6, 0.2),
             _circle(0.5, 0.5, 0.1), [(0.5, 0.45), (0.62, 1.0), (0.38, 1.0)]],
}


def _num(v: float) -> str:
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s == "-0" else s


def shape_path(suit: str, x: float, y: float, size: float) -> str:
    parts = []
    for poly in SHAPES[suit]:
        pts = [(x + u * size, y + v * size) for u, v in _oriented(poly)]
        head = f"M{_num(pts[0][0])} {_num(pts[0][1])}"
        tail = " ".join(f"{_num(px)} {_num(py)}" for px, py in pts[1:])
        parts.append(f"{head}L{tail}Z")
    return "".join(parts)


# ---- The template. ----

def text_width(mark: str, fs: float) -> float:
    return sum(EM[c] for c in mark) * fs


def index_fs(mark: str) -> float:
    """The index font size: INDEX_FS, smaller only when even the condensed
    mark is too wide."""
    return min(INDEX_FS, INDEX_MAX_W / (sum(EM[c] for c in mark) * CONDENSE))


def index_svg(card: Card) -> str:
    fs = index_fs(card.mark)
    length = min(text_width(card.mark, fs), INDEX_MAX_W)
    text = (f'<text x="{INDEX_X}" y="{INDEX_BASE}" font-size="{_num(fs)}" '
            f'textLength="{_num(length)}" lengthAdjust="spacingAndGlyphs">{card.mark}</text>')
    if card.suit is None:
        return text
    pip = shape_path(card.suit, INDEX_X + 2, PIP_Y, PIP_SIZE)
    return f'{text}<path data-part="index-pip" data-suit="{card.suit}" d="{pip}"/>'


# The three trula cards carry their names under the band.
TRULA_NAMES = {0: "pagat", 20: "mond", 21: "škis"}


def band_svg() -> str:
    """A tarok's navy band across the top, its corners following the face.
    The turned corner index at the bottom sits on the white face, in navy."""
    return (f'<path data-part="band" d="M2 16A14 14 0 0 1 16 2H184A14 14 0 0 1 198 16V{BAND_H}H2Z" '
            f'fill="{NAVY}"/>')


def centre_svg(card: Card) -> str:
    if card.suit is None:
        name = TRULA_NAMES.get(card.index)
        if name is None:
            return ""
        return (f'<text x="100" y="164" font-size="36" font-weight="400" text-anchor="middle" '
                f'fill="{SOFT}">{name}</text>')
    size = 64
    pip = shape_path(card.suit, 100 - size / 2, 150 - size / 2, size)
    if card.court:
        return (f'<circle cx="100" cy="150" r="52" fill="{TINT}"/>'
                f'<path d="{pip}" fill="{card.ink}"/>')
    return f'<path d="{pip}" fill="{card.ink}"/>'


TEMPLATE = (
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" '
    'role="img">\n'
    '<!-- Tarok trener card {index}: {title}. CC BY 4.0, see LICENSE-assets. '
    'Generated by src/assets/cards/generate.py; do not edit by hand. -->\n'
    '<title>{title}</title>\n'
    '<rect data-part="face" x="2" y="2" width="{iw}" height="{ih}" rx="14" fill="{face}" '
    'stroke="{edge}" stroke-width="2"/>\n'
    '{bands}'
    '<g font-family="{font}" font-weight="700" style="font-variant-numeric:lining-nums">\n'
    '<g data-part="index" fill="{ink}">{index_svg}</g>\n'
    '<g data-part="centre">{centre_svg}</g>\n'
    '<g transform="rotate(180 {cx} {cy})" fill="{corner_ink}">{corner_svg}</g>\n'
    '</g>\n'
    '</svg>\n'
)


def render(card: Card) -> str:
    corner = index_svg(card).replace(' data-part="index-pip"', "")
    return TEMPLATE.format(
        w=W, h=H, iw=W - 4, ih=H - 4, cx=W // 2, cy=H // 2, index=card.index,
        title=card.title, face=FACE, edge=EDGE, font=FONT, ink=card.ink,
        bands=band_svg() + "\n" if card.suit is None else "",
        corner_ink=NAVY if card.suit is None else card.ink,
        index_svg=index_svg(card), centre_svg=centre_svg(card), corner_svg=corner,
    )


def file_name(card: Card) -> str:
    return f"{card.index:02d}-{card.slug}.svg"


def expected() -> dict[str, bytes]:
    return {file_name(c): render(c).encode("utf-8") for c in CARDS}


def write(out: Path) -> None:
    out.mkdir(parents=True, exist_ok=True)
    for name, data in expected().items():
        (out / name).write_bytes(data)


def check(out: Path) -> list[str]:
    want = expected()
    have = {p.name for p in out.iterdir()} if out.is_dir() else set()
    problems = [f"missing: {n}" for n in sorted(set(want) - have)]
    problems += [f"not made by the script: {n}" for n in sorted(have - set(want))]
    problems += [f"differs from the script: {n}" for n in sorted(set(want) & have)
                 if (out / n).read_bytes() != want[n]]
    return problems


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true", help="compare, do not write")
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT, help="card folder")
    args = ap.parse_args(argv)
    if args.check:
        problems = check(args.out)
        for p in problems:
            print(p)
        print("cards: OK, 54 files match" if not problems else f"cards: {len(problems)} problem(s)")
        return 1 if problems else 0
    write(args.out)
    print(f"wrote {len(CARDS)} cards to {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
