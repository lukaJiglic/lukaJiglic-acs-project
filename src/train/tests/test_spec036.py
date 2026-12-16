"""Tests for spec 036 part 2, criteria 12 to 16: the rule toggles in the environment, the binding
and the trainer.

The name of each test starts with its criterion number. The module is built with
`maturin develop --release` in `src/train/tarok_env`. Where it is not built the tests that need it
are skipped; with TAROK_REQUIRE_ENV=1 (set in CI) a missing module is a failure instead.
"""

import json
import os

import numpy as np
import pytest

if os.environ.get("TAROK_REQUIRE_ENV") == "1":
    import tarok_env
else:
    tarok_env = pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")

from tarok_train import env as engine_env  # noqa: E402  (needs tarok_env)

SCORING = ["S15", "S22", "S25", "S26", "S28", "S29", "S31", "S32", "S33"]
PLAY = ["S14", "S18", "S40"]
HALF = {"default_share": 0.5, "play_share": 0.5, "toggles": SCORING + PLAY}
DEFAULT_TEXT = tarok_env.rules_text("default")


def play_on(env, steps, seed=0):
    """Random legal steps inside the engine."""
    env.run_random(steps, seed)


# ---- criterion 13: the binding ----


def test_c13_tables_take_a_rules_plan():
    tables = tarok_env.Tables(64, 5, 1, HALF)
    plan = tables.rules_plan
    assert plan["default_share"] == 0.5 and plan["play_share"] == 0.5
    assert plan["toggles"] == ["S14", "S15", "S18", "S22", "S25", "S26", "S28", "S29", "S31", "S32", "S33", "S40"]
    texts = [tables.rules(t) for t in range(64)]
    # About half the runs are drawn; with 64 tables some differ from the Default, some do not.
    assert any(text != DEFAULT_TEXT for text in texts)
    assert any(text == DEFAULT_TEXT for text in texts)
    assert all("S6=b" in text for text in texts)  # the switch stays off until spec 037
    # Without a plan every table plays the Default.
    default = tarok_env.Tables(8, 5, 1)
    assert default.rules_plan == {"default_share": 1.0, "play_share": 0.0, "toggles": [], "switch_share": 0.0}
    assert {default.rules(t) for t in range(8)} == {DEFAULT_TEXT}


@pytest.mark.parametrize(
    "plan, words",
    [
        ({"default_share": 0.5, "play_share": 0.5, "toggles": ["S99"]}, "S99"),
        ({"default_share": 0.5, "play_share": 0.5, "toggles": ["S6"]}, "S6"),
        ({"default_share": 0.5, "play_share": 0.5, "toggles": ["S25", "S25"]}, "S25"),
        ({"default_share": 1.5, "play_share": 0.5, "toggles": []}, "default_share"),
        ({"default_share": 0.5, "play_share": -1.0, "toggles": []}, "play_share"),
        ({"default_share": 0.5, "play_share": 0.5}, "toggles"),
        ({"default_share": 0.5, "play_share": 0.5, "toggles": [], "extra": 1}, "extra"),
    ],
)
def test_c13_a_bad_plan_is_an_error_naming_it(plan, words):
    with pytest.raises(ValueError, match=words):
        tarok_env.Tables(4, 1, 1, plan)


def test_c13_finished_rules_name_the_rules_of_each_ended_deal():
    env = engine_env.EngineEnv(16, 9, 2, rules={"default_share": 0.0, "play_share": 1.0, "toggles": ["S25", "S40"]})
    columns = list(tarok_env.RULE_TOGGLES)
    s25, s40 = columns.index("S25"), columns.index("S40")
    seen = 0
    for step in range(600):
        before = [env.rules(t) for t in range(16)]
        env.run_random(1, step)
        finished = env.finished_rules
        assert finished.shape == (16, len(columns))
        ended = env.finished_contracts >= 0
        assert ((finished[:, 0] >= 0) == ended).all()
        for t in np.flatnonzero(ended):
            assert finished[t, s40] == 1  # play_share 1: S40 b in every run
            assert f"S25={'ab'[finished[t, s25]]}" in before[t]
            seen += 1
    assert seen > 50


