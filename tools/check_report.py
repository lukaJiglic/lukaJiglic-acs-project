"""Checks the report skeleton against docs/specs/021-report-skeleton.md.

Two modes:
  --skeleton (default)  criteria 1-3 and 10-16: layout, coverage of R1-R19,
                        headings, model tags, goals, lengths, generated files,
                        the repository entry in the bibliography.
  --final               adds criterion 17: no TODO, the demo tag exists, no
                        template placeholder, no undefined reference in the
                        build log; reports the page count (no limit, open point H).

Prints one line per check and exits non-zero if any fails.
Run from the repository root:   python tools/check_report.py [--final]
Standard library only. Needs git; --final needs the log of a build
(python tools/build_report.py).
"""
from __future__ import annotations

import argparse
import hashlib
import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field
from pathlib import Path
from typing import Callable, NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parent))
import report_data as rd  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent

# The section files in the template's order (criterion 1) and their headings
# (criterion 11). None: no \section; the abstract and the bibliography.
SECTIONS = [
    ("abstract", None),
    ("introduction", "Introduction"),
    ("goals", "Goals and objectives"),
    ("stack", "Agentic stack used"),
    ("method", "Method --- how you directed the agents"),
    ("results", "Results"),
    ("limitations", "Limitations and next steps"),
    ("ai-use", "AI-use declaration"),
    ("references", None),
]
HEADINGS = [h for _, h in SECTIONS if h]

# Criterion 10: R10-R18 belong to the section the template gives them.
REQUIRED_PLACE = {
    "R10": "abstract", "R11": "introduction", "R12": "goals", "R13": "stack",
    "R14": "method", "R15": "results", "R16": "limitations", "R17": "ai-use",
    "R18": "references",
}
REQUIREMENTS = [f"R{i}" for i in range(1, 20)]

# Criterion 1: the template's preamble and title block, kept in this order.
PREAMBLE = [
    r"\documentclass[a4paper]{article}",
    r"\usepackage[utf8]{inputenc}\usepackage[T1]{fontenc}",
    r"\usepackage{erk}",
    r"\usepackage{times}",
    r"\usepackage{graphicx}",
    r"\usepackage[english]{babel}",
    r"\usepackage[top=22.5mm, bottom=22.5mm, left=22.5mm, right=22.5mm]{geometry}",
    r"\usepackage{booktabs,hyperref}",
    r"\def\footnotemark{}",
    r"\begin{document}",
]
TITLE_BLOCK = [r"\title{", r"\author{", r"\affiliation{", r"\email{", r"\maketitle"]
ERK_STY_SHA256 = "682951353e66ae9954193fe958e8399f5451e0e422bc458d87b6d791daf48b93"  # as copied, f98fc0c

STACK_HEADER = re.compile(
    r"\\textbf\{Tool\}\s*&\s*\\textbf\{Model \(pinned tag\)\}\s*&\s*\\textbf\{What it did\}")
TEXT_SUFFIXES = {".tex", ".sty", ".cls", ".bib", ".md", ".txt"}
# One per line, as tools/report_data.py writes them.
MACRO = re.compile(r"^\\newcommand\{(\\[A-Za-z]+)\}\{(.*)\}%", re.M)
GENERATED = ["counts.tex", "goals.tex", "models.tex", "signals.tex"]

# Criterion 17: placeholder text of the template.
PLACEHOLDERS = [
    "[PLACEHOLDER]", "[Title of Your Project]", "[Your Name]", "[your@student.uni-lj.si]",
    "[English title of your paper]", "[English abstract", "[Goal one", "[Goal two]",
    "<tool 2>", "<tag / version>", "<its role>", "<username>", "dingo/qwen",
]
DEMO_TAG = re.compile(r"tag\s+\\texttt\{([^}]+)\}")
UNDEFINED = re.compile(r"(LaTeX Warning: (Reference|Citation) .* undefined|There were undefined (references|citations))")
PAGES = re.compile(r"Output written on .*?\((\d+) pages?")
REGEN = r"run python tools\report_data.py"


class Git(NamedTuple):
    remote_url: Callable[[], str]
    commits: Callable[[str], list[str]]
    is_ancestor: Callable[[str], bool]
    tag_exists: Callable[[str], bool]
    changed_since: Callable[[str], list[str]]  # files changed between a commit and HEAD


