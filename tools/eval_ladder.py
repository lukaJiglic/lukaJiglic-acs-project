"""The strength ladder (E1) and the paired comparison per contract (E8) of
docs/specs/033-evaluation-suite.md, criteria 4 and 15.

One model against random, silent random, rule-v0, tarok-c1 and tarok-c2 in
the arena: 10,000 deals in eight seatings each, both nets under the choice
rule likely-before-play, one evaluation seed per opponent (below; none is a
training seed or the seed of an earlier match, a test checks both). Then,
from the deals files of the matches against rule-v0 and tarok-c2, the
paired comparison per contract.

Run from the repository root (cmd), with the release arena built in src\\bots:

    python tools\\eval_ladder.py --model models\\tarok-c2\\model.safetensors

--rules PRESET|SPEC plays every match under a preset (default, pagat,
majority, taroknet) or the text form S14=b,S25=b,... (spec 036, criterion
19); the default is the Default. Under other rules the file names carry
"-rules-<tag>", and the tables name the rules.

Matches whose summary exists are not played again (--again plays them).
--table-only reads the files and plays nothing. Files go to
src/bots/results/eval/<label>/; the deals files stay local (.gitignore).
The tables go to the screen and to ladder.json and paired.json there.
"""
from __future__ import annotations

import argparse
import json
import math
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BOTS = ROOT / "src" / "bots"
ARENA = BOTS / "target" / "release" / ("arena.exe" if sys.platform == "win32" else "arena")
OUT = BOTS / "results" / "eval"
CHOICE = "likely-before-play"
DEALS = 10_000


@dataclass(frozen=True)
class Opponent:
    name: str
    seed: int
    # A net's weight file, from the repository root; None for a fixed bot.
    model: str | None = None


# Spec 033, criterion 4: the evaluation seeds, 33101 to 33105.
OPPONENTS = [
    Opponent("random", 33101),
    Opponent("silent-random", 33102),
    Opponent("rule-v0", 33103),
    Opponent("tarok-c1", 33104, "models/tarok-c1/model.safetensors"),
    Opponent("tarok-c2", 33105, "models/tarok-c2/model.safetensors"),
]

# Criterion 15: the paired comparison per contract against these two.
PAIRED = ["rule-v0", "tarok-c2"]


def opponents_for(model: Path) -> list[Opponent]:
    """The opponents, less the model itself (a match against itself shows
    nothing)."""
    me = model.resolve()
    return [o for o in OPPONENTS if o.model is None or (ROOT / o.model).resolve() != me]


# The Default letter of each toggle, in the engine's order (`Rules::TOGGLES`).
DEFAULT_LETTERS = {"S6": "b", "S14": "a", "S15": "a", "S18": "a", "S22": "a", "S25": "a",
                   "S26": "a", "S28": "b", "S29": "a", "S31": "a", "S32": "a", "S33": "a",
                   "S40": "a", "S41": "b"}
PRESETS = ("default", "pagat", "majority", "taroknet")


def rules_tag(rules: str) -> str:
    """The file-name part of a rule set: empty for the Default, else
    "-rules-<preset>" or, for the text form, "-rules-S14b-S25b": the values
    other than the Default's, in the engine's toggle order, so one rule set
    has one name. A bad spec raises ValueError; the arena checks the letters."""
    rules = rules.strip()
    if rules in ("", "default"):
        return ""
    if rules in PRESETS:
        return f"-rules-{rules}"
    values = {}
    for item in rules.split(","):
        toggle, _, letter = item.strip().partition("=")
        toggle, letter = toggle.strip(), letter.strip()
        if toggle not in DEFAULT_LETTERS or len(letter) != 1 or not letter.isalpha():
            raise ValueError(f"--rules: cannot read {item.strip()!r} (a preset or ID=letter)")
        if toggle in values:
            raise ValueError(f"--rules: {toggle} is given twice")
        values[toggle] = letter
    items = [t + values[t] for t in DEFAULT_LETTERS
             if t in values and values[t] != DEFAULT_LETTERS[t]]
    return "-rules-" + "-".join(items) if items else ""


