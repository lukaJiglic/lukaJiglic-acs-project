"""Spec 032, part 2: the failed-claim penalty in the training environment (criterion 11).

The penalty (D210) is in the training reward only. Its reward parts sit in the part of
the bonus, so a seat's ten parts still add up to its reward and each part still sums to
zero over the four seats. Matches score by the paper entries (`evaluate.paper_reward`).
"""

from __future__ import annotations

import json
from pathlib import Path

import numpy as np
import pytest
import torch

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


# --------------------------------------------------------------------------
# Part 3: --init-from and the fine-tune's config (criteria 14 to 16)
# --------------------------------------------------------------------------

CONFIGS = Path(__file__).resolve().parents[1] / "configs"
FINETUNE = CONFIGS / "finetune-c1-early.toml"
MOCK = CONFIGS / "mock.toml"
SIZE_KEYS = ("width", "layers", "heads", "feed_forward", "mlp_hidden", "critic_hidden")


def test_c15_the_finetune_config_is_tarok_c1s_but_the_keys_of_d211():
    from tarok_train import train

    cfg = train.load_config(FINETUNE)
    old = train.load_config(CONFIGS / "full-c-transformer.toml")
    changed = {
        ("run", "name"): "finetune-c1-early",
        ("run", "seed"): 32,
        ("run", "updates"): 1000,
        ("run", "time_limit_minutes"): 240,
        ("entropy_control", "min_weight"): 0.001,
    }
    halved = ("bidding", "contract choice", "king call", "talon pick", "discard", "announcements")
    assert cfg.keys() == old.keys()
    for section in cfg:
        assert cfg[section].keys() == old[section].keys(), section
        for key, value in cfg[section].items():
            if (section, key) in changed:
                assert value == changed[(section, key)], (section, key)
            elif section == "entropy_control" and key == "targets":
                for phase, target in value.items():
                    want = old[section][key][phase] / 2 if phase in halved else old[section][key][phase]
                    assert target == pytest.approx(want), phase
            else:
                assert value == old[section][key], (section, key)
    # Every changed key names its decision in its comment (criterion 15).
    text = FINETUNE.read_text(encoding="utf-8")
    for line in text.splitlines():
        key = line.split("=")[0].strip().strip('"')
        if "=" in line and not line.startswith("#") and (
            key in {"name", "seed", "updates", "time_limit_minutes", "min_weight"} or key in halved
        ):
            assert "D211" in line or "spec 032" in line, line


def mock_finetune_text(tables: int = 8) -> str:
    """The fine-tune's config with mock.toml's [env] and a small batch, for the CPU (criterion 16)."""
    text = FINETUNE.read_text(encoding="utf-8")
    mock = MOCK.read_text(encoding="utf-8")
    env = mock[mock.index("[env]") : mock.index("\n[", mock.index("[env]")) + 1]
    env = "\n".join(f"tables = {tables}" if line.startswith("tables =") else line for line in env.splitlines()) + "\n"
    text = text[: text.index("[env]")] + env + text[text.index("[model]") :]
    for old, new in (
        ("seat_deals_per_update = 2048", "seat_deals_per_update = 24"),
        ("update_batch = 256", "update_batch = 16"),
        ('device = "auto"', 'device = "cpu"'),
    ):
        assert old in text, old
        text = text.replace(old, new)
    return text


@pytest.fixture
def source_checkpoint(tmp_path):
    """A saved checkpoint with the fine-tune's network: one update of the mock config at another seed."""
    from tarok_train import train

    path = tmp_path / "finetune-mock.toml"
    path.write_text(mock_finetune_text(), encoding="utf-8")
    cfg = train.load_config(path)
    cfg["run"]["seed"] = 7
    trainer = train.Trainer(cfg, "cpu")
    trainer.run(1)
    trainer.save(tmp_path / "source.pt")
    trainer.close()
    return path, tmp_path / "source.pt"


def same_weights(module, state: dict) -> bool:
    return all(torch.equal(value, state[name]) for name, value in module.state_dict().items()) and (
        module.state_dict().keys() == state.keys()
    )


