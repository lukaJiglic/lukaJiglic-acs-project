"""Tests for spec 039, part 5 (criteria 19 to 24): the anchored loss, the margin, the floor, the
logs and the stop rule. The name of each test starts with its criterion. The planted mock is
that of test_spec039.py.
"""

import math

import numpy as np
import pytest
import torch

from tarok_train import contract as C
from tarok_train import ppo, replay, train
from tarok_train import rules_check as RC
from tarok_train.guided import GuidedBids
from tarok_train.hand_score import HandScore

from test_spec007 import CPU
from test_spec039 import (
    BERAC, CONFIGS, LEARN, LOW_HAND, SCORE, bid_chance, cards, guided_cfg, guided_log, planted, start_low,
)

NEW = {"loss": "anchored", "margin": 1.0, "floor": 0.01, "floor_weight": 1.0}


def part5_cfg(guided=None, **overrides):
    cfg = guided_cfg(**overrides)
    cfg["guided"].update(NEW if guided is None else {**NEW, **guided})
    return cfg


# ---- criterion 19: the anchored loss ----


def one_decision(advantage, step, guided=True, picked=True, old=-5.0, floor_weight=0.0, anchored=True):
    """The loss of one decision with two legal slots (berač and slot 0), and its gradient by the
    new log-probability of berač. `step`: how far berač has moved from the stored log-probability."""
    new = torch.tensor([old + step], dtype=torch.float64, requires_grad=True)
    rule = ppo.GuidedLoss(slot=1, anchored=anchored, floor=0.01, floor_weight=floor_weight)
    # The log-probabilities of the two slots; the action taken is berač if guided, else slot 0.
    table = torch.stack([torch.full_like(new, -0.01), new], dim=1)
    action_logp = new if guided else table[:, 0]
    loss, part = ppo.guided_policy_loss(
        action_logp, table, torch.tensor([old if guided else -0.01], dtype=torch.float64),
        torch.tensor([advantage], dtype=torch.float64), 0.2, None, rule,
        torch.tensor([guided]), torch.tensor([picked]), torch.tensor([old], dtype=torch.float64),
    )
    return loss.item(), part.item(), torch.autograd.grad(loss, new, allow_unused=True)[0]


@pytest.mark.parametrize(
    "advantage, step, loss, gradient",
    [
        (0.7, 0.0, 0.0, -0.7),  # at the start the pull is the advantage, as in the old loss
        (0.7, 0.7, -0.245, 0.0),  # the lowest point: the step equals the advantage
        (0.7, 4.0, -2.8 + 8.0, 3.3),  # risen too far: pulled back
        (0.7, -4.0, 2.8 + 8.0, -4.7),  # fallen: pulled up, harder than at the start
        (-0.7, 0.0, 0.0, 0.7),
        (9.0, 0.0, 0.0, -3.0),  # the advantage is cut to 3
        (-9.0, 1.0, 3.5, 4.0),
    ],
)
def test_c19_the_anchored_loss_by_hand(advantage, step, loss, gradient):
    got, part, slope = one_decision(advantage, step)
    assert got == pytest.approx(loss) and part == pytest.approx(loss)
    assert slope.item() == pytest.approx(gradient)


def test_c19_a_picked_hand_that_was_not_guided_is_held():
    _, part, slope = one_decision(0.7, 2.0, guided=False)
    assert part == pytest.approx(2.0) and slope.item() == pytest.approx(2.0)
    _, part, slope = one_decision(0.7, -2.0, guided=False)
    assert part == pytest.approx(2.0) and slope.item() == pytest.approx(-2.0)
    _, part, slope = one_decision(0.7, -2.0, guided=False, picked=False)
    assert part == 0.0 and (slope is None or slope.item() == 0.0)


def test_c19_a_step_that_overflows_the_ratio_stays_finite():
    loss, _, slope = one_decision(-1.0, 900.0, old=-900.0)
    assert math.isfinite(loss) and math.isfinite(slope.item())


def test_c19_the_other_decisions_keep_the_clipped_loss():
    """Three decisions, the last one guided: the first two add what they add without it."""
    new = torch.tensor([-1.0, -2.0, -3.0], requires_grad=True)
    old, advantage = torch.tensor([-1.1, -2.0, -3.1]), torch.tensor([1.0, -2.0, 3.0])
    table = torch.full((3, 2), -9.0)
    rule = ppo.GuidedLoss(slot=1, anchored=True, floor=0.01, floor_weight=0.0)
    flags = torch.tensor([False, False, True])
    loss, _ = ppo.guided_policy_loss(new, table, old, advantage, 0.2, None, rule, flags, flags, old)
    gradient = torch.autograd.grad(loss, new)[0]
    full = torch.autograd.grad(ppo.clipped_policy_loss(new, old, advantage, 0.2, None), new)[0]
    assert torch.equal(gradient[:2], full[:2])
    assert gradient[2].item() == pytest.approx((-3.0 + 0.1) / 3, abs=1e-6)


