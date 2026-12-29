"""Writes a release's strength file from its match files (spec 022, criterion 18; spec 032, criterion 28).

The app's setup sheet shows one line per step of the trained level: points
per deal against the rule bot, the 95% interval, the number of deals, the
model's name and date. Those numbers come from this file, not typed by hand.
A step is a temperature T of card play (spec 032 part 1b, D218); each step
has its own match file and its own line.

h in the match file is half the difference of the two one-against-three
directions (D158), in reward units of (own entry - mean of the other three)
/ 50. Times 50 it is points per deal above the mean of the other three
seats, averaged over both directions (spec 022, reading 2).

The match file is the Python evaluator's (`b_name`) or the Rust arena's
summary (`a`, `b`; spec 032, criterion 8). From the arena the trained
model must be bot A, and the choice rule in A's name is written out.

The steps come from the Rust arena's summaries. A file's choice rule must
give the step's T: `likely-everywhere`, `search` (the most likely action
with the search in card play, spec 040), `likely-P-A` (that search on draws
that fit the network's guess, spec 044) and `exact-A-N-L` (on hands dealt
straight from the guess, spec 046) are T = 0,
`likely-before-play` is T = 1, `tempered-X` is T = X.

Usage (cmd, from the repo root), one --step T NAME FILE per step:

    python tools\\write_strength.py --model models\\tarok-c1 --step 0 level.net.step.hard src\\bots\\results\\s032-likely-everywhere-vs-rule-v0-32100.json --step 1.5 level.net.step.medium src\\bots\\results\\s032-tempered-1.5-vs-rule-v0-32100.json --step 3 level.net.step.easier src\\bots\\results\\s032-tempered-3-vs-rule-v0-32100.json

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
# adds the rule to the bot's name, except the default `draw`. A tempered
# rule is `tempered-T` (spec 032, criterion 23).
CHOICE_RULES = ("draw", "likely-before-play", "likely-everywhere", "drop-under-10", "search")
TEMPERED = re.compile(r"tempered-(.*)")
# The search on draws that fit the network's guess: the pool and the power
# (spec 044, D384).
LIKELY = re.compile(r"likely-([1-9][0-9]*)-([0-9.]+)")

# The search on hands dealt straight from the guess: the power, the hands and
# the weight of the network's opinion (spec 046).
EXACT = re.compile(r"exact-([0-9.]+)-([1-9][0-9]*)-([0-9.]+)")

# The fewest hands in a pool, as REDRAWS in play_choice.rs.
MIN_POOL = 128

# The largest T in hundredths, as MAX_TEMPERATURE_HUNDREDTHS in net.rs.
MAX_HUNDREDTHS = 1000


def parse_hundredths(text: str) -> int | None:
    """T in hundredths from 0 to 10 with at most two decimals, as the bots
    crate parses it; anything else is None."""
    m = re.fullmatch(r"([0-9]{1,2})(?:\.([0-9]{1,2}))?", text)
    if not m:
        return None
    value = int(m.group(1)) * 100 + int((m.group(2) or "0").ljust(2, "0"))
    return value if value <= MAX_HUNDREDTHS else None


def format_hundredths(hundredths: int) -> str:
    """T in hundredths as the bots crate names it: 50 is 0.5, 205 is 2.05."""
    whole, frac = divmod(hundredths, 100)
    if frac == 0:
        return str(whole)
    if frac % 10 == 0:
        return f"{whole}.{frac // 10}"
    return f"{whole}.{frac:02d}"


def is_likely(choice: str | None) -> bool:
    """A `likely-P-A` in the form the bots crate writes."""
    m = LIKELY.fullmatch(choice or "")
    power = parse_hundredths(m.group(2)) if m else None
    return power is not None and int(m.group(1)) >= MIN_POOL and format_hundredths(power) == m.group(2)


def is_exact(choice: str | None) -> bool:
    """An `exact-A-N-L` in the form the bots crate writes."""
    m = EXACT.fullmatch(choice or "")
    numbers = [(text, parse_hundredths(text)) for text in (m.group(1), m.group(3))] if m else []
    return bool(numbers) and all(x is not None and format_hundredths(x) == text for text, x in numbers)


def hundredths_of_choice(choice: str | None) -> int | None:
    """The temperature a choice rule plays in card play, in hundredths;
    None for a rule without one (draw, drop-under-10, the Python file)."""
    if choice in ("likely-everywhere", "search") or is_likely(choice) or is_exact(choice):
        return 0
    if choice == "likely-before-play":
        return 100
    m = TEMPERED.fullmatch(choice or "")
    if m:
        t = parse_hundredths(m.group(1))
        if t is None or format_hundredths(t) != m.group(1):
            raise SystemExit(f"choice rule {choice!r}: not a temperature of the bots crate")
        return t
    return None


def opponent_and_choice(data: dict, match_path: Path, model_dir: Path) -> tuple[str, str | None]:
    """The opponent's name and, for an arena summary, A's choice rule.

    The arena names a net `net:PATH` or `net:PATH:RULE`, with `:home-suits`
    after PATH when the net reads the called suit as pik, as in the app
    (spec 040); PATH must be the model folder's own `model.safetensors`.
    `PATH+BELIEF` names a belief network (spec 044): a file with the bytes of
    the folder's own `belief.safetensors`."""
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
    if last in CHOICE_RULES or TEMPERED.fullmatch(last) or is_likely(last) or is_exact(last):
        weights, choice = head, last
        hundredths_of_choice(choice)
    weights, _, belief = weights.removesuffix(":home-suits").partition("+")
    own = model_dir / "belief.safetensors"
    if belief and not (own.is_file() and (ROOT / belief).is_file() and (ROOT / belief).read_bytes() == own.read_bytes()):
        raise SystemExit(f"{match_path}: bot A's belief network {belief!r} is not {model_dir.name}/belief.safetensors")
    if own.is_file() and choice != "draw" and (is_likely(choice) or is_exact(choice)) and not belief:
        raise SystemExit(f"{match_path}: bot A plays without the belief network of {model_dir.name}")
    if not weights.endswith(".safetensors"):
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


