"""Tests for tools/check_report.py, written from criteria 1 to 3 and 10 to 17
of docs/specs/021-report-skeleton.md before the code.

Each test builds a small valid report in a temp folder, checks that it
passes, then makes one wrong change and checks that the right criterion fails.
Run from the repository root:  python -m unittest discover -s tools/tests -v
Standard library only.
"""
from __future__ import annotations

import shutil
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(TOOLS))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import check_report as cr  # noqa: E402
import report_data as rd  # noqa: E402
from test_report_data import COMMITS, UNTIL, make_repo  # noqa: E402

REPO = "https://github.com/someone/someone-acs-project"

MAIN = r"""% project_report.tex
\documentclass[a4paper]{article}

\usepackage[utf8]{inputenc}\usepackage[T1]{fontenc}
\usepackage{erk}
\usepackage{times}
\usepackage{graphicx}
\usepackage[english]{babel}
\usepackage[top=22.5mm, bottom=22.5mm, left=22.5mm, right=22.5mm]{geometry}
\usepackage{booktabs,hyperref}

% keep the ERK look: no footnotes on the cover page
\def\footnotemark{}

\begin{document}

\title{Tarok trener}

\author{[Your Name]$^{1}$}

\affiliation{$^{1}$University of Ljubljana, Faculty of Computer and Information Science}

\email{Email: [your@student.uni-lj.si]}

\maketitle

\input{sections/abstract}
\input{sections/introduction}
\input{sections/goals}
\input{sections/stack}
\input{sections/method}
\input{sections/results}
\input{sections/limitations}
\input{sections/ai-use}
\input{sections/references}

\end{document}
"""

SECTIONS = {
    "abstract": ("R10", None, "\\begin{abstract}{Tarok trener}\nTODO\n\\end{abstract}\n"),
    "introduction": ("R11, R1, R2", "Introduction", "TODO\n"),
    "goals": ("R12, R3", "Goals and objectives", "TODO\n\\input{generated/goals}\n"),
    "stack": ("R13, R7, R19", "Agentic stack used",
              "TODO\n\\begin{tabular}{ | l | l | l | }\n\\hline\n"
              "  \\textbf{Tool} & \\textbf{Model (pinned tag)} & \\textbf{What it did}\\\\\n\\hline\n"
              "  Claude Code 2.1.306 & \\texttt{claude-fable-5-1} & planning \\\\\n"
              "  Claude Code 2.1.306 & \\texttt{claude-fable-5-2} & code \\\\\n"
              "  Claude Code 2.1.306 & \\texttt{claude-opus-5-5} & code \\\\\n"
              "\\hline\n\\end{tabular}\n\\input{generated/models}\n"),
    "method": ("R14, R4, R6, R8, R9", "Method --- how you directed the agents", "TODO\n"),
    "results": ("R15, R4", "Results", "TODO\n"),
    "limitations": ("R16, R3", "Limitations and next steps", "TODO\n"),
    "ai-use": ("R17, R19", "AI-use declaration", "TODO\n\\input{generated/counts}\n"),
    "references": ("R18, R5, R7", None,
                   "\\small\n\\begin{thebibliography}{1}\n"
                   "\\bibitem{repo} Repository: \\url{" + REPO + "}, tag \\texttt{demo-1}.\n"
                   "\\end{thebibliography}\n"),
}

LOG_OK = r"""This is pdfTeX, Version 3.141592653-2.6-1.40.28 (MiKTeX 25.12)
LaTeX Font Info: something
Output written on project_report.pdf (3 pages, 81234 bytes).
"""


def section_text(name: str) -> str:
    covers, heading, body = SECTIONS[name]
    head = f"% covers: {covers}\n% holds: what goes here\n% sources: where it comes from\n\n"
    if heading:
        head += f"\\section{{{heading}}}\n"
    return head + body


