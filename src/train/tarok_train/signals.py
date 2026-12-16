"""The network's signals measured (spec 024): G8, G9, G10, a playout check of Q, thresholds.

From src/train with the venv active:

    python -m tarok_train.signals --weights ..\\..\\models\\tarok-c1\\model.safetensors --out ..\\..\\models\\tarok-c1\\signals.json --device cuda

What it does, in the order of the spec's criteria:

1. Plays `deals` held-out self-play deals (seed base 24000) with the network sampling from
   its policy at all four seats. Each environment of `tables` tables plays the first deal of
   every table; a table whose deal has ended is held. At every decision it keeps the heads'
   outputs and, at the end of the deal, the labels. At seat 0 it also asks the stand-in
   learners (the rule bot `rule-v0`, then random legal play) what they would do; that is
   recorded, not played.
2. G8: the partner head before the called king falls (reading 4), per role.
3. G9: the card-location head's Brier score over the possible places against a uniform guess.
4. G10: Q of the action taken against the realised reward; the value head and its parts.
5. The playout check: `decisions` sampled decisions are forked. The saved state of the
   environment at that decision is restored into new environments of the same size and seed
   (`get_state`/`set_state`); the best, second and one other action by Q are forced and the
   deal is played out `playouts` times each by the network, with a new actor per copy (the
   acting cache is keyed by the deal counter, which a fork keeps).
6. The Q gaps of the learners and of the network itself, and a proposal of the coach and
   grade thresholds (D93, D95). The user decides them.

Units: relative points = reward x 50 (encoding.md section 8; spec 024 reading 3).
Intervals: 95%, bootstrap over deals (reading 5).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import sys
import time
import warnings
import zlib
from dataclasses import asdict, dataclass
from pathlib import Path

import numpy as np
import torch

from . import contract as C
from .model import Actor
from .ppo import phase_of, possible_partners, possible_places

POINTS = 50.0  # relative points per reward unit
KING_CALL = C.PHASES.index("king call")
ROLE_INDEX = {name: i for i, name in enumerate(C.ROLES)}
KINDS = ("best", "second", "other", "rule")  # the actions forced in the playout check
# Bins of the network's own probability of the forced action (review of spec 024, point 2c).
PROBABILITY_BINS = (0.0, 0.01, 0.05, 0.2, 0.5, 1.0000001)
# The acting settings of the released run's config (full-c-transformer.toml); speed only.
ACT_CFG = {"act_bucket_tokens": 8, "cache_initial_tokens": 32}

VERDICT_LIMIT = 5.0
VERDICT_MIN_CORRELATION = 0.5
VERDICT_RULE = (
    "'Q follows the playouts' if the 95% interval of the mean error (Q minus the playout mean, "
    "relative points) lies within -5 and +5 and the correlation is at least 0.5; else "
    "'Q does not follow the playouts'. The correlation is that of Q with the playout mean for "
    "the best action, and that of the gap (Q of the best minus Q of this action) with the same "
    "gap in the playout means for the second, the other and the rule bot's action."
)
COACH_RATES = (("blago", 0.5), ("srednje", 1.0), ("strogo", 2.0))  # firings per deal, Claude's choice
GRADE_PERCENTILES = (50.0, 75.0, 90.0, 97.5)  # of the learner's gaps where it differs
GRADE_NAMES = ("best", "good", "inaccuracy", "mistake", "blunder")


@dataclass
class Settings:
    deals: int = 5000
    tables: int = 500
    seed: int = 24000
    decisions: int = 1000
    playouts: int = 32
    threads: int = 8
    resamples: int = 2000


# --------------------------------------------------------------------------
# Statistics (criterion 21)
# --------------------------------------------------------------------------


def bootstrap(sums, stat, resamples: int, seed: int) -> tuple:
    """(point, low, high): `stat` of the summed rows, with a 95% percentile interval over
    resampled rows. One row per unit (a deal). `stat` takes totals of shape (..., k)."""
    sums = np.asarray(sums, dtype=np.float64)
    if len(sums) == 0:
        return (math.nan, math.nan, math.nan)
    with np.errstate(divide="ignore", invalid="ignore"):
        point = float(stat(sums.sum(axis=0)))
        rng = np.random.default_rng(seed)
        n = len(sums)
        values = []
        for start in range(0, resamples, 250):
            b = min(250, resamples - start)
            counts = rng.multinomial(n, np.full(n, 1.0 / n), size=b).astype(np.float64)
            values.append(stat(counts @ sums))
        values = np.concatenate(values)
        values = values[np.isfinite(values)]
    if len(values) == 0:
        return (point, math.nan, math.nan)
    lo, hi = np.percentile(values, [2.5, 97.5])
    return (point, float(lo), float(hi))


def unit_sums(units, *columns) -> np.ndarray:
    """Per-unit sums of each column: (units, columns)."""
    units = np.asarray(units)
    if len(units) == 0:
        return np.zeros((0, len(columns)))
    _, inv = np.unique(units, return_inverse=True)
    k = int(inv.max()) + 1
    return np.stack([np.bincount(inv, weights=np.asarray(c, dtype=np.float64), minlength=k) for c in columns], axis=1)


def _ratio(t):
    return t[..., 0] / t[..., 1]


def _correlation(t):
    n, sx, sy, sxx, syy, sxy = (t[..., i] for i in range(6))
    cov = sxy / n - sx * sy / n**2
    vx = sxx / n - (sx / n) ** 2
    vy = syy / n - (sy / n) ** 2
    return cov / np.sqrt(vx * vy)


def interval(point_lo_hi) -> dict:
    p, lo, hi = point_lo_hi
    return {"value": p, "low": lo, "high": hi}


def mean_ci(values, units, settings: Settings) -> dict:
    values = np.asarray(values, dtype=np.float64)
    out = interval(bootstrap(unit_sums(units, values, np.ones_like(values)), _ratio, settings.resamples, settings.seed))
    out["n"] = int(len(values))
    return out


def corr_ci(x, y, units, settings: Settings) -> dict:
    x, y = np.asarray(x, dtype=np.float64), np.asarray(y, dtype=np.float64)
    sums = unit_sums(units, np.ones_like(x), x, y, x * x, y * y, x * y)
    return interval(bootstrap(sums, _correlation, settings.resamples, settings.seed))


def error_stats(x, y, units, settings: Settings) -> dict:
    """Mean error x - y (bias), mean absolute error and correlation, each with its interval."""
    x, y = np.asarray(x, dtype=np.float64), np.asarray(y, dtype=np.float64)
    return {
        "n": int(len(x)),
        "bias": mean_ci(x - y, units, settings),
        "mae": mean_ci(np.abs(x - y), units, settings),
        "correlation": corr_ci(x, y, units, settings),
    }


def card_scores(probs, possible, target, unseen) -> dict:
    """Brier scores of the card-location head per decision, summed over its unseen cards.

    probs, possible (B, 54, 4); target, unseen (B, 54). The head's distribution is
    renormalised over the possible places; a card whose true place is not among them counts
    with the head's full distribution (spec 024, criterion 6). The uniform guess spreads
    over the possible places. Also the top-class probability and hit of every unseen card
    (for the calibration error of criterion 7)."""
    onehot = torch.nn.functional.one_hot(target, C.CARD_LOCATION_CLASSES).to(probs.dtype)
    inside = possible.gather(-1, target[..., None]).squeeze(-1)
    masked = probs * possible
    total = masked.sum(-1, keepdim=True)
    renorm = torch.where(total > 0, masked / total.clamp_min(1e-30), probs)
    head_p = torch.where(inside[..., None], renorm, probs)
    uniform_p = possible.to(probs.dtype) / possible.sum(-1, keepdim=True).clamp_min(1)
    u = unseen.to(probs.dtype)
    conf, arg = head_p.max(-1)
    return {
        "head": (((head_p - onehot) ** 2).sum(-1) * u).sum(-1),
        "uniform": (((uniform_p - onehot) ** 2).sum(-1) * u).sum(-1),
        "cards": u.sum(-1),
        "outside": ((~inside) & unseen).sum(-1),
        "conf": conf[unseen],
        "hit": (arg == target)[unseen],
    }


def calibration_from_sums(n, sum_conf, sum_hit) -> tuple:
    """(reliability table, expected calibration error) from per-bin counts and sums."""
    n = np.asarray(n, dtype=np.float64)
    total = n.sum()
    rows, ece = [], 0.0
    bins = len(n)
    for b in range(bins):
        row = {"bin": [b / bins, (b + 1) / bins], "n": int(n[b])}
        if n[b]:
            row["predicted"] = float(sum_conf[b] / n[b])
            row["observed"] = float(sum_hit[b] / n[b])
            ece += n[b] / total * abs(row["predicted"] - row["observed"])
        rows.append(row)
    return rows, float(ece)


def calibration_bins(conf, hit, bins: int = 10) -> tuple:
    conf = np.asarray(conf, dtype=np.float64)
    hit = np.asarray(hit, dtype=np.float64)
    index = np.minimum((conf * bins).astype(np.int64), bins - 1)
    n = np.bincount(index, minlength=bins)
    return calibration_from_sums(n, np.bincount(index, conf, bins), np.bincount(index, hit, bins))


def equal_count_table(x, y, bins: int = 10) -> list:
    """Rows sorted by x, split into `bins` groups of (nearly) equal size: n, mean x, mean y."""
    order = np.argsort(np.asarray(x), kind="stable")
    x, y = np.asarray(x)[order], np.asarray(y)[order]
    return [
        {"n": int(len(i)), "mean_x": float(x[i].mean()), "mean_y": float(y[i].mean())}
        for i in np.array_split(np.arange(len(x)), bins)
        if len(i)
    ]


def partner_counted(state, target):
    """Reading 4: after the king call, with a called partner that is not public, not the partner's own."""
    phase = phase_of(state)
    role_start = C.ROLE_BLOCK[0]
    is_partner = state[:, role_start + ROLE_INDEX["called partner"]] > 0.5
    start, width = C.REVEALED_PARTNER_BLOCK
    public = state[:, start : start + width].sum(dim=1) > 0.5
    return (phase > KING_CALL) & (target > 0) & ~is_partner & ~public


