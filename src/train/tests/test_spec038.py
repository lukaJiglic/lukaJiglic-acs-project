"""Tests for spec 038, part 2 (criteria 7 to 9): reward shaping in the policy's advantage only.

D274: the shaping enters only the policy's advantage, as its own term with no critic:
S_k = sum over j >= k of lambda^(j-k) F_j, with F_k = Phi_{k+1} - Phi_k and Phi after
the seat's last decision set to 0. The critic, the value heads, the Q head and the
realised return stay unshaped. D275: Phi = w x potential / 50, w = 1.0 for the run.
D283: the advantage gains S + Phi, the push, not S.

The name of each test starts with its criterion. Tests that need the engine module are
skipped where it is not built, as in test_spec006.py.
"""

import os
import tomllib
from pathlib import Path

import numpy as np
import pytest
import torch

from tarok_train import contract as C
from tarok_train import ppo, train
from tarok_train.rollout import Rollout, SeatDeals

CONFIGS = Path(__file__).resolve().parents[1] / "configs"
RUN_CONFIG = "team-shaping-c2.toml"


def deals_with(potential, lengths, seed=0):
    """Seat-deals with random values and rewards, the given potentials and lengths."""
    potential = np.asarray(potential, dtype=np.float32)
    g, s = potential.shape
    rng = np.random.default_rng(seed)
    valid = np.zeros((g, s), dtype=bool)
    for i, n in enumerate(lengths):
        valid[i, :n] = True
    value = (rng.normal(size=(g, s, C.N_SCORE_PARTS)) * valid[..., None]).astype(np.float32)
    parts = rng.normal(size=(g, C.N_SCORE_PARTS)).astype(np.float32)
    nothing = np.zeros((g, s), dtype=np.int64)
    return SeatDeals(
        table=np.arange(g), seat=np.zeros(g, np.int64), deal=np.zeros(g, np.int64),
        reward=parts.sum(axis=1), parts=parts, true_parts=parts, valid=valid,
        points=nothing, tokens=None, state=None, mask=None, critic_extra=None,
        partner_target=nothing, card_target=None, action=nothing, logp=None,
        value=value, version=nothing, potential=np.where(valid, potential, 0.0).astype(np.float32),
    )


def cfg(weight, lam=0.95):
    return {"gamma": 1.0, "gae_lambda": lam, "shaping_weight": weight}


def random_potentials(g=6, s=9, seed=1):
    rng = np.random.default_rng(seed)
    lengths = rng.integers(3, s + 1, size=g)
    potential = rng.normal(scale=10.0, size=(g, s)).astype(np.float32)
    potential[:, 0] = 0.0  # every seat bids before the first trick
    return potential, lengths


# ---- criterion 8 (a): with w = 0 nothing changes ----


def test_c8a_with_weight_zero_the_advantages_and_returns_are_the_current_codes():
    potential, lengths = random_potentials()
    deals = deals_with(potential, lengths)
    ppo.prepare(deals, cfg(0.0))
    value, valid, parts = (torch.from_numpy(x) for x in (deals.value, deals.valid, deals.parts))
    advantage, lambda_return = ppo.gae(value, valid, parts, 1.0, 0.95)
    assert np.array_equal(deals.advantage, advantage.sum(dim=-1).numpy())
    assert np.array_equal(deals.lambda_return, lambda_return.numpy())
    assert np.array_equal(deals.realised, ppo.realised_return(valid, parts, 1.0).numpy())


# ---- criterion 8 (b), (c): the terms F and S ----


def test_c8b_the_terms_of_each_seat_deal_sum_to_zero():
    potential, lengths = random_potentials(g=40, s=30, seed=2)
    valid = np.arange(30)[None, :] < lengths[:, None]
    f, _ = ppo.shaping_terms(np.where(valid, potential, 0.0), valid, 1.0, 0.95)
    assert np.abs(f.sum(axis=1)).max() <= 1e-6
    assert (f[~valid] == 0).all()


