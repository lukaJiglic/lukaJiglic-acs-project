"""Spec 044, part 2: a network that guesses where every hidden card lies.

Three forms, on the same deals, steps and seeds:

- `cards`: one token per card with everything known about it, four for the seats, one for the table
  (reading 4);
- `flat`: today's input, the state vector through one linear layer and the event tokens (reading 5);
- `rows`: the released network as it is, only its 54 x 4 card rows are fitted again (reading 5).

The target is the true place of every unseen card (0 out of play, 1 to 3 the seats after the
observer), the loss the cross-entropy per unseen card (reading 6). A place that the state rules out
gets no share in any form.

Run, from `src/train`:
    python -m tarok_train.belief train CONFIG --out FOLDER [--steps N] [--deals N] [--seed N] [--resume]
    python -m tarok_train.belief predict WEIGHTS DEALS COUNT FILE [--over T]
    python -m tarok_train.belief pack WEIGHTS FILE
"""

from __future__ import annotations

import argparse
import json
import math
import os
import time
import tomllib
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from pathlib import Path

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

from . import belief_data as D
from . import contract as C
from . import weights as W
from .model import Block, TransformerNet, count_parameters

FORMS = ("cards", "flat", "rows")
PLACES = C.CARD_LOCATION_CLASSES
ROOT = Path(__file__).resolve().parents[3]
# Card decisions in one forward pass: 3,000 at once do not fit beside the desktop on 6 GB.
ROWS_PER_PASS = 1024
PREDICTION_MAGIC = b"S44P"
PREDICTION_DTYPE = np.dtype([("deal", "<u4"), ("decision", "u1"), ("zero", "u1", (3,)), ("logits", "<f4", (C.N_CARDS, PLACES))])


class CardsNet(nn.Module):
    """Form "cards": 54 + 4 + 1 tokens, every one attends to all."""

    def __init__(self, width: int, layers: int, heads: int, feed_forward: int):
        super().__init__()
        self.card_in = nn.Linear(D.CARD_WIDTH, width)
        self.seat_in = nn.Linear(D.SEAT_WIDTH, width)
        self.table_in = nn.Linear(D.TABLE_WIDTH, width)
        # Which card and which seat a token is.
        self.names = nn.Parameter(torch.randn(C.N_CARDS + 4, width) * 0.02)
        self.blocks = nn.ModuleList(Block(width, heads, feed_forward) for _ in range(layers))
        self.norm = nn.LayerNorm(width)
        self.out = nn.Linear(width, PLACES)

    def forward(self, rows: D.Rows):
        x = torch.cat([self.card_in(D.card_facts(rows.state, rows.tokens)), self.seat_in(D.seat_facts(rows.state, rows.tokens))], dim=1)
        x = torch.cat([x + self.names, self.table_in(D.table_facts(rows.state))[:, None]], dim=1)
        for block in self.blocks:
            x = block(x)
        return self.out(self.norm(x[:, : C.N_CARDS]))


def state_tokens(net: TransformerNet, rows: D.Rows):
    """The hidden state of every decision after the last layer, one pass per seat and deal."""
    g, s = int(rows.group[-1]) + 1, int(rows.step.max()) + 1
    # The last decision of a seat holds the tokens of all its earlier ones.
    last = torch.bincount(rows.group, minlength=g).cumsum(0) - 1
    points = rows.n_tokens.new_zeros(g, s)
    points[rows.group, rows.step] = rows.n_tokens
    state = rows.state.new_zeros(g, s, rows.state.shape[1])
    state[rows.group, rows.step] = rows.state
    tokens = rows.tokens[last]
    h = net.norm(net.trunk_deals(tokens, points, state)[:, tokens.shape[1] :])
    return h[rows.group, rows.step]


class FlatNet(nn.Module):
    """Form "flat": the playing network's own shape, smaller, with the card rows as its only output.
    `embedding_scale` 1 starts the token embeddings as the playing network's."""

    def __init__(self, width: int, layers: int, heads: int, feed_forward: int, embedding_scale: float = 1.0):
        super().__init__()
        self.trunk = TransformerNet(width, layers, heads, feed_forward, 1.0)
        self.trunk.heads = nn.Identity()
        self.out = nn.Linear(width, C.N_CARDS * PLACES)
        with torch.no_grad():
            for table in self.trunk.fields:
                table.weight.mul_(embedding_scale)

    def forward(self, rows: D.Rows):
        return self.out(state_tokens(self.trunk, rows)).view(len(rows), C.N_CARDS, PLACES)