def partner_answer(logits, state):
    """The head's most likely seat among those still possible, and how many are possible."""
    possible = possible_partners(state)
    pred = logits.masked_fill(~possible, float("-inf")).argmax(dim=1)
    return pred, possible.sum(dim=1)


def role_of(state):
    start, width = C.ROLE_BLOCK
    block = state[:, start : start + width]
    return torch.where(block.sum(dim=1) > 0.5, block.argmax(dim=1), torch.full_like(block[:, 0], -1, dtype=torch.long))


def gap_table(gaps, same) -> dict:
    gaps = np.asarray(gaps, dtype=np.float64)
    if len(gaps) == 0:
        return {"n": 0}
    p = np.percentile(gaps, [50, 75, 90, 95])
    return {
        "n": int(len(gaps)),
        "same_share": float(np.mean(same)),
        "p50": float(p[0]),
        "p75": float(p[1]),
        "p90": float(p[2]),
        "p95": float(p[3]),
    }



def loss_by_probability(pm, qk, pik, ak, settings: Settings) -> list:
    """The loss of an action against the best by Q, by the playouts and by Q, binned by the network's
    probability of the action (for the batch after spec 024: what the coach measures).

    Column 0 of each array is the best action by Q; the other columns are the other kinds. An action
    equal to the best is left out; an action that two kinds share counts once (the first kind).
    The bootstrap unit is the decision (one per deal).
    """
    rows = {}
    for j in range(1, pm.shape[1]):
        ok = np.isfinite(pm[:, j]) & np.isfinite(pm[:, 0]) & (ak[:, j] >= 0) & (ak[:, j] != ak[:, 0])
        for i in np.flatnonzero(ok):
            rows.setdefault((int(i), int(ak[i, j])), (i, pik[i, j], pm[i, 0] - pm[i, j], qk[i, 0] - qk[i, j]))
    lr = np.array(list(rows.values()), dtype=np.float64).reshape(-1, 4)
    unit, pi, loss, gap = lr[:, 0], lr[:, 1], lr[:, 2], lr[:, 3]
    out = []
    for lo, hi in zip(PROBABILITY_BINS[:-1], PROBABILITY_BINS[1:]):
        s = (pi >= lo) & (pi < hi)
        entry = {"from": lo, "to": min(hi, 1.0), "n": int(s.sum())}
        if s.any():
            entry["playout_loss"] = mean_ci(loss[s], unit[s], settings)
            entry["q_gap"] = mean_ci(gap[s], unit[s], settings)
            entry["q_gap_minus_playout_loss"] = mean_ci(gap[s] - loss[s], unit[s], settings)
            entry["share_playout_loss_over_10"] = mean_ci((loss[s] > 10).astype(np.float64), unit[s], settings)
            entry["share_q_gap_at_least"] = {
                # The coach thresholds proposed from the Q gaps (criterion 17), for the batch after spec 024.
                str(t): float(np.mean(gap[s] >= t)) for t in (6, 9, 13)
            }
        else:
            entry.update(playout_loss=None, q_gap=None, q_gap_minus_playout_loss=None,
                         share_playout_loss_over_10=None, share_q_gap_at_least=None)
        out.append(entry)
    return out

