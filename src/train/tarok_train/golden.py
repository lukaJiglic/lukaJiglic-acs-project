"""Golden states and PyTorch's outputs on them (spec 020, criteria 16 to 23).

Run (cmd, from the repo root, venv active):

    python -m tarok_train.golden --checkpoint src\\train\\runs\\<run>\\checkpoint-006000.pt --states 10000 --out <folder>
    python -m tarok_train.golden --random transformer --network-seed 1 --states 1000 --out <folder>
    python -m tarok_train.golden --weights models\\tarok-c1\\model.safetensors --states 1000 --out <folder>

The states (criterion 16): seeded games of the current engine on the Default preset. At
decision d of game g the action is `choose`: number splitmix64(seed + g * 2^20 + d) mod
(count) of the legal slots, in slot order. In odd-numbered games the bid slots keep only
pass, tri, dve and ena (slots 0, 2, 3, 4) whenever one of them is legal: uniform choices
on flow C almost always end in klop or a high contract, and the king call, the talon and
the discard would not come up. The same function runs on the other sides (criterion 30). Every decision
of every game is a candidate; a seeded draw takes the states, first up to 20 per phase
(bidding, contract choice, king call, talon pick, discard, announcements, play), then the
rest from all that are left. Three synthetic states follow: one legal action, 128 tokens,
every token field at its highest value.

The folder gets:
- `golden.safetensors`: the inputs (tokens I16 (N, 128, 5), n_tokens I32 (N,), state F32
  (N, 1382), mask U8 (N, 160)) and PyTorch's outputs in f32 on the CPU: `ref32.*` with the
  weights as they are, `ref16.*` with the weights rounded to f16 (criteria 19 to 21).
  Outputs: logits (N, 160), q (N, 160), value (N, 10), partner (N, 4), cards (N, 216).
- With --checkpoint or --random: `model-f32.safetensors` and `model-f16.safetensors`,
  the weight files the Rust side compares (`cargo run --release --bin net_golden`).

The transformer's reference is `forward_prefix`, the MLP's `forward`.
"""

from __future__ import annotations

import argparse
import hashlib
import sys
from pathlib import Path

import numpy as np
import torch

from . import contract as C
from . import weights as W

MASK64 = (1 << 64) - 1
DRAWN_PHASES = C.PHASES[:-1]  # every phase but "over"
PER_PHASE = 20


def splitmix64(z: int) -> int:
    z = (z + 0x9E3779B97F4A7C15) & MASK64
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK64
    return z ^ (z >> 31)


BID_SLOTS = range(*(lambda first, count: (first, first + count))(*C.ACTION_GROUPS["BID"]))
LOW_BIDS = (0, 2, 3, 4)  # pass, tri, dve, ena: contracts with a king call and a talon


def choose(seed: int, game: int, decision: int, legal) -> int:
    """Criterion 16's action function: a legal slot, from the seed, the game and the decision."""
    legal = [int(s) for s in legal]
    if game % 2 == 1 and any(s in LOW_BIDS for s in legal):
        legal = [s for s in legal if s in LOW_BIDS or s not in BID_SLOTS]
    return legal[splitmix64((seed + (game << 20) + decision) & MASK64) % len(legal)]


def candidates(seed: int, games: int, threads: int = 6) -> dict:
    """Every decision of `games` seeded games (the first deal of each table), as arrays."""
    from .env import EngineEnv

    env = EngineEnv(games, seed, threads)
    rows = {"tokens": [], "n_tokens": [], "state": [], "mask": []}
    open_tables = np.ones(games, dtype=bool)
    decision = np.zeros(games, dtype=np.int64)
    while open_tables.any():
        obs = env.observe()
        idx = np.flatnonzero(open_tables)
        rows["tokens"].append(obs["tokens"][idx].astype(np.int16))
        rows["n_tokens"].append(obs["n_tokens"][idx].astype(np.int32))
        rows["state"].append(obs["state"][idx].astype(np.float32))
        rows["mask"].append(obs["mask"][idx].astype(np.uint8))
        action = np.zeros(games, dtype=np.int64)
        for t in idx:
            action[t] = choose(seed, int(t), int(decision[t]), np.flatnonzero(obs["mask"][t]))
        decision[idx] += 1
        done, _, _ = env.step(action, hold=~open_tables)
        open_tables &= ~done
    return {k: np.concatenate(v) for k, v in rows.items()}


