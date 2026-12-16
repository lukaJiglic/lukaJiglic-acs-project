"""Tests for spec 039: the hand score (criteria 2 and 3) and the guided bids (criteria 4 to 7, 10).

The name of each test starts with its criterion. The mock has no hands and no berač, so
`PlantedEnv` plants both: at the first bid a seat may hold a hand that passes the score, the
slot of berač is legal, and bidding it changes the seat's reward by `prize`.
"""

import json
import math
from pathlib import Path
from types import SimpleNamespace

import numpy as np
import pytest
import torch

from tarok_train import contract as C
from tarok_train import mock_env, ppo, train
from tarok_train import rules_check as RC
from tarok_train.guided import CONTRACT_CHOICE, GuidedBids
from tarok_train.hand_score import FEATURES, HandScore, features, fit

from test_spec007 import CPU, small
from test_spec008 import ci_cfg, engine

CONFIGS = Path(__file__).resolve().parents[1] / "configs"
SCORE = CONFIGS / "berac-score.json"
BERAC = 8  # the slot
HAND = C.STATE_BLOCKS["A1"][0]


def cards(*indexes):
    row = np.zeros((1, C.N_CARDS), dtype=bool)
    row[0, list(indexes)] = True
    return row


def suit(number, *ranks):
    """Card indexes of a suit (0 to 3) by rank, 1 the weakest to 8 the king."""
    return [C.N_TAROKS + 8 * number + rank - 1 for rank in ranks]


# The three weakest cards of each suit: no tarok, nothing that has to take a trick.
LOW_HAND = [c for s in range(4) for c in suit(s, 1, 2, 3)]
# Eight high taroks and four kings.
HIGH_HAND = [*range(14, 22), *(c for s in range(4) for c in suit(s, 8))]


# ---- criteria 2 and 3: the hand score ----


def test_c03_the_features_of_hands_computed_by_hand():
    assert FEATURES == (
        "taroks", "taroks squared", "top tarok", "lowest ranks", "highest ranks", "highest ranks squared",
        "lowest ranks squared", "suit lengths squared", "voids",
    )
    # 4 suits of ranks 1, 2, 3: lowest 1 each, highest 3 each, 3 cards each.
    assert features(cards(*LOW_HAND))[0].tolist() == [0, 0, 0, 4, 12, 36, 4, 36, 0]
    # Taroks II and XXI (indexes 1 and 20), srce 1 and 8, karo 5, pik void, križ 2 3 4 5 6 7 8.
    hand = [1, 20, *suit(0, 1, 8), *suit(1, 5), *suit(3, 2, 3, 4, 5, 6, 7, 8)]
    assert len(hand) == 12
    assert features(cards(*hand))[0].tolist() == [2, 4, 21, 1 + 5 + 2, 8 + 5 + 8, 64 + 25 + 64, 1 + 25 + 4, 4 + 1 + 49, 1]


def test_c03_the_score_of_hands_computed_by_hand():
    data = json.loads(SCORE.read_text(encoding="utf-8"))
    score = HandScore(data)
    w = dict(zip(FEATURES, data["weights"]))
    low = (
        data["bias"] + 4 * w["lowest ranks"] + 12 * w["highest ranks"] + 36 * w["highest ranks squared"]
        + 4 * w["lowest ranks squared"] + 36 * w["suit lengths squared"]
    )
    assert score.score(cards(*LOW_HAND))[0] == pytest.approx(low, abs=1e-9)
    assert score.passes(cards(*LOW_HAND))[0]
    assert not score.passes(cards(*HIGH_HAND))[0]


def test_c03_the_score_counts_the_suits_alike_and_reads_only_the_hand():
    score = HandScore.load(SCORE)
    a = cards(3, *suit(0, 1, 2, 3, 4), *suit(1, 2, 3, 5), *suit(2, 1, 4), *suit(3, 1, 6))
    b = cards(3, *suit(2, 1, 2, 3, 4), *suit(0, 2, 3, 5), *suit(3, 1, 4), *suit(1, 1, 6))
    assert score.score(a)[0] == pytest.approx(score.score(b)[0], abs=1e-12)
    with pytest.raises(ValueError, match="shape"):
        score.score(np.zeros((1, C.STATE_FEATURES)))