def test_c19_clipped_is_bit_equal_to_the_code_before(monkeypatch):
    """With loss = "clipped" and the floor off, the rule is in place and changes no weight."""
    cfg = guided_cfg(**LEARN)
    runs = []
    for rule in (True, False):
        trainer = planted(monkeypatch, cfg)
        assert trainer.guided.loss == ppo.GuidedLoss(BERAC, False, 0.01, 0.0)
        if not rule:
            update = ppo.update  # without the rule the update runs the code of part 2
            monkeypatch.setattr(ppo, "update", lambda *args: update(*args[:-1], None))
        trainer.run(3)
        assert trainer.history[-1]["guided/bids"] > 0
        runs.append({k: v.clone() for k, v in trainer.net.state_dict().items()})
    assert all(torch.equal(runs[0][k], runs[1][k]) for k in runs[0])


@pytest.mark.parametrize(
    "key, value", [("loss", "other"), ("margin", -0.5), ("floor", 0.0), ("floor", 1.0), ("floor_weight", -1.0)]
)
def test_c19_a_wrong_value_is_refused_and_named(key, value):
    cfg = part5_cfg()
    train.validate_config(cfg)
    cfg["guided"][key] = value
    with pytest.raises(train.ConfigError, match=key):
        train.validate_config(cfg)


def test_c21_a_floor_with_a_warm_up_is_refused():
    with pytest.raises(train.ConfigError, match="floor_weight"):
        train.validate_config(part5_cfg(warmup=5))


def test_c19_an_older_checkpoint_has_the_old_loss():
    cfg = guided_cfg()
    for key in NEW:
        del cfg["guided"][key]
    cfg = train.with_later_keys(cfg)
    assert {key: cfg["guided"][key] for key in NEW} == {"loss": "clipped", "margin": 0.0, "floor": 0.01, "floor_weight": 0.0}


def test_c19_the_older_configs_keep_the_old_loss():
    for path in sorted(CONFIGS.glob("*.toml")):
        guided = train.load_config(path)["guided"]
        if path.name != "rare-berac-3.toml":
            assert (guided["loss"], guided["margin"], guided["floor_weight"]) == ("clipped", 0.0, 0.0), path.name


def test_c19_a_planted_reward_raises_the_bid_and_a_loss_lowers_it(monkeypatch):
    """Without the floor. The bid passes 1e-2 between updates 40 and 50 (measured 2026-12-16); the
    clipped loss needs about 20 on this mock, where every bid wins. The pull is slower by design."""
    for prize, holds in ((2.0, lambda p: p > 1e-2), (-2.0, lambda p: p < 1e-6)):
        trainer = planted(
            monkeypatch, part5_cfg({"floor_weight": 0.0, "margin": 0.0}, **LEARN), prize=staticmethod(lambda deal, x=prize: x)
        )
        start_low(trainer)
        trainer.run(50)
        assert holds(bid_chance(trainer)), (prize, bid_chance(trainer))


# ---- criterion 20: the margin ----


def test_c20_the_margin_moves_the_threshold_of_the_picked_hands():
    score = HandScore.load(SCORE)
    above = float(score.score(cards(*LOW_HAND))[0]) - score.threshold
    state = np.zeros((1, C.STATE_FEATURES), dtype=np.float32)
    start, width = C.STATE_BLOCKS["A1"]
    state[0, start : start + width] = cards(*LOW_HAND)[0]
    state[0, C.PHASE_BLOCK[0] + C.PHASES.index("bidding")] = 1.0
    mask = np.zeros((1, C.N_ACTIONS), dtype=bool)
    mask[0, [0, BERAC]] = True
    for margin, picked in ((above - 0.01, True), (above + 0.01, False)):
        cfg = {**part5_cfg()["guided"], "margin": margin, "share": 1.0}
        guide = GuidedBids(cfg, HandScore.load(SCORE), 1, 1)
        logits = torch.full((1, C.N_ACTIONS), -math.inf)
        logits[0, [0, BERAC]] = torch.tensor([0.0, -4.0])
        one = np.zeros(1, dtype=np.int64)
        _, _, guided, spots = guide.act(
            one, one, {"state": state, "mask": mask}, np.ones(1, dtype=bool), one, torch.zeros(1), logits
        )
        assert (bool(guided[0]), bool(spots[0])) == (picked, picked)
        assert guide.stats()["guided/spots"] == float(picked)