def test_c13_play_deal_and_records_take_rules():
    rng = np.random.default_rng(3)
    differ = 0
    for seed in range(40):
        choices = [int(c) for c in rng.integers(0, 1 << 30, size=400)]
        default, _, slots = tarok_env.play_deal(seed, seed % 4, choices)
        assert tarok_env.play_deal(seed, seed % 4, choices, rules="default")[0] == default
        entries, _, slots_t = tarok_env.play_deal(seed, seed % 4, choices, rules="taroknet")
        differ += entries != default
        record = tarok_env.record_json(seed, seed % 4, slots_t, rules="taroknet")
        assert json.loads(record)["preset"] == "taroknet"
        assert tarok_env.replay_record(record) == entries
        assert tarok_env.replay_record(record, rules="taroknet") == entries
        assert tarok_env.replay_record(record, rules=tarok_env.rules_text("taroknet")) == entries
        with pytest.raises(ValueError, match="played under"):
            tarok_env.replay_record(record, rules="default")
        # The Default record replays as before.
        assert tarok_env.replay_record(tarok_env.record_json(seed, seed % 4, slots)) == default
    assert differ > 5
    with pytest.raises(ValueError, match="S99"):
        tarok_env.play_deal(0, 0, [0] * 400, rules="S99=a")
    with pytest.raises(ValueError, match="S25"):
        tarok_env.record_json(seed, seed % 4, slots, rules="S25=z")
    with pytest.raises(ValueError, match="S99"):
        tarok_env.replay_record(tarok_env.record_json(seed, seed % 4, slots), rules="S99=b")


def test_c13_rules_text_and_slots():
    assert tarok_env.rules_text() == DEFAULT_TEXT
    assert tarok_env.rules_text("S25=b").replace("S25=b", "S25=a") == DEFAULT_TEXT
    assert list(tarok_env.RULE_PRESETS) == ["default", "pagat", "majority", "taroknet"]
    slots = tarok_env.rule_slots()
    assert len(slots) == 23
    assert slots[0] == ("S15", "a", 1346) and slots[-1] == ("S6", "a", 1368)


# ---- criterion 12: the state ----


def test_c12_the_state_round_trips_with_the_plan():
    env = engine_env.EngineEnv(12, 31, 2, rules=HALF)
    play_on(env, 3000)
    state = env.get_state()
    assert state["rules_plan"]["toggles"] == sorted(HALF["toggles"], key=list(tarok_env.RULE_TOGGLES).index)
    other = engine_env.EngineEnv(12, 31, 1, rules=HALF)
    other.set_state(state)
    assert [other.rules(t) for t in range(12)] == [env.rules(t) for t in range(12)]
    assert np.array_equal(other.observe()["state"], env.observe()["state"])
    # Both go on the same way.
    play_on(env, 200, seed=5)
    play_on(other, 200, seed=5)
    assert np.array_equal(other.observe()["state"], env.observe()["state"])
    # A state of another plan does not fit.
    with pytest.raises(ValueError, match="rules plan"):
        engine_env.EngineEnv(12, 31, 1).set_state(state)


def test_c12_an_old_state_reads_as_the_default_plan():
    env = engine_env.EngineEnv(6, 8, 1)
    play_on(env, 500)
    state = env.get_state()
    del state["rules_plan"]
    other = engine_env.EngineEnv(6, 8, 1)
    other.set_state(state)
    assert np.array_equal(other.observe()["state"], env.observe()["state"])
    with pytest.raises(ValueError, match="rules plan"):
        engine_env.EngineEnv(6, 8, 1, rules=HALF).set_state(state)


def test_c12_make_reads_the_rules_section():
    cfg_env = {"kind": "engine", "tables": 4, "threads": 1}
    env = engine_env.make(cfg_env, 3, HALF)
    assert env.rules_plan["default_share"] == 0.5
    assert engine_env.make(cfg_env, 3).rules_plan["toggles"] == []


# ---- criterion 14: the trainer ----

import copy  # noqa: E402
import tomllib  # noqa: E402
from pathlib import Path  # noqa: E402

import torch  # noqa: E402

from tarok_train import rules as R  # noqa: E402
from tarok_train import train  # noqa: E402

CONFIGS = Path(__file__).resolve().parents[1] / "configs"
CI_TOML = CONFIGS / "smoke-a-ci.toml"
CPU = torch.device("cpu")


def ci_cfg(rules=None, **overrides):
    """The small engine config of spec 008 with a rules plan and 'section.key' overrides."""
    cfg = train.load_config(CI_TOML)
    if rules is not None:
        cfg["rules"] = {"switch_share": 0.0, **copy.deepcopy(rules)}  # spec 037 added switch_share
    for dotted, value in overrides.items():
        section, key = dotted.split(".")
        cfg[section][key] = value
    train.validate_config(cfg)
    return cfg


