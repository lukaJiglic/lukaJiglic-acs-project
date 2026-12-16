"""Spec 024: the network's signals measured. Written from the criteria before the code (D73).

The pure statistics are tested on tiny fixed inputs (criterion 21). The fork, the stale
acting cache and the whole script run on the engine with a small random network
(criteria 22, 23, 25).
"""

import json
import time

import numpy as np
import pytest
import torch

from tarok_train import contract as C
from tarok_train import model
from tarok_train import signals as S

from test_spec007 import CPU, cfg_with
from test_spec008 import engine, state_with

KING_CALL = C.PHASES.index("king call")
PLAY = C.PHASES.index("play")
BIDDING = C.PHASES.index("bidding")
DECLARER, PARTNER, OPPONENT = (C.ROLES.index(r) for r in ("declarer", "called partner", "opponent"))


def small_net(seed=0):
    torch.manual_seed(seed)
    cfg = cfg_with()
    return model.build_network(cfg["model"], "transformer"), cfg["model"]


# --------------------------------------------------------------------------
# Criterion 21: the statistics on fixed inputs
# --------------------------------------------------------------------------


def test_c21_brier_is_renormalised_over_the_possible_places():
    probs = torch.tensor([[[0.4, 0.3, 0.2, 0.1]]])  # one decision, one card
    possible = torch.tensor([[[False, True, True, False]]])
    target = torch.tensor([[1]])
    unseen = torch.tensor([[True]])
    out = S.card_scores(probs, possible, target, unseen)
    # renormalised: 0.6 and 0.4 over seats 1 and 2; true is 1
    assert out["head"].item() == pytest.approx(0.4**2 + 0.4**2)
    # uniform over two places: 0.5 and 0.5
    assert out["uniform"].item() == pytest.approx(0.25 + 0.25)
    assert out["cards"].item() == 1
    assert out["outside"].item() == 0


def test_c21_a_card_outside_the_possible_places_counts_with_the_full_distribution():
    probs = torch.tensor([[[0.4, 0.3, 0.2, 0.1]]])
    possible = torch.tensor([[[False, True, True, False]]])
    target = torch.tensor([[3]])
    unseen = torch.tensor([[True]])
    out = S.card_scores(probs, possible, target, unseen)
    assert out["head"].item() == pytest.approx(0.4**2 + 0.3**2 + 0.2**2 + 0.9**2)
    assert out["uniform"].item() == pytest.approx(0.25 + 0.25 + 1.0)
    assert out["outside"].item() == 1


def test_c21_seen_cards_do_not_count():
    probs = torch.full((1, 2, 4), 0.25)
    possible = torch.ones(1, 2, 4, dtype=torch.bool)
    target = torch.tensor([[0, 1]])
    unseen = torch.tensor([[True, False]])
    out = S.card_scores(probs, possible, target, unseen)
    assert out["cards"].item() == 1
    assert out["head"].item() == pytest.approx(0.75**2 + 3 * 0.25**2)


def test_c21_calibration_bins_and_ece_on_a_known_case():
    conf = np.array([0.15, 0.15, 0.95, 0.95])
    hit = np.array([0, 0, 1, 0])
    table, ece = S.calibration_bins(conf, hit, bins=10)
    assert [row["n"] for row in table if row["n"]] == [2, 2]
    # bin 1: predicted 0.15, observed 0; bin 9: predicted 0.95, observed 0.5
    assert ece == pytest.approx((2 * 0.15 + 2 * 0.45) / 4)


def test_c21_equal_count_table():
    x = np.arange(20, dtype=float)
    y = 2 * x
    rows = S.equal_count_table(x, y, bins=4)
    assert [r["n"] for r in rows] == [5, 5, 5, 5]
    assert rows[0]["mean_x"] == pytest.approx(2.0)
    assert rows[0]["mean_y"] == pytest.approx(4.0)


def test_c21_bootstrap_interval_on_known_cases():
    # A constant per unit: every resample gives the same mean.
    sums = np.array([[3.0, 1.0]] * 50)
    point, lo, hi = S.bootstrap(sums, lambda t: t[..., 0] / t[..., 1], resamples=500, seed=1)
    assert (point, lo, hi) == (3.0, 3.0, 3.0)
    # 0/1 units with p = 0.5 over 400 units: the 95% interval is about 0.5 +- 0.049.
    rng = np.random.default_rng(0)
    x = np.r_[np.zeros(200), np.ones(200)]
    rng.shuffle(x)
    sums = np.stack([x, np.ones_like(x)], axis=1)
    point, lo, hi = S.bootstrap(sums, lambda t: t[..., 0] / t[..., 1], resamples=2000, seed=2)
    assert point == 0.5
    assert 0.04 < point - lo < 0.06 and 0.04 < hi - point < 0.06