def test_c8c_phi_after_the_last_decision_is_zero_by_hand():
    # Row 0: potentials 0, 3, 6 at three decisions. Row 1: 0, 9 at two, then padding.
    potential = np.array([[0.0, 3.0, 6.0], [0.0, 9.0, 99.0]], dtype=np.float32)
    valid = np.array([[True, True, True], [True, True, False]])
    f, s = ppo.shaping_terms(np.where(valid, potential, 0.0), valid, 1.0, 0.5)
    # Phi = potential / 50: row 0 is 0, 0.06, 0.12, then 0 after the last decision.
    np.testing.assert_allclose(f[0], [0.06, 0.06, -0.12], atol=1e-7)
    np.testing.assert_allclose(s[0], [0.06, 0.0, -0.12], atol=1e-7)
    np.testing.assert_allclose(f[1], [0.18, -0.18, 0.0], atol=1e-7)
    np.testing.assert_allclose(s[1], [0.09, -0.18, 0.0], atol=1e-7)


def test_c8c_the_weight_scales_the_terms():
    potential = np.array([[0.0, 5.0, -5.0, 10.0]], dtype=np.float32)
    valid = np.ones((1, 4), dtype=bool)
    f1, s1 = ppo.shaping_terms(potential, valid, 1.0, 0.95)
    f2, s2 = ppo.shaping_terms(potential, valid, 2.0, 0.95)
    np.testing.assert_allclose(f2, 2 * f1, atol=1e-7)
    np.testing.assert_allclose(s2, 2 * s1, atol=1e-7)


def test_c8_with_weight_one_the_advantage_gains_the_push_and_nothing_else_changes():
    """D283: the advantage gains S + Phi, the push alone, not S."""
    potential, lengths = random_potentials(seed=3)
    plain = deals_with(potential, lengths)
    shaped = deals_with(potential, lengths)
    ppo.prepare(plain, cfg(0.0))
    ppo.prepare(shaped, cfg(1.0))
    _, s = ppo.shaping_terms(shaped.potential, shaped.valid, 1.0, 0.95)
    phi = np.where(shaped.valid, potential / 50.0, 0.0)
    np.testing.assert_allclose(shaped.advantage, plain.advantage + s + phi, atol=1e-6)
    np.testing.assert_allclose((shaped.advantage - plain.advantage)[~shaped.valid], 0.0, atol=0)
    double = deals_with(potential, lengths)  # the weight reaches Phi too
    ppo.prepare(double, cfg(2.0))
    _, s2 = ppo.shaping_terms(double.potential, double.valid, 2.0, 0.95)
    np.testing.assert_allclose(double.advantage, plain.advantage + s2 + 2.0 * phi, atol=1e-6)
    assert np.array_equal(shaped.lambda_return, plain.lambda_return)  # the critic's target is unshaped
    assert s[shaped.valid].any()


# ---- criterion 8 (e): realised_return is unshaped ----


def test_c8e_the_realised_return_is_the_same_with_weight_zero_and_one():
    potential, lengths = random_potentials(seed=4)
    a, b = deals_with(potential, lengths), deals_with(potential, lengths)
    ppo.prepare(a, cfg(0.0))
    ppo.prepare(b, cfg(1.0))
    assert np.array_equal(a.realised, b.realised)


# ---- criterion 8 (f) and 9: the monitors ----


def test_c8f_the_monitors_by_hand():
    potential = np.array([[0.0, 3.0, 6.0], [0.0, 9.0, 0.0]], dtype=np.float32)
    lengths = [3, 2]
    deals = deals_with(potential, lengths)
    ppo.prepare(deals, cfg(1.0, lam=0.5))
    stats = ppo.shaping_stats(deals)
    # |F|: 0.06, 0.06, 0.12, 0.18, 0.18 over five decisions.
    assert stats["shaping/mean_abs"] == pytest.approx(0.6 / 5, abs=1e-7)
    assert stats["shaping/sum_abs_max"] == pytest.approx(0.0, abs=1e-7)
    # |S|: 0.06, 0, 0.12, 0.09, 0.18.
    assert stats["shaping/adv_mean_abs"] == pytest.approx(0.45 / 5, abs=1e-7)
    # |S + Phi|, Phi = 0, 0.06, 0.12, 0, 0.18: 0.06, 0.06, 0, 0.09, 0.
    assert stats["shaping/push_mean_abs"] == pytest.approx(0.21 / 5, abs=1e-7)