def test_c14_every_config_plays_the_default():
    paths = sorted(CONFIGS.glob("*.toml"))
    assert len(paths) >= 28
    for path in paths:
        with open(path, "rb") as file:
            section = tomllib.load(file)["rules"]
        # The runs with drawn rules: tested below, in test_spec037_part4.py and in test_spec039.py.
        if path.name in ("toggles-check.toml", "contracts-check.toml") or path.name.startswith("rare-"):
            continue
        assert section == {"default_share": 1.0, "play_share": 0.0, "toggles": [], "switch_share": 0.0}, path.name
        train.load_config(path)


def test_c26_the_check_run_is_its_base_key_by_key_but_name_seed_and_rules():
    check = train.load_config(CONFIGS / "toggles-check.toml")
    base = train.load_config(CONFIGS / "team-shaping-c2.toml")
    assert check["rules"] == {"default_share": 0.5, "play_share": 0.5, "toggles": SCORING + PLAY, "switch_share": 0.0}
    assert (check["run"]["name"], check["run"]["seed"]) == ("toggles-check", 36)
    assert check["ppo"]["shaping_weight"] == base["ppo"]["shaping_weight"] == 1.0
    for section in base:
        for key in base[section]:
            if (section, key) in {("run", "name"), ("run", "seed")} or section == "rules":
                continue
            assert check[section][key] == base[section][key], (section, key)
    assert set(check) == set(base) and all(set(check[k]) == set(base[k]) for k in base)


def test_c14_an_older_checkpoint_resumes_with_the_default_plan():
    assert train.LATER_KEYS[("rules", "default_share")] == 1.0
    assert train.LATER_KEYS[("rules", "play_share")] == 0.0
    assert train.LATER_KEYS[("rules", "toggles")] == []
    assert train.LATER_KEYS[("rules", "switch_share")] == 0.0  # spec 037
    old = train.load_config(CI_TOML)
    del old["rules"]
    cfg = train.with_later_keys(old)
    assert cfg["rules"] == {"default_share": 1.0, "play_share": 0.0, "toggles": [], "switch_share": 0.0}
    train.validate_config(cfg)
    # The list is a copy: a change in one config does not reach LATER_KEYS.
    cfg["rules"]["toggles"].append("S25")
    assert train.LATER_KEYS[("rules", "toggles")] == []


@pytest.mark.parametrize(
    "rules, words",
    [
        ({"default_share": 0.5, "play_share": 0.5, "toggles": ["S6"]}, "S6"),
        ({"default_share": 0.5, "play_share": 0.5, "toggles": ["S99"]}, "S99"),
        ({"default_share": 0.5, "play_share": 0.5, "toggles": ["S25", "S25"]}, "twice"),
        ({"default_share": 1.5, "play_share": 0.5, "toggles": []}, "default_share"),
        ({"default_share": 0.5, "play_share": -0.5, "toggles": []}, "play_share"),
    ],
)
def test_c14_a_bad_rules_table_is_refused(rules, words):
    cfg = train.load_config(CI_TOML)
    cfg["rules"] = {"switch_share": 0.0, **rules}
    with pytest.raises(train.ConfigError, match=words):
        train.validate_config(cfg)


def test_c14_the_mock_takes_only_the_default_plan():
    cfg = train.load_config(CONFIGS / "mock.toml")
    cfg["rules"] = {"switch_share": 0.0, **HALF}
    with pytest.raises(train.ConfigError, match="mock"):
        train.validate_config(cfg)
    cfg["rules"] = {"default_share": 1.0, "play_share": 0.5, "toggles": ["S25"], "switch_share": 0.0}
    train.validate_config(cfg)  # every run is the Default


def test_c14_the_run_logs_the_rules_of_its_seat_deals():
    trainer = train.Trainer(ci_cfg(HALF, **{"ppo.seat_deals_per_update": 64}), CPU)
    try:
        stats = trainer.run(2)
    finally:
        trainer.close()
    for update in stats:
        total = update["rules/seat_deals"]
        assert total >= 64
        for toggle in HALF["toggles"]:
            shares = [update[f"rules/{toggle}_{letter}"] for letter in R.RULE_LETTERS[toggle]]
            assert abs(sum(shares) - 1.0) < 1e-9, toggle
        assert 0.0 <= update["rules/default_share"] <= 1.0
        assert abs(update["rules/default_seat_deals"] - update["rules/default_share"] * total) < 1e-6
        if update["rules/default_seat_deals"]:
            assert -10.0 < update["rules/default_reward"] < 10.0
    # The tables drew rules: with 16 tables at half Default, both kinds of runs occur.
    texts = {trainer.env.rules(t) for t in range(trainer.n)}
    assert len(texts) > 1


