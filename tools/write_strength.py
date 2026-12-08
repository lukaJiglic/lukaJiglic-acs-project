"""Writes a release's strength file from its match file (spec 022, criterion 18).

The app's setup sheet shows one line per trained level: points per deal
against the rule bot, the 95% interval, the number of deals, the model's name
and date. Those numbers come from this file, not typed by hand.

h in the match file is half the difference of the two one-against-three
directions (D158), in reward units of (own entry - mean of the other three)
/ 50. Times 50 it is points per deal above the mean of the other three
seats, averaged over both directions (spec 022, reading 2).

The match file is the Python evaluator's (`b_name`) or the Rust arena's
summary (`a`, `b`; spec 032, criterion 8). From the arena the trained
model must be bot A, and the choice rule in A's name is written out.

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
from pathlib import Path, PureWindowsPath

ROOT = Path(__file__).resolve().parent.parent

# The divisor of the training reward (src/train/tarok_train/contract.py).
REWARD_SCALE = 50

# The net bot's choice rules (src/bots/src/net.rs, spec 032). The arena
# adds the rule to the bot's name, except the default `draw`.
CHOICE_RULES = ("draw", "likely-before-play", "likely-everywhere", "drop-under-10")


def opponent_and_choice(data: dict, match_path: Path, model_dir: Path) -> tuple[str, str | None]:
    """The opponent's name and, for an arena summary, A's choice rule.

    The arena names a net `net:PATH` or `net:PATH:RULE`; PATH must be the
    model folder's own `model.safetensors`."""
    if "b_name" in data:
        return data["b_name"], None
    a, b = data.get("a"), data.get("b")
    if not isinstance(a, str) or not isinstance(b, str):
        raise SystemExit(f"{match_path}: neither b_name nor the arena's a and b")
    if not a.startswith("net:"):
        raise SystemExit(f"{match_path}: bot A is {a!r}, not the trained model")
    if b.startswith("net:"):
        raise SystemExit(f"{match_path}: bot B is a net too; the strength line is against a rule bot")
    weights, choice = a[len("net:") :], "draw"
    head, _, last = weights.rpartition(":")
    if last in CHOICE_RULES:
        weights, choice = head, last
    elif not last.endswith(".safetensors"):
        raise SystemExit(f"{match_path}: bot A {a!r} is neither a weight file nor a file and a choice rule")
    w = PureWindowsPath(weights)
    if w.name != "model.safetensors" or w.parent.name != model_dir.resolve().name:
        raise SystemExit(f"{match_path}: bot A plays {weights!r}, not {model_dir.name}/model.safetensors")
    return b, choice


def strength(match_path: Path, model_dir: Path) -> dict:
    data = json.loads(match_path.read_text(encoding="utf-8"))
    if not str(data.get("unit", "")).endswith(f"/ {REWARD_SCALE}"):
        raise SystemExit(f"{match_path}: unexpected unit {data.get('unit')!r}")
    h = data["statistics"]["h"]
    opponent, choice = opponent_and_choice(data, match_path, model_dir)
    model_md = (model_dir / "MODEL.md").read_text(encoding="utf-8")
    found = re.search(r"on (\d{4}-\d{2}-\d{2})", model_md)
    if not found:
        raise SystemExit(f"{model_dir / 'MODEL.md'}: no export date")
    try:
        source = match_path.resolve().relative_to(ROOT).as_posix()
    except ValueError:
        source = match_path.name
    out = {
        "model": model_dir.name,
        "date": found.group(1),
        "opponent": opponent,
        "deals": data["deals"],
        "seatings": data["seatings"],
        "seed": data["seed"],
        "h": {k: h[k] for k in ("mean", "low", "high")},
        "points_per_deal": {k: h[k] * REWARD_SCALE for k in ("mean", "low", "high")},
        "unit": "points per deal above the mean of the other three seats, half the paired difference (D158) times 50",
        "source": source,
        "source_sha256": hashlib.sha256(match_path.read_bytes()).hexdigest(),
    }
    if choice is not None:
        out["choice"] = choice
    return out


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
