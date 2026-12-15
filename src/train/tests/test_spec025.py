"""Spec 025, criterion 2: the Rust port of `ppo.possible_partners` against the original.

`src/bots/tests/data/possible-partners.json` holds recorded deals (seed, dealer, slots) and,
per decision, the acting seat and the relative seats `ppo.possible_partners` leaves possible,
from the state the engine wrote there. This test plays the deals again in the engine module
and compares. The Rust test `src/bots/tests/one_decision.rs` replays the same deals and
compares its port. So a change on either side fails a test.

Write the file again after a deliberate change (cmd):
    set TAROK_WRITE_FIXTURE=1
    python -m pytest tests/test_spec025.py
"""

import json
import os
from pathlib import Path

import numpy as np
import pytest
import torch

from tarok_train import contract as C
from tarok_train import ppo

FIXTURE = Path(__file__).resolve().parents[2] / "bots" / "tests" / "data" / "possible-partners.json"
SEED = 25_000
TABLES = 24
#: The bids of solo tri and above: random play without them reaches the contracts with a called king.
HIGH_BIDS = slice(5, 13)


def engine():
    """The module `tarok_train.env` (it needs the built `tarok_env`), or a skip."""
    if os.environ.get("TAROK_REQUIRE_ENV") != "1":
        pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")
    from tarok_train import env

    return env


def play(choose):
    """The first deal of each table; `choose(obs, open_tables)` gives a slot per table."""
    import tarok_env

    env = engine().EngineEnv(TABLES, seed=SEED, threads=2)
    deals = [
        {
            "seed": str(tarok_env.deal_seed(SEED, t, 0, 0)),
            "dealer": tarok_env.first_dealer(t, 0),
            "slots": [],
            "seats": [],
            "possible": [],
        }
        for t in range(TABLES)
    ]
    running = np.ones(TABLES, dtype=bool)
    while running.any():
        obs = env.observe()
        possible = ppo.possible_partners(torch.from_numpy(obs["state"]))
        assert not possible[:, 0].any()
        slots = choose(env, obs, running, deals)
        for t in np.flatnonzero(running):
            deals[t]["slots"].append(int(slots[t]))
            deals[t]["seats"].append(int(obs["seat"][t]))
            # The relative seats 1 to 3 that stay possible.
            deals[t]["possible"].append([r for r in range(1, 4) if possible[t, r]])
        done, _, _ = env.step(slots, hold=~running)
        running &= ~done
    return deals


def write_fixture():
    """Deals of rule-v0 (tables 0 to 7) and of random play that passes often."""
    rng = np.random.default_rng(SEED)
    bots = {}

    def choose(env, obs, running, _deals):
        mask = obs["mask"].astype(bool)
        low = mask.copy()
        low[1::2, HIGH_BIDS] = False
        low[~low.any(axis=1)] = mask[~low.any(axis=1)]
        slots = np.where(low, rng.random(low.shape), -1.0).argmax(axis=1)
        slots = np.where(mask[:, 0] & (rng.random(TABLES) < 0.85), 0, slots)
        rows = np.flatnonzero(running[:8])
        if len(rows):
            maker = bots.setdefault("rule", env.make_bots("rule-v0", SEED))
            slots[rows] = env.bot_actions(maker, rows)
        return slots

    deals = play(choose)
    FIXTURE.parent.mkdir(exist_ok=True)
    lines = ",\n".join(json.dumps(d, separators=(",", ":")) for d in deals)
    FIXTURE.write_text(f'{{"source":"src/train/tests/test_spec025.py","deals":[\n{lines}\n]}}\n', encoding="utf-8", newline="\n")


def test_c02_the_recorded_possible_partners_are_those_of_ppo():
    engine()
    if os.environ.get("TAROK_WRITE_FIXTURE") == "1":
        write_fixture()
    want = json.loads(FIXTURE.read_text(encoding="utf-8"))["deals"]

    def recorded(_env, _obs, running, deals):
        return np.array([w["slots"][len(d["slots"])] if r else 0 for w, d, r in zip(want, deals, running)])

    got = play(recorded)
    assert got == want
    assert sum(len(d["slots"]) for d in want) >= 1000
    # Each number of possible seats occurs often enough to mean something.
    counts = np.bincount([len(p) for d in want for p in d["possible"]], minlength=4)
    assert counts[0] == 0 and (counts[1:] >= 100).all(), counts
    assert C.PARTNER_NONE == 0
