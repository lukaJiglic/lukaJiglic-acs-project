"""Goal G18 (spec 030, criterion 9): the points of people against the agent.
Run from the repository root:  python -m unittest discover -s tools/tests -v
"""
from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import human_games as hg  # noqa: E402


def row(deal: int, entries: list[int], **more: object) -> dict:
    return {"deal": deal, "entries": entries, "radelciAfter": [0, 0, 0, 0], "contract": 2, "declarer": 0, "record": "{}", **more}


def session(ident: str, rows: list[dict], level: str = "net", saved: int = 1, single: dict | None = None, **more: object) -> dict:
    snapshot = {"snapshot_version": 5, "engine_version": "0.7.0", "seed": ident, "level": level, "rows": rows, **more}
    if level == "net":
        snapshot = {"model": {"name": "tarok-c6", "sha256": "ab"}, "temperature": 0, **snapshot}
    s = {"id": ident, "status": "finished", "engineVersion": "0.7.0", "level": level, "snapshot": json.dumps(snapshot), "deal": 1, "score": 0, "savedAt": saved}
    return {**s, "single": single} if single else s


def export(*sessions: dict) -> dict:
    return {"format": "tarok-trener-zapisi-iger", "formatVersion": 1, "sessions": list(sessions)}


class TheDeals(unittest.TestCase):
    def test_a_deal_is_the_person_less_the_mean_of_the_three_agents(self) -> None:
        deals, _ = hg.deals(export(session("1", [row(1, [30, 0, -30, 0]), row(2, [0, 60, 60, 60])])))
        self.assertEqual([d.margin for d in deals], [40, -60])
        self.assertEqual([d.points for d in deals], [30, 0])

    def test_only_deals_against_the_agent_count(self) -> None:
        deals, out = hg.deals(export(session("1", [row(1, [9, 0, 0, 0])], level="rules"), session("2", [row(1, [3, 0, 0, 0])])))
        self.assertEqual([d.points for d in deals], [3])
        self.assertEqual(out["another level"], 1)

    def test_help_is_marked(self) -> None:
        deals, _ = hg.deals(export(
            session("1", [row(1, [1, 0, 0, 0]), row(2, [2, 0, 0, 0], hints=[7])]),
            session("2", [row(1, [3, 0, 0, 0])], coach="strict"),
        ))
        self.assertEqual([d.helped for d in deals], [False, True, True])

    def test_the_step_the_model_and_the_rules_are_kept(self) -> None:
        deals, _ = hg.deals(export(
            session("1", [row(1, [1, 0, 0, 0])], temperature=100),
            session("2", [row(1, [1, 0, 0, 0])], rules=hg.DEFAULT_RULES),
            session("3", [row(1, [1, 0, 0, 0])], rules=hg.DEFAULT_RULES.replace("S14=a", "S14=b")),
        ))
        self.assertEqual([(d.model, d.temperature, d.default_rules) for d in deals], [("tarok-c6", 100, True), ("tarok-c6", 0, True), ("tarok-c6", 0, False)])

    def test_an_old_session_without_a_temperature_played_at_one(self) -> None:
        old = session("1", [row(1, [1, 0, 0, 0])])
        snapshot = json.loads(old["snapshot"])
        del snapshot["temperature"]
        self.assertEqual(hg.deals(export({**old, "snapshot": json.dumps(snapshot)}))[0][0].temperature, 100)

    def test_cards_seen_before_count_once_and_shared_deals_never(self) -> None:
        day = {"kind": "daily", "key": "d", "day": "2026-12-30"}
        deals, out = hg.deals(export(
            session("92-b", [row(1, [5, 0, 0, 0])], saved=2, seed="92"),
            session("92-a", [row(1, [4, 0, 0, 0])], saved=1, seed="92"),
            session("6", [row(1, [6, 0, 0, 0])], saved=3, single=day),
            session("7", [row(1, [7, 0, 0, 0])], saved=4, single=day),
            session("8", [row(1, [8, 0, 0, 0])], single={"kind": "shared", "key": "s"}),
        ))
        self.assertEqual([d.points for d in deals], [4, 6])
        self.assertEqual((out["cards seen before"], out["a shared deal"]), (2, 1))

    def test_a_seed_played_again_counts_from_the_first_new_deal(self) -> None:
        deals, out = hg.deals(export(
            session("a", [row(1, [1, 0, 0, 0])], saved=1, seed="92"),
            session("b", [row(1, [2, 0, 0, 0]), row(2, [3, 0, 0, 0])], saved=2, seed="92"),
        ))
        self.assertEqual([d.points for d in deals], [1, 3])
        self.assertEqual(out["cards seen before"], 1)

    def test_cards_seen_at_another_level_or_in_an_unfinished_deal_are_known(self) -> None:
        for before in (
            session("a", [row(1, [1, 0, 0, 0])], level="rules", seed="92"),
            session("a", [], seed="92", current={"deal": 1, "actions": [3]}),
        ):
            deals, out = hg.deals(export(before, session("b", [row(1, [2, 0, 0, 0])], saved=2, seed="92")))
            self.assertEqual((deals, out["cards seen before"]), ([], 1))

    def test_the_deal_under_way_does_not_hide_its_own_row(self) -> None:
        both = session("a", [row(1, [1, 0, 0, 0])], current={"deal": 1, "actions": [3]})
        self.assertEqual(len(hg.deals(export(both))[0]), 1)

    def test_a_session_without_a_finished_deal_is_nothing(self) -> None:
        self.assertEqual(hg.deals(export(session("1", [])))[0], [])

    def test_a_snapshot_without_rows_is_nothing(self) -> None:
        self.assertEqual(hg.deals(export({"id": "1", "savedAt": 1, "level": "net", "snapshot": "{}"}))[0], [])

    def test_another_file_is_refused(self) -> None:
        with self.assertRaises(hg.NotAnExport):
            hg.deals({"format": "other", "sessions": []})


