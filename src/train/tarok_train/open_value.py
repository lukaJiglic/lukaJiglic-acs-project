"""Spec 045: a network that says how a drawn deal ends when all hands are open.

The search draws the hidden cards and needs the end of each drawn deal. `rule-v0` played it so
far. Here a small network learns the end that the playing network would reach, from the open hands
and from what `rule-v0` reaches (`src/bots/src/finisher.rs` names the numbers, `open_value.rs`
writes them).

- `python -m tarok_train.open_value labels PROGRAM MODEL OUT BASE_SEED FIRST COUNT THREADS [POOL]`
  runs the label program and answers for the playing network on the graphics card.
- `python -m tarok_train.open_value train CONFIG OUT [part.name=value ...]` learns.
- `python -m tarok_train.open_value check WEIGHTS LABELS` measures on labels it has not seen.
"""

from __future__ import annotations

import json
import math
import subprocess
import sys
import time
import tomllib
from pathlib import Path

import numpy as np
import torch
import torch.nn as nn

from . import contract as C
from . import weights as W
from .model import KVCache

TOKENS = 128
ROOT = Path(__file__).resolve().parents[3]
FORMAT = "tarok-open-value"
# The numbers of `src/bots/src/finisher.rs`: ten blocks of 54 cards, and where the called suit is.
CARD_BLOCKS = 10
CALLED = CARD_BLOCKS * 54 + 4 + 13 + 12 + 4
FEATURES = CALLED + 4 + 10 + 24 + 15 + 13 + 4
EMPTY = FEATURES  # the padding number
MOST = 72
POINTS = 50.0
CONTRACT = CARD_BLOCKS * 54 + 4 + 13
CONTRACTS = "klop tri dve ena solo-tri solo-dve solo-ena berac solo-brez odprti-berac barvni-valat valat".split()
# The processor answered for the network, or the graphics card in half precision.
MAGIC, HEADER = (b"TAROKOV2", b"TAROKOG2"), 40