def ranking(q_best, q_second, pm_best, pm_second, se_best, se_second) -> tuple:
    """Criterion 13: (separated, agree). Separated: the playout means differ by more than twice
    the standard error of their difference. Agree: Q orders the two the same way."""
    diff = np.asarray(pm_best) - np.asarray(pm_second)
    se = np.sqrt(np.asarray(se_best) ** 2 + np.asarray(se_second) ** 2)
    separated = np.abs(diff) > 2 * se
    agree = separated & (np.sign(np.asarray(q_best) - np.asarray(q_second)) == np.sign(diff))
    return separated, agree


def verdict(bias_interval, correlation) -> str:
    lo, hi = bias_interval
    ok = (
        lo is not None
        and hi is not None
        and math.isfinite(lo)
        and math.isfinite(hi)
        and -VERDICT_LIMIT <= lo
        and hi <= VERDICT_LIMIT
        and correlation is not None
        and math.isfinite(correlation)
        and correlation >= VERDICT_MIN_CORRELATION
    )
    return "Q follows the playouts" if ok else "Q does not follow the playouts"


def realised(reward, deal, seat) -> np.ndarray:
    """The final reward of each decision's own seat, in relative points."""
    return np.asarray(reward, dtype=np.float64)[np.asarray(deal), np.asarray(seat)] * POINTS


def proposal(gaps, same, deals, others: dict) -> dict:
    """Criterion 17: coach thresholds and grade borders from the learner's gaps (relative points).

    Coach level: the smallest whole threshold at which the coach stops the learner at most
    that level's rate per deal. Grade borders: whole-point percentiles of the learner's gaps
    where its action is not the best by Q. Each threshold and class is counted per deal for
    the learner and for each of `others` (name: (gaps, same, deals))."""
    gaps = np.asarray(gaps, dtype=np.float64)
    same = np.asarray(same, dtype=bool)
    groups = {"learner": (gaps, same, np.asarray(deals)), **{k: tuple(np.asarray(a) for a in v) for k, v in others.items()}}

    def per_deal(g, s, d, test):
        n_deals = max(len(np.unique(d)), 1)
        return float(np.sum(test(g, s)) / n_deals)

    top = int(math.ceil(gaps.max())) + 1 if len(gaps) else 1
    coach = []
    for level, rate in COACH_RATES:
        threshold = top
        for t in range(1, top + 1):
            if per_deal(gaps, same, deals, lambda g, s, t=t: (g >= t) & ~s) <= rate:
                threshold = t
                break
        coach.append(
            {
                "level": level,
                "target_per_deal": rate,
                "threshold": threshold,
                "per_deal": {k: per_deal(*v, lambda g, s, t=threshold: (g >= t) & ~s) for k, v in groups.items()},
            }
        )
    differ = gaps[~same]
    raw = np.percentile(differ, GRADE_PERCENTILES) if len(differ) else np.zeros(len(GRADE_PERCENTILES))
    borders = np.maximum.accumulate(np.maximum(np.round(raw), 1.0))
    edges = [0.0, *borders.tolist(), math.inf]

    def classes(g, s, d):
        n_deals = max(len(np.unique(d)), 1)
        out = {}
        for i, name in enumerate(GRADE_NAMES):
            inside = (g >= edges[i]) & (g < edges[i + 1])
            if i == 0:
                inside = inside | s
            else:
                inside = inside & ~s
            out[name] = float(np.sum(inside) / n_deals)
        return out

    return {
        "coach": coach,
        "grades": {
            "percentiles": list(GRADE_PERCENTILES),
            "borders": [
                {"between": f"{GRADE_NAMES[i]}/{GRADE_NAMES[i + 1]}", "border": float(b)} for i, b in enumerate(borders)
            ],
            "per_deal": {k: classes(*v) for k, v in groups.items()},
        },
        "rule": (
            "Coach: the smallest whole threshold (relative points) at which the learner is stopped at most "
            "0.5, 1 and 2 times per deal. Grades: the 50th, 75th, 90th and 97.5th percentiles of the "
            "learner's gaps where its action is not the best by Q, rounded to whole points. Claude's procedure, "
            "open to correction."
        ),
    }


def check_versions(meta: dict, engine_version: str, trained_with: str | None = None) -> None:
    """Criterion 3: refuse a weight file of another engine or encoding version.

    `trained_with` names the older engine on purpose: the app plays a release on
    today's engine, so its signals are measured there (spec 040, D325).
    """
    found_engine = str(meta.get("engine_version"))
    found_encoding = str(meta.get("encoding_version"))
    if found_engine not in (str(engine_version), trained_with):
        raise ValueError(
            f"the weights were trained with engine version {found_engine}; the installed module is {engine_version}"
        )
    if found_encoding != str(C.ENCODING_VERSION):
        raise ValueError(
            f"the weights are of encoding version {found_encoding}; this code reads {C.ENCODING_VERSION}"
        )


def pick_decisions(phase, chunk, table, n_legal, m: int, seed: int) -> list:
    """Criterion 10: up to `m` decisions with two or more legal actions, the same number per
    phase where the phase has enough, at most one per (chunk, table). Round robin over the
    phases in a seeded random order of each phase's decisions."""
    phase, chunk, table, n_legal = (np.asarray(a) for a in (phase, chunk, table, n_legal))
    rng = np.random.default_rng(seed)
    queues = {}
    for p in np.unique(phase[n_legal >= 2]):
        rows = np.flatnonzero((phase == p) & (n_legal >= 2))
        queues[int(p)] = list(rng.permutation(rows))
    used, picks = set(), []
    while len(picks) < m and any(queues.values()):
        for p in sorted(queues):
            if len(picks) >= m:
                break
            queue = queues[p]
            while queue:
                i = int(queue.pop(0))
                key = (int(chunk[i]), int(table[i]))
                if key not in used:
                    used.add(key)
                    picks.append(i)
                    break
    return picks


# --------------------------------------------------------------------------
# Acting, forks and playouts
# --------------------------------------------------------------------------


def new_actor(net, cfg: dict, n_tables: int, device) -> Actor:
    act_cfg = {k: cfg.get(k, v) for k, v in ACT_CFG.items()}
    return Actor(net, None, n_tables, device, act_cfg)


def act(actor: Actor, obs: dict, rows, device, generator):
    """The network's sampled action at `rows`, its log-probability and all outputs."""
    rows = np.asarray(rows, dtype=np.int64)
    tokens = torch.from_numpy(obs["tokens"][rows]).to(device).long()
    state = torch.from_numpy(obs["state"][rows]).to(device)
    mask = torch.from_numpy(obs["mask"][rows]).to(device)
    action, logp, out = actor.act(
        rows,
        obs["seat"][rows],
        obs["deal"][rows],
        obs["n_tokens"][rows],
        np.zeros(len(rows), dtype=bool),
        tokens,
        state,
        mask,
        generator,
    )
    return action.cpu().numpy().astype(np.int64), logp, out


