"""What a coach's stop is worth, measured on a decision record (spec 026, criteria 1 and 2).

The record is the file that `signals.py --record` writes: every decision of held-out self-play
with Q and the policy of all 160 slots, and playouts of some decisions. The *choice* at a
decision is the network's most likely legal action. The *gap* of another action is Q(choice)
minus Q(action), in relative points. An action is *rare* when the network gives it under 1%.
The *loss* of an action is what it costs against the choice when both are played out.

Four results:

1. `rare`: the loss of rare actions, per phase.
2. `by_gap`: the loss of the other actions, per band of the gap.
3. `stops`: how often a coach would stop the stand-in learner (`rule-v0` at seat 0) per deal,
   for three rules and three thresholds; in brackets in the spec: the stops in card play.
4. `card_play`: new playouts in card play. Four groups of decisions, GROUPS, each with a move
   that is rare or not and whose gap is under or over a border. The choice and the move are
   played out equally often. A group *passes* when its mean loss is above 3 points and the
   interval is above 0: the coach may stop such moves in card play.

The playouts draw the network's later moves from its policy, as `signals.py` does. The coach
itself names the most likely move (T = 0).

Every interval is a 95% bootstrap that resamples whole decisions.

Run (cmd, from src\\train, venv active):

    python -m tarok_train.coach_rates --record runs\\signals-tarok-c1\\decisions.npz --weights ..\\..\\models\\tarok-c1\\model.safetensors --out ..\\..\\models\\tarok-c1\\coach.json --device cuda

The record may come from an older engine. Its deals are played again on the installed one, and
the script stops if the network's policy at one replayed decision is not the recorded one.
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import numpy as np

from . import contract as C
from .signals import KINDS, bootstrap, unit_sums

POINTS = 50.0
RARE = 0.01
PHASES = C.PHASES[:-1]
PLAY = C.PHASES.index("play")
GAP_BANDS = ((-np.inf, 0.0), (0.0, 3.0), (3.0, 6.0), (6.0, 9.0), (9.0, 13.0), (13.0, 22.0), (22.0, np.inf))
THRESHOLDS = (13.0, 9.0, 6.0)  # D308: blago, srednje, strogo
# name: (the move is rare, the least gap, the gap it stays under)
GROUPS = {
    "under 1%, gap under 9": (True, -np.inf, 9.0),
    "under 1%, gap 9 or more": (True, 9.0, np.inf),
    "1% or more, gap 6 to 9": (False, 6.0, 9.0),
    "1% or more, gap 9 or more": (False, 9.0, np.inf),
}
PASS_LOSS = 3.0  # criterion 2
RESAMPLES = 4000
SEED = 26


class Record:
    """A decision record's arrays. n decisions: q (points), policy, legal (n, 160), and the columns."""

    def __init__(self, data):
        self.q = data["full_q"].astype(np.float64) * POINTS
        self.policy = data["full_policy"].astype(np.float64)
        self.legal = np.unpackbits(data["full_legal"], axis=1)[:, : C.N_ACTIONS].astype(bool)
        names = ("deal", "chunk", "table", "step", "seat", "phase", "n_legal", "action", *(f"{k}_a" for k in KINDS))
        self.column = {name: data[f"decision_{name}"] for name in names}
        self.picks = data["picks"]
        self.playouts = data["playouts"]  # (picks, kinds, playouts), relative points
        rows = np.arange(len(self.q))
        if not self.legal[rows, self.column["action"]].all() or (self.legal.sum(1) != self.column["n_legal"]).any():
            raise ValueError("the record's legal sets do not fit its actions")
        self.choice = np.where(self.legal, self.policy, -1.0).argmax(axis=1)
        self.gap = self.q[rows, self.choice][:, None] - self.q  # (n, 160)
        self.deals = len(np.unique(self.column["deal"]))

    def __len__(self):
        return len(self.q)


def loss_ci(loss, decision) -> dict:
    """The mean loss with its interval over resampled decisions."""
    loss = np.asarray(loss, dtype=np.float64)
    if not len(loss):
        return {"loss": None, "low": None, "high": None, "pairs": 0, "decisions": 0}
    sums = unit_sums(decision, loss, np.ones(len(loss)))
    mean, low, high = bootstrap(sums, lambda t: t[..., 0] / t[..., 1], RESAMPLES, SEED)
    return {"loss": mean, "low": low, "high": high, "pairs": len(loss), "decisions": len(sums)}