class RowsNet(nn.Module):
    """Form "rows": a released network, frozen but for its card rows. Unfitted it is that network."""

    def __init__(self, released: TransformerNet):
        super().__init__()
        self.out = released.heads.cards
        self.trunk = released.requires_grad_(False)
        self.trunk.heads = nn.Identity()
        self.out.requires_grad_(True)

    def forward(self, rows: D.Rows):
        with torch.no_grad():
            h = state_tokens(self.trunk, rows)
        return self.out(h).view(len(rows), C.N_CARDS, PLACES)


def build(cfg: dict) -> nn.Module:
    form = cfg["run"]["form"]
    if form == "rows":
        return RowsNet(W.load_network(ROOT / cfg["run"]["model"])[0])
    sizes = [cfg["network"][k] for k in ("width", "layers", "heads", "feed_forward")]
    if form == "cards":
        return CardsNet(*sizes)
    return FlatNet(*sizes, cfg["network"]["embedding_scale"])


# ---- the loss ----


def card_loss(logits, rows: D.Rows):
    """(D,) the summed cross-entropy of each decision's unseen cards in nats, (D,) their number, and
    (D,) what an even guess over the possible places costs."""
    ok = D.possible(rows.state)
    seen = ~D.unseen(rows.state)
    logp = torch.log_softmax(logits.float().masked_fill(~ok, float("-inf")), dim=-1)
    nll = -logp.gather(-1, rows.target[..., None]).squeeze(-1)
    even = ok.sum(-1).float().log()
    return nll.masked_fill(seen, 0.0).sum(1), (~seen).sum(1), even.masked_fill(seen, 0.0).sum(1)


@torch.no_grad()
def measure(net, observer, deals, device, per_batch: int) -> dict:
    """Bits per unseen card on held-back deals, for the network and for an even guess."""
    net.eval()
    nll = cards = even = 0.0
    for i in range(0, len(deals), per_batch):
        for rows in D.make_rows(observer, deals[i : i + per_batch]).parts(ROWS_PER_PASS):
            rows = rows.to(device)
            a, n, e = card_loss(net(rows), rows)
            nll, cards, even = nll + float(a.sum()), cards + float(n.sum()), even + float(e.sum())
    net.train()
    scale = cards * math.log(2)
    return {"bits": nll / scale, "even_bits": even / scale, "cards": int(cards)}


# ---- the run ----


class RunStopped(RuntimeError):
    """A check of the run's plan failed; the run gets a written review (D269)."""


def load_config(path) -> dict:
    with open(path, "rb") as handle:
        cfg = tomllib.load(handle)
    if cfg["run"]["form"] not in FORMS:
        raise ValueError(f"unknown form '{cfg['run']['form']}': use one of {FORMS}")
    return cfg


def training_deals(run: dict) -> np.ndarray:
    """The first `train_deals` of `train` and, where the config names it, the first `more_deals` of
    the second folder `more`."""
    deals = D.read_deals(ROOT / run["train"], run["train_deals"])
    if "more" in run:
        deals = np.concatenate([deals, D.read_deals(ROOT / run["more"], run["more_deals"])])
    return deals


