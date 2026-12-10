"""Tests for the cards of spec 019, criteria 12 to 17.

Standard library only. Run from the repository root:
    python -m unittest discover -s src/assets/cards -v
"""
from __future__ import annotations

import re
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent.parent
SCRIPT = HERE / "generate.py"
SVG_DIR = HERE / "svg"
NS = {"s": "http://www.w3.org/2000/svg"}

sys.path.insert(0, str(HERE))
import generate  # noqa: E402

SUITS = ["srce", "karo", "pik", "kriz"]
ROMAN = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI",
         "XII", "XIII", "XIV", "XV", "XVI", "XVII", "XVIII", "XIX", "XX", "XXI"]
# docs/encoding.md section 1: srce and karo 4, 3, 2, 1, fant, kaval, dama, kralj;
# pik and križ 7, 8, 9, 10, fant, kaval, dama, kralj. Index marks per D176 F (a).
RED_RANKS = ["4", "3", "2", "1", "F", "C", "D", "K"]
BLACK_RANKS = ["7", "8", "9", "10", "F", "C", "D", "K"]


def expected_index(idx: int) -> tuple[str, str | None]:
    """The index mark and suit of card idx, written out by hand from encoding.md."""
    if idx <= 20:
        return ROMAN[idx], None
    if idx == 21:
        return "Š", None
    suit = SUITS[(idx - 22) // 8]
    rank = (idx - 22) % 8
    marks = RED_RANKS if suit in ("srce", "karo") else BLACK_RANKS
    return marks[rank], suit


def card_files() -> list[Path]:
    return sorted(SVG_DIR.glob("*.svg"))


def parse(path: Path) -> ET.Element:
    return ET.fromstring(path.read_text(encoding="utf-8"))


def viewbox(root: ET.Element) -> tuple[float, float]:
    _, _, w, h = (float(v) for v in root.get("viewBox").split())
    return w, h


def index_group(root: ET.Element) -> ET.Element:
    g = root.find(".//s:g[@data-part='index']", NS)
    assert g is not None, "no <g data-part='index'>"
    return g


def path_polygons(d: str) -> list[list[tuple[float, float]]]:
    """Absolute M/L/Z paths only, as the generator writes them."""
    polys, cur = [], []
    for cmd, args in re.findall(r"([MLZ])([^MLZ]*)", d):
        nums = [float(n) for n in args.replace(",", " ").split()]
        if cmd == "M":
            cur = [(nums[0], nums[1])]
        elif cmd == "L":
            cur.extend(zip(nums[0::2], nums[1::2]))
        else:
            polys.append(cur)
            cur = []
    return polys


def poly_bbox(polys) -> tuple[float, float, float, float]:
    xs = [x for p in polys for x, _ in p]
    ys = [y for p in polys for _, y in p]
    return min(xs), min(ys), max(xs), max(ys)


def inside(poly, x: float, y: float) -> bool:
    n, hit = len(poly), False
    for i in range(n):
        x1, y1 = poly[i]
        x2, y2 = poly[(i + 1) % n]
        if (y1 > y) != (y2 > y):
            xc = x1 + (y - y1) * (x2 - x1) / (y2 - y1)
            if x < xc:
                hit = not hit
    return hit


def raster(polys, size: int = 48) -> list[bool]:
    """Greyscale render of a mark: colour is dropped, only coverage is kept."""
    x0, y0, x1, y1 = poly_bbox(polys)
    s = max(x1 - x0, y1 - y0)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    out = []
    for j in range(size):
        for i in range(size):
            x = cx - s / 2 + (i + 0.5) * s / size
            y = cy - s / 2 + (j + 0.5) * s / size
            out.append(any(inside(p, x, y) for p in polys))
    return out


def iou(a: list[bool], b: list[bool]) -> float:
    inter = sum(1 for p, q in zip(a, b) if p and q)
    union = sum(1 for p, q in zip(a, b) if p or q)
    return inter / union


def luminance(hex_colour: str) -> float:
    h = hex_colour.lstrip("#")
    chans = [int(h[k:k + 2], 16) / 255 for k in (0, 2, 4)]
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in chans]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def contrast(a: str, b: str) -> float:
    la, lb = sorted((luminance(a), luminance(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


class Criterion12Files(unittest.TestCase):
    """12. generate.py, standard library only, writes 54 SVG files from one
    template and one data table, named by the card index."""

    def test_54_files_named_by_index(self):
        files = card_files()
        self.assertEqual(len(files), 54)
        for idx, f in enumerate(files):
            self.assertTrue(f.name.startswith(f"{idx:02d}-"), f.name)

    def test_names_carry_the_card(self):
        for idx, f in enumerate(card_files()):
            mark, suit = expected_index(idx)
            if suit is None:
                self.assertTrue("tarok" in f.name or "skis" in f.name, f.name)
            else:
                self.assertIn(suit, f.name)

    def test_standard_library_only(self):
        src = SCRIPT.read_text(encoding="utf-8")
        allowed = {"__future__", "argparse", "math", "sys", "pathlib", "dataclasses"}
        mods = set(re.findall(r"^\s*(?:from|import)\s+([A-Za-z_][\w]*)", src, flags=re.M))
        self.assertLessEqual(mods, allowed, mods - allowed)

    def test_one_template(self):
        src = SCRIPT.read_text(encoding="utf-8")
        self.assertEqual(src.count("<svg "), 1, "one SVG template in the script")

    def test_files_are_svg(self):
        for f in card_files():
            root = parse(f)
            self.assertEqual(root.tag, "{http://www.w3.org/2000/svg}svg", f.name)


class Criterion13Determinism(unittest.TestCase):
    """13. Two runs give identical bytes; a check fails on a differing card."""

    def run_script(self, *args: str) -> subprocess.CompletedProcess:
        return subprocess.run([sys.executable, str(SCRIPT), *args],
                              capture_output=True, text=True)

    def test_two_runs_identical(self):
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            self.assertEqual(self.run_script("--out", a).returncode, 0)
            self.assertEqual(self.run_script("--out", b).returncode, 0)
            fa, fb = sorted(Path(a).iterdir()), sorted(Path(b).iterdir())
            self.assertEqual([p.name for p in fa], [p.name for p in fb])
            for p, q in zip(fa, fb):
                self.assertEqual(p.read_bytes(), q.read_bytes(), p.name)

    def test_committed_cards_match(self):
        r = self.run_script("--check")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_check_fails_on_changed_card(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(self.run_script("--out", d).returncode, 0)
            victim = sorted(Path(d).iterdir())[7]
            victim.write_bytes(victim.read_bytes().replace(b"<title", b"<title x=\"\""))
            r = self.run_script("--check", "--out", d)
            self.assertNotEqual(r.returncode, 0)
            self.assertIn(victim.name, r.stdout + r.stderr)

    def test_check_fails_on_missing_and_extra_card(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(self.run_script("--out", d).returncode, 0)
            sorted(Path(d).iterdir())[0].unlink()
            (Path(d) / "99-extra.svg").write_text("<svg/>", encoding="utf-8")
            r = self.run_script("--check", "--out", d)
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("missing: 00-tarok-01.svg", r.stdout)
            self.assertIn("not made by the script: 99-extra.svg", r.stdout)

    def test_lf_and_utf8(self):
        for f in card_files():
            raw = f.read_bytes()
            self.assertNotIn(b"\r", raw, f.name)
            raw.decode("utf-8")


class Criterion14Marks(unittest.TestCase):
    """14. Taroks show I to XXI; škis "Š"; suit cards K D C F and numbers,
    with the suit symbol of srce, karo, pik, križ."""

    def test_index_text(self):
        for idx, f in enumerate(card_files()):
            mark, suit = expected_index(idx)
            texts = [t.text for t in index_group(parse(f)).findall("s:text", NS)]
            self.assertEqual(texts, [mark], f.name)

    def test_suit_pip_in_index(self):
        for idx, f in enumerate(card_files()):
            mark, suit = expected_index(idx)
            pip = index_group(parse(f)).find("s:path[@data-part='index-pip']", NS)
            if suit is None:
                self.assertIsNone(pip, f.name)
            else:
                self.assertIsNotNone(pip, f.name)
                self.assertEqual(pip.get("data-suit"), suit, f.name)

    def test_titles(self):
        names = {"srce": "srce", "karo": "karo", "pik": "pik", "kriz": "križ"}
        for idx, f in enumerate(card_files()):
            mark, suit = expected_index(idx)
            title = parse(f).find("s:title", NS).text
            if idx == 21:
                self.assertEqual(title, "škis")
            elif suit is None:
                self.assertEqual(title, f"tarok {mark}")
            else:
                self.assertTrue(title.startswith(names[suit] + " "), title)


class Criterion15Placement(unittest.TestCase):
    """15. The index lies in the left 35% and top 35% of the card."""

    def test_index_box(self):
        for f in card_files():
            root = parse(f)
            w, h = viewbox(root)
            g = index_group(root)
            for t in g.findall("s:text", NS):
                x, y = float(t.get("x")), float(t.get("y"))
                fs = float(t.get("font-size"))
                length = float(t.get("textLength"))
                self.assertEqual(t.get("text-anchor", "start"), "start", f.name)
                self.assertEqual(t.get("lengthAdjust"), "spacingAndGlyphs", f.name)
                self.assertGreaterEqual(x, 0, f.name)
                self.assertLessEqual(x + length, 0.35 * w, f.name)
                self.assertGreaterEqual(y - fs, 0, f.name)  # glyph top, conservative
                self.assertLessEqual(y + 0.25 * fs, 0.35 * h, f.name)  # descent
            pip = g.find("s:path[@data-part='index-pip']", NS)
            if pip is not None:
                x0, y0, x1, y1 = poly_bbox(path_polygons(pip.get("d")))
                self.assertGreaterEqual(min(x0, y0), 0, f.name)
                self.assertLessEqual(x1, 0.35 * w, f.name)
                self.assertLessEqual(y1, 0.35 * h, f.name)

    def test_index_group_not_transformed(self):
        for f in card_files():
            self.assertIsNone(index_group(parse(f)).get("transform"), f.name)


class Criterion16Contrast(unittest.TestCase):
    """16. Index contrast at least 4.5:1 against the face; suits differ by shape."""

    def test_no_colour_override_in_index(self):
        # The contrast test reads the group's fill; nothing below may change it.
        for f in card_files():
            g = index_group(parse(f))
            for el in g.iter():
                if el is g:
                    continue
                for attr in ("fill", "opacity", "fill-opacity", "style", "stroke", "class"):
                    self.assertIsNone(el.get(attr), f"{f.name}: {attr}")

    def test_no_ids(self):
        # Cards are inlined many at a time; ids would collide in the page.
        for f in card_files():
            self.assertNotIn(" id=", f.read_text(encoding="utf-8"), f.name)

    def test_contrast(self):
        # The index sits on the face, or on a tarok's band (spec 035, criterion 13).
        for f in card_files():
            root = parse(f)
            band = root.find("s:path[@data-part='band']", NS)
            ground = (band if band is not None else root.find(".//s:rect[@data-part='face']", NS)).get("fill")
            ink = index_group(root).get("fill")
            self.assertGreaterEqual(contrast(ink, ground), 4.5, f"{f.name}: {ink} on {ground}")

    def test_taroks_have_a_navy_band_behind_the_index(self):
        # Spec 035, criterion 13: a navy band at the top, covering the index box,
        # as in template C3-B; suit cards have none. White face, C3-B colours.
        for idx, f in enumerate(card_files()):
            root = parse(f)
            self.assertEqual(root.find(".//s:rect[@data-part='face']", NS).get("fill"), "#ffffff", f.name)
            bands = root.findall(".//s:path[@data-part='band']", NS)
            if idx <= 21:
                self.assertEqual(len(bands), 1, f.name)
                corner = root.find(".//s:g[@transform='rotate(180 100 150)']", NS)
                self.assertGreaterEqual(contrast(corner.get("fill"), "#ffffff"), 4.5, f.name)
                self.assertEqual(bands[0].get("fill"), "#1b2a41", f.name)
                # The band's path: its vertical extent from the V command and the corners.
                d = bands[0].get("d")
                self.assertTrue(d.startswith("M2 16A14 14 0 0 1 16 2H184"), f.name)
                bottom = float(d.split("V")[1].split("H")[0])
                self.assertGreaterEqual(bottom, 0.33 * 300, f.name)
            else:
                self.assertEqual(bands, [], f.name)
                self.assertIn(index_group(root).get("fill"), ("#1b2a41", "#c23b30"), f.name)

    def suit_marks(self) -> dict[str, list[list[bool]]]:
        marks: dict[str, list[list[bool]]] = {s: [] for s in SUITS}
        for f in card_files():
            pip = index_group(parse(f)).find("s:path[@data-part='index-pip']", NS)
            if pip is not None:
                marks[pip.get("data-suit")].append(raster(path_polygons(pip.get("d"))))
        return marks

    def test_suits_told_apart_in_greyscale(self):
        marks = self.suit_marks()
        templates = {s: m[0] for s, m in marks.items()}
        for s in SUITS:
            self.assertEqual(len(marks[s]), 8)
            for other in SUITS:
                if other != s:
                    # Measured 2026-12-01: the closest pair is pik and kriz at 0.70.
                    self.assertLess(iou(templates[s], templates[other]), 0.75,
                                    f"{s} vs {other}")
            for m in marks[s]:
                best = max(SUITS, key=lambda t: iou(m, templates[t]))
                self.assertEqual(best, s)

    def test_each_suit_has_its_own_shape(self):
        # Shape features read from the greyscale raster (48 x 48), so a swap of
        # two shapes in the generator fails here, not only in data-suit.
        n = 48

        def at(m, u, v):  # u, v in 0..1 of the mark's square
            return m[min(n - 1, int(v * n)) * n + min(n - 1, int(u * n))]

        def row_width(m, v):
            j = min(n - 1, int(v * n))
            return sum(m[j * n:(j + 1) * n])

        marks = self.suit_marks()
        for s in SUITS:
            m = marks[s][0]
            if s == "srce":  # notch at top centre, two lobes beside it, point below
                self.assertFalse(at(m, 0.5, 0.04), s)
                self.assertTrue(at(m, 0.25, 0.15) and at(m, 0.75, 0.15), s)
                self.assertLess(row_width(m, 0.97), row_width(m, 0.5) / 4, s)
            elif s == "karo":  # filled centre, empty corners, widest in the middle
                self.assertTrue(at(m, 0.5, 0.5), s)
                for u, v in ((0.08, 0.08), (0.92, 0.08), (0.08, 0.92), (0.92, 0.92)):
                    self.assertFalse(at(m, u, v), s)
                self.assertGreater(row_width(m, 0.5), 2 * row_width(m, 0.15), s)
            elif s == "pik":  # point at top, solid body, stem below
                self.assertLess(row_width(m, 0.03), row_width(m, 0.5) / 4, s)
                self.assertTrue(at(m, 0.5, 0.1), s)
                self.assertTrue(at(m, 0.5, 0.65), s)
                self.assertTrue(at(m, 0.33, 0.4) and at(m, 0.67, 0.4), s)  # solid body
            else:  # kriz: three lobes with gaps between them
                self.assertTrue(at(m, 0.5, 0.2), s)
                self.assertTrue(at(m, 0.22, 0.6) and at(m, 0.78, 0.6), s)
                self.assertFalse(at(m, 0.27, 0.27), s)
                self.assertFalse(at(m, 0.73, 0.27), s)
                self.assertFalse(at(m, 0.33, 0.4) or at(m, 0.67, 0.4), s)  # gaps

    def test_two_colour_families(self):
        # D176 E (a): two colour families; spec 035: srce and karo red, pik and križ navy.
        fills = {}
        for f in card_files():
            g = index_group(parse(f))
            pip = g.find("s:path[@data-part='index-pip']", NS)
            if pip is not None:
                fills.setdefault(pip.get("data-suit"), set()).add(g.get("fill"))
        self.assertEqual(fills["srce"], fills["karo"])
        self.assertEqual(fills["pik"], fills["kriz"])
        self.assertNotEqual(fills["srce"], fills["pik"])


class Criterion17Licence(unittest.TestCase):
    """17. CC BY 4.0; the README says so and names the script; no third-party art."""

    def test_readme(self):
        text = (HERE / "README.md").read_text(encoding="utf-8")
        self.assertIn("CC BY 4.0", text)
        self.assertIn("generate.py", text)
        self.assertIn("LICENSE-assets", text)

    def test_licence_file(self):
        text = (ROOT / "LICENSE-assets").read_text(encoding="utf-8")
        self.assertIn("CC BY 4.0", text)
        self.assertIn("src/assets/cards/", text)

    def test_files_carry_licence_and_no_external_art(self):
        for f in card_files():
            src = f.read_text(encoding="utf-8")
            self.assertIn("CC BY 4.0", src, f.name)
            self.assertNotIn("<image", src, f.name)
            self.assertNotIn("href", src, f.name)
            self.assertNotIn("<font", src, f.name)

    def test_generator_matches_module(self):
        self.assertEqual(len(generate.CARDS), 54)


if __name__ == "__main__":
    unittest.main()
