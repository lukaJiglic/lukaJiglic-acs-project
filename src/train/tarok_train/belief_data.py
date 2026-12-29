"""Spec 044, part 2: the deals the belief network learns from, as network inputs.

`src/bots/src/bin/belief_deals.rs` writes the deals: the actions, who played each seat and where
every card lay when the first card was led. An unseen card lies there until it is played, so that
is the true answer at every card decision. `tarok_env.Observer` rebuilds the seat's own input.

`card_facts`, `seat_facts` and `table_facts` turn that input (the state vector and the event
tokens, all of form "flat") into the rows of form "cards". They read nothing else, so form
"cards" knows nothing that "flat" does not (criterion 8). It leaves out the order of the bids and the
earlier bids of a seat (`docs/encoding.md`, section 9b).
"""

from __future__ import annotations

from dataclasses import dataclass, fields
from pathlib import Path

import numpy as np
import torch

from . import contract as C

MAGIC = b"S044"
VERSION = 1
OUT = 4  # the place of a card no seat holds
AGENTS = (0, 8)  # the codes of the agents with a search in `who`

DEAL_DTYPE = np.dtype(
    [
        ("index", "<u4"),
        ("seed", "<u8"),
        ("dealer", "u1"),
        ("n_actions", "u1"),
        ("negative", "u1"),
        ("zero", "u1"),
        ("who", "u1", (4,)),
        ("places", "u1", (C.N_CARDS,)),
        ("actions", "u1", (192,)),
    ]
)

PLAY = C.PHASE_BLOCK[0] + C.PHASES.index("play")
PLAY_SLOT = C.ACTION_GROUPS["PLAY"][0]


def read_deals(folder, count: int) -> np.ndarray:
    """The first `count` deals of a folder, in their order."""
    parts, have = [], 0
    for path in sorted(Path(folder).glob("part-*.bin")):
        data = path.read_bytes()
        if data[:4] != MAGIC:
            raise ValueError(f"{path}: not a part of spec 044 (no {MAGIC!r})")
        version, n = np.frombuffer(data[4:12], dtype="<u4")
        if version != VERSION or len(data) != 12 + int(n) * DEAL_DTYPE.itemsize:
            raise ValueError(f"{path}: version {version}, {len(data)} bytes for {n} deals")
        parts.append(np.frombuffer(data[12:], dtype=DEAL_DTYPE))
        have += int(n)
        if have >= count:
            break
    if have < count:
        raise ValueError(f"{folder}: {have} deals, {count} are needed")
    deals = np.concatenate(parts)[:count]
    if not np.array_equal(deals["index"], np.arange(count)):
        raise ValueError(f"{folder}: the deals are not 0, 1, 2 ... without a gap")
    return deals


@dataclass
class Rows:
    """The card decisions of some deals, one row each, by seat and then in time."""

    deal: np.ndarray  # (D,) the row in the deals given
    decision: np.ndarray  # (D,) the action's index in the deal
    seat: np.ndarray  # (D,)
    legal: np.ndarray  # (D,) the number of legal cards
    net_card: np.ndarray  # (D, 54) the network's index of each real card
    tokens: torch.Tensor  # (D, P, 5)
    n_tokens: torch.Tensor  # (D,)
    state: torch.Tensor  # (D, 1382)
    target: torch.Tensor  # (D, 54) the true place by the network's card index: 0 out of play, 1-3
    group: torch.Tensor  # (D,) the seat-sequence, rising
    step: torch.Tensor  # (D,) the place in it

    def to(self, device) -> "Rows":
        moved = {}
        for f in fields(self):
            x = getattr(self, f.name)
            moved[f.name] = x.to(device, non_blocking=True) if isinstance(x, torch.Tensor) else x
        return Rows(**moved)

    def __len__(self) -> int:
        return len(self.deal)

    def parts(self, size: int):
        """The rows in pieces of at most `size` (at least one seat-sequence), none cut inside one."""
        starts = torch.nonzero(self.step == 0).squeeze(1).tolist() + [len(self)]
        a = 0
        for start, end in zip(starts, starts[1:]):
            if end - a > size and start > a:
                yield self._slice(a, start)
                a = start
        yield self._slice(a, len(self))

    def _slice(self, a: int, b: int) -> "Rows":
        cut = {f.name: getattr(self, f.name)[a:b] for f in fields(self)}
        cut["group"] = cut["group"] - cut["group"][0]
        return Rows(**cut)


