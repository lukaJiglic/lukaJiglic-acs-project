"""Goal G18: what people win or lose against the agent (spec 030, criterion 9).

The input is one file per person, written by the app: Nastavitve, "Izvozi
zapise iger". The output holds counts and points, and no name: the people are
A, B, ... in the order of the files. The files themselves stay out of the
repository.

The points of a deal are the person's own entry less the mean entry of the
three agents, the formula of the arena. The arena starts every deal without
radelci; here they are carried from deal to deal, and the -70 for a radelc
left at the end of a session is not counted.

Only finished deals against the agent (level "net") count. Left out are shared
deals and deals with cards that were on the table before, also at another level
or in a deal that was given up. Means are given for each agent, step, rules and
help apart, because such deals do not compare.

Run from the repository root:

    python tools\\human_games.py A.json B.json --out docs\\eval\\people.json
"""
from __future__ import annotations

import argparse
import json
import statistics
import sys
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

FORMAT = "tarok-trener-zapisi-iger"  # src/app/src/lib/records.ts
# The rules "Default" as a session stores them; sessions before spec 036 have none.
DEFAULT_RULES = "S6=b,S14=a,S15=a,S18=a,S22=a,S25=a,S26=a,S28=b,S29=a,S31=a,S32=a,S33=a,S40=a,S41=b"
DEALS_NEEDED = 30
PEOPLE_NEEDED = 2


class NotAnExport(ValueError):
    pass


@dataclass(frozen=True)
class Deal:
    points: int
    margin: float
    helped: bool
    model: str
    temperature: int
    default_rules: bool


def sessions_of(export: object) -> list[dict]:
    if not isinstance(export, dict) or export.get("format") != FORMAT or not isinstance(export.get("sessions"), list):
        raise NotAnExport("not a file of \"Izvozi zapise iger\"")
    return export["sessions"]


def deals(export: object) -> tuple[list[Deal], Counter]:
    """The counted deals of one person, and how many were left out and why."""
    found: list[Deal] = []
    left_out: Counter = Counter()
    seen: set[str] = set()
    for session in sorted(sessions_of(export), key=lambda s: s["savedAt"]):
        snapshot = json.loads(session["snapshot"])
        rows = snapshot.get("rows", [])
        single = session.get("single")
        cards = f"{single['kind']} {single['key']}" if single else f"seed {snapshot.get('seed')}"
        shown = set()
        for row in rows:
            this = f"{cards} deal {row['deal']}"
            shown.add(this)
            if session["level"] != "net":
                left_out["another level"] += 1
            elif single and single["kind"] == "shared":
                left_out["a shared deal"] += 1
            elif this in seen:
                left_out["cards seen before"] += 1
            else:
                own, *agents = row["entries"]
                found.append(Deal(
                    points=own,
                    margin=own - sum(agents) / 3,
                    helped="coach" in snapshot or bool(row.get("hints")),
                    model=snapshot["model"]["name"],
                    # The first sessions against a network played at T = 1 and do not say so.
                    temperature=snapshot.get("temperature", 100),
                    default_rules=snapshot.get("rules", DEFAULT_RULES) == DEFAULT_RULES,
                ))
        current = snapshot.get("current", {})
        if current.get("actions"):
            shown.add(f"{cards} deal {current['deal']}")
        seen |= shown
    return found, left_out


def summary(values: list[float]) -> dict:
    n = len(values)
    return {
        "deals": n,
        "mean": round(statistics.fmean(values), 2) if n else None,
        "standard_error": round(statistics.stdev(values) / n**0.5, 4) if n > 1 else None,
    }


def groups(of: list[Deal]) -> list[dict]:
    """The deals that compare with each other, the largest group first."""
    by: dict[tuple, list[float]] = {}
    for d in of:
        by.setdefault((d.model, d.temperature, "default" if d.default_rules else "other", d.helped), []).append(d.margin)
    return [
        {"model": model, "temperature_hundredths": t, "rules": rules, "help": helped, **summary(margins)}
        for (model, t, rules, helped), margins in sorted(by.items(), key=lambda g: (-len(g[1]), g[0]))
    ]


def report(exports: list[object]) -> dict:
    owner: dict[str, int] = {}
    for person, export in enumerate(exports):
        for session in sessions_of(export):
            if owner.setdefault(session["id"], person) != person:
                raise NotAnExport("two files hold the same session: one file per person, without imported sessions")
    read = [deals(export) for export in exports]
    everything = [d for found, _ in read for d in found]
    playing = sum(1 for found, _ in read if found)
    return {
        "goal": "G18",
        "unit": "own entry - mean of the other three, points per deal",
        "goal_met": len(everything) >= DEALS_NEEDED and playing >= PEOPLE_NEEDED,
        "deals": len(everything),
        "groups": groups(everything),
        "people": [
            {"person": chr(ord("A") + k), "deals": len(found), "groups": groups(found), "left_out": dict(sorted(out.items()))}
            for k, (found, out) in enumerate(read)
        ],
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Points of people against the agent (G18).")
    parser.add_argument("files", nargs="+", type=Path, help="one export per person")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    exports = []
    for path in args.files:
        try:
            export = json.loads(path.read_text(encoding="utf-8"))
            sessions_of(export)
            exports.append(export)
        except (OSError, ValueError) as error:
            print(f"{path}: {error}", file=sys.stderr)
            return 1
    try:
        result = report(exports)
    except NotAnExport as error:
        print(error, file=sys.stderr)
        return 1
    args.out.write_text(json.dumps(result, indent=1, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    for person in [{"person": "all", **result}, *result["people"]]:
        print(f"{person['person']}: {person['deals']} deals")
        for g in person["groups"]:
            error = "" if g["standard_error"] is None else f" (standard error {g['standard_error']:.2f})"
            what = f"{g['model']}, T = {g['temperature_hundredths'] / 100:g}, {g['rules']} rules, {'with' if g['help'] else 'without'} help"
            print(f"  {what}: {g['deals']} deals, {g['mean']:+.2f} points per deal{error}")
    print(f"G18 {'met' if result['goal_met'] else 'not met'}: at least {DEALS_NEEDED} deals of {PEOPLE_NEEDED} people")
    return 0


if __name__ == "__main__":
    sys.exit(main())