# ---- criterion 21: the floor ----


@pytest.mark.parametrize("guided", [True, False])
def test_c21_the_floor_lifts_every_picked_hand_under_it(guided):
    old = math.log(0.01) - 3.0
    loss, part, slope = one_decision(0.0, 0.0, guided=guided, old=old, floor_weight=1.0)
    assert part == pytest.approx(3.0) and slope.item() == pytest.approx(-1.0)
    _, part, slope = one_decision(0.0, 0.0, guided=guided, old=math.log(0.01) + 0.5, floor_weight=1.0)
    assert part == pytest.approx(0.0) and (slope is None or slope.item() == pytest.approx(0.0))
    _, part, _ = one_decision(0.0, 0.0, guided=guided, picked=False, old=old, floor_weight=1.0)
    assert part == pytest.approx(0.0)


def test_c21_the_floor_holds_a_bid_that_loses(monkeypatch):
    """The same losing bid as above ends near the floor, and not under 1e-6."""
    trainer = planted(monkeypatch, part5_cfg({"margin": 0.0}, **LEARN), prize=staticmethod(lambda deal: -2.0))
    start_low(trainer)
    trainer.run(40)
    assert 1e-3 < bid_chance(trainer) < 0.1


# ---- criterion 22: the logs ----


def test_c22_the_log_of_the_picked_hands(monkeypatch):
    trainer = planted(monkeypatch, part5_cfg({"margin": 0.0}, **LEARN), holders=(1, 2))
    start_low(trainer)
    seen = []
    act = trainer.guided.act

    def spy(rows, seat, obs, own, action, logp, logits):
        out = act(rows, seat, obs, own, action, logp, logits)
        seen.extend(torch.log_softmax(logits, -1)[torch.from_numpy(out[3]), BERAC].tolist())
        return out

    trainer.guided.act = spy
    first, second = trainer.run(1)[0], None
    one = np.array(seen)
    seen.clear()
    second = trainer.run(1)[0]
    two = np.array(seen)
    assert len(one) == first["guided/spots"] > 0
    assert first["guided/logp_mean"] == pytest.approx(one.mean(), rel=1e-5)
    assert first["guided/logp_min"] == pytest.approx(one.min(), rel=1e-5)
    assert first["guided/under_floor"] == pytest.approx((one < math.log(0.01)).mean())
    assert "guided/logp_change" not in first  # there is no update before it
    assert second["guided/logp_change"] == pytest.approx(two.mean() - one.mean(), abs=1e-4)
    assert math.isfinite(first["guided/log_ratio_max"]) and "loss/guided" in first


def test_c22_the_stored_rows_hold_the_bids_own_log_probability(monkeypatch):
    trainer = planted(monkeypatch, part5_cfg({"margin": 0.0}, **LEARN), holders=(1, 2))
    trainer.net.eval()
    trainer.critic.eval()
    trainer.collect()
    deals = trainer.rollout.take()
    ppo.prepare(deals, trainer.cfg["ppo"])
    assert deals.picked.any() and not (deals.guided & ~deals.picked).any()  # the mock has no namings
    assert (deals.picked & ~deals.guided).any()
    batch = deals.to_torch(CPU)
    with torch.no_grad():
        out, _ = ppo.evaluate(trainer.net, trainer.critic, batch)
    own = torch.log_softmax(out.logits, -1)[..., BERAC]
    picked = batch.picked
    assert torch.allclose(own[picked], batch.bid_logp[picked], atol=1e-4)


# ---- criterion 24: the checks of the run ----


def falling(values):
    return RC.bid_fall({u: v for u, v in enumerate(values, start=1)})


def test_c24_the_bid_is_lost_when_it_lies_5_nats_under_its_best_ten_update_mean():
    rise = [-14.0 + 0.5 * k for k in range(20)]
    assert falling(rise) is None
    best = np.mean(rise[-10:])
    assert falling(rise + [best - 4.9]) is None
    assert falling(rise + [-4.0, best - 5.3]) == 22
    # A slow decline is found too: no step is larger than 1.
    slow = falling(rise + [-4.5 - k for k in range(1, 12)])
    assert slow is not None and slow <= 30
    assert falling([-1.0] * 9 + [-30.0]) is None  # no ten updates to compare with yet


