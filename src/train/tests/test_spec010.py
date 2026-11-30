"""Spec 010, criterion 61: the monitors the training check on flow C reports.

The share of each contract and the klop rate are the "deals/contract_<name>" monitors of
spec 008 (klop is listed when it occurs). New here: the radelci per deal.
- "deals/radelci_given": radelci given per deal. A deal gives every seat one after klop,
  a contract from berač up, or any valat (spec 010, criterion 26; D164); so 4 or 0 per deal.
- "deals/radelci_held": the radelci the four seats hold at the start of the deal, read from
  G3 (each seat's count / 3, capped at 1; so a count above 3 reads as 3).
Written before the code (D73).
"""

import numpy as np
import pytest

from tarok_train import contract as C
from tarok_train import ppo, rollout


def state_row(contract: int, role: int, g3: list[float]) -> np.ndarray:
    state = np.zeros(C.STATE_FEATURES, dtype=np.float32)
    for block, entry in (("B1", C.PHASES.index("play")), ("B2", contract), ("B4", role)):
        state[C.STATE_BLOCKS[block][0] + entry] = 1.0
    start, width = C.STATE_BLOCKS["G3"]
    state[start : start + width] = g3
    return state


def test_c61_radelci_per_deal_of_a_hand_built_batch():
    store = rollout.Rollout(zero_sum=True)
    declarer, opponent = C.ROLES.index("declarer"), C.ROLES.index("opponent")
    valat = C.SCORE_PARTS.index("valat")
    game = C.SCORE_PARTS.index("game")

    def deal(table, contract, g3, part, value):
        """One finished deal with all four seats stored; seat 0 declares (klop: no declarer)."""
        n = 4
        tokens = np.zeros((n, C.MAX_TOKENS, 5), dtype=np.int16)
        tokens[:, 0, 0] = C.EVENT_GROUPS["BOS"][0]
        roles = [declarer, opponent, opponent, opponent]
        if contract == C.BIDS.index("klop"):
            roles = [C.ROLES.index("no teams")] * 4
        # G3 is in relative seat order: seat s sees the counts rotated by s.
        state = np.stack([state_row(contract, roles[seat], list(np.roll(g3, -seat))) for seat in range(n)])
        store.add(
            tokens=tokens,
            tables=np.full(n, table),
            seat=np.arange(n),
            deal=np.zeros(n, dtype=np.int64),
            n_tokens=np.full(n, 20),
            state=state,
            mask=np.ones((n, C.N_ACTIONS), dtype=bool),
            critic_extra=np.zeros((n, C.CRITIC_EXTRA), dtype=np.float32),
            partner_target=np.zeros(n, dtype=np.int64),
            card_target=np.zeros((n, C.N_CARDS), dtype=np.int64),
            action=np.zeros(n, dtype=np.int64),
            logp=np.zeros(n, dtype=np.float32),
            value=np.zeros((n, C.N_SCORE_PARTS), dtype=np.float32),
        )
        parts = np.zeros((1, 4, C.N_SCORE_PARTS), dtype=np.float32)
        parts[0, :, part] = [value, -value / 3, -value / 3, -value / 3]
        store.finish([table], [0], parts.sum(axis=-1), parts)

    third = 1.0 / 3.0
    # Table 0: klop; seat 0 holds one radelc. Gives four.
    deal(0, C.BIDS.index("klop"), [third, 0, 0, 0], game, 0.0)
    # Table 1: tri with a silent valat (the valat part pays). Gives four.
    deal(1, C.BIDS.index("tri"), [0, 0, 0, 0], valat, 0.5)
    # Table 2: dve, won; seats 0 and 1 hold two and one. Gives none.
    deal(2, C.BIDS.index("dve"), [2 * third, third, 0, 0], game, 0.2)
    # Table 3: berač, lost. Gives four.
    deal(3, C.BIDS.index("berac"), [0, 0, 0, 0], game, -0.7)
    stats = ppo.deal_stats(store.take())
    assert stats["deals/count"] == 4.0
    assert stats["deals/contract_klop"] == 0.25
    assert stats["deals/radelci_given"] == pytest.approx(3.0)
    assert stats["deals/radelci_held"] == pytest.approx(1.0)


def test_c52_barvni_valat_keeps_the_talon_of_its_exchange_in_possible_places():
    """A raised barvni valat had a talon exchange (review of criteria 46 to 60): in the play
    "out of play" is possible only where a hidden discard can be, as in solo tri; in berač
    and valat as a contract it is possible for every unseen card."""
    import torch

    declarer = C.ROLES.index("declarer")

    def places(contract):
        row = state_row(C.BIDS.index(contract), declarer, [0, 0, 0, 0])
        return ppo.possible_places(torch.from_numpy(row)[None])[0]

    barvni, solo_tri = places("barvni valat"), places("solo tri")
    assert torch.equal(barvni, solo_tri)
    assert not barvni[:, 0].all()  # the declarer: no card out of play after its own exchange
    for contract in ("klop", "berac", "solo brez", "odprti berac", "valat"):
        assert places(contract)[:, 0].all(), contract