def deal_order(n: int, steps: int, per_batch: int, seed: int) -> np.ndarray:
    """The deals of every step: passes over all deals, each in its own order. The same for every
    form with the same seed."""
    rng = np.random.default_rng([seed, 44])
    need = steps * per_batch
    return np.concatenate([rng.permutation(n) for _ in range(-(-need // n))])[:need].reshape(steps, per_batch)


def rate(learn: dict, step: int, steps: int) -> float:
    """A linear start, then a cosine down to `lr_end`."""
    warm = learn["warmup"]
    if step < warm:
        return learn["lr"] * (step + 1) / warm
    part = (step - warm) / max(steps - 1 - warm, 1)
    return learn["lr_end"] + 0.5 * (learn["lr"] - learn["lr_end"]) * (1 + math.cos(math.pi * part))


def observer_of(model_path: Path):
    import tarok_env

    return tarok_env.Observer(model_path.read_bytes(), home_suits=True)


def save(net, cfg: dict, out: Path, steps: int) -> Path:
    path = out / "weights.safetensors"
    meta = {"format": "tarok-belief", "form": cfg["run"]["form"], "steps": steps, "config": json.dumps(cfg)}
    part = out / "weights.part"
    W.write(part, {k: v.detach().cpu().numpy() for k, v in net.state_dict().items()}, meta)
    os.replace(part, path)
    return path


@contextmanager
def only_one(out: Path):
    """Two runs in one folder would write over each other. The lock ends with the process."""
    with open(out / "lock", "w") as handle:
        try:
            if os.name == "nt":
                import msvcrt

                msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
            else:
                import fcntl

                fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            raise RuntimeError(f"another run writes in {out}") from None
        yield


def stop_rules(check: dict, steps: int, m: dict, spent: float, timed: int) -> None:
    """The stops of the plan, after every measure and before a stopped run goes on."""
    if 4 * m["step"] >= steps > check["every"] and m["bits"] >= m["even_bits"]:
        raise RunStopped(f"step {m['step']}: {m['bits']:.4f} bits, an even guess has {m['even_bits']:.4f}")
    limit = 2 * check.get("trial_seconds_per_step", math.inf)
    if timed and spent / timed > limit:
        raise RunStopped(f"step {m['step']}: {spent / timed:.3f} s per step, the limit is {limit:.3f}")


SCALE = ".scale"


def pack(tensors: dict) -> dict:
    """8 bits a weight: a matrix as whole numbers from -127 to 127 and one scale per row
    (`NAME.scale`); the rest stays in float32. `src/engine/src/net/belief.rs` reads it."""
    out = {}
    for name, x in tensors.items():
        x = np.asarray(x, dtype=np.float32)
        if x.ndim != 2:
            out[name] = x
            continue
        scale = (np.abs(x).max(axis=1) / 127).astype(np.float32)
        out[name] = np.rint(x / np.where(scale > 0, scale, 1)[:, None]).astype(np.int8)
        out[name + SCALE] = scale
    return out


def unpack(tensors: dict) -> dict:
    return {
        name: x.astype(np.float32) * tensors[name + SCALE][:, None] if x.dtype == np.int8 else x
        for name, x in tensors.items()
        if not (name.endswith(SCALE) and name[: -len(SCALE)] in tensors)
    }


def load(path) -> tuple[nn.Module, dict]:
    tensors, meta = W.read(path)
    tensors = unpack(tensors)
    cfg = json.loads(meta["config"])
    net = build(cfg)
    net.load_state_dict({k: torch.from_numpy(np.array(v)) for k, v in tensors.items()})
    return net.eval(), cfg


def save_state(net, opt, cfg: dict, out: Path, so_far: dict) -> None:
    """All that a stopped run needs to go on. The old file stays until the new one is whole."""
    part = out / "state.part"
    torch.save({"net": net.state_dict(), "opt": opt.state_dict(), "config": json.dumps(cfg), "so_far": json.dumps(so_far)}, part)
    os.replace(part, out / "state.pt")


# Steps of a linear start after a restart without the optimiser's averages.
FRESH_START = 200


def restore(net, opt, cfg: dict, out: Path, device) -> dict:
    """Puts a stopped run back to its last measure. A run from before `state.pt` has its weights
    only: its optimiser starts empty (`fresh`)."""
    def same(saved: str) -> None:
        if json.loads(saved) != cfg:
            raise ValueError(f"{out} holds a run with another config")

    if (out / "state.pt").exists():
        state = torch.load(out / "state.pt", map_location=device, weights_only=True)
        # The first run that kept its state (s044-large) kept no config and no memory peak in it.
        same(state.get("config") or W.read(out / "weights.safetensors")[1]["config"])
        net.load_state_dict(state["net"])
        opt.load_state_dict(state["opt"])
        return {"peak": 0, **json.loads(state["so_far"])}
    tensors, meta = W.read(out / "weights.safetensors")
    same(meta["config"])
    net.load_state_dict({k: torch.from_numpy(np.array(v)) for k, v in tensors.items()})
    lines = [json.loads(line) for line in (out / "log.jsonl").read_text(encoding="utf-8").splitlines()]
    measures = [line["held"] for line in lines if "held" in line]
    step = int(meta["steps"])
    if not measures or measures[-1]["step"] != step:
        raise ValueError(f"{out}: the weights are not those of the last measure")
    # What the steps before cost is not known, so the time per step counts from here.
    return {"step": step, "measures": measures, "spent": 0.0, "waited": 0.0, "seconds": 0.0, "timed": 0, "peak": 0, "fresh": step}


def train(cfg: dict, out: Path, steps: int | None = None, count: int | None = None, seed: int | None = None, resume: bool = False) -> dict:
    """The whole run. `steps`, `count` and `seed` replace the config's: the trial and the first
    stage. `resume` goes on with a stopped run in `out` from its last measure."""
    run, learn = cfg["run"], cfg["learn"]
    run["seed"] = run["seed"] if seed is None else seed
    learn["steps"] = steps = learn["steps"] if steps is None else steps
    run["train_deals"] = run["train_deals"] if count is None else count
    if (out / "log.jsonl").exists() and not resume:
        raise FileExistsError(f"{out} holds a run already")
    if (out / "summary.json").exists():
        raise FileExistsError(f"the run in {out} is finished")
    out.mkdir(parents=True, exist_ok=True)
    with only_one(out):
        return train_in(cfg, out, resume)


def train_in(cfg: dict, out: Path, resume: bool) -> dict:
    run, learn, check = cfg["run"], cfg["learn"], cfg["check"]
    steps = learn["steps"]
    device = torch.device(run["device"] if torch.cuda.is_available() else "cpu")
    torch.manual_seed(run["seed"])
    net = build(cfg).to(device).train()
    observer = observer_of(ROOT / run["model"])
    if "start" in run and not resume:  # the weights of a finished run of the same shape
        net.load_state_dict(load(ROOT / run["start"])[0].state_dict())
    deals = training_deals(run)
    count = len(deals)
    held = D.read_deals(ROOT / run["held"], check["deals"])
    # Deals with a player no training deal has: watched only, no stop and no choice depends on them.
    strange = D.read_deals(ROOT / run["stranger"], check["stranger_deals"]) if "stranger" in run else None
    learned = [p for p in net.parameters() if p.requires_grad]
    opt = torch.optim.AdamW(learned, lr=learn["lr"], weight_decay=learn["weight_decay"])
    per_batch = learn["deals_per_batch"]
    order = deal_order(count, steps, per_batch, run["seed"])
    so_far = {"step": 0, "measures": [], "spent": 0.0, "waited": 0.0, "seconds": 0.0, "timed": 0, "peak": 0, "fresh": None}
    if resume:
        so_far = restore(net, opt, cfg, out, device)
    first, fresh, measures = so_far["step"], so_far["fresh"], so_far["measures"]
    spent, waited, timed = so_far["spent"], so_far["waited"], so_far["timed"]
    started = time.time() - so_far["seconds"]
    if measures:
        stop_rules(check, steps, measures[-1], spent, timed)

    def peak() -> int:
        return max(so_far["peak"], torch.cuda.max_memory_allocated() if device.type == "cuda" else 0)

    with open(out / "log.jsonl", "a" if resume else "w", encoding="utf-8") as log, ThreadPoolExecutor(2) as pool:

        def write(entry):
            log.write(json.dumps(entry) + "\n")
            log.flush()

        def rows_of(step):
            return D.make_rows(observer, deals[order[step]])

        if resume:
            write({"resumed": first, "optimiser": "empty" if fresh == first else "restored"})
        ahead = [pool.submit(rows_of, s) for s in range(first, min(first + 4, steps))]
        for step in range(first, steps):
            t0 = time.time()
            rows = ahead.pop(0).result()
            # The time stop is about the graphics card, not about a busy processor.
            t1 = time.time()
            waited += t1 - t0
            rows = rows.to(device)
            if step + 4 < steps:
                ahead.append(pool.submit(rows_of, step + 4))
            for group in opt.param_groups:
                group["lr"] = rate(learn, step, steps)
                if fresh is not None and step - fresh < FRESH_START:
                    group["lr"] *= (step - fresh + 1) / FRESH_START
            opt.zero_grad(set_to_none=True)
            # The gradients of the parts add up to those of the whole step.
            total = float(D.unseen(rows.state).sum())
            value = even = 0.0
            for part in rows.parts(learn.get("rows_per_pass", ROWS_PER_PASS)):
                nll, _, e = card_loss(net(part), part)
                loss = nll.sum() / total
                loss.backward()
                value, even = value + float(loss.detach()), even + float(e.sum()) / total
            norm = torch.nn.utils.clip_grad_norm_(learned, learn["grad_clip"])
            if not (math.isfinite(value) and math.isfinite(float(norm))):
                raise RunStopped(f"step {step + 1}: the loss is {value}, the gradient norm {float(norm)}")
            opt.step()
            if device.type == "cuda":
                torch.cuda.synchronize()
            spent += time.time() - t1
            timed += 1
            if (step + 1) % 50 == 0 or step + 1 == steps:
                write({"step": step + 1, "bits": value / math.log(2), "even_bits": even / math.log(2), "grad_norm": float(norm), "seconds": time.time() - started})
            if (step + 1) % check["every"] == 0 or step + 1 == steps:
                m = {"step": step + 1, **measure(net, observer, held, device, per_batch)}
                if strange is not None:
                    m["stranger_bits"] = measure(net, observer, strange, device, per_batch)["bits"]
                measures.append(m)
                write({"held": m})
                save(net, cfg, out, step + 1)
                now = {"step": step + 1, "measures": measures, "spent": spent, "waited": waited, "timed": timed, "peak": peak(), "fresh": fresh}
                save_state(net, opt, cfg, out, {**now, "seconds": time.time() - started})
                stop_rules(check, steps, m, spent, timed)
    summary = {
        "form": run["form"],
        "seed": run["seed"],
        "learned_weights": sum(p.numel() for p in learned),
        "all_weights": count_parameters(net),
        "train_deals": count,
        "steps": steps,
        "seconds": time.time() - started,
        "seconds_per_step": spent / max(timed, 1),
        "waited_per_step": waited / max(timed, 1),
        "steps_timed": timed,
        "restarted_without_optimiser_at": fresh,
        "peak_gpu_bytes": peak(),
        "held": measures,
    }
    (out / "summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    return summary


# ---- the answers for the judge in Rust (`src/bots/src/bin/belief_judge.rs`) ----


@torch.no_grad()
def predict(net, observer, deals, path, device, per_batch: int = 64, over: float = 1.0) -> int:
    """Writes the raw card rows, by real card, at every card decision of an agent with two or more
    legal cards outside klop and berač: where the search uses the guess. `over` divides them: above 1
    the network is less sure of itself."""
    written = 0
    net = net.to(device).eval()
    with open(path, "wb") as handle:
        handle.write(PREDICTION_MAGIC)
        for i in range(0, len(deals), per_batch):
            part = deals[i : i + per_batch]
            rows = D.make_rows(observer, part)
            logits = np.concatenate([net(p.to(device)).float().cpu().numpy() for p in rows.parts(ROWS_PER_PASS)])
            use = (rows.legal >= 2) & np.isin(part["who"][rows.deal, rows.seat], D.AGENTS) & (part["negative"][rows.deal] == 0)
            out = np.zeros(int(use.sum()), dtype=PREDICTION_DTYPE)
            out["deal"] = part["index"][rows.deal[use]]
            out["decision"] = rows.decision[use]
            out["logits"] = np.take_along_axis(logits[use], rows.net_card[use][:, :, None], axis=1) / over
            handle.write(out[np.lexsort((out["decision"], out["deal"]))].tobytes())
            written += len(out)
    return written


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Spec 044: a network that guesses the hidden cards.")
    sub = parser.add_subparsers(dest="command", required=True)
    t = sub.add_parser("train")
    t.add_argument("config")
    t.add_argument("--out", required=True)
    t.add_argument("--steps", type=int)
    t.add_argument("--deals", type=int)
    t.add_argument("--seed", type=int)
    t.add_argument("--resume", action="store_true", help="go on with a stopped run in the folder")
    p = sub.add_parser("predict")
    p.add_argument("weights", help="the weights of a run, or a config of form 'rows' for the released network")
    p.add_argument("deals")
    p.add_argument("count", type=int)
    p.add_argument("file")
    p.add_argument("--over", type=float, default=1.0, help="divide the logits by this number")
    k = sub.add_parser("pack", help="8 bits a weight, for the app")
    k.add_argument("weights")
    k.add_argument("file")
    args = parser.parse_args(argv)
    if args.command == "train":
        summary = train(load_config(args.config), Path(args.out), args.steps, args.deals, args.seed, args.resume)
        print(json.dumps({**summary, "held": summary["held"][-1:]}, indent=2))
        return 0
    if args.command == "pack":
        tensors, meta = W.read(args.weights)
        W.write(args.file, pack(tensors), {**meta, "packed": "8 bits"})
        print(f"{Path(args.weights).stat().st_size} -> {Path(args.file).stat().st_size} bytes")
        return 0
    if args.weights.endswith(".toml"):
        cfg = load_config(args.weights)
        net = build(cfg)
    else:
        net, cfg = load(args.weights)
    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    n = predict(net, observer_of(ROOT / cfg["run"]["model"]), D.read_deals(args.deals, args.count), args.file, device, over=args.over)
    print(f"{n} decisions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