def test_c02_the_score_file_meets_its_criterion():
    data = json.loads(SCORE.read_text(encoding="utf-8"))
    fresh = data["on_fresh_spots"]
    assert fresh["first_bids"] == 20_000
    assert fresh["better_where_passed"] >= 0.60
    assert fresh["passed_share_of_first_bids"] >= 0.005


def test_c02_the_fit_finds_a_planted_formula():
    rng = np.random.default_rng(2)
    hands = np.zeros((6000, C.N_CARDS), dtype=bool)
    for row in hands:
        row[rng.choice(C.N_CARDS, 12, replace=False)] = True
    few = features(hands)[:, 0] + rng.normal(scale=0.5, size=6000) < 3.5
    bias, weights = fit(hands, few)
    data = {"contract": "berac", "features": list(FEATURES), "bias": bias, "weights": weights, "threshold": 0.0}
    assert (HandScore(data).passes(hands) == few).mean() > 0.85


# ---- criterion 4: the config ----


# The keys of part 5 as the runs before it had them.
OLD_LOSS = {"loss": "clipped", "margin": 0.0, "floor": 0.01, "floor_weight": 0.0}


def guided_cfg(share=0.5, warmup=0, **overrides):
    cfg = small(**{"ppo.collection": "aligned", **overrides})
    cfg["guided"] = {"share": share, "contract": "berac", "score_file": "configs/berac-score.json", "warmup": warmup, **OLD_LOSS}
    return cfg


def test_c04_every_run_config_has_the_table_and_only_the_trial_is_on():
    on = [path.name for path in sorted(CONFIGS.glob("*.toml")) if train.load_config(path)["guided"]["share"] > 0]
    assert on and all(name.startswith("rare-") for name in on), on


@pytest.mark.parametrize(
    "key, value, word",
    [("share", 1.5, "share"), ("share", -0.1, "share"), ("warmup", -1, "warmup"), ("contract", "naprej", "contract"),
     ("contract", "solo brez", "fitted for"), ("score_file", "configs/nothing.json", "does not exist")],
)
def test_c04_a_wrong_value_is_refused_and_named(key, value, word):
    cfg = guided_cfg()
    train.validate_config(cfg)
    cfg["guided"][key] = value
    with pytest.raises(train.ConfigError, match=word):
        train.validate_config(cfg)


def test_c04_guided_bids_need_whole_deals():
    with pytest.raises(train.ConfigError, match="aligned"):
        train.validate_config(guided_cfg(**{"ppo.collection": "rolling"}))


def test_c04_guided_bids_need_a_table_without_rule_seats():
    with pytest.raises(train.ConfigError, match="rule_share"):
        train.validate_config(guided_cfg(**{"opponents.rule_share": 0.2}))


def test_c04_an_older_checkpoint_has_no_guided_bids():
    cfg = guided_cfg()
    del cfg["guided"]
    cfg = train.with_later_keys(cfg)
    assert cfg["guided"]["share"] == 0.0
    train.validate_config(cfg)


def weights_after(cfg, updates=2):
    trainer = train.Trainer(cfg, CPU)
    history = trainer.run(updates)
    return trainer, {k: v.clone() for k, v in trainer.net.state_dict().items()}, history


def test_c04_off_is_off_and_a_guide_that_finds_no_hand_changes_no_weight():
    """The mock's random hands never pass, so a guide with share above 0 draws nothing from the
    run's own generators: the weights equal those with share 0, bit for bit."""
    off, weights_off, history = weights_after(guided_cfg(share=0.0))
    assert off.guided is None
    assert not any(key.startswith("guided/") for key in history[-1])
    on, weights_on, history = weights_after(guided_cfg(share=0.5))
    assert history[-1]["guided/bids"] == 0.0
    assert all(torch.equal(weights_off[k], weights_on[k]) for k in weights_off)


def test_c08_the_trial_is_the_check_run_but_for_the_name_the_seed_and_the_guide():
    trial, base = train.load_config(CONFIGS / "rare-berac.toml"), train.load_config(CONFIGS / "toggles-check.toml")
    assert trial.pop("guided") == {
        "share": 0.5, "contract": "berac", "score_file": "configs/berac-score.json", "warmup": 300, **OLD_LOSS,
    }
    base.pop("guided")
    assert (trial["run"].pop("name"), trial["run"].pop("seed")) == ("rare-berac", 39)
    assert (base["run"].pop("name"), base["run"].pop("seed")) == ("toggles-check", 36)
    assert trial == base