def pairs(record: Record) -> dict:
    """The record's playouts as pairs (the choice, another action): one row per pair.

    A pick forced up to four actions, some of them the same. Only picks that forced the choice
    give pairs. An action forced twice counts once, by its first set of playouts."""
    rows = []
    for i, k in enumerate(record.picks):
        forced = [int(record.column[f"{kind}_a"][k]) for kind in KINDS]
        choice = int(record.choice[k])
        if choice not in forced:
            continue
        base = record.playouts[i, forced.index(choice)].mean()
        for action in dict.fromkeys(a for a in forced if a >= 0 and a != choice):
            loss = base - record.playouts[i, forced.index(action)].mean()
            rows.append((k, record.column["phase"][k], record.policy[k, action], record.gap[k, action], loss))
    names = ("decision", "phase", "policy", "gap", "loss")
    return dict(zip(names, np.array(rows, dtype=np.float64).T))


def loss_tables(record: Record) -> dict:
    p = pairs(record)
    rare = p["policy"] < RARE
    by_phase = {
        name: loss_ci(p["loss"][m], p["decision"][m])
        for i, name in enumerate(PHASES)
        for m in [rare & (p["phase"] == i)]
    }
    by_gap = [
        {"from": low if np.isfinite(low) else None, "to": high if np.isfinite(high) else None, **loss_ci(p["loss"][m], p["decision"][m])}
        for low, high in GAP_BANDS
        for m in [~rare & (p["gap"] >= low) & (p["gap"] < high)]
    ]
    return {"rare": by_phase, "by_gap": by_gap, "pairs": len(p["loss"]), "decisions": len(np.unique(p["decision"]))}


def stops_per_deal(record: Record) -> list:
    """How often each rule would stop the rule bot at seat 0, per deal: in all and in card play."""
    rows = np.arange(len(record))
    learner = record.column["rule_a"]
    seat0 = (record.column["seat"] == 0) & (record.column["n_legal"] > 1) & (learner != record.choice)
    rare = record.policy[rows, learner] < RARE
    gap = record.gap[rows, learner]
    play = record.column["phase"] == PLAY
    out = []
    for name, flag in (
        ("gap, or under 1%", rare),
        ("gap, or under 1% outside card play", rare & ~play),
        ("gap alone", np.zeros_like(rare)),
    ):
        for threshold in THRESHOLDS:
            stop = seat0 & (flag | (gap >= threshold))
            out.append(
                {
                    "rule": name,
                    "threshold": threshold,
                    "stops": float(stop.sum() / record.deals),
                    "card_play": float((stop & play).sum() / record.deals),
                }
            )
    return out


# ---- the new playouts in card play ----


def in_group(record: Record, group: str, rows=None) -> np.ndarray:
    """(n, 160) bool: the legal actions of card-play decisions that fall in the group."""
    rare, low, high = GROUPS[group]
    rows = np.arange(len(record)) if rows is None else rows
    ok = record.legal[rows] & ((record.policy[rows] < RARE) == rare)
    ok &= (record.gap[rows] >= low) & (record.gap[rows] < high)
    ok[np.arange(len(rows)), record.choice[rows]] = False
    ok[record.column["phase"][rows] != PLAY] = False
    return ok


def pick_moves(record: Record, per_group: int, seed: int = SEED) -> dict:
    """group -> (decisions, moves): up to `per_group` decisions, one random move of the group in each.

    At most one decision per deal over all groups: one table of the replay holds one decision.
    The group with the fewest deals picks first."""
    rng = np.random.default_rng(seed)
    able = {group: in_group(record, group) for group in GROUPS}
    deal = record.column["deal"]
    order = sorted(GROUPS, key=lambda group: len(np.unique(deal[able[group].any(axis=1)])))
    used, out = set(), {}
    for group in order:
        decisions, moves = [], []
        for k in rng.permutation(np.flatnonzero(able[group].any(axis=1))):
            if len(decisions) == per_group:
                break
            if int(deal[k]) in used:
                continue
            used.add(int(deal[k]))
            decisions.append(int(k))
            moves.append(int(rng.choice(np.flatnonzero(able[group][k]))))
        out[group] = (np.array(decisions, dtype=np.int64), np.array(moves, dtype=np.int64))
    return out


