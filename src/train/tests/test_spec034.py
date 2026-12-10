"""Spec 034: training improvements before the bigger networks.

Written from the criteria before the code. Learning-rate decay (criteria 11 to 13),
`rule-v0` in the opponent pool (criteria 6 to 10), the config and its CPU run
(criteria 14 and 15), and the Python side of the suit order (criteria 2 and 3). The
mapping itself is tested in the engine (tests/suit_order.rs) and in the bots crate.
"""

from __future__ import annotations

import json
from pathlib import Path

import numpy as np
import pytest
import torch

CONFIGS = Path(__file__).resolve().parents[1] / "configs"
BIG = CONFIGS / "full-c-6x256.toml"
MOCK = CONFIGS / "mock.toml"


# ---- learning-rate decay (criteria 11 to 13) ----


def test_c13_the_rate_is_fixed_then_falls_linearly_to_the_final_factor():
    from tarok_train import train

    rate = lambda u: train.learning_rate_at(u, 3000, 3e-4, 1 / 3, 0.1)  # noqa: E731
    assert rate(1) == pytest.approx(3e-4)
    assert rate(2000) == pytest.approx(3e-4)
    assert rate(2001) == pytest.approx(3e-4 * (1 - 0.9 / 1000))
    assert rate(2500) == pytest.approx(3e-4 * 0.55)
    assert rate(3000) == pytest.approx(3e-5)


def test_c13_a_share_of_zero_keeps_the_rate_fixed():
    from tarok_train import train

    assert all(train.learning_rate_at(u, 100, 3e-4, 0.0, 0.1) == pytest.approx(3e-4) for u in range(1, 101))


def test_c13_more_updates_move_the_decay_later():
    from tarok_train import train

    # A run of 30 with share 1/3 decays from update 21; extended to 60 it decays from 41.
    assert train.learning_rate_at(25, 30, 3e-4, 1 / 3, 0.1) < 3e-4
    assert train.learning_rate_at(25, 60, 3e-4, 1 / 3, 0.1) == pytest.approx(3e-4)
    assert train.learning_rate_at(60, 60, 3e-4, 1 / 3, 0.1) == pytest.approx(3e-5)


def test_c13_bad_schedule_values_are_refused(tmp_path):
    from tarok_train import train

    for key, value in (("lr_decay_share", 1.5), ("lr_decay_share", -0.1), ("lr_final_factor", 0.0), ("lr_final_factor", 1.5)):
        cfg = train.load_config(MOCK)
        cfg["ppo"][key] = value
        with pytest.raises(train.ConfigError, match=key):
            train.validate_config(cfg)


def mock_text(path: Path, tables: int = 8, extra=()) -> str:
    """`path` with mock.toml's [env] and a small batch on the CPU."""
    text = path.read_text(encoding="utf-8")
    mock = MOCK.read_text(encoding="utf-8")
    env = mock[mock.index("[env]") : mock.index("\n[", mock.index("[env]")) + 1]
    env = "\n".join(f"tables = {tables}" if line.startswith("tables =") else line for line in env.splitlines()) + "\n"
    # The header comment names the tables too: cut at the table lines themselves.
    text = text[: text.index("\n[env]\n") + 1] + env + text[text.index("\n[model]\n") + 1 :]
    for old, new in (
        ("seat_deals_per_update = 2048", "seat_deals_per_update = 24"),
        ("update_batch = 256", "update_batch = 16"),
        ('device = "auto"', 'device = "cpu"'),
        *extra,
    ):
        assert old in text, old
        text = text.replace(old, new)
    return text


def mock_trainer(tmp_path, extra=(), updates=None):
    from tarok_train import train

    path = tmp_path / "big-mock.toml"
    path.write_text(mock_text(BIG, extra=extra), encoding="utf-8")
    cfg = train.load_config(path)
    if updates is not None:
        cfg["run"]["updates"] = updates
    return path, cfg


def test_c11_c12_the_trainer_sets_and_logs_the_rate(tmp_path):
    from tarok_train import train

    _, cfg = mock_trainer(tmp_path, extra=(("lr_decay_share = 0.3333333333333333", "lr_decay_share = 0.5"),), updates=4)
    trainer = train.Trainer(cfg, "cpu")
    stats = trainer.run(4)
    base = cfg["ppo"]["learning_rate"]
    want = [train.learning_rate_at(u, 4, base, 0.5, cfg["ppo"]["lr_final_factor"]) for u in range(1, 5)]
    assert [s["ppo/learning_rate"] for s in stats] == pytest.approx(want)
    assert want[0] == pytest.approx(base) and want[3] == pytest.approx(base * cfg["ppo"]["lr_final_factor"])
    trainer.close()


