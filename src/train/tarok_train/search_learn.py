"""Spec 042: the network learns from the search.

The labels come from `src/bots/src/bin/search_labels.rs`: `tarok-c4` with home suits and the
search played all four seats, and every card decision with two or more legal cards gave a row
(the legal cards, the mean result of each over 32 draws, the network's probability of each and
the card of the points rule). Klop and berač are set before the cards, and in berač only the
declarer's cards gave rows (D338). This module reads them, rebuilds every decision's input with
`tarok_env.Observer` (the net bot's own input, suit order included), and fine-tunes one of the
three variants of reading 4:

- `one`: one network;
- `defence-head`: one network with a second policy output for the defenders' cards;
- `two-networks`: a copy that learns only the defenders' cards, and one that learns the rest.

The losses (readings 2 and 3):

- at a labelled card decision, the cross-entropy to the soft target: each card's share is
  proportional to the network's share times e^(mean / t); in a spot of the points rule the card
  the agent plays gets the whole share;
- at every other decision before the card play (bids, the talon, discards, announcements; not the
  king call, which is asked once per king), and at the cards of the defenders in a set berač, the
  KL divergence from `tarok-c4`'s policy: they stay
  at what `tarok-c4` does;
- at every decision a network plays, the other outputs (value, q, partner, card locations) are
  held at `tarok-c4`'s, since the app's explanations read them.

Run: `python -m tarok_train.search_learn CONFIG` from `src/train`.
"""

from __future__ import annotations

import argparse
import copy
import hashlib
import json
import math
import time
import tomllib
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

from . import contract as C
from . import weights as W
from .model import mask_logits

MAGIC = b"S042"
VERSION = 1
MAX_LEGAL = 12
NO_SLOT = 255
MAX_DEAL_ACTIONS = 192

DEAL_DTYPE = np.dtype(
    [
        ("index", "<u4"),
        ("seed", "<u8"),
        ("dealer", "u1"),
        ("n_actions", "u1"),
        ("n_rows", "u1"),
        ("contract", "u1"),  # 0 natural, 1 klop, 2 to 5 berač declared by seat 0 to 3 (D338)
        ("entries", "<i4", (4,)),
        ("actions", "u1", (MAX_DEAL_ACTIONS,)),
    ]
)
ROW_DTYPE = np.dtype(
    [
        ("deal", "<u4"),
        ("decision", "u1"),
        ("seat", "u1"),
        ("n", "u1"),
        ("points", "u1"),
        ("played", "u1"),
        ("own", "u1"),
        ("draws", "u1"),
        ("role", "u1"),
        ("slots", "u1", (MAX_LEGAL,)),
        ("means", "<f4", (MAX_LEGAL,)),
        ("probs", "<f4", (MAX_LEGAL,)),
    ]
)
ROLE_NAMES = ("declarer", "called partner", "opponent, declarer with a partner", "opponent, declarer alone", "klop")
VARIANTS = ("one", "defence-head", "two-networks")
# The contract byte of a deal, by the name of its folder in the config.
CONTRACT_CODES = {"natural": (0,), "klop": (1,), "berac": (2, 3, 4, 5)}

PLAY = C.PHASE_BLOCK[0] + C.PHASES.index("play")
OPPONENT = C.ROLE_BLOCK[0] + C.ROLES.index("opponent")


# ---- the label files ----


def read_part(path) -> tuple[np.ndarray, np.ndarray]:
    """(deals, rows) of one part file."""
    data = Path(path).read_bytes()
    if data[:4] != MAGIC:
        raise ValueError(f"{path}: not a label part (no {MAGIC!r})")
    version, n_deals, n_rows = np.frombuffer(data[4:16], dtype="<u4")
    if version != VERSION:
        raise ValueError(f"{path}: label version {version}, expected {VERSION}")
    end = 16 + int(n_deals) * DEAL_DTYPE.itemsize
    if len(data) != end + int(n_rows) * ROW_DTYPE.itemsize:
        raise ValueError(f"{path}: {len(data)} bytes do not fit {n_deals} deals and {n_rows} rows")
    deals = np.frombuffer(data[16:end], dtype=DEAL_DTYPE)
    rows = np.frombuffer(data[end:], dtype=ROW_DTYPE)
    return deals, rows


