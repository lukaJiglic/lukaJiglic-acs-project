"""Guided bids (spec 039): the trainer tries a contract the network has dropped.

A network that gives a contract a probability of 1e-6 never samples it, so it never learns
what it is worth. Here the trainer bids it for one trained seat of some deals:

- At a trained seat's first bid, if its hand passes the hand score (`hand_score.py`) and the
  contract is legal, the deal has its candidate: the first such seat, at most one per deal.
  With probability `share` the candidate bids the contract. The draw comes from a generator of
  its own, made from the run's seed.
- If the guided seat wins the auction, it names the contract at the contract choice.
- Every other action of the deal is the network's own.

The stored log-probability is the network's (reading 3): the loss treats the bid as the network's
own choice, so a bid that did better than the critic expected is raised. With the true behaviour
probability the weight of such a sample would be about 1e-6 and nothing would be learnt.

Part 5: `margin` raises the score's threshold, for the guided bids and for the logs. `loss`,
`floor` and `floor_weight` say how the bid is learnt (`ppo.guided_policy_loss`). A picked hand is a
trained seat's first bid on a hand that passes, with the contract legal, guided or not.
"""

from __future__ import annotations

import numpy as np
import torch

from . import contract as C
from . import ppo
from .hand_score import HandScore

BID_FIRST = C.ACTION_GROUPS["BID"][0]
BIDDING = C.PHASE_BLOCK[0] + C.PHASES.index("bidding")
CONTRACT_CHOICE = C.PHASE_BLOCK[0] + C.PHASES.index("contract choice")
OWN_HAND = C.STATE_BLOCKS["A1"]
NONE = -1