def test_c12_a_resume_with_more_updates_recomputes_the_schedule(tmp_path):
    from tarok_train import train

    path, _ = mock_trainer(tmp_path, extra=(("lr_decay_share = 0.3333333333333333", "lr_decay_share = 0.5"),))
    out = tmp_path / "out"
    assert train.main(["--config", str(path), "--updates", "2", "--out-dir", str(out)]) == 0
    (folder,) = [p for p in out.iterdir() if p.is_dir()]
    # Two of two updates: the second ran at the final rate.
    cfg = train.load_config(path)
    base, factor = cfg["ppo"]["learning_rate"], cfg["ppo"]["lr_final_factor"]
    assert train.main(["--resume", str(folder / "checkpoint-000002.pt"), "--updates", "4"]) == 0
    saved = torch.load(folder / "checkpoint-000004.pt", map_location="cpu", weights_only=True)
    assert saved["config"]["run"]["updates"] == 4
    # In a run of 4 with share 0.5, update 3 is the first of the decay.
    assert train.learning_rate_at(3, 4, base, 0.5, factor) < base
    assert saved["optimizer"]["param_groups"][0]["lr"] == pytest.approx(base * factor)


# ---- rule-v0 in the pool (criteria 6 to 10) ----


def test_c10_rule_seats_come_in_their_share_and_never_with_frozen_seats():
    from tarok_train import opponents

    rng = np.random.default_rng(34)
    frozen, rule = opponents.assign_seats(rng, 10_000, 0.2, 3, 0.1, 3, frozen_active=True)
    with_rule = rule.any(axis=1)
    with_frozen = frozen.any(axis=1)
    assert abs(with_rule.mean() - 0.1) < 0.01
    assert abs(with_frozen.mean() - 0.2) < 0.01
    assert not (with_rule & with_frozen).any()
    counts = rule[with_rule].sum(axis=1)
    assert set(np.unique(counts)) == {1, 2, 3}
    # Before the pool has a checkpoint there are no frozen seats, and the rule share stays.
    frozen, rule = opponents.assign_seats(rng, 10_000, 0.2, 3, 0.1, 3, frozen_active=False)
    assert not frozen.any() and abs(rule.any(axis=1).mean() - 0.1) < 0.01


def test_c6_bad_rule_values_are_refused():
    from tarok_train import train

    for key, value in (("rule_share", 0.9), ("rule_share", -0.1), ("max_rule_seats", 0), ("max_rule_seats", 4)):
        cfg = train.load_config(MOCK)
        cfg["opponents"][key] = value
        with pytest.raises(train.ConfigError, match=key):
            train.validate_config(cfg)


def test_c7_rule_seats_play_the_bot_and_are_not_stored(tmp_path):
    from tarok_train import train

    _, cfg = mock_trainer(tmp_path, extra=(("rule_share = 0.1", "rule_share = 0.5"),))
    trainer = train.Trainer(cfg, "cpu")
    seen = {"rule": 0}
    original = trainer.env.bot_actions

    def spy(bots, rows):
        slots = original(bots, rows)
        obs = trainer.env.observe()
        # The mock's rule bot takes the lowest legal slot.
        for row, slot in zip(rows, slots):
            assert slot == int(np.flatnonzero(obs["mask"][row])[0])
        seen["rule"] += len(rows)
        return slots

    trainer.env.bot_actions = spy
    stored = []
    add = trainer.rollout.add

    def check_add(**rows):
        tables, seats = rows["tables"], rows["seat"]
        assert not trainer.rule[tables, seats].any(), "a rule seat's decision was stored"
        stored.append(len(tables))
        return add(**rows)

    trainer.rollout.add = check_add
    stats = trainer.run(2)
    assert seen["rule"] > 0 and sum(stored) > 0
    assert 0 < stats[-1]["opponents/rule_share"] < 1
    trainer.close()


def test_c8_checkpoints_keep_the_rule_seats(tmp_path):
    from tarok_train import train

    _, cfg = mock_trainer(tmp_path, extra=(("rule_share = 0.1", "rule_share = 0.5"),))
    trainer = train.Trainer(cfg, "cpu")
    trainer.run(1)
    trainer.save(tmp_path / "c.pt")
    again = train.Trainer.load(tmp_path / "c.pt", "cpu")
    assert np.array_equal(again.rule, trainer.rule)
    assert again.rule_decisions == trainer.rule_decisions
    trainer.close()
    again.close()


def test_c7_the_engine_plays_rule_seats_with_rule_v0():
    pytest.importorskip("tarok_env")
    import tarok_env

    from tarok_train import env as engine_env

    env = engine_env.EngineEnv(8, 3400, 1)
    bots = env.make_bots("rule-v0", 3400)
    reference = tarok_env.Bots("rule-v0", 8, 3400, "B")
    rows = np.arange(8)
    for _ in range(40):
        a = env.bot_actions(bots, rows)
        b = env.bot_actions(reference, rows)
        assert np.array_equal(a, b)
        env.step(a)