@dataclass
class Labels:
    deals: np.ndarray  # (N,) DEAL_DTYPE, by rising index
    rows: np.ndarray  # (R,) ROW_DTYPE, by deal and decision
    row_start: np.ndarray  # (N + 1,) the rows of deal k are rows[row_start[k]:row_start[k + 1]]

    def __len__(self) -> int:
        return len(self.deals)


def read_labels(folder, expected: int | None = None) -> Labels:
    """Every part of a folder, in the order of the deals. With `expected`, exactly so many deals."""
    parts = sorted(Path(folder).glob("part-*.bin"))
    if not parts:
        raise FileNotFoundError(f"{folder}: no label parts")
    read = [read_part(p) for p in parts]
    deals = np.concatenate([d for d, _ in read])
    rows = np.concatenate([r for _, r in read])
    if not np.array_equal(deals["index"], np.arange(len(deals))):
        raise ValueError(f"{folder}: the deals are not 0, 1, 2 ... without a gap")
    if expected is not None and len(deals) != expected:
        raise ValueError(f"{folder}: {len(deals)} deals, the config says {expected}")
    position = np.searchsorted(deals["index"], rows["deal"])
    if np.any(deals["index"][position] != rows["deal"]):
        raise ValueError(f"{folder}: a row names a deal that is not there")
    counts = np.bincount(position, minlength=len(deals))
    if np.any(counts != deals["n_rows"]):
        raise ValueError(f"{folder}: the rows do not match the deals' counts")
    row_start = np.concatenate([[0], np.cumsum(counts)])
    return Labels(deals=deals, rows=rows, row_start=row_start)


def join_labels(parts: list[Labels]) -> Labels:
    """Several folders as one, in their order; the deals are numbered on."""
    deals, rows, starts, before = [], [], [np.zeros(1, dtype=np.int64)], 0
    for part in parts:
        d, r = part.deals.copy(), part.rows.copy()
        d["index"] += before
        r["deal"] += before
        starts.append(part.row_start[1:] + starts[-1][-1])
        before += len(part)
        deals.append(d)
        rows.append(r)
    return Labels(deals=np.concatenate(deals), rows=np.concatenate(rows), row_start=np.concatenate(starts))


def soft_shares(means: np.ndarray, probs: np.ndarray, n: np.ndarray, t: float) -> np.ndarray:
    """(R, 12): each card's share ∝ the network's share × e^(mean / t), zero past n."""
    legal = np.arange(MAX_LEGAL)[None, :] < n[:, None]
    m = np.where(legal, means.astype(np.float64), -np.inf)
    top = m.max(axis=1, keepdims=True)
    w = np.where(legal, probs.astype(np.float64) * np.exp((m - top) / t), 0.0)
    total = w.sum(axis=1, keepdims=True)
    # A card the network gives no share at all: the search's means alone.
    flat = np.where(legal, np.exp((m - top) / t), 0.0)
    w = np.where(total > 0, w, flat)
    return w / w.sum(axis=1, keepdims=True)


# ---- the inputs ----


@dataclass
class Batch:
    """Seat-sequences of some deals, padded. G sequences, S decisions, P tokens."""

    tokens: torch.Tensor  # (G, P, 5)
    points: torch.Tensor  # (G, S)
    state: torch.Tensor  # (G, S, 1382)
    mask: torch.Tensor  # (G, S, 160)
    valid: torch.Tensor  # (G, S)
    card: torch.Tensor  # (G, S) a labelled card decision
    held: torch.Tensor  # (G, S) a decision held at tarok-c4's policy: all before the cards, and the
    # cards of the defenders in a set berač, which have no label (D338)
    king: torch.Tensor  # (G, S) a king call, asked once per king: no single input, no loss
    defence: torch.Tensor  # (G, S) the seat is an opponent of the declarer
    rule: torch.Tensor  # (G, S) a spot of the points rule
    rule_card: torch.Tensor  # (G, S) there, the network's slot of the rule's card; 0 elsewhere
    target: torch.Tensor  # (G, S, 160) the soft target, in the network's slots
    means: torch.Tensor  # (G, S, 160) the search's mean of each legal card, 0 elsewhere
    role: torch.Tensor  # (G, S) ROLE_NAMES index of a labelled decision, -1 elsewhere

    @property
    def decisions(self) -> int:
        return int(self.valid.sum())