def test_c21_reading_4_counts_the_right_partner_decisions():
    rows = [
        # (state, partner_target, counted)
        (state_with(B1=BIDDING, B4=DECLARER), 2, False),  # before the king call
        (state_with(B1=KING_CALL, B4=DECLARER), 2, False),  # the king call itself
        (state_with(B1=PLAY, B4=DECLARER), 2, True),
        (state_with(B1=PLAY, B4=OPPONENT, B3=1), 3, True),
        (state_with(B1=PLAY, B4=PARTNER, B3=1), 1, False),  # the partner knows
        (state_with(B1=PLAY, B4=DECLARER, B6=2), 2, False),  # the partner is public
        (state_with(B1=PLAY, B4=DECLARER), 0, False),  # no called partner (solo)
    ]
    state = torch.from_numpy(np.stack([r[0] for r in rows]))
    target = torch.tensor([r[1] for r in rows])
    counted = S.partner_counted(state, target)
    assert counted.tolist() == [r[2] for r in rows]


def test_c21_the_partner_answer_is_among_the_possible_seats():
    # An opponent: the declarer (relative seat 1) cannot be its partner.
    state = torch.from_numpy(state_with(B1=PLAY, B4=OPPONENT, B3=1)[None])
    logits = torch.tensor([[0.0, 9.0, 1.0, 2.0]])  # the head likes seat 1 most
    pred, n_possible = S.partner_answer(logits, state)
    assert pred.item() == 3
    assert n_possible.item() == 2


def test_c21_percentile_table():
    gaps = np.array([0, 0, 1, 2, 3, 4, 5, 6, 7, 8], dtype=float)
    same = gaps == 0
    t = S.gap_table(gaps, same)
    assert t["same_share"] == pytest.approx(0.2)
    assert t["p50"] == pytest.approx(np.percentile(gaps, 50))
    assert t["p95"] == pytest.approx(np.percentile(gaps, 95))
    assert t["n"] == 10


def test_c21_ranking_counts_only_separated_decisions():
    q_best = np.array([10.0, 10.0, 10.0])
    q_second = np.array([5.0, 5.0, 5.0])
    pm_best = np.array([8.0, 2.0, 5.0])
    pm_second = np.array([2.0, 8.0, 5.2])
    se_best = np.array([1.0, 1.0, 1.0])
    se_second = np.array([1.0, 1.0, 1.0])
    separated, agree = S.ranking(q_best, q_second, pm_best, pm_second, se_best, se_second)
    assert separated.tolist() == [True, True, False]
    assert agree.tolist() == [True, False, False]


def test_c21_loss_by_probability_bins_each_action_once():
    nan = np.nan
    # Columns: best, second, other, rule. Three decisions.
    ak = np.array([[5, 6, 7, 5], [1, 2, -1, 2], [3, 4, 8, 8]])
    pm = np.array([[10.0, 0.0, 4.0, 10.0], [0.0, -20.0, nan, -20.0], [0.0, -2.0, -30.0, -30.0]])
    qk = np.array([[20.0, 15.0, 12.0, 20.0], [0.0, -1.0, nan, -1.0], [0.0, -3.0, -40.0, -40.0]])
    pik = np.array([[0.4, 0.005, 0.3, 0.4], [0.3, 0.6, nan, 0.6], [0.0, 1.0, 0.02, 0.02]])
    out = S.loss_by_probability(pm, qk, pik, ak, S.Settings(resamples=50))
    assert [b["n"] for b in out] == [1, 1, 0, 1, 2]
    assert out[0]["playout_loss"]["value"] == pytest.approx(10.0)
    assert out[0]["q_gap"]["value"] == pytest.approx(5.0)
    assert out[0]["q_gap_minus_playout_loss"]["value"] == pytest.approx(-5.0)
    assert out[1]["playout_loss"]["value"] == pytest.approx(30.0)
    assert out[2]["playout_loss"] is None
    assert out[3]["q_gap"]["value"] == pytest.approx(8.0)
    # The rule bot's action equals the second (decision 1) or the other (decision 2): counted once.
    # pi = 1.0 falls in the last bin.
    assert out[4]["playout_loss"]["value"] == pytest.approx(11.0)
    assert out[4]["q_gap"]["value"] == pytest.approx(2.0)
    assert out[4]["share_playout_loss_over_10"]["value"] == pytest.approx(0.5)
    assert out[4]["share_q_gap_at_least"] == {"6": 0.0, "9": 0.0, "13": 0.0}
    assert out[1]["share_q_gap_at_least"] == {"6": 1.0, "9": 1.0, "13": 1.0}


