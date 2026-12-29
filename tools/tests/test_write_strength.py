"""Tests for tools/write_strength.py (spec 022, criteria 18 and 19; spec 032,
criteria 8 and 28).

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
        self.assertEqual(STRENGTH["model"], "tarok-c1")
        self.assertTrue(STRENGTH["steps"])
        temperatures = [step["temperature_hundredths"] for step in STRENGTH["steps"]]
        self.assertEqual(temperatures, sorted(set(temperatures)), "strongest first, each T once")
        for step in STRENGTH["steps"]:
            for k in ("mean", "low", "high"):
                self.assertAlmostEqual(step["points_per_deal"][k], step["h"][k] * 50, places=12)
            self.assertEqual(ws.hundredths_of_choice(step["choice"]), step["temperature_hundredths"])

    def test_an_arena_summary_is_read_with_its_choice_rule(self):
        arena = {
            "a": "net:../../models/tarok-c1/model.safetensors:likely-before-play",
            "b": "rule-v0",
            "deals": 10000,
            "seatings": 8,
            "seed": 32100,
            "unit": "reward of training: (own entry - mean of the other three) / 50",
            "statistics": {"h": {"mean": 0.08, "low": 0.07, "high": 0.09, "sd": 0.3}},
        }
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "arena.json"
            path.write_text(json.dumps(arena), encoding="utf-8")
            s = ws.strength(path, MODEL)
            self.assertEqual(s["opponent"], "rule-v0")
            self.assertEqual(s["choice"], "likely-before-play")
            self.assertAlmostEqual(s["points_per_deal"]["mean"], 4.0)
            arena["a"] = "net:../../models/tarok-c1/model.safetensors"
            path.write_text(json.dumps(arena), encoding="utf-8")
            self.assertEqual(ws.strength(path, MODEL)["choice"], "draw")
            arena["a"] = "net:../../models/tarok-c1/model.safetensors:greedy"
            path.write_text(json.dumps(arena), encoding="utf-8")
            with self.assertRaises(SystemExit):
                ws.strength(path, MODEL)
            # A's weights must be the model folder's own file.
            arena["a"] = "net:../../models/tarok-c2/model.safetensors:likely-before-play"
            path.write_text(json.dumps(arena), encoding="utf-8")
            with self.assertRaises(SystemExit):
                ws.strength(path, MODEL)
            arena["a"], arena["b"] = "net:m.safetensors", "net:m.safetensors:draw"
            path.write_text(json.dumps(arena), encoding="utf-8")
            with self.assertRaises(SystemExit):
                ws.strength(path, MODEL)
            arena["a"], arena["b"] = "rule-v0", "net:m.safetensors"
            path.write_text(json.dumps(arena), encoding="utf-8")
            with self.assertRaises(SystemExit):
                ws.strength(path, MODEL)

    def test_the_python_evaluators_file_has_no_choice(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertNotIn("choice", ws.strength(match_file(Path(d)), MODEL))

    @unittest.skipUnless(
        all((ROOT / step["source"]).exists() for step in STRENGTH.get("steps", [])),
        "a match file is not in this checkout",
    )
    def test_check_agrees_with_the_match_files(self):
        argv = ["--model", str(MODEL), "--check"]
        for step in STRENGTH["steps"]:
            argv += ["--step", ws.format_hundredths(step["temperature_hundredths"]), step["name"], str(ROOT / step["source"])]
        self.assertEqual(ws.main(argv), 0)


def arena_file(folder: Path, name: str, a: str, h: float = 0.08) -> Path:
    path = folder / name
    path.write_text(
        json.dumps(
            {
                "a": a,
                "b": "rule-v0",
                "deals": 10000,
                "seatings": 8,
                "seed": 32100,
                "unit": "reward of training: (own entry - mean of the other three) / 50",
                "statistics": {"h": {"mean": h, "low": h - 0.006, "high": h + 0.006, "sd": 0.3}},
            }
        ),
        encoding="utf-8",
    )
    return path


NET = "net:../../models/tarok-c1/model.safetensors"


class Spec032Criterion28Steps(unittest.TestCase):
    def test_the_rule_names_map_to_temperatures(self):
        self.assertEqual(ws.hundredths_of_choice("likely-everywhere"), 0)
        self.assertEqual(ws.hundredths_of_choice("likely-before-play"), 100)
        self.assertEqual(ws.hundredths_of_choice("tempered-0"), 0)
        self.assertEqual(ws.hundredths_of_choice("tempered-0.5"), 50)
        self.assertEqual(ws.hundredths_of_choice("tempered-2.05"), 205)
        self.assertEqual(ws.hundredths_of_choice("tempered-10"), 1000)
        for no_t in ("draw", "drop-under-10", None):
            self.assertIsNone(ws.hundredths_of_choice(no_t))
        for bad in ("tempered-11", "tempered-0.005", "tempered--1", "tempered-nan", "tempered-"):
            with self.assertRaises(SystemExit):
                ws.hundredths_of_choice(bad)

    def test_temperatures_parse_and_format_as_the_bots_crate(self):
        for text, hundredths in (("0", 0), ("0.5", 50), ("0.50", 50), ("1", 100), ("2.05", 205), ("10", 1000)):
            self.assertEqual(ws.parse_hundredths(text), hundredths, text)
        for hundredths, text in ((0, "0"), (1, "0.01"), (50, "0.5"), (150, "1.5"), (205, "2.05"), (1000, "10")):
            self.assertEqual(ws.format_hundredths(hundredths), text)
        for bad in ("-1", "nan", "10.01", "0.005", ".5", "1.", "1e1", "+1", ""):
            self.assertIsNone(ws.parse_hundredths(bad), bad)

    def test_an_arena_file_of_a_tempered_rule_is_read(self):
        with tempfile.TemporaryDirectory() as d:
            s = ws.strength(arena_file(Path(d), "t.json", f"{NET}:tempered-1.5"), MODEL)
        self.assertEqual(s["choice"], "tempered-1.5")

    def test_the_apps_net_is_read_with_its_search_and_home_suits(self):
        # Spec 040: the strongest step searches, every step reads the called suit as pik.
        self.assertEqual(ws.hundredths_of_choice("search"), 0)
        # Spec 044 (D384): the search on draws that fit the guess is T = 0 too.
        self.assertEqual(ws.hundredths_of_choice("likely-512-0.5"), 0)
        for wrong in ("likely-512", "likely-64-0.5", "likely-0512-0.5", "likely-512-0.50", "likely-512-05", "likely-512-11"):
            self.assertIsNone(ws.hundredths_of_choice(wrong), wrong)
        for rule, choice in ((":search", "search"), (":likely-512-0.5", "likely-512-0.5"), (":tempered-3", "tempered-3"), ("", "draw")):
            with tempfile.TemporaryDirectory() as d:
                s = ws.strength(arena_file(Path(d), "t.json", f"{NET}:home-suits{rule}"), MODEL)
            self.assertEqual(s["choice"], choice)
        for bad in (f"{NET}:search:home-suits", f"{NET}:home-suits:greedy"):
            with tempfile.TemporaryDirectory() as d, self.assertRaises(SystemExit):
                ws.strength(arena_file(Path(d), "t.json", bad), MODEL)

    def test_the_exact_search_with_a_belief_network(self):
        self.assertEqual(ws.hundredths_of_choice("exact-0.67-128-2"), 0)
        for wrong in ("exact-0.67-128", "exact-0.670-128-2", "exact-0.67-0-2", "exact-0.67-128-2-1", "exact-x-128-2"):
            self.assertIsNone(ws.hundredths_of_choice(wrong), wrong)
        with tempfile.TemporaryDirectory() as d:
            model = Path(d) / "tarok-c1"
            model.mkdir()
            (model / "MODEL.md").write_text((MODEL / "MODEL.md").read_text(encoding="utf-8"), encoding="utf-8")
            used = Path(d) / "packed.safetensors"
            used.write_bytes(b"guess")
            name = f"net:models/tarok-c1/model.safetensors+{used.as_posix()}:home-suits:exact-0.67-128-2"
            path = arena_file(Path(d), "t.json", name)
            with self.assertRaises(SystemExit):  # the folder has no belief network
                ws.strength(path, model)
            (model / "belief.safetensors").write_bytes(b"another")
            with self.assertRaises(SystemExit):
                ws.strength(path, model)
            (model / "belief.safetensors").write_bytes(b"guess")
            self.assertEqual(ws.strength(path, model)["choice"], "exact-0.67-128-2")
            without = arena_file(Path(d), "w.json", f"{NET}:home-suits:exact-0.67-128-2")
            with self.assertRaises(SystemExit):  # the folder has one, the match had none
                ws.strength(without, model)
            step = arena_file(Path(d), "s.json", f"{NET}:home-suits:tempered-1.5")
            self.assertEqual(ws.strength(step, model)["choice"], "tempered-1.5")

    def test_the_steps_are_written_strongest_first(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            out = ws.steps(
                [
                    (150, "level.net.step.c", arena_file(d, "c.json", f"{NET}:tempered-1.5", 0.06)),
                    (0, "level.net.step.a", arena_file(d, "a.json", f"{NET}:likely-everywhere", 0.106)),
                    (100, "level.net.step.b", arena_file(d, "b.json", f"{NET}:likely-before-play", 0.094)),
                ],
                MODEL,
            )
        self.assertEqual(out["model"], "tarok-c1")
        self.assertEqual(out["date"], STRENGTH["date"])
        self.assertEqual([s["temperature_hundredths"] for s in out["steps"]], [0, 100, 150])
        self.assertEqual([s["name"] for s in out["steps"]], ["level.net.step.a", "level.net.step.b", "level.net.step.c"])
        first = out["steps"][0]
        self.assertEqual(first["choice"], "likely-everywhere")
        self.assertAlmostEqual(first["points_per_deal"]["mean"], 5.3)
        for key in ("h", "points_per_deal", "seed", "deals", "seatings", "opponent", "source", "source_sha256"):
            self.assertIn(key, first)
        self.assertNotIn("model", first)
        self.assertNotIn("date", first)

    def test_a_file_whose_rule_does_not_give_the_step_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            wrong = arena_file(d, "w.json", f"{NET}:likely-before-play")
            with self.assertRaises(SystemExit):
                ws.steps([(0, "level.net.step.a", wrong)], MODEL)
            drawn = arena_file(d, "x.json", NET)
            with self.assertRaises(SystemExit):
                ws.steps([(100, "level.net.step.b", drawn)], MODEL)
            with self.assertRaises(SystemExit):
                ws.steps([(100, "level.net.step.b", match_file(d))], MODEL)

    def test_two_steps_of_one_temperature_or_one_name_are_refused(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            a = arena_file(d, "a.json", f"{NET}:likely-everywhere")
            t = arena_file(d, "t.json", f"{NET}:tempered-0")
            b = arena_file(d, "b.json", f"{NET}:likely-before-play")
            with self.assertRaises(SystemExit):
                ws.steps([(0, "level.net.step.a", a), (0, "level.net.step.b", t)], MODEL)
            with self.assertRaises(SystemExit):
                ws.steps([(0, "level.net.step.a", a), (100, "level.net.step.a", b)], MODEL)
            with self.assertRaises(SystemExit):
                ws.steps([], MODEL)

    def test_main_writes_and_checks_the_steps(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            model = d / "tarok-c1"
            model.mkdir()
            (model / "MODEL.md").write_text("Exported on 2026-12-05.\n", encoding="utf-8")
            a = arena_file(d, "a.json", f"{NET}:likely-everywhere")
            c = arena_file(d, "c.json", f"{NET}:tempered-2", 0.05)
            argv = ["--model", str(model), "--step", "0", "level.net.step.a", str(a), "--step", "2", "level.net.step.c", str(c)]
            self.assertEqual(ws.main(argv), 0)
            written = json.loads((model / "strength.json").read_text(encoding="utf-8"))
            self.assertEqual([s["temperature_hundredths"] for s in written["steps"]], [0, 200])
            self.assertEqual(ws.main(argv + ["--check"]), 0)
            c.write_text(c.read_text(encoding="utf-8").replace("0.05", "0.04"), encoding="utf-8")
            self.assertEqual(ws.main(argv + ["--check"]), 1)
            self.assertEqual(ws.main(["--model", str(model), "--step", "0.005", "level.net.step.a", str(a)]), 2)


if __name__ == "__main__":
    unittest.main()