def observe(observer, labels: Labels, picks: np.ndarray) -> dict:
    """The Observer's arrays for the deals `picks` (indices into labels.deals)."""
    deals = labels.deals[picks]
    return observer.observe(
        np.ascontiguousarray(deals["seed"]), np.ascontiguousarray(deals["dealer"]), np.ascontiguousarray(deals["actions"]),
        contracts=np.ascontiguousarray(deals["contract"]),
    )


def make_batch(obs: dict, labels: Labels, picks: np.ndarray, t: float, device) -> Batch:
    """The batch of the deals `picks`, from their observations `obs`."""
    deal, decision = obs["deal"], obs["decision"]
    d_count = len(decision)
    start = np.zeros(len(picks) + 1, dtype=np.int64)
    np.add.at(start, deal + 1, 1)
    start = np.cumsum(start)
    if np.any(decision != np.arange(d_count) - start[deal]):
        raise ValueError("the observations are not one per decision, in order")

    state = obs["state"]
    play = state[:, PLAY] > 0.5
    held = ~play & ~obs["king_call"]
    defence = state[:, OPPONENT] > 0.5
    set_berac = labels.deals["contract"][picks][deal] >= 2
    held |= set_berac & play & defence & (obs["mask"].sum(axis=1) >= 2)
    target = np.zeros((d_count, C.N_ACTIONS), dtype=np.float32)
    means = np.zeros((d_count, C.N_ACTIONS), dtype=np.float32)
    card = np.zeros(d_count, dtype=bool)
    rule = np.zeros(d_count, dtype=bool)
    role = np.full(d_count, -1, dtype=np.int64)

    # The labelled rows of these deals.
    rows = np.concatenate([labels.rows[labels.row_start[k] : labels.row_start[k + 1]] for k in picks])
    owner = np.repeat(np.arange(len(picks)), [labels.row_start[k + 1] - labels.row_start[k] for k in picks])
    at = start[owner] + rows["decision"]
    if np.any(obs["seat"][at] != rows["seat"]) or np.any(~play[at]):
        raise ValueError("a row does not stand at a card decision of its seat")
    n = rows["n"].astype(np.int64)
    shares = soft_shares(rows["means"], rows["probs"], n, t)
    to_net = obs["to_net"]
    k = np.arange(MAX_LEGAL)
    legal = k[None, :] < n[:, None]
    r_idx, c_idx = np.nonzero(legal)
    net_slot = to_net[at[r_idx], rows["slots"][r_idx, c_idx]]
    if not obs["mask"][at[r_idx], net_slot].all():
        raise ValueError("a labelled card is not legal in the network's mask")
    target[at[r_idx], net_slot] = shares[r_idx, c_idx]
    means[at[r_idx], net_slot] = rows["means"][r_idx, c_idx]
    has_rule = rows["points"] != NO_SLOT
    ri = np.flatnonzero(has_rule)
    # Reading 2: the card the agent plays. Where the network's own draw was played the file does
    # not say what the search chose, and the points card stands for it: the search overrides it
    # in under 1% of these spots.
    plays = np.where(rows["own"][ri] == 0, rows["played"][ri], rows["points"][ri])
    target[at[ri]] = 0.0
    target[at[ri], to_net[at[ri], plays]] = 1.0
    rule_card = np.zeros(d_count, dtype=np.int64)
    rule_card[at[ri]] = to_net[at[ri], rows["points"][ri]]
    card[at] = True
    rule[at] = has_rule
    role[at] = rows["role"]

    # Seat-sequences: one per deal, seat and suit order. Within one, each decision's tokens
    # start with those of every earlier one.
    places = obs["places"]
    reordered = np.any(places != np.arange(4)[None, :], axis=1)
    key = (deal * 4 + obs["seat"].astype(np.int64)) * 2 + reordered
    order = np.lexsort((decision, key))
    key_sorted = key[order]
    new = np.ones(d_count, dtype=bool)
    new[1:] = key_sorted[1:] != key_sorted[:-1]
    group = np.cumsum(new) - 1
    first = np.flatnonzero(new)
    position = np.arange(d_count) - first[group]
    g, s = len(first), int(position.max()) + 1
    last = np.append(first[1:], d_count) - 1

    def padded(values, fill=0):
        out = np.full((g, s, *values.shape[1:]), fill, dtype=values.dtype)
        out[group, position] = values[order]
        return out

    n_tokens = obs["n_tokens"]
    p = max(int(n_tokens.max()), 1)
    tokens = obs["tokens"][order[last], :p]
    valid = np.zeros((g, s), dtype=bool)
    valid[group, position] = True

    def tensor(a, kind=None):
        out = torch.from_numpy(np.ascontiguousarray(a)).to(device)
        return out if kind is None else out.to(kind)

    return Batch(
        tokens=tensor(tokens, torch.long),
        points=tensor(padded(n_tokens), torch.long),
        state=tensor(padded(state)),
        mask=tensor(padded(obs["mask"], True)),
        valid=tensor(valid),
        card=tensor(padded(card)),
        held=tensor(padded(held)),
        king=tensor(padded(obs["king_call"])),
        defence=tensor(padded(defence)),
        rule=tensor(padded(rule)),
        rule_card=tensor(padded(rule_card)),
        target=tensor(padded(target)),
        means=tensor(padded(means)),
        role=tensor(padded(role, -1)),
    )


