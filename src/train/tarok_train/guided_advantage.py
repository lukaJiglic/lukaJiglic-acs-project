"""What a guided bid is worth to the loss, measured on a checkpoint without training (spec 039, part 3).

Self-play under a run config with every passing hand guided (`share` 1.0). No optimiser step is
taken. At the guided bids and at the guided namings the tool reads the advantage the policy loss
would learn from, the critic's value before the action, its change one decision later, and the
seat's result. All in points, but `normalised`, which is in standard deviations of the batch.

Run it (cmd, from src\\train, venv active):
  python -m tarok_train.guided_advantage --config configs\\rare-berac.toml --checkpoint runs\\RUN\\checkpoint-000300.pt --out result.json
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np
import torch

from . import contract as C
from . import ppo, train
from .guided import CONTRACT_CHOICE

NO_KONTRA = 80.0  # points: a berač without a kontra pays 70


def _mean(values) -> dict:
    values = np.asarray(values, dtype=np.float64)
    n = len(values)
    return {"mean": float(values.mean()), "se": float(values.std(ddof=1) / n**0.5) if n > 1 else None}


def measure(cfg: dict, checkpoint, batches: int, seed: int, device) -> dict:
    """The summary of `batches` collections of the run's size."""
    cfg["guided"]["share"] = 1.0
    cfg["run"]["seed"] = seed
    trainer = train.Trainer(cfg, device)
    if checkpoint is not None:
        trainer.init_from(checkpoint)
    trainer.net.eval()
    trainer.critic.eval()
    rows = {"bid": [], "naming": []}
    for _ in range(batches):
        trainer.collect()
        deals = trainer.rollout.take()
        trainer.rollout.discard()
        trainer.fresh = trainer.deal_started.copy()
        ppo.prepare(deals, cfg["ppo"])
        every = deals.advantage[deals.valid]
        mean, sd = every.mean(), every.std()
        value = deals.value.sum(axis=-1)
        last = deals.valid.sum(axis=1) - 1
        for i, k in zip(*np.nonzero(deals.guided & deals.valid)):
            after = value[i, k + 1] if k < last[i] else deals.reward[i]
            name = "naming" if deals.state[i, k, CONTRACT_CHOICE] > 0.5 else "bid"
            advantage = deals.advantage[i, k]
            rows[name].append((advantage, (advantage - mean) / sd, value[i, k], after - value[i, k], deals.reward[i]))
    stats = trainer.guided.stats()
    out = {"seed": seed, "batches": batches, "win_rate": stats["guided/guided_win_rate"],
           "entry": stats["guided/guided_entry"], "naming_probability": stats["guided/naming_probability"]}
    for name, found in rows.items():
        if not found:
            out[name] = {"count": 0}
            continue
        advantage, normalised, value, change, reward = np.array(found, dtype=np.float64).T
        points = C.REWARD_SCALE
        out[name] = {
            "count": len(found),
            "advantage": _mean(advantage * points),
            "advantage_above_0": float((advantage > 0).mean()),
            "normalised": _mean(normalised),
            "value_before": _mean(value * points),
            "value_change": _mean(change * points),
            "result": _mean(reward * points),
            "results_without_kontra": float((np.abs(reward * points) <= NO_KONTRA).mean()),
        }
    trainer.close()
    return out


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="The advantage of guided bids on a checkpoint (spec 039).")
    parser.add_argument("--config", required=True, help="a run config with a [guided] table that is on")
    parser.add_argument("--checkpoint", required=True)
    parser.add_argument("--batches", type=int, default=60)
    parser.add_argument("--seed", type=int, default=4039)
    parser.add_argument("--device", default="cuda")
    parser.add_argument("--out", required=True)
    args = parser.parse_args(argv)
    path = Path(args.checkpoint)
    out = measure(train.load_config(Path(args.config)), path, args.batches, args.seed, torch.device(args.device))
    out["checkpoint"] = f"{path.resolve().parent.name}/{path.name}"
    Path(args.out).write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    print(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