def test_c21_verdict_rule():
    rule = S.VERDICT_RULE
    assert "5" in rule and "0.5" in rule
    assert S.verdict((-4.9, 4.9), 0.5) == "Q follows the playouts"
    assert S.verdict((-5.1, 1.0), 0.9) == "Q does not follow the playouts"
    assert S.verdict((-1.0, 1.0), 0.49) == "Q does not follow the playouts"


def test_c21_the_realised_reward_is_the_deciding_seats():
    reward = np.array([[0.1, -0.3, 0.5, -0.3]], dtype=np.float32)
    deal = np.array([0, 0, 0])
    seat = np.array([2, 1, 0])
    assert S.realised(reward, deal, seat).tolist() == pytest.approx([25.0, -15.0, 5.0])


def test_c21_proposal_from_gaps():
    rng = np.random.default_rng(0)
    gaps = np.abs(rng.normal(0, 10, size=2000))
    gaps[:500] = 0
    deals = np.repeat(np.arange(100), 20)
    p = S.proposal(gaps, gaps == 0, deals, {"network": (np.zeros(2000), np.ones(2000, bool), deals)})
    coach = p["coach"]
    assert [c["level"] for c in coach] == ["blago", "srednje", "strogo"]
    assert coach[0]["threshold"] >= coach[1]["threshold"] >= coach[2]["threshold"]
    assert coach[0]["per_deal"]["learner"] <= 0.5 + 1e-9
    assert coach[1]["per_deal"]["learner"] <= 1.0 + 1e-9
    assert coach[2]["per_deal"]["learner"] <= 2.0 + 1e-9
    borders = [b["border"] for b in p["grades"]["borders"]]
    assert borders == sorted(borders) and len(borders) == 4
    assert coach[0]["per_deal"]["network"] == 0


def test_c03_refuses_other_engine_or_encoding_versions():
    meta = {"engine_version": "0.0.1", "encoding_version": str(C.ENCODING_VERSION)}
    with pytest.raises(ValueError, match="engine version 0.0.1"):
        S.check_versions(meta, engine_version="0.4.0")
    meta = {"engine_version": "0.4.0", "encoding_version": "99"}
    with pytest.raises(ValueError, match="encoding version 99"):
        S.check_versions(meta, engine_version="0.4.0")
    S.check_versions({"engine_version": "0.4.0", "encoding_version": str(C.ENCODING_VERSION)}, engine_version="0.4.0")
    # An older engine has to be named, and only that one passes.
    older = {"engine_version": "0.6.0", "encoding_version": str(C.ENCODING_VERSION)}
    S.check_versions(older, engine_version="0.7.0", trained_with="0.6.0")
    with pytest.raises(ValueError, match="engine version 0.6.0"):
        S.check_versions(older, engine_version="0.7.0", trained_with="0.5.0")


def test_c10_picks_spread_over_phases_at_distinct_tables():
    n = 400
    rng = np.random.default_rng(3)
    phase = rng.integers(0, 3, size=n)
    phase[:5] = 6  # a rare phase
    chunk = rng.integers(0, 2, size=n)
    table = rng.integers(0, 20, size=n)
    table[:5] = np.arange(100, 105)  # the rare phase's own tables
    n_legal = np.full(n, 3)
    n_legal[10:20] = 1
    picks = S.pick_decisions(phase, chunk, table, n_legal, m=30, seed=4)
    assert len(picks) == len(set(picks))
    keys = [(chunk[i], table[i]) for i in picks]
    assert len(keys) == len(set(keys))
    assert all(n_legal[i] >= 2 for i in picks)
    counts = np.bincount(phase[picks], minlength=7)
    assert counts[6] == 5  # the rare phase gives all it has
    assert counts[:3].sum() == 25
    assert max(counts[:3]) - min(counts[:3]) <= 1


# --------------------------------------------------------------------------
# Criteria 22, 23: the fork and the stale acting cache (engine)
# --------------------------------------------------------------------------