class TheNumbers(unittest.TestCase):
    def test_mean_and_standard_error_by_hand(self) -> None:
        # 1, 2, 3, 4: mean 2.5, sample variance 5/3, se = sqrt(5/3/4) = 0.6455.
        got = hg.summary([1, 2, 3, 4])
        self.assertEqual((got["deals"], got["mean"]), (4, 2.5))
        self.assertAlmostEqual(got["standard_error"], 0.6455, places=4)

    def test_one_deal_has_no_error_and_none_no_mean(self) -> None:
        self.assertEqual(hg.summary([7]), {"deals": 1, "mean": 7, "standard_error": None})
        self.assertEqual(hg.summary([]), {"deals": 0, "mean": None, "standard_error": None})


class TheReport(unittest.TestCase):
    def people(self, *counts: int) -> dict:
        return hg.report([export(*[session(f"{p}-{k}", [row(1, [k, 0, 0, 0])]) for k in range(n)]) for p, n in enumerate(counts)])

    def test_the_goal_needs_thirty_deals_and_two_people(self) -> None:
        self.assertTrue(self.people(15, 15)["goal_met"])
        self.assertFalse(self.people(15, 14)["goal_met"])
        self.assertFalse(self.people(40)["goal_met"])
        self.assertFalse(self.people(40, 0)["goal_met"])

    def test_the_output_holds_these_keys_and_nothing_that_names_a_person(self) -> None:
        out = self.people(1, 2)
        self.assertEqual(set(out), {"goal", "unit", "goal_met", "deals", "groups", "people"})
        self.assertEqual([p["person"] for p in out["people"]], ["A", "B"])
        for p in out["people"]:
            self.assertEqual(set(p), {"person", "deals", "groups", "left_out"})
            for g in p["groups"]:
                self.assertEqual(set(g), {"model", "temperature_hundredths", "rules", "help", "deals", "mean", "standard_error"})

    def test_deals_that_cannot_be_compared_stand_apart(self) -> None:
        own = hg.DEFAULT_RULES.replace("S14=a", "S14=b")
        out = hg.report([export(
            session("1", [row(1, [0, 0, 0, 0]), row(2, [10, 0, 0, 0]), row(3, [90, 0, 0, 0], hints=[1])]),
            session("2", [row(1, [30, 0, 0, 0])], temperature=100),
            session("3", [row(1, [40, 0, 0, 0])], rules=own),
            session("4", [row(1, [50, 0, 0, 0])], model={"name": "tarok-c7", "sha256": "cd"}),
        )])
        got = {(g["model"], g["temperature_hundredths"], g["rules"], g["help"]): (g["deals"], g["mean"]) for g in out["groups"]}
        self.assertEqual(got, {
            ("tarok-c6", 0, "default", False): (2, 5),
            ("tarok-c6", 0, "default", True): (1, 90),
            ("tarok-c6", 100, "default", False): (1, 30),
            ("tarok-c6", 0, "other", False): (1, 40),
            ("tarok-c7", 0, "default", False): (1, 50),
        })
        self.assertEqual(out["deals"], 6)

    def test_a_file_of_the_app_itself(self) -> None:
        # Two sessions of the real module, the records cut out: one plain, one coached and closed.
        real = json.loads((Path(__file__).parent / "data" / "zapisi-iger.json").read_text(encoding="utf-8"))
        out = hg.report([real])
        self.assertEqual([(g["rules"], g["help"], g["deals"]) for g in out["groups"]], [("default", False, 2), ("default", True, 1)])

    def test_the_same_session_of_two_people_is_refused(self) -> None:
        one = export(session("1", [row(1, [1, 0, 0, 0])]))
        with self.assertRaises(hg.NotAnExport):
            hg.report([one, one])

    def test_the_command_writes_the_file(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            files = []
            for p in "xy":
                files.append(Path(folder, f"{p}.json"))
                files[-1].write_text(json.dumps(export(session(p, [row(1, [3, 0, 0, 0])]))), encoding="utf-8")
            out = Path(folder, "out.json")
            self.assertEqual(hg.main([*map(str, files), "--out", str(out)]), 0)
            self.assertEqual(json.loads(out.read_text(encoding="utf-8"))["deals"], 2)
            files[0].write_text("no", encoding="utf-8")
            self.assertEqual(hg.main([str(files[0]), "--out", str(out)]), 1)


if __name__ == "__main__":
    unittest.main()