def phase_of(state: np.ndarray) -> np.ndarray:
    start, width = C.PHASE_BLOCK
    return state[:, start : start + width].argmax(axis=1)


def draw(pool: dict, n: int, seed: int) -> tuple:
    """n states from the pool: first up to PER_PHASE per phase, then the rest; seeded."""
    rng = np.random.default_rng(seed)
    phases = phase_of(pool["state"])
    chosen = []
    for p, _ in enumerate(DRAWN_PHASES):
        where = np.flatnonzero(phases == p)
        take = min(PER_PHASE, len(where), n)
        chosen.extend(rng.choice(where, size=take, replace=False).tolist())
    rest = np.setdiff1d(np.arange(len(phases)), np.array(chosen, dtype=np.int64))
    more = max(0, n - len(chosen))
    if more > len(rest):
        raise ValueError(f"the pool holds {len(phases)} states; {n} were asked for: play more games")
    chosen.extend(rng.choice(rest, size=more, replace=False).tolist())
    chosen = np.array(sorted(chosen[:n]), dtype=np.int64)
    counts = {name: int((phases[chosen] == p).sum()) for p, name in enumerate(DRAWN_PHASES)}
    return {k: v[chosen] for k, v in pool.items()}, counts


def synthetic(seed: int, base: dict) -> dict:
    """Criterion 16's added states: one legal action; 128 tokens; every field at its highest value."""
    rng = np.random.default_rng(seed + 1)
    i = int(np.flatnonzero(base["mask"].sum(axis=1) > 1)[0])
    tokens = np.repeat(base["tokens"][i : i + 1], 3, axis=0).copy()
    n_tokens = np.repeat(base["n_tokens"][i : i + 1], 3, axis=0).copy()
    state = np.repeat(base["state"][i : i + 1], 3, axis=0).copy()
    mask = np.repeat(base["mask"][i : i + 1], 3, axis=0).copy()
    # 0: one legal action, the lowest legal slot of the real state.
    only = int(np.flatnonzero(mask[0])[0])
    mask[0] = 0
    mask[0, only] = 1
    # 1: 128 tokens, each field drawn inside its range.
    for f, size in enumerate(C.TOKEN_FIELD_SIZES):
        tokens[1, :, f] = rng.integers(0, size, size=C.MAX_TOKENS)
    n_tokens[1] = C.MAX_TOKENS
    # 2: 128 tokens with every field at its highest value.
    tokens[2] = np.array([size - 1 for size in C.TOKEN_FIELD_SIZES], dtype=np.int16)[None, :]
    n_tokens[2] = C.MAX_TOKENS
    return {"tokens": tokens, "n_tokens": n_tokens, "state": state, "mask": mask}