def test_c9_the_monitors_are_zero_with_weight_zero():
    potential, lengths = random_potentials(seed=5)
    deals = deals_with(potential, lengths)
    ppo.prepare(deals, cfg(0.0))
    stats = ppo.shaping_stats(deals)
    assert stats == {
        "shaping/mean_abs": 0.0, "shaping/sum_abs_max": 0.0, "shaping/adv_mean_abs": 0.0, "shaping/push_mean_abs": 0.0,
    }


def test_c9_a_planted_start_potential_shows_in_sum_abs_max():
    potential = np.array([[4.0, 3.0, 6.0]], dtype=np.float32)  # Phi at the first decision is not 0
    deals = deals_with(potential, [3])
    ppo.prepare(deals, cfg(1.0))
    assert ppo.shaping_stats(deals)["shaping/sum_abs_max"] == pytest.approx(0.08, abs=1e-6)


def test_c9_with_lambda_one_the_push_is_zero():
    potential, lengths = random_potentials(seed=6)
    deals = deals_with(potential, lengths)
    ppo.prepare(deals, cfg(1.0, lam=1.0))
    stats = ppo.shaping_stats(deals)
    assert stats["shaping/adv_mean_abs"] > 0.01
    assert stats["shaping/push_mean_abs"] == pytest.approx(0.0, abs=1e-9)


def test_c8_a_weight_without_a_potential_is_an_error():
    potential, lengths = random_potentials(seed=7)
    deals = deals_with(potential, lengths)
    deals.potential = None
    with pytest.raises(ValueError):
        ppo.prepare(deals, cfg(1.0))


def test_c7_shaping_needs_gamma_one(tmp_path):
    text = (CONFIGS / "mock.toml").read_text(encoding="utf-8")
    bad = tmp_path / "bad.toml"
    text = text.replace("shaping_weight = 0.0", "shaping_weight = 1.0")
    bad.write_text(text.replace("gamma = 1.0", "gamma = 0.99", 1), encoding="utf-8")
    with pytest.raises(train.ConfigError):
        train.load_config(bad)


# ---- criterion 7: the rollout stores the potential ----


def rows(n, seat, potential):
    mask = np.zeros((n, C.N_ACTIONS), dtype=bool)
    mask[:, 0] = True
    return dict(
        tables=np.zeros(n, np.int64), seat=np.full(n, seat), deal=np.zeros(n, np.int64),
        n_tokens=np.ones(n, np.int64), state=np.zeros((n, C.STATE_FEATURES), np.float32), mask=mask,
        critic_extra=np.zeros((n, C.CRITIC_FEATURES - C.STATE_FEATURES), np.float32),
        partner_target=np.zeros(n, np.int64), card_target=np.zeros((n, C.N_CARDS), np.int64),
        action=np.zeros(n, np.int64), logp=np.zeros(n, np.float32),
        value=np.zeros((n, C.N_SCORE_PARTS), np.float32), potential=np.asarray(potential, np.float32),
    )


def test_c7_the_rollout_keeps_the_potential_of_each_decision():
    rollout = Rollout()
    tokens = np.zeros((1, C.MAX_TOKENS, len(C.TOKEN_FIELDS)), np.int16)
    for p in (0.0, 1.5, -2.25):
        rollout.add(tokens, **rows(1, 2, [p]))
    rollout.finish([0], [0], np.zeros((1, 4)), np.zeros((1, 4, C.N_SCORE_PARTS)))
    deals = rollout.take()
    np.testing.assert_array_equal(deals.potential, [[0.0, 1.5, -2.25]])


def test_c7_rows_without_a_potential_store_zero():
    rollout = Rollout()
    tokens = np.zeros((1, C.MAX_TOKENS, len(C.TOKEN_FIELDS)), np.int16)
    fields = rows(1, 0, [0.0])
    del fields["potential"]
    rollout.add(tokens, **fields)
    rollout.finish([0], [0], np.zeros((1, 4)), np.zeros((1, 4, C.N_SCORE_PARTS)))
    assert rollout.take().potential.tolist() == [[0.0]]


