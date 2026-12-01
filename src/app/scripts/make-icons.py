"""Draws the PWA icons of Tarok trener (spec 019, criterion 57).

Two fanned cards on carbon, the front card with a clay heart. Standard
library only; the heart is the card generator's shape. Writes into
src/app/public/icons/:

    icon-192.png, icon-512.png   rounded square, transparent corners
    icon-maskable-512.png        full bleed, content inside the safe zone
    apple-touch-icon.png         180 px, full bleed

Run from the repository root:  python src\\app\\scripts\\make-icons.py
"""
from __future__ import annotations

import math
import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "src" / "app" / "public" / "icons"
sys.path.insert(0, str(ROOT / "src" / "assets" / "cards"))
import generate  # noqa: E402  (the card shapes and colours)

CARBON = (0x23, 0x1F, 0x1B)
PARCHMENT = (0xEF, 0xE5, 0xD1)
CHALK = (0xFA, 0xF6, 0xEE)
CLAY = (0xC4, 0x53, 0x2A)
EDGE = (0xD8, 0xCB, 0xB1)
SS = 4  # samples per pixel along each axis


def rounded_rect(cx, cy, w, h, r, angle_deg, n=10):
    """A rounded rectangle as a polygon, rotated about its centre."""
    pts = []
    corners = [(w / 2 - r, -h / 2 + r, -90), (w / 2 - r, h / 2 - r, 0),
               (-w / 2 + r, h / 2 - r, 90), (-w / 2 + r, -h / 2 + r, 180)]
    for ox, oy, start in corners:
        for k in range(n + 1):
            a = math.radians(start + 90 * k / n)
            pts.append((ox + r * math.cos(a), oy + r * math.sin(a)))
    return rotate(pts, cx, cy, angle_deg)


def rotate(pts, cx, cy, angle_deg):
    a = math.radians(angle_deg)
    c, s = math.cos(a), math.sin(a)
    return [(cx + x * c - y * s, cy + x * s + y * c) for x, y in pts]


def heart(cx, cy, size, angle_deg):
    poly = generate.SHAPES["srce"][0]
    pts = [((u - 0.5) * size, (v - 0.5) * size) for u, v in poly]
    return rotate(pts, cx, cy, angle_deg)


def coverage(polys, size):
    """Coverage 0..1 per pixel of the union of polygons, by scanlines."""
    sub = size * SS
    cov = [0.0] * (size * size)
    edges = []
    for poly in polys:
        n = len(poly)
        for i in range(n):
            (x1, y1), (x2, y2) = poly[i], poly[(i + 1) % n]
            edges.append((x1 * SS, y1 * SS, x2 * SS, y2 * SS))
    w = 1.0 / (SS * SS)
    for j in range(sub):
        y = j + 0.5
        xs = []
        for x1, y1, x2, y2 in edges:
            if (y1 > y) != (y2 > y):
                xs.append(x1 + (y - y1) * (x2 - x1) / (y2 - y1))
        xs.sort()
        row = (j // SS) * size
        # Even-odd spans; the shapes here never overlap themselves.
        for a, b in zip(xs[0::2], xs[1::2]):
            i0, i1 = max(0, math.ceil(a - 0.5)), min(sub, math.floor(b - 0.5) + 1)
            for i in range(i0, i1):
                cov[row + i // SS] += w
    return cov


def draw(size, full_bleed, scale):
    """Layers back to front: (polygons, colour). Coordinates in a 512 box."""
    k = size / 512
    c = 256 * k
    s = scale * k

    def card(dx, dy, angle):
        return rounded_rect(c + dx * s, c + dy * s, 190 * s, 270 * s, 22 * s, angle)

    layers = []
    if full_bleed:
        layers.append(([[(0, 0), (size, 0), (size, size), (0, size)]], CARBON))
    else:
        layers.append(([rounded_rect(c, c, size, size, 96 * k, 0, 16)], CARBON))
    back = card(-52, 8, -14)
    front = card(46, -4, 10)
    layers.append(([back], EDGE))
    layers.append(([rounded_rect(c - 52 * s, c + 8 * s, 178 * s, 258 * s, 17 * s, -14)], PARCHMENT))
    layers.append(([front], EDGE))
    layers.append(([rounded_rect(c + 46 * s, c - 4 * s, 178 * s, 258 * s, 17 * s, 10)], CHALK))
    layers.append(([heart(c + 46 * s, c - 4 * s, 112 * s, 10)], CLAY))
    return layers


def render(size, full_bleed, scale):
    rgba = [[0.0, 0.0, 0.0, 0.0] for _ in range(size * size)]
    for polys, colour in draw(size, full_bleed, scale):
        cov = coverage(polys, size)
        for p, a in enumerate(cov):
            if a <= 0:
                continue
            a = min(1.0, a)
            px = rgba[p]
            out_a = a + px[3] * (1 - a)
            for ch in range(3):
                px[ch] = (colour[ch] * a + px[ch] * px[3] * (1 - a)) / out_a if out_a else 0
            px[3] = out_a
    return rgba


def png(size, rgba):
    raw = bytearray()
    for j in range(size):
        raw.append(0)
        for i in range(size):
            r, g, b, a = rgba[j * size + i]
            raw += bytes((round(r), round(g), round(b), round(a * 255)))

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr)
            + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b""))


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    jobs = [("icon-192.png", 192, False, 1.0), ("icon-512.png", 512, False, 1.0),
            # Maskable: the cards stay inside the central 80% circle.
            ("icon-maskable-512.png", 512, True, 0.78), ("apple-touch-icon.png", 180, True, 0.9)]
    for name, size, bleed, scale in jobs:
        (OUT / name).write_bytes(png(size, render(size, bleed, scale)))
        print(f"wrote {name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
