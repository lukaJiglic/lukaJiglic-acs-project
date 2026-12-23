"""Tests for tools/build_report.py (criterion 18 of docs/specs/021-report-skeleton.md).

The log parsing runs everywhere. The two builds run only where pdflatex is on
the path (this PC and the `report` CI job); elsewhere they are skipped.
Run from the repository root:  python -m unittest discover -s tools/tests -v
"""
from __future__ import annotations

import io
import shutil
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

TOOLS = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(TOOLS))

import build_report as br  # noqa: E402

LOG = r"""This is pdfTeX
(./sections/method.tex
! Undefined control sequence.
l.12 \nosuchcommand

Here is how much of TeX's memory you used:
"""


class LogParsing(unittest.TestCase):
    def test_c18_first_error_with_line(self):
        err = br.first_error(LOG)
        self.assertTrue(err.startswith("! Undefined control sequence."))
        self.assertIn("l.12 \\nosuchcommand", err)
        self.assertNotIn("memory", err)

    def test_c18_no_error(self):
        self.assertIsNone(br.first_error("This is pdfTeX\nOutput written on x.pdf (1 page).\n"))

    def test_undefined_warnings(self):
        log = "LaTeX Warning: Reference `tab:x' on page 1 undefined on input line 3.\n"
        self.assertEqual(len(br.undefined_warnings(log)), 1)


@unittest.skipIf(shutil.which("pdflatex") is None, "pdflatex not on the path")
class Build(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self._tmp.name) / "report"
        shutil.copytree(TOOLS.parent / "report", self.dir,
                        ignore=shutil.ignore_patterns("*.pdf", "*.aux", "*.log", "*.out"))

    def tearDown(self):
        self._tmp.cleanup()

    def run_build(self) -> tuple[int, str]:
        buf = io.StringIO()
        with redirect_stdout(buf):
            code = br.build(self.dir)
        return code, buf.getvalue()

    def test_c18_build_succeeds_and_writes_pdf(self):
        code, out = self.run_build()
        self.assertEqual(code, 0, out)
        self.assertTrue((self.dir / "project_report.pdf").is_file())

    def test_c18_broken_build_exits_nonzero_with_first_error(self):
        p = self.dir / "sections" / "method.tex"
        # At the start of the file: a written section holds no TODO to hang it on.
        p.write_text("\\nosuchcommand\n" + p.read_text(encoding="utf-8"), encoding="utf-8")
        code, out = self.run_build()
        self.assertNotEqual(code, 0)
        self.assertIn("Undefined control sequence", out)
        self.assertIn("nosuchcommand", out)


if __name__ == "__main__":
    unittest.main()