def real_git(root: Path = ROOT) -> Git:
    def run(*args: str) -> subprocess.CompletedProcess:
        return subprocess.run(["git", *args], cwd=root, capture_output=True, text=True, encoding="utf-8")

    def remote_url() -> str:
        p = run("remote", "get-url", "origin")
        if p.returncode:
            raise RuntimeError("no git remote named origin")
        return p.stdout.strip()

    return Git(
        remote_url=remote_url,
        commits=lambda until: rd.read_commits(until, cwd=root),
        is_ancestor=lambda sha: run("merge-base", "--is-ancestor", sha, "HEAD").returncode == 0,
        tag_exists=lambda tag: run("rev-parse", "-q", "--verify", f"refs/tags/{tag}").returncode == 0,
        changed_since=lambda sha: run("diff", "--name-only", sha, "HEAD").stdout.split(),
    )


@dataclass
class Result:
    label: str
    problems: list[str] = field(default_factory=list)
    info: str = ""


# --------------------------------------------------------------------------- text helpers

def strip_comments(text: str) -> str:
    """Drops comment-only lines and trailing comments (a % not escaped)."""
    out = []
    for line in text.splitlines():
        if line.lstrip().startswith("%"):
            continue
        out.append(re.sub(r"(?<!\\)%.*$", "", line))
    return "\n".join(out)


NON_TEXT_ARG = re.compile(
    r"\\(?:cite|ref|eqref|pageref|autoref|label|url|input|include|bibitem)\*?(?:\[[^\]]*\])?\{[^}]*\}")


def count_words(text: str) -> int:
    """Words after LaTeX commands are stripped (criterion 14)."""
    t = strip_comments(text)
    t = re.sub(r"\\begin\{abstract\}\{[^{}]*\}", " ", t)
    t = re.sub(r"\\(?:begin|end)\{[^}]*\}", " ", t)
    t = NON_TEXT_ARG.sub(" ", t)
    t = re.sub(r"\\[A-Za-z@]+\*?", " ", t)
    t = re.sub(r"\\.", " ", t)
    t = re.sub(r"[{}~\[\]]", " ", t)
    return sum(1 for w in t.split() if re.search(r"\w", w))


def count_paragraphs(text: str) -> int:
    t = strip_comments(text)
    t = re.sub(r"\\section\*?\{[^}]*\}", "", t)
    # Floats and labels are not paragraphs of text.
    t = re.sub(r"\\begin\{(figure|table)\*?\}.*?\\end\{\1\*?\}", "", t, flags=re.S)
    t = re.sub(r"\\label\{[^}]*\}", "", t)
    t = re.sub(r"\\par\b", "\n\n", t)
    blocks = re.split(r"\n\s*\n", t)
    return sum(1 for b in blocks if b.strip())


def normalise_remote(url: str) -> str:
    url = url.strip()
    m = re.match(r"^(?:ssh://)?git@([^:/]+)[:/](.+)$", url)
    if m:
        url = f"https://{m.group(1)}/{m.group(2)}"
    if url.endswith(".git"):
        url = url[:-4]
    return url.rstrip("/")


def page_count(log_text: str) -> int | None:
    m = PAGES.search(log_text or "")
    return int(m.group(1)) if m else None


# --------------------------------------------------------------------------- the checks

class Report:
    def __init__(self, root: Path):
        self.root = root
        self.dir = root / "report"

    def path(self, name: str) -> Path:
        return self.dir / "sections" / f"{name}.tex"

    def raw(self, name: str) -> str:
        p = self.path(name)
        return p.read_text(encoding="utf-8") if p.is_file() else ""

    def text(self, name: str, expand: bool = False) -> str:
        """Section text without comments; with expand, \\input{generated/...} is read in."""
        t = strip_comments(self.raw(name))
        if expand:
            def inp(m: re.Match) -> str:
                p = self.dir / (m.group(1) + ("" if m.group(1).endswith(".tex") else ".tex"))
                return strip_comments(p.read_text(encoding="utf-8")) if p.is_file() else ""
            t = re.sub(r"\\input\{([^}]+)\}", inp, t)
        return t

    def with_macros(self, text: str) -> str:
        """The text with the macros of the generated files written out."""
        for name in GENERATED:
            p = self.dir / "generated" / name
            if p.is_file():
                for macro, value in MACRO.findall(p.read_text(encoding="utf-8")):
                    text = re.sub(re.escape(macro) + r"(?![A-Za-z])(?:\{\})?", lambda _: value, text)
        return text

    def covers(self, name: str) -> set[str]:
        lines = [ln for ln in self.raw(name).splitlines() if ln.startswith("% covers:")]
        return {r for ln in lines for r in re.findall(r"\bR\d+\b", ln)}


