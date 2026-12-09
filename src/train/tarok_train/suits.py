"""Encoding version 2: the seat's canonical suit order (spec 034, D238).

The engine writes every observation in version 1 and gives, per row, the suit order of the
seat to act (`obs["suit_order"]`, an index of 24 orders). A network of version 2 reads the
rows mapped through the engine's own tables (`tarok_env.suit_tables()`), and the slot it
chooses is mapped back before the environment steps. The tables are the engine's mapping in
`src/engine/src/encode/suits.rs`; a Rust test holds the two equal.

The order comes from the hand the seat was dealt, so it is the same for every decision of a
seat in a deal: the token cache of a deal stays valid.
"""

import numpy as np

import tarok_env

from . import contract as C

# The arrays a version 2 network reads differently. seat, deal, n_tokens and partner_target
# do not depend on the suits.
MAPPED = ("tokens", "state", "mask", "critic", "card_target")


class SuitMap:
    """The engine's tables, and the mapping of observation rows and slots with them."""

    def __init__(self):
        tables = tarok_env.suit_tables()
        self.state = np.asarray(tables["state"], dtype=np.int64)
        self.critic = np.asarray(tables["critic"], dtype=np.int64)
        self.cards = np.asarray(tables["cards"], dtype=np.int64)
        self.slots = np.asarray(tables["slots"], dtype=np.int64)
        self.events = np.asarray(tables["events"], dtype=np.int64)
        widths = {
            "state": C.STATE_FEATURES,
            "critic": C.CRITIC_FEATURES,
            "cards": C.N_CARDS,
            "slots": C.N_ACTIONS,
            "events": C.N_EVENTS,
        }
        for name, width in widths.items():
            shape = getattr(self, name).shape
            if shape != (24, width):
                raise ValueError(f"the engine's suit table {name} has shape {shape}, not (24, {width})")

    def canonical(self, obs: dict) -> dict:
        """The rows of `obs` in each row's suit order: new arrays for the mapped ones, the others as given."""
        order = np.asarray(obs["suit_order"], dtype=np.int64)
        out = dict(obs)
        tokens = np.array(obs["tokens"], copy=True)
        tokens[..., 0] = self.events[order[:, None], tokens[..., 0].astype(np.int64)]
        out["tokens"] = tokens
        out["state"] = np.take_along_axis(obs["state"], self.state[order], axis=1)
        out["mask"] = np.take_along_axis(obs["mask"], self.slots[order], axis=1)
        if "critic" in obs:
            out["critic"] = np.take_along_axis(obs["critic"], self.critic[order], axis=1)
        if "card_target" in obs:
            out["card_target"] = np.take_along_axis(obs["card_target"], self.cards[order], axis=1)
        return out

    def real_slots(self, order, slots) -> np.ndarray:
        """The real slot of each canonical slot, row by row."""
        order = np.asarray(order, dtype=np.int64)
        return self.slots[order, np.asarray(slots, dtype=np.int64)]


_MAP = None


def suit_map() -> SuitMap:
    """The one map of this process (the tables never change)."""
    global _MAP
    if _MAP is None:
        _MAP = SuitMap()
    return _MAP


def for_version(version: int):
    """The map a network of encoding `version` needs: None for version 1."""
    if version not in C.ENCODING_VERSIONS:
        raise ValueError(f"no encoding version {version}: the versions are {C.ENCODING_VERSIONS}")
    return suit_map() if version == C.CANONICAL_VERSION else None
