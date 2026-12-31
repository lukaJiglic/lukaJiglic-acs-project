"""Tests for tools/report_data.py, written from criteria 5 to 9 of
docs/specs/021-report-skeleton.md before the code.

Run from the repository root:  python -m unittest discover -s tools/tests -v
Standard library only.
"""
from __future__ import annotations

import sys
import hashlib
import json
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import report_data as rd  # noqa: E402

# A small AI log in the form of docs/planning/ai-log.md: sub-rows, a row out
# of order (2a at the end), the real date forms, an unconfirmed sub-row, a row
# that names a second model without backticks.
AI_LOG = """# AI-use log

Intro text.

| # | Date | Tool (version) | Model (exact tag) | What the AI did | What the user did | Outputs |
|---|------|----------------|-------------------|-----------------|-------------------|---------|
| 1 | 2026-11-06 | Claude Code 2.1.306, desktop app | Claude Fable 5.1 (`claude-fable-5-1`) | Planning. | Brief. | files |
| 1a | 2026-11-06 | Claude Code subagents (general-purpose) | Same model as the parent session by default (`claude-fable-5-1`). Not independently confirmed per subagent. | Web research. | — | research |
| 2 | 2026-11-10 to 11 | Claude Code 2.1.306 | Claude Fable 5.2 (`claude-fable-5-2`) | Review pass over spec 001. | Answered. | specs |
| 2b | 2026-11-11 and 2026-11-12 | Claude Code 2.1.306, subagent (general-purpose) | `claude-fable-5-2` (inherited) | Review pass over the code of spec 002. | — | findings |
| 3 | 2026-11-25 | Claude Code 2.1.306, parallel sessions | Claude Opus 5.5 (`claude-opus-5-5`), from the evening; Fable 5.2 before | Spec work. | Decided. | spec 017 |
| 3a | 2026-11-26 to 29 | Claude Code 2.1.306, main session, review subagents | Claude Opus 5.5 (`claude-opus-5-5`) | Main: two separate review passes. | Ran. | commits |
| 3b | 2026-11-29 | Claude Code 2.1.306, parallel session | `claude-opus-5-5` | Drafted a spec. Not a review. | — | spec |
| 2a | 2026-11-09 | Claude Code subagents (general-purpose), started by session 2 | Same model as the parent by default (`claude-fable-5-1`). Not independently confirmed per subagent. | Research. | — | research |

## Notes

- Not a row.
"""

DECISIONS = """# Decision log

| ID | Statement | By | Status |
|----|-----------|----|--------|
| G1 | A given. | User | given |

| # | Date | Decision | Options | Who | Notes |
|---|------|----------|---------|-----|-------|
| D1 | 2026-11-09 | One. | a, b | User (b); Claude had recommended (a) | |
| D2 | 2026-11-09 | Two. | a, b | User (rec) | |
| D3 | 2026-11-10 | Three. | a, b | User (a). Claude had recommended (b). | |
| D10 | 2026-11-10 | Ten. | a, b | User (a) | |
| D11 | 2026-11-11 | Eleven. | a, b | Claude (D366) | |
| D12 | 2026-11-11 | Twelve. | — | Decided by the agent session, open to correction | Claude's own note |
| D13 | 2026-11-11 | Thirteen. | a, b | User (a) | Claude wrote it down. |

| ID | Statement | By | Status |
|----|-----------|----|--------|
| P1 | Provisional. | — | superseded |
"""

README = """# Tarok trener

## Goals

Intro.

**Rules and engine**

- G1. Rule suite of at least 150 tests. `cargo test` in CI.
- G2. Native and WASM agree; within 1e-4 fp32 and 95% CI.

**Agent strength** (seeded deals)

- G3. Beats the rule bot with DevTools CPU throttling ×4.
- G4 (T1). At least 30 deals by 2 people & feedback.

## Agentic stack

- G9. Not a goal: outside the Goals section.
"""