# ---- the variants ----


class DefenceHead(nn.Module):
    """Variant 2: `tarok-c4`'s network and a second policy output for the defenders' cards,
    first a copy of the policy output."""

    def __init__(self, net):
        super().__init__()
        self.net = net
        self.defence = copy.deepcopy(net.heads.policy)

    def forward(self, batch: Batch):
        """(the network's outputs, the logits the variant plays by)."""
        p = batch.tokens.shape[1]
        h = self.net.norm(self.net.trunk_deals(batch.tokens, batch.points, batch.state)[:, p:])
        out = self.net.heads(h, batch.mask)
        own = mask_logits(self.defence(h), batch.mask)
        play = batch.defence & (batch.state[..., PLAY] > 0.5)
        return out, torch.where(play[..., None], own, out.logits)


def build_variant(variant: str, ref: nn.Module) -> nn.ModuleDict:
    """The networks of a variant, copies of `ref` that learn (`ref` itself may be frozen)."""
    if variant == "one":
        nets = {"main": copy.deepcopy(ref)}
    elif variant == "defence-head":
        nets = {"main": DefenceHead(copy.deepcopy(ref))}
    elif variant == "two-networks":
        nets = {"main": copy.deepcopy(ref), "defence": copy.deepcopy(ref)}
    else:
        raise ValueError(f"unknown variant '{variant}': use one of {VARIANTS}")
    return nn.ModuleDict(nets).requires_grad_(True)


def passes(variant: str, nets: nn.ModuleDict, batch: Batch):
    """One forward pass after another: (outputs, logits, the decisions this network answers for).
    A generator, so two networks need not be on the graphics card's memory at the same time."""
    if variant == "one":
        out = nets["main"].forward_deals(batch.tokens, batch.points, batch.state, batch.mask)
        yield out, out.logits, batch.valid
        return
    if variant == "defence-head":
        out, logits = nets["main"](batch)
        yield out, logits, batch.valid
        return
    defence_play = batch.defence & (batch.state[..., PLAY] > 0.5)
    for name, where in (("main", ~defence_play), ("defence", defence_play)):
        out = nets[name].forward_deals(batch.tokens, batch.points, batch.state, batch.mask)
        yield out, out.logits, batch.valid & where


def variant_logits(variant: str, nets: nn.ModuleDict, batch: Batch) -> torch.Tensor:
    """The logits the variant plays by."""
    played = None
    for _, logits, where in passes(variant, nets, batch):
        played = logits if played is None else torch.where(where[..., None], logits, played)
    return played


# ---- the losses ----