def fork(engine_env, saved: dict, n_tables: int, seed: int, threads: int):
    """A new environment of the same size and seed, restored to `saved`."""
    env = engine_env.EngineEnv(n_tables, seed, threads)
    env.set_state(saved)
    return env


def first_outputs(env, net, cfg: dict, device):
    """The outputs at every table of `env`, read by a new actor (as every fork is)."""
    return act(new_actor(net, cfg, env.n, device), env.observe(), np.arange(env.n), device, _generator(device, 0))


def _generator(device, seed: int):
    return torch.Generator(device=torch.device(device)).manual_seed(int(seed) % (2**63))


def play_out(env, net, cfg: dict, device, forced, active, deciding, seed: int) -> tuple:
    """Force `forced` at the `active` tables, then let the network play their deals to the end.

    Returns the final reward of each table's `deciding` seat in relative points (NaN where
    not active) and the action of the first step at each active table, as passed to the
    environment (-1 elsewhere)."""
    n = env.n
    open_tables = np.asarray(active, dtype=bool).copy()
    rewards = np.full(n, np.nan)
    first = np.full(n, -1, dtype=np.int64)
    action = np.where(open_tables, forced, 0).astype(np.int64)
    actor = new_actor(net, cfg, n, device)
    generator = _generator(device, seed)
    stepped = False
    while open_tables.any():
        if not stepped:
            first[open_tables] = action[open_tables]
            stepped = True
        done, reward, _ = env.step(action, hold=~open_tables)
        ended = done & open_tables
        rewards[ended] = reward[ended, deciding[ended]] * POINTS
        open_tables &= ~done
        if not open_tables.any():
            break
        obs = env.observe()
        rows = np.flatnonzero(open_tables)
        chosen, _, _ = act(actor, obs, rows, device, generator)
        action = np.zeros(n, dtype=np.int64)
        action[rows] = chosen
    return rewards, first


def replay(engine_env, seed: int, n_tables: int, threads: int, actions: list, stop_at, on_step=None):
    """A new environment where table t plays its recorded `actions[t]` up to step `stop_at[t]`
    (not included); the other tables are held. `on_step(env, moving, i)` runs before each step."""
    env = engine_env.EngineEnv(n_tables, seed, threads)
    stop_at = np.asarray(stop_at)
    i = 0
    while True:
        moving = stop_at > i
        if not moving.any():
            return env
        if on_step is not None:
            on_step(env, moving, i)
        step = np.zeros(n_tables, dtype=np.int64)
        for t in np.flatnonzero(moving):
            step[t] = actions[t][i]
        env.step(step, hold=~moving)
        i += 1


# --------------------------------------------------------------------------
# The measurement
# --------------------------------------------------------------------------


class _Columns:
    """Lists of per-step arrays, joined at the end."""

    def __init__(self):
        self.data = {}

    def add(self, **arrays):
        for k, v in arrays.items():
            self.data.setdefault(k, []).append(np.asarray(v))

    def join(self) -> dict:
        return {k: np.concatenate(v) for k, v in self.data.items()}


def _chunks(settings: Settings):
    done = 0
    c = 0
    while done < settings.deals:
        n = min(settings.tables, settings.deals - done)
        yield c, settings.seed + c, n, done
        done += n
        c += 1


def state_crc(obs: dict, rows) -> np.ndarray:
    """A CRC-32 of each row's state and mask: the replay to a fork lands on the recorded decision."""
    return np.array(
        [zlib.crc32(obs["state"][r].tobytes() + obs["mask"][r].tobytes()) for r in rows], dtype=np.int64
    )