def arena_args(model: Path, opp: Opponent, out: Path, deals: int = DEALS,
               rules: str = "default") -> list[str]:
    args = [str(ARENA), "--a", "net", "--a-choice", CHOICE, "--model", str(model)]
    if opp.model is None:
        args += ["--b", opp.name]
    else:
        args += ["--b", "net", "--b-choice", CHOICE, "--b-model", str(ROOT / opp.model)]
    args += ["--deals", str(deals), "--seed", str(opp.seed), "--out", str(out), "--overwrite"]
    if rules_tag(rules):
        args += ["--rules", rules]
    return args


def rules_name(summary: dict) -> str:
    """The rules of a summary: the preset's name, or "custom: <text>". A
    summary from before spec 036 has none: the Default."""
    rules = summary.get("rules")
    if rules is None:
        return "default"
    if rules["preset"] == "custom":
        return f"custom: {rules['text']}"
    return rules["preset"]


def ladder_row(opponent: str, summary: dict) -> dict:
    h = summary["statistics"]["h"]
    return {
        "opponent": opponent,
        "h": h["mean"],
        "h_low": h["low"],
        "h_high": h["high"],
        # The arena's unit: h is in rewards, 50 points each (spec 011).
        "points_per_deal": h["mean"] * 50,
        "points_low": h["low"] * 50,
        "points_high": h["high"] * 50,
        "seed": summary["seed"],
        "deals": summary["deals"],
        "engine_version": summary["engine_version"],
        "rules": rules_name(summary),
        "seconds": summary.get("seconds"),
    }


def ladder_table(rows: list[dict]) -> str:
    lines = [
        "| Opponent | h | interval of h | points per deal | interval | seed | deals |",
        "|---|---|---|---|---|---|---|",
    ]
    for r in rows:
        lines.append(
            f"| {r['opponent']} | {r['h']:+.4f} | {r['h_low']:+.4f} to {r['h_high']:+.4f} "
            f"| {r['points_per_deal']:+.2f} | {r['points_low']:+.2f} to {r['points_high']:+.2f} "
            f"| {r['seed']} | {r['deals']:,} |"
        )
    return "\n".join(lines)


@dataclass(frozen=True)
class Pair:
    deal: int
    seat: int
    # The contract the seat declared, or None; "klop" for every seat in klop.
    a_contract: str | None
    b_contract: str | None
    # A's entry minus B's entry for this seat, in points. An opponent's
    # entry is 0 in a normal contract, so this shows the declarer's side.
    diff: int
    # A's reward minus B's reward for this seat, times 50: the seat's score
    # against the mean of the other three, E1's unit (spec 011).
    rel: float = 0.0


def declared(row: dict, seat: int) -> str | None:
    if row["contract"] == "klop":
        return "klop"
    return row["contract"] if row["declarer"] == seat else None


def pairs(data: dict) -> list[Pair]:
    """Seatings 0 to 3 put A alone in seat k, 4 to 7 put B alone in seat k
    (spec 011): the same cards in that seat."""
    out = []
    for d in data["deals"]:
        s = d["seatings"]
        for k in range(4):
            a, b = s[k], s[4 + k]
            out.append(Pair(d["d"], k, declared(a, k), declared(b, k),
                            a["entries"][k] - b["entries"][k],
                            (a["rewards"][k] - b["rewards"][k]) * 50))
    return out


def interval(values: list[float]) -> tuple[float, float | None, float | None]:
    n = len(values)
    m = sum(values) / n
    if n < 2:
        return m, None, None
    sd = math.sqrt(sum((v - m) ** 2 for v in values) / (n - 1))
    se = sd / math.sqrt(n)
    return m, m - 1.96 * se, m + 1.96 * se


# The engine's contract names (contract.rs).
ORDER = ["klop", "tri", "dve", "ena", "solo tri", "solo dve", "solo ena", "berac",
         "solo brez", "odprti berac", "barvni valat", "valat", "none"]


def by_contract(ps: list[Pair]) -> dict:
    out = {}
    for side, key in [("as_a", "a_contract"), ("as_b", "b_contract")]:
        groups: dict[str, list[Pair]] = {}
        for p in ps:
            groups.setdefault(getattr(p, key) or "none", []).append(p)
        rows = []
        for c in sorted(groups, key=lambda c: (ORDER.index(c) if c in ORDER else 99, c)):
            m, lo, hi = interval([p.diff for p in groups[c]])
            rm, rlo, rhi = interval([p.rel for p in groups[c]])
            rows.append({"contract": c, "count": len(groups[c]), "mean": m, "low": lo, "high": hi,
                         "rel_mean": rm, "rel_low": rlo, "rel_high": rhi})
        out[side] = rows
    return out