def test_c14_a_default_plan_logs_as_before():
    trainer = train.Trainer(ci_cfg(), CPU)
    try:
        stats = trainer.run(1)
    finally:
        trainer.close()
    assert not any(name.startswith("rules/") for name in stats[0])
    assert trainer.env.rules_plan == {"default_share": 1.0, "play_share": 0.0, "toggles": [], "switch_share": 0.0}


def test_c14_the_counts_follow_the_finished_rules():
    """The shares come from the rules of the deals that ended: a plan with S25 b in every drawn run
    and no Default runs logs S25 b for every seat-deal."""
    plan = {"default_share": 0.0, "play_share": 1.0, "toggles": ["S25", "S40"]}
    trainer = train.Trainer(ci_cfg(plan), CPU)
    try:
        update = trainer.run(1)[0]
    finally:
        trainer.close()
    assert update["rules/S40_b"] == 1.0 and update["rules/S40_a"] == 0.0
    assert 0.0 < update["rules/S25_b"] < 1.0  # S25 is drawn uniformly
    # Exactly the Default only where S25 a and S40 a: never, since S40 b is in every run.
    assert update["rules/default_share"] == 0.0 and update["rules/default_reward"] == 0.0


class FixedRules:
    """A stand-in environment whose deals that ended were played under given rules."""

    def __init__(self, codes):
        self.finished_rules = np.asarray(codes, dtype=np.int64)


def codes_of(text: str) -> list:
    letters = dict(item.split("=") for item in tarok_env.rules_text(text).split(","))
    return ["abc".index(letters[toggle]) for toggle in tarok_env.RULE_TOGGLES]


def test_c14_the_counts_take_the_trained_seats_of_each_ended_deal():
    """_count_rules on two ended deals with known rules, seats and rewards: the counts take the
    rules of the deal that ended, only the trained seats, and the reward of the Default deal only."""
    trainer = train.Trainer(ci_cfg(HALF), CPU)
    try:
        trainer.env = FixedRules([codes_of("default"), codes_of("S25=b,S40=b"), [-1] * len(tarok_env.RULE_TOGGLES)])
        trainer.frozen[:] = False
        trainer.rule[:] = False
        trainer.frozen[0, 1] = True  # deal 0: three trained seats
        trainer.rule[1, [2, 3]] = True  # deal 1: two trained seats
        reward = np.array([[1.0, 5.0, 2.0, -8.0], [3.0, 4.0, -3.0, -4.0]])
        trainer._count_rules(np.array([0, 1]), reward)
        stats = trainer.rule_stats()
    finally:
        trainer.close()
    assert stats["rules/seat_deals"] == 5.0
    assert stats["rules/S25_a"] == 3 / 5 and stats["rules/S25_b"] == 2 / 5
    assert stats["rules/S40_a"] == 3 / 5 and stats["rules/S40_b"] == 2 / 5
    assert stats["rules/S32_a"] == 1.0 and stats["rules/S32_c"] == 0.0
    assert stats["rules/default_seat_deals"] == 3.0 and stats["rules/default_share"] == 3 / 5
    assert stats["rules/default_reward"] == (1.0 + 2.0 - 8.0) / 3  # seat 1 is frozen: left out
    # The counts start again after each update.
    assert trainer.rule_counts.sum() == 0 and trainer.default_reward == [0.0, 0]


# ---- criterion 15: what a model was trained on, and what was measured ----

MODELS = Path(__file__).resolve().parents[3] / "models"


def test_c15_the_python_lists_match_the_engine():
    assert R.RULE_TOGGLES == tuple(tarok_env.RULE_TOGGLES)
    assert R.to_text(R.default_rules()) == tarok_env.rules_text()
    for toggle in R.RULE_TOGGLES:
        for letter in R.RULE_LETTERS[toggle]:
            tarok_env.rules_text(f"{toggle}={letter}")
        with pytest.raises(ValueError):
            tarok_env.rules_text(f"{toggle}={chr(ord(R.RULE_LETTERS[toggle][-1]) + 1)}")


def test_c15_released_models_hold_the_default_of_before_s41_only():
    from tarok_train import weights as W

    for name in ("tarok-c1", "tarok-c2"):
        _, meta = W.read(MODELS / name / "model.safetensors")
        trained, measured = R.model_rules(meta)
        assert trained == {**R.default_rules(), "S41": ["a"]}, name
        assert measured == {**R.default_rules(), "S41": ["a"]}, name