def masked_log_softmax(logits):
    """log_softmax with 0, not -inf, at the illegal slots (their share is 0)."""
    logp = torch.log_softmax(logits, dim=-1)
    return torch.where(torch.isfinite(logits), logp, torch.zeros_like(logp))


def pass_terms(o, logits, where, ref_out, batch: Batch) -> dict:
    """The share of one pass in each loss term: its decisions, over the number of the whole batch's."""
    logp = masked_log_softmax(logits)
    ref_logp = masked_log_softmax(ref_out.logits)
    ref_p = torch.softmax(ref_out.logits, dim=-1)

    def mean(per_decision, which):
        which = which & batch.valid
        return per_decision[which & where].sum() / which.sum().clamp(min=1)

    legal = batch.mask & torch.isfinite(ref_out.logits)
    value = ((o.value - ref_out.value) ** 2).mean(-1)
    q = (((o.q - ref_out.q) ** 2) * legal).sum(-1) / legal.sum(-1).clamp(min=1)
    partner = F.kl_div(torch.log_softmax(o.partner, -1), torch.log_softmax(ref_out.partner, -1), log_target=True, reduction="none").sum(-1)
    cards = F.kl_div(torch.log_softmax(o.cards, -1), torch.log_softmax(ref_out.cards, -1), log_target=True, reduction="none").sum((-1, -2))
    return {
        "card": mean(-(batch.target * logp).sum(-1), batch.card),
        "held": mean((ref_p * (ref_logp - logp)).sum(-1), batch.held),
        "aux": mean(value + q + partner + cards / C.N_CARDS, ~batch.king),
    }


def losses(variant: str, nets: nn.ModuleDict, ref_out, batch: Batch, weights: dict | None = None) -> dict:
    """The loss terms of a batch, each a mean over its decisions. With `weights` (the `[learn]`
    table) each pass is sent backward before the next starts: the gradients add up to those of
    `total_loss`, and only one network's pass is in memory. The terms are then plain numbers."""
    sums = {}
    for o, logits, where in passes(variant, nets, batch):
        terms = pass_terms(o, logits, where, ref_out, batch)
        if weights is not None:
            total_loss(terms, weights).backward()
            terms = {k: v.detach() for k, v in terms.items()}
        for k, v in terms.items():
            sums[k] = sums.get(k, 0.0) + v
    return sums


def total_loss(terms: dict, cfg: dict) -> torch.Tensor:
    return terms["card"] + cfg["held_weight"] * terms["held"] + cfg["aux_weight"] * terms["aux"]


# ---- the measures on held-back labels ----