SPECS = {
    "001-a.md": "# 001\n\nStatus: **done** 2026-11-10. Approved.\n",
    "003-b.md": "# 003\n\nStatus: **approved** 2026-11-10 (D112); executed. **GPU-free run done. Done 2026-11-11.**\n",
    "011-c.md": "# 011\n\nStatus: **approved** (2026-11-30, D174).\n",
    "019-d.md": "# 019\n\nStatus: **draft** (2026-11-30).\n",
    "020-e.md": "# 020\n\nStatus: **draft** (2026-11-30).\n",
    "022-f.md": "# 022\n\nStatus: **in execution** (2026-11-30).\n",
    "README.md": "# Spec template\n\nStatus: **draft** (YYYY-MM-DD).\n",
}

# Trailer forms found in the history on 2026-11-30, and the tag each gives.
TRAILER_FORMS = [
    ("Produced-by: Claude Code 2.1.306, model claude-fable-5-2", "claude-fable-5-2"),
    ("Produced-by: Claude Code 2.1.306, model claude-opus-5-5", "claude-opus-5-5"),
    ("Produced-by: Claude Code 2.1.306, model claude-fable-5-1, planning session 2 (2026-11-09)", "claude-fable-5-1"),
    ("Produced-by: Claude Code 2.1.306, model claude-fable-5-1", "claude-fable-5-1"),
    ("Produced-by: Claude Code, model claude-opus-5-5", "claude-opus-5-5"),
    ("Produced-by: Claude Code 2.1.306, model claude-opus-5-5 (merge); the branch's commits name their own models", "claude-opus-5-5"),
    ("Produced-by: Claude Code 2.1.306, model claude-fable-5-2 (parallel session train-env)", "claude-fable-5-2"),
    ("Produced-by: Claude Code 2.1.306, model claude-fable-5-1, planning sessions 1-2 (2026-11-06, 2026-11-09)", "claude-fable-5-1"),
    ("Produced-by: model claude-fable-5-2", "claude-fable-5-2"),
]

COMMITS = [
    "feat(x): one\n\nBody.\n\nProduced-by: Claude Code 2.1.306, model claude-fable-5-2\nSession: ai-log row 2\n",
    "feat(x): two\n\nProduced-by: Claude Code, model claude-opus-5-5\n",
    "fix(x): three\n\nProduced-by: Claude Code 2.1.306, model claude-opus-5-5 (merge); the branch's commits name their own models\n",
    "plan: four, before the convention\n\nNo trailer here.\n",
    "docs: five\n\nProduced-by: user\n",
    "chore: six\n\nProduced-by: Claude Code 2.1.306, model claude-fable-5-1, planning session 2 (2026-11-09)\n",
    "chore: seven\n\nProduced-by: someone else\n",
    "feat: eight, a tag the AI log does not name\n\nProduced-by: Claude Code, model claude-opus-5\n",
]

UNTIL = "0123456789abcdef0123456789abcdef01234567"


def make_repo(tmp: Path, ai_log: str = AI_LOG) -> Path:
    (tmp / "docs" / "planning").mkdir(parents=True)
    (tmp / "docs" / "specs").mkdir(parents=True)
    (tmp / "docs" / "planning" / "ai-log.md").write_text(ai_log, encoding="utf-8")
    (tmp / "docs" / "planning" / "decisions.md").write_text(DECISIONS, encoding="utf-8")
    (tmp / "README.md").write_text(README, encoding="utf-8")
    for name, text in SPECS.items():
        (tmp / "docs" / "specs" / name).write_text(text, encoding="utf-8")
    return tmp


