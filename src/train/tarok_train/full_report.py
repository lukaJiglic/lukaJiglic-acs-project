"""The run log of a long run, as Markdown (spec 012, criteria 17 and 20).

Run (cmd, from the repo root, venv active):

    python -m tarok_train.full_report src\\train\\runs\\<run folder>
    python -m tarok_train.full_report src\\train\\runs\\<run folder> --every 250

Reads the TensorBoard files of the folder. A resumed run has one file per part (each
`--resume` adds one). The parts are read one by one, in the order they were written. A
part that starts at update u replaces every value of the parts before it from u on, for
every tag: a run resumed from a checkpoint older than its last update logged those
updates again, and only the later run counts.
Prints the steps, the hours, the SHA-256 of the last checkpoint and one table: a row per
monitor, a column for update 1, every `--every`th update and the last update. Writes nothing.
"""

from __future__ import annotations

import argparse
import hashlib
import sys
from pathlib import Path

from . import contract as C

PHASES = C.PHASES[:-1]  # every phase but "over"


def _accumulator(path: Path):
    from tensorboard.backend.event_processing.event_accumulator import EventAccumulator

    accumulator = EventAccumulator(str(path), size_guidance={"scalars": 0})
    accumulator.Reload()
    return accumulator


def _part(path: Path) -> tuple:
    """(first wall time, first update, tag -> {update: value}) of one log part.

    The first update is the first step of "loss/total", logged once per update. (A trainer also
    logs its parameter counts at step 0 in every part; they do not mark where a part starts.)"""
    accumulator = _accumulator(path)
    values, first_time = {}, float("inf")
    for tag in accumulator.Tags()["scalars"]:
        events = accumulator.Scalars(tag)
        values[tag] = {event.step: event.value for event in events}
        for event in events:
            first_time = min(first_time, event.wall_time)
    updates = values.get("loss/total", {})
    return first_time, (min(updates) if updates else None), values


def scalars(folder: Path) -> dict:
    """tag -> {update: value} over every log part of the folder. A later part replaces the
    values of the parts before it from its first update on, for every tag."""
    parts = sorted((_part(path) for path in log_parts(folder)), key=lambda part: part[0])
    out = {}
    for _, first_step, values in parts:
        if first_step is None:
            continue
        for tag in out:
            out[tag] = {step: value for step, value in out[tag].items() if step < first_step}
        for tag, series in values.items():
            out.setdefault(tag, {}).update(series)
    return {tag: series for tag, series in out.items() if series}


def log_parts(folder: Path) -> list:
    return sorted(Path(folder).glob("events.out.tfevents.*"))


def hours(folder: Path) -> float:
    """The wall time of the logged updates, summed over the log parts: from the first update a part
    logged to its last. The time before a part's first update is not in it (a few seconds)."""
    total = 0.0
    for part in log_parts(folder):
        accumulator = _accumulator(part)
        if "loss/total" not in accumulator.Tags()["scalars"]:
            continue
        times = [event.wall_time for event in accumulator.Scalars("loss/total")]
        total += max(times) - min(times)
    return total / 3600.0


def last_checkpoint(folder: Path):
    checkpoints = sorted(folder.glob("checkpoint-*.pt"))
    return checkpoints[-1] if checkpoints else None


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def monitor_tags(data: dict) -> list:
    """The monitors of criterion 20 that the run logged, in the order of the table."""
    wanted = [
        *(f"entropy/{name}" for name in PHASES),
        *(f"entropy_weight/{name}" for name in PHASES),
        *sorted(tag for tag in data if tag.startswith("deals/contract_")),
        "bids/pass_share",
        "deals/declarer_wins",
        *sorted(tag for tag in data if tag.startswith("deals/declarer_wins_")),
        *sorted(tag for tag in data if tag.startswith("round/")),
        "deals/radelci_given",
        "deals/radelci_held",
        "aux/partner_accuracy",
        "aux/partner_guess",
        "critic/explained_variance",
        "env/illegal_actions",
        "rollout/played",
        "gpu/peak_memory_mib",
        "gpu/peak_memory_reserved_mib",
        "loss/total",
    ]
    seen = []
    for tag in wanted:
        if tag in data and tag not in seen:
            seen.append(tag)
    return seen


def columns(last: int, every: int) -> list:
    picked = [1, *range(every, last + 1, every)]
    if last not in picked:
        picked.append(last)
    return sorted(set(update for update in picked if update <= last))


def monitor_table(folder: Path, every: int = 500) -> list:
    """One dict per chosen update: {"update": n, tag: value, ...} for the monitors logged at n."""
    data = scalars(Path(folder))
    tags = monitor_tags(data)
    last = max((max(values) for values in data.values() if values), default=0)
    rows = []
    for update in columns(last, every):
        row = {"update": update}
        for tag in tags:
            if update in data[tag]:
                row[tag] = data[tag][update]
        rows.append(row)
    return rows


def _number(value) -> str:
    if value is None:
        return "-"
    if abs(value) >= 1000:
        return f"{value:,.0f}"
    return f"{value:.4g}"


def report(folder: Path, every: int = 500) -> str:
    folder = Path(folder)
    data = scalars(folder)
    rows = monitor_table(folder, every)
    tags = monitor_tags(data)
    steps = sum(data.get("rollout/played", {}).values())
    spent = hours(folder)
    last = last_checkpoint(folder)
    lines = [f"**Run `{folder.name}`**", ""]
    lines.append(f"- log parts: {len(log_parts(folder))}; updates logged: {len(data.get('loss/total', {}))}")
    lines.append(f"- steps (decisions played): {steps:,.0f}")
    lines.append(f"- hours of logged updates: {spent:.2f} (each part from its first logged update; its start-up and first update are not in it)")
    if spent > 0:
        lines.append(f"- decisions played per second: {steps / (spent * 3600):,.0f}")
    if last is not None:
        lines.append(f"- last checkpoint `{last.name}`, SHA-256 `{sha256(last)}`")
    lines.append("")
    lines.append("| monitor | " + " | ".join(str(row["update"]) for row in rows) + " |")
    lines.append("|---|" + "---|" * len(rows))
    for tag in tags:
        lines.append(f"| {tag} | " + " | ".join(_number(row.get(tag)) for row in rows) + " |")
    return "\n".join(lines) + "\n"


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="The run log of a long run as Markdown (spec 012).")
    parser.add_argument("folder", help="a run folder of tarok_train.train")
    parser.add_argument("--every", type=int, default=500, help="a column every this many updates (and update 1 and the last)")
    args = parser.parse_args(argv)
    folder = Path(args.folder)
    if not log_parts(folder):
        print(f"{folder} holds no TensorBoard files")
        return 2
    sys.stdout.write(report(folder, args.every))
    return 0


if __name__ == "__main__":
    sys.exit(main())