def play_deals(net, cfg: dict, settings: Settings, device, engine_env, keep: bool = False) -> dict:
    """Criterion 1: the held-out deals, with every decision's outputs and labels.

    With `keep`, the full outputs and labels of every decision are kept too (q and the
    policy of all 160 slots, the legal set, value, partner and card outputs, the targets), for
    `--record`."""
    import tarok_env

    generator = _generator(device, settings.seed)
    other_rng = np.random.default_rng([settings.seed, 1])
    dec, learn, full_arrays = _Columns(), _Columns(), _Columns()
    ece_n = np.zeros(10)
    ece_conf = np.zeros(10)
    ece_hit = np.zeros(10)
    rewards, parts, actions, chunk_info = [], [], [], []
    for c, seed, n, first_deal in _chunks(settings):
        env = engine_env.EngineEnv(n, seed, settings.threads)
        actor = new_actor(net, cfg, n, device)
        rule_bots = tarok_env.Bots("rule-v0", n, seed, "B")
        random_bots = tarok_env.Bots("random", n, seed, "A")
        open_tables = np.ones(n, dtype=bool)
        steps = np.zeros(n, dtype=np.int64)
        table_actions = [[] for _ in range(n)]
        chunk_reward = np.zeros((n, 4), dtype=np.float32)
        chunk_parts = np.zeros((n, 4, C.N_SCORE_PARTS), dtype=np.float32)
        while open_tables.any():
            obs = env.observe()
            rows = np.flatnonzero(open_tables)
            action, _, out = act(actor, obs, rows, device, generator)
            state = torch.from_numpy(obs["state"][rows]).to(device)
            mask = torch.from_numpy(obs["mask"][rows]).to(device)
            seat = obs["seat"][rows].copy()
            n_legal = mask.sum(dim=1)
            q = out.q.float()
            q_legal = q.masked_fill(~mask, float("-inf"))
            top = q_legal.topk(2, dim=1)
            best_a, second_a = top.indices[:, 0], top.indices[:, 1]
            scores = other_rng.random((len(rows), C.N_ACTIONS))
            m_np = obs["mask"][rows].copy()
            scores[~m_np] = -1.0
            scores[np.arange(len(rows)), best_a.cpu().numpy()] = -1.0
            scores[np.arange(len(rows)), second_a.cpu().numpy()] = -1.0
            other_a = scores.argmax(axis=1)
            has_other = (n_legal >= 3).cpu().numpy()
            other_a = np.where(has_other, other_a, -1)
            action_t = torch.from_numpy(action).to(device)
            other_t = torch.from_numpy(np.maximum(other_a, 0)).to(device)
            # The rule bot's choice at every decision (forced in the playout check; the learner at seat 0).
            rule_all = torch.from_numpy(env.bot_actions(rule_bots, rows)).to(device)
            probs = torch.softmax(out.logits.float(), dim=-1)

            def q_at(a):
                return q.gather(1, a[:, None]).squeeze(1)

            def pi_at(a):
                return probs.gather(1, a[:, None]).squeeze(1).cpu().numpy()

            p_target = torch.from_numpy(obs["partner_target"][rows]).to(device)
            counted = partner_counted(state, p_target)
            pred, n_possible = partner_answer(out.partner.float(), state)
            start, width = C.UNSEEN_BLOCK
            unseen = state[:, start : start + width] > 0.5
            c_target = torch.from_numpy(obs["card_target"][rows]).to(device)
            cards = card_scores(torch.softmax(out.cards.float(), dim=-1), possible_places(state), c_target, unseen)
            conf = cards["conf"].double().cpu().numpy()
            hit = cards["hit"].double().cpu().numpy()
            index = np.minimum((conf * 10).astype(np.int64), 9)
            ece_n += np.bincount(index, minlength=10)
            ece_conf += np.bincount(index, conf, 10)
            ece_hit += np.bincount(index, hit, 10)

            dec.add(
                deal=first_deal + rows,
                chunk=np.full(len(rows), c),
                table=rows,
                step=steps[rows],
                seat=seat,
                phase=phase_of(state).cpu().numpy(),
                role=role_of(state).cpu().numpy(),
                n_legal=n_legal.cpu().numpy(),
                action=action,
                q_taken=q_at(action_t).cpu().numpy(),
                best_a=best_a.cpu().numpy(),
                best_q=q_at(best_a).cpu().numpy(),
                second_a=np.where(n_legal.cpu().numpy() >= 2, second_a.cpu().numpy(), -1),
                second_q=q_at(second_a).cpu().numpy(),
                other_a=other_a,
                other_q=np.where(has_other, q_at(other_t).cpu().numpy(), np.nan),
                rule_a=rule_all.cpu().numpy(),
                rule_q=q_at(rule_all).cpu().numpy(),
                pi_taken=pi_at(action_t),
                pi_best=pi_at(best_a),
                pi_second=pi_at(second_a),
                pi_other=np.where(has_other, pi_at(other_t), np.nan),
                pi_rule=pi_at(rule_all),
                crc=state_crc(obs, rows),
                value=out.value.float().cpu().numpy(),
                p_counted=counted.cpu().numpy(),
                p_pred=pred.cpu().numpy(),
                p_target=obs["partner_target"][rows].copy(),
                p_possible=n_possible.cpu().numpy(),
                c_head=cards["head"].double().cpu().numpy(),
                c_uniform=cards["uniform"].double().cpu().numpy(),
                c_cards=cards["cards"].double().cpu().numpy(),
                c_outside=cards["outside"].cpu().numpy(),
            )
            if keep:
                full_arrays.add(
                    q=q.cpu().numpy().astype(np.float16),
                    policy=probs.cpu().numpy().astype(np.float16),
                    legal=np.packbits(m_np, axis=1),
                    partner_logits=out.partner.float().cpu().numpy().astype(np.float16),
                    card_probs=torch.softmax(out.cards.float(), dim=-1).cpu().numpy().astype(np.float16),
                    card_target=obs["card_target"][rows].astype(np.int8),
                    unseen=np.packbits(unseen.cpu().numpy(), axis=1),
                )

            # The stand-in learners at seat 0 (criteria 15, 16): recorded, not played.
            at0 = (seat == 0) & (n_legal.cpu().numpy() >= 2)
            if at0.any():
                rows0 = rows[at0]
                sel = torch.from_numpy(np.flatnonzero(at0)).to(device)
                rule_a = rule_all[sel]
                rand_a = torch.from_numpy(env.bot_actions(random_bots, rows0)).to(device)
                q0, b0 = q[sel], best_a[sel]
                qb = q0.gather(1, b0[:, None]).squeeze(1)

                def gap(a):
                    return ((qb - q0.gather(1, a[:, None]).squeeze(1)) * POINTS).cpu().numpy()

                learn.add(
                    deal=first_deal + rows0,
                    phase=phase_of(state[sel]).cpu().numpy(),
                    rule_gap=gap(rule_a),
                    rule_same=(rule_a == b0).cpu().numpy(),
                    random_gap=gap(rand_a),
                    random_same=(rand_a == b0).cpu().numpy(),
                    network_gap=gap(action_t[sel]),
                    network_same=(action_t[sel] == b0).cpu().numpy(),
                )

            full = np.zeros(n, dtype=np.int64)
            full[rows] = action
            for r, a in zip(rows, action):
                table_actions[r].append(int(a))
            steps[rows] += 1
            done, reward, part = env.step(full, hold=~open_tables)
            ended = done & open_tables
            chunk_reward[ended] = reward[ended]
            chunk_parts[ended] = part[ended]
            open_tables &= ~done
        rewards.append(chunk_reward)
        parts.append(chunk_parts)
        actions.append(table_actions)
        chunk_info.append({"chunk": c, "seed": seed, "tables": n, "first_deal": first_deal})
    return {
        "decisions": dec.join(),
        "learner": learn.join(),
        "full": full_arrays.join() if keep else None,
        "reward": np.concatenate(rewards),
        "parts": np.concatenate(parts),
        "actions": actions,
        "chunks": chunk_info,
        "ece": (ece_n, ece_conf, ece_hit),
    }


def run_playouts(net, cfg: dict, settings: Settings, device, engine_env, record: dict) -> dict:
    """Criteria 10 and 11: fork the sampled decisions and play each of their actions out."""
    d = record["decisions"]
    picks = pick_decisions(d["phase"], d["chunk"], d["table"], d["n_legal"], settings.decisions, settings.seed)
    picks = np.array(sorted(picks), dtype=np.int64)
    k = settings.playouts
    results = np.full((len(picks), len(KINDS), k), np.nan)
    kind_actions = np.stack([d[f"{kind}_a"][picks] for kind in KINDS], axis=1)
    for info in record["chunks"]:
        c, seed, n = info["chunk"], info["seed"], info["tables"]
        mine = np.flatnonzero(d["chunk"][picks] == c)
        if len(mine) == 0:
            continue
        tables = d["table"][picks][mine]
        stop_at = np.zeros(n, dtype=np.int64)
        stop_at[tables] = d["step"][picks][mine]
        env0 = replay(engine_env, seed, n, settings.threads, record["actions"][c], stop_at)
        obs0 = env0.observe()
        if not np.array_equal(obs0["seat"][tables], d["seat"][picks][mine]) or not np.array_equal(
            state_crc(obs0, tables), d["crc"][picks][mine]
        ):
            raise RuntimeError(f"chunk {c}: a replayed table is not at the recorded decision")
        saved = env0.get_state()
        deciding = obs0["seat"].copy()
        for j in range(len(KINDS)):
            forced = np.zeros(n, dtype=np.int64)
            active = np.zeros(n, dtype=bool)
            a = kind_actions[mine, j]
            ok = a >= 0
            forced[tables[ok]] = a[ok]
            active[tables[ok]] = True
            if not active.any():
                continue
            for r in range(k):
                env = fork(engine_env, saved, n, seed, settings.threads)
                play_seed = int(np.random.SeedSequence([settings.seed, c, j, r]).generate_state(1)[0])
                rewards, _ = play_out(env, net, cfg, device, forced, active, deciding, play_seed)
                results[mine[ok], j, r] = rewards[tables[ok]]
    return {"picks": picks, "results": results}


