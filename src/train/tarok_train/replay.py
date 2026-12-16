"""The replay test of spec 039, criterion 23: does the loss hold a rare bid?

The test takes optimiser steps, on copies of a checkpoint that live in memory only. No weight is
written, and the checkpoint file is read once.

1. `SINGLES` single updates with each loss. Each one starts at the checkpoint (weights, the state
   of Adam, the entropy weights, the pool of past networks) and collects its own deals, from its
   own seed. Both losses get the same seeds.
2. `ROW` updates in a row from the same checkpoint with the new loss. The stop rule of criterion
   24 (`rules_check.bid_fall`) reads their log. The log's mean is over other hands at every update, so
   it moves by sampling alone; the fixed hands of below are read at every update too and reported.

What is judged is the mean log-probability of the bid on a fixed set of hands, before and after an
update. The hands are the picked hands (margin of the new loss) of `PROBE` collections that no
update trains on. The same is reported on the hands each update was trained on.

The floor is off in both parts: it would hide a fall. The old loss runs with the margin of the run
that lost the bid (0), the new one with that of the planned run.

An interrupted test goes on from its own file: the single updates it holds are kept. An
interrupted row is not started again, as that would take more updates than the user's yes covers
(D311). A file with a verdict, or one that stopped after the old loss, is never repeated.

Run it (cmd, from src\\train, venv active). It needs the user's yes (D208):
  python -m tarok_train.replay --checkpoint runs\\RUN\\checkpoint-000200.pt --out bench_results\\039-replay.json
"""

from __future__ import annotations

import argparse
import copy
import json
import os
import time
from pathlib import Path

import numpy as np
import torch

from . import ppo, train
from .rules_check import BID_FALL, bid_fall

SINGLES, ROW, PROBE = 40, 100, 6
OLD_FALLS = 3  # the old loss must show this many falls, else the cause is not confirmed
OLD = {"loss": "clipped", "margin": 0.0, "floor_weight": 0.0}
NEW = {"loss": "anchored", "margin": 1.0, "floor_weight": 0.0}
CHUNK = 64  # seat-deals per forward pass when the bid is read


def copy_of(data: dict, arm: dict, seed: int, device):
    """A trainer that stands at the checkpoint `data`, with the [guided] keys of `arm` and fresh deals."""
    cfg = copy.deepcopy(train.with_later_keys(data["config"]))
    cfg["guided"].update(arm)
    cfg["run"]["seed"] = seed
    trainer = train.Trainer(cfg, device)
    trainer.net.load_state_dict(data["model"])
    trainer.critic.load_state_dict(data["critic"])
    # A deep copy: load_state_dict keeps the tensors it is given where it can, and a step changes them.
    trainer.optimizer.load_state_dict(copy.deepcopy(data["optimizer"]))
    trainer.entropy.load_state(data["entropy_control"])
    trainer.pool.snapshots = [{k: v.cpu() for k, v in snapshot.items()} for snapshot in data["pool"]]
    trainer.updates = data["updates"]
    trainer.deal_version[:] = data["updates"]
    trainer.net.eval()
    trainer.critic.eval()
    if len(trainer.pool):
        trainer.use_frozen_seats()
    return trainer


def picked_hands(deals) -> tuple:
    """(the seat-deals as an index, the step of the picked bid in each)."""
    return np.nonzero(deals.picked & deals.valid)


def bid_logp(trainer, deals) -> np.ndarray:
    """The network's log-probability of the guided contract at each picked hand of `deals`, now."""
    at_deal, at_step = picked_hands(deals)  # at_deal rises, as np.nonzero gives it
    out = []
    for start in range(0, len(at_deal), CHUNK):
        rows, steps = at_deal[start : start + CHUNK], at_step[start : start + CHUNK]
        with torch.no_grad():
            logits = ppo.evaluate(trainer.net, trainer.critic, deals.to_torch(trainer.device, rows))[0].logits
        log_probs = torch.log_softmax(logits[torch.arange(len(rows)), torch.as_tensor(steps)], dim=-1)
        out.append(log_probs[:, trainer.guided.slot].cpu().numpy())
    return np.concatenate(out).astype(np.float64)


def collect_hands(data: dict, arm: dict, seeds, device) -> list:
    """The stored deals of one collection per seed, without an update."""
    out = []
    for seed in seeds:
        trainer = copy_of(data, arm, seed, device)
        trainer.collect()
        deals = trainer.rollout.take()
        trainer.close()
        ppo.prepare(deals, trainer.cfg["ppo"])
        if deals.picked.any():
            out.append(only(deals, np.unique(picked_hands(deals)[0])))
    return out


def only(deals, rows):
    """The seat-deals `rows` of `deals`, so that the rest of a collection can be freed."""
    small = copy.copy(deals)
    for name, value in vars(deals).items():
        if isinstance(value, np.ndarray):
            setattr(small, name, value[rows])
    small.shaping = None  # a monitor of the whole collection
    return small


def probe_logp(trainer, probe: list) -> float:
    return float(np.concatenate([bid_logp(trainer, deals) for deals in probe]).mean())