def test_c15_the_second_run_is_the_first_but_for_the_name_the_seed_and_the_warm_up():
    second, first = train.load_config(CONFIGS / "rare-berac-2.toml"), train.load_config(CONFIGS / "rare-berac.toml")
    assert (second["run"].pop("name"), second["run"].pop("seed")) == ("rare-berac-2", 40)
    assert (first["run"].pop("name"), first["run"].pop("seed")) == ("rare-berac", 39)
    assert (second["guided"].pop("warmup"), first["guided"].pop("warmup")) == (0, 300)
    assert second == first


# ---- criterion 5: who is guided ----


class PlantedEnv(mock_env.MockEnv):
    """A mock whose seats may hold a hand that passes, with the slot of berač legal at the first bid."""

    holders = (0, 1, 2, 3)  # the absolute seats that hold LOW_HAND; the others hold HIGH_HAND
    legal_for = (0, 1, 2, 3)  # the seats for which berač is legal
    prize = staticmethod(lambda deal: 0.0)  # added to the bidder's reward, by the table's deal number

    def __init__(self, *args):
        self.bidder = None
        super().__init__(*args)
        self.bidder = np.full(self.n, -1)

    def _prepare(self):
        super()._prepare()
        obs = self._obs
        first = np.flatnonzero(self.t < 4)  # round 0: every seat's first bid
        seat = self._seat[first]
        for array in (obs["state"], obs["critic"]):
            array[:, HAND : HAND + C.N_CARDS] = 0.0
        low = np.isin(seat, self.holders)
        for array in (obs["state"], obs["critic"]):
            array[first[low][:, None], HAND + np.array(LOW_HAND)[None, :]] = 1.0
            array[first[~low][:, None], HAND + np.array(HIGH_HAND)[None, :]] = 1.0
        self._mask[first[np.isin(seat, self.legal_for)], BERAC] = True  # obs["mask"] is this array
        assert obs["mask"] is self._mask

    def step(self, actions, hold=None):
        actions = np.asarray(actions)
        moving = np.ones(self.n, dtype=bool) if hold is None else ~np.asarray(hold)
        bids = moving & (self._phase == 0) & (actions == BERAC)
        self.bidder[bids] = self._seat[bids]
        deal = self.deal.copy()
        done, reward, parts = super().step(actions, hold)
        for table in np.flatnonzero(done & (self.bidder >= 0)):
            plus = self.prize(deal[table])
            reward[table, self.bidder[table]] += plus
            parts[table, self.bidder[table], 0] += plus
        self.bidder[done] = -1
        return done, reward, parts


def planted(monkeypatch, cfg, **attributes):
    env_class = type("Planted", (PlantedEnv,), attributes)
    e = cfg["env"]

    def make(cfg_env, seed, table_streams=False, rules=None):
        return env_class(
            e["tables"], e["mode"], seed, e["min_rounds"], e["max_rounds"], e["legal_per_decision"],
            e["extra_token_probability"], e["feature_density"], table_streams,
        )

    monkeypatch.setattr(train, "make_env", make)
    return train.Trainer(cfg, CPU)


class Watch:
    """Records each row the actor plays: deal, seat, action, the guided flag. `trained` comes from
    the trainer's own list of frozen seats, not from what it tells the guide."""

    def __init__(self, trainer):
        self.rows = []
        act = trainer.guided.act

        def spy(rows, seat, obs, own, action, logp, logits):
            out = act(rows, seat, obs, own, action, logp, logits)
            bidding = obs["state"][:, C.PHASE_BLOCK[0]] > 0.5
            choice = obs["state"][:, C.PHASE_BLOCK[0] + 1] > 0.5
            frozen = trainer.frozen[rows, seat]
            for i in range(len(rows)):
                self.rows.append(
                    {
                        "deal": (int(rows[i]), int(obs["deal"][i])), "seat": int(seat[i]), "trained": not frozen[i],
                        "bidding": bool(bidding[i]), "choice": bool(choice[i]), "legal": bool(obs["mask"][i, BERAC]),
                        "before": int(action[i]), "after": int(out[0][i]), "guided": bool(out[2][i]),
                        "chance": float(torch.softmax(logits[i], -1)[BERAC]),
                        "logp": float(out[1][i]), "own_logp": float(torch.log_softmax(logits[i], -1)[out[0][i]]),
                    }
                )
            return out

        trainer.guided.act = spy


