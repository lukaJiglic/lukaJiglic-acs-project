"""Tests for spec 026, criteria 1 and 2: the coach rates from a decision record (coach_rates.py)."""

import numpy as np
import pytest
import torch

from tarok_train import coach_rates as R
from tarok_train import contract as C
from tarok_train import signals as S

from test_spec008 import engine

BID, PLAY = 0, R.PLAY


def record(rows, picks=(), playouts=None):
    """A record from dicts: q and policy as {slot: value} (the keys are the legal set), and columns."""
    n = len(rows)
    q, policy = np.zeros((n, C.N_ACTIONS), np.float16), np.zeros((n, C.N_ACTIONS), np.float16)
    legal = np.zeros((n, C.N_ACTIONS), dtype=bool)
    names = ("deal", "chunk", "table", "step", "seat", "phase", "n_legal", "action", "best_a", "second_a", "other_a", "rule_a")
    column = {name: np.zeros(n, dtype=np.int64) for name in names}
    for i, row in enumerate(rows):
        for slot, (points, share) in row["moves"].items():
            q[i, slot], policy[i, slot], legal[i, slot] = points / 50, share, True
        column["deal"][i] = column["table"][i] = i
        column["n_legal"][i] = len(row["moves"])
        column["action"][i] = next(iter(row["moves"]))
        for name in names:
            if name in row:
                column[name][i] = row[name]
    data = {f"decision_{k}": v for k, v in column.items()}
    data.update(full_q=q, full_policy=policy, full_legal=np.packbits(legal, axis=1), picks=np.array(picks, dtype=np.int64))
    data["playouts"] = np.zeros((len(picks), 4, 2)) if playouts is None else np.asarray(playouts, dtype=float)
    return R.Record(data)


def test_c01_the_choice_is_the_most_likely_move_and_the_gap_is_read_from_it():
    r = record([{"moves": {3: (10, 0.2), 7: (4, 0.75), 9: (-8, 0.05)}}])
    assert r.choice.tolist() == [7]  # not slot 3, the best by Q
    assert r.gap[0, [3, 7, 9]] == pytest.approx([-6, 0, 12], abs=0.1)


def test_c01_a_record_whose_taken_action_is_not_legal_is_refused():
    with pytest.raises(ValueError, match="legal"):
        record([{"moves": {3: (0, 1.0)}, "action": 5}])


def test_c01_the_pairs_compare_with_the_choice_once_per_action():
    moves = {1: (5, 0.6), 2: (4, 0.395), 3: (0, 0.005)}
    rows = [
        {"moves": moves, "best_a": 1, "second_a": 2, "other_a": 3, "rule_a": 2},  # slot 2 twice: the first set counts
        {"moves": moves, "best_a": 2, "second_a": 3, "other_a": -1, "rule_a": 3},  # the choice was not forced
    ]
    plays = [[[10, 20], [5, 5], [0, -10], [99, 99]], [[0, 0], [0, 0], [np.nan, np.nan], [0, 0]]]
    p = R.pairs(record(rows, picks=[0, 1], playouts=plays))
    assert p["decision"].tolist() == [0, 0]
    assert p["loss"].tolist() == [10, 20]
    assert p["policy"] == pytest.approx([0.395, 0.005], abs=1e-3)
    assert p["gap"] == pytest.approx([1, 5], abs=0.1)


def test_c01_the_interval_resamples_decisions_not_pairs():
    rng = np.random.default_rng(0)
    level = rng.normal(size=200)
    once = R.loss_ci(level, np.arange(200))
    five_times = R.loss_ci(np.repeat(level, 5), np.repeat(np.arange(200), 5))
    assert five_times["pairs"] == 1000 and five_times["decisions"] == 200
    assert five_times["high"] - five_times["low"] == pytest.approx(once["high"] - once["low"], rel=1e-6)


def test_c01_the_stops_count_seat_0_and_split_off_card_play():
    far, near, rare = {1: (20, 0.9), 2: (10, 0.1)}, {1: (20, 0.9), 2: (15, 0.1)}, {1: (20, 0.995), 2: (19, 0.005)}
    rows = [
        {"moves": far, "phase": PLAY, "rule_a": 2},  # gap 10
        {"moves": near, "phase": BID, "rule_a": 2},  # gap 5
        {"moves": rare, "phase": PLAY, "rule_a": 2},
        {"moves": rare, "phase": BID, "rule_a": 2},
        {"moves": far, "phase": PLAY, "rule_a": 2, "seat": 1},  # not the learner
        {"moves": far, "phase": PLAY, "rule_a": 1},  # the choice
    ]
    table = {(row["rule"], row["threshold"]): (round(row["stops"] * 6), round(row["card_play"] * 6)) for row in R.stops_per_deal(record(rows))}
    assert table[("gap, or under 1%", 9.0)] == (3, 2)
    assert table[("gap, or under 1% outside card play", 9.0)] == (2, 1)
    assert table[("gap alone", 9.0)] == (1, 1)
    assert table[("gap alone", 13.0)] == (0, 0)