def _realised_parts(record, deal, seat):
    return record["parts"][deal, seat] * POINTS


def summarise(record: dict, playouts: dict, settings: Settings) -> dict:
    d = record["decisions"]
    out = {"settings": asdict(settings)}
    n_deals = len(record["reward"])
    out["data"] = {
        "deals": int(n_deals),
        "decisions": int(len(d["deal"])),
        "decisions_with_choice": int(np.sum(d["n_legal"] >= 2)),
        "per_phase": {C.PHASES[p]: int(np.sum(d["phase"] == p)) for p in np.unique(d["phase"])},
        "chunks": record["chunks"],
    }

    # G8 (criteria 4, 5)
    g8 = {}
    counted = d["p_counted"].astype(bool)
    hit = (d["p_pred"] == d["p_target"]).astype(np.float64)
    uniform = 1.0 / np.maximum(d["p_possible"], 1)
    for name, roles in (("declarer", [ROLE_INDEX["declarer"]]), ("opponent", [ROLE_INDEX["opponent"]]), ("pooled", None)):
        sel = counted & (np.isin(d["role"], roles) if roles is not None else True)
        if not sel.any():
            g8[name] = {"n": 0}
            continue
        acc = mean_ci(hit[sel], d["deal"][sel], settings)
        targets = d["p_target"][sel]
        majority = int(np.bincount(targets).argmax())
        maj_share = float(np.mean(targets == majority))
        uni = float(np.mean(uniform[sel]))
        entry = {
            "accuracy": acc,
            "decisions": int(sel.sum()),
            "deals": int(len(np.unique(d["deal"][sel]))),
            "uniform_guess": uni,
            "majority_answer": {"seat": majority, "share": maj_share},
        }
        if name != "pooled":
            entry["met"] = bool(acc["value"] >= 0.5 and acc["low"] > uni and acc["low"] > maj_share)
            entry["aspiration_60"] = bool(acc["value"] >= 0.6)
        g8[name] = entry
    g8["reading"] = "decisions after the king call with a called partner not yet public; the partner's own not counted"
    out["g8"] = g8

    # G9 (criteria 6, 7)
    cards = d["c_cards"]
    sums = unit_sums(d["deal"], d["c_head"], d["c_uniform"], cards)
    skill = interval(bootstrap(sums, lambda t: 1.0 - t[..., 0] / t[..., 1], settings.resamples, settings.seed))
    table, ece = calibration_from_sums(*record["ece"])
    out["g9"] = {
        "skill": skill,
        "brier_head_per_card": float(d["c_head"].sum() / max(cards.sum(), 1)),
        "brier_uniform_per_card": float(d["c_uniform"].sum() / max(cards.sum(), 1)),
        "cards": int(cards.sum()),
        "cards_outside_possible": int(d["c_outside"].sum()),
        "met": bool(skill["low"] >= 0.10),
        "aspiration_20": bool(skill["low"] >= 0.20),
        "ece": ece,
        "reliability": table,
    }

    # G10 (criteria 8, 9)
    choice = d["n_legal"] >= 2
    deal, seat = d["deal"][choice], d["seat"][choice]
    x = d["q_taken"][choice].astype(np.float64) * POINTS
    y = realised(record["reward"], deal, seat)
    g10 = {"q_taken": {"overall": error_stats(x, y, deal, settings), "per_phase": {}}}
    for p in np.unique(d["phase"][choice]):
        s = d["phase"][choice] == p
        g10["q_taken"]["per_phase"][C.PHASES[p]] = error_stats(x[s], y[s], deal[s], settings)
    g10["q_taken"]["calibration"] = equal_count_table(x, y, 10)
    value = d["value"][choice].astype(np.float64) * POINTS
    g10["value_sum"] = error_stats(value.sum(axis=1), y, deal, settings)
    real_parts = _realised_parts(record, deal, seat)
    names = ("game", "difference", "trula", "kralji", "kralj ultimo", "pagat ultimo", "valat", "mondfang", "klop", "radelc")
    g10["value_parts"] = {names[i]: error_stats(value[:, i], real_parts[:, i], deal, settings) for i in range(C.N_SCORE_PARTS)}
    g10["checks"] = {
        "rewards_sum_to_zero": bool(np.allclose(record["reward"].sum(axis=1), 0.0, atol=1e-4)),
    }
    out["g10"] = g10

    # The playout check (criteria 12 to 14, and points 2 and 3 of the review of 2026-12-07)
    picks, res = playouts["picks"], playouts["results"]
    n_kinds = len(KINDS)
    k = res.shape[2] if res.size else 0
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", RuntimeWarning)  # an action that does not exist (two legal) is all NaN
        pm = np.nanmean(res, axis=2) if res.size else np.zeros((0, n_kinds))
        se = np.nanstd(res, axis=2, ddof=1) / math.sqrt(k) if k > 1 else np.full_like(pm, np.nan)
    qk = np.stack([d[f"{kind}_q"][picks] for kind in KINDS], axis=1).astype(np.float64) * POINTS
    pik = np.stack([d[f"pi_{kind}"][picks] for kind in KINDS], axis=1).astype(np.float64)
    ak = np.stack([d[f"{kind}_a"][picks] for kind in KINDS], axis=1)
    phase_p = d["phase"][picks]
    units = np.arange(len(picks))
    po = {
        "decisions": int(len(picks)),
        "playouts_per_action": int(k),
        "per_phase": {C.PHASES[p]: int(np.sum(phase_p == p)) for p in np.unique(phase_p)},
        "rule": VERDICT_RULE,
        "playout_standard_error_mean": {
            KINDS[j]: float(np.nanmean(se[:, j])) if len(se) and np.isfinite(se[:, j]).any() else None
            for j in range(n_kinds)
        },
        "kinds": {},
    }
    for j, kind in enumerate(KINDS):
        ok = np.isfinite(pm[:, j]) & np.isfinite(qk[:, j])
        e = qk[ok, j] - pm[ok, j]
        entry = {
            "n": int(ok.sum()),
            "mean_policy_probability": float(np.mean(pik[ok, j])) if ok.any() else None,
            "bias": mean_ci(e, units[ok], settings),
            "mae": mean_ci(np.abs(e), units[ok], settings),
            # The playout mean's own noise taken out of the squared error (review point 3).
            "squared_error_minus_noise": mean_ci(e**2 - se[ok, j] ** 2, units[ok], settings),
        }
        if j == 0:
            corr = corr_ci(qk[ok, 0], pm[ok, 0], units[ok], settings)
            entry["correlation"] = {"of": "Q and the playout mean", **corr}
        else:
            both = ok & np.isfinite(pm[:, 0])
            corr = corr_ci(qk[both, 0] - qk[both, j], pm[both, 0] - pm[both, j], units[both], settings)
            entry["correlation"] = {"of": f"the gap best minus {kind}, Q against the playouts", **corr}
            e0 = qk[both, 0] - pm[both, 0]
            ej = qk[both, j] - pm[both, j]
            entry["mae_minus_best"] = mean_ci(np.abs(ej) - np.abs(e0), units[both], settings)
            differ = both & (ak[:, j] != ak[:, 0])
            separated, agree = ranking(
                qk[differ, 0], qk[differ, j], pm[differ, 0], pm[differ, j], se[differ, 0], se[differ, j]
            )
            entry["ranking"] = {
                "of": f"best against {kind}, where they differ",
                "separated": int(separated.sum()),
                "agree": int(agree.sum()),
                "share": mean_ci(agree[separated].astype(np.float64), units[differ][separated], settings)
                if separated.any()
                else None,
            }
        entry["per_phase_bias"] = {
            C.PHASES[p]: mean_ci(e[phase_p[ok] == p], units[ok][phase_p[ok] == p], settings) for p in np.unique(phase_p[ok])
        }
        entry["verdict"] = verdict((entry["bias"]["low"], entry["bias"]["high"]), entry["correlation"]["value"])
        po["kinds"][kind] = entry
    po["ranking"] = po["kinds"]["second"]["ranking"] if "second" in po["kinds"] else None

    # Bias by the network's own probability of the forced action; one (decision, action) once.
    seen, rows_q, rows_pm, rows_pi, rows_u = set(), [], [], [], []
    for i in range(len(picks)):
        for j in range(n_kinds):
            if ak[i, j] < 0 or not np.isfinite(pm[i, j]) or (i, int(ak[i, j])) in seen:
                continue
            seen.add((i, int(ak[i, j])))
            rows_q.append(qk[i, j])
            rows_pm.append(pm[i, j])
            rows_pi.append(pik[i, j])
            rows_u.append(i)
    rows_q, rows_pm, rows_pi, rows_u = (np.asarray(a, dtype=np.float64) for a in (rows_q, rows_pm, rows_pi, rows_u))
    by_probability = []
    for lo, hi in zip(PROBABILITY_BINS[:-1], PROBABILITY_BINS[1:]):
        sel = (rows_pi >= lo) & (rows_pi < hi)
        by_probability.append(
            {
                "from": lo,
                "to": min(hi, 1.0),
                "n": int(sel.sum()),
                "mean_q": float(rows_q[sel].mean()) if sel.any() else None,
                "mean_playouts": float(rows_pm[sel].mean()) if sel.any() else None,
                "bias": mean_ci(rows_q[sel] - rows_pm[sel], rows_u[sel], settings) if sel.any() else None,
            }
        )
    po["bias_by_probability"] = by_probability

    po["loss_by_probability"] = loss_by_probability(pm, qk, pik, ak, settings)

    # The rule bot's loss measured by the playouts, against its Q gap (review point 2e).
    j_rule = KINDS.index("rule")
    differ = np.isfinite(pm[:, j_rule]) & np.isfinite(pm[:, 0]) & (ak[:, j_rule] != ak[:, 0])
    q_gap = qk[differ, 0] - qk[differ, j_rule]
    p_gap = pm[differ, 0] - pm[differ, j_rule]
    po["rule_bot_loss"] = {
        "decisions": int(differ.sum()),
        "same_as_best": int(np.sum(np.isfinite(pm[:, j_rule]) & (ak[:, j_rule] == ak[:, 0]))),
        "q_gap": mean_ci(q_gap, units[differ], settings),
        "playout_gap": mean_ci(p_gap, units[differ], settings),
        "playout_gap_minus_q_gap": mean_ci(p_gap - q_gap, units[differ], settings),
    }
    out["playouts"] = po

    # The learners and the network's own gap (criteria 15, 16)
    L = record["learner"]
    learner = {"seat": 0, "decisions": int(len(L.get("deal", [])))}
    if learner["decisions"]:
        for who in ("rule", "random", "network"):
            g, s = L[f"{who}_gap"], L[f"{who}_same"]
            entry = {"overall": gap_table(g, s), "per_phase": {}}
            for p in np.unique(L["phase"]):
                sel = L["phase"] == p
                entry["per_phase"][C.PHASES[p]] = gap_table(g[sel], s[sel])
            learner[who] = entry
        out["proposal"] = proposal(
            L["rule_gap"],
            L["rule_same"],
            L["deal"],
            {
                "random": (L["random_gap"], L["random_same"], L["deal"]),
                "network": (L["network_gap"], L["network_same"], L["deal"]),
            },
        )
    else:
        out["proposal"] = None
    out["learner"] = learner
    return out