def test_c05_one_seat_per_deal_the_first_that_passes_and_never_a_frozen_one(monkeypatch):
    cfg = guided_cfg(
        **{"opponents.past_share": 0.6, "opponents.snapshot_every": 1, "env.tables": 64, "ppo.seat_deals_per_update": 600}
    )
    trainer = planted(monkeypatch, cfg, holders=(1, 2, 3), legal_for=(0, 2, 3))
    watch = Watch(trainer)
    trainer.run(8)
    deals = {}
    for row in watch.rows:
        deals.setdefault(row["deal"], []).append(row)
    assert len(deals) >= 1000
    assert any(not row["trained"] for row in watch.rows)
    made = candidates = 0
    for rows in deals.values():
        guided = [row for row in rows if row["guided"]]
        assert len(guided) <= 1
        # The candidate: the first trained seat, in the order of the bidding, with the low hand and berač legal.
        able = [row for row in rows if row["bidding"] and row["trained"] and row["legal"] and row["seat"] in (2, 3)]
        candidates += bool(able)
        made += len(guided)
        if guided:
            assert guided[0] is able[0]
            assert guided[0]["after"] == BERAC
        for row in rows:
            assert row["trained"] or not row["guided"]
            if not row["guided"]:
                assert row["after"] == row["before"]  # played as before
            assert row["logp"] == pytest.approx(row["own_logp"], abs=1e-5)  # the network's own (criterion 6)
    assert abs(made / candidates - 0.5) < 5 * math.sqrt(0.25 / candidates)


def test_c05_share_one_guides_every_candidate_and_a_seed_repeats(monkeypatch):
    cfg = guided_cfg(share=1.0)
    runs = []
    for _ in range(2):
        trainer = planted(monkeypatch, cfg)
        stats = trainer.run(2)[-1]
        assert stats["guided/bids"] == stats["guided/candidates"] == stats["rollout/seat_deals"] / 4
        runs.append({k: v.clone() for k, v in trainer.net.state_dict().items()})
    assert all(torch.equal(runs[0][k], runs[1][k]) for k in runs[0])


def test_c05_a_resumed_run_draws_the_same_guided_bids(monkeypatch, tmp_path):
    cfg = guided_cfg()
    whole = planted(monkeypatch, cfg)
    whole.run(2)
    whole.save(tmp_path / "two.pt")
    whole.run(2)
    again = train.Trainer.load(tmp_path / "two.pt", CPU)
    again.run(2)
    a, b = whole.net.state_dict(), again.net.state_dict()
    assert all(torch.equal(a[k], b[k]) for k in a)


# ---- criterion 6: the bid is learnt ----


def test_c06_the_warm_up_takes_a_decision_out_of_the_policy_loss_and_nothing_else():
    new = torch.tensor([-1.0, -2.0, -3.0], requires_grad=True)
    old, advantage = torch.tensor([-1.1, -2.0, -3.1]), torch.tensor([1.0, -2.0, 3.0])
    plain = ppo.clipped_policy_loss(new, old, advantage, 0.2, None)
    ones = ppo.clipped_policy_loss(new, old, advantage, 0.2, torch.ones(3))
    assert torch.equal(plain, ones)
    without = ppo.clipped_policy_loss(new, old, advantage, 0.2, torch.tensor([1.0, 1.0, 0.0]))
    gradient = torch.autograd.grad(without, new)[0]
    full = torch.autograd.grad(ppo.clipped_policy_loss(new, old, advantage, 0.2, None), new)[0]
    assert gradient[2] == 0.0 and torch.equal(gradient[:2], full[:2])


def start_low(trainer, bias=-14.0):
    """The bid starts with a probability under 1e-5 on every hand."""
    layer = trainer.net.heads.policy
    with torch.no_grad():
        layer.weight[BERAC] = 0.0
        layer.bias[BERAC] = bias


def bid_chance(trainer):
    """The mean probability of berač at the first bids of a fresh look at the tables."""
    obs = trainer.env.observe()
    with torch.no_grad():
        out = trainer.net(torch.from_numpy(obs["state"]), torch.from_numpy(obs["mask"]))
    chance = out.logits.softmax(-1)[:, BERAC].numpy()
    return float(chance[obs["mask"][:, BERAC]].mean())