class AiLogParsing(unittest.TestCase):
    """Criterion 5: every row is read, sub-rows and out-of-order rows too."""

    def setUp(self):
        self.rows = rd.parse_ai_log(AI_LOG)
        self.by_id = {r.id: r for r in self.rows}

    def test_c5_every_row_read(self):
        self.assertEqual(sorted(self.by_id), sorted(["1", "1a", "2", "2b", "3", "3a", "3b", "2a"]))

    def test_c5_sub_rows_and_out_of_order_row(self):
        self.assertIn("1a", self.by_id)
        self.assertIn("2a", self.by_id)  # last in the file
        self.assertTrue(self.by_id["2a"].is_sub_row)
        self.assertFalse(self.by_id["2"].is_sub_row)

    def test_c5_notes_and_header_not_rows(self):
        self.assertEqual(len(self.rows), 8)

    def test_c5_date_forms(self):
        cases = {
            "2026-11-06": ("2026-11-06", "2026-11-06"),
            "2026-11-10 to 11": ("2026-11-10", "2026-11-11"),
            "2026-11-11 and 2026-11-12": ("2026-11-11", "2026-11-12"),
            "2026-11-26 to 29": ("2026-11-26", "2026-11-29"),
            "2026-11-29 to 30": ("2026-11-29", "2026-11-30"),
            "2026-11-27 to 2026-11-29": ("2026-11-27", "2026-11-29"),
            "2026-11-30 to 02": ("2026-11-30", "2026-12-02"),
        }
        for cell, want in cases.items():
            with self.subTest(cell=cell):
                self.assertEqual(rd.parse_dates(cell), want)

    def test_c5_row_dates(self):
        self.assertEqual((self.by_id["2"].first, self.by_id["2"].last), ("2026-11-10", "2026-11-11"))
        self.assertEqual((self.by_id["3a"].first, self.by_id["3a"].last), ("2026-11-26", "2026-11-29"))

    def test_c5_bad_date_cell_raises(self):
        with self.assertRaises(ValueError):
            rd.parse_dates("sometime in November")


class ModelsTable(unittest.TestCase):
    """Criterion 6: one row per backticked model tag in the model column."""

    def setUp(self):
        self.rows = rd.parse_ai_log(AI_LOG)
        self.models = rd.model_summary(self.rows, rd.classify_commits(COMMITS))
        self.by_tag = {m.tag: m for m in self.models}

    def test_c6_one_row_per_tag(self):
        self.assertEqual([m.tag for m in self.models],
                         ["claude-fable-5-1", "claude-fable-5-2", "claude-opus-5-5"])

    def test_c6_tag_only_from_backticks(self):
        # Row 3 names "Fable 5.2" without backticks: it is not a use of that tag.
        self.assertNotIn("3", self.by_tag["claude-fable-5-2"].rows)
        self.assertEqual(self.by_id_tags("3"), ["claude-opus-5-5"])

    def by_id_tags(self, rid):
        return {r.id: r for r in self.rows}[rid].tags

    def test_c6_first_and_last_dates(self):
        self.assertEqual((self.by_tag["claude-fable-5-1"].first, self.by_tag["claude-fable-5-1"].last),
                         ("2026-11-06", "2026-11-09"))
        self.assertEqual((self.by_tag["claude-fable-5-2"].first, self.by_tag["claude-fable-5-2"].last),
                         ("2026-11-10", "2026-11-12"))
        self.assertEqual((self.by_tag["claude-opus-5-5"].first, self.by_tag["claude-opus-5-5"].last),
                         ("2026-11-25", "2026-11-29"))

    def test_c6_rows_in_natural_order(self):
        self.assertEqual(self.by_tag["claude-fable-5-1"].rows, ["1", "1a", "2a"])
        self.assertEqual(self.by_tag["claude-opus-5-5"].rows, ["3", "3a", "3b"])

    def test_c6_unconfirmed_rows_flagged(self):
        self.assertEqual(self.by_tag["claude-fable-5-1"].unconfirmed, ["1a", "2a"])
        self.assertEqual(self.by_tag["claude-fable-5-2"].unconfirmed, [])

    def test_c6_tool_versions(self):
        self.assertEqual(self.by_tag["claude-fable-5-1"].tools, ["Claude Code 2.1.306"])

    def test_dates_and_versions_of_the_commits_count_too(self):
        # A log row has the day its session began; the session goes on for days.
        body = "feat: x\n\nProduced-by: Claude Code {}, model claude-opus-5-5\n\nCommit-date: {}"
        commits = [body.format("2.1.306", "2026-12-01"), body.format("2.1.358", "2026-12-31"),
                   "docs: y\n\nProduced-by: user\n\nCommit-date: 2027-01-05"]
        by_tag = {m.tag: m for m in rd.model_summary(self.rows, rd.classify_commits(commits), commits)}
        opus = by_tag["claude-opus-5-5"]
        self.assertEqual((opus.first, opus.last), ("2026-11-25", "2026-12-31"))
        self.assertEqual(opus.tools, ["Claude Code 2.1.306", "Claude Code 2.1.358"])
        self.assertEqual(by_tag["claude-fable-5-1"].last, "2026-11-09")
        self.assertIn("Claude Code 2.1.306, 2.1.358 &", rd.render_models([opus], UNTIL))

    def test_c6_rendered_table(self):
        tex = rd.render_models(self.models, UNTIL)
        for tag in ("claude-fable-5-1", "claude-fable-5-2", "claude-opus-5-5"):
            self.assertEqual(tex.count(tag), 1, tag)
        self.assertIn("2026-11-25", tex)
        self.assertIn("2026-11-29", tex)
        self.assertIn("1a$^{*}$", tex)
        self.assertIn("2a$^{*}$", tex)
        self.assertIn("not independently confirmed", tex)
        self.assertTrue(tex.startswith("% Generated by python tools/report_data.py"))