def test_c15_the_text_form_round_trips_and_refuses_bad_items():
    values = R.trained_rules(HALF)
    assert values["S32"] == ["a", "b", "c"] and values["S14"] == ["a", "b"] and values["S6"] == ["b"]
    assert R.from_text(R.to_text(values)) == values
    # Spec 041: a list without S41 is from before engine 0.7.0, where the side wrote pagat ultimo.
    assert values["S41"] == ["b"]
    assert R.from_text(R.to_text(values).replace(",S41=b", "")) == {**values, "S41": ["a"]}
    old = {toggle: letters for toggle, letters in values.items() if toggle != "S41"}
    assert R.model_rules({R.TRAINED_KEY: old}) == ({**values, "S41": ["a"]}, R.rules_before_s41())
    assert R.trained_rules({"default_share": 0.5, "play_share": 0.0, "toggles": ["S14", "S25"]})["S14"] == ["a"]
    assert R.trained_rules({"default_share": 1.0, "play_share": 0.5, "toggles": ["S25"]}) == R.default_rules()
    for bad in ("S99=a", "S25=z", "S25", R.to_text(values).replace("S6=b,", "")):
        with pytest.raises(ValueError):
            R.from_text(bad)


def test_c15_a_checkpoint_holds_both_lists(tmp_path):
    trainer = train.Trainer(ci_cfg(HALF), CPU)
    try:
        trainer.run(1)
        trainer.save(tmp_path / "a.pt")
    finally:
        trainer.close()
    data = torch.load(tmp_path / "a.pt", map_location="cpu", weights_only=True)
    trained, measured = R.model_rules(data)
    assert trained == R.trained_rules(HALF)
    assert measured == R.default_rules()
    # A resumed run keeps them; a fine-tune from it under the Default plan inherits them.
    again = train.Trainer.load(tmp_path / "a.pt", CPU)
    try:
        assert again.model_rules() == (trained, measured)
    finally:
        again.close()
    tuned = train.Trainer(ci_cfg(), CPU)
    try:
        tuned.init_from(tmp_path / "a.pt")
        assert tuned.model_rules() == (trained, measured)
    finally:
        tuned.close()
    # A checkpoint from before spec 036 has neither list: the Default.
    del data["trained_rules"], data["measured_rules"]
    assert R.model_rules(data) == (R.rules_before_s41(), R.rules_before_s41())


# ---- criterion 16: the rule inputs of a checkpoint ----

from tarok_train import rule_inputs  # noqa: E402
from tarok_train.model import build_critic, build_network  # noqa: E402


def stored_states(count=500, seed=16):
    """`count` observations of random Default play: tokens, lengths, states, masks and critic rows."""
    env = engine_env.EngineEnv(100, seed, 2)
    rows = {name: [] for name in ("tokens", "n_tokens", "state", "mask", "critic")}
    step = 0
    while sum(len(chunk) for chunk in rows["state"]) < count:
        env.run_random(7, step)
        obs = env.observe()
        for name in rows:
            rows[name].append(np.array(obs[name], copy=True))
        step += 1
    return {name: np.concatenate(chunks)[:count] for name, chunks in rows.items()}


def under(features: np.ndarray, preset: str) -> np.ndarray:
    """The rows with their rule features set to those of `preset`."""
    out = features.copy()
    slots = tarok_env.rule_slots()
    letters = dict(item.split("=") for item in tarok_env.rules_text(preset).split(","))
    for toggle, letter, feature in slots:
        out[:, feature] = 1.0 if letters[toggle] == letter else 0.0
    return out


def outputs(net, critic, kind, rows, state, critic_rows):
    tokens = torch.from_numpy(rows["tokens"]).long()
    length = torch.from_numpy(rows["n_tokens"]).long()
    mask = torch.from_numpy(rows["mask"])
    state = torch.from_numpy(state)
    with torch.no_grad():
        if kind == "transformer":
            out = net.forward_prefix(tokens, length, state, mask)
        else:
            out = net(state, mask)
        value = critic(torch.from_numpy(critic_rows))
    logits = out.logits.masked_fill(~mask, 0.0)
    return [logits, out.q, out.value, out.partner, out.cards, value]


def test_c16_the_tool_names_the_engines_rule_features():
    assert rule_inputs.rule_slots() == [tuple(item) for item in tarok_env.rule_slots()]


