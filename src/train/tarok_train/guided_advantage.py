"""What a guided bid is worth to the loss, measured on a checkpoint without training (spec 039, part 3).

Self-play under a run config with every passing hand guided (`share` 1.0). No optimiser step is
taken. At the guided bids and at the guided namings the tool reads the advantage the policy loss
would learn from, the critic's value before the action, its change one decision later, and the
seat's result. All in points, but `normalised`, which is in standard deviations of the batch.

With `--shift X` the hands down to X below the score's threshold are guided too. The bids are then
also counted by their score above the threshold (`by_score`), where a seat counts as having played
the contract if it won the auction. `step_nats` says how far one optimiser step can move the mean
log-probability of the bid on the picked hands, against that of "naprej" on the same hands: the
learning rate times the L1 norm of its gradient, to first order. Adam moves each weight by about
the learning rate, so this is the step when all gradients pull in that direction.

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
from .guided import BID_FIRST, CONTRACT_CHOICE, OWN_HAND

NO_KONTRA = 80.0  # points: a berač without a kontra pays 70
EDGES = (-2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0)  # the borders of `by_score`
STEP_HANDS = 24  # the hands `step_nats` is read on


def step_nats(trainer, deals, at_deal, at_step) -> dict:
    """How far one coherent optimiser step moves the mean log-probability of an action, in nats."""
    order = np.argsort(at_deal[:STEP_HANDS], kind="stable")
    at_deal, at_step = at_deal[:STEP_HANDS][order], at_step[:STEP_HANDS][order]
    batch = deals.to_torch(trainer.device, at_deal)
    logits = ppo.evaluate(trainer.net, trainer.critic, batch)[0].logits
    log_probs = torch.log_softmax(logits[torch.arange(len(at_deal)), torch.as_tensor(at_step)], dim=-1)
    out = {}
    for name, slot in (("the bid", trainer.guided.slot), ("naprej", BID_FIRST)):
        mean = log_probs[:, slot].mean()
        grads = torch.autograd.grad(mean, list(trainer.net.parameters()), retain_graph=True, allow_unused=True)
        size = sum(float(g.abs().sum()) for g in grads if g is not None)
        out[name] = {"mean_logp": mean.item(), "nats": size * trainer.cfg["ppo"]["learning_rate"]}
    return out


def by_score(rows: list) -> list:
    """rows: (score above the threshold, advantage, reward, won the auction). One entry per band."""
    table = np.array(rows, dtype=np.float64).reshape(-1, 4)
    out = []
    for low, high in zip((-np.inf, *EDGES), (*EDGES, np.inf)):
        band = table[(table[:, 0] >= low) & (table[:, 0] < high)]
        played = band[band[:, 3] > 0.5]
        if not len(band):
            continue
        out.append({
            "from": None if low == -np.inf else low, "to": None if high == np.inf else high, "bids": len(band),
            "advantage": _mean(band[:, 1] * C.REWARD_SCALE), "played": len(played),
            "result": _mean(played[:, 2] * C.REWARD_SCALE) if len(played) else None,
            "win_rate": float((played[:, 2] > 0).mean()) if len(played) else None,
        })
    return out


def _mean(values) -> dict:
    values = np.asarray(values, dtype=np.float64)
    n = len(values)
    return {"mean": float(values.mean()), "se": float(values.std(ddof=1) / n**0.5) if n > 1 else None}


def measure(cfg: dict, checkpoint, batches: int, seed: int, device, shift: float = 0.0) -> dict:
    """The summary of `batches` collections of the run's size."""
    cfg["guided"]["share"] = 1.0
    cfg["run"]["seed"] = seed
    trainer = train.Trainer(cfg, device)
    if checkpoint is not None:
        trainer.init_from(checkpoint)
    trainer.net.eval()
    trainer.critic.eval()
    rows = {"bid": [], "naming": []}
    score = trainer.guided.hand_score
    threshold = score.threshold - cfg["guided"]["margin"]  # the score's own threshold
    score.threshold = threshold - shift
    scored, step = [], None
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
        naming = deals.state[:, :, CONTRACT_CHOICE] > 0.5
        start, width = OWN_HAND
        at_deal, at_step = np.nonzero(deals.guided & deals.valid & ~naming)
        above = score.score(deals.state[at_deal, at_step, start : start + width]) - threshold
        won = (deals.guided & deals.valid & naming).any(axis=1)
        scored += list(zip(above, deals.advantage[at_deal, at_step], deals.reward[at_deal], won[at_deal]))
        if step is None and (above >= 0).any():
            step = step_nats(trainer, deals, at_deal[above >= 0], at_step[above >= 0])
        for i, k in zip(*np.nonzero(deals.guided & deals.valid)):
            after = value[i, k + 1] if k < last[i] else deals.reward[i]
            name = "naming" if deals.state[i, k, CONTRACT_CHOICE] > 0.5 else "bid"
            advantage = deals.advantage[i, k]
            rows[name].append((advantage, (advantage - mean) / sd, value[i, k], after - value[i, k], deals.reward[i]))
    stats = trainer.guided.stats()
    out = {"seed": seed, "batches": batches, "win_rate": stats["guided/guided_win_rate"],
           "entry": stats["guided/guided_entry"], "naming_probability": stats["guided/naming_probability"],
           "shift": shift, "step_nats": step, "by_score": by_score(scored)}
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
    parser.add_argument("--shift", type=float, default=0.0, help="guide hands down to this far below the threshold")
    parser.add_argument("--out", required=True)
    args = parser.parse_args(argv)
    path = Path(args.checkpoint)
    out = measure(train.load_config(Path(args.config)), path, args.batches, args.seed, torch.device(args.device), args.shift)
    out["checkpoint"] = f"{path.resolve().parent.name}/{path.name}"
    Path(args.out).write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    print(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
