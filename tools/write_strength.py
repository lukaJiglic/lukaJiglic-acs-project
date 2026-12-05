"""Writes a release's strength file from its match file (spec 022, criterion 18).

The app's setup sheet shows one line per trained level: points per deal
against the rule bot, the 95% interval, the number of deals, the model's name
and date. Those numbers come from this file, not typed by hand.

h in the match file is half the difference of the two one-against-three
directions (D158), in reward units of (own entry - mean of the other three)
/ 50. Times 50 it is points per deal above the mean of the other three
seats, averaged over both directions (spec 022, reading 2).

Usage (cmd, from the repo root):

    python tools\\write_strength.py --match src\\train\\runs\\full-c-transformer-20261201-160545\\match-006000-vs-rule-v0-s12100-d10000.json --model models\\tarok-c1

With --check it writes nothing and exits 1 if the committed file differs.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# The divisor of the training reward (src/train/tarok_train/contract.py).
REWARD_SCALE = 50


def strength(match_path: Path, model_dir: Path) -> dict:
    data = json.loads(match_path.read_text(encoding="utf-8"))
    if not str(data.get("unit", "")).endswith(f"/ {REWARD_SCALE}"):
        raise SystemExit(f"{match_path}: unexpected unit {data.get('unit')!r}")
    h = data["statistics"]["h"]
    model_md = (model_dir / "MODEL.md").read_text(encoding="utf-8")
    found = re.search(r"on (\d{4}-\d{2}-\d{2})", model_md)
    if not found:
        raise SystemExit(f"{model_dir / 'MODEL.md'}: no export date")
    try:
        source = match_path.resolve().relative_to(ROOT).as_posix()
    except ValueError:
        source = match_path.name
    return {
        "model": model_dir.name,
        "date": found.group(1),
        "opponent": data["b_name"],
        "deals": data["deals"],
        "seatings": data["seatings"],
        "seed": data["seed"],
        "h": {k: h[k] for k in ("mean", "low", "high")},
        "points_per_deal": {k: h[k] * REWARD_SCALE for k in ("mean", "low", "high")},
        "unit": "points per deal above the mean of the other three seats, half the paired difference (D158) times 50",
        "source": source,
        "source_sha256": hashlib.sha256(match_path.read_bytes()).hexdigest(),
    }


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--match", type=Path, required=True)
    p.add_argument("--model", type=Path, required=True)
    p.add_argument("--check", action="store_true")
    args = p.parse_args(argv)
    if not args.match.exists():
        print(f"{args.match} does not exist", file=sys.stderr)
        return 2
    text = json.dumps(strength(args.match, args.model), indent=2) + "\n"
    out = args.model / "strength.json"
    if args.check:
        same = out.exists() and out.read_text(encoding="utf-8") == text
        print(f"{out}: {'agrees with' if same else 'differs from'} {args.match}")
        return 0 if same else 1
    out.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
