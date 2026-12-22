"""Spec 030, criterion 6: docs/goals.md has every goal G1 to G19, each with a
status, a number and where it was measured.
Run from the repository root:  python -m unittest discover -s tools/tests -v
"""
from __future__ import annotations

import re
import unittest
from pathlib import Path

GOALS = Path(__file__).resolve().parents[2] / "docs" / "goals.md"
STATUS = ("met", "not met", "not measured")


def rows(text: str) -> dict[str, list[str]]:
    """The rows of the goals table by goal: status, number, where."""
    out: dict[str, list[str]] = {}
    for line in text.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if re.fullmatch(r"G\d+", cells[0]):
            assert cells[0] not in out, f"{cells[0]} twice"
            out[cells[0]] = cells[1:]
    return out


def missing(text: str) -> list[str]:
    """What is wrong with a goals file; empty if nothing."""
    found = rows(text)
    wrong = []
    for n in range(1, 20):
        goal = f"G{n}"
        cells = found.get(goal)
        if cells is None:
            wrong.append(f"{goal}: no row")
        elif len(cells) != 4:
            wrong.append(f"{goal}: needs goal, status, measured and where")
        else:
            _, status, measured, where = cells
            if status not in STATUS:
                wrong.append(f"{goal}: status {status!r}")
            if not measured or not where:
                wrong.append(f"{goal}: empty cell")
    return wrong


class GoalsTest(unittest.TestCase):
    def test_every_goal_is_in_the_file(self) -> None:
        self.assertEqual(missing(GOALS.read_text(encoding="utf-8")), [])

    def test_a_missing_goal_and_a_made_up_status_fail(self) -> None:
        text = GOALS.read_text(encoding="utf-8")
        cut = "\n".join(l for l in text.splitlines() if not l.startswith("| G7 "))
        self.assertEqual(missing(cut), ["G7: no row"])
        self.assertIn("G1: status 'almost'", missing(text.replace("| met |", "| almost |", 1).replace("| not met |", "| almost |", 1)))


if __name__ == "__main__":
    unittest.main()