def make_rows(observer, deals: np.ndarray) -> Rows:
    """Every card decision of the deals, of all four seats."""
    o = observer.observe(
        np.ascontiguousarray(deals["seed"]),
        np.ascontiguousarray(deals["dealer"]),
        np.ascontiguousarray(deals["actions"]),
    )
    at = np.flatnonzero(o["state"][:, PLAY] > 0.5)
    order = np.lexsort((o["decision"][at], o["seat"][at], o["deal"][at]))
    at = at[order]
    deal, seat = o["deal"][at], o["seat"][at].astype(np.int64)
    places = deals["places"][deal].astype(np.int64)
    real = np.where(places == OUT, 0, (places - seat[:, None]) % 4)
    net_card = o["to_net"][at][:, PLAY_SLOT : PLAY_SLOT + C.N_CARDS].astype(np.int64) - PLAY_SLOT
    target = np.empty_like(real)
    np.put_along_axis(target, net_card, real, axis=1)
    key = deal * 4 + seat
    first = np.append(True, key[1:] != key[:-1])
    group = np.cumsum(first) - 1
    step = np.arange(len(at)) - np.flatnonzero(first)[group]
    n_tokens = o["n_tokens"][at]
    return Rows(
        deal=deal,
        decision=o["decision"][at],
        seat=seat,
        legal=o["mask"][at].sum(axis=1),
        net_card=net_card,
        tokens=torch.from_numpy(o["tokens"][at, : int(n_tokens.max())].astype(np.int64)),
        n_tokens=torch.from_numpy(n_tokens),
        state=torch.from_numpy(o["state"][at]),
        target=torch.from_numpy(target),
        group=torch.from_numpy(group),
        step=torch.from_numpy(step),
    )


# ---- the facts of form "cards" ----


def block(state, name: str, *shape):
    start, width = C.STATE_BLOCKS[name]
    x = state[:, start : start + width]
    return x.reshape(len(state), *shape) if shape else x


def unseen(state):
    """(D, 54): the cards the guess is about (block F4)."""
    return block(state, "F4") > 0.5


def possible(state):
    """(D, 54, 4): the places a card may lie at, as far as the state says.

    Once the talon is shown only a hidden discard is out of play and unseen. The declarer knows its
    own, and no king is ever put down. A tarok is shown when it is, unless rule S14 b is on."""
    cannot = block(state, "F2", 3, C.N_CARDS) > 0.5
    holds = block(state, "F3", 3, C.N_CARDS) > 0.5
    known = holds.any(1, keepdim=True)
    seats = torch.where(known, holds, ~cannot)
    shown = block(state, "A4").sum(1, keepdim=True) > 0.5
    declares = block(state, "B4")[:, :1] > 0.5
    never = declares.repeat(1, C.N_CARDS)
    never[:, : C.N_TAROKS] |= block(state, "G2")[:, :1] < 0.5
    never[:, list(C.KINGS)] = True
    out = ~known & ~(shown & never)[:, None]
    return torch.cat([out, seats], dim=1).transpose(1, 2)


# (name, columns) of one card's row, in order.
CARD_FACTS = (
    ("own", 1),
    ("played by", 4),
    ("on the table", 3),
    ("talon shown", 1),
    ("taken", 1),
    ("own discard", 1),
    ("discard shown", 1),
    ("klop talon", 1),
    ("cannot hold", 3),
    ("holds", 3),
    ("unseen", 1),
    ("own highest", 1),
    ("trick", 12),
    ("position", 4),
    ("won", 1),
    ("talon place", 6),
    ("called suit", 1),
    ("called king", 1),
)
CARD_WIDTH = sum(n for _, n in CARD_FACTS)
SEAT_WIDTH = 7 + 13 + 4 + 5 + 1 + 11
TABLE_BLOCKS = ("B1", "B2", "B4", "B5", "B7", "C1", "D1", "D2", "D3", "E4", "G1", "G2")
TABLE_WIDTH = sum(C.STATE_BLOCKS[b][1] for b in TABLE_BLOCKS) + 13


def _events(tokens, group: str):
    """(is an event of the group, its number in the group)."""
    first, count = C.EVENT_GROUPS[group]
    n = tokens[..., 0] - first
    return (n >= 0) & (n < count), n


