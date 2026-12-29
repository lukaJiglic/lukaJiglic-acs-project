"""Makes another release the app's agent (docs/final-agent.md, step 2).

Writes the new name, the SHA-256 of its weights and its measured level lines
into the code, the lessons and the tests that hold them. `lessons check` then
says whether the new agent plays the taught moves. The golden file, the
documents and their numbers are not touched: programs or people write those.
The places left are listed.

Run from the repository root:   python tools/change_agent.py tarok-c7 [--dry-run]
Standard library only.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from report_data import SHIPPED, shipped_model  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
FILES = ["model.safetensors", "MODEL.md", "strength.json", "signals.json", "coach.json"]
# The code and the tests that name the agent. In golden/ the parity test writes.
CODE = ["src/app/src/model/shipped.ts", "src/app/scripts/*.mjs", "src/app/tests/unit/*.ts", "src/app/tests/e2e/*.ts",
        "src/app/engine-wasm/tests/*.rs", "src/app/README.md", "src/app/src/lessons/*.json", "src/bots/src/attribution.rs", "src/bots/src/lessons.rs",
        "src/bots/tests/attribution.rs"]
# The test that holds the lines of the levels screen, one per step.
LEVEL_LINES = "src/app/tests/unit/net-level.test.ts"
# The line of the belief network, where a release has one (spec 054).
BELIEF = re.compile(r"^(export const SHIPPED_BELIEF: URL \| null = ).*", re.M)
LEVEL_LINE = re.compile(r"'[^'\n]* točke na igro proti Pravilom [^'\n]*'")
# Records of what was: they keep the old name.
HISTORY = ("docs/progress.md", "docs/planning/", "docs/specs/", "docs/eval/", "docs/build-plan.md", "models/",
           "src/bots/results/", "report/generated/")


def named(name: str) -> re.Pattern[str]:
    """The name itself, not that of a longer number: tarok-c1 is not in tarok-c12."""
    return re.compile(rf"(?<![\w-]){re.escape(name)}(?!\d)")


def weights_sha(root: Path, name: str) -> str:
    return hashlib.sha256((root / "models" / name / "model.safetensors").read_bytes()).hexdigest()


def check_release(root: Path, name: str) -> str:
    """The SHA-256 of the release's weights; ends the program if its files do not fit together."""
    folder = root / "models" / name
    missing = [f for f in FILES if not (folder / f).is_file()]
    if missing:
        sys.exit(f"models/{name}: missing {', '.join(missing)}")
    sha = weights_sha(root, name)
    if json.loads((folder / "strength.json").read_text(encoding="utf-8")).get("model") != name:
        sys.exit(f"models/{name}/strength.json is of another model")
    if json.loads((folder / "signals.json").read_text(encoding="utf-8"))["weights"]["sha256"] != sha:
        sys.exit(f"models/{name}/signals.json was measured on other weights")
    if sha not in (folder / "MODEL.md").read_text(encoding="utf-8"):
        sys.exit(f"models/{name}/MODEL.md does not name the weights' SHA-256 {sha}")
    belief = folder / "belief.safetensors"
    if belief.is_file():
        second = hashlib.sha256(belief.read_bytes()).hexdigest()
        if second not in (folder / "MODEL.md").read_text(encoding="utf-8"):
            sys.exit(f"models/{name}/MODEL.md does not name the SHA-256 of belief.safetensors, {second}")
    return sha


def level_lines(strength: dict) -> list[str]:
    """As `stepLine` of src/app/src/game/strength.ts writes them in Slovenian."""
    def one(x: float) -> str:
        return f"{math.floor(x * 10 + 0.5) / 10:.1f}".replace(".", ",")

    y, m, d = (int(x) for x in strength["date"].split("-"))
    lines = []
    for step in strength["steps"]:
        p = step["points_per_deal"]
        deals = f"{step['deals']:,}".replace(",", ".")
        lines.append(f"'+{one(p['mean'])} točke na igro proti Pravilom ({one(p['low'])} do {one(p['high'])}), "
                     f"{deals} iger · {strength['model']}, {d}. {m}. {y}'")
    return lines


def change(root: Path, new: str, dry: bool = False) -> list[str]:
    """Changes the code to the release `new`; the files that change. Nothing changes if it is refused."""
    old = shipped_model(root)
    if old == new:
        sys.exit(f"{new} is already the app's agent")
    sha = check_release(root, new)
    old_sha = weights_sha(root, old)
    strength = json.loads((root / "models" / new / "strength.json").read_text(encoding="utf-8"))
    texts = {}
    for path in sorted({p for pattern in CODE for p in root.glob(pattern)}):
        before = path.read_bytes().decode("utf-8")
        name = path.relative_to(root).as_posix()
        text = before
        if name == LEVEL_LINES:
            lines = level_lines(strength)
            held = LEVEL_LINE.findall(text)
            if len(held) != len(lines):
                sys.exit(f"{name} holds {len(held)} level lines, strength.json has {len(lines)} steps")
            for was, now in zip(held, lines):
                text = text.replace(was, now)
        text = named(old).sub(new, text).replace(old_sha, sha)
        if name == SHIPPED:
            there = (root / "models" / new / "belief.safetensors").is_file()
            line = f"new URL('../../../../models/{new}/belief.safetensors', import.meta.url)" if there else "null"
            text, n = BELIEF.subn(lambda m: m.group(1) + line, text)
            if there and n != 1:
                sys.exit(f"{name} has {n} lines SHIPPED_BELIEF for the belief network")
        if text != before:
            texts[name] = text
    if not dry:
        for name, text in texts.items():
            (root / name).write_bytes(text.encode("utf-8"))
    return list(texts)


def left(root: Path, old: str, files: list[str]) -> list[tuple[str, int, str]]:
    """The lines that still name `old`, but for the records."""
    found = []
    for name in files:
        path = root / name
        if (name.startswith(HISTORY) and name != "models/README.md") or not path.is_file():
            continue
        try:
            lines = path.read_text(encoding="utf-8").splitlines()
        except UnicodeDecodeError:
            continue
        found += [(name, n, line.strip()) for n, line in enumerate(lines, 1) if named(old).search(line)]
    return found


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("new", help="the folder under models/")
    ap.add_argument("--dry-run", action="store_true", help="say what would change, write nothing")
    args = ap.parse_args(argv)
    sys.stdout.reconfigure(encoding="utf-8")
    old = shipped_model(ROOT)
    for name in change(ROOT, args.new, args.dry_run):
        print(("would change " if args.dry_run else "changed ") + name)
    files = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True).stdout
    changed = set() if not args.dry_run else {n for p in CODE for n in (x.relative_to(ROOT).as_posix() for x in ROOT.glob(p))}
    print(f"\n{old} is still named here; docs/final-agent.md says who writes each:")
    for name, n, line in left(ROOT, old, [f for f in files.decode("utf-8").split("\0") if f and f not in changed]):
        print(f"  {name}:{n}: {line[:110]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