def single(data: dict, arm: dict, seed: int, device, probe) -> dict:
    """One update from the checkpoint: the mean log-probability of the bid before and after it."""
    trainer = copy_of(data, arm, seed, device)
    kept = []
    take = trainer.rollout.take
    trainer.rollout.take = lambda: kept.append(take()) or kept[-1]
    row = {"seed": seed}
    if probe:
        row["probe_before"] = probe_logp(trainer, probe)
    stats = trainer.run(1)[0]
    deals = kept[0]
    before = deals.bid_logp[deals.picked & deals.valid].astype(np.float64)
    after = bid_logp(trainer, deals)
    row |= {"hands": len(before), "guided": int(stats["guided/bids"]), "before": float(before.mean()), "after": float(after.mean())}
    row["change"] = row["after"] - row["before"]
    if probe:
        row["probe_after"] = probe_logp(trainer, probe)
        row["probe_change"] = row["probe_after"] - row["probe_before"]
    row["advantage"] = stats["guided/bid_advantage"]
    row["log_ratio_max"] = stats.get("guided/log_ratio_max")
    del trainer.rollout.take  # it holds the deals, and would keep them until the next garbage collection
    trainer.close()
    return row


def in_a_row(data: dict, arm: dict, seed: int, device, updates: int, probe, report=lambda rows: None) -> tuple:
    """`updates` updates from the checkpoint: (one row of the log per update, the fall or None).
    Row 0 holds the probe hands before the first update. `report` gets the rows after each update."""
    trainer = copy_of(data, arm, seed, device)
    series, rows = {}, [{"update": 0, "probe": probe_logp(trainer, probe)}]
    for number in range(1, updates + 1):
        stats = trainer.run(1)[0]
        keep = {k.split("/")[1]: v for k, v in stats.items() if k.startswith("guided/")}
        rows.append({"update": number, "probe": probe_logp(trainer, probe), **keep})
        report(rows)
        if "guided/logp_mean" in stats:
            series[number] = stats["guided/logp_mean"]
        if bid_fall(series) is not None:
            break
    trainer.close()
    return rows, bid_fall(series)


def verdict(old: list, new: list, row_fall_at) -> dict:
    """The rules of criterion 23. old, new: the changes of the single updates, in nats."""
    old_falls, new_falls = (sum(change < -BID_FALL for change in changes) for changes in (old, new))
    confirmed = old_falls >= OLD_FALLS
    mean = float(np.mean(new))
    return {
        "old_falls": old_falls, "new_falls": new_falls, "new_mean_change": mean, "row_fall_at": row_fall_at,
        "cause_confirmed": confirmed,
        "passed": confirmed and new_falls == 0 and mean > 0.0 and row_fall_at is None,
    }


def write(path, out: dict) -> None:
    """Replace the result file in one step, so that a stop during the writing leaves the old one."""
    part = Path(f"{path}.part")
    part.write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    os.replace(part, path)


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="The replay test of spec 039, criterion 23.")
    parser.add_argument("--checkpoint", required=True)
    parser.add_argument("--seed", type=int, default=43000)
    parser.add_argument("--device", default="cuda")
    parser.add_argument("--out", required=True)
    args = parser.parse_args(argv)
    kept = {}
    if Path(args.out).exists():
        kept = json.loads(Path(args.out).read_text(encoding="utf-8"))
        if "verdict" in kept or "stopped" in kept:
            parser.error(f"{args.out} holds a finished test: it is not repeated")
        if "row" in kept:
            parser.error(f"{args.out} holds an interrupted row of updates: starting it again needs a new yes (D311)")
        if kept["arms"] != {"old": OLD, "new": NEW}:
            parser.error(f"{args.out} was made with other settings of the two losses")
        if kept["seed"] != args.seed or kept["checkpoint"] != f"{Path(args.checkpoint).resolve().parent.name}/{Path(args.checkpoint).name}":
            parser.error(f"{args.out} is of another seed or checkpoint")
    path, device, begun = Path(args.checkpoint), torch.device(args.device), time.time()
    data = torch.load(path, map_location="cpu", weights_only=True)
    seeds = range(args.seed, args.seed + SINGLES)
    probe = collect_hands(data, NEW, range(args.seed + 900, args.seed + 900 + PROBE), device)
    out = {
        "checkpoint": f"{path.resolve().parent.name}/{path.name}", "seed": args.seed,
        "probe_hands": int(sum(deals.picked.sum() for deals in probe)), "arms": {"old": OLD, "new": NEW},
    }
    print(f"{out['probe_hands']} probe hands", flush=True)
    for name, arm in (("old", OLD), ("new", NEW)):
        out[name] = kept.get(name, [])
        for seed in seeds:
            if any(row["seed"] == seed for row in out[name]):
                continue
            out[name].append(single(data, arm, seed, device, probe))
            row = out[name][-1]
            print(f"{name} {seed}: probe {row['probe_change']:+.2f}, own hands {row['change']:+.2f}", flush=True)
            write(args.out, out)
        falls = sum(row["probe_change"] < -BID_FALL for row in out[name])
        if name == "old" and falls < OLD_FALLS:  # criterion 23: the work stops here with a report
            print(f"the old loss shows {falls} falls, {OLD_FALLS} wanted: cause 1 is not confirmed")
            out["stopped"] = "the old loss shows too few falls"
            write(args.out, out)
            return 1

    def report(rows):
        out["row"] = rows
        last = rows[-1]
        print(f"row {last['update']}: probe {last['probe']:.2f}, log {last.get('logp_mean', float('nan')):.2f}", flush=True)
        write(args.out, out)

    out["row"], fall = in_a_row(data, NEW, args.seed + 800, device, ROW, probe, report)
    out["verdict"] = verdict(*([row["probe_change"] for row in out[name]] for name in ("old", "new")), fall)
    out["minutes"] = round((time.time() - begun) / 60, 1)  # of the last part, if the test was interrupted
    write(args.out, out)
    print(json.dumps(out["verdict"], indent=1))
    return 0 if out["verdict"]["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
