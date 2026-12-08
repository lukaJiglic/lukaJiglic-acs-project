"""Spec 032, part 2: the failed-claim penalty in the training environment (criterion 11).

The penalty (D210) is in the training reward only. Its reward parts sit in the part of
the bonus, so a seat's ten parts still add up to its reward and each part still sums to
zero over the four seats. Matches score by the paper entries (`evaluate.paper_reward`).
"""

from __future__ import annotations

import json
from pathlib import Path

import numpy as np

SRC = Path(__file__).resolve().parents[2]
RESULTS = SRC / "bots" / "results"
TRULA, PAGAT_ULTIMO, RADELC = 2, 5, 9


def rule_play(env, steps: int):
    """The rule bot in every seat for `steps` steps; yields (done, reward, parts, entries).

    Random play bids high contracts nearly always, where no bonus is announced; the rule
    bot plays normal contracts and announces, so failed claims come up."""
    import tarok_env

    bots = tarok_env.Bots("rule-v0", env.n, 32011, "A")
    rows = np.arange(env.n)
    for _ in range(steps):
        env.observe()
        action = np.asarray(env.bot_actions(bots, rows)).astype(np.int64)
        done, reward, parts = env.step(action)
        yield done.copy(), reward.copy(), parts.copy(), env.entries.copy()


def test_c11_reward_parts_hold_the_penalty_and_stay_zero_sum():
    from tarok_train.env import EngineEnv
    from tarok_train.evaluate import paper_reward

    env = EngineEnv(128, 32011, 4)
    deals = penalised = 0
    for done, reward, parts, entries in rule_play(env, 1500):
        rows = np.flatnonzero(done)
        if not len(rows):
            continue
        deals += len(rows)
        r, p = reward[rows].astype(np.float64), parts[rows].astype(np.float64)
        largest = np.maximum(1.0, np.maximum(np.abs(r).max(axis=1), np.abs(p).max(axis=(1, 2))))
        # The ten parts of a seat add up to its reward.
        assert (np.abs(p.sum(axis=2) - r) <= 1e-6 * largest[:, None]).all()
        # Each part sums to zero over the four seats, and so does the reward.
        assert (np.abs(p.sum(axis=1)) <= 1e-6 * largest[:, None]).all()
        assert (np.abs(r.sum(axis=1)) <= 1e-6 * largest).all()
        # With no radelc part, a reward apart from the paper reward is the penalty.
        no_radelc = np.abs(p[:, :, RADELC]).max(axis=1) == 0
        paper = paper_reward(entries[rows]).astype(np.float64)
        apart = np.abs(r - paper).max(axis=1) > 1e-6 * largest
        penalised += int((apart & no_radelc).sum())
        # Outside the four claim parts and the radelc part, nothing changes.
        assert not (apart & no_radelc & (np.abs(p[:, :, TRULA : PAGAT_ULTIMO + 1]).max(axis=(1, 2)) == 0)).any()
    assert deals > 2000, deals
    # The rule bot's failed claims: the penalty must show.
    assert penalised >= 20, (deals, penalised)


def test_paper_reward_equals_the_arenas_stored_rewards():
    from tarok_train.evaluate import paper_reward

    deals = json.loads((RESULTS / "rule-v0-vs-random-1101-e051-deals.json").read_text(encoding="utf-8"))["deals"]
    entries = np.array([s["entries"] for d in deals for s in d["seatings"]], dtype=np.int64)
    stored = np.array([s["rewards"] for d in deals for s in d["seatings"]], dtype=np.float32)
    assert entries.shape == (8000, 4)
    assert np.array_equal(paper_reward(entries), stored)