class Fixture(unittest.TestCase):
    """A valid skeleton in a temp folder; each test breaks one thing."""

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = make_repo(Path(self._tmp.name))
        self.report = self.root / "report"
        (self.report / "sections").mkdir(parents=True)
        (self.report / "project_report.tex").write_text(MAIN, encoding="utf-8", newline="\n")
        shutil.copyfile(TOOLS.parent / "report" / "erk.sty", self.report / "erk.sty")
        for name in SECTIONS:
            self.write(f"sections/{name}.tex", section_text(name))
        rd.write_all(rd.render_all(self.root, COMMITS, UNTIL), self.report / "generated")
        self.git = cr.Git(
            remote_url=lambda: REPO + ".git",
            commits=lambda until: list(COMMITS) if until == UNTIL else [],
            is_ancestor=lambda sha: sha == UNTIL,
            tag_exists=lambda tag: tag == "demo-1",
            changed_since=lambda sha: [],
        )

    def tearDown(self):
        self._tmp.cleanup()

    # helpers
    def write(self, rel: str, text: str):
        p = self.report / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8", newline="\n")

    def read(self, rel: str) -> str:
        return (self.report / rel).read_text(encoding="utf-8")

    def replace(self, rel: str, old: str, new: str):
        text = self.read(rel)
        self.assertIn(old, text, f"fixture lacks {old!r} in {rel}")
        self.write(rel, text.replace(old, new, 1))

    def failures(self, mode: str = "skeleton", log: str | None = LOG_OK) -> dict[str, list[str]]:
        return {r.label: r.problems for r in cr.run_checks(self.root, mode, self.git, log_text=log) if r.problems}

    def assertFails(self, criterion: str, needle: str, mode: str = "skeleton", log: str | None = LOG_OK):
        fails = self.failures(mode, log)
        hits = [k for k in fails if k.split()[0] == criterion]
        self.assertTrue(hits, f"criterion {criterion} did not fail; failures: {fails}")
        text = " | ".join(p for k in hits for p in fails[k])
        self.assertIn(needle, text)


class Baseline(Fixture):
    def test_valid_skeleton_passes(self):
        self.assertEqual(self.failures("skeleton"), {})

    def test_skeleton_mode_does_not_need_the_build_log(self):
        self.assertEqual(self.failures("skeleton", log=None), {})

    def test_final_mode_fails_on_todo_only(self):
        fails = self.failures("final")
        self.assertEqual([k.split()[0] for k in fails], ["17"])


class Layout(Fixture):
    def test_c1_section_missing_from_main(self):
        self.replace("project_report.tex", "\\input{sections/results}\n", "")
        self.assertFails("1", "sections/results")

    def test_c1_sections_out_of_order(self):
        self.replace("project_report.tex", "\\input{sections/goals}\n\\input{sections/stack}",
                     "\\input{sections/stack}\n\\input{sections/goals}")
        self.assertFails("1", "order")

    def test_c1_preamble_line_dropped(self):
        self.replace("project_report.tex", "\\usepackage{erk}\n", "")
        self.assertFails("1", "\\usepackage{erk}")

    def test_c1_title_block_dropped(self):
        self.replace("project_report.tex", "\\maketitle\n", "")
        self.assertFails("1", "\\maketitle")

    def test_c1_erk_sty_changed(self):
        self.replace("erk.sty", "\\columnsep 5mm", "\\columnsep 6mm")
        self.assertFails("1", "erk.sty")

    def test_c2_covers_not_first_line(self):
        self.write("sections/method.tex", "\n" + self.read("sections/method.tex"))
        self.assertFails("2", "method.tex")

    def test_c2_holds_missing(self):
        self.replace("sections/results.tex", "% holds:", "% keeps:")
        self.assertFails("2", "results.tex")

    def test_c2_sources_missing(self):
        self.replace("sections/goals.tex", "% sources:", "% from:")
        self.assertFails("2", "goals.tex")

    def test_c3_tab_in_a_report_file(self):
        self.replace("sections/stack.tex", "\\textbf{Tool}", "\t\\textbf{Tool}")
        self.assertFails("3", "tab")

    def test_c3_tab_defect_of_the_template(self):
        self.replace("sections/stack.tex", "\\textbf{Tool}", "\textbf{Tool}")
        self.assertFails("3", "tab")

    def test_c3_header_wrong(self):
        self.replace("sections/stack.tex", "\\textbf{What it did}", "\\textbf{Role}")
        self.assertFails("3", "What it did")


