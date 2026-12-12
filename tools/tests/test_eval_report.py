"""Tests for tools/eval_report.py: criteria 12 (E6) and 18 of
docs/specs/033-evaluation-suite.md. Written from the criteria before the code:
one section per part, each table with its seed, its size and the engine
version; a part without its file is named as not run; the run times of the
parts and their total.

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

import eval_report as er  # noqa: E402

ENGINE = "9.9.9"


def stats(mean, se=0.5):
    return {"n": 10, "mean": mean, "se": se, "low": mean - 1.96 * se, "high": mean + 1.96 * se}


def kind(name, n, loss):
    return {"kind": name, "positions": n, "loss": stats(loss), "loss_cross_fitted": stats(loss / 2),
            "mean_noise": 0.4, "share_over_5": 0.25, "share_over_5_cross_fitted": 0.1,
            "share_chosen_is_best": 0.6, "mean_candidates": 4.0, "mean_legal": 9.0,
            "worst_ten": [{"deal": 3, "step": 7, "seat": 1, "legal": 9, "chosen": "Play(XXI)",
                           "best": "Play(I)", "loss": 31.5, "loss_cross_fitted": 20.0,
                           "noise": 3.0, "means": []}]}


def arena(seed, h, seconds, label="search:32:8"):
    return {"a": "net:x", "b": label, "seed": seed, "deals": 1000, "seatings": 8,
            "engine_version": ENGINE, "seconds": seconds, "threads": 6,
            "statistics": {"h": {"mean": h, "low": h - 0.1, "high": h + 0.1}},
            "search": {"budget": {"redraws_per_action": 32, "cap_on_actions": 8},
                       "seconds_per_searched_decision": 0.0044, "decisions_searched": 100}}


def write_dir(d: Path, parts: set[str]) -> None:
    def put(name, data):
        (d / name).write_text(json.dumps(data), encoding="utf-8")

    if "E1" in parts:
        put("ladder.json", {"label": "m", "choice": "likely-before-play", "rows": [
            {"opponent": "random", "h": 25.4, "h_low": 25.1, "h_high": 25.7,
             "points_per_deal": 1270.7, "points_low": 1256.5, "points_high": 1285.0,
             "seed": 33101, "deals": 10000, "engine_version": ENGINE, "seconds": 523.0},
            {"opponent": "rule-v0", "h": 0.089, "h_low": 0.083, "h_high": 0.095,
             "points_per_deal": 4.47, "points_low": 4.17, "points_high": 4.76,
             "seed": 33103, "deals": 10000, "engine_version": ENGINE, "seconds": 899.5}]})
    if "E8" in parts:
        row = {"contract": "ena", "count": 120, "mean": 3.5, "low": 1.0, "high": 6.0,
               "rel_mean": 2.0, "rel_low": 0.5, "rel_high": 3.5}
        put("paired.json", {"rule-v0": {"seed": 33103, "deals": 10000, "pairs": 40000,
                                        "as_a": [row],
                                        "as_b": [dict(row, contract="dve", mean=-1.5, low=-3.0,
                                                      high=0.0, rel_mean=0.7, rel_low=0.1,
                                                      rel_high=1.3)]}})
    if "E2" in parts:
        put("decision-loss.json", {"seed": 33201, "engine_version": ENGINE, "per_kind": 500,
                                   "redraws_per_action": 16, "cap_on_actions": 8, "seconds": 7000.0,
                                   "positions_without_enough_redraws": 0,
                                   "self_play": {"deals": 1500},
                                   "kinds": [kind("bids", 500, 13.6), kind("card plays", 500, 0.5)]})
    if "E3" in parts:
        side = lambda bot: {"bot": bot, "seed": 33701, "deals": 10000, "engine_version": ENGINE,
                            "normal_deals": 10000,
                            "contracts": [{"contract": "ena", "deals": 6364, "share": 0.6364,
                                           "declarer_win_rate": 0.651, "declarer_mean_points": 13.1}],
                            "claims": [{"bonus": "Trula", "side": "declarer's side", "claims": 526,
                                        "made": 467, "failed": 34, "rate_per_deal": 0.0526,
                                        "rate_per_normal_deal": 0.0526, "success_rate": 0.932}],
                            "kontras": [{"target": "Game", "level": "kontra", "count": 1424,
                                         "rate_per_deal": 0.1424, "won": 990, "success_rate": 0.695},
                                        {"target": "Game", "level": "re", "count": 0,
                                         "rate_per_deal": 0.0, "won": 0, "success_rate": None}]}
        r = side("rule-v0")
        r["contracts"] = [{"contract": "dve", "deals": 3258, "share": 0.3258,
                           "declarer_win_rate": 0.795, "declarer_mean_points": 23.7}]
        r["claims"] = [{"bonus": "Kralji", "side": "declarer's side", "claims": 170, "made": 37,
                        "failed": 133, "rate_per_deal": 0.017, "rate_per_normal_deal": 0.018,
                        "success_rate": 0.22}]
        r["kontras"] = [{"target": "Game", "level": "kontra", "count": 0, "rate_per_deal": 0.0,
                         "won": 0, "success_rate": None},
                        {"target": "Trula", "level": "kontra", "count": 30, "rate_per_deal": 0.003,
                         "won": 10, "success_rate": 0.333}]
        put("contract-table.json", {"model": side("net:x"), "rule_v0": r, "seconds": 227.7})
    if "E4" in parts:
        put("test-hands.json", {"engine_version": ENGINE, "seed": 33400, "seconds": 3.0,
                                "total": {"hands": 21, "model": 15, "rule_v0": 15,
                                          "search_32_8": 20, "search_128_8": 20},
                                "kinds": [{"kind": "bids", "hands": 2, "model": 0, "rule_v0": 0,
                                           "search_32_8": 1, "search_128_8": 1}],
                                "hands": [{"id": "B2", "title": "bid valat", "kind": "bids",
                                           "named": "Bid(Valat)", "model": "Bid(SoloTri)",
                                           "model_passes": False, "rule_v0_passes": False,
                                           "search_32_8_passes": True, "search_128_8_passes": True,
                                           "model_probability_of_named": 0.0}]})
    if "E5" in parts:
        put("user-games.json", {"seed": 33501, "engine_version": ENGINE, "deals": 12, "sessions": 2,
                                "redraws_per_action": 16, "cap_on_actions": 8, "seconds": 300.0,
                                "model_label": "tarok-c1",
                                "deals_by_level": {"net": 8, "rules": 4},
                                "models_in_sessions": [{"session": "1", "level": "net",
                                                        "model": "tarok-c1",
                                                        "temperature_hundredths": 150}],
                                "agent": {"positions": 10, "kinds": [kind("card plays", 10, 1.0)]},
                                "user": {"positions": 5, "kinds": [kind("card plays", 5, 4.0)]},
                                "other_bots": {"rules bots": {"positions": 3,
                                                              "kinds": [kind("card plays", 3, 7.0)]}},
                                "user_by_level": {"net": {"positions": 2,
                                                          "kinds": [kind("card plays", 2, 9.0)]}}})
    if "E7" in parts:
        put("team-play.json", {"seconds": 97.6, "deals_played": 3574, "deals_with_a_partner": 2000,
                               "model_self_play": {"seed": 33801, "engine_version": ENGINE,
                                                   "called_leads": [{"leader": "declarer", "trick": 1, "count": 300},
                                                                    {"leader": "declarer", "trick": 5, "count": 100}],
                                                   "smearing": [
                                   {"chooser": c, "group": "with a partner", "side": "declarer's side",
                                    "partner_public": False, "spots": 3987, "value_spots": 3025,
                                    "highest_share": s, "mean_points": 2.0, "take_or_keep_spots": 1592,
                                    "overtake_share": s + 0.3}
                                   for c, s in [("model", 0.318), ("rule-v0", 0.581), ("random", 0.342)]]},
                               "against_rule_v0_play": {"seed": 33801, "engine_version": ENGINE, "by_group": [
                                   {"group": "with a partner", "deals": 2000,
                                    "card_points_model_minus_rule_v0": {"n": 2000, "mean": 0.6, "low": 0.2, "high": 0.9},
                                    "declarer_won_model_minus_rule_v0": {"n": 2000, "mean": -0.002, "low": -0.022, "high": 0.018}}]}})
    if "G6" in parts:
        put("g6-search-32-8.json", arena(33601, 0.237, 335.8))
        put("g6-search-128-8.json", dict(arena(33601, 0.223, 709.6, "search:128:8"),
                                         search={"budget": {"redraws_per_action": 128, "cap_on_actions": 8},
                                                 "seconds_per_searched_decision": 0.0149,
                                                 "decisions_searched": 100}))


ALL = {"E1", "E2", "E3", "E4", "E5", "E7", "E8", "G6"}


class Report(unittest.TestCase):
    def render(self, parts):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            write_dir(d, parts)
            return er.render("m", d)

    def test_c12_one_section_per_part(self):
        text = self.render(ALL)
        heads = [line for line in text.splitlines() if line.startswith("## ")]
        for part in ["E1", "E2", "E3", "E4", "E5", "E7", "E8", "G6"]:
            self.assertEqual(sum(h.startswith(f"## {part}.") for h in heads), 1, (part, heads))
        self.assertTrue(any(h.startswith("## Run times") for h in heads), heads)

    def test_c12_each_table_states_its_seed_size_and_engine(self):
        text = self.render(ALL)
        sections = er.split_sections(text)
        for part, seeds in [("E1", ["33101", "33103"]), ("E8", ["33103"]), ("E2", ["33201"]),
                            ("E3", ["33701"]), ("E4", ["33400"]), ("E5", ["33501"]),
                            ("E7", ["33801"]), ("G6", ["33601"])]:
            body = sections[part]
            for seed in seeds:
                self.assertIn(seed, body, part)
            self.assertIn(ENGINE, body, part)
            self.assertRegex(body, r"\| *---", part)  # a table
        # The sizes.
        self.assertIn("10,000", sections["E1"])
        self.assertIn("500 per kind", sections["E2"])
        self.assertIn("16 redraws", sections["E2"])
        self.assertIn("21 hands", sections["E4"])
        self.assertIn("1,000 deals", sections["G6"])
        self.assertIn("2,000", sections["E7"])

    def test_c12_the_numbers_come_from_the_files(self):
        sections = er.split_sections(self.render(ALL))
        self.assertIn("+0.089", sections["E1"])
        self.assertIn("+4.47", sections["E1"])
        self.assertIn("13.60", sections["E2"])          # the bids' loss
        self.assertIn("Play(XXI)", sections["E2"])      # a worst position
        self.assertIn("15 of 21", sections["E4"])       # the model's pass count
        self.assertIn("B2", sections["E4"])             # a hand the model fails
        self.assertIn("31.8%", sections["E7"])
        self.assertIn("+0.237", sections["G6"])
        self.assertIn("+11.8", sections["G6"])          # points per deal: h x 50
        self.assertIn("4.4 ms", sections["G6"])
        self.assertIn("4.00", sections["E5"])           # the user's card plays

    def test_c12_each_table_takes_the_right_rows(self):
        sections = er.split_sections(self.render(ALL))
        # E8: the model's contracts first, then the opponent's; both differences.
        e8 = sections["E8"]
        by_model, by_opp = e8.split("declared by rule-v0")
        self.assertIn("| ena | 120 | +3.50 | +1.00 to +6.00 | +2.00 | +0.50 to +3.50 |", by_model)
        self.assertIn("| dve | 120 | -1.50 | -3.00 to +0.00 | +0.70 | +0.10 to +1.30 |", by_opp)
        # E1: the interval's low end first.
        self.assertIn("+25.100 to +25.700", sections["E1"])
        # E3: both bots' contracts, claims and kontras side by side.
        e3 = sections["E3"]
        self.assertIn("| ena | 63.6% | 65.1% | +13.1 | – | – | – |", e3)
        self.assertIn("| dve | – | – | – | 32.6% | 79.5% | +23.7 |", e3)
        self.assertIn("| Kralji | declarer's side | – | – | 1.7 | 22.0% |", e3)
        self.assertIn("| Game | kontra | 14.24 | 69.5% | 0.00 | – |", e3)
        self.assertIn("| Trula | kontra | – | – | 0.30 | 33.3% |", e3)
        self.assertNotIn("| Game | re |", e3)
        # E5: the agent, the user and the rules bots apart.
        e5 = er.split_sections(self.render(ALL))["E5"]
        agent, user, rules = e5.split("### ")[1:4]
        self.assertTrue(agent.startswith("The agent's moves"))
        self.assertIn("| card plays | 10 | 1.00 |", agent)
        self.assertTrue(user.startswith("The user's moves"))
        self.assertIn("| card plays | 5 | 4.00 |", user)
        self.assertIn("rules bots", rules)
        self.assertIn("| card plays | 3 | 7.00 |", rules)
        self.assertIn("tarok-c1 at T = 1.5", e5)
        self.assertIn('level "net"', e5)
        self.assertIn("| card plays | 2 | 9.00 |", e5)
        # E7: the take share and the called leads.
        e7 = sections["E7"]
        self.assertIn("61.8%", e7)  # the model's take share, 0.318 + 0.3
        self.assertIn("| declarer | 400 | 2.0 | 75.0% |", e7)

    def test_c12_a_missing_number_prints_a_dash(self):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            write_dir(d, ALL)
            for name in ["ladder.json", "g6-search-32-8.json", "contract-table.json"]:
                text = (d / name).read_text(encoding="utf-8")
                text = re.sub(r'"(seconds|h|mean|low|high|rate_per_deal|seconds_per_searched_decision)": [-0-9.e]+',
                              r'"\1": null', text)
                (d / name).write_text(text, encoding="utf-8")
            text = er.render("m", d)
        self.assertIn("–", er.split_sections(text)["G6"])
        self.assertEqual(er.duration(0.25), "under 1 s")
        self.assertEqual(er.duration(None), "–")

    def test_c12_a_part_without_its_file_is_named_not_run(self):
        sections = er.split_sections(self.render({"E1", "E8"}))
        for part in ["E2", "E3", "E4", "E5", "E7", "G6"]:
            self.assertIn("Not run", sections[part], part)
        self.assertNotIn("Not run", sections["E1"])

    def test_c18_the_run_times_and_their_total(self):
        sections = er.split_sections(self.render(ALL))
        times = sections["Run times"]
        # E1 523.0 + 899.5, E2 7000, E3 227.7, E4 3, E5 300, E7 97.6, G6 335.8 + 709.6
        total = 523.0 + 899.5 + 7000.0 + 227.7 + 3.0 + 300.0 + 97.6 + 335.8 + 709.6
        self.assertIn(er.duration(total), times)
        self.assertIn("E8", times)  # read from E1's deals, no time of its own
        self.assertIn("Total of the parts run", times)
        times_e1_only = er.split_sections(self.render({"E1"}))["Run times"]
        self.assertIn(er.duration(523.0 + 899.5), times_e1_only)
        self.assertIn("Not run: E8, E2, E3, E4, E5, E7, G6.", times_e1_only)

    def test_c12_the_report_of_the_committed_files_reads(self):
        d = ROOT / "src/bots/results/eval/tarok-c2"
        text = er.render("tarok-c2", d)
        sections = er.split_sections(text)
        self.assertIn("33103", sections["E1"])
        self.assertIn("33601", sections["G6"])
        self.assertIn("0.5.1", sections["E3"])


if __name__ == "__main__":
    unittest.main()
