"""The numbers of spec 016 (aligned updates), criteria 15 to 19, as Markdown.

Run (cmd, from the repo root, venv active), after the four runs and the evaluations of criterion 19:

    python -m tarok_train.aligned_report <rolling MLP> <aligned MLP> <rolling transformer> <aligned transformer>

Each argument is a run folder. The network and the collection are read from its `run-info.json`,
so the order only sets the order of the columns. `--json PATH` also writes the numbers to PATH.
Prints; writes nothing else.

What is read:
- the TensorBoard scalars of each folder (criteria 16 to 18), `run-info.json` and `summary.json`;
- the evaluation files of criterion 19: `evaluation-000200-vs-<other folder>-000200.json` next to
  each update-200 checkpoint, written by `tarok_train.evaluate --opponent` with 2,000 deals, seed 5151.

Environment steps per update: the aligned collection logs them (`rollout/env_steps`). The rolling
collection does not; every table acts at every step there, so they are the decisions played divided
by the number of tables.
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path

import numpy as np

from . import trial_compare
from .train import CLOCKS, MEMORY_TAGS, with_later_keys

SPEED_SPAN = (101, 200)  # criterion 18: the median of the seconds per update over these updates
SPEED_GATE = 0.10  # criterion 18 (D146, B a): the transformer's median is at least 10% lower with "aligned"
UPDATES = 200
MEMORY_AT = (1, 100, 200)


def read(folder: Path) -> dict:
    """The numbers of one run folder of spec 016."""
    from .smoke_report import scalars

    folder = Path(folder)
    series = {tag: dict(points) for tag, points in scalars(folder).items()}
    info = json.loads((folder / "run-info.json").read_text(encoding="utf-8"))
    summary_path = folder / "summary.json"
    summary = json.loads(summary_path.read_text(encoding="utf-8")) if summary_path.exists() else {}
    cfg = with_later_keys(info["config"])  # a run from before spec 016 collected "rolling"
    tables = cfg["env"]["tables"]
    updates = max(series["loss/total"])
    span = range(1, updates + 1)

    def values(tag):
        return np.array([series[tag][update] for update in span if update in series[tag]], dtype=np.float64)

    played = values("rollout/played")
    if "rollout/env_steps" in series:
        steps, steps_how = values("rollout/env_steps"), "logged"
    else:
        steps, steps_how = played / tables, "decisions played / tables"
    largest = max(series["reward/abs_max"].values())
    deal_sum = max(series["reward/deal_sum_abs_max"].values())
    not_finite = sorted(tag for tag, points in series.items() if not all(math.isfinite(v) for v in points.values()))
    seconds = [series["time/seconds"][update] for update in range(SPEED_SPAN[0], SPEED_SPAN[1] + 1) if update in series["time/seconds"]]
    contracts = sorted(tag for tag in series if tag.startswith("deals/contract_"))
    return {
        "folder": folder.name,
        "path": str(folder),
        "network": cfg["run"]["network"],
        "collection": cfg["ppo"]["collection"],
        "tables": tables,
        "updates": updates,
        "commit": info.get("commit"),
        "uncommitted": bool(info.get("git_status_short")),
        "engine_sources": info.get("engine_sources"),
        "finished": summary.get("finished"),
        "failed": summary.get("failed"),
        "seconds_total": summary.get("seconds"),
        # Criterion 16: the loop checks of spec 008. D147: a deal's rewards add up to zero within
        # 1e-6 times the largest reward (1e-6 up to 1).
        "illegal_actions": max(series["env/illegal_actions"].values()),
        "deal_sum_abs_max": deal_sum,
        "largest_reward": largest,
        "deal_sum_within_tolerance": bool(deal_sum <= 1e-6 * max(1.0, largest)),
        "not_finite": not_finite,
        "decision_age_max": max(series["rollout/decision_age_max"].values()),
        # Criterion 17, per update over the whole run.
        "played_mean": float(played.mean()),
        "trained_mean": float(values("rollout/decisions").mean()),
        "trained_share_mean": float(values("rollout/trained_share").mean()),
        "trained_share_own_seats_mean": float(values("rollout/trained_share_own_seats").mean()),
        "trained_share_own_seats_min": float(values("rollout/trained_share_own_seats").min()),
        "seat_deals_min": float(values("rollout/seat_deals").min()),
        "seat_deals_max": float(values("rollout/seat_deals").max()),
        "env_steps_mean": float(steps.mean()),
        "env_steps_how": steps_how,
        "rounds_mean": float(values("rollout/rounds").mean()) if "rollout/rounds" in series else None,
        "dropped_rows_max": float(values("rollout/dropped_rows").max()) if "rollout/dropped_rows" in series else None,
        "decisions_per_seat_deal_mean": float(values("rollout/decisions_per_seat_deal_mean").mean()),
        "decisions_per_seat_deal_max": float(values("rollout/decisions_per_seat_deal_max").max()),
        "frozen_share_mean": float(values("opponents/frozen_share").mean()),
        "contracts_update_1": {tag.removeprefix("deals/contract_"): series[tag][1] for tag in contracts if 1 in series[tag]},
        "time_shares_mean": {name: float(values(f"time/{name}_share").mean()) for name in CLOCKS},
        "memory": {
            tag: {
                **{str(update): series[tag].get(update) for update in MEMORY_AT},
                "max": max(series[tag].values()),
            }
            for tag in (*MEMORY_TAGS, "gpu/peak_memory_mib", "gpu/peak_memory_reserved_mib")
            if tag in series
        },
        # Criterion 18.
        "seconds_median_101_200": float(np.median(seconds)) if seconds else None,
        "seconds_mean": float(values("time/seconds").mean()),
    }


def strength(aligned: dict, rolling: dict) -> dict | None:
    """Criterion 19 from the two evaluation files of a network, or None when they are missing."""
    a, r = Path(aligned["path"]), Path(rolling["path"])
    one_path = trial_compare.result_file(a, r, UPDATES, UPDATES)  # one aligned seat among three rolling seats
    other_path = trial_compare.result_file(r, a, UPDATES, UPDATES)  # one rolling seat among three aligned seats
    if not (one_path.exists() and other_path.exists()):
        return None
    one, other = trial_compare.load(one_path), trial_compare.load(other_path)
    for result, opponent in ((one, r), (other, a)):
        if result["opponent"]["folder"] != opponent.name:
            raise ValueError(f"{result} names the opponent's run folder {result['opponent']['folder']}, not {opponent.name}")
    paired = trial_compare.paired(one, other)
    holds = bool(one["high"] >= 0 and other["low"] <= 0)  # neither interval shows "aligned" behind
    return {
        "one": {key: one[key] for key in ("mean", "low", "high", "deals", "seed")},
        "other": {key: other[key] for key in ("mean", "low", "high", "deals", "seed")},
        "one_file": one_path.name,
        "other_file": other_path.name,
        "holds": holds,
        "side": trial_compare.side(one, other),
        **paired,
    }


def numbers(folders) -> dict:
    runs = [read(folder) for folder in folders]
    by = {(run["network"], run["collection"]): run for run in runs}
    networks = []
    for network in ("mlp", "transformer"):
        rolling, aligned = by.get((network, "rolling")), by.get((network, "aligned"))
        if rolling is None or aligned is None:
            continue
        speed = None
        if rolling["seconds_median_101_200"] and aligned["seconds_median_101_200"]:
            lower = 1.0 - aligned["seconds_median_101_200"] / rolling["seconds_median_101_200"]
            speed = {"lower_by": lower, "gate": SPEED_GATE if network == "transformer" else None}
            if network == "transformer":
                speed["holds"] = bool(lower >= SPEED_GATE)
        networks.append({"network": network, "speed": speed, "strength": strength(aligned, rolling)})
    return {"runs": runs, "networks": networks}


def _cell(value, form="{:.3f}"):
    return "-" if value is None else form.format(value)


def report(data: dict) -> str:
    runs = data["runs"]
    lines = []
    say = lines.append
    head = " | ".join(f"{run['network']} {run['collection']}" for run in runs)
    rule = "|".join(["---"] * (len(runs) + 1))

    def row(label, key, form="{:.3f}"):
        say(f"| {label} | " + " | ".join(_cell(run[key], form) for run in runs) + " |")

    say("### Criteria 15 to 17: the four runs")
    say("")
    say(f"| | {head} |")
    say(f"|{rule}|")
    say("| folder | " + " | ".join(run["folder"] for run in runs) + " |")
    row("updates", "updates", "{:.0f}")
    say("| finished | " + " | ".join(str(run["finished"]) for run in runs) + " |")
    row("seconds, whole run", "seconds_total", "{:,.0f}")
    row("illegal actions", "illegal_actions", "{:.0f}")
    row("largest deal sum", "deal_sum_abs_max", "{:.2e}")
    say("| deal sum within D147 | " + " | ".join(str(run["deal_sum_within_tolerance"]) for run in runs) + " |")
    say("| tags not finite | " + " | ".join(", ".join(run["not_finite"]) or "none" for run in runs) + " |")
    row("oldest decision (age)", "decision_age_max", "{:.0f}")
    row("decisions played per update", "played_mean", "{:,.0f}")
    row("decisions trained per update", "trained_mean", "{:,.0f}")
    row("trained share, all seats", "trained_share_mean", "{:.1%}")
    row("trained share, trained seats", "trained_share_own_seats_mean", "{:.1%}")
    row("trained seat-deals, least", "seat_deals_min", "{:,.0f}")
    row("trained seat-deals, most", "seat_deals_max", "{:,.0f}")
    row("environment steps per update", "env_steps_mean", "{:,.1f}")
    say("| how the steps are counted | " + " | ".join(run["env_steps_how"] for run in runs) + " |")
    row("rounds per update", "rounds_mean", "{:.2f}")
    row("rows dropped at an update, most", "dropped_rows_max", "{:.0f}")
    row("decisions of a trained seat-deal, mean", "decisions_per_seat_deal_mean", "{:.2f}")
    row("decisions of a trained seat-deal, longest", "decisions_per_seat_deal_max", "{:.0f}")
    row("share of decisions by past seats", "frozen_share_mean", "{:.1%}")
    for name in CLOCKS:
        say(f"| time share {name} | " + " | ".join(_cell(run["time_shares_mean"][name], "{:.1%}") for run in runs) + " |")
    row("seconds per update, mean", "seconds_mean", "{:.2f}")
    row("seconds per update, median 101 to 200", "seconds_median_101_200", "{:.2f}")
    say("")
    contracts = sorted({name for run in runs for name in run["contracts_update_1"]})
    say("Contract shares of the trained deals in update 1 (the weights are the same in both modes there):")
    say("")
    say(f"| contract | {head} |")
    say(f"|{rule}|")
    for name in contracts:
        say(f"| {name} | " + " | ".join(_cell(run["contracts_update_1"].get(name), "{:.1%}") for run in runs) + " |")
    say("")
    say("Memory tags of spec 015, MiB, at updates 1, 100, 200 and the largest:")
    say("")
    say(f"| tag | {head} |")
    say(f"|{rule}|")
    tags = sorted({tag for run in runs for tag in run["memory"]})
    for tag in tags:
        cells = []
        for run in runs:
            m = run["memory"].get(tag)
            cells.append("-" if m is None else " / ".join(_cell(m[key], "{:,.0f}") for key in (*map(str, MEMORY_AT), "max")))
        say(f"| {tag} | " + " | ".join(cells) + " |")
    say("")
    say("### Criteria 18 and 19, by network")
    say("")
    for net in data["networks"]:
        speed, strength_ = net["speed"], net["strength"]
        if speed is not None:
            gate = f"; the gate is {speed['gate']:.0%}: {'holds' if speed['holds'] else 'fails'}" if speed["gate"] else " (reported, no gate)"
            say(f"- {net['network']}, criterion 18: the median seconds per update over updates 101 to 200 are {speed['lower_by']:.1%} lower with aligned{gate}.")
        if strength_ is None:
            say(f"- {net['network']}, criterion 19: the evaluation files are missing.")
            continue
        say(
            f"- {net['network']}, criterion 19, old rule: one aligned seat among three rolling seats "
            f"{trial_compare.cell(strength_['one'])}; one rolling seat among three aligned seats "
            f"{trial_compare.cell(strength_['other'])}; {strength_['one']['deals']} deals, seed {strength_['one']['seed']}. "
            f"{'Holds' if strength_['holds'] else 'Fails'}: aligned is {'not ' if strength_['holds'] else ''}shown behind."
        )
        say(
            f"- {net['network']}, D153, half the difference paired over the deals: {trial_compare.cell(strength_['half_difference'])}; "
            f"half the sum {trial_compare.cell(strength_['half_sum'])}; correlation {strength_['correlation']:+.3f}."
        )
    return "\n".join(lines)


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="The numbers of spec 016 (aligned updates), criteria 15 to 19.")
    parser.add_argument("folders", nargs="+", help="run folders: rolling and aligned, for each network")
    parser.add_argument("--json", default=None, help="also write the numbers to this file")
    args = parser.parse_args(argv)
    data = numbers([Path(folder) for folder in args.folders])
    print(report(data))
    if args.json:
        Path(args.json).write_text(json.dumps(data, indent=1), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