LEARN = {"run.network": "mlp", "env.tables": 64, "ppo.seat_deals_per_update": 256, "ppo.update_batch": 64,
         "opponents.past_share": 0.0, "ppo.entropy_weight": 0.001}


def learn(monkeypatch, updates, warmup=0, **attributes):
    trainer = planted(monkeypatch, guided_cfg(warmup=warmup, **LEARN), **attributes)
    start_low(trainer)
    assert bid_chance(trainer) < 1e-5
    return trainer, trainer.run(updates)


def test_c06_a_planted_reward_raises_the_bid(monkeypatch):
    trainer, history = learn(monkeypatch, 20, prize=staticmethod(lambda deal: 2.0))
    assert bid_chance(trainer) > 1e-2
    assert history[-1]["guided/probability"] > 100 * history[0]["guided/probability"]


def test_c06_with_the_true_behaviour_probability_it_stays_low_as_long(monkeypatch):
    """After the same 20 updates. Later it rises too: Adam scales a tiny steady gradient up to a
    full step (measured 2026-12-15: above 1e-2 ten updates later)."""
    monkeypatch.setattr(
        GuidedBids, "_own_logp", staticmethod(lambda logits, slot: np.full(len(logits), math.log(0.5), np.float32))
    )
    trainer, _ = learn(monkeypatch, 20, prize=staticmethod(lambda deal: 2.0))
    assert bid_chance(trainer) < 1e-4


@pytest.mark.parametrize("warmup, learnt", [(30, True), (0, False)])
def test_c06_the_warm_up_saves_a_bid_that_loses_at_first(monkeypatch, warmup, learnt):
    """Berač loses in the first 30 updates (a table plays one deal per update) and wins after. Read
    20 updates later: without the warm-up the bid had fallen to 1e-38 and is still on its way back
    (it arrives about ten updates later, measured 2026-12-15)."""
    trainer, _ = learn(monkeypatch, 50, warmup=warmup, prize=staticmethod(lambda deal: -2.0 if deal < 30 else 2.0))
    chance = bid_chance(trainer)
    assert (chance > 1e-2) == learnt, chance


# ---- criterion 7: the logs, on the engine ----


def test_c07_the_engine_run_logs_and_plays_the_guided_bids(monkeypatch):
    """Every hand passes, so each deal has a guided seat: share 1. The played berači, the wins and
    the entries are those of the environment."""
    engine()
    cfg = ci_cfg(**{"run.network": "mlp", "env.tables": 256, "ppo.seat_deals_per_update": 2048})
    cfg["ppo"]["collection"] = "aligned"
    cfg["guided"] = {"share": 1.0, "contract": "berac", "score_file": "configs/berac-score.json", "warmup": 1, **OLD_LOSS}
    monkeypatch.setattr(HandScore, "passes", lambda self, hands: np.ones(len(hands), dtype=bool))
    trainer = train.Trainer(cfg, CPU)
    watch = Watch(trainer)
    seen = []
    count = trainer.guided.count

    def spy(stored, reward, trained, env):
        for i, table in enumerate(stored):
            if env.finished_contracts[table] == C.BIDS.index("berac") - 1:
                who = trainer.guided.last_bidder[table]
                if trained[i, who]:
                    seen.append((trainer.guided.seat[table] == who, env.finished_declarer_wins[table], reward[i, who]))
        return count(stored, reward, trained, env)

    trainer.guided.count = spy
    stats = trainer.run(1)[0]
    assert stats["guided/bids"] > 0 and stats["guided/most_likely_share"] <= 1.0
    assert stats["guided/bid_advantage_count"] == stats["guided/bids"] and np.isfinite(stats["guided/bid_advantage"])
    guided = [(w, r) for g, w, r in seen if g]
    assert stats["guided/guided_played"] == len(guided) > 0
    assert stats["guided/guided_win_rate"] == pytest.approx(np.mean([w == 1 for w, _ in guided]))
    assert stats["guided/guided_entry"] == pytest.approx(50 * np.mean([r for _, r in guided]), rel=1e-4)
    # Every deal has a guided seat, so another seat's berač is a reaction and none is the network's own.
    assert stats["guided/own_played"] == 0
    assert stats["guided/reaction_played"] == sum(not g for g, _, _ in seen)
    # A berač pays its declarer +70 or -70 against the others' 0: won and lost entries have that sign.
    assert all((r > 0) == (w == 1) for _, w, r in seen)
    # The guided seat that won the auction named berač at the contract choice.
    choices = [row for row in watch.rows if row["guided"] and not row["bidding"]]
    assert choices and all(row["after"] == BERAC for row in choices)
    # The spots and the two probabilities, counted again from the rows: every hand passes, so a spot
    # is a trained seat's first bid with berač legal.
    first, bid, spots, naming = set(), set(), [], []
    for row in watch.rows:
        who = (row["deal"], row["seat"])
        if row["bidding"]:
            if who not in first and row["trained"] and row["legal"]:
                spots.append(row["chance"])
            first.add(who)
            if row["after"] == BERAC:
                bid.add(who)
        elif row["choice"] and who in bid and row["trained"] and row["legal"]:
            naming.append(row["chance"])
    assert stats["guided/spots"] == len(spots) and stats["guided/won"] == len(naming) >= len(choices)
    assert stats["guided/probability"] == pytest.approx(np.mean(spots), rel=1e-4)
    assert stats["guided/naming_probability"] == pytest.approx(np.mean(naming), rel=1e-4)