class Coverage(Fixture):
    def test_c10_requirement_dropped(self):
        self.replace("sections/method.tex", "R14, R4, R6, R8, R9", "R14, R4, R6, R8")
        self.assertFails("10", "R9")

    def test_c10_requirement_in_wrong_section(self):
        self.replace("sections/ai-use.tex", "% covers: R17, R19", "% covers: R19")
        self.replace("sections/method.tex", "R14, R4", "R14, R17, R4")
        self.assertFails("10", "R17")

    def test_c10_r18_must_be_in_bibliography(self):
        self.replace("sections/references.tex", "R18, R5, R7", "R5, R7")
        self.replace("sections/stack.tex", "R13, R7", "R13, R18, R7")
        self.assertFails("10", "R18")

    def test_c10_r_numbers_read_exactly(self):
        # "R1" must not be satisfied by "R10" or "R11".
        self.replace("sections/introduction.tex", "R11, R1, R2", "R11, R2")
        self.assertFails("10", "R1 ")

    def test_c11_heading_renamed(self):
        self.replace("sections/limitations.tex", "Limitations and next steps", "Limitations")
        self.assertFails("11", "Limitations")

    def test_c11_heading_order(self):
        self.replace("sections/results.tex", "\\section{Results}", "\\section{Limitations and next steps}")
        self.replace("sections/limitations.tex", "\\section{Limitations and next steps}", "\\section{Results}")
        self.assertFails("11", "order")

    def test_c11_abstract_environment_missing(self):
        self.replace("sections/abstract.tex", "\\begin{abstract}{Tarok trener}", "")
        self.assertFails("11", "abstract")

    def test_c12_tag_dropped_from_stack_table(self):
        self.replace("sections/stack.tex", "  Claude Code 2.1.306 & \\texttt{claude-fable-5-2} & code \\\\\n", "")
        self.assertFails("12", "claude-fable-5-2")

    def test_c12_tag_in_a_comment_does_not_count(self):
        self.replace("sections/stack.tex", "  Claude Code 2.1.306 & \\texttt{claude-opus-5-5} & code \\\\\n",
                     "% claude-opus-5-5\n")
        self.assertFails("12", "claude-opus-5-5")

    def test_c12_tag_matched_as_a_whole_word(self):
        # claude-fable-5-2 must not be found inside claude-fable-5-2-1.
        self.replace("sections/stack.tex", "\\texttt{claude-fable-5-2}", "\\texttt{claude-fable-5-2-1}")
        self.assertFails("12", "claude-fable-5-2")

    def test_c12_tag_dropped_from_models_tex(self):
        text = self.read("generated/models.tex")
        lines = [ln for ln in text.splitlines(True) if "claude-opus-5-5" not in ln]
        self.write("generated/models.tex", "".join(lines))
        self.assertFails("12", "claude-opus-5-5")

    def test_c13_goal_out_of_order(self):
        self.replace("generated/goals.tex", "\\item[G2.]", "\\item[G9.]")
        self.assertFails("13", "G9")

    def test_c13_goal_swapped(self):
        text = self.read("generated/goals.tex").replace("\\item[G1.]", "\\item[GX.]")
        text = text.replace("\\item[G2.]", "\\item[G1.]").replace("\\item[GX.]", "\\item[G2.]")
        self.write("generated/goals.tex", text)
        self.assertFails("13", "order")

    def test_c13_goal_missing_in_readme_order(self):
        (self.root / "README.md").write_text(
            (self.root / "README.md").read_text(encoding="utf-8").replace("- G4 (T1).", "- G5 (T1)."),
            encoding="utf-8")
        self.assertFails("13", "G5")

    def test_c14_abstract_200_words_passes(self):
        words = " ".join(["word"] * 200)
        self.replace("sections/abstract.tex", "TODO", "\\textbf{" + words + "} % a comment of many words\n")
        self.assertNotIn("14", [k.split()[0] for k in self.failures()])

    def test_c14_a_macro_counts_as_its_words(self):
        path = self.root / "report/generated/signals.tex"
        path.write_text(path.read_text(encoding="utf-8") + "\\newcommand{\\agentPointsInterval}{8.45 to 8.96}% 95%\n", encoding="utf-8")
        words = " ".join(["word"] * 198)
        self.replace("sections/abstract.tex", "TODO", words + " \\agentPointsInterval{}")
        self.assertFails("14", "201")

    def test_c14_abstract_201_words_fails(self):
        words = " ".join(["word"] * 201)
        self.replace("sections/abstract.tex", "TODO", words)
        self.assertFails("14", "201")

    def test_c14_latex_commands_not_counted(self):
        words = " ".join(["word"] * 198) + " \\emph{last} \\cite{repo} \\\\ ~ --- 95\\%"
        self.replace("sections/abstract.tex", "TODO", words)
        self.assertNotIn("14", [k.split()[0] for k in self.failures()])

    def test_c14_introduction_three_paragraphs(self):
        self.replace("sections/introduction.tex", "TODO\n", "One.\n\nTwo.\n\n% a comment\n\nThree.\n")
        self.assertFails("14", "3 paragraphs")

    def test_c14_label_and_figure_are_not_paragraphs(self):
        self.replace("sections/introduction.tex", "TODO\n",
                     "\\label{sec:intro}\n\nOne.\n\n\\begin{figure}[t]\nx\n\n\\caption{c}\n\\end{figure}\n\nTwo.\n")
        self.assertNotIn("14", [k.split()[0] for k in self.failures()])

    def test_c14_introduction_two_paragraphs_pass(self):
        self.replace("sections/introduction.tex", "TODO\n", "One\nline.\n\n\n% comment only\n\nTwo.\n")
        self.assertNotIn("14", [k.split()[0] for k in self.failures()])

    def test_c15_stale_after_ai_log_change(self):
        log = self.root / "docs" / "planning" / "ai-log.md"
        log.write_text(log.read_text(encoding="utf-8").replace(
            "| 3b | 2026-11-29 |", "| 3b | 2026-11-30 |"), encoding="utf-8")
        self.assertFails("15", "models.tex")

    def test_c15_stale_after_decision_added(self):
        dec = self.root / "docs" / "planning" / "decisions.md"
        dec.write_text(dec.read_text(encoding="utf-8").replace(
            "| D10 |", "| D11 | 2026-11-11 | Eleven. | a | User | |\n| D10 |"), encoding="utf-8")
        self.assertFails("15", "counts.tex")

    def test_c15_hand_edit_of_generated_file(self):
        self.replace("generated/goals.tex", "Rule suite", "Rules suite")
        self.assertFails("15", "goals.tex")

    def test_c15_generated_file_missing(self):
        (self.report / "generated" / "counts.tex").unlink()
        self.assertFails("15", "counts.tex")

    def test_c15_commit_point_not_in_history(self):
        self.git = self.git._replace(is_ancestor=lambda sha: False)
        self.assertFails("15", "ancestor")

    def test_c15_commit_point_missing_from_git(self):
        # After an amend or a rebase the hash may not exist: a failure, not a crash.
        def gone(until):
            raise RuntimeError(f"fatal: bad object {until}")
        self.git = self.git._replace(is_ancestor=lambda sha: False, commits=gone)
        self.assertFails("15", "ancestor")

    def test_c15_commits_unreadable(self):
        def gone(until):
            raise RuntimeError("fatal: bad object")
        self.git = self.git._replace(commits=gone)
        self.assertFails("15", "cannot read")

    def test_c15_final_needs_counts_up_to_date(self):
        self.git = self.git._replace(changed_since=lambda sha: ["report/generated/counts.tex", "docs/planning/ai-log.md"])
        self.assertNotIn("15", [k.split()[0] for k in self.failures("skeleton")])
        self.assertFails("15", "docs/planning/ai-log.md", mode="final")

    def test_c15_final_allows_commits_of_generated_files_only(self):
        self.git = self.git._replace(changed_since=lambda sha: ["report/generated/counts.tex"])
        self.assertNotIn("15", [k.split()[0] for k in self.failures("final")])

    def test_c16_repo_url_missing(self):
        self.replace("sections/references.tex", REPO, "https://example.org/other")
        self.assertFails("16", REPO)

    def test_c16_ssh_remote_is_normalised(self):
        self.git = self.git._replace(remote_url=lambda: "git@github.com:someone/someone-acs-project.git")
        self.assertNotIn("16", [k.split()[0] for k in self.failures()])