@torch.no_grad()
def measure(variant: str, nets, ref, observer, labels: Labels, picks: np.ndarray, t: float, device, deals_per_batch: int) -> dict:
    """Criteria 5, 6 and 10 on the deals `picks`, for the variant and for `tarok-c4`."""
    sums = {
        "card_rows": 0,
        "ce_variant": 0.0,
        "ce_c4": 0.0,
        "value_variant": 0.0,
        "value_c4": 0.0,
        "played_variant": 0.0,
        "played_c4": 0.0,
        "held": np.zeros(len(C.PHASES)),
        "held_same": np.zeros(len(C.PHASES)),
        "rule_rows": np.zeros(len(ROLE_NAMES)),
        "rule_against_variant": np.zeros(len(ROLE_NAMES)),
        "rule_against_c4": np.zeros(len(ROLE_NAMES)),
    }
    for i in range(0, len(picks), deals_per_batch):
        part = picks[i : i + deals_per_batch]
        batch = make_batch(observe(observer, labels, part), labels, part, t, device)
        ref_out = ref.forward_deals(batch.tokens, batch.points, batch.state, batch.mask)
        logits = variant_logits(variant, nets, batch)
        card = batch.card & batch.valid
        legal_means = torch.where(batch.mask, batch.means, torch.zeros_like(batch.means))
        for name, lg in (("variant", logits), ("c4", ref_out.logits)):
            logp = masked_log_softmax(lg)
            sums[f"ce_{name}"] += float(-(batch.target * logp).sum(-1)[card].sum())
            sums[f"value_{name}"] += float((torch.softmax(lg, -1) * legal_means).sum(-1)[card].sum())
            top = lg.argmax(-1)
            sums[f"played_{name}"] += float(legal_means.gather(-1, top[..., None]).squeeze(-1)[card].sum())
            against = card & batch.rule & (top != batch.rule_card)
            for r in range(len(ROLE_NAMES)):
                sums[f"rule_against_{name}"][r] += int((against & (batch.role == r)).sum())
        for r in range(len(ROLE_NAMES)):
            sums["rule_rows"][r] += int((card & batch.rule & (batch.role == r)).sum())
        sums["card_rows"] += int(card.sum())
        held = batch.held & batch.valid & (batch.state[..., PLAY] < 0.5)  # criterion 6: before the cards
        same = logits.argmax(-1) == ref_out.logits.argmax(-1)
        for k in range(len(C.PHASES)):
            here = held & (batch.state[..., C.PHASE_BLOCK[0] + k] > 0.5)
            sums["held"][k] += int(here.sum())
            sums["held_same"][k] += int((here & same).sum())
    n = max(sums["card_rows"], 1)
    rows = np.maximum(sums["rule_rows"], 1)
    return {
        "card_rows": sums["card_rows"],
        "cross_entropy": {"variant": sums["ce_variant"] / n, "tarok-c4": sums["ce_c4"] / n},
        # The search's mean of the cards: drawn by the network's shares, and of its most likely
        # card. The bot plays the most likely card, so t is picked by `played_value`.
        "search_value": {"variant": sums["value_variant"] / n, "tarok-c4": sums["value_c4"] / n},
        "played_value": {"variant": sums["played_variant"] / n, "tarok-c4": sums["played_c4"] / n},
        "held_decisions": int(sums["held"].sum()),
        "held_same_share": float(sums["held_same"].sum() / max(sums["held"].sum(), 1)),
        "held_by_phase": {
            name: {"decisions": int(a), "same_share": float(b / a)}
            for name, a, b in zip(C.PHASES, sums["held"], sums["held_same"])
            if a
        },
        "points_rule": {
            ROLE_NAMES[r]: {
                "spots": int(sums["rule_rows"][r]),
                "against_variant": float(sums["rule_against_variant"][r] / rows[r]),
                "against_c4": float(sums["rule_against_c4"][r] / rows[r]),
            }
            for r in range(len(ROLE_NAMES))
        },
    }


# ---- export ----


def sha256(path) -> str:
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def exported_networks(variant: str, nets: nn.ModuleDict) -> dict:
    """name -> a plain network: `main`, and `defence` for the variants that play defence apart.
    For the second policy output, `defence` is the main network with that output in place."""
    if variant == "one":
        return {"main": nets["main"]}
    if variant == "defence-head":
        main = nets["main"].net
        defence = copy.deepcopy(main)
        defence.heads.policy.load_state_dict(nets["main"].defence.state_dict())
        return {"main": main, "defence": defence}
    return {"main": nets["main"], "defence": nets["defence"]}


def export(variant: str, nets, meta: dict, dtype, out_dir: Path, updates: int, checkpoint: Path) -> dict:
    out_dir.mkdir(parents=True, exist_ok=True)
    written = {}
    for name, net in exported_networks(variant, nets).items():
        data = dict(meta)
        data["updates"] = str(updates)
        data["checkpoint_sha256"] = sha256(checkpoint)
        # What was measured of `tarok-c4` (spec 036) was not measured of this network.
        data.pop("measured_rules", None)
        path = out_dir / f"{name}.safetensors"
        W.write(path, W.state_dict_arrays(net, dtype), data)
        written[name] = {"path": str(path), "sha256": sha256(path)}
    return written


# ---- the run ----


def load_config(path) -> dict:
    with open(path, "rb") as handle:
        cfg = tomllib.load(handle)
    run, learn = cfg["run"], cfg["learn"]
    if run["variant"] not in VARIANTS:
        raise ValueError(f"unknown variant '{run['variant']}': use one of {VARIANTS}")
    for key in ("temperature", "deals_per_batch", "steps", "lr", "lr_end", "grad_clip", "held_weight", "aux_weight"):
        if key not in learn:
            raise ValueError(f"[learn] needs '{key}'")
    return cfg