def steps(items: list[tuple[int, str, Path]], model_dir: Path) -> dict:
    """The strength file of a level with steps (spec 032, criterion 28):
    `model` and `date` at the top, then one entry per step, strongest
    (lowest T) first. Each file's choice rule must give its step's T."""
    if not items:
        raise SystemExit("no step")
    entries = []
    for hundredths, name, path in items:
        s = strength(path, model_dir)
        found = hundredths_of_choice(s.get("choice"))
        if found != hundredths:
            raise SystemExit(
                f"{path}: its rule {s.get('choice')!r} does not play T = {format_hundredths(hundredths)}"
            )
        entry = {"temperature_hundredths": hundredths, "name": name}
        entry.update({k: v for k, v in s.items() if k not in ("model", "date")})
        entries.append((s["model"], s["date"], entry))
    ts = [e["temperature_hundredths"] for _, _, e in entries]
    names = [e["name"] for _, _, e in entries]
    if len(set(ts)) != len(ts):
        raise SystemExit(f"two steps with one temperature: {sorted(ts)}")
    if len(set(names)) != len(names):
        raise SystemExit(f"two steps with one name: {names}")
    model, date, _ = entries[0]
    return {
        "model": model,
        "date": date,
        "steps": [e for _, _, e in sorted(entries, key=lambda x: x[2]["temperature_hundredths"])],
    }


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--model", type=Path, required=True)
    p.add_argument(
        "--step",
        nargs=3,
        action="append",
        required=True,
        metavar=("T", "NAME", "FILE"),
        help="a step: its temperature, its name key and its match file",
    )
    p.add_argument("--check", action="store_true")
    args = p.parse_args(argv)
    items = []
    for t, name, file in args.step:
        hundredths = parse_hundredths(t)
        if hundredths is None:
            print(f"T {t!r} is not 0 to 10 with at most two decimals", file=sys.stderr)
            return 2
        path = Path(file)
        if not path.exists():
            print(f"{path} does not exist", file=sys.stderr)
            return 2
        items.append((hundredths, name, path))
    text = json.dumps(steps(items, args.model), indent=2) + "\n"
    out = args.model / "strength.json"
    if args.check:
        same = out.exists() and out.read_text(encoding="utf-8") == text
        print(f"{out}: {'agrees with' if same else 'differs from'} the match files")
        return 0 if same else 1
    out.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