class FinalMode(Fixture):
    def fill(self):
        for name in SECTIONS:
            self.write(f"sections/{name}.tex", self.read(f"sections/{name}.tex").replace("TODO", "Text."))
        self.replace("project_report.tex", "[Your Name]", "A Student")
        self.replace("project_report.tex", "[your@student.uni-lj.si]", "as1234@student.uni-lj.si")

    def test_c17_filled_report_passes(self):
        self.fill()
        self.assertEqual(self.failures("final"), {})

    def test_c17_todo_left(self):
        self.fill()
        self.replace("sections/results.tex", "Text.", "Text. TODO")
        self.assertFails("17", "results.tex", mode="final")

    def test_c17_a_number_of_the_agent_not_measured(self):
        self.fill()
        path = self.root / "report/generated/signals.tex"
        path.write_text(path.read_text(encoding="utf-8") + "\\newcommand{\\agentPoints}{TODO}\n", encoding="utf-8")
        self.assertFails("17", "generated/signals.tex", mode="final")

    def test_c17_demo_tag_missing_in_git(self):
        self.fill()
        self.git = self.git._replace(tag_exists=lambda tag: False)
        self.assertFails("17", "demo-1", mode="final")

    def test_c17_no_demo_tag_named(self):
        self.fill()
        self.replace("sections/references.tex", ", tag \\texttt{demo-1}", "")
        self.assertFails("17", "tag", mode="final")

    def test_c17_template_placeholder_left(self):
        self.fill()
        self.replace("sections/method.tex", "Text.", "[PLACEHOLDER] text")
        self.assertFails("17", "PLACEHOLDER", mode="final")

    def test_c17_template_name_placeholder_left(self):
        self.fill()
        self.replace("project_report.tex", "A Student", "[Your Name]")
        self.assertFails("17", "[Your Name]", mode="final")

    def test_c17_undefined_reference_in_log(self):
        self.fill()
        log = LOG_OK + "LaTeX Warning: Reference `fig:x' on page 2 undefined on input line 40.\n"
        self.assertFails("17", "undefined", mode="final", log=log)

    def test_c17_undefined_citation_in_log(self):
        self.fill()
        log = LOG_OK + "LaTeX Warning: Citation `pagat' on page 1 undefined on input line 12.\n"
        self.assertFails("17", "undefined", mode="final", log=log)

    def test_c17_no_build_log(self):
        self.fill()
        self.assertFails("17", "build", mode="final", log=None)

    def test_c17_page_count_reported(self):
        self.assertEqual(cr.page_count(LOG_OK), 3)
        self.assertIsNone(cr.page_count("no output line"))


class Words(unittest.TestCase):
    def test_strip_and_count(self):
        self.assertEqual(cr.count_words(r"\textbf{Two} words % and a comment"), 2)
        self.assertEqual(cr.count_words(r"95\% of \texttt{cargo test} runs"), 5)
        self.assertEqual(cr.count_words("\\begin{abstract}{Title words here}\nOne two.\n\\end{abstract}"), 2)


if __name__ == "__main__":
    unittest.main()