def play_moves(net, cfg: dict, engine_env, record: Record, base_seed: int, decisions, moves, playouts: int, device, threads: int):
    """(choice, move) playout means per decision, in points, each (len(decisions), playouts).

    The deals are played again from the recorded actions (chunk c has the seed base_seed + c).
    Raises when a replayed decision's policy is not the recorded one."""
    import torch

    from .signals import first_outputs, fork, play_out, replay

    col = record.column
    chunk = col["chunk"][decisions]
    values = np.full((2, len(decisions), playouts), np.nan)
    for c in np.unique(chunk):
        mine = np.flatnonzero(chunk == c)
        rows = np.flatnonzero(col["chunk"] == c)
        n = int(col["table"][rows].max()) + 1
        order = rows[np.lexsort((col["step"][rows], col["table"][rows]))]
        actions = [col["action"][order[col["table"][order] == t]].tolist() for t in range(n)]
        tables = col["table"][decisions[mine]]
        stop_at = np.zeros(n, dtype=np.int64)
        stop_at[tables] = col["step"][decisions[mine]]
        seed = base_seed + int(c)
        env0 = replay(engine_env, seed, n, threads, actions, stop_at)
        _, _, out = first_outputs(env0, net, cfg, device)
        policy = torch.softmax(out.logits.float(), dim=-1).cpu().numpy()[tables].astype(np.float64)
        off = np.abs(policy - record.policy[decisions[mine]]).max()
        if off > 2e-3:  # the record holds 16-bit floats
            raise RuntimeError(f"chunk {c}: a replayed decision has another policy than the record (by {off:.3g})")
        saved = env0.get_state()
        deciding = env0.observe()["seat"].copy()
        active = np.zeros(n, dtype=bool)
        active[tables] = True
        for which, forced_at in enumerate((record.choice[decisions[mine]], moves[mine])):
            forced = np.zeros(n, dtype=np.int64)
            forced[tables] = forced_at
            for r in range(playouts):
                env = fork(engine_env, saved, n, seed, threads)
                play_seed = int(np.random.SeedSequence([SEED, int(c), which, r]).generate_state(1)[0])
                reward, _ = play_out(env, net, cfg, device, forced, active, deciding, play_seed)
                values[which, mine, r] = reward[tables]
    if np.isnan(values).any():
        raise RuntimeError("a playout gave no reward")
    return values


def passes(row: dict) -> bool:
    """Criterion 2: the mean loss is above 3 points and the interval above 0."""
    return row["loss"] is not None and row["loss"] > PASS_LOSS and row["low"] > 0.0


def group_rows(record: Record, picked: dict, values: dict) -> dict:
    out = {}
    for group, (decisions, moves) in picked.items():
        choice, move = values[group]
        row = loss_ci(choice.mean(axis=1) - move.mean(axis=1), decisions)
        row["mean_gap"] = float(record.gap[decisions, moves].mean()) if len(decisions) else None
        row["passes"] = passes(row)
        out[group] = row
    return out


def main(argv=None) -> int:
    import torch

    from . import env as engine_env
    from .signals import release_facts, sha256
    from .weights import load_network

    parser = argparse.ArgumentParser(description="Coach rates from a decision record (spec 026, criteria 1 and 2).")
    parser.add_argument("--record", required=True)
    parser.add_argument("--weights", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--device", default="cpu")
    parser.add_argument("--threads", type=int, default=6)
    parser.add_argument("--per-group", type=int, default=400)
    parser.add_argument("--playouts", type=int, default=32)
    parser.add_argument("--base-seed", type=int, default=24000, help="the record's seed base (signals.py's --seed)")
    args = parser.parse_args(argv)
    record = Record(np.load(args.record))
    net, meta = load_network(Path(args.weights))
    net = net.to(args.device).eval()
    cfg = {}

    def played(decisions, moves, playouts):
        return play_moves(
            net, cfg, engine_env, record, args.base_seed, decisions, moves, playouts, torch.device(args.device), args.threads
        )

    picked = pick_moves(record, args.per_group)
    all_decisions = np.concatenate([d for d, _ in picked.values()])
    all_moves = np.concatenate([m for _, m in picked.values()])
    few = np.linspace(0, len(all_decisions) - 1, 20).astype(int)
    started = time.perf_counter()
    played(all_decisions[few], all_moves[few], args.playouts)
    print(f"20 decisions took {time.perf_counter() - started:.0f} s", flush=True)
    started = time.perf_counter()
    values = played(all_decisions, all_moves, args.playouts)
    seconds = time.perf_counter() - started
    split = np.cumsum([len(d) for d, _ in picked.values()])[:-1]
    by_group = {g: (a, b) for g, a, b in zip(picked, np.split(values[0], split), np.split(values[1], split))}
    result = {
        "spec": "026, criteria 1 and 2",
        "record": Path(args.record).parent.name,
        "weights_sha256": sha256(Path(args.weights)),
        "engine_of_the_weights": str(meta.get("engine_version")),
        "engine_of_the_playouts": engine_env.tarok_env.ENGINE_VERSION,
        "deals": record.deals,
        "decisions": len(record),
        "playouts_per_action": args.playouts,
        "loss": loss_tables(record),
        "stops_per_deal": stops_per_deal(record),
        "card_play": group_rows(record, picked, by_group),
        "pass_rule": f"mean loss above {PASS_LOSS:g} points and the interval above 0",
    }
    Path(args.out).write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(all_decisions)} decisions in {seconds:.0f} s")
    print(json.dumps(result["card_play"], indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