class Trailers(unittest.TestCase):
    """Criterion 7: commit counts per tag from every trailer form."""

    def test_c7_every_form_gives_its_tag(self):
        for line, tag in TRAILER_FORMS:
            with self.subTest(line=line):
                self.assertEqual(rd.classify_commit(f"subject\n\nbody\n\n{line}\n"), ("tag", tag))

    def test_c7_no_trailer_counted_apart(self):
        self.assertEqual(rd.classify_commit("plan: x\n\nNo trailer.\n"), ("none", None))

    def test_c7_user_trailer(self):
        self.assertEqual(rd.classify_commit("docs: x\n\nProduced-by: user\n"), ("user", None))

    def test_c7_unknown_form_is_unrecognised_not_dropped(self):
        self.assertEqual(rd.classify_commit("x\n\nProduced-by: someone else\n"), ("unrecognised", None))

    def test_c7_trailer_only_at_line_start(self):
        self.assertEqual(rd.classify_commit("x\n\nSee the Produced-by: Claude Code, model claude-opus-5-5 line.\n"),
                         ("none", None))

    def test_c7_counts_per_tag(self):
        rows = rd.parse_ai_log(AI_LOG)
        by_tag = {m.tag: m for m in rd.model_summary(rows, rd.classify_commits(COMMITS))}
        self.assertEqual(by_tag["claude-fable-5-1"].commits, 1)
        self.assertEqual(by_tag["claude-fable-5-2"].commits, 1)
        self.assertEqual(by_tag["claude-opus-5-5"].commits, 2)