def test_c07_a_berac_is_own_only_in_a_deal_without_a_guided_bid():
    guide = GuidedBids(guided_cfg()["guided"], HandScore.load(SCORE), 3, 1)

    class Env:
        finished_contracts = np.full(3, C.BIDS.index("berac") - 1)
        finished_declarer_wins = np.array([1, 0, 1])

    guide.last_bidder[:] = [2, 2, 2]
    guide.seat[:] = [2, 1, -1]  # the declarer was guided; another seat was; none was
    guide.count(np.arange(3), np.array([[0, 0, 1.4, 0], [0, 0, -1.4, 0], [0, 0, 1.4, 0]]), np.ones((3, 4), bool), Env())
    stats = guide.stats()
    got = {who: (stats[f"guided/{who}_played"], stats[f"guided/{who}_entry"]) for who in ("guided", "reaction", "own")}
    assert got == {"guided": (1, pytest.approx(70)), "reaction": (1, pytest.approx(-70)), "own": (1, pytest.approx(70))}


# ---- criterion 10: the checks of the run ----


def guided_log(tmp_path, name, rows):
    from test_spec036_part5 import write_log

    return write_log(tmp_path / name, rows)


def test_c10_the_run_checks_read_the_guided_bids(tmp_path):
    def rows(bids=9.0, late=10.0):
        return [
            {"guided/bids": bids, "guided/guided_played": 8.0, "guided/guided_entry": -40.0 if u <= 100 else late,
             "loss/total": 1.0}
            for u in range(1, 301)
        ]

    def failed(name, **kw):
        return {c.name for c in RC.guided_checks(RC.scalars(guided_log(tmp_path, name, rows(**kw))), 300) if not c.ok}

    assert failed("good") == set()
    assert failed("few", bids=1.0) == {"guided bids by update 100"}
    assert failed("not learnt", late=-60.0) == {"guided entry at update 300"}


def test_c17_a_log_with_the_advantage_is_read_by_it_and_by_the_probability(tmp_path):
    def rows(gain=20.0, late=1e-4, updates=600, early=1e-6):
        return [
            {"guided/bids": 9.0, "guided/guided_played": 8.0, "guided/guided_entry": 50.0 if u <= 100 else -50.0,
             "guided/bid_advantage": gain if u > 50 else -90.0, "guided/bid_advantage_count": 9.0, "guided/spots": 20.0,
             "guided/probability": early if u <= 50 else late, "loss/total": 1.0}
            for u in range(1, updates + 1)
        ]

    def checks(name, last, warmup, **kw):
        report = RC.guided_checks(RC.scalars(guided_log(tmp_path, name, rows(**kw))), last, warmup)
        return {c.name: c.ok for c in report}

    # The declarers' entry fell by 100 points and is not read.
    assert checks("good", 300, 0) == {
        "guided bids by update 100": True, "guided advantage at update 100": True, "guided probability at update 300": True,
    }
    assert checks("no gain", 100, 0, gain=-1.0)["guided advantage at update 100"] is False
    assert checks("flat", 300, 0, late=9e-6)["guided probability at update 300"] is False
    # A bid that is learnt has no advantage left, and cannot rise tenfold again.
    assert all(checks("learnt", 300, 0, gain=-1.0, early=0.2, late=0.6).values())
    # With a warm-up both are read later: at its end, and 300 updates after it.
    assert set(checks("early", 299, 300)) == {"guided bids by update 100"}
    assert set(checks("warm", 600, 300)) == {
        "guided bids by update 100", "guided advantage at update 300", "guided probability at update 600",
    }


