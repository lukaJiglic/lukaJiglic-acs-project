"""Spec 049: the light player learns the agent's cards.

It plays the drawn deals of the search to their end in place of `rule-v0`
(`src/bots/src/light.rs`, which also makes the numbers it reads). The rows come from
`light_rows`, out of deals that the agent played in all four seats.

Run from `src/train`: `python -m tarok_train.light TRAIN HELD OUT [--width 32] [--epochs 8]`, where
TRAIN and HELD are the OUT names of `light_rows` and OUT is the weight file.
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

import numpy as np
import torch
from torch import nn

from . import weights as W

FORMAT = "tarok-light"
SHARED, OWN, HEAD = 14, 10, 5
MOST = 12  # cards of a decision


class Rows:
    """The decisions of one `light_rows` file, on the device."""

    def __init__(self, name, device):
        rows = np.fromfile(f"{name}.decisions", dtype="<u2").reshape(-1, HEAD + SHARED)
        cards = np.fromfile(f"{name}.cards", dtype="<u2").reshape(-1, OWN)
        put = lambda a: torch.from_numpy(a.astype(np.int32)).to(device)  # noqa: E731
        self.n, self.played, self.rule = (put(rows[:, k]) for k in (2, 3, 4))
        self.shared = put(rows[:, HEAD:])
        if int(self.n.sum()) != len(cards):
            raise ValueError(f"{name}: {len(cards)} cards do not fit the decisions")
        # One more row, all of it the number that adds nothing.
        self.cards = torch.cat([put(cards), torch.full((1, OWN), -1, dtype=torch.int32, device=device)])
        self.start = torch.cumsum(self.n, 0) - self.n

    def __len__(self):
        return len(self.n)

    def batch(self, at):
        """(shared, own, legal, played); the numbers go up by one and 0 stands for no card."""
        n = self.n[at].long()
        place = torch.arange(MOST, device=at.device)[None]
        legal = place < n[:, None]
        rows = torch.where(legal, self.start[at].long()[:, None] + place, len(self.cards) - 1)
        return self.shared[at].long() + 1, self.cards[rows].long() + 1, legal, self.played[at].long()


class Light(nn.Module):
    def __init__(self, numbers: int, width: int, hidden: int):
        super().__init__()
        self.first = nn.Embedding(numbers + 1, width, padding_idx=0)
        nn.init.normal_(self.first.weight, std=0.05)
        with torch.no_grad():
            self.first.weight[0] = 0
        self.bias = nn.Parameter(torch.zeros(width))
        self.second = nn.Linear(width, hidden)
        self.last = nn.Linear(hidden, 1, bias=False)

    def forward(self, shared, own, legal):
        h = self.first(shared).sum(1)[:, None] + self.first(own).sum(2) + self.bias
        out = self.last(torch.relu(self.second(torch.relu(h))))[..., 0]
        return out.masked_fill(~legal, -torch.inf)


def numbers() -> int:
    """The rows of the first layer, read from the sizes in `light.rs`."""
    text = (Path(__file__).resolve().parents[2] / "bots/src/light.rs").read_text(encoding="utf-8")
    block = text.split("const SIZES: [usize; SHARED + OWN] = [")[1].split("];")[0]
    sizes = [int(x) for line in block.splitlines() for x in line.split("//")[0].split(",") if x.strip()]
    assert len(sizes) == SHARED + OWN
    return sum(sizes)


@torch.no_grad()
def judge(net, rows: Rows, size: int = 16384) -> dict:
    """How often it plays the agent's card, and its cross-entropy; `rule-v0` beside it."""
    same, loss = 0, 0.0
    for at in torch.arange(len(rows), device=rows.n.device).split(size):
        shared, own, legal, played = rows.batch(at)
        out = net(shared, own, legal)
        same += int((out.argmax(-1) == played).sum())
        loss += float(nn.functional.cross_entropy(out, played, reduction="sum"))
    n = len(rows)
    return {"decisions": n, "same_card": same / n, "rule_same_card": float((rows.rule == rows.played).double().mean()), "loss": loss / n}


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Spec 049: the light player learns the agent's cards.")
    parser.add_argument("train")
    parser.add_argument("held")
    parser.add_argument("out")
    parser.add_argument("--width", type=int, default=32)
    parser.add_argument("--hidden", type=int, default=16)
    parser.add_argument("--epochs", type=int, default=8)
    parser.add_argument("--batch", type=int, default=4096)
    parser.add_argument("--rate", type=float, default=3e-3)
    parser.add_argument("--seed", type=int, default=49)
    a = parser.parse_args(argv)
    device = "cuda" if torch.cuda.is_available() else "cpu"
    torch.manual_seed(a.seed)
    train, held = Rows(a.train, device), Rows(a.held, device)
    net = Light(numbers(), a.width, a.hidden).to(device)
    opt = torch.optim.Adam(net.parameters(), lr=a.rate)
    steps = a.epochs * (len(train) // a.batch)
    plan = torch.optim.lr_scheduler.OneCycleLR(opt, a.rate, total_steps=steps, pct_start=0.05)
    started, looks = time.time(), []
    for epoch in range(a.epochs):
        net.train()
        for at in torch.randperm(len(train), device=device)[: len(train) // a.batch * a.batch].split(a.batch):
            shared, own, legal, played = train.batch(at)
            loss = nn.functional.cross_entropy(net(shared, own, legal), played)
            opt.zero_grad()
            loss.backward()
            opt.step()
            plan.step()
        looks.append({"epoch": epoch + 1, "seconds": round(time.time() - started), **judge(net.eval(), held)})
        print(json.dumps(looks[-1]), flush=True)
    get = lambda t: t.detach().cpu().numpy().astype(np.float32)  # noqa: E731
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    W.write(
        a.out,
        {
            "first.weight": get(net.first.weight[1:]),
            "bias": get(net.bias),
            "second.weight": get(net.second.weight),
            "second.bias": get(net.second.bias),
            "last.weight": get(net.last.weight[0]),
        },
        {"format": FORMAT, "version": "1", "decisions": len(train), "held": json.dumps(looks[-1]), "seed": a.seed},
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