def c1_layout(rep: Report) -> list[str]:
    probs = []
    main_p = rep.dir / "project_report.tex"
    if not main_p.is_file():
        return ["report/project_report.tex is missing"]
    main = strip_comments(main_p.read_text(encoding="utf-8"))
    lines = [ln.strip() for ln in main.splitlines()]
    pos = 0
    for want in PREAMBLE:
        try:
            pos = lines.index(want, pos) + 1
        except ValueError:
            probs.append(f"preamble line missing or out of order: {want}")
    idx = [main.find(t) for t in TITLE_BLOCK]
    for t, i in zip(TITLE_BLOCK, idx):
        if i < 0:
            probs.append(f"title block lacks {t}")
    if all(i >= 0 for i in idx) and idx != sorted(idx):
        probs.append("title block out of order")
    got = re.findall(r"\\input\{sections/([\w-]+)\}", main)
    want = [n for n, _ in SECTIONS]
    for n in want:
        if n not in got:
            probs.append(f"main file does not \\input sections/{n}")
        elif not rep.path(n).is_file():
            probs.append(f"sections/{n}.tex is missing")
    if set(got) >= set(want) and [g for g in got if g in want] != want:
        probs.append(f"sections are \\input out of order: {', '.join(got)}")
    for g in got:
        if g not in want:
            probs.append(f"main file \\inputs sections/{g}, which is not a template section")
    sty = rep.dir / "erk.sty"
    if not sty.is_file() or hashlib.sha256(sty.read_bytes()).hexdigest() != ERK_STY_SHA256:
        probs.append("report/erk.sty is changed or missing; it must stay as copied")
    return probs


def c2_comments(rep: Report) -> list[str]:
    probs = []
    for name, _ in SECTIONS:
        raw = rep.raw(name)
        lead = []
        for ln in raw.splitlines():
            if not ln.startswith("%"):
                break
            lead.append(ln)
        if not lead or not lead[0].startswith("% covers:"):
            probs.append(f"sections/{name}.tex does not start with % covers:")
        for key in ("% holds:", "% sources:"):
            if not any(ln.startswith(key) for ln in lead):
                probs.append(f"sections/{name}.tex lacks a {key} line in its first comment block")
    return probs


def c3_tabs(rep: Report) -> list[str]:
    probs = []
    for p in sorted(rep.dir.rglob("*")):
        if p.is_file() and (p.suffix in TEXT_SUFFIXES or p.name == ".gitignore"):
            if b"\t" in p.read_bytes():
                probs.append(f"tab character in {p.relative_to(rep.dir).as_posix()}")
    if not STACK_HEADER.search(rep.text("stack")):
        probs.append('stack table header in sections/stack.tex is not "Tool", "Model (pinned tag)", "What it did"')
    return probs


def c10_covers(rep: Report) -> list[str]:
    probs = []
    every = set().union(*(rep.covers(n) for n, _ in SECTIONS))
    for r in REQUIREMENTS:
        if r not in every:
            probs.append(f"{r} is named in no % covers: line")
    for r, name in REQUIRED_PLACE.items():
        if r in every and r not in rep.covers(name):
            probs.append(f"{r} is not in the % covers: line of sections/{name}.tex")
    return probs