def _one_hot(rows, card, column, width: int, like):
    """(D, 54, width) with a 1 at each (row, card, column)."""
    out = torch.zeros(like.shape[0], C.N_CARDS, width, device=like.device, dtype=like.dtype)
    out[rows, card, column] = 1.0
    return out


def card_facts(state, tokens):
    """(D, 54, CARD_WIDTH), from the state and the tokens of form "flat" alone."""
    d = state.shape[0]

    def per_card(name, k):
        return block(state, name, k, C.N_CARDS).transpose(1, 2)

    is_play, card = _events(tokens, "PLAY")
    r, p = torch.nonzero(is_play, as_tuple=True)
    c, seat, trick, position = card[r, p], tokens[r, p, 1], tokens[r, p, 2], tokens[r, p, 3]
    # Who won a trick leads the next one; the leader of the trick on the table is in B9.
    leader = torch.full((d, 14), -1, device=state.device)
    led = position == 1
    leader[r[led], trick[led]] = seat[led]
    plays = is_play.sum(1)
    now = plays // 4 + 1  # the trick that is being played
    to_lead = block(state, "B9")
    rows = torch.arange(d, device=state.device)
    leader[rows, now] = torch.where(to_lead.sum(1) > 0.5, to_lead.argmax(1), leader[rows, now])
    won = torch.zeros(d, C.N_CARDS, 1, device=state.device, dtype=state.dtype)
    won[r, c, 0] = ((leader[r, trick + 1] == seat) & (trick < now[r])).to(state.dtype)

    is_talon, talon_card = _events(tokens, "TALON_SHOWN")
    tr, tp = torch.nonzero(is_talon, as_tuple=True)
    talon_place = (is_talon.cumsum(1) - 1)[tr, tp]

    suit = block(state, "B5")
    called_suit = torch.zeros(d, C.N_CARDS, 1, device=state.device, dtype=state.dtype)
    called_suit[:, C.N_TAROKS :, 0] = suit.repeat_interleave(8, dim=1)
    called_king = torch.zeros_like(called_suit)
    called_king[:, list(C.KINGS), 0] = suit
    return torch.cat(
        [
            per_card("A1", 1),
            per_card("A2", 4),
            per_card("A3", 3),
            per_card("A4", 1),
            per_card("A5", 1),
            per_card("A6", 1),
            per_card("A7", 1),
            per_card("A8", 1),
            per_card("F2", 3),
            per_card("F3", 3),
            per_card("F4", 1),
            per_card("F5", 1),
            _one_hot(r, c, trick - 1, 12, state),
            _one_hot(r, c, position - 1, 4, state),
            won,
            _one_hot(tr, talon_card[tr, tp], talon_place, 6, state),
            called_suit,
            called_king,
        ],
        dim=2,
    )


def seat_facts(state, tokens):
    """(D, 4, SEAT_WIDTH): roles, bids, counts, shown voids, what the seat announced."""
    d = state.shape[0]
    dealer = block(state, "B8", 2, 4)
    ones = [block(state, "B3"), block(state, "B6"), dealer[:, 0], dealer[:, 1]]
    ones += [block(state, "B9"), block(state, "C2"), block(state, "C3")]
    ones += [block(state, "E1"), block(state, "E2"), block(state, "E3"), block(state, "G3")]
    none = state.new_zeros(d, 1, 5)
    voids = torch.cat([none, block(state, "F1", 3, 5)], dim=1)
    most_taroks = torch.cat([state.new_zeros(d, 1), block(state, "F6")[:, 13:]], dim=1)
    said = state.new_zeros(d, 5, 11)  # the fifth row takes the events without a seat
    for name, offset in (("ANNOUNCE", 0), ("KONTRA", 5)):
        there, number = _events(tokens, name)
        r, p = torch.nonzero(there, as_tuple=True)
        said[r, tokens[r, p, 1], number[r, p] + offset] = 1.0
    columns = [torch.stack(ones, dim=2), block(state, "C4", 4, 13), voids, most_taroks[:, :, None], said[:, :4]]
    return torch.cat(columns, dim=2)


def table_facts(state):
    """(D, TABLE_WIDTH): contract, own role, trick, points, rules."""
    return torch.cat([block(state, b) for b in TABLE_BLOCKS] + [block(state, "F6")[:, :13]], dim=1)