def test_c16_the_log_holds_the_advantage_at_the_guided_actions():
    deals = SimpleNamespace(state=np.zeros((2, 3, CONTRACT_CHOICE + 1), dtype=np.float32))
    deals.state[:, 1, CONTRACT_CHOICE] = 1.0
    deals.guided = np.array([[True, True, False], [True, False, False]])
    deals.advantage = np.array([[0.4, -1.0, 9.0], [0.2, 9.0, 9.0]], dtype=np.float32)
    assert GuidedBids.advantage_stats(deals) == {
        "guided/bid_advantage": pytest.approx(15.0), "guided/bid_advantage_count": 2.0,
        "guided/naming_advantage": pytest.approx(-50.0), "guided/naming_advantage_count": 1.0,
    }


def test_the_advantage_tool_reads_a_checkpoint_and_takes_no_step(monkeypatch):
    engine()
    from tarok_train import guided_advantage

    # A hand with the first card scores 1 above the true threshold, any other hand 2 below it.
    true = HandScore.load("configs/berac-score.json").threshold
    monkeypatch.setattr(HandScore, "score", lambda self, hands: true + np.where(np.asarray(hands)[:, 0] > 0.5, 1.0, -2.0))
    monkeypatch.setattr(ppo, "update", lambda *a, **k: pytest.fail("the tool may not train"))
    cfg = ci_cfg()
    cfg["ppo"]["collection"] = "aligned"
    cfg["guided"] = {"share": 0.5, "contract": "berac", "score_file": "configs/berac-score.json", "warmup": 0, **OLD_LOSS}
    out = guided_advantage.measure(cfg, None, 1, 5, CPU, shift=3.0)
    assert out["bid"]["count"] > 0 and np.isfinite(out["bid"]["advantage"]["mean"])
    assert out["naming"]["count"] <= out["bid"]["count"]
    assert sum(band["bids"] for band in out["by_score"]) == out["bid"]["count"]
    assert sum(band["played"] for band in out["by_score"]) == out["naming"]["count"]
    assert [band["from"] for band in out["by_score"]] == [-2.0, 1.0]  # the shift lets the weak hands in
    assert out["step_nats"]["the bid"]["nats"] > 0 and out["step_nats"]["naprej"]["nats"] > 0


def test_the_bands_of_the_advantage_tool_by_hand():
    from tarok_train.guided_advantage import by_score

    low, high = by_score([(-9.0, -0.2, -1.4, True), (-2.5, -0.4, 0.2, False), (1.0, 1.0, 1.4, True)])
    assert (low["from"], low["to"], low["bids"], low["played"], low["win_rate"]) == (None, -2.0, 2, 1, 0.0)
    assert low["advantage"]["mean"] == pytest.approx(-15.0) and low["result"]["mean"] == pytest.approx(-70.0)
    assert (high["from"], high["to"], high["bids"], high["win_rate"]) == (1.0, None, 1, 1.0)


def test_c10_the_default_reward_leaves_out_deals_with_a_guided_bid(monkeypatch):
    trainer = train.Trainer(guided_cfg(), CPU)
    trainer.rules_plan = {"default_share": 0.5, "play_share": 0.0, "toggles": ["S15"], "switch_share": 0.0}
    default = [0 if letter == "a" else 1 for letter in train.DEFAULT_LETTERS.values()]

    class Env:
        finished_rules = np.array([default, default])

    trainer.env = Env()
    trainer.guided.seat[:2] = [2, -1]
    reward = np.array([[5.0, 5.0, 5.0, 5.0], [1.0, 2.0, 3.0, 4.0]])
    trainer._count_rules(np.array([0, 1]), reward)
    assert trainer.default_reward == [10.0, 4]
    # The share of Default deals holds both: the guided bid says nothing about the rules drawn.
    stats = trainer.rule_stats()
    assert stats["rules/default_share"] == 1.0 and stats["rules/default_seat_deals"] == 4
