"""Tests for tools/eval_ladder.py: criteria 4 (E1) and 15 (E8) of
docs/specs/033-evaluation-suite.md. Written from the criteria before the code.

Run from the repository root:  python -m unittest discover -s tools/tests -v
"""
from __future__ import annotations

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent.parent
ROOT = TOOLS.parent
sys.path.insert(0, str(TOOLS))

import eval_ladder as el  # noqa: E402


def seating(contract, declarer, entries):
    return {"contract": contract, "declarer": declarer, "entries": entries,
            "rewards": [e / 50 for e in entries]}


def deal(d, a_rows, b_rows):
    """a_rows[k] and b_rows[k]: (contract, declarer, entries) of seating k
    and 4 + k."""
    return {"d": d, "deal_seed": str(d), "dealer": 0,
            "seatings": [seating(*r) for r in a_rows] + [seating(*r) for r in b_rows]}


class Seeds(unittest.TestCase):
    def test_c04_one_seed_per_opponent_none_a_training_seed(self):
        seeds = [o.seed for o in el.OPPONENTS]
        self.assertEqual(len(seeds), len(set(seeds)))
        self.assertEqual([o.name for o in el.OPPONENTS],
                         ["random", "silent-random", "rule-v0", "tarok-c1", "tarok-c2"])
        trained = set()
        for path in (ROOT / "src/train/configs").glob("*.toml"):
            for m in re.finditer(r"^seed\s*=\s*(\d+)", path.read_text(encoding="utf-8"), re.M):
                trained.add(int(m.group(1)))
        self.assertTrue(trained)
        self.assertFalse(set(seeds) & trained)

    def test_c04_the_seeds_differ_from_earlier_arena_matches(self):
        # Seeds in the names of the arena's summary files in src/bots/results
        # (top level only). The Python evaluations of src/train are not
        # covered here; their seeds were checked by hand on 2026-12-10.
        used = set()
        for path in (ROOT / "src/bots/results").glob("*.json"):
            m = re.search(r"-(\d{4,})(?:-deals)?\.json$", path.name)
            if m:
                used.add(int(m.group(1)))
        self.assertFalse({o.seed for o in el.OPPONENTS} & used)


class Commands(unittest.TestCase):
    def test_c04_the_arena_line_of_a_net_opponent(self):
        model = Path("models/x/model.safetensors")
        opp = next(o for o in el.OPPONENTS if o.name == "tarok-c2")
        args = el.arena_args(model, opp, Path("out/x-vs-tarok-c2"), deals=10_000)
        line = " ".join(args)
        for part in ["--a net", "--a-choice likely-before-play", "--b net",
                     "--b-choice likely-before-play", "--deals 10000",
                     f"--seed {opp.seed}", "--b-model"]:
            self.assertIn(part, line)

    def test_c04_the_arena_line_of_a_fixed_bot(self):
        opp = next(o for o in el.OPPONENTS if o.name == "silent-random")
        line = " ".join(el.arena_args(Path("m.safetensors"), opp, Path("o"), deals=5))
        self.assertIn("--b silent-random", line)
        self.assertNotIn("--b-choice", line)
        self.assertNotIn("--b-model", line)

    def test_c04_a_model_is_not_matched_against_itself(self):
        names = [o.name for o in el.opponents_for(ROOT / "models/tarok-c2/model.safetensors")]
        self.assertNotIn("tarok-c2", names)
        self.assertIn("tarok-c1", names)


class Ladder(unittest.TestCase):
    def test_c04_a_row_holds_h_its_interval_and_points_per_deal(self):
        summary = {"seed": 7, "deals": 100, "engine_version": "0.5.1", "seconds": 3.0,
                   "statistics": {"h": {"mean": 0.04, "low": 0.01, "high": 0.07}}}
        row = el.ladder_row("rule-v0", summary)
        self.assertEqual(row["opponent"], "rule-v0")
        self.assertAlmostEqual(row["h"], 0.04)
        self.assertAlmostEqual(row["points_per_deal"], 2.0)
        self.assertAlmostEqual(row["points_low"], 0.5)
        self.assertAlmostEqual(row["points_high"], 3.5)
        self.assertEqual((row["seed"], row["deals"], row["engine_version"]), (7, 100, "0.5.1"))
        text = el.ladder_table([row])
        self.assertIn("rule-v0", text)
        self.assertIn("+2.00", text)