@pytest.mark.parametrize("kind", ["transformer", "mlp"])
def test_c16_the_outputs_are_equal_under_every_preset(kind):
    torch.manual_seed(16)
    cfg_model = train.load_config(CI_TOML)["model"]
    net, critic = build_network(cfg_model, kind).eval(), build_critic(cfg_model).eval()
    rows = stored_states()
    assert (rows["state"][:, 1346:1369] == under(rows["state"], "default")[:, 1346:1369]).all()
    base = outputs(net, critic, kind, rows, rows["state"], rows["critic"])
    # Before the tool, a non-Default preset changes the outputs: the columns are untrained.
    moved = outputs(net, critic, kind, rows, under(rows["state"], "taroknet"), under(rows["critic"], "taroknet"))
    assert max(float((a - b).abs().max()) for a, b in zip(base, moved)) > 1e-3
    rule_inputs.set_rule_inputs(net, critic)
    # Under the Default nothing changes: the Default columns are kept.
    again = outputs(net, critic, kind, rows, rows["state"], rows["critic"])
    assert max(float((a - b).abs().max()) for a, b in zip(base, again)) == 0.0
    for preset in tarok_env.RULE_PRESETS:
        for extra in ({}, {"S6": "a", "S32": "c"}):  # the switch's G2 slot and S32's third value too
            letters = dict(item.split("=") for item in tarok_env.rules_text(preset).split(","))
            letters.update(extra)
            rules = ",".join(f"{toggle}={letter}" for toggle, letter in letters.items())
            got = outputs(net, critic, kind, rows, under(rows["state"], rules), under(rows["critic"], rules))
            largest = max(float((a - b).abs().max()) for a, b in zip(again, got))
            assert largest < 1e-6, (preset, extra, largest)


def test_c16_the_command_writes_a_new_checkpoint(tmp_path):
    trainer = train.Trainer(ci_cfg(), CPU)
    try:
        trainer.run(1)
        trainer.save(tmp_path / "base.pt")
    finally:
        trainer.close()
    out = tmp_path / "base-rules.pt"
    assert rule_inputs.main(["--checkpoint", str(tmp_path / "base.pt"), "--out", str(out)]) == 0
    assert rule_inputs.main(["--checkpoint", str(tmp_path / "base.pt"), "--out", str(out)]) == 1  # no overwrite
    data = torch.load(out, map_location="cpu", weights_only=True)
    assert data["rule_inputs"]["source"] == "base.pt"
    weight = data["model"]["trunk.0.weight"]
    assert (weight[:, 1347] == weight[:, 1346]).all()  # S15 b from S15 a
    assert (weight[:, 1354] == weight[:, 1355]).all()  # S28 a from S28 b, the Default
    assert (weight[:, 1365:1369] == 0).all()
    assert (data["critic"]["net.0.weight"][:, 1365:1369] == 0).all()
    # A fine-tune starts from it.
    tuned = train.Trainer(ci_cfg(HALF), CPU)
    try:
        tuned.init_from(out)
        tuned.run(1)
    finally:
        tuned.close()


def test_c15_an_export_writes_both_lists(tmp_path):
    from tarok_train import export
    from tarok_train import weights as W

    trainer = train.Trainer(ci_cfg(HALF), CPU)
    try:
        trainer.run(1)
        trainer.save(tmp_path / "a.pt")
    finally:
        trainer.close()
    out = tmp_path / "export"
    assert export.main(["--checkpoint", str(tmp_path / "a.pt"), "--out", str(out), "--no-golden"]) == 0
    _, meta = W.read(out / "model.safetensors")
    assert meta[R.TRAINED_KEY] == R.to_text(R.trained_rules(HALF))
    assert meta[R.MEASURED_KEY] == R.to_text(R.default_rules())
    assert R.model_rules(meta) == (R.trained_rules(HALF), R.default_rules())
    # Criterion 31: values that passed the evaluation are named at the release, trained ones only.
    command = ["--checkpoint", str(tmp_path / "a.pt"), "--out", str(out), "--no-golden", "--overwrite", "--measured"]
    assert export.main([*command, "S14b", "S40b"]) == 0
    _, meta = W.read(out / "model.safetensors")
    assert R.model_rules(meta)[0] == R.trained_rules(HALF)
    assert R.model_rules(meta)[1] == {**R.default_rules(), "S14": ["a", "b"], "S40": ["a", "b"]}
    for wrong in ("S6a", "S14", "S99b", "S14c", "S15b"):
        assert export.main([*command, wrong]) == 2, wrong