def test_c01_the_groups_split_at_one_percent_and_at_the_gaps():
    moves = {
        10: (30, 0.8), 11: (25, 0.05), 12: (23, 0.05), 13: (20, 0.05), 14: (25, 0.004), 15: (20, 0.004), 16: (40, 0.004),
    }
    r = record([{"moves": moves, "phase": PLAY}, {"moves": moves, "phase": BID}])
    found = {group: [np.flatnonzero(row).tolist() for row in R.in_group(r, group)] for group in R.GROUPS}
    assert found == {
        "under 1%, gap under 9": [[14, 16], []],
        "under 1%, gap 9 or more": [[15], []],
        "1% or more, gap 6 to 9": [[12], []],
        "1% or more, gap 9 or more": [[13], []],
    }


def test_c01_the_sample_takes_one_decision_per_deal_and_moves_of_the_group():
    moves = {10: (30, 0.8), 12: (23, 0.05), 13: (20, 0.05), 14: (25, 0.004), 15: (20, 0.004)}
    r = record([{"moves": moves, "phase": PLAY, "deal": i // 2} for i in range(80)])
    picked = R.pick_moves(r, 8)
    used = np.concatenate([r.column["deal"][d] for d, _ in picked.values()])
    assert len(used) == 32 == len(set(used.tolist()))
    for group, (decisions, chosen) in picked.items():
        assert R.in_group(r, group)[decisions, chosen].all()
    again = R.pick_moves(r, 8)
    assert all((picked[g][0] == again[g][0]).all() for g in picked)


@pytest.mark.parametrize("loss, low, ok", [(3.1, 0.1, True), (3.0, 1.0, False), (9.0, 0.0, False), (9.0, -1.0, False), (None, None, False)])
def test_c02_the_rule_of_the_four_groups(loss, low, ok):
    assert R.passes({"loss": loss, "low": low}) == ok


@pytest.fixture(scope="module")
def played():
    """A small real record: 16 deals of a small random network, with the full arrays."""
    env = engine()
    torch.manual_seed(26)
    from tarok_train import model, train

    cfg = train.load_config(train.TRAIN_DIR / "configs" / "smoke-a-ci.toml")
    net = model.build_network(cfg["model"], "mlp").eval()
    settings = S.Settings(deals=16, tables=8, seed=24000, decisions=8, playouts=2, threads=1, resamples=50)
    rec = S.play_deals(net, S.ACT_CFG, settings, torch.device("cpu"), env, keep=True)
    plays = S.run_playouts(net, S.ACT_CFG, settings, torch.device("cpu"), env, rec)
    data = {f"decision_{k}": v for k, v in rec["decisions"].items()}
    data.update({f"full_{k}": v for k, v in rec["full"].items()}, picks=plays["picks"], playouts=plays["results"])
    return env, net, data, rec


def test_c01_the_replay_lands_on_the_recorded_decisions(played):
    env, net, data, rec = played
    r = R.Record(data)
    decisions = np.array([np.flatnonzero((r.column["deal"] == d) & (r.column["phase"] == PLAY))[2] for d in (0, 3, 9)])
    moves = r.column["action"][decisions]
    values = R.play_moves(net, S.ACT_CFG, env, r, 24000, decisions, moves, 3, torch.device("cpu"), 1)
    assert values.shape == (2, 3, 3) and np.isfinite(values).all()


def test_c01_another_network_than_the_records_stops_the_script(played):
    env, net, data, _ = played
    r = R.Record(data)
    r.policy = np.roll(r.policy, 1, axis=1)
    decisions = np.flatnonzero(r.column["phase"] == PLAY)[[3]]
    with pytest.raises(RuntimeError, match="another policy"):
        R.play_moves(net, S.ACT_CFG, env, r, 24000, decisions, r.column["action"][decisions], 1, torch.device("cpu"), 1)


def test_c01_the_last_card_of_a_deal_is_worth_its_result(played):
    """At the last decision of a deal nothing is left to sample: choice and move both give the deal's reward."""
    env, net, data, rec = played
    r = R.Record(data)
    last = np.array([np.flatnonzero(r.column["deal"] == d)[-1] for d in (1, 10)])
    assert (r.column["n_legal"][last] == 1).all()
    values = R.play_moves(net, S.ACT_CFG, env, r, 24000, last, r.column["action"][last], 2, torch.device("cpu"), 1)
    truth = rec["reward"][[1, 10], r.column["seat"][last]] * 50
    assert values == pytest.approx(np.broadcast_to(truth[None, :, None], values.shape), abs=1e-3)