def measure(net, cfg: dict, settings: Settings, device, engine_env, record_path=None) -> dict:
    """Criteria 1 to 17 on a network already loaded; the result is plain data for the JSON.

    With `record_path`, every decision's full outputs and labels and the playout results
    are written there as a compressed NumPy file (criterion 1), for later analysis."""
    net = net.to(device).eval()
    record = play_deals(net, cfg, settings, device, engine_env, keep=record_path is not None)
    playouts = run_playouts(net, cfg, settings, device, engine_env, record)
    if record_path is not None:
        arrays = {f"decision_{k}": v for k, v in record["decisions"].items()}
        arrays.update({f"full_{k}": v for k, v in record["full"].items()})
        arrays.update({f"learner_{k}": v for k, v in record["learner"].items()})
        arrays.update(reward=record["reward"], parts=record["parts"], picks=playouts["picks"], playouts=playouts["results"])
        np.savez_compressed(record_path, **arrays)
    return summarise(record, playouts, settings)


def compare_networks(net_a, net_b, cfg: dict, settings: Settings, device, engine_env, deals: int) -> dict:
    """Criterion 19: both networks on the same recorded decisions (the first `deals` deals),
    over legal actions only: Q difference in relative points, and how often the best by Q differs."""
    small = Settings(**{**asdict(settings), "deals": deals, "decisions": 0})
    record = play_deals(net_a, cfg, small, device, engine_env)
    largest, total, count, differ = 0.0, 0.0, 0, 0
    for info in record["chunks"]:
        c, seed, n = info["chunk"], info["seed"], info["tables"]
        actor_a, actor_b = new_actor(net_a, cfg, n, device), new_actor(net_b, cfg, n, device)
        gen = _generator(device, 0)

        def on_step(env, moving, i):
            nonlocal largest, total, count, differ
            obs = env.observe()
            rows = np.flatnonzero(moving)
            mask = torch.from_numpy(obs["mask"][rows]).to(device)
            _, _, oa = act(actor_a, obs, rows, device, gen)
            _, _, ob = act(actor_b, obs, rows, device, gen)
            diff = ((oa.q.float() - ob.q.float()).abs() * POINTS).masked_fill(~mask, 0.0)
            largest = max(largest, float(diff.max()))
            total += float(diff.sum())
            count += int(mask.sum())
            ba = oa.q.float().masked_fill(~mask, float("-inf")).argmax(1)
            bb = ob.q.float().masked_fill(~mask, float("-inf")).argmax(1)
            differ += int((ba != bb).sum())

        lengths = np.array([len(a) for a in record["actions"][c]])
        replay(engine_env, seed, n, settings.threads, record["actions"][c], lengths, on_step)
    decisions = len(record["decisions"]["deal"])
    with_choice = int(np.sum(record["decisions"]["n_legal"] >= 2))
    return {
        "deals": deals,
        "decisions": int(decisions),
        "decisions_with_choice": with_choice,
        "q_largest_difference": largest,
        "q_mean_difference": total / max(count, 1),
        "best_by_q_differs_share": differ / max(with_choice, 1),
    }