def states(n: int, seed: int, threads: int = 6) -> tuple:
    """(n drawn states plus three synthetic ones, the count per phase of the drawn ones)."""
    games = max(64, n // 25)
    while True:
        pool = candidates(seed, games, threads)
        try:
            drawn, counts = draw(pool, n, seed)
            break
        except ValueError:
            games *= 2
    extra = synthetic(seed, drawn)
    return {k: np.concatenate([drawn[k], extra[k]]) for k in drawn}, counts


@torch.no_grad()
def outputs(net, kind: str, inputs: dict, batch: int = 256) -> dict:
    """PyTorch's outputs in f32 on the CPU: forward_prefix for the transformer, forward for the MLP."""
    net = net.float().cpu().eval()
    out = {name: [] for name in ("logits", "q", "value", "partner", "cards")}
    n = len(inputs["n_tokens"])
    for start in range(0, n, batch):
        sl = slice(start, start + batch)
        state = torch.from_numpy(inputs["state"][sl])
        mask = torch.from_numpy(inputs["mask"][sl].astype(bool))
        if kind == "transformer":
            tokens = torch.from_numpy(inputs["tokens"][sl].astype(np.int64))
            length = torch.from_numpy(inputs["n_tokens"][sl].astype(np.int64))
            o = net.forward_prefix(tokens, length, state, mask)
        else:
            o = net(state, mask)
        out["logits"].append(o.logits.numpy())
        out["q"].append(o.q.numpy())
        out["value"].append(o.value.numpy())
        out["partner"].append(o.partner.numpy())
        out["cards"].append(o.cards.reshape(o.cards.shape[0], -1).numpy())
    return {k: np.concatenate(v).astype(np.float32) for k, v in out.items()}


def write_golden(path, inputs: dict, ref32: dict, ref16: dict, meta: dict) -> None:
    tensors = {
        "tokens": inputs["tokens"].astype(np.int16),
        "n_tokens": inputs["n_tokens"].astype(np.int32),
        "state": inputs["state"].astype(np.float32),
        "mask": inputs["mask"].astype(np.uint8),
    }
    tensors.update({f"ref32.{k}": v for k, v in ref32.items()})
    tensors.update({f"ref16.{k}": v for k, v in ref16.items()})
    W.write(path, tensors, meta)


def sha256(path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def make(net, kind: str, sizes: dict, out: Path, n_states: int, state_seed: int, meta_extra: dict, threads: int = 6, limits: str = "strict") -> dict:
    """Writes model-f32, model-f16 and golden.safetensors into `out`; returns a short report.

    `limits` goes into the golden file's metadata and tells `net_golden` which limits apply
    (D186): "strict" for a seeded random network, "release" for a trained one."""
    if limits not in ("strict", "release"):
        raise ValueError(f"limits must be strict or release, not {limits!r}")
    out.mkdir(parents=True, exist_ok=True)
    meta = W.metadata_for(kind, sizes, meta_extra["engine_version"], meta_extra["updates"], meta_extra["checkpoint_sha256"])
    W.write(out / "model-f32.safetensors", W.state_dict_arrays(net, np.float32), meta)
    W.write(out / "model-f16.safetensors", W.state_dict_arrays(net, np.float16), meta)
    inputs, counts = states(n_states, state_seed, threads)
    ref32 = outputs(net, kind, inputs)
    ref16 = outputs(W.rounded_to_f16(net), kind, inputs)
    report = {
        "kind": kind,
        "states": n_states,
        "synthetic": 3,
        "state_seed": state_seed,
        "per_phase": counts,
        "longest_tokens": int(inputs["n_tokens"][:n_states].max()),
        "limits": limits,
    }
    golden_meta = {"format": "tarok-golden", "kind": kind, "limits": limits, "state_seed": str(state_seed), "states": str(n_states), "synthetic": "3"}
    golden_meta.update({f"phase.{k}": str(v) for k, v in counts.items()})
    write_golden(out / "golden.safetensors", inputs, ref32, ref16, golden_meta)
    return report


def arrays_bytes(tokens, n_tokens, state, mask) -> bytes:
    """One decision's encoding arrays as bytes, for criterion 30's SHA-256: the 640 token
    values as int16, the token count as uint32, the 1,382 state features as float32 and
    the 160 mask entries as uint8, all little-endian, in that order."""
    return (
        np.asarray(tokens, dtype="<i2").tobytes()
        + np.uint32(n_tokens).astype("<u4").tobytes()
        + np.asarray(state, dtype="<f4").tobytes()
        + np.asarray(mask, dtype=np.uint8).tobytes()
    )


def games(seed: int, n: int, threads: int = 6) -> list:
    """Criterion 30: n seeded games (the first deal of n tables of base seed `seed`), actions
    by `choose`. Per game: the deal's seed and dealer, the slots, the game record JSON, the
    four entries, and one SHA-256 over the encoding arrays of every decision in order."""
    import tarok_env

    from .env import EngineEnv

    env = EngineEnv(n, seed, threads)
    slots = [[] for _ in range(n)]
    digests = [hashlib.sha256() for _ in range(n)]
    entries = [None] * n
    open_tables = np.ones(n, dtype=bool)
    while open_tables.any():
        obs = env.observe()
        action = np.zeros(n, dtype=np.int64)
        for t in np.flatnonzero(open_tables):
            digests[t].update(arrays_bytes(obs["tokens"][t], obs["n_tokens"][t], obs["state"][t], obs["mask"][t]))
            action[t] = choose(seed, int(t), len(slots[t]), np.flatnonzero(obs["mask"][t]))
            slots[t].append(int(action[t]))
        done, _, _ = env.step(action, hold=~open_tables)
        ended = done & open_tables
        for t in np.flatnonzero(ended):
            entries[t] = [int(e) for e in env.entries[t]]
        open_tables &= ~done
    out = []
    for t in range(n):
        deal_seed = int(tarok_env.deal_seed(seed, t, 0, 0))
        dealer = int(tarok_env.first_dealer(t, 0))
        out.append(
            {
                "game": t,
                "deal_seed": str(deal_seed),
                "dealer": dealer,
                "slots": slots[t],
                "record": tarok_env.record_json(deal_seed, dealer, slots[t]),
                "entries": entries[t],
                "arrays_sha256": digests[t].hexdigest(),
            }
        )
    return out


def random_network(kind: str, seed: int):
    """A seeded random network of full size (criterion 23), as the configs of spec 012 have it."""
    sizes = {"width": 256, "layers": 4, "heads": 4, "feed_forward": 1024} if kind == "transformer" else {"mlp_hidden": [512, 512, 256]}
    torch.manual_seed(seed)
    return W.network_from_sizes(kind, sizes).eval(), sizes


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Golden states and PyTorch's outputs (spec 020).")
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--checkpoint", help="a checkpoint of tarok_train.train")
    source.add_argument("--random", choices=("transformer", "mlp"), help="a seeded random network of full size")
    source.add_argument("--weights", help="a released weight file (criterion 23: every file under models/)")
    parser.add_argument("--network-seed", type=int, default=1, help="seed of the random network")
    parser.add_argument("--states", type=int, default=1000)
    parser.add_argument("--state-seed", type=int, default=20_020)
    parser.add_argument("--threads", type=int, default=6)
    parser.add_argument("--out", required=True, help="a folder")
    parser.add_argument("--games", type=int, default=0, help="criterion 30: also write games.json with this many seeded games")
    args = parser.parse_args(argv)
    if args.checkpoint:
        from .evaluate import load_checkpoint, load_network

        data = load_checkpoint(Path(args.checkpoint), "the checkpoint")
        if data is None:
            return 2
        kind = data["network"]
        net = load_network(data, "cpu")
        sizes = W.sizes_of(data["config"]["model"], kind)
        extra = {"engine_version": data.get("engine_version"), "updates": data["updates"], "checkpoint_sha256": sha256(args.checkpoint)}
    elif args.weights:
        net, meta = W.load_network(args.weights)
        kind, sizes = W.sizes_from_metadata(meta)
        extra = {"engine_version": meta["engine_version"], "updates": int(meta["updates"]), "checkpoint_sha256": meta["checkpoint_sha256"]}
    else:
        kind = args.random
        net, sizes = random_network(kind, args.network_seed)
        extra = {"engine_version": "random", "updates": 0, "checkpoint_sha256": "0" * 64}
    # D186: a seeded random network gets the strict limits, a trained one the release limits.
    limits = "strict" if args.random else "release"
    report = make(net, kind, sizes, Path(args.out), args.states, args.state_seed, extra, args.threads, limits)
    if args.games:
        import json

        payload = {"seed": args.state_seed, "games": games(args.state_seed, args.games, args.threads)}
        (Path(args.out) / "games.json").write_text(json.dumps(payload), encoding="utf-8")
        report["games"] = args.games
    print(report)
    return 0


if __name__ == "__main__":
    sys.exit(main())