class GuidedBids:
    def __init__(self, cfg_guided: dict, score: HandScore, n_tables: int, seed: int):
        self.share = float(cfg_guided["share"])
        self.slot = BID_FIRST + C.BIDS.index(cfg_guided["contract"])
        self.contract = C.BIDS.index(cfg_guided["contract"]) - 1  # the engine's ladder index: BIDS opens with "naprej"
        score.threshold += float(cfg_guided["margin"])  # part 5: the trainer loads the score for this guide alone
        self.hand_score = score
        self.loss = ppo.GuidedLoss(
            self.slot, cfg_guided["loss"] == "anchored", float(cfg_guided["floor"]), float(cfg_guided["floor_weight"])
        )
        self.last_logp = None  # the mean log-probability of the bid on the picked hands, one log earlier
        self.rng = np.random.default_rng([seed, 39])
        # Per table, for the deal it plays.
        self.seat = np.full(n_tables, NONE, dtype=np.int64)  # the guided seat
        self.candidate = np.zeros(n_tables, dtype=bool)  # the deal had its candidate
        self.has_bid = np.zeros((n_tables, 4), dtype=bool)  # the seat made its first bid
        self.last_bidder = np.full(n_tables, NONE, dtype=np.int64)  # the last seat that took the contract's slot
        self._clear()

    def _clear(self) -> None:
        self.candidates = 0
        self.bids = 0
        # (deals, declarer wins, the declarer's reward summed) where the contract was played,
        # after a guided bid, after a trained seat's own in a deal without one, and after the bid of
        # another seat in a deal with one. The last group is a reaction to a bid the network would
        # not have made, so it is no sign that the network found the contract itself.
        self.played = {"guided": [0, 0, 0.0], "own": [0, 0, 0.0], "reaction": [0, 0, 0.0]}
        self.deals = 0
        self.spots = 0  # trained first bids on a hand that passes, the contract legal
        self.chance = 0.0  # the network's probability of the contract there, summed
        self.logps = []  # there, the network's log-probability of the contract
        self.most_likely = 0  # the spots where it is the network's most likely bid
        self.won = 0  # contract choices of a trained seat that won the auction with the contract
        self.naming = 0.0  # the network's probability of naming it there, summed

    @staticmethod
    def _own_logp(logits: torch.Tensor, slot: int) -> np.ndarray:
        """The network's own log-probability of the slot: what a guided bid is stored with (reading 3)."""
        return torch.log_softmax(logits, dim=-1)[:, slot].cpu().numpy()

    def act(self, rows, seat, obs_rows, own, action, logp, logits) -> tuple:
        """The actions with the guided bids in place: (action, logp, guided, picked). With part 5 a
        picked row is stored with the network's log-probability of the contract: `bid_logp`.

        rows, seat: the table and the seat of each row. obs_rows: the rows' observation. own: rows
        of trained seats whose deal is stored. action, logp, logits: what the network chose.
        """
        guided = np.zeros(len(rows), dtype=bool)
        picked = np.zeros(len(rows), dtype=bool)
        bid_logp = np.zeros(len(rows), dtype=np.float32)
        state = obs_rows["state"]
        legal = obs_rows["mask"][:, self.slot]
        bidding = state[:, BIDDING] > 0.5
        first = bidding & ~self.has_bid[rows, seat]
        self.has_bid[rows[bidding], seat[bidding]] = True

        spots = np.flatnonzero(first & own & legal)
        if len(spots):
            start, width = OWN_HAND
            spots = spots[self.hand_score.passes(state[spots, start : start + width])]
        if len(spots):
            at = torch.from_numpy(spots).to(logits.device)
            chance = torch.softmax(logits[at], dim=-1)
            self.logps.append(self._own_logp(logits[at], self.slot))
            bid_logp[spots] = self.logps[-1]
            picked[spots] = True
            self.spots += len(spots)
            self.chance += float(chance[:, self.slot].double().sum())
            self.most_likely += int((chance.argmax(dim=-1) == self.slot).sum())
            new = spots[~self.candidate[rows[spots]]]
            self.candidate[rows[new]] = True
            self.candidates += len(new)
            taken = new[self.rng.random(len(new)) < self.share]
            self.seat[rows[taken]] = seat[taken]
            self.bids += len(taken)
            guided[taken] = True
        # A seat that won the auction with the contract chooses what to play.
        choice = np.flatnonzero((state[:, CONTRACT_CHOICE] > 0.5) & own & legal & (self.last_bidder[rows] == seat))
        if len(choice):
            at = torch.from_numpy(choice).to(logits.device)
            self.won += len(choice)
            self.naming += float(torch.softmax(logits[at], dim=-1)[:, self.slot].double().sum())
        # The guided seat won the auction: it names the contract.
        guided |= (state[:, CONTRACT_CHOICE] > 0.5) & (self.seat[rows] == seat) & legal

        if guided.any():
            index = np.flatnonzero(guided)
            action = action.copy()
            action[index] = self.slot
            logp = logp.clone()
            at = torch.from_numpy(index).to(logits.device)
            logp[at] = torch.as_tensor(self._own_logp(logits[at], self.slot), dtype=logp.dtype, device=logp.device)
        taken = (bidding | (state[:, CONTRACT_CHOICE] > 0.5)) & (action == self.slot)
        self.last_bidder[rows[taken]] = seat[taken]
        self.bid_logp = bid_logp
        return action, logp, guided, picked

    def count(self, stored, reward, trained, env) -> None:
        """Count the stored deals that just ended. reward, trained: (deals, 4)."""
        self.deals += len(stored)
        if not hasattr(env, "finished_contracts"):  # the mock plays no contracts
            return
        contracts, wins = env.finished_contracts[stored], env.finished_declarer_wins[stored]
        for i in np.flatnonzero(contracts == self.contract):
            declarer = self.last_bidder[stored[i]]
            if declarer == NONE:
                raise RuntimeError(f"table {stored[i]} played the guided contract and no seat bid it")
            if not trained[i, declarer]:
                continue
            seat = self.seat[stored[i]]
            row = self.played["own" if seat == NONE else "guided" if seat == declarer else "reaction"]
            row[0] += 1
            row[1] += int(wins[i] == 1)
            row[2] += float(reward[i, declarer])

    @staticmethod
    def advantage_stats(deals) -> dict:
        """What the loss learns from at the guided actions (spec 039, part 4): the mean advantage in
        points, before its normalisation, at the bids and at the namings, and how many there were.

        The declarer's entry cannot show whether a warm-up has worked: a few deals with stacked
        kontras carry its mean, and it says nothing about what the critic expects, which is what the loss uses.
        """
        naming = deals.state[:, :, CONTRACT_CHOICE] > 0.5
        stats = {}
        for name, at in (("bid", deals.guided & ~naming), ("naming", deals.guided & naming)):
            count = int(at.sum())
            stats[f"guided/{name}_advantage"] = float(deals.advantage[at].sum(dtype=np.float64)) * C.REWARD_SCALE / max(count, 1)
            stats[f"guided/{name}_advantage_count"] = float(count)
        return stats

    def new_deals(self, tables) -> None:
        """The deals of these tables ended: the next ones start."""
        self.seat[tables] = NONE
        self.candidate[tables] = False
        self.has_bid[tables] = False
        self.last_bidder[tables] = NONE

    def stats(self) -> dict:
        """The log of spec 039, criterion 7, over the deals since the last call. Entries are in points."""
        spots = max(self.spots, 1)
        stats = {
            "guided/candidates": float(self.candidates),
            "guided/bids": float(self.bids),
            "guided/deal_share": self.bids / max(self.deals, 1),
            "guided/spots": float(self.spots),
            "guided/probability": self.chance / spots,
            "guided/most_likely_share": self.most_likely / spots,
            "guided/won": float(self.won),
            "guided/naming_probability": self.naming / max(self.won, 1),
        }
        if self.logps:  # criterion 22; without a picked hand there is no number to log
            logp = np.concatenate(self.logps).astype(np.float64)
            mean = float(logp.mean())
            stats["guided/logp_mean"] = mean
            stats["guided/logp_min"] = float(logp.min())
            stats["guided/under_floor"] = float((logp < np.log(self.loss.floor)).mean())
            if self.last_logp is not None:
                stats["guided/logp_change"] = mean - self.last_logp
            self.last_logp = mean
        for who, (played, won, reward) in self.played.items():
            stats[f"guided/{who}_played"] = float(played)
            stats[f"guided/{who}_win_rate"] = won / max(played, 1)
            stats[f"guided/{who}_entry"] = reward * C.REWARD_SCALE / max(played, 1)
        self._clear()
        return stats