# ---- the config and its CPU run (criteria 14 and 15) ----


def test_c14_the_big_config_is_tarok_c1s_with_six_layers_and_the_improvements():
    from tarok_train import train

    cfg = train.load_config(BIG)
    old = train.load_config(CONFIGS / "full-c-transformer.toml")
    changed = {
        ("run", "name"): "full-c-6x256",
        ("run", "seed"): 34,
        ("model", "layers"): 6,
        ("ppo", "lr_decay_share"): pytest.approx(1 / 3),
        ("ppo", "lr_final_factor"): 0.1,
        ("opponents", "rule_share"): 0.1,
        ("opponents", "max_rule_seats"): 3,
        ("model", "encoding_version"): 2,
    }
    for section in cfg:
        assert cfg[section].keys() == old[section].keys(), section
        for key, value in cfg[section].items():
            want = changed.get((section, key), old[section][key])
            assert value == want, (section, key)
    text = BIG.read_text(encoding="utf-8")
    names = {key for (_, key) in changed}
    for line in text.splitlines():
        key = line.split("=")[0].strip()
        if "=" in line and not line.startswith("#") and key in names:
            assert any(d in line for d in ("D228", "D234", "D235", "D238", "spec 034")), line


def test_c14_every_config_has_the_new_keys_and_old_ones_are_off():
    from tarok_train import train

    # The configs that use the improvements: the 6 x 256 run and the check run of D249,
    # which differs from it in name and layers only (see the next test).
    improved = {BIG, CONFIGS / "check-c-4x256-improved.toml"}
    for path in sorted(CONFIGS.glob("*.toml")):
        cfg = train.load_config(path)
        if path not in improved:
            assert cfg["ppo"]["lr_decay_share"] == 0.0, path.name
            assert cfg["opponents"]["rule_share"] == 0.0, path.name
            assert cfg["model"]["encoding_version"] == 1, path.name


def test_d249_the_check_run_differs_from_6x256_in_name_and_layers_only():
    from tarok_train import train

    big = train.load_config(BIG)
    check = train.load_config(CONFIGS / "check-c-4x256-improved.toml")
    assert check["model"]["layers"] == 4
    differ = {
        (section, key)
        for section in big
        for key in big[section]
        if big[section][key] != check[section][key]
    }
    assert differ == {("run", "name"), ("model", "layers")}
    assert check.keys() == big.keys()
    assert all(check[s].keys() == big[s].keys() for s in big)


def test_c14_a_checkpoint_from_before_reads_the_keys_as_off():
    from tarok_train import train

    cfg = train.load_config(MOCK)
    later = (
        ("ppo", "lr_decay_share"),
        ("ppo", "lr_final_factor"),
        ("opponents", "rule_share"),
        ("opponents", "max_rule_seats"),
        ("model", "encoding_version"),
    )
    for section, key in later:
        del cfg[section][key]
    cfg = train.with_later_keys(cfg)
    train.validate_config(cfg)
    assert cfg["ppo"]["lr_decay_share"] == 0.0 and cfg["opponents"]["rule_share"] == 0.0
    assert cfg["model"]["encoding_version"] == 1


def test_c15_two_updates_of_the_big_config_on_the_cpu_with_everything_on(tmp_path):
    from tarok_train import train

    path, _ = mock_trainer(tmp_path, extra=(("rule_share = 0.1", "rule_share = 0.5"),))
    out = tmp_path / "out"
    assert train.main(["--config", str(path), "--updates", "2", "--out-dir", str(out)]) == 0
    (folder,) = [p for p in out.iterdir() if p.is_dir()]
    summary = json.loads((folder / "summary.json").read_text(encoding="utf-8"))
    assert summary["finished"] and summary["updates"] == 2
    last = summary["last_update"]
    assert last["opponents/rule_share"] > 0
    assert last["ppo/learning_rate"] == pytest.approx(3e-4 * 0.1)


# ---- the suit order in Python (criteria 2 and 3) ----


def test_c2_the_tables_come_from_the_engine_and_order_0_changes_nothing():
    from tarok_train import contract as C
    from tarok_train import suits

    m = suits.suit_map()
    assert m.state.shape == (24, C.STATE_FEATURES) and m.slots.shape == (24, C.N_ACTIONS)
    assert (m.state[0] == np.arange(C.STATE_FEATURES)).all()
    assert (m.slots[0] == np.arange(C.N_ACTIONS)).all()
    assert (m.events[0] == np.arange(C.N_EVENTS)).all()
    for order in range(24):  # every row is a permutation, and the taroks stay
        for name, width in (("state", C.STATE_FEATURES), ("critic", C.CRITIC_FEATURES), ("cards", C.N_CARDS), ("slots", C.N_ACTIONS)):
            assert sorted(getattr(m, name)[order]) == list(range(width)), (name, order)
        assert (m.cards[order][:22] == np.arange(22)).all()
    assert suits.for_version(1) is None and suits.for_version(2) is m
    with pytest.raises(ValueError):
        suits.for_version(3)