class Counts(unittest.TestCase):
    """Criterion 8: each count of counts.tex on a small fixture."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        root = make_repo(Path(cls.tmp.name))
        cls.counts = rd.compute_counts(root, rd.classify_commits(COMMITS))
        cls.tex = rd.render_counts(cls.counts, UNTIL)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_c8_decisions(self):
        self.assertEqual(self.counts["Decisions"], 7)

    def test_c8_decisions_by_who_made_them(self):
        # Only the column "Decided by" counts: D13 is the user's.
        self.assertEqual(self.counts["DecisionsByAgent"], 2)
        self.assertEqual(self.counts["DecisionsByUser"], 5)

    def test_c8_decisions_against_recommendation(self):
        self.assertEqual(self.counts["DecisionsAgainstRec"], 2)

    def test_c8_specs_by_status(self):
        self.assertEqual(self.counts["SpecsDone"], 2)
        self.assertEqual(self.counts["SpecsApproved"], 1)
        self.assertEqual(self.counts["SpecsDraft"], 2)
        self.assertEqual(self.counts["SpecsOther"], 1)
        self.assertEqual(self.counts["Specs"], 6)  # the template README is not a spec

    def test_c8_ai_log_rows(self):
        self.assertEqual(self.counts["AiLogRows"], 8)
        self.assertEqual(self.counts["AiLogSubRows"], 5)

    def test_c8_review_sub_rows(self):
        # Sub-rows run by a subagent that did a review pass: 2b and 3a.
        self.assertEqual(self.counts["ReviewSubRows"], 2)

    def test_c8_commits(self):
        self.assertEqual(self.counts["Commits"], 8)
        self.assertEqual(self.counts["CommitsWithTrailer"], 7)
        self.assertEqual(self.counts["CommitsWithoutTrailer"], 1)
        self.assertEqual(self.counts["CommitsByUser"], 1)
        self.assertEqual(self.counts["CommitsUnrecognised"], 1)
        self.assertEqual(self.counts["CommitsTagNotInLog"], 1)

    def test_c8_every_trailer_counted_once(self):
        rows = rd.parse_ai_log(AI_LOG)
        per_tag = sum(m.commits for m in rd.model_summary(rows, rd.classify_commits(COMMITS)))
        c = self.counts
        self.assertEqual(per_tag + c["CommitsTagNotInLog"] + c["CommitsByUser"] + c["CommitsUnrecognised"],
                         c["CommitsWithTrailer"])

    def test_c8_macros_rendered(self):
        self.assertIn(r"\newcommand{\countDecisions}{7}", self.tex)
        self.assertIn(r"\newcommand{\countDecisionsAgainstRec}{2}", self.tex)
        self.assertIn(r"\newcommand{\countCommits}{8}", self.tex)
        self.assertIn(UNTIL, self.tex)


class Goals(unittest.TestCase):
    """Open point D: the goals are generated from README.md."""

    def test_goals_parsed_in_order_from_the_goals_section_only(self):
        goals = rd.parse_readme_goals(README)
        self.assertEqual([g.id for g in goals], ["G1", "G2", "G3", "G4"])
        self.assertEqual(goals[3].tier, "T1")
        self.assertEqual(goals[0].group, "Rules and engine")

    def test_goals_rendered_as_latex(self):
        tex = rd.render_goals(rd.parse_readme_goals(README))
        self.assertIn(r"\item[G1.]", tex)
        self.assertIn(r"\texttt{cargo test}", tex)
        self.assertIn(r"95\%", tex)
        self.assertIn(r"2 people \& feedback", tex)
        self.assertIn(r"$\times$4", tex)
        self.assertIn("(T1)", tex)


class Signals(unittest.TestCase):
    """Spec 024, criterion 20: the signals file gives macros; without it, none."""

    def test_c20_no_file_no_macros(self):
        with tempfile.TemporaryDirectory() as t:
            tex = rd.render_signals(Path(t), UNTIL)
            self.assertIn("does not exist yet", tex)
            self.assertNotIn("newcommand", tex)

    def test_c20_macros_from_the_file(self):
        def ci(v, lo, hi):
            return {"value": v, "low": lo, "high": hi}

        data = {
            "data": {"deals": 5000},
            "g8": {"declarer": {"accuracy": ci(0.779, 0.746, 0.811)}, "opponent": {"accuracy": ci(0.9, 0.88, 0.92)}},
            "g9": {"skill": ci(0.065, 0.063, 0.067)},
            "g10": {"q_taken": {"overall": {"mae": ci(27.18, 26.0, 28.0), "bias": ci(0.5, -0.2, 1.2),
                                            "correlation": ci(0.572, 0.55, 0.59)}}},
            "playouts": {"kinds": {"best": {"bias": ci(0.6, -10.0, 10.0)}, "other": {"bias": ci(63.2, 14.9, 107.7)}}},
        }
        with tempfile.TemporaryDirectory() as t:
            shipped = Path(t) / rd.SHIPPED
            shipped.parent.mkdir(parents=True)
            shipped.write_text("'../../models/tarok-x9/signals.json'", encoding="utf-8")
            path = Path(t) / "models/tarok-x9/signals.json"
            path.parent.mkdir(parents=True)
            path.write_text(__import__("json").dumps(data), encoding="utf-8")
            tex = rd.render_signals(Path(t), UNTIL)
        self.assertIn(r"\newcommand{\signalsDeals}{5000}", tex)
        self.assertIn(r"\newcommand{\signalsGEightDeclarer}{77.9\% (74.6 to 81.1)}", tex)
        self.assertIn(r"\newcommand{\signalsGTenBias}{+0.5 (-0.2 to +1.2)}", tex)
        self.assertIn(r"\newcommand{\signalsPlayoutOtherBias}{+63.2 (+14.9 to +107.7)}", tex)
        self.assertIn(r"\newcommand{\signalsGTenCorrelation}{0.57 (0.55 to 0.59)}", tex)

    def test_c20_missing_values_write_na(self):
        def ci(v, lo, hi):
            return {"value": v, "low": lo, "high": hi}

        data = {
            "data": {"deals": 8},
            "g8": {"declarer": {"n": 0}, "opponent": {"accuracy": ci(None, None, None)}},
            "g9": {"skill": ci(0.065, 0.063, 0.067)},
            "g10": {"q_taken": {"overall": {"mae": ci(27.18, 26.0, 28.0), "bias": ci(None, None, None),
                                            "correlation": ci(None, None, None)}}},
            "playouts": {"kinds": {"best": {"bias": ci(0.6, -10.0, 10.0)}, "other": {"bias": None}}},
        }
        with tempfile.TemporaryDirectory() as t:
            shipped = Path(t) / rd.SHIPPED
            shipped.parent.mkdir(parents=True)
            shipped.write_text("'../../models/tarok-x9/signals.json'", encoding="utf-8")
            path = Path(t) / "models/tarok-x9/signals.json"
            path.parent.mkdir(parents=True)
            path.write_text(__import__("json").dumps(data), encoding="utf-8")
            tex = rd.render_signals(Path(t), UNTIL)
        for name in ("GEightDeclarer", "GEightOpponent", "GTenBias", "GTenCorrelation", "PlayoutOtherBias"):
            self.assertIn(r"\newcommand{\signals" + name + "}{n/a}", tex)


class SecondNetwork(unittest.TestCase):
    """G9 of a release with a belief network: the guess the agent uses, from docs/eval/g9-NAME.json."""

    HEAD = {"value": 0.064, "low": 0.063, "high": 0.065}

    def g9(self, tmp: Path, belief: bytes | None, **file) -> dict[str, str]:
        folder = tmp / "models/tarok-x9"
        folder.mkdir(parents=True)
        if belief is not None:
            (folder / "belief.safetensors").write_bytes(belief)
        if file:
            path = tmp / "docs/eval/g9-tarok-x9.json"
            path.parent.mkdir(parents=True)
            path.write_text(json.dumps(file), encoding="utf-8")
        return {name: value for name, value, _ in rd.g9_macros(tmp, "tarok-x9", self.HEAD)}

    def measured(self, belief: bytes, release: float = 0.092) -> dict:
        def ci(v):
            return {"belief": {"value": v, "low": v - 0.001, "high": v + 0.001}}
        return {"belief_sha256": hashlib.sha256(belief).hexdigest(), "release": ci(release), "card_play": ci(0.1403)}

    def test_one_network_keeps_the_number_of_its_head(self):
        with tempfile.TemporaryDirectory() as t:
            got = self.g9(Path(t), None)
        self.assertEqual(got, {"GNineSkill": r"6.4\% (6.3 to 6.5)", "GNineSkillShort": r"6\%", "GNineCardPlay": ""})

    def test_with_a_second_one_every_decision_counts_and_the_card_play_is_named(self):
        with tempfile.TemporaryDirectory() as t:
            got = self.g9(Path(t), b"net", **self.measured(b"net"))
        self.assertEqual(got["GNineSkill"], r"9.2\% (9.1 to 9.3)")
        self.assertEqual(got["GNineSkillShort"], r"9\%")
        self.assertIn(r"14\%", got["GNineCardPlay"])

    def test_a_goal_that_is_reached_asks_for_other_words(self):
        with tempfile.TemporaryDirectory() as t:
            got = self.g9(Path(t), b"net", **self.measured(b"net", release=0.11))
        self.assertEqual(got["GNineSkillShort"], "TODO")

    def test_not_measured_yet_is_a_todo_and_not_the_number_of_the_head(self):
        with tempfile.TemporaryDirectory() as t:
            got = self.g9(Path(t), b"net")
        self.assertEqual(set(got.values()), {"TODO"})

    def test_the_measurement_of_another_file_is_refused(self):
        with tempfile.TemporaryDirectory() as t, self.assertRaises(ValueError):
            self.g9(Path(t), b"net", **self.measured(b"another"))


class ShippedAgent(unittest.TestCase):
    """The report's numbers of the agent come from the folder that the app ships."""

    def repo(self, tmp: Path, name: str = "tarok-x9", attribution: bool = True) -> Path:
        folder = tmp / "models" / name
        folder.mkdir(parents=True)
        shipped = tmp / rd.SHIPPED
        shipped.parent.mkdir(parents=True)
        shipped.write_text(f"import signals from '../../../../models/{name}/signals.json'\n"
                           f"new URL('../../../../models/{name}/model.safetensors')\n", encoding="utf-8")
        steps = [{"temperature_hundredths": t, "deals": 10000,
                  "points_per_deal": {"mean": 8.70727 - t, "low": 8.45062 - t, "high": 8.96392 - t}} for t in (150, 0)]
        (folder / "strength.json").write_text(json.dumps({"model": name, "steps": steps}), encoding="utf-8")
        if attribution:
            f = tmp / f"docs/eval/attribution-{name}.json"
            f.parent.mkdir(parents=True)
            f.write_text(json.dumps({"decisions": 680, "g11_met": True, "randomisation": {"spearman_mean": 0.0756}}), encoding="utf-8")
        return tmp

    def test_the_name_is_the_one_the_app_ships(self):
        with tempfile.TemporaryDirectory() as t:
            self.assertEqual(rd.shipped_model(self.repo(Path(t))), "tarok-x9")

    def test_two_names_are_refused(self):
        with tempfile.TemporaryDirectory() as t:
            root = self.repo(Path(t))
            with (root / rd.SHIPPED).open("a", encoding="utf-8") as f:
                f.write("import strength from '../../../../models/tarok-x8/strength.json'\n")
            with self.assertRaises(ValueError):
                rd.shipped_model(root)

    def test_macros_of_the_strongest_step(self):
        with tempfile.TemporaryDirectory() as t:
            tex = rd.render_agent(self.repo(Path(t)))
        self.assertIn(r"\newcommand{\agentName}{tarok-x9}", tex)
        self.assertIn(r"\newcommand{\agentPoints}{8.71}", tex)
        self.assertIn(r"\newcommand{\agentPointsInterval}{8.45 to 8.96}", tex)
        self.assertIn(r"\newcommand{\agentDeals}{10,000}", tex)
        self.assertIn(r"\newcommand{\agentRankCorrelation}{0.08}", tex)
        self.assertIn(r"\newcommand{\agentAttributionDecisions}{680}", tex)

    def test_a_check_that_was_not_met_asks_for_other_words(self):
        # The report says that the attributions follow the weights: only G11 met carries that.
        with tempfile.TemporaryDirectory() as t:
            root = self.repo(Path(t))
            f = root / "docs/eval/attribution-tarok-x9.json"
            f.write_text(f.read_text(encoding="utf-8").replace('"g11_met": true', '"g11_met": false'), encoding="utf-8")
            tex = rd.render_agent(root)
        self.assertIn(r"\newcommand{\agentRankCorrelation}{TODO}% G11 is not met", tex)

    def test_what_was_not_measured_yet_is_a_todo(self):
        # The final check of the report (criterion 17) refuses it.
        with tempfile.TemporaryDirectory() as t:
            tex = rd.render_agent(self.repo(Path(t), attribution=False))
        self.assertIn(r"\newcommand{\agentRankCorrelation}{TODO}", tex)

    def test_without_a_shipped_model_there_are_no_macros(self):
        with tempfile.TemporaryDirectory() as t:
            self.assertIsNone(rd.shipped_model(Path(t)))
            self.assertNotIn("newcommand", rd.render_agent(Path(t)))

    def test_a_guess_that_reaches_its_goal_asks_for_other_words(self):
        # The report says "only ... short of the goal of 10%".
        self.assertEqual(rd.short_of_goal({"value": 0.0637, "low": 0, "high": 1}, 0.10), r"6\%")
        self.assertEqual(rd.short_of_goal({"value": 0.10, "low": 0, "high": 1}, 0.10), "TODO")

    def test_whole_percents_round_half_up(self):
        self.assertEqual(rd.whole_percent({"value": 0.845, "low": 0, "high": 1}), r"85\%")
        self.assertEqual(rd.whole_percent({"value": 0.6689, "low": 0, "high": 1}), r"67\%")
        self.assertEqual(rd.whole_percent({}), "n/a")