def c11_headings(rep: Report) -> list[str]:
    probs = []
    got = [h for n, _ in SECTIONS for h in re.findall(r"\\section\*?\{([^}]*)\}", rep.text(n))]
    if got != HEADINGS:
        if sorted(got) == sorted(HEADINGS):
            probs.append(f"headings out of order: {' / '.join(got)}")
        else:
            wrong = [h for h in got if h not in HEADINGS]
            lost = [h for h in HEADINGS if h not in got]
            probs.append(f"headings differ from the template's: not the template's {wrong}; missing {lost}")
    if r"\begin{abstract}" not in rep.text("abstract"):
        probs.append(r"sections/abstract.tex has no \begin{abstract}")
    if r"\begin{thebibliography}" not in rep.text("references"):
        probs.append(r"sections/references.tex has no \begin{thebibliography}")
    return probs


def c12_tags(rep: Report) -> list[str]:
    probs = []
    tags = rd.log_tags(rd.parse_ai_log((rep.root / "docs/planning/ai-log.md").read_text(encoding="utf-8")))
    tables = " ".join(re.findall(r"\\begin\{tabular\}.*?\\end\{tabular\}", rep.text("stack"), flags=re.S))
    models_p = rep.dir / "generated" / "models.tex"
    models = strip_comments(models_p.read_text(encoding="utf-8")) if models_p.is_file() else ""
    for t in tags:
        whole = re.compile(rf"(?<![\w-]){re.escape(t)}(?![\w-])")  # not a prefix of a longer tag
        if not whole.search(tables):
            probs.append(f"{t} is not in the stack table of sections/stack.tex")
        if not whole.search(models):
            probs.append(f"{t} is not in generated/models.tex")
    return probs


def c13_goals(rep: Report) -> list[str]:
    readme = [g.id for g in rd.parse_readme_goals((rep.root / "README.md").read_text(encoding="utf-8"))]
    got = re.findall(r"\\item\[(G[^\].]*)\.?\]", rep.text("goals", expand=True))
    probs = []
    if readme != [f"G{i}" for i in range(1, len(readme) + 1)]:
        probs.append(f"README goal ids are not G1..G{len(readme)} in order: {', '.join(readme)}")
    if got != readme:
        if sorted(got) == sorted(readme):
            probs.append("goals in the goals section are out of order: " + ", ".join(got))
        else:
            only_r = [g for g in readme if g not in got]
            only_s = [g for g in got if g not in readme]
            probs.append(f"goals in README.md not in the report: {only_r}; in the report, not in README.md: {only_s}")
    return probs


def c14_lengths(rep: Report) -> list[str]:
    probs = []
    n = count_words(rep.with_macros(rep.raw("abstract")))
    if n > 200:
        probs.append(f"abstract has {n} words, more than 200")
    p = count_paragraphs(rep.raw("introduction"))
    if p > 2:
        probs.append(f"introduction has {p} paragraphs, more than 2")
    return probs


def c15_generated(rep: Report, git: Git, mode: str = "skeleton") -> tuple[list[str], str]:
    """Reruns the generator up to the commit the files name and compares.

    The files cannot count the commit that holds them, so they name the commit
    they counted up to. In --final mode every commit after it may change only
    report/generated/, so the counts are those of the final history.
    """
    gen = rep.dir / "generated"
    have = {n: (gen / n).read_bytes() for n in GENERATED if (gen / n).is_file()}
    probs = [f"generated/{n} is missing; {REGEN}" for n in GENERATED if n not in have]
    points = {rd.read_until(b.decode("utf-8")) for b in have.values()}
    if not have:
        return probs, ""
    if None in points or len(points) != 1:
        return probs + [f"generated files do not name one commit point; {REGEN}"], ""
    until = points.pop()
    info = f"commits counted up to {until[:12]}"
    if not git.is_ancestor(until):
        # After an amend or a rebase the commit may not exist at all.
        return probs + [f"commit {until[:12]} of the generated files is not an ancestor of HEAD; {REGEN}"], info
    try:
        commits = git.commits(until)
    except Exception as e:  # noqa: BLE001
        return probs + [f"cannot read the commits up to {until[:12]}: {e}; {REGEN}"], info
    files = rd.render_all(rep.root, commits, until)
    with tempfile.TemporaryDirectory() as tmp:
        rd.write_all(files, Path(tmp))
        for n in GENERATED:
            if n in have and (Path(tmp) / n).read_bytes() != have[n]:
                probs.append(f"generated/{n} is stale; {REGEN}")
    changed = [f for f in git.changed_since(until) if not f.startswith("report/generated/")]
    if changed:
        info += f"; {len(changed)} files changed since"
        if mode == "final":
            probs.append(f"commits after {until[:12]} change files other than report/generated/ "
                         f"({', '.join(changed[:5])}{', ...' if len(changed) > 5 else ''}); {REGEN}")
    return probs, info