def test_c14_init_from_takes_the_weights_and_starts_the_rest_fresh(source_checkpoint):
    from tarok_train import train

    config, checkpoint = source_checkpoint
    data = torch.load(checkpoint, map_location="cpu", weights_only=True)
    trainer = train.Trainer(train.load_config(config), "cpu")
    fresh_weights = trainer.entropy.weights.copy()
    assert not same_weights(trainer.net, data["model"])  # another seed: the test is not empty
    info = trainer.init_from(checkpoint)
    # The weights before the first update's step are the checkpoint's.
    assert same_weights(trainer.net, data["model"]) and same_weights(trainer.critic, data["critic"])
    # A fresh optimizer, entropy controller and counters.
    assert trainer.optimizer.state_dict()["state"] == {}
    assert list(trainer.entropy.weights) == list(fresh_weights)
    assert trainer.updates == 0
    # The pool starts with the checkpoint itself, and its seats play from the start.
    assert len(trainer.pool) == 1 and trainer.pool.snapshots[0].keys() == data["model"].keys()
    assert all(torch.equal(v, data["model"][k]) for k, v in trainer.pool.snapshots[0].items())
    assert trainer.frozen_active and same_weights(trainer.frozen_net, data["model"])
    assert info["checkpoint"] == checkpoint.name and info["updates"] == data["updates"]
    # The first update starts from these weights: check them again just before its step.
    seen = []
    step = trainer.optimizer.step

    def first_step(*args, **kwargs):
        if not seen:
            seen.append(same_weights(trainer.net, data["model"]) and same_weights(trainer.critic, data["critic"]))
        return step(*args, **kwargs)

    trainer.optimizer.step = first_step
    trainer.run(1)
    trainer.close()
    assert seen == [True]


def test_c14_init_from_refuses_another_network(source_checkpoint):
    from tarok_train import train

    config, checkpoint = source_checkpoint
    cfg = train.load_config(config)
    cfg["model"]["heads"] = 8
    trainer = train.Trainer(cfg, "cpu")
    with pytest.raises(train.InitError, match="heads"):
        trainer.init_from(checkpoint)
    trainer.close()


def test_c16_two_updates_of_the_finetune_config_from_a_checkpoint_on_the_cpu(source_checkpoint, tmp_path):
    from tarok_train import train

    config, checkpoint = source_checkpoint
    out = tmp_path / "out"
    code = train.main(["--config", str(config), "--init-from", str(checkpoint), "--updates", "2", "--out-dir", str(out)])
    assert code == 0
    (folder,) = [p for p in out.iterdir() if p.is_dir()]
    info = json.loads((folder / "run-info.json").read_text(encoding="utf-8"))
    assert info["init_from"]["checkpoint"] == checkpoint.name
    summary = json.loads((folder / "summary.json").read_text(encoding="utf-8"))
    assert summary["finished"] and summary["updates"] == 2
    saved = torch.load(folder / "checkpoint-000002.pt", map_location="cpu", weights_only=True)
    assert saved["updates"] == 2 and saved["init_from"]["checkpoint"] == checkpoint.name
    # The entropy controller works with the halved targets and the lower floor.
    assert saved["config"]["entropy_control"]["min_weight"] == 0.001


def test_c14_init_from_refuses_another_kind_and_takes_another_engine(source_checkpoint, tmp_path):
    from tarok_train import train

    config, checkpoint = source_checkpoint
    data = torch.load(checkpoint, map_location="cpu", weights_only=True)
    other_kind = dict(data, network="mlp")
    torch.save(other_kind, tmp_path / "mlp.pt")
    trainer = train.Trainer(train.load_config(config), "cpu")
    with pytest.raises(train.InitError, match="mlp network"):
        trainer.init_from(tmp_path / "mlp.pt")
    trainer.close()
    # A source made on another engine version starts the run all the same: tarok-c1 is 0.4.0.
    older = dict(data, engine_version="0.4.0")
    torch.save(older, tmp_path / "older.pt")
    trainer = train.Trainer(train.load_config(config), "cpu")
    assert trainer.init_from(tmp_path / "older.pt")["engine_version"] == "0.4.0"
    trainer.close()


def test_c14_a_bad_source_stops_the_run_before_its_folder_is_made(source_checkpoint, tmp_path):
    from tarok_train import train

    config, checkpoint = source_checkpoint
    data = torch.load(checkpoint, map_location="cpu", weights_only=True)
    torch.save(dict(data, network="mlp"), tmp_path / "mlp.pt")
    out = tmp_path / "out"
    assert train.main(["--config", str(config), "--init-from", str(tmp_path / "mlp.pt"), "--out-dir", str(out)]) == 2
    assert not out.exists()


def test_c14_a_resumed_finetune_keeps_its_source(source_checkpoint, tmp_path):
    from tarok_train import train

    config, checkpoint = source_checkpoint
    trainer = train.Trainer(train.load_config(config), "cpu")
    info = trainer.init_from(checkpoint)
    trainer.run(1)
    trainer.save(tmp_path / "finetune-1.pt")
    trainer.close()
    again = train.Trainer.load(tmp_path / "finetune-1.pt", "cpu")
    assert again.init_from_info == info and again.updates == 1
    again.close()


def test_c14_init_from_and_resume_do_not_go_together(source_checkpoint):
    from tarok_train import train

    config, checkpoint = source_checkpoint
    with pytest.raises(SystemExit):
        train.main(["--config", str(config), "--init-from", str(checkpoint), "--resume", str(checkpoint)])