def _advance(env, actor_net, cfg, steps, gen):
    actor = S.new_actor(actor_net, cfg, env.n, CPU)
    taken = []
    for _ in range(steps):
        obs = env.observe()
        rows = np.arange(env.n)
        action, _, _ = S.act(actor, obs, rows, CPU, gen)
        full = np.zeros(env.n, dtype=np.int64)
        full[rows] = action
        taken.append(full)
        env.step(full)
    return actor, taken


def test_c22_a_fork_continues_as_the_original():
    E = engine()
    net, cfg = small_net()
    gen = torch.Generator().manual_seed(0)
    env = E.EngineEnv(3, 7, 1)
    _advance(env, net, cfg, 5, gen)
    saved = env.get_state()
    fork = S.fork(E, saved, 3, 7, 1)
    obs_a = {k: v.copy() for k, v in env.observe().items()}
    obs_b = fork.observe()
    for name in ("tokens", "state", "mask", "seat"):
        assert np.array_equal(obs_a[name], obs_b[name])
    legal = np.array([np.flatnonzero(obs_a["mask"][t])[0] for t in range(3)])
    env.step(legal)
    fork.step(legal)
    for name in ("tokens", "state", "mask", "seat", "n_tokens"):
        assert np.array_equal(env.observe()[name], fork.observe()[name])


def test_c23_a_reused_actor_reads_another_branch_and_the_forks_use_a_new_one():
    E = engine()
    net, cfg = small_net(1)
    gen = torch.Generator().manual_seed(1)
    env = E.EngineEnv(2, 11, 1)
    _advance(env, net, cfg, 8, gen)
    saved = env.get_state()
    # Go on in the original with the same actor: its cache now holds that branch.
    old_actor = S.new_actor(net, cfg, 2, CPU)
    for _ in range(6):
        obs = env.observe()
        a, _, _ = S.act(old_actor, obs, np.arange(2), CPU, gen)
        env.step(a.astype(np.int64))
    fork = S.fork(E, saved, 2, 11, 1)
    obs = fork.observe()
    rows = np.arange(2)
    # The reused actor's cache is of the other branch, keyed by the same deal counter:
    # it gives other outputs, or fails on a cache longer than the fork's tokens.
    _, _, fresh = S.act(S.new_actor(net, cfg, 2, CPU), obs, rows, CPU, torch.Generator().manual_seed(5))
    try:
        _, _, stale = S.act(old_actor, obs, rows, CPU, torch.Generator().manual_seed(5))
        wrong = not torch.allclose(stale.q, fresh.q)
    except (RuntimeError, ValueError, IndexError):
        wrong = True
    assert wrong
    # The script's fork reads the fork with a new actor.
    _, _, scripted = S.first_outputs(fork, net, cfg, CPU)
    assert torch.allclose(scripted.q, fresh.q)


def test_c11_the_playout_forces_the_chosen_action():
    E = engine()
    net, cfg = small_net(2)
    env = E.EngineEnv(3, 13, 1)
    gen = torch.Generator().manual_seed(2)
    _advance(env, net, cfg, 4, gen)
    saved = env.get_state()
    obs = env.observe()
    forced = np.array([np.flatnonzero(obs["mask"][t])[-1] for t in range(3)])
    active = np.array([True, False, True])
    fork = S.fork(E, saved, 3, 13, 1)
    deciding = obs["seat"].copy()
    rewards, first = S.play_out(fork, net, cfg, CPU, forced, active, deciding, seed=9)
    assert first[active].tolist() == forced[active].tolist()
    assert np.isnan(rewards[~active]).all()
    assert np.isfinite(rewards[active]).all()
    # The first state after the forced action is that of the original after the same action.
    env.step(np.where(active, forced, 0), hold=~active)
    again = S.fork(E, saved, 3, 13, 1)
    again.step(np.where(active, forced, 0), hold=~active)
    assert np.array_equal(env.observe()["state"], again.observe()["state"])
    # A second fork with the same seed plays the same deals: no acting cache is shared.
    second = S.fork(E, saved, 3, 13, 1)
    rewards_2, _ = S.play_out(second, net, cfg, CPU, forced, active, deciding, seed=9)
    assert np.array_equal(rewards[active], rewards_2[active])