# ---- criterion 7: the config key ----


def test_c7_every_config_has_the_key_and_only_the_run_shapes():
    for path in sorted(CONFIGS.glob("*.toml")):
        with open(path, "rb") as file:
            ppo_section = tomllib.load(file)["ppo"]
        assert "shaping_weight" in ppo_section, path.name
        # The check runs of spec 036 part 5 and spec 037 part 4 and the runs of spec 039 follow tarok-c3,
        # spec 038's model, and keep its weight.
        follows = path.name in (RUN_CONFIG, "toggles-check.toml", "contracts-check.toml") or path.name.startswith("rare-")
        want = 1.0 if follows else 0.0
        assert ppo_section["shaping_weight"] == want, path.name


def test_c7_an_older_checkpoint_resumes_with_weight_zero():
    assert train.LATER_KEYS[("ppo", "shaping_weight")] == 0.0


def test_c7_a_negative_weight_is_refused(tmp_path):
    text = (CONFIGS / "mock.toml").read_text(encoding="utf-8")
    bad = tmp_path / "bad.toml"
    bad.write_text(text.replace("shaping_weight = 0.0", "shaping_weight = -1.0"), encoding="utf-8")
    with pytest.raises(train.ConfigError):
        train.load_config(bad)


# ---- criterion 8 (d): the engine gives each seat's potential by reading 7 ----

if os.environ.get("TAROK_REQUIRE_ENV") == "1":
    import tarok_env  # noqa: F401
else:
    tarok_env = pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")

from tarok_train import env as engine_env  # noqa: E402  (needs tarok_env)


def test_c8d_the_four_plays_of_a_trick_have_potentials_that_sum_to_zero():
    """In a trick, all four seats play with the same completed tricks behind them. Reading 7
    makes the four potentials sum to zero then. A fault that gives every seat the declarer's
    value breaks the sum wherever the lead is not 0."""
    tables = 8
    env = engine_env.EngineEnv(tables, 38, threads=2)
    rng = np.random.default_rng(38)
    play = C.PHASES.index("play")
    start, width = C.PHASE_BLOCK
    plays = {t: [] for t in range(tables)}
    deal_of = env.observe()["deal"].copy()
    checked = nonzero = 0
    for _ in range(3000):
        obs = env.observe()
        assert obs["potential"].dtype == np.float32 and obs["potential"].shape == (tables,)
        phase = obs["state"][:, start : start + width].argmax(axis=1)
        for t in range(tables):
            if obs["deal"][t] != deal_of[t]:
                plays[t], deal_of[t] = [], obs["deal"][t]
            if phase[t] == play:
                plays[t].append(float(obs["potential"][t]))
                if len(plays[t]) == 4:
                    assert abs(sum(plays[t])) < 1e-4, plays[t]
                    checked += 1
                    nonzero += any(p != 0.0 for p in plays[t])
                    plays[t] = []
            else:
                assert not plays[t], "a trick was cut by another phase"
        legal = obs["mask"]
        actions = np.array([rng.choice(np.flatnonzero(row)) for row in legal])
        env.step(actions)
    assert checked > 500 and nonzero > 50, (checked, nonzero)



def test_c9_the_trainer_hands_the_potential_to_the_rollout():
    """train.py passes each decision's potential to the rollout. The mock's potential is set to
    5 at every decision: F is 0 but after the last decision, where it is -5/50 = -0.1. A lost
    potential gives 0 there. (An untrained network on the engine bids valat in every deal,
    where the potential is 0, so the mock is used; the GPU smoke run checks the engine.)"""
    from test_spec007 import CPU, small

    trainer = train.Trainer(small(**{"ppo.shaping_weight": 1.0}), CPU)
    observe = trainer.env.observe

    def with_potential():
        obs = observe()
        obs["potential"] = np.full(len(obs["seat"]), 5.0, dtype=np.float32)
        return obs

    trainer.env.observe = with_potential
    stats = trainer.run(1)[0]
    assert stats["shaping/sum_abs_max"] == pytest.approx(0.1, abs=1e-6)
    assert stats["shaping/mean_abs"] > 0.0