class Paired(unittest.TestCase):
    def deals(self):
        # Deal 0: seat 0 declares ena as A (+30) and as B (-20): A - B = 50.
        # The other seats do not declare; their entries are equal: A - B = 0.
        a0 = [("ena", 0, [30, 0, 0, 0]), ("ena", 0, [30, 0, 0, 0]),
              ("ena", 0, [30, 0, 0, 0]), ("ena", 0, [30, 0, 0, 0])]
        b0 = [("ena", 0, [-20, 0, 0, 0]), ("ena", 0, [-20, 0, 0, 0]),
              ("ena", 0, [-20, 0, 0, 0]), ("ena", 0, [-20, 0, 0, 0])]
        # Deal 1: klop in all seatings; seat 2 loses 10 more as A.
        a1 = [("klop", None, [0, 0, -10, 10])] * 4
        b1 = [("klop", None, [0, 0, 0, 10])] * 4
        # Deal 2: seat 1 declares dve as A; as B, seat 3 declares tri.
        a2 = [("dve", 1, [0, 40, 0, 0])] * 4
        b2 = [("tri", 3, [0, 0, 0, 25])] * 4
        return {"seed": 1, "deals": [deal(0, a0, b0), deal(1, a1, b1), deal(2, a2, b2)]}

    def test_c15_pairs_are_by_deal_and_seat_on_the_same_cards(self):
        pairs = el.pairs(self.deals())
        self.assertEqual(len(pairs), 12)
        p = next(x for x in pairs if x.deal == 0 and x.seat == 0)
        self.assertEqual((p.a_contract, p.b_contract, p.diff), ("ena", "ena", 50))
        p = next(x for x in pairs if x.deal == 0 and x.seat == 1)
        self.assertEqual((p.a_contract, p.b_contract, p.diff), (None, None, 0))
        p = next(x for x in pairs if x.deal == 1 and x.seat == 2)
        self.assertEqual((p.a_contract, p.b_contract, p.diff), ("klop", "klop", -10))
        p = next(x for x in pairs if x.deal == 2 and x.seat == 1)
        self.assertEqual((p.a_contract, p.b_contract, p.diff), ("dve", None, 40))
        p = next(x for x in pairs if x.deal == 2 and x.seat == 3)
        self.assertEqual((p.a_contract, p.b_contract, p.diff), (None, "tri", -25))

    def test_c15_grouped_by_the_contract_declared_as_a_and_as_b(self):
        groups = el.by_contract(el.pairs(self.deals()))
        as_a = {g["contract"]: g for g in groups["as_a"]}
        as_b = {g["contract"]: g for g in groups["as_b"]}
        self.assertEqual(as_a["ena"]["count"], 1)
        self.assertAlmostEqual(as_a["ena"]["mean"], 50)
        self.assertEqual(as_a["klop"]["count"], 4)
        self.assertAlmostEqual(as_a["klop"]["mean"], -2.5)
        self.assertEqual(as_a["dve"]["count"], 1)
        self.assertEqual(as_b["tri"]["count"], 1)
        self.assertAlmostEqual(as_b["tri"]["mean"], -25)
        # The relative column comes from the rewards (here entries / 50).
        self.assertAlmostEqual(as_a["ena"]["rel_mean"], 50)
        # Contracts in ladder order with the engine's names, "none" last.
        names = [g["contract"] for g in groups["as_a"]]
        self.assertEqual(names, ["klop", "dve", "ena", "none"])
        self.assertEqual(el.ORDER.index("berac"), 7)
        # A seat that declared nothing is its own row; the counts add up.
        self.assertEqual(sum(g["count"] for g in groups["as_a"]), 12)
        self.assertEqual(sum(g["count"] for g in groups["as_b"]), 12)
        self.assertIn("none", as_a)

    def test_c15_the_interval_is_mean_plus_minus_196_se(self):
        lo, hi = el.interval([1.0, 3.0])[1:]
        # sd = sqrt(2), se = 1
        self.assertAlmostEqual(lo, 2 - 1.96)
        self.assertAlmostEqual(hi, 2 + 1.96)
        self.assertEqual(el.interval([4.0])[1:], (None, None))

    def test_c15_the_paired_table_reads_a_deals_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "x-deals.json"
            path.write_text(json.dumps(self.deals()), encoding="utf-8")
            out = el.paired_from_file(path)
        self.assertEqual(out["seed"], 1)
        self.assertEqual(out["pairs"], 12)
        text = el.paired_table("rule-v0", out)
        self.assertIn("ena", text)
        self.assertIn("klop", text)


class Rules(unittest.TestCase):
    """Spec 036, criterion 19: --rules PRESET|SPEC, the Default by default."""

    def test_c19_the_default_keeps_the_arena_line_and_the_file_names(self):
        opp = next(o for o in el.OPPONENTS if o.name == "rule-v0")
        line = " ".join(el.arena_args(Path("m.safetensors"), opp, Path("o"), deals=5))
        self.assertNotIn("--rules", line)
        self.assertEqual(el.rules_tag("default"), "")

    def test_c19_other_rules_go_to_the_arena_and_into_the_file_names(self):
        opp = next(o for o in el.OPPONENTS if o.name == "rule-v0")
        args = el.arena_args(Path("m.safetensors"), opp, Path("o"), deals=5, rules="pagat")
        self.assertEqual(args[args.index("--rules") + 1], "pagat")
        self.assertEqual(el.rules_tag("pagat"), "-rules-pagat")
        self.assertEqual(el.rules_tag("S14=b, S25=b"), "-rules-S14b-S25b")
        # One rule set, one name: the order and the Default's values do not count.
        self.assertEqual(el.rules_tag("S25=b,S14=b,S40=a"), "-rules-S14b-S25b")
        self.assertEqual(el.rules_tag("S14=a"), "")
        for bad in ("nopreset", "S99=a", "S14=", "S14=b,S14=a"):
            with self.assertRaises(ValueError):
                el.rules_tag(bad)

    def test_c19_a_row_names_the_rules_and_an_old_summary_is_the_default(self):
        summary = {"seed": 7, "deals": 100, "engine_version": "0.6.0", "seconds": 3.0,
                   "statistics": {"h": {"mean": 0.04, "low": 0.01, "high": 0.07}}}
        self.assertEqual(el.ladder_row("rule-v0", summary)["rules"], "default")
        summary["rules"] = {"preset": "custom", "text": "S6=b,S14=b"}
        self.assertEqual(el.ladder_row("rule-v0", summary)["rules"], "custom: S6=b,S14=b")
        summary["rules"] = {"preset": "pagat", "text": "S6=b,S14=a"}
        self.assertEqual(el.ladder_row("rule-v0", summary)["rules"], "pagat")


if __name__ == "__main__":
    unittest.main()