def deal_order(n: int, steps: int, per_batch: int, seed: int) -> np.ndarray:
    """The deals of every step: passes over all deals, each pass in its own random order. The
    same for every variant with the same seed (criterion 4)."""
    rng = np.random.default_rng([seed, 42])
    need = steps * per_batch
    passes = [rng.permutation(n) for _ in range(-(-need // n))]
    return np.concatenate(passes)[:need].reshape(steps, per_batch)


def eval_deals(held: int, ev: dict) -> tuple[np.ndarray, np.ndarray]:
    """(the deals of the final measure, the deals t is picked on): the last `pick_t_deals` held-back
    deals choose t and nothing else, so criteria 5, 6 and 10 are measured on others."""
    pick = min(int(ev["pick_t_deals"]), held // 2)
    return np.arange(held - pick), np.arange(held - pick, held)


class RunStopped(RuntimeError):
    """A check of the run's plan failed; the run gets a written review (D269)."""


def check_measure(m: dict) -> None:
    """The plan's two limits: nearer to the target than `tarok-c4` (criterion 5), and the same
    action before the cards in at least 98% of the decisions (criterion 6)."""
    ce = m["cross_entropy"]
    if not ce["variant"] < ce["tarok-c4"]:
        raise RunStopped(f"the cross-entropy {ce['variant']:.4f} is not below tarok-c4's {ce['tarok-c4']:.4f}")
    if m["held_same_share"] < 0.98:
        raise RunStopped(f"only {m['held_same_share']:.2%} of the decisions before the cards stayed the same")


def run(cfg: dict, root: Path, out: Path, steps: int | None = None, pick_t: float | None = None, partial: bool = False) -> dict:
    """The whole run. `pick_t`: a short run at that t, measured on the deals set apart for t.
    `partial`: take the labels that are there (the trial of 50 steps), not the config's counts."""
    import tarok_env

    r, learn, ev = cfg["run"], cfg["learn"], cfg["eval"]
    device = torch.device(r.get("device", "cuda") if torch.cuda.is_available() else "cpu")
    torch.manual_seed(int(r["seed"]))
    model_path = root / r["model"]
    ref, meta = W.load_network(model_path)
    tensors, _ = W.read(model_path)
    dtype = next(iter(tensors.values())).dtype
    ref = ref.to(device).eval()
    for p in ref.parameters():
        p.requires_grad_(False)
    nets = build_variant(r["variant"], ref).to(device).train()
    observer = tarok_env.Observer(model_path.read_bytes(), home_suits=True)
    counts = cfg["labels"]

    def read(name, count, contract="natural"):
        part = read_labels(root / name, None if partial else int(count))
        if not np.isin(part.deals["contract"], CONTRACT_CODES[contract]).all():
            raise ValueError(f"{name}: not every deal is a {contract} deal")
        return part

    train = read(r["train_labels"], counts["train_deals"])
    held = read(r["held_labels"], counts["held_deals"])
    # D338: klop and berač. They are learned with the rest and measured apart, so that criteria
    # 5, 6 and 10 stay measures of the contracts the network bids itself.
    extra = cfg["extra"]
    train = join_labels([train] + [read(x["train_labels"], x["train_deals"], name) for name, x in extra.items()])
    held_extra = {name: read(x["held_labels"], x["held_deals"], name) for name, x in extra.items()} if pick_t is None else {}
    steps = int(learn["steps"]) if steps is None else steps
    per_batch = int(learn["deals_per_batch"])
    t = float(learn["temperature"]) if pick_t is None else pick_t
    order = deal_order(len(train), steps, per_batch, int(r["seed"]))
    opt = torch.optim.AdamW(nets.parameters(), lr=float(learn["lr"]), weight_decay=float(learn.get("weight_decay", 0.0)))
    lr0, lr1 = float(learn["lr"]), float(learn["lr_end"])
    final_picks, t_picks = eval_deals(len(held), ev)
    eval_picks = final_picks[: int(ev["deals"])]
    if pick_t is not None:
        final_picks = t_picks
    elif partial:
        final_picks = eval_picks
    every = int(ev.get("every", 0))
    out.mkdir(parents=True, exist_ok=True)
    log = open(out / "log.jsonl", "w", encoding="utf-8")
    started = time.time()
    timing = {"observe": 0.0, "batch": 0.0, "learn": 0.0}
    peak = 0
    for step in range(steps):
        lr = lr0 + (lr1 - lr0) * step / max(steps - 1, 1)
        for group in opt.param_groups:
            group["lr"] = lr
        picks = order[step]
        t0 = time.time()
        obs = observe(observer, train, picks)
        t1 = time.time()
        batch = make_batch(obs, train, picks, t, device)
        t2 = time.time()
        with torch.no_grad():
            ref_out = ref.forward_deals(batch.tokens, batch.points, batch.state, batch.mask)
        opt.zero_grad(set_to_none=True)
        terms = losses(r["variant"], nets, ref_out, batch, learn)
        loss = total_loss(terms, learn)
        norm = torch.nn.utils.clip_grad_norm_(nets.parameters(), float(learn["grad_clip"]))
        if not (math.isfinite(float(loss)) and math.isfinite(float(norm))):
            log.flush()
            raise RunStopped(f"step {step + 1}: the loss is {float(loss)}, the gradient norm {float(norm)}")
        opt.step()
        if device.type == "cuda":
            torch.cuda.synchronize()
            peak = max(peak, torch.cuda.max_memory_allocated())
        t3 = time.time()
        timing["observe"] += t1 - t0
        timing["batch"] += t2 - t1
        timing["learn"] += t3 - t2
        entry = {
            "step": step + 1,
            "lr": lr,
            "loss": float(loss),
            **{k: float(v) for k, v in terms.items()},
            "grad_norm": float(norm),
            "decisions": batch.decisions,
            "seconds": time.time() - started,
        }
        log.write(json.dumps(entry) + "\n")
        if every and (step + 1) % every == 0 and step + 1 < steps:
            nets.eval()
            m = measure(r["variant"], nets, ref, observer, held, eval_picks, t, device, per_batch)
            nets.train()
            log.write(json.dumps({"step": step + 1, "measure": m}) + "\n")
            log.flush()
            check_measure(m)  # before the save, so the last good weights stay
            # The weights so far, so a crash does not lose the run.
            torch.save({"variant": r["variant"], "state": nets.state_dict(), "config": cfg, "steps": step + 1}, out / "checkpoint.pt")
    nets.eval()
    checkpoint = out / "checkpoint.pt"
    torch.save({"variant": r["variant"], "state": nets.state_dict(), "config": cfg, "steps": steps}, checkpoint)
    final = measure(r["variant"], nets, ref, observer, held, final_picks, t, device, per_batch)
    final["set_contracts"] = {
        name: measure(r["variant"], nets, ref, observer, part, np.arange(len(part)), t, device, per_batch)
        for name, part in held_extra.items()
    }
    written = export(r["variant"], nets, meta, dtype, out / "weights", steps, checkpoint)
    summary = {
        "variant": r["variant"],
        "steps": steps,
        "deals_per_batch": per_batch,
        "temperature": t,
        "seconds": time.time() - started,
        "seconds_per_step": {k: v / steps for k, v in timing.items()},
        "peak_gpu_bytes": int(peak),
        "device": str(device),
        "measure": final,
        "weights": written,
    }
    log.write(json.dumps({"summary": summary}) + "\n")
    log.close()
    (out / "summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    return summary


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Spec 042: learn from the search's labels.")
    parser.add_argument("config")
    parser.add_argument("--out", required=True, help="the run's folder")
    parser.add_argument("--steps", type=int, default=None, help="fewer steps than the config, for the trial")
    parser.add_argument("--pick-t", type=float, default=None, help="a short run at this t, measured on the deals set apart for t")
    parser.add_argument("--partial", action="store_true", help="take the labels that are there; for the trial only")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parents[3]), help="the repository")
    args = parser.parse_args(argv)
    cfg = load_config(args.config)
    summary = run(cfg, Path(args.root), Path(args.out), args.steps, args.pick_t, args.partial)
    print(json.dumps({k: summary[k] for k in ("variant", "steps", "seconds", "seconds_per_step", "peak_gpu_bytes")}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
