"""The hand score of spec 039 (reading 2): which hands should try berač.

A fixed formula over a seat's own twelve cards: the number of taroks, the highest tarok, and
per suit the number of cards and the lowest and highest rank. The four suits count alike. It is
a logistic regression on the spots of the prize tool (`src/bots/src/bin/contract_prize.rs` with
`--spots`): the label is "berač beat the model's own bid over all redraws". A hand passes when
its score reaches the threshold. At threshold 0 the fit calls berač the better bid more often
than not.

The score chooses which hands a training run tries berač on. The product does not hold it and
the network never sees it.

Fit and test (cmd, from src\\train, venv active):

    python -m tarok_train.hand_score --fit fit.jsonl --test test.jsonl --out configs\\berac-score.json --source "..."
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import numpy as np

from . import contract as C

SUITS, SUIT_CARDS = 4, 8

# In this order in the score file.
FEATURES = (
    "taroks",  # the number of taroks
    "taroks squared",
    "top tarok",  # the highest tarok, I = 1 to škis = 22; 0 without a tarok
    "lowest ranks",  # summed over the suits held: the rank of the lowest card, 1 (weakest) to 8 (king)
    "highest ranks",  # the same of the highest card
    "highest ranks squared",  # the sum of the squares
    "lowest ranks squared",
    "suit lengths squared",  # the sum over the suits of the squared number of cards
    "voids",  # the number of suits without a card
)


def features(hands: np.ndarray) -> np.ndarray:
    """(n, 54) bool or 0/1, the cards held, to (n, 9) float64, in the order of FEATURES."""
    held = np.asarray(hands) > 0.5
    if held.ndim != 2 or held.shape[1] != C.N_CARDS:
        raise ValueError(f"hands must have the shape (n, {C.N_CARDS}), got {held.shape}")
    taroks = held[:, : C.N_TAROKS]
    n = taroks.sum(axis=1)
    top = np.where(n > 0, C.N_TAROKS - taroks[:, ::-1].argmax(axis=1), 0)
    suits = held[:, C.N_TAROKS :].reshape(-1, SUITS, SUIT_CARDS)
    length = suits.sum(axis=2)
    some = length > 0
    low = np.where(some, suits.argmax(axis=2) + 1, 0)
    high = np.where(some, SUIT_CARDS - suits[:, :, ::-1].argmax(axis=2), 0)
    return np.stack(
        [n, n**2, top, low.sum(1), high.sum(1), (high**2).sum(1), (low**2).sum(1), (length**2).sum(1), (~some).sum(1)],
        axis=1,
    ).astype(np.float64)


class HandScore:
    """The fitted formula: bias + weights · features, and the threshold from which a hand passes."""

    def __init__(self, data: dict):
        if tuple(data["features"]) != FEATURES:
            raise ValueError(f"the score file's features are {data['features']}, this code has {FEATURES}")
        self.contract = data["contract"]
        self.bias = float(data["bias"])
        self.weights = np.array([float(w) for w in data["weights"]], dtype=np.float64)
        self.threshold = float(data["threshold"])
        if self.weights.shape != (len(FEATURES),):
            raise ValueError("the score file needs one weight per feature")

    @classmethod
    def load(cls, path) -> "HandScore":
        return cls(json.loads(Path(path).read_text(encoding="utf-8")))

    def score(self, hands: np.ndarray) -> np.ndarray:
        return self.bias + features(hands) @ self.weights

    def passes(self, hands: np.ndarray) -> np.ndarray:
        return self.score(hands) >= self.threshold


# ---- the fit ----


def load_spots(path, bid: str = "Berac") -> tuple:
    """(hands (n, 54) bool, gain (n,), spots in the file): the spots where `bid` is legal, and what it
    is worth over the model's bid, in points over all redraws."""
    hands, gain, count = [], [], 0
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            spot = json.loads(line)
            count += 1
            if bid not in spot["bids"]:
                continue
            row = np.zeros(C.N_CARDS, dtype=bool)
            row[spot["hand"]] = True
            hands.append(row)
            gain.append(sum(spot["bids"][bid]) / 2 - sum(spot["bids"][spot["chosen"]]) / 2)
    return np.array(hands), np.array(gain), count


def fit(hands: np.ndarray, better: np.ndarray, ridge: float = 1.0) -> tuple:
    """(bias, weights) of a logistic regression by Newton's method, with a small ridge on the
    standardised weights, given back for the raw features."""
    x = features(hands)
    mean, spread = x.mean(axis=0), x.std(axis=0)
    z = np.c_[np.ones(len(x)), (x - mean) / spread]
    y = np.asarray(better, dtype=np.float64)
    penalty = np.eye(z.shape[1]) * ridge
    penalty[0, 0] = 0.0
    w = np.zeros(z.shape[1])
    for _ in range(100):
        p = 1.0 / (1.0 + np.exp(-z @ w))
        step = np.linalg.solve(z.T @ (z * (p * (1 - p))[:, None]) + penalty, z.T @ (p - y) + penalty @ w)
        w = w - step
        if np.abs(step).max() < 1e-10:
            break
    weights = w[1:] / spread
    return float(w[0] - weights @ mean), weights


def measured(score: HandScore, hands, gain, count: int) -> dict:
    """What the score does on spots: the hands it passes, and how often and by how much the bid wins there."""
    passed = score.passes(hands)
    return {
        "first_bids": count,
        "passed": int(passed.sum()),
        "passed_share_of_first_bids": float(passed.sum() / count),
        "better_where_passed": float((gain[passed] > 0).mean()) if passed.any() else 0.0,
        "gain_where_passed": float(gain[passed].mean()) if passed.any() else 0.0,
        "better_hands_passed": float(passed[gain > 0].mean()),
    }


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Fit the hand score of spec 039 and test it on fresh spots.")
    parser.add_argument("--fit", required=True, help="spots file of contract_prize --spots")
    parser.add_argument("--test", required=True, help="spots of another seed")
    parser.add_argument("--out", required=True)
    parser.add_argument("--source", required=True, help="the model and the seeds, for the file")
    args = parser.parse_args(argv)
    hands, gain, count = load_spots(args.fit)
    bias, weights = fit(hands, gain > 0)
    data = {
        "spec": "039, reading 2",
        "contract": "berac",
        "source": args.source,
        "features": list(FEATURES),
        "bias": round(bias, 6),
        "weights": [round(float(w), 6) for w in weights],
        "threshold": 0.0,
    }
    score = HandScore(data)
    data["on_the_fit"] = measured(score, hands, gain, count)
    data["on_fresh_spots"] = measured(score, *load_spots(args.test))
    Path(args.out).write_text(json.dumps(data, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(json.dumps({key: data[key] for key in ("on_the_fit", "on_fresh_spots")}, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
