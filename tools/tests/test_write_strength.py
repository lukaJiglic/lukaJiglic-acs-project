"""Tests for tools/write_strength.py (spec 022, criteria 18 and 19).

Run from the repository root:  python -m unittest discover -s tools/tests -v
Standard library only. The real match file lives with its training run,
which is not in the repository; the test of the committed file is skipped
where it is missing.
"""
from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import write_strength as ws  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
MODEL = ROOT / "models" / "tarok-c1"
STRENGTH = json.loads((MODEL / "strength.json").read_text(encoding="utf-8"))


def match_file(folder: Path, unit: str = "(own entry - mean of the other three) / 50") -> Path:
    path = folder / "match.json"
    path.write_text(
        json.dumps(
            {
                "b_name": "rule-v0",
                "deals": 10000,
                "seatings": 8,
                "seed": 12100,
                "unit": unit,
                "statistics": {"h": {"mean": 0.07, "low": 0.064, "high": 0.076, "sd": 0.3}},
            }
        ),
        encoding="utf-8",
    )
    return path


class Criterion18Strength(unittest.TestCase):
    def test_points_are_h_times_50(self):
        with tempfile.TemporaryDirectory() as d:
            s = ws.strength(match_file(Path(d)), MODEL)
        self.assertEqual(s["model"], "tarok-c1")
        self.assertEqual(s["opponent"], "rule-v0")
        self.assertEqual(s["deals"], 10000)
        self.assertAlmostEqual(s["points_per_deal"]["mean"], 3.5)
        self.assertAlmostEqual(s["points_per_deal"]["low"], 3.2)
        self.assertAlmostEqual(s["points_per_deal"]["high"], 3.8)
        self.assertEqual(s["date"], STRENGTH["date"])

    def test_another_unit_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(SystemExit):
                ws.strength(match_file(Path(d), unit="points"), MODEL)

    def test_the_committed_file_is_consistent(self):
        for k in ("mean", "low", "high"):
            self.assertAlmostEqual(STRENGTH["points_per_deal"][k], STRENGTH["h"][k] * 50, places=12)

    @unittest.skipUnless((ROOT / STRENGTH["source"]).exists(), "the match file is not in this checkout")
    def test_check_agrees_with_the_match_file(self):
        code = ws.main(["--match", str(ROOT / STRENGTH["source"]), "--model", str(MODEL), "--check"])
        self.assertEqual(code, 0)


if __name__ == "__main__":
    unittest.main()