class Spy:
    """An environment that records every action array passed to `step`."""

    def __init__(self, env):
        self.env = env
        self.n = env.n
        self.steps = []

    def step(self, actions, hold=None):
        self.steps.append((np.array(actions), None if hold is None else np.array(hold)))
        return self.env.step(actions, hold=hold)

    def observe(self):
        return self.env.observe()


def test_c11_the_environment_sees_the_forced_action_first():
    E = engine()
    net, cfg = small_net(4)
    n = 8
    env = E.EngineEnv(n, 17, 1)
    _advance(env, net, cfg, 25, torch.Generator().manual_seed(4))
    saved = env.get_state()
    obs = env.observe()
    # At tables with a choice, the network's least likely legal action: a network that
    # plays its own sample instead would differ at some table.
    _, _, out = S.first_outputs(env, net, cfg, CPU)
    probs = torch.softmax(out.logits, dim=-1).numpy()
    forced = np.where(obs["mask"], probs, np.inf).argmin(axis=1)
    active = obs["mask"].sum(axis=1) >= 2
    assert active.sum() >= 3
    spy = Spy(S.fork(E, saved, n, 17, 1))
    S.play_out(spy, net, cfg, CPU, forced, active, obs["seat"].copy(), seed=3)
    first, hold = spy.steps[0]
    assert first[active].tolist() == forced[active].tolist()
    assert hold.tolist() == (~active).tolist()


def test_c11_a_replay_that_misses_the_recorded_decision_is_refused():
    E = engine()
    net, cfg = small_net(5)
    settings = S.Settings(deals=4, tables=4, seed=24000, decisions=3, playouts=1, threads=1, resamples=50)
    record = S.play_deals(net, cfg, settings, CPU, E)
    S.run_playouts(net, cfg, settings, CPU, E, record)  # as recorded: no error
    record["decisions"]["step"] = record["decisions"]["step"] + 1
    with pytest.raises(RuntimeError, match="not at the recorded decision"):
        S.run_playouts(net, cfg, settings, CPU, E, record)


def test_c01_the_full_record_is_written(tmp_path):
    E = engine()
    net, cfg = small_net(6)
    settings = S.Settings(deals=4, tables=4, seed=24000, decisions=2, playouts=1, threads=1, resamples=50)
    path = tmp_path / "decisions.npz"
    S.measure(net, cfg, settings, CPU, E, record_path=path)
    data = np.load(path)
    n = len(data["decision_deal"])
    assert data["full_q"].shape == (n, C.N_ACTIONS)
    assert data["full_policy"].shape == (n, C.N_ACTIONS)
    assert data["full_card_probs"].shape == (n, C.N_CARDS, C.CARD_LOCATION_CLASSES)
    assert np.unpackbits(data["full_legal"], axis=1)[:, : C.N_ACTIONS].sum(axis=1).tolist() == data["decision_n_legal"].tolist()
    assert data["playouts"].shape[:2] == (len(data["picks"]), len(S.KINDS))


# --------------------------------------------------------------------------
# Criteria 1, 2, 25: the whole script on a small random network
# --------------------------------------------------------------------------


def test_c01_c02_c25_a_small_run_is_seeded_and_fast(tmp_path):
    E = engine()
    net, cfg = small_net(3)
    settings = S.Settings(deals=8, tables=4, seed=24000, decisions=6, playouts=2, threads=1, resamples=200)
    t0 = time.perf_counter()
    first = S.measure(net, cfg, settings, CPU, E)
    elapsed = time.perf_counter() - t0
    second = S.measure(net, cfg, settings, CPU, E)
    assert S.to_json(first) == S.to_json(second)
    assert elapsed < 60
    data = json.loads(S.to_json(first))
    for key in ("g8", "g9", "g10", "playouts", "learner", "proposal", "settings"):
        assert key in data
    assert data["data"]["deals"] == 8
    assert data["data"]["decisions"] > 8
    assert data["playouts"]["decisions"] >= 1
    assert data["playouts"]["rule"] == S.VERDICT_RULE
    assert data["g10"]["checks"]["rewards_sum_to_zero"] is True
    assert set(data["playouts"]["kinds"]) == {"best", "second", "other", "rule"}
    assert len(data["playouts"]["bias_by_probability"]) == len(S.PROBABILITY_BINS) - 1
    assert "playout_gap_minus_q_gap" in data["playouts"]["rule_bot_loss"]
    assert len(data["playouts"]["loss_by_probability"]) == len(S.PROBABILITY_BINS) - 1
    # The learners are recorded at seat 0 only.
    assert data["learner"]["seat"] == 0