class GoalStatus(unittest.TestCase):
    """The report counts the goals as docs/goals.md states them."""

    TEXT = ("# Goals\n\n| Goal | Threshold | Status | Measured | Where |\n|---|---|---|---|---|\n"
            "| G1 | x | met | 1 | a |\n| G2 | x | not met | 2 | b |\n| G3 | x | not measured | 3 | c |\n"
            "| G4 | x | met | 4 | d |\n| G10 | x | not met | 5 | e |\n")

    def test_counts_and_names_by_status(self):
        with tempfile.TemporaryDirectory() as t:
            path = Path(t) / "docs/goals.md"
            path.parent.mkdir(parents=True)
            path.write_text(self.TEXT, encoding="utf-8")
            tex = rd.render_goal_status(Path(t))
        self.assertIn(r"\newcommand{\goalsAll}{5}", tex)
        self.assertIn(r"\newcommand{\goalsMet}{2}", tex)
        self.assertIn(r"\newcommand{\goalsNotMet}{2}", tex)
        self.assertIn(r"\newcommand{\goalsNotMeasured}{1}", tex)
        self.assertIn(r"\newcommand{\goalsNotMetNames}{G2 and G10}", tex)
        self.assertIn(r"\newcommand{\goalsNotMeasuredNames}{G3}", tex)

    def test_without_the_file_there_are_no_macros(self):
        with tempfile.TemporaryDirectory() as t:
            self.assertNotIn("newcommand", rd.render_goal_status(Path(t)))