def test_c24_the_check_reads_the_log(tmp_path):
    def checks(name, late, learnt=RC.LEARNT, logp=-5.0):
        rows = [
            {"guided/bids": 9.0, "guided/bid_advantage": 20.0, "guided/bid_advantage_count": 9.0, "guided/spots": 20.0,
             "guided/guided_played": 8.0, "guided/guided_entry": 1.0, "loss/total": 1.0,
             "guided/probability": 0.01 if u <= 50 else late, "guided/logp_mean": -5.0 if u < 280 else logp}
            for u in range(1, 301)
        ]
        values = RC.scalars(guided_log(tmp_path, name, rows))
        return {c.name: c.ok for c in RC.guided_checks(values, 300, 0, learnt)}

    assert checks("held", 0.04)["the bid is held"] is True
    assert checks("lost", 0.04, logp=-11.0)["the bid is held"] is False
    # With the floor on, 1% is the floor and not a learnt bid: the exception starts at 5%.
    assert checks("a", 0.04)["guided probability at update 300"] is True
    assert checks("b", 0.04, RC.LEARNT_WITH_FLOOR)["guided probability at update 300"] is False
    assert checks("c", 0.06, RC.LEARNT_WITH_FLOOR)["guided probability at update 300"] is True


def test_c24_the_third_run_is_the_second_but_for_the_name_the_seed_and_the_loss():
    third, second = train.load_config(CONFIGS / "rare-berac-3.toml"), train.load_config(CONFIGS / "rare-berac-2.toml")
    assert (third["run"].pop("name"), third["run"].pop("seed")) == ("rare-berac-3", 41)
    assert (second["run"].pop("name"), second["run"].pop("seed")) == ("rare-berac-2", 40)
    assert {key: third["guided"].pop(key) for key in NEW} == NEW
    for key in NEW:
        second["guided"].pop(key)
    assert third == second


def test_c24_a_learnt_bid_that_falls_back_to_the_floor_is_reported(tmp_path):
    """From 60% to the floor is a fall of 4 nats, under the limit of the stop rule."""
    rows = [
        {"guided/bids": 9.0, "guided/bid_advantage": 20.0, "guided/bid_advantage_count": 9.0, "guided/spots": 20.0,
         "loss/total": 1.0, "guided/probability": p, "guided/logp_mean": math.log(p)}
        for p in [0.6] * 400 + [0.011] * 200
    ]
    values = RC.scalars(guided_log(tmp_path, "back", rows))
    checks = {c.name: c for c in RC.guided_checks(values, 600, 0, RC.LEARNT_WITH_FLOOR)}
    assert checks["the bid is held"].ok and "REPORT" in checks["the bid's probability"].detail
    checks = {c.name: c for c in RC.guided_checks(values, 400, 0, RC.LEARNT_WITH_FLOOR)}
    assert "REPORT" not in checks["the bid's probability"].detail


# ---- criterion 23: the replay test ----


def test_c23_a_replayed_update_starts_at_the_checkpoint_and_leaves_it_as_it_is(monkeypatch, tmp_path):
    cfg = guided_cfg(**LEARN)
    trainer = planted(monkeypatch, cfg)
    trainer.run(2)
    path = tmp_path / "checkpoint-000002.pt"
    trainer.save(path)
    before = path.read_bytes()
    data = torch.load(path, map_location="cpu", weights_only=True)
    arm = {"loss": "anchored", "margin": 0.0, "floor_weight": 0.0}
    copy = replay.copy_of(data, arm, 77, CPU)
    assert copy.updates == 2 and copy.cfg["run"]["seed"] == 77 and copy.cfg["guided"]["loss"] == "anchored"
    assert all(torch.equal(v, data["model"][k]) for k, v in copy.net.state_dict().items())
    assert all(torch.equal(v, data["critic"][k]) for k, v in copy.critic.state_dict().items())
    saved, loaded = data["optimizer"]["state"], copy.optimizer.state_dict()["state"]
    assert all(torch.equal(saved[k]["exp_avg"], loaded[k]["exp_avg"]) for k in saved)
    assert len(copy.pool) == len(data["pool"])
    row = replay.single(data, arm, 77, CPU, probe=None)
    assert row["seed"] == 77 and row["hands"] > 0
    assert row["change"] == pytest.approx(row["after"] - row["before"])
    assert row == replay.single(data, arm, 77, CPU, probe=None)  # a seed repeats
    assert row["change"] != replay.single(data, arm, 78, CPU, probe=None)["change"]
    assert path.read_bytes() == before and [p.name for p in tmp_path.iterdir()] == [path.name]