# --------------------------------------------------------------------------
# Output
# --------------------------------------------------------------------------


def _plain(x):
    if isinstance(x, dict):
        return {str(k): _plain(v) for k, v in x.items()}
    if isinstance(x, (list, tuple)):
        return [_plain(v) for v in x]
    if isinstance(x, (np.bool_, bool)):
        return bool(x)
    if isinstance(x, (np.integer, int)):
        return int(x)
    if isinstance(x, (np.floating, float)):
        x = float(x)
        if not math.isfinite(x):
            return None
        return float(f"{x:.6g}")
    return x


def to_json(result: dict) -> str:
    return json.dumps(_plain(result), indent=1, ensure_ascii=False) + "\n"


def sha256(path: Path) -> str:
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def release_facts(weights: Path) -> dict:
    """The module fingerprint and checkpoint SHA-256 that MODEL.md names, where it exists."""
    model_md = Path(weights).with_name("MODEL.md")
    facts = {}
    if model_md.exists():
        text = model_md.read_text(encoding="utf-8")
        m = re.search(r"module fingerprint `([0-9a-f]+)`", text)
        if m:
            facts["module_fingerprint"] = m.group(1)
        m = re.search(r"Checkpoint: `[^`]+` in `[^`]+`, SHA-256 `([0-9a-f]+)`", text)
        if m:
            facts["checkpoint_sha256"] = m.group(1)
    return facts


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Measure the signals of a released network (spec 024).")
    parser.add_argument("--weights", type=Path, required=True, help="the release file model.safetensors")
    parser.add_argument("--out", type=Path, required=True, help="the JSON file to write")
    parser.add_argument("--device", default="cpu")
    parser.add_argument("--checkpoint", type=Path, help="the f32 checkpoint to compare with (criterion 19)")
    parser.add_argument("--trained-with", help="the older engine version of the weights, if it is another than the installed one")
    parser.add_argument("--compare-deals", type=int, default=500)
    parser.add_argument("--record", type=Path, help="also write every decision's outputs and labels here (.npz)")
    defaults = Settings()
    for name, value in asdict(defaults).items():
        parser.add_argument("--" + name.replace("_", "-"), type=int, default=value)
    args = parser.parse_args(argv)

    import tarok_env

    from . import env as engine_env
    from . import weights as W

    settings = Settings(**{k: getattr(args, k) for k in asdict(defaults)})
    net, meta = W.load_network(args.weights)
    check_versions(meta, tarok_env.ENGINE_VERSION, args.trained_with)
    facts = release_facts(args.weights)
    installed = tarok_env.SOURCE_HASH
    if facts.get("module_fingerprint") and facts["module_fingerprint"] != installed:
        print(
            f"warning: the release was trained with the engine module {facts['module_fingerprint']}; "
            f"the installed module is {installed}",
            file=sys.stderr,
        )
    device = torch.device(args.device)
    t0 = time.perf_counter()
    result = measure(net, ACT_CFG, settings, device, engine_env, args.record)
    result["weights"] = {
        "file": args.weights.name,
        "sha256": sha256(args.weights),
        "engine_version": meta.get("engine_version"),
        "engine_version_measured": tarok_env.ENGINE_VERSION,
        "encoding_version": meta.get("encoding_version"),
        "module_fingerprint_release": facts.get("module_fingerprint"),
        "module_fingerprint_installed": installed,
        "device": str(device),
    }
    if args.checkpoint is not None:
        from .evaluate import load_checkpoint, load_network

        found = sha256(args.checkpoint)
        if not facts.get("checkpoint_sha256"):
            raise ValueError(f"{args.weights.with_name('MODEL.md')} names no checkpoint SHA-256 to check {args.checkpoint} against")
        if found != facts["checkpoint_sha256"]:
            raise ValueError(f"{args.checkpoint}: SHA-256 {found}, MODEL.md names {facts['checkpoint_sha256']}")
        data = load_checkpoint(args.checkpoint, "the checkpoint")
        net32 = load_network(data, device)
        result["checkpoint_comparison"] = {
            "checkpoint_sha256": found,
            **compare_networks(net.to(device), net32, ACT_CFG, settings, device, engine_env, args.compare_deals),
        }
    args.out.write_text(to_json(result), encoding="utf-8", newline="\n")
    print(f"wrote {args.out} in {time.perf_counter() - t0:.0f} s")
    for role in ("declarer", "opponent"):
        g = result["g8"].get(role, {})
        if "accuracy" in g:
            print(f"G8 {role}: {g['accuracy']['value']:.3f} ({g['accuracy']['low']:.3f} to {g['accuracy']['high']:.3f}), met {g['met']}")
    g9 = result["g9"]
    print(f"G9 skill: {g9['skill']['value']:.3f} ({g9['skill']['low']:.3f} to {g9['skill']['high']:.3f}), met {g9['met']}")
    q = result["g10"]["q_taken"]["overall"]
    print(f"G10 Q MAE {q['mae']['value']:.2f}, bias {q['bias']['value']:.2f}, r {q['correlation']['value']:.3f}")
    for kind, e in result["playouts"]["kinds"].items():
        print(f"playouts {kind}: {e['verdict']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