def test_c2_canonical_rows_map_back_to_legal_real_slots():
    """A fault in `suits.real_slots` (criterion 18, "the suit map not inverted on the slot") fails
    here. The same fault in the trainer fails test_c3 and test_c3_..._rule_seats_and_aligned through
    the engine's illegal-action error."""
    from tarok_train import suits
    from tarok_train.env import EngineEnv

    env = EngineEnv(16, 34_900, 2)
    m = suits.suit_map()
    rng = np.random.default_rng(34)
    orders_seen = set()
    for _ in range(600):
        obs = env.observe()
        orders_seen.update(obs["suit_order"].tolist())
        canon = m.canonical(obs)
        assert (canon["mask"].sum(axis=1) == obs["mask"].sum(axis=1)).all()
        assert (canon["n_tokens"] == obs["n_tokens"]).all() and (canon["seat"] == obs["seat"]).all()
        scores = rng.random(canon["mask"].shape)
        scores[~canon["mask"]] = -1
        chosen = scores.argmax(axis=1)
        real = m.real_slots(obs["suit_order"], chosen)
        assert obs["mask"][np.arange(env.n), real].all()
        env.step(real)
    assert env.illegal_actions == 0
    assert len(orders_seen) > 12


def test_c3_a_version_2_run_on_the_engine_trains_and_saves_its_version(tmp_path):
    from tarok_train import train

    text = (CONFIGS / "smoke-a-ci.toml").read_text(encoding="utf-8")
    assert text.count("\nencoding_version = 1") == 1
    text = text.replace("\nencoding_version = 1", "\nencoding_version = 2")
    path = tmp_path / "v2.toml"
    path.write_text(text, encoding="utf-8")
    out = tmp_path / "out"
    assert train.main(["--config", str(path), "--updates", "1", "--out-dir", str(out)]) == 0
    (folder,) = [p for p in out.iterdir() if p.is_dir()]
    (checkpoint,) = sorted(folder.glob("checkpoint-*.pt"))
    data = torch.load(checkpoint, map_location="cpu", weights_only=True)
    assert data["encoding_version"] == 2 and data["config"]["model"]["encoding_version"] == 2
    summary = json.loads((folder / "summary.json").read_text(encoding="utf-8"))
    assert summary["finished"]
    # The checkpoint cannot start a run of version 1, nor one of version 2 a checkpoint of 1.
    cfg1 = train.load_config(CONFIGS / "smoke-a-ci.toml")
    with pytest.raises(train.EncodingVersionError):
        train.check_init_source(data, cfg1)


def test_c3_the_export_writes_the_checkpoints_version():
    from tarok_train import weights as W

    sizes = {"width": 8, "layers": 1, "heads": 2, "feed_forward": 16}
    for version in (1, 2):
        meta = W.metadata_for("transformer", sizes, "0.5.1", 3, "0" * 64, version)
        assert meta["encoding_version"] == str(version)
    with pytest.raises(ValueError):
        W.metadata_for("transformer", sizes, "0.5.1", 3, "0" * 64, 3)


def test_c3_version_2_with_rule_seats_and_the_aligned_collection_on_the_engine(tmp_path):
    """Review finding: version 2, rule-v0 seats and the aligned collection together on the real engine.
    A rule bot's real slot pushed through the suit map, or a trained slot not mapped back, is an
    illegal action and stops the run."""
    from tarok_train import train

    text = (CONFIGS / "smoke-a-ci.toml").read_text(encoding="utf-8")
    for old, new in (
        ("\nencoding_version = 1", "\nencoding_version = 2"),
        ('\ncollection = "rolling"', '\ncollection = "aligned"'),
        ("\nrule_share = 0.0", "\nrule_share = 0.5"),
    ):
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    path = tmp_path / "v2-rule-aligned.toml"
    path.write_text(text, encoding="utf-8")
    out = tmp_path / "out"
    assert train.main(["--config", str(path), "--updates", "2", "--out-dir", str(out)]) == 0
    (folder,) = [p for p in out.iterdir() if p.is_dir()]
    summary = json.loads((folder / "summary.json").read_text(encoding="utf-8"))
    assert summary["finished"]
    assert summary["last_update"]["opponents/rule_share"] > 0