def paired_from_file(path: Path) -> dict:
    data = json.loads(path.read_text(encoding="utf-8"))
    ps = pairs(data)
    return {"seed": data["seed"], "deals": len(data["deals"]), "pairs": len(ps),
            **by_contract(ps)}


def paired_table(opponent: str, out: dict) -> str:
    def num(x):
        return "n/a" if x is None else f"{x:+.2f}"

    lines = []
    for side, words in [("as_a", "declared as A (the model)"), ("as_b", f"declared as B ({opponent})")]:
        lines += [f"Grouped by the contract the seat {words}. Entry: A's paper entry minus "
                  "B's for that seat. Relative: the same for the seat's reward times 50 "
                  "(its score against the mean of the other three, E1's unit).",
                  "", "| Contract | count | entry | interval | relative | interval |",
                  "|---|---|---|---|---|---|"]
        for r in out[side]:
            lines.append(f"| {r['contract']} | {r['count']:,} | {num(r['mean'])} "
                         f"| {num(r['low'])} to {num(r['high'])} | {num(r['rel_mean'])} "
                         f"| {num(r['rel_low'])} to {num(r['rel_high'])} |")
        lines.append("")
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--model", required=True, type=Path, help="the weight file under test")
    ap.add_argument("--label", help="the folder name; default: the model's folder name")
    ap.add_argument("--deals", type=int, default=DEALS)
    ap.add_argument("--again", action="store_true", help="play matches whose files exist")
    ap.add_argument("--table-only", action="store_true", help="play nothing")
    ap.add_argument("--rules", default="default",
                    help="a preset (default, pagat, majority, taroknet) or S14=b,S25=b,...")
    args = ap.parse_args(argv)
    try:
        rules_tag(args.rules)
    except ValueError as e:
        ap.error(str(e))
    model = args.model.resolve()
    label = args.label or model.parent.name
    folder = OUT / label
    folder.mkdir(parents=True, exist_ok=True)
    rows, paired = [], {}
    tag = rules_tag(args.rules)
    for opp in opponents_for(model):
        stem = folder / f"{label}-vs-{opp.name}-{opp.seed}{tag}"
        summary = stem.with_name(stem.name + ".json")
        # A summary of another size (a smoke run) is played again.
        stale = summary.exists() and json.loads(
            summary.read_text(encoding="utf-8"))["deals"] != args.deals
        if stale and args.table_only:
            print(f"note: {summary.name} holds another number of deals than --deals")
        if not args.table_only and (args.again or stale or not summary.exists()):
            if not ARENA.exists():
                print(f"no arena at {ARENA}; build it: cargo build --release in src\\bots")
                return 2
            line = arena_args(model, opp, stem, args.deals, args.rules)
            print("running:", " ".join(line), flush=True)
            subprocess.run(line, check=True, cwd=BOTS)
        if not summary.exists():
            print(f"missing: {summary}")
            continue
        rows.append(ladder_row(opp.name, json.loads(summary.read_text(encoding="utf-8"))))
        deals_file = stem.with_name(stem.name + "-deals.json")
        if opp.name in PAIRED and deals_file.exists():
            paired[opp.name] = paired_from_file(deals_file)
    named = sorted({r["rules"] for r in rows}) or [args.rules]
    print(f"\nE1. {label} against each opponent, choice rule {CHOICE}, rules {', '.join(named)}\n")
    print(ladder_table(rows))
    (folder / f"ladder{tag}.json").write_text(
        json.dumps({"model": str(args.model), "label": label, "choice": CHOICE,
                    "rules": args.rules, "rows": rows}, indent=2), encoding="utf-8")
    for name, out in paired.items():
        print(f"\nE8. {label} against {name}, paired per contract (seed {out['seed']}, "
              f"{out['deals']:,} deals)\n")
        print(paired_table(name, out))
    (folder / f"paired{tag}.json").write_text(json.dumps(paired, indent=2), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