def test_c23_the_probe_hands_and_the_updates_in_a_row(monkeypatch, tmp_path):
    trainer = planted(monkeypatch, guided_cfg(**LEARN), holders=(1, 2))
    trainer.run(2)
    trainer.save(tmp_path / "a.pt")
    data = torch.load(tmp_path / "a.pt", map_location="cpu", weights_only=True)
    arm = {"loss": "anchored", "margin": 0.0, "floor_weight": 0.0}
    probe = replay.collect_hands(data, arm, [901, 902], CPU)
    stored = np.concatenate([deals.bid_logp[deals.picked & deals.valid] for deals in probe])
    assert len(stored) > 0 and all(deals.picked.any(axis=1).all() for deals in probe)
    copy = replay.copy_of(data, arm, 5, CPU)
    assert replay.probe_logp(copy, probe) == pytest.approx(stored.mean(), abs=1e-4)  # same weights, same hands
    row = replay.single(data, arm, 5, CPU, probe)
    assert row["probe_before"] == pytest.approx(stored.mean(), abs=1e-4)
    assert row["probe_change"] == pytest.approx(row["probe_after"] - row["probe_before"]) != 0.0
    reported = []
    rows, fall = replay.in_a_row(data, arm, 6, CPU, 3, probe, lambda rows: reported.append(len(rows)))
    assert [r["update"] for r in rows] == [0, 1, 2, 3] and fall is None and reported == [2, 3, 4]
    assert rows[0]["probe"] == pytest.approx(stored.mean(), abs=1e-4) and "logp_mean" in rows[-1]


def test_c23_an_interrupted_test_goes_on_and_a_finished_one_is_not_repeated(monkeypatch, tmp_path):
    """The bookkeeping of the command alone: the measuring functions are replaced."""
    import json

    torch.save({}, tmp_path / "c.pt")
    ran, broken = [], [True]

    def single(data, arm, seed, device, probe):
        if broken[0] and arm["loss"] == "anchored" and seed == 12:
            raise RuntimeError("out of memory")
        ran.append((arm["loss"], seed))
        return {"seed": seed, "probe_change": -6.0 if arm["loss"] == "clipped" else 0.5, "change": 0.0}

    monkeypatch.setattr(replay, "SINGLES", 4)
    monkeypatch.setattr(replay, "collect_hands", lambda *a: [])
    monkeypatch.setattr(replay, "single", single)
    monkeypatch.setattr(replay, "in_a_row", lambda *a: ([{"update": 0}], None))
    command = ["--checkpoint", str(tmp_path / "c.pt"), "--seed", "10", "--device", "cpu", "--out", str(tmp_path / "o.json")]
    with pytest.raises(RuntimeError):
        replay.main(command)
    broken[0] = False
    assert replay.main(command) == 0
    assert ran == [(loss, seed) for loss in ("clipped", "anchored") for seed in range(10, 14)]  # each one once
    out = json.loads((tmp_path / "o.json").read_text(encoding="utf-8"))
    assert out["verdict"]["passed"] and [len(out[name]) for name in ("old", "new")] == [4, 4]
    with pytest.raises(SystemExit):
        replay.main(command)
    assert len(ran) == 8
    # An interrupted row and other settings are refused too.
    del out["verdict"]
    for change in ({}, {"row": None, "arms": {"old": {}, "new": {}}}):
        wrong = {k: v for k, v in {**out, **change}.items() if v is not None}
        (tmp_path / "o.json").write_text(json.dumps(wrong), encoding="utf-8")
        with pytest.raises(SystemExit):
            replay.main(command)
    assert len(ran) == 8


def test_c23_the_verdict_by_hand():
    old, new = [-6.0, -7.0, -5.1, 1.0], [0.4, -0.2, 0.1]
    assert replay.verdict(old, new, None) == {
        "old_falls": 3, "new_falls": 0, "new_mean_change": pytest.approx(0.1), "row_fall_at": None,
        "cause_confirmed": True, "passed": True,
    }
    assert replay.verdict(old[1:], new, None)["cause_confirmed"] is False
    assert replay.verdict(old[1:], new, None)["passed"] is False
    assert replay.verdict(old, [*new, -5.5], None)["passed"] is False
    assert replay.verdict(old, [-0.1, 0.0], None)["passed"] is False
    assert replay.verdict(old, new, 60)["passed"] is False