def c16_bibliography(rep: Report, git: Git) -> list[str]:
    try:
        url = normalise_remote(git.remote_url())
    except Exception as e:  # noqa: BLE001
        return [f"cannot read the git remote: {e}"]
    if url not in rep.text("references"):
        return [f"no bibliography entry with the repository URL {url}"]
    return []


def c17_final(rep: Report, git: Git, log_text: str | None) -> tuple[list[str], str]:
    probs = []
    files = [rep.dir / "project_report.tex"] + [rep.path(n) for n, _ in SECTIONS]
    # A number of the agent that was not measured is a TODO there.
    files += [rep.dir / "generated" / n for n in GENERATED]
    for p in files:
        if not p.is_file():
            continue
        rel = p.relative_to(rep.dir).as_posix()
        text = p.read_text(encoding="utf-8")
        if "TODO" in text:
            probs.append(f"TODO left in {rel}")
        for ph in PLACEHOLDERS:
            if ph in strip_comments(text):
                probs.append(f"template placeholder {ph} left in {rel}")
    tags = DEMO_TAG.findall(rep.text("references"))
    if not tags:
        probs.append(r"the bibliography names no demo tag (as: tag \texttt{name})")
    for t in tags:
        if not git.tag_exists(t):
            probs.append(f"demo tag {t} does not exist in git")
    info = ""
    if log_text is None:
        probs.append(r"no build log; run python tools\build_report.py first")
    else:
        for line in log_text.splitlines():
            if UNDEFINED.search(line):
                probs.append(f"build log: {line.strip()}")
        n = page_count(log_text)
        info = f"{n} pages (no limit, open point H)" if n is not None else "page count not found in the log"
    return probs, info


def run_checks(root: Path, mode: str, git: Git, log_text: str | None = None) -> list[Result]:
    rep = Report(root)
    out = [
        Result("1  layout: template preamble, sections in order, erk.sty unchanged", c1_layout(rep)),
        Result("2  each section starts with % covers:, % holds:, % sources:", c2_comments(rep)),
        Result("3  no tab character in report/; stack table header", c3_tabs(rep)),
        Result("10 R1-R19 in % covers:; R10-R18 in their template section", c10_covers(rep)),
        Result("11 section headings are the template's, in its order", c11_headings(rep)),
        Result("12 every AI-log model tag in the stack table and models.tex", c12_tags(rep)),
        Result("13 goals section has README's G ids in order", c13_goals(rep)),
        Result("14 abstract <= 200 words; introduction <= 2 paragraphs", c14_lengths(rep)),
        Result("15 generated files are current", *c15_generated(rep, git, mode)),
        Result("16 bibliography names the repository URL", c16_bibliography(rep, git)),
    ]
    if mode == "final":
        probs, info = c17_final(rep, git, log_text)
        out.append(Result("17 final: no TODO, demo tag, no placeholder, clean build log", probs, info))
    return out


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Checks the report skeleton (spec 021).")
    g = ap.add_mutually_exclusive_group()
    g.add_argument("--skeleton", dest="mode", action="store_const", const="skeleton")
    g.add_argument("--final", dest="mode", action="store_const", const="final")
    args = ap.parse_args(argv)
    mode = args.mode or "skeleton"
    log_p = ROOT / "report" / "project_report.log"
    log_text = log_p.read_text(encoding="utf-8", errors="replace") if log_p.is_file() else None
    results = run_checks(ROOT, mode, real_git(ROOT), log_text)
    width = max(len(r.label) for r in results)
    failed = 0
    for r in results:
        print(f"{'FAIL' if r.problems else 'PASS'}  {r.label.ljust(width)}  {r.info}".rstrip())
        for p in r.problems:
            print(f"      - {p}")
        failed += bool(r.problems)
    print(f"\n{len(results) - failed} of {len(results)} checks passed ({mode} mode)")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