class Determinism(unittest.TestCase):
    """Criterion 9: two runs on the same sources give the same bytes."""

    def test_c9_same_bytes(self):
        with tempfile.TemporaryDirectory() as t:
            root = make_repo(Path(t))
            a = rd.render_all(root, COMMITS, UNTIL)
            b = rd.render_all(root, list(COMMITS), UNTIL)
            self.assertEqual(sorted(a), ["counts.tex", "goals.tex", "models.tex", "signals.tex"])
            self.assertEqual(a, b)
            out1, out2 = Path(t) / "o1", Path(t) / "o2"
            rd.write_all(a, out1)
            rd.write_all(b, out2)
            for name in a:
                self.assertEqual((out1 / name).read_bytes(), (out2 / name).read_bytes())
                self.assertNotIn(b"\r\n", (out1 / name).read_bytes())

    def test_c9_each_file_says_it_is_generated(self):
        with tempfile.TemporaryDirectory() as t:
            files = rd.render_all(make_repo(Path(t)), COMMITS, UNTIL)
            for name, text in files.items():
                first = text.splitlines()[0]
                self.assertIn("Generated by python tools/report_data.py", first, name)
                self.assertEqual(rd.read_until(text), UNTIL, name)


if __name__ == "__main__":
    unittest.main()
