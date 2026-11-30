"""Builds report/project_report.pdf (spec 021, criterion 18, open point A).

Runs pdflatex twice in report/ (the second run resolves the references),
then reads the log. Exits 0 and writes the PDF on success. On a LaTeX error it
prints the first error from the log and exits 1; without pdflatex it exits 2.

Run from the repository root:   python tools/build_report.py
Standard library only. Needs pdflatex on the path (MiKTeX on the training PC,
TeX Live in CI).
"""
from __future__ import annotations

import argparse
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAIN = "project_report"
FLAGS = ["-interaction=nonstopmode", "-halt-on-error"]


def first_error(log_text: str) -> str | None:
    """The first "! ..." error of a TeX log with its context up to the "l.N" line."""
    lines = log_text.splitlines()
    for i, line in enumerate(lines):
        if line.startswith("!"):
            out = [line]
            for nxt in lines[i + 1:i + 8]:
                out.append(nxt)
                if re.match(r"^l\.\d+", nxt):
                    break
            return "\n".join(out)
    return None


def undefined_warnings(log_text: str) -> list[str]:
    return [ln.strip() for ln in log_text.splitlines()
            if re.search(r"LaTeX Warning: (Reference|Citation) .* undefined", ln)]


def build(report_dir: Path, runs: int = 2) -> int:
    exe = shutil.which("pdflatex")
    if exe is None:
        print("pdflatex not found on the path. Install MiKTeX or TeX Live.")
        return 2
    log_p = report_dir / f"{MAIN}.log"
    start = time.perf_counter()
    for run in range(1, runs + 1):
        proc = subprocess.run([exe, *FLAGS, f"{MAIN}.tex"], cwd=report_dir,
                              capture_output=True, text=True, encoding="utf-8", errors="replace")
        log_text = log_p.read_text(encoding="utf-8", errors="replace") if log_p.is_file() else ""
        if proc.returncode != 0:
            err = first_error(log_text) or first_error(proc.stdout) or proc.stdout[-2000:]
            print(f"pdflatex run {run} failed with exit code {proc.returncode}. First error:")
            print(err)
            return 1
    seconds = time.perf_counter() - start
    pdf = report_dir / f"{MAIN}.pdf"
    if not pdf.is_file():
        print(f"pdflatex exited 0 but {pdf} is missing")
        return 1
    m = re.search(r"Output written on .*?\((\d+) pages?", log_text)
    pages = m.group(1) if m else "?"
    print(f"wrote {pdf} ({pages} pages) in {seconds:.1f} s, {runs} pdflatex runs")
    for w in undefined_warnings(log_text):
        print(f"warning: {w}")
    return 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Builds the report PDF with pdflatex.")
    ap.add_argument("--dir", default=str(ROOT / "report"), help="folder with project_report.tex")
    args = ap.parse_args(argv)
    # A redirected console on Windows may be cp1252; a LaTeX message must not crash the print.
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")
    return build(Path(args.dir))


if __name__ == "__main__":
    sys.exit(main())