class Answers:
    """The playing network on the card in half precision, with the tokens each seat has read."""

    def __init__(self, path, pool: int, device: str = "cuda", longest: int = 110):
        self.net = W.load_network(path)[0].to(device).half()
        self.device = device
        net = self.net
        slots = 4 * pool
        self.cache = KVCache(slots, len(net.blocks), net.n_heads, net.width // net.n_heads, device, 2)
        self.cache.k = [None] * len(net.blocks)
        self.cache.v = [None] * len(net.blocks)
        shape = (slots, net.n_heads, longest + 2, net.width // net.n_heads)
        for store in (self.cache.k, self.cache.v):
            for i in range(len(store)):
                store[i] = torch.zeros(shape, device=device, dtype=torch.half)
        self.cache.capacity = longest + 2
        self.longest = longest
        self.read = np.zeros(slots, dtype=np.int64)

    @torch.inference_mode()
    def likeliest(self, slots, fresh, n_tokens, tokens, state, mask) -> np.ndarray:
        if n_tokens.max() > self.longest:
            raise ValueError(f"{n_tokens.max()} tokens, more than {self.longest}")
        t0 = np.where(fresh, 0, self.read[slots])
        n = n_tokens - t0
        out = np.zeros(len(slots), dtype=np.uint8)
        put = lambda a: torch.from_numpy(a).to(self.device)
        # Rows with many new tokens apart from those with few: less padding.
        for part in (np.flatnonzero(n <= 8), np.flatnonzero((n > 8) & (n <= 32)), np.flatnonzero(n > 32)):
            for rows in np.array_split(part, max(1, len(part) // 512)):
                if len(rows) == 0:
                    continue
                last = int(n_tokens[rows].max())
                logits = self.net.act_cached(
                    self.cache,
                    put(slots[rows]),
                    put(tokens[rows]).long(),
                    put(t0[rows]),
                    put(n[rows]),
                    put(state[rows]).half(),
                    put(mask[rows]),
                    n_max=max(1, int(n[rows].max())),
                    last=last,
                ).logits
                out[rows] = logits.argmax(-1).cpu().numpy()
        self.read[slots] = n_tokens
        return out


def labels(program, model, out, base_seed, first, count, threads, pool: int = 1024) -> None:
    net = Answers(model, pool)
    args = [program, model, out, base_seed, first, count, threads, str(pool)]
    low = getattr(subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0)
    talk = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, creationflags=low)

    def take(dtype, *shape):
        size = int(np.prod(shape)) * np.dtype(dtype).itemsize
        data = talk.stdout.read(size)
        if len(data) != size:
            raise RuntimeError("the label program stopped")
        return np.frombuffer(bytearray(data), dtype=dtype).reshape(shape)

    while b := int(take("<u4", 1)[0]):
        slots = take("<u4", b).astype(np.int64)
        fresh = take("u1", b).astype(bool)
        n_tokens = take("u1", b).astype(np.int64)
        tokens = take("<i2", b, TOKENS, 5)
        state = take("<f4", b, C.STATE_FEATURES)
        mask = take("u1", b, C.N_ACTIONS).astype(bool)
        talk.stdin.write(net.likeliest(slots, fresh, n_tokens, tokens, state, mask).tobytes())
        talk.stdin.flush()
    if talk.wait() != 0:
        raise RuntimeError("the label program failed")


class Labels:
    """Label files in memory: one line per card, the cards of a decision side by side."""

    def __init__(self, folder, share: float = 1.0):
        files = sorted(Path(folder).glob("part-*.bin"))
        files = files[: max(1, round(share * len(files)))]
        if not files:
            raise FileNotFoundError(f"no labels in {folder}")
        seats, tricks, flags, counts, deals, numbers, results = [], [], [], [], [], [], []
        made_from, end = None, 0
        for path in files:
            data = path.read_bytes()
            by = data[:8]
            model, seed, start, count = np.frombuffer(data, "<u8", 4, 8).tolist() if len(data) >= HEADER else [0] * 4
            if by not in MAGIC or (made_from or (model, seed, by)) != (model, seed, by) or start < end:
                raise ValueError(f"{path} is not a label file of this set")
            made_from, end = (model, seed, by), start + count
            i = HEADER
            while i < len(data):
                deals.append(int.from_bytes(data[i : i + 4], "little"))
                seat, trick, flag, n = data[i + 4 : i + 8]
                i += 8
                seats.append(seat)
                tricks.append(trick)
                flags.append(flag)
                counts.append(n)
                for _ in range(n):
                    k = data[i]
                    row = np.full(MOST, EMPTY, dtype=np.int16)
                    row[:k] = np.frombuffer(data, "<u2", k, i + 1)
                    numbers.append(row)
                    i += 1 + 2 * k
                    results.append(np.frombuffer(data, "<f4", 8, i))
                    i += 32
        self.files, self.made_from = len(files), made_from
        self.deal = np.array(deals)
        self.seat = np.array(seats, dtype=np.int64)
        self.trick = np.array(tricks)
        self.drawn = np.array(flags) & 1 > 0
        self.varied = np.array(flags) & 2 > 0
        self.count = np.array(counts, dtype=np.int64)
        self.first = np.concatenate([[0], np.cumsum(self.count)])
        self.numbers = torch.from_numpy(np.stack(numbers))
        lines = self.numbers[self.first[:-1]].numpy()
        self.contract = (((lines >= CONTRACT) & (lines < CONTRACT + 12)) * (lines - CONTRACT)).sum(1)
        results = np.stack(results)
        self.rule = torch.from_numpy(results[:, :4] / POINTS)
        self.net = torch.from_numpy(results[:, 4:] / POINTS)

    def __len__(self) -> int:
        return len(self.count)

    def only(self, decisions) -> "Labels":
        """These decisions alone."""
        out = object.__new__(Labels)
        out.files, out.made_from = self.files, self.made_from
        for name in ("deal", "seat", "trick", "drawn", "varied", "count", "contract"):
            setattr(out, name, getattr(self, name)[decisions])
        out.first = np.concatenate([[0], np.cumsum(out.count)])
        lines, _ = self.cards_of(decisions)
        for name in ("numbers", "rule", "net"):
            setattr(out, name, getattr(self, name)[lines])
        return out

    def cards_of(self, decisions):
        """The lines of these decisions, and for each line the place of its decision in the list."""
        count = self.count[decisions]
        group = np.repeat(np.arange(len(decisions)), count)
        start = np.concatenate([[0], np.cumsum(count)[:-1]])
        lines = np.repeat(self.first[decisions] - start, count) + np.arange(len(group))
        return torch.from_numpy(lines), torch.from_numpy(group)


class OpenValue(nn.Module):
    """The 0/1 numbers and the four results of `rule-v0` -> the four results, all over 50.

    The answer is what `rule-v0` reached times a learned share, plus the layers' own part.
    """

    def __init__(self, hidden: list, dropout: float = 0.0):
        super().__init__()
        self.first = nn.EmbeddingBag(FEATURES + 1, hidden[0], mode="sum", padding_idx=EMPTY)
        nn.init.normal_(self.first.weight, std=0.05)
        with torch.no_grad():
            self.first.weight[EMPTY] = 0
        self.bias = nn.Parameter(torch.zeros(hidden[0]))
        self.rule = nn.Linear(4, hidden[0], bias=False)
        self.layers = nn.ModuleList(nn.Linear(a, b) for a, b in zip(hidden, hidden[1:] + [4]))
        self.share = nn.Parameter(torch.tensor([0.2]))
        # The numbers that training had often enough; the search asks only about those.
        self.register_buffer("seen", torch.ones(FEATURES))
        self.dropout = nn.Dropout(dropout)

    def forward(self, numbers, rule):
        x = self.first(numbers) + self.bias + self.rule(rule)
        for layer in self.layers:
            x = layer(self.dropout(torch.relu(x)))
        return x + self.share * rule


def swapped_suits(numbers, group, generator):
    """The numbers with the four suits in a random order, one order per decision."""
    groups = int(group[-1]) + 1
    order = torch.rand(groups, 4, device=numbers.device, generator=generator).argsort(1)[group]
    card = numbers % 54
    in_suit = (numbers < CARD_BLOCKS * 54) & (card >= 22)
    suit = torch.where(in_suit, (card - 22) // 8, 0)
    moved = numbers + 8 * (order.gather(1, suit) - suit)
    called = (numbers >= CALLED) & (numbers < CALLED + 4)
    king = torch.where(called, numbers - CALLED, 0)
    return torch.where(in_suit, moved, torch.where(called, CALLED + order.gather(1, king), numbers))


def off_mean(x, group, groups: int):
    """x with the mean of its decision taken off."""
    count = torch.zeros(groups, device=x.device).index_add_(0, group, torch.ones_like(x))
    mean = torch.zeros(groups, device=x.device).index_add_(0, group, x) / count
    return x - mean[group], count


@torch.no_grad()
def measure(net, labels: Labels, device, batch: int = 8192, intervals: bool = True) -> dict:
    """Card against card, each decision with weight 1: how `net` and `rule-v0` rank the cards.

    The intervals are 95%, by 1,000 draws of whole deals.
    """
    net.eval()
    rows = []
    for start in range(0, len(labels), batch):
        decisions = np.arange(start, min(start + batch, len(labels)))
        lines, group = labels.cards_of(decisions)
        g = group.to(device)
        seat = torch.from_numpy(labels.seat[decisions]).to(device)[g][:, None]
        rule, truth = labels.rule[lines].to(device), labels.net[lines].to(device)
        guess = net(labels.numbers[lines].to(device).long(), rule)
        own = [off_mean(x.gather(1, seat).squeeze(1), g, len(decisions)) for x in (truth, rule, guess)]
        count = own[0][1]
        t, r, p = (x for x, _ in own)
        total = lambda x: torch.zeros(len(decisions), device=device).index_add_(0, g, x) / count
        # The result of the card each judge would play, over the mean of the cards.
        def pick(x):
            best = torch.full((len(decisions),), -1e9, device=device).scatter_reduce(0, g, x, "amax")
            first = (x == best[g]).float()
            hits = torch.zeros(len(decisions), device=device).index_add_(0, g, first)
            return torch.zeros(len(decisions), device=device).index_add_(0, g, first * t) / hits
        parts = [total(t * t), total(r * r), total(p * p), total(t * r), total(t * p), pick(r), pick(p)]
        rows.append(torch.stack(parts, 1).cpu())
    rows = torch.cat(rows).double().numpy()
    out = {}
    groups = {
        "all": np.ones(len(labels), bool),
        "tricks 1-4": labels.trick < 4,
        "tricks 5-8": (labels.trick >= 4) & (labels.trick < 8),
        "tricks 9-12": labels.trick >= 8,
        "true hands": ~labels.drawn,
        "drawn hands": labels.drawn,
        "likely bids": ~labels.varied,
        "varied bids": labels.varied,
    }
    for i, name in enumerate(CONTRACTS):
        groups[name] = labels.contract == i
    deals, deal = np.unique(labels.deal, return_inverse=True)
    rng = np.random.default_rng(45)
    again = [np.bincount(rng.integers(0, len(deals), len(deals)), minlength=len(deals)) for _ in range(1000)]
    again = np.stack(again).astype(float) if intervals else None
    for name, those in groups.items():
        if not those.any():
            continue
        tt, rr, pp, tr, tp, by_rule, by_net = rows[those].mean(0)
        out[name] = {
            "decisions": int(those.sum()),
            "rule": tr / math.sqrt(tt * rr),
            "net": tp / math.sqrt(tt * pp),
            "error": POINTS**2 * (tt - 2 * tp + pp),
            "spread": POINTS**2 * tt,
            "picked by rule": POINTS * by_rule,
            "picked by net": POINTS * by_net,
        }
        if intervals:
            sums = np.stack([np.bincount(deal[those], rows[those, k], len(deals)) for k in range(5)], 1)
            tt, rr, pp, tr, tp = (again @ sums).T
            with np.errstate(invalid="ignore", divide="ignore"):
                of = {"rule": tr / np.sqrt(tt * rr), "net": tp / np.sqrt(tt * pp)}
            of["gain"] = of["net"] - of["rule"]
            for key, x in of.items():
                out[name][key + " 95%"] = np.nanquantile(x, [0.025, 0.975]).tolist()
    return out


def report(m: dict) -> str:
    span = lambda x, key: "({:+.3f} to {:+.3f})".format(*x[key + " 95%"]) if key + " 95%" in x else ""
    return "\n".join(
        f"  {name:12} {x['decisions']:7} decisions: r rule {x['rule']:+.3f} {span(x, 'rule')}, "
        f"net {x['net']:+.3f} {span(x, 'net')}, gain {x['net'] - x['rule']:+.3f} {span(x, 'gain')}; "
        f"explained {1 - x['error'] / x['spread']:+.4f}; the card picked: rule {x['picked by rule']:+.2f}, "
        f"net {x['picked by net']:+.2f}"
        for name, x in m.items()
    )


def save(path, net: OpenValue, config: dict) -> None:
    tensors = W.state_dict_arrays(net, np.float32)
    tensors["first.weight"] = tensors["first.weight"][:FEATURES]
    W.write(path, tensors, {"format": FORMAT, "config": json.dumps(config, sort_keys=True)})


def load(path) -> OpenValue:
    tensors, meta = W.read(path)
    net = OpenValue(json.loads(meta["config"])["network"]["hidden"])
    state = {k: torch.from_numpy(np.asarray(v, dtype=np.float32)) for k, v in tensors.items()}
    state["first.weight"] = torch.cat([state["first.weight"], torch.zeros(1, state["first.weight"].shape[1])])
    net.load_state_dict(state)
    return net.eval()


def train(config_path, out, changes: dict | None = None) -> dict:
    cfg = tomllib.loads(Path(config_path).read_text(encoding="utf-8"))
    for key, value in (changes or {}).items():
        part, name = key.split(".")
        cfg[part][name] = value
    run, learn = cfg["run"], cfg["learn"]
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    device = "cuda" if torch.cuda.is_available() else "cpu"
    torch.manual_seed(run["seed"])
    rng = np.random.default_rng(run["seed"])
    generator = torch.Generator(device).manual_seed(run["seed"])
    held = Labels(ROOT / run["held"])
    labels = Labels(ROOT / run["labels"], run["share"])
    if labels.made_from[0] != held.made_from[0] or labels.made_from[1] == held.made_from[1]:
        raise ValueError("the labels and the held-back ones need one network and two seeds")
    # One deal in 25 picks the epoch. The held-back deals are only measured.
    picks = labels.deal % 25 == 1
    learned = np.flatnonzero(~picks)
    net = OpenValue(cfg["network"]["hidden"], learn["dropout"]).to(device)
    often = np.zeros(FEATURES + 1, dtype=np.int64)
    for part in np.array_split(labels.first[learned], 1 + len(learned) // 65536):
        often += np.bincount(labels.numbers[part].numpy().ravel(), minlength=FEATURES + 1)
    net.seen.copy_(torch.from_numpy((often[:FEATURES] >= run["seen_at_least"]).astype(np.float32)))
    opt = torch.optim.AdamW(net.parameters(), lr=learn["lr"], weight_decay=learn["weight_decay"])
    size = learn["decisions_per_batch"]
    steps = learn["epochs"] * (len(learned) // size)
    if steps == 0:
        raise ValueError(f"{len(learned)} decisions are fewer than one batch of {size}")
    chosen = labels.only(np.flatnonzero(picks))
    print(f"{labels.files} files, {len(labels)} decisions, {len(labels.numbers)} cards, {steps} steps", flush=True)
    begun, step, log, best = time.time(), 0, [], None
    for epoch in range(learn["epochs"]):
        order = rng.permutation(learned)
        net.train()
        for start in range(0, len(order) - size + 1, size):
            rate = min(1.0, (step + 1) / 200)
            fall = 0.5 * (1 + math.cos(math.pi * step / steps))
            for g in opt.param_groups:
                g["lr"] = rate * (learn["lr_end"] + fall * (learn["lr"] - learn["lr_end"]))
            decisions = order[start : start + size]
            lines, group = labels.cards_of(decisions)
            group = group.to(device)
            numbers = swapped_suits(labels.numbers[lines].to(device).long(), group, generator)
            rule, truth = labels.rule[lines].to(device), labels.net[lines].to(device)
            seat = torch.from_numpy(labels.seat[decisions]).to(device)[group][:, None]
            wrong = net(numbers, rule) - truth
            apart, count = off_mean(wrong.gather(1, seat).squeeze(1), group, size)
            loss = ((apart**2 + learn["level"] * (wrong**2).mean(1)) / count[group]).sum() / size
            opt.zero_grad(set_to_none=True)
            loss.backward()
            nn.utils.clip_grad_norm_(net.parameters(), 1.0)
            opt.step()
            step += 1
        m = measure(net, chosen, device, intervals=False)
        log.append({"epoch": epoch + 1, "loss": loss.item(), "seconds": time.time() - begun, "picking": m})
        x = m["all"]
        print(
            f"epoch {epoch + 1}: loss {loss.item():.4f}, picking r {x['net']:+.4f} (rule {x['rule']:+.4f}), "
            f"explained {1 - x['error'] / x['spread']:+.4f}, picked {x['picked by net']:+.3f} "
            f"(rule {x['picked by rule']:+.3f}), {time.time() - begun:.0f} s",
            flush=True,
        )
        if best is None or x["error"] < best:
            best = x["error"]
            save(out / "weights.safetensors", net, cfg)
    m = measure(load(out / "weights.safetensors").to(device), held, device)
    print(report(m))
    (out / "summary.json").write_text(json.dumps({"config": cfg, "held": m, "log": log}, indent=1))
    return m


def main(args: list) -> None:
    what, rest = args[0], args[1:]
    if what == "labels":
        labels(*rest[:7], *(int(p) for p in rest[7:]))
    elif what == "train":
        changes = {k: json.loads(v) for k, v in (a.split("=", 1) for a in rest[2:])}
        train(rest[0], rest[1], changes)
    elif what == "check":
        print(report(measure(load(rest[0]), Labels(rest[1]), "cpu")))
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
