"""Tests for spec 016 (aligned updates), written from its criteria before the code.

The name of each test starts with its criterion number. Criteria 1 and 2: the config key
`[ppo] collection`, and the rolling collection as it was. Criteria 3 to 11: the aligned
collection, on the mock environment on the CPU, and on the engine where the test says so.
Criteria 12 to 14: the hold flag on the Python side. Criterion 15: the two run configs.
The runs of criteria 16 to 19 are not tests.

The mock environment draws its random numbers from one stream for all tables. Holding a
table would then change what the other tables are dealt, so a mock that is to be held is
built with `table_streams=True`: each table draws from its own stream, keyed by the table
and its own step. The trainer builds it that way for the aligned collection.

ROLLING_BEFORE, at the end of this file, holds the statistics of three updates made by the
code before this spec (commit 321838a, a clean tree), produced with a scratch script on the
CPU (criterion 2).
"""

import json
import tomllib
from pathlib import Path

import numpy as np
import pytest
import torch

from tarok_train import mock_env, ppo, train

from test_spec007 import CPU, small
from test_spec008 import ci_cfg, engine
from test_spec009 import by_observation

CONFIGS = Path(__file__).resolve().parents[1] / "configs"
TIMED = ("time/", "speed/")  # the time tags, and the speeds made from them


def numbers(history):
    """The statistics of each update without the time tags."""
    return [{key: value for key, value in stats.items() if not key.startswith(TIMED)} for stats in history]


def aligned(**overrides):
    """The small mock config of spec 007 with the aligned collection."""
    return small(**{"ppo.collection": "aligned", **overrides})


def with_past_seats(**overrides):
    """Aligned, with a past checkpoint in play from the second update on, in many deals."""
    return aligned(**{"opponents.snapshot_every": 1, "opponents.past_share": 0.6, **overrides})


class Recorder:
    """Spies on a trainer: its rounds, its environment steps, the actor's batches, the drops at an update."""

    def __init__(self, trainer):
        self.trainer = trainer
        self.rounds = []  # per round: the tables that play, the frozen seats, what was collected before it
        self.steps = []  # per environment step: the holds, done, reward, and whether held rows stayed
        self.rows = []  # per call of the actor: (updates done, the tables in its batch)
        self.dropped = []  # per update: rows left in the storage when it is cleared

        play_round = trainer.play_round

        def spy_round(playing):
            self.rounds.append(
                {
                    "playing": np.array(playing, dtype=bool).copy(),
                    "frozen": trainer.frozen.copy(),
                    "collected": trainer.collected,
                    "update": trainer.updates,
                    "first": len(self.steps),
                }
            )
            play_round(playing)
            self.rounds[-1]["last"] = len(self.steps)

        trainer.play_round = spy_round

        env = trainer.env
        step = env.step

        def spy_step(actions, hold=None):
            before = {name: value.copy() for name, value in env.observe().items()}
            done, reward, parts = step(actions, hold)
            after = env.observe()
            held = np.zeros(len(actions), dtype=bool) if hold is None else np.asarray(hold).copy()
            same = all(np.array_equal(after[name][held], value[held]) for name, value in before.items())
            self.steps.append({"hold": held, "done": done.copy(), "reward": reward.copy(), "same": same, "update": trainer.updates})
            return done, reward, parts

        env.step = spy_step

        act = trainer.actor.act

        def spy_act(tables, *args, **kwargs):
            self.rows.append((trainer.updates, np.array(tables).copy()))
            return act(tables, *args, **kwargs)

        trainer.actor.act = spy_act

        discard = trainer.rollout.discard

        def spy_discard():
            self.dropped.append(trainer.rollout.pending_rows)
            discard()

        trainer.rollout.discard = spy_discard


def recorded(cfg, updates):
    trainer = train.Trainer(cfg, CPU)
    spy = Recorder(trainer)
    history = trainer.run(updates)
    return trainer, spy, history


# --------------------------------------------------------------------------
# Criterion 1: the config key
# --------------------------------------------------------------------------


def test_c01_a_missing_collection_key_stops_the_run_and_names_the_key():
    cfg = small()
    del cfg["ppo"]["collection"]
    with pytest.raises(train.ConfigError, match="collection"):
        train.validate_config(cfg)
    with pytest.raises(train.ConfigError, match="collection"):
        train.Trainer(cfg, CPU)


@pytest.mark.parametrize("value", ["fast", "Aligned", "", 1, True])
def test_c01_another_value_of_the_collection_key_stops_the_run_and_names_the_key(value):
    cfg = small(**{"ppo.collection": value})
    with pytest.raises(train.ConfigError, match="collection"):
        train.validate_config(cfg)


def test_c01_rolling_and_aligned_are_the_two_values():
    for value in ("rolling", "aligned"):
        train.validate_config(small(**{"ppo.collection": value}))


def test_c01_every_config_has_the_key_and_the_configs_that_existed_are_rolling():
    files = sorted(CONFIGS.glob("*.toml"))
    assert len(files) >= 17
    for path in files:
        cfg = train.load_config(path)  # validates: a file without the key is refused
        # Later runs are aligned (D159): the training check of spec 010 (check-c-*), the full run of spec 012 (full-c-*)
        # and the fine-tune of spec 032 (finetune-*) too, the team-play fine-tune of spec 038 (team-*) and the
        # check runs of spec 036 part 5 (toggles-*) and spec 037 part 4 (contracts-*), the runs of spec 039 (rare-*).
        later = ("aligned-", "check-c-", "full-c-", "finetune-", "team-", "toggles-", "contracts-", "rare-")
        wanted = "aligned" if path.name.startswith(later) else "rolling"
        assert cfg["ppo"]["collection"] == wanted, path.name


def test_c01_a_checkpoint_from_before_the_key_is_read_as_rolling():
    cfg = small()
    del cfg["ppo"]["collection"]
    assert train.with_later_keys(cfg)["ppo"]["collection"] == "rolling"


# --------------------------------------------------------------------------
# Criterion 2: rolling does what the code before this spec did
# --------------------------------------------------------------------------


@pytest.mark.machine
@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c02_rolling_gives_the_statistics_of_the_code_before_this_spec(kind):
    """Three updates on the mock (mode "tokens"), the CPU, seed 3; a past checkpoint plays from update 2.

    The numbers were made on this machine's CPU. Another CPU may round the last bits of a
    float differently, so the values are compared to a relative 1e-5; the tags are compared exactly.
    """
    cfg = small(**{"run.network": kind, "opponents.snapshot_every": 1, "env.mode": "tokens", "ppo.collection": "rolling"})
    trainer = train.Trainer(cfg, CPU)
    now = numbers(trainer.run(3))
    before = ROLLING_BEFORE[kind]
    assert len(now) == len(before) == 3
    for update, (new, old) in enumerate(zip(now, before), start=1):
        # Spec 034 added two tags; off, they read no rule seats and the fixed rate. Every other number stays.
        assert new.pop("opponents/rule_share") == 0.0
        assert new.pop("ppo/learning_rate") == pytest.approx(cfg["ppo"]["learning_rate"])
        # Spec 038 added five tags: the four shaping monitors, 0 while shaping is off, and the
        # critic's loss on the difference part alone, a monitor that enters no total.
        for tag in ("shaping/mean_abs", "shaping/sum_abs_max", "shaping/adv_mean_abs", "shaping/push_mean_abs"):
            assert new.pop(tag) == 0.0
        assert new.pop("loss/critic_difference") >= 0.0
        assert sorted(new) == sorted(old), f"update {update}: other tags"
        for key, value in old.items():
            assert new[key] == pytest.approx(value, rel=1e-5, abs=1e-7), f"update {update}, {key}"
    assert before[1]["opponents/frozen_share"] > 0  # the past checkpoint is in the reference too


def test_c02_rolling_never_holds_a_table():
    trainer = train.Trainer(small(**{"opponents.snapshot_every": 1, "ppo.collection": "rolling"}), CPU)
    holds = []
    step = trainer.env.step

    def spy(actions, *rest, **named):
        holds.append(rest or named)
        return step(actions, *rest, **named)

    trainer.env.step = spy
    trainer.run(2)
    assert holds and all(not hold for hold in holds)  # step(actions), as before


# --------------------------------------------------------------------------
# Criterion 3: every collection starts at a deal's first decision
# --------------------------------------------------------------------------


def test_c03_at_the_start_of_every_collection_each_table_stands_at_a_first_decision():
    trainer = train.Trainer(with_past_seats(), CPU)
    seen = []
    collect = trainer.collect

    def spy():
        seen.append((trainer.env.t.copy(), trainer.deal_started.copy()))
        collect()

    trainer.collect = spy
    trainer.run(5)
    assert len(seen) == 5
    for t, started in seen:
        assert (t == 0).all()  # the mock's own count of decisions in the deal
        assert started.all()


# --------------------------------------------------------------------------
# Criterion 4: one deal per playing table per round, then held
# --------------------------------------------------------------------------


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c04_a_playing_table_plays_one_deal_per_round_and_is_held_after_it(kind):
    _, spy, _ = recorded(with_past_seats(**{"run.network": kind}), 5)
    assert len(spy.rounds) > 5  # some updates need a second round
    for one in spy.rounds:
        steps = spy.steps[one["first"] : one["last"]]
        assert steps, "a round with no step"
        hold = np.array([step["hold"] for step in steps])  # (steps, tables)
        done = np.array([step["done"] for step in steps])
        assert all(step["same"] for step in steps), "a held table moved"
        for table in range(hold.shape[1]):
            if not one["playing"][table]:
                assert hold[:, table].all() and not done[:, table].any(), "a table that does not play moved"
                continue
            moves = np.flatnonzero(~hold[:, table])
            assert done[:, table].sum() == 1, f"table {table} finished {done[:, table].sum()} deals in a round"
            end = int(np.flatnonzero(done[:, table])[0])
            assert np.array_equal(moves, np.arange(end + 1)), f"table {table}: not moved from the round's start to its deal's end"
        assert done[-1].any()  # the round ends with the last deal that ends


def test_c04_a_round_that_cannot_end_stops_the_run_and_names_the_round():
    # Added after the GPU runs: the wrong change "the hold flag is inverted" made a round
    # run forever, so the tests hung instead of failing. A guard now stops such a round.
    assert train.ROUND_STEP_LIMIT > 4 * 15  # the mock's longest deal: 15 rounds of 4 decisions
    assert train.ROUND_STEP_LIMIT > 123  # the engine's longest deal measured in spec 009
    trainer = train.Trainer(aligned(), CPU)
    step = trainer.env.step

    def every_table_held(actions, hold=None):
        return step(actions, np.ones(trainer.n, dtype=bool))  # no table moves, no deal ends

    trainer.env.step = every_table_held
    with pytest.raises(RuntimeError, match=f"round 1 of update 1 did not end within {train.ROUND_STEP_LIMIT} steps"):
        trainer.run(1)
    assert trainer.env_steps == train.ROUND_STEP_LIMIT


def test_c04_an_environment_that_reports_a_held_table_as_done_stops_the_run():
    # Added after the review of the code: the aligned step does not trust the environment
    # to keep a held table out of `done`.
    trainer = train.Trainer(aligned(), CPU)
    step = trainer.env.step
    reported = []

    def held_table_done(actions, hold=None):
        done, reward, parts = step(actions, hold)
        if hold is not None and hold.any():
            table = int(np.flatnonzero(hold)[0])
            done = done.copy()
            done[table] = True
            reported.append(table)
        return done, reward, parts

    trainer.env.step = held_table_done
    with pytest.raises(RuntimeError, match=r"update 1, round 1: the environment reported held tables as done: \[\d+\]"):
        trainer.run(1)
    assert len(reported) == 1


def test_c04_a_held_table_keeps_its_deal_counter_and_its_observation():
    trainer = train.Trainer(with_past_seats(), CPU)
    env = trainer.env
    step = env.step
    checked = []

    def spy(actions, hold=None):
        before = {name: value.copy() for name, value in env.observe().items()}
        out = step(actions, hold)
        if hold is not None and np.any(hold):
            after = env.observe()
            for name, value in before.items():
                assert np.array_equal(after[name][hold], value[hold]), name
            checked.append(int(np.sum(hold)))
        return out

    env.step = spy
    trainer.run(3)
    assert sum(checked) > 50


# --------------------------------------------------------------------------
# Criterion 5: a held table has no row in the actor's batch
# --------------------------------------------------------------------------


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c05_the_rows_through_the_network_equal_the_decisions_played(kind):
    _, spy, history = recorded(with_past_seats(**{"run.network": kind}), 4)
    assert len(spy.rows) == len(spy.steps)  # one batch of the actor per environment step
    for (_, tables), step in zip(spy.rows, spy.steps):
        assert np.array_equal(np.sort(tables), np.flatnonzero(~step["hold"]))
    for index, stats in enumerate(history):
        rows = sum(len(tables) for update, tables in spy.rows if update == index)
        assert rows == stats["rollout/played"], f"update {index + 1}"
    assert any(step["hold"].any() for step in spy.steps)


# --------------------------------------------------------------------------
# Criterion 6: the lowest-numbered tables that reach what is missing
# --------------------------------------------------------------------------


def test_c06_a_round_plays_the_lowest_numbered_tables_whose_trained_seats_reach_what_is_missing():
    cfg = with_past_seats()
    target = cfg["ppo"]["seat_deals_per_update"]
    _, spy, history = recorded(cfg, 6)
    n = cfg["env"]["tables"]
    second = 0
    for one in spy.rounds:
        missing = target - one["collected"]
        assert missing > 0
        trained = 4 - one["frozen"].sum(axis=1)
        reach = np.flatnonzero(np.cumsum(trained) >= missing)
        k = int(reach[0]) + 1 if len(reach) else n
        assert np.array_equal(one["playing"], np.arange(n) < k), (missing, trained, one["playing"])
        second += one["collected"] > 0
    assert second > 0, "no second round was needed: the test does not cover it"
    for stats in history:
        assert target <= stats["rollout/seat_deals"] <= target + 3


def test_c06_without_past_seats_one_round_of_all_tables_is_the_whole_collection():
    cfg = aligned(**{"ppo.seat_deals_per_update": 32, "opponents.snapshot_every": 1000})  # 8 tables x 4 seats
    _, spy, history = recorded(cfg, 3)
    assert len(spy.rounds) == 3
    for one in spy.rounds:
        assert one["playing"].all() and one["collected"] == 0
    for stats in history:
        assert stats["rollout/seat_deals"] == 32


def test_c06_without_past_seats_a_smaller_target_plays_the_first_tables_only():
    _, spy, history = recorded(aligned(**{"opponents.snapshot_every": 1000}), 2)  # 24 seat-deals: 6 of 8 tables
    assert [one["playing"].tolist() for one in spy.rounds] == [[True] * 6 + [False] * 2] * 2
    assert all(stats["rollout/seat_deals"] == 24 for stats in history)


# --------------------------------------------------------------------------
# Criteria 7 and 8: every decision of a trained seat is trained on, under the current weights
# --------------------------------------------------------------------------


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c07_c08_every_decision_of_a_trained_seat_is_trained_on_at_age_zero(kind):
    _, spy, history = recorded(with_past_seats(**{"run.network": kind}), 5)
    assert spy.dropped == [0] * 5  # the storage drops no row at an update
    for stats in history:
        assert stats["rollout/trained_share_own_seats"] == 1.0
        assert stats["rollout/decision_age_max"] == 0.0
    assert any(stats["opponents/frozen_share"] > 0 for stats in history)


def test_c07_c08_rolling_drops_rows_and_aligned_does_not():
    """The contrast the spec is about, on the same small config."""
    for mode in ("rolling", "aligned"):
        trainer = train.Trainer(small(**{"opponents.snapshot_every": 1, "ppo.collection": mode}), CPU)
        shares = [stats["rollout/trained_share_own_seats"] for stats in trainer.run(3)]
        if mode == "rolling":
            assert min(shares) < 1.0
        else:
            assert shares == [1.0] * 3


# --------------------------------------------------------------------------
# Criterion 9: seats of a past checkpoint, drawn at the start of each deal
# --------------------------------------------------------------------------


def test_c09_over_200_updates_the_share_of_deals_with_a_past_seat_is_within_two_points_of_past_share():
    cfg = aligned(
        **{
            "run.network": "mlp",
            "model.mlp_hidden": [32],
            "model.critic_hidden": [32],
            "env.tables": 64,
            "ppo.seat_deals_per_update": 256,
            "ppo.update_batch": 64,
            "opponents.snapshot_every": 1,
            "opponents.past_share": 0.2,
        }
    )
    trainer = train.Trainer(cfg, CPU)
    counted = []
    finish = trainer.rollout.finish

    def spy(tables, *args, **kwargs):
        if trainer.frozen_active:  # a past checkpoint is in the pool: its seats are drawn
            counted.append(trainer.frozen[np.asarray(tables)].any(axis=1))
        return finish(tables, *args, **kwargs)

    trainer.rollout.finish = spy
    trainer.run(200)
    with_past = np.concatenate(counted)
    assert len(with_past) > 10_000
    share = with_past.mean()
    assert abs(share - cfg["opponents"]["past_share"]) <= 0.02, share


def test_c09_the_past_seats_of_a_deal_are_drawn_when_it_starts():
    """The share alone could stay in its band if one kind of start missed its draw (found by the review).

    Each deal starts in one of two places: right after the table's last deal ended in a step, or at
    the update (every table then stands at a first decision). Both must draw. A deal that starts in
    a step is drawn right after that step, for exactly the tables whose deal ended.
    """
    trainer = train.Trainer(with_past_seats(), CPU)
    events = []
    step = trainer.env.step

    def spy_step(actions, hold=None):
        out = step(actions, hold)
        events.append(("ended", np.flatnonzero(out[0])))
        return out

    draw = trainer._assign_frozen

    def spy_draw(tables):
        events.append(("drawn", np.asarray(tables).copy(), trainer.frozen_active))
        return draw(tables)

    trainer.env.step = spy_step
    trainer._assign_frozen = spy_draw
    trainer.run(5)
    checked = 0
    for index, event in enumerate(events):
        if event[0] == "ended" and len(event[1]):
            after = events[index + 1]
            assert after[0] == "drawn" and np.array_equal(after[1], event[1]), "a deal that started in a step got no draw"
            checked += after[2]
    at_updates = [event for event in events if event[0] == "drawn" and len(event[1]) == trainer.n and event[2]]
    assert checked >= 10 and len(at_updates) >= 4  # the updates 1 to 4 each drew for every table


# --------------------------------------------------------------------------
# Criteria 10 and 11: the same numbers twice, and after a resume
# --------------------------------------------------------------------------


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c10_the_same_config_and_seed_give_the_same_statistics_twice(kind):
    cfg = with_past_seats(**{"run.network": kind})
    first = numbers(train.Trainer(cfg, CPU).run(3))
    second = numbers(train.Trainer(cfg, CPU).run(3))
    assert first == second
    assert len({stats["loss/total"] for stats in first}) == 3


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c11_a_run_stopped_and_resumed_gives_the_statistics_of_the_run_that_was_not_stopped(kind, tmp_path):
    cfg = with_past_seats(**{"run.network": kind})
    whole = numbers(train.Trainer(cfg, CPU).run(4))
    first = train.Trainer(cfg, CPU)
    part = numbers(first.run(2))
    first.save(tmp_path / "half.pt")
    resumed = train.Trainer.load(tmp_path / "half.pt", CPU)
    assert resumed.cfg["ppo"]["collection"] == "aligned"
    part += numbers(resumed.run(2))
    assert part == whole


@pytest.mark.parametrize("mode", ["rolling", "aligned"])
def test_c11_a_checkpoint_resumes_in_the_mode_of_its_own_config(mode, tmp_path):
    trainer = train.Trainer(small(**{"ppo.collection": mode}), CPU)
    trainer.run(1)
    trainer.save(tmp_path / "one.pt")
    assert train.Trainer.load(tmp_path / "one.pt", CPU).cfg["ppo"]["collection"] == mode


def test_c11_a_checkpoint_without_the_key_resumes_as_rolling(tmp_path):
    trainer = train.Trainer(small(**{"ppo.collection": "rolling"}), CPU)
    trainer.run(1)
    trainer.save(tmp_path / "old.pt")
    data = torch.load(tmp_path / "old.pt", map_location="cpu", weights_only=True)
    del data["config"]["ppo"]["collection"]
    torch.save(data, tmp_path / "old.pt")
    resumed = train.Trainer.load(tmp_path / "old.pt", CPU)
    assert resumed.cfg["ppo"]["collection"] == "rolling"
    resumed.run(1)


# --------------------------------------------------------------------------
# D155 in both modes: the acting cache is freed before the update step
# --------------------------------------------------------------------------


@pytest.mark.parametrize("mode", ["rolling", "aligned"])
def test_d155_the_update_step_runs_with_the_acting_cache_freed_in_both_modes(mode):
    trainer = train.Trainer(small(**{"run.network": "transformer", "ppo.collection": mode}), CPU)
    cache = trainer.actor.cache
    during = []
    update = ppo.update

    def spy(*args, **kwargs):
        during.append((cache.capacity, all(k is None for k in cache.k + cache.v)))
        return update(*args, **kwargs)

    train.ppo.update = spy
    try:
        trainer.run(2)
    finally:
        train.ppo.update = update
    assert during == [(0, True)] * 2


# --------------------------------------------------------------------------
# Criterion 12: the hold flag in the mock environment
# --------------------------------------------------------------------------


def mock(n=8, mode="learnable", seed=12, table_streams=True):
    return mock_env.MockEnv(n, mode, seed, 3, 6, 4, 0.5, 0.1, table_streams=table_streams)


def copies(obs):
    return {name: value.copy() for name, value in obs.items()}


@pytest.mark.parametrize("mode", ["learnable", "tokens", "random"])
def test_c12_a_held_mock_table_does_not_move_gives_no_reward_is_not_done_and_its_action_is_ignored(mode):
    env = mock(mode=mode)
    for _ in range(5):
        env.step(by_observation(env.observe()))
    hold = np.array([True, False, True, False, False, True, False, False])
    for _ in range(40):  # past the end of some deals: a held table must not finish one
        before = copies(env.observe())
        actions = by_observation(before)
        actions[0], actions[2], actions[5] = -1, 10_000, int(np.flatnonzero(~before["mask"][5])[0])
        done, reward, parts = env.step(actions, hold)
        after = env.observe()
        for name, value in before.items():
            assert np.array_equal(after[name][hold], value[hold]), name
        assert not done[hold].any() and not reward[hold].any() and not parts[hold].any()
        assert (after["n_tokens"][~hold] != before["n_tokens"][~hold]).all() or done[~hold].any()
    assert env.illegal_actions == 0


def test_c12_an_illegal_action_of_a_table_that_is_not_held_is_still_an_error():
    env = mock()
    hold = np.zeros(8, dtype=bool)
    hold[0] = True
    actions = by_observation(env.observe())
    actions[1] = int(np.flatnonzero(~env.observe()["mask"][1])[0])
    with pytest.raises(ValueError, match="illegal"):
        env.step(actions, hold)


@pytest.mark.parametrize("table_streams", [False, True])
def test_c12_step_without_hold_works_as_before_and_no_table_held_is_the_same(table_streams):
    envs = [mock(table_streams=table_streams) for _ in range(3)]
    nobody = np.zeros(8, dtype=bool)
    finished = 0
    for _ in range(60):
        actions = by_observation(envs[0].observe())
        results = [envs[0].step(actions), envs[1].step(actions, None), envs[2].step(actions, hold=nobody)]
        for other in results[1:]:
            for one, two in zip(results[0], other):
                assert np.array_equal(one, two)
        for env in envs[1:]:
            for name, value in envs[0].observe().items():
                assert np.array_equal(value, env.observe()[name]), name
        finished += int(results[0][0].sum())
    assert finished >= 8


def test_c12_the_mock_of_one_stream_refuses_to_hold_a_table():
    env = mock(table_streams=False)
    hold = np.zeros(8, dtype=bool)
    hold[3] = True
    with pytest.raises(ValueError, match="table_streams"):
        env.step(by_observation(env.observe()), hold)


def test_c12_a_hold_of_another_type_or_shape_is_refused():
    env = mock()
    actions = by_observation(env.observe())
    with pytest.raises(TypeError):
        env.step(actions, np.zeros(8, dtype=np.int64))
    with pytest.raises(ValueError):
        env.step(actions, np.zeros(7, dtype=bool))


def test_c12_the_state_of_a_held_mock_resumes_the_same_deals(tmp_path):
    env = mock()
    rng = np.random.default_rng(4)
    for _ in range(30):
        env.step(by_observation(env.observe()), rng.random(8) < 0.5)
    other = mock(seed=99)
    other.set_state(env.get_state())
    for _ in range(60):
        hold = rng.random(8) < 0.5
        actions = by_observation(env.observe())
        for one, two in zip(env.step(actions, hold), other.step(actions, hold)):
            assert np.array_equal(one, two)
        for name, value in env.observe().items():
            assert np.array_equal(value, other.observe()[name]), name


def test_c12_the_trainer_builds_the_mock_of_table_streams_for_the_aligned_collection():
    assert train.Trainer(aligned(), CPU).env.table_streams
    assert not train.Trainer(small(**{"ppo.collection": "rolling"}), CPU).env.table_streams


# --------------------------------------------------------------------------
# Criterion 13: the wrapper passes the flag to the binding
# --------------------------------------------------------------------------


def test_c13_the_wrapper_passes_the_hold_flag_and_step_without_it_works_as_before():
    engine_env = engine()
    n = 8
    plain, held = engine_env.EngineEnv(n, 13, 2), engine_env.EngineEnv(n, 13, 2)
    for _ in range(9):
        actions = by_observation(plain.observe())
        plain.step(actions)
        held.step(actions, np.zeros(n, dtype=bool))
    before = copies(held.observe())
    hold = np.arange(n) % 2 == 0
    actions = by_observation(before)
    actions[hold] = -1
    done, reward, _ = held.step(actions, hold)
    for name, value in before.items():
        assert np.array_equal(held.observe()[name][hold], value[hold]), name
    assert not done[hold].any() and not reward[hold].any()
    assert held.illegal_actions == 0


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c13_the_aligned_collection_runs_on_the_engine(kind):
    engine()
    cfg = ci_cfg(**{"run.network": kind, "ppo.collection": "aligned", "opponents.snapshot_every": 1})
    trainer = train.Trainer(cfg, CPU)
    spy = Recorder(trainer)
    history = trainer.run(3)
    target = cfg["ppo"]["seat_deals_per_update"]
    assert all(step["same"] for step in spy.steps)
    assert any(step["hold"].any() for step in spy.steps)
    assert spy.dropped == [0] * 3
    for stats in history:
        assert target <= stats["rollout/seat_deals"] <= target + 3
        assert stats["rollout/trained_share_own_seats"] == 1.0
        assert stats["rollout/decision_age_max"] == 0.0
        assert stats["env/illegal_actions"] == 0.0
        assert stats["reward/deal_sum_abs_max"] < 1e-4


# --------------------------------------------------------------------------
# Criterion 14: holding does not change what a table plays
# --------------------------------------------------------------------------


def deals_of(env, n, steps, rng=None):
    """Per table: its finished deals, in order, as (deal counter, the four rewards). rng: random holds."""
    played = [[] for _ in range(n)]
    for _ in range(steps):
        obs = env.observe()
        deal = obs["deal"].copy()
        actions = by_observation(obs)
        if rng is None:
            done, reward, _ = env.step(actions)
        else:
            hold = rng.random(n) < 0.5
            actions[hold] = -1  # ignored
            done, reward, _ = env.step(actions, hold)
            assert not done[hold].any()
        for table in np.flatnonzero(done):
            played[table].append((int(deal[table]), reward[table].tolist()))
    return played


def same_deals(plain, with_holds, least):
    compared = 0
    for table, (one, two) in enumerate(zip(plain, with_holds)):
        shared = min(len(one), len(two))
        assert shared >= least, f"table {table}: {shared} deals"
        assert one[:shared] == two[:shared], f"table {table}"
        compared += shared
    return compared


@pytest.mark.parametrize("mode", ["learnable", "tokens", "random"])
def test_c14_holding_does_not_change_what_a_mock_table_plays(mode):
    n = 64
    plain = deals_of(mock(n, mode, seed=14), n, 200)
    with_holds = deals_of(mock(n, mode, seed=14), n, 450, np.random.default_rng(14))
    assert same_deals(plain, with_holds, least=5) >= 64 * 5


def test_c14_holding_does_not_change_what_an_engine_table_plays():
    engine_env = engine()
    n = 64
    plain = deals_of(engine_env.EngineEnv(n, 14, 2), n, 500)
    with_holds = deals_of(engine_env.EngineEnv(n, 14, 2), n, 1100, np.random.default_rng(14))
    assert same_deals(plain, with_holds, least=3) >= 64 * 3


# --------------------------------------------------------------------------
# Criterion 15: the two run configs
# --------------------------------------------------------------------------


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c15_the_aligned_config_differs_from_the_smoke_b_config_in_the_name_and_the_collection_only(kind):
    with open(CONFIGS / f"smoke-b-{kind}.toml", "rb") as handle:
        rolling = tomllib.load(handle)
    with open(CONFIGS / f"aligned-{kind}.toml", "rb") as handle:
        new = tomllib.load(handle)
    train.validate_config(new)
    assert rolling["ppo"]["collection"] == "rolling" and new["ppo"]["collection"] == "aligned"
    assert rolling["run"]["name"] != new["run"]["name"]
    for cfg in (rolling, new):
        del cfg["ppo"]["collection"]
        del cfg["run"]["name"]
    assert new == rolling


# --------------------------------------------------------------------------
# Criteria 15 to 19: the committed script that reads the run folders (written after the code)
# --------------------------------------------------------------------------


def test_c17_the_report_reads_both_collections_from_their_run_folders(tmp_path):
    from tarok_train import aligned_report

    engine()
    assert train.main(["--config", str(CONFIGS / "smoke-a-ci.toml"), "--out-dir", str(tmp_path), "--updates", "3"]) == 0
    data = aligned_report.numbers([tmp_path / "smoke-a-ci-mlp"])  # the CI config collects "rolling"
    run = data["runs"][0]
    assert run["collection"] == "rolling" and run["updates"] == 3 and run["finished"] is True
    assert run["env_steps_how"] == "decisions played / tables"
    assert run["env_steps_mean"] == pytest.approx(run["played_mean"] / run["tables"])
    assert run["rounds_mean"] is None and run["deal_sum_within_tolerance"] and run["not_finite"] == []
    assert set(run["time_shares_mean"]) == set(train.CLOCKS) and run["contracts_update_1"]
    assert data["networks"] == []  # one mode only: nothing to compare


def test_c17_the_report_takes_the_logged_steps_and_rounds_of_the_aligned_collection(tmp_path):
    from tarok_train import aligned_report

    engine()
    cfg = ci_cfg(**{"ppo.collection": "aligned", "opponents.snapshot_every": 1})
    trainer = train.Trainer(cfg, CPU, log_dir=tmp_path / "aligned-ci-mlp")
    trainer.run(3)
    trainer.close()
    (tmp_path / "aligned-ci-mlp" / "run-info.json").write_text(json.dumps({"config": trainer.cfg, "commit": "x"}), encoding="utf-8")
    run = aligned_report.read(tmp_path / "aligned-ci-mlp")
    assert run["collection"] == "aligned" and run["env_steps_how"] == "logged"
    assert run["rounds_mean"] >= 1 and run["dropped_rows_max"] == 0
    assert run["trained_share_own_seats_min"] == 1.0
    target = cfg["ppo"]["seat_deals_per_update"]
    assert target <= run["seat_deals_min"] <= run["seat_deals_max"] <= target + 3


# Spec 010 changed one monitor here: `aux/card_guess` (the uniform guess of `possible_places`,
# which now reads the contract block; on the mock that block is noise). Its six values were made
# again on 2026-11-30 with the code of spec 010, and once more the same day when a raised barvni
# valat (criterion 51) stopped counting as a contract without an exchange; every other value is as it was.
# Criterion 2: the statistics of updates 1 to 3 made by the code before this spec (commit 321838a,
# a clean tree), without the time tags. Config: test_spec007.small() with network <key>,
# snapshot_every 1 and mode "tokens"; the CPU.
ROLLING_BEFORE = {'mlp': [{'actions/BID': 0.24390243902439024,
          'actions/KING': 0.1951219512195122,
          'actions/PLAY': 0.5121951219512195,
          'actions/TALON': 0.04878048780487805,
          'aux/card_accuracy': 0.26150474799123447,
          'aux/card_guess': 0.3043888334465166,
          'aux/partner_accuracy': 0.15517241379310345,
          'aux/partner_accuracy_hidden': 0.12962962962962962,
          'aux/partner_guess': 0.4712643787778657,
          'critic/explained_variance': 0.02015376091003418,
          'entropy/bidding': 1.3862147331237793,
          'entropy/king call': 1.3861676454544067,
          'entropy/mean': 1.3860055208206177,
          'entropy/play': 1.3862008594331288,
          'entropy/talon pick': 1.386139154434204,
          'entropy_choice/bidding': 1.3862147331237793,
          'entropy_choice/king call': 1.3861676454544067,
          'entropy_choice/play': 1.3862008594331288,
          'entropy_choice/talon pick': 1.386139154434204,
          'entropy_weight/announcements': 0.01,
          'entropy_weight/bidding': 0.01,
          'entropy_weight/contract choice': 0.01,
          'entropy_weight/discard': 0.01,
          'entropy_weight/king call': 0.01,
          'entropy_weight/play': 0.01,
          'entropy_weight/talon pick': 0.01,
          'env/illegal_actions': 0.0,
          'forced_share/bidding': 0.0,
          'forced_share/king call': 0.0,
          'forced_share/play': 0.0,
          'forced_share/talon pick': 0.0,
          'grad/actor': 0.23107470571994781,
          'grad/critic': 0.05683312937617302,
          'grad/trunk_cards': 0.004586012102663517,
          'grad/trunk_entropy': 2.9037597414571792e-05,
          'grad/trunk_partner': 0.03509737551212311,
          'grad/trunk_policy': 0.13543272018432617,
          'grad/trunk_q': 0.02471907064318657,
          'grad/trunk_value_head': 0.04564160481095314,
          'loss/cards': 1.3841588497161865,
          'loss/critic': 0.005453638732433319,
          'loss/entropy': -0.013860055208206178,
          'loss/partner': 1.3758946657180786,
          'loss/policy': -0.013689517974853516,
          'loss/q': 0.04154472425580025,
          'loss/total': 0.27769649028778076,
          'loss/value_head': 0.011483101174235344,
          'opponents/frozen_share': 0.0,
          'ppo/approx_kl': -0.00015598208119627088,
          'ppo/behaviour_mismatch': 1.1920928955078125e-07,
          'ppo/clip_fraction': 0.0,
          'reward/mean_abs': 0.23666667938232422,
          'reward/std': 0.20599353313446045,
          'rollout/decision_age_max': 0.0,
          'rollout/decision_age_mean': 0.0,
          'rollout/decisions': 164.0,
          'rollout/decisions_per_seat_deal_max': 6.0,
          'rollout/decisions_per_seat_deal_mean': 4.1,
          'rollout/played': 192.0,
          'rollout/played_own_seats': 192.0,
          'rollout/seat_deals': 40.0,
          'rollout/tokens_per_seat_deal_max': 36.0,
          'rollout/tokens_per_seat_deal_mean': 21.525,
          'rollout/trained_share': 0.8541666666666666,
          'rollout/trained_share_own_seats': 0.8541666666666666,
          'task/score': 0.23666667938232422},
         {'actions/ANNOUNCE': 0.030534351145038167,
          'actions/BID': 0.22900763358778625,
          'actions/DISCARD': 0.1297709923664122,
          'actions/PLAY': 0.5419847328244275,
          'actions/TALON': 0.06870229007633588,
          'aux/card_accuracy': 0.28770532603285215,
          'aux/card_guess': 0.3140036704944935,
          'aux/partner_accuracy': 0.39603960396039606,
          'aux/partner_accuracy_hidden': 0.4098360655737705,
          'aux/partner_guess': 0.44554455445544555,
          'critic/explained_variance': 0.023124396800994873,
          'entropy/announcements': 1.3861416578292847,
          'entropy/bidding': 1.3862220764160156,
          'entropy/discard': 1.3857281628776998,
          'entropy/mean': 1.3846379518508911,
          'entropy/play': 1.3839986022089568,
          'entropy/talon pick': 1.3860638936360676,
          'entropy_choice/announcements': 1.3861416578292847,
          'entropy_choice/bidding': 1.3862220764160156,
          'entropy_choice/discard': 1.3857281628776998,
          'entropy_choice/play': 1.3839986022089568,
          'entropy_choice/talon pick': 1.3860638936360676,
          'entropy_weight/announcements': 0.01,
          'entropy_weight/bidding': 0.01,
          'entropy_weight/contract choice': 0.01,
          'entropy_weight/discard': 0.01,
          'entropy_weight/king call': 0.01,
          'entropy_weight/play': 0.01,
          'entropy_weight/talon pick': 0.01,
          'env/illegal_actions': 0.0,
          'forced_share/announcements': 0.0,
          'forced_share/bidding': 0.0,
          'forced_share/discard': 0.0,
          'forced_share/play': 0.0,
          'forced_share/talon pick': 0.0,
          'grad/actor': 0.21864311397075653,
          'grad/critic': 0.03202375769615173,
          'grad/trunk_cards': 0.004953072406351566,
          'grad/trunk_entropy': 0.00014325432130135596,
          'grad/trunk_partner': 0.026673614978790283,
          'grad/trunk_policy': 0.13421857357025146,
          'grad/trunk_q': 0.03970969840884209,
          'grad/trunk_value_head': 0.030932005494832993,
          'loss/cards': 1.3855310678482056,
          'loss/critic': 0.005000161472707987,
          'loss/entropy': -0.013846379518508912,
          'loss/partner': 1.3647817373275757,
          'loss/policy': -0.004720340482890606,
          'loss/q': 0.05932927504181862,
          'loss/total': 0.29248902201652527,
          'loss/value_head': 0.007719411049038172,
          'opponents/frozen_share': 0.13221153846153846,
          'ppo/approx_kl': 0.00025665576686151326,
          'ppo/behaviour_mismatch': 1.1920928955078125e-07,
          'ppo/clip_fraction': 0.0,
          'reward/mean_abs': 0.32333335280418396,
          'reward/std': 0.20532719790935516,
          'rollout/decision_age_max': 0.0,
          'rollout/decision_age_mean': 0.0,
          'rollout/decisions': 131.0,
          'rollout/decisions_per_seat_deal_max': 6.0,
          'rollout/decisions_per_seat_deal_mean': 4.366666666666666,
          'rollout/played': 224.0,
          'rollout/played_own_seats': 169.0,
          'rollout/seat_deals': 30.0,
          'rollout/tokens_per_seat_deal_max': 41.0,
          'rollout/tokens_per_seat_deal_mean': 26.8,
          'rollout/trained_share': 0.5848214285714286,
          'rollout/trained_share_own_seats': 0.7751479289940828,
          'task/score': 0.32333335280418396},
         {'actions/ANNOUNCE': 0.1357142857142857,
          'actions/BID': 0.22142857142857142,
          'actions/KING': 0.08571428571428572,
          'actions/PLAY': 0.5571428571428572,
          'aux/card_accuracy': 0.24164948453608248,
          'aux/card_guess': 0.3028865979381443,
          'aux/partner_accuracy': 0.0,
          'aux/partner_accuracy_hidden': 0.0,
          'aux/partner_guess': 0.4618055423100789,
          'critic/explained_variance': -0.0403209924697876,
          'entropy/announcements': 1.386071054559005,
          'entropy/bidding': 1.3860525315807712,
          'entropy/king call': 1.3851369222005208,
          'entropy/mean': 1.383520483970642,
          'entropy/play': 1.382468003493089,
          'entropy_choice/announcements': 1.386071054559005,
          'entropy_choice/bidding': 1.3860525315807712,
          'entropy_choice/king call': 1.3851369222005208,
          'entropy_choice/play': 1.382468003493089,
          'entropy_weight/announcements': 0.01,
          'entropy_weight/bidding': 0.01,
          'entropy_weight/contract choice': 0.01,
          'entropy_weight/discard': 0.01,
          'entropy_weight/king call': 0.01,
          'entropy_weight/play': 0.01,
          'entropy_weight/talon pick': 0.01,
          'env/illegal_actions': 0.0,
          'forced_share/announcements': 0.0,
          'forced_share/bidding': 0.0,
          'forced_share/king call': 0.0,
          'forced_share/play': 0.0,
          'grad/actor': 0.27367883920669556,
          'grad/critic': 0.020420383661985397,
          'grad/trunk_cards': 0.005439069587737322,
          'grad/trunk_entropy': 0.000234995546634309,
          'grad/trunk_partner': 0.04831007495522499,
          'grad/trunk_policy': 0.1649012267589569,
          'grad/trunk_q': 0.053810372948646545,
          'grad/trunk_value_head': 0.025634000077843666,
          'loss/cards': 1.3893868923187256,
          'loss/critic': 0.005837780889123678,
          'loss/entropy': -0.013835204839706421,
          'loss/partner': 1.4068406820297241,
          'loss/policy': -0.006107779685407877,
          'loss/q': 0.03692958876490593,
          'loss/total': 0.28582558035850525,
          'loss/value_head': 0.009524303488433361,
          'opponents/frozen_share': 0.10863095238095238,
          'ppo/approx_kl': 0.00013574064360000193,
          'ppo/behaviour_mismatch': 1.1920928955078125e-07,
          'ppo/clip_fraction': 0.0,
          'reward/mean_abs': 0.2521505355834961,
          'reward/std': 0.21397173404693604,
          'rollout/decision_age_max': 0.0,
          'rollout/decision_age_mean': 0.0,
          'rollout/decisions': 140.0,
          'rollout/decisions_per_seat_deal_max': 6.0,
          'rollout/decisions_per_seat_deal_mean': 4.516129032258065,
          'rollout/played': 256.0,
          'rollout/played_own_seats': 238.0,
          'rollout/seat_deals': 31.0,
          'rollout/tokens_per_seat_deal_max': 38.0,
          'rollout/tokens_per_seat_deal_mean': 24.677419354838708,
          'rollout/trained_share': 0.546875,
          'rollout/trained_share_own_seats': 0.5882352941176471,
          'task/score': 0.2521505355834961}],
 'transformer': [{'actions/BID': 0.24390243902439024,
                  'actions/KING': 0.1951219512195122,
                  'actions/PLAY': 0.5121951219512195,
                  'actions/TALON': 0.04878048780487805,
                  'aux/card_accuracy': 0.2691745799853908,
                  'aux/card_guess': 0.3043888334465166,
                  'aux/partner_accuracy': 0.5948275862068966,
                  'aux/partner_accuracy_hidden': 0.6111111111111112,
                  'aux/partner_guess': 0.4712643787778657,
                  'critic/explained_variance': -0.002628326416015625,
                  'entropy/bidding': 1.330615234375,
                  'entropy/king call': 1.2776429653167725,
                  'entropy/mean': 1.1855257749557495,
                  'entropy/play': 1.1987472715831937,
                  'entropy/talon pick': 1.1964586973190308,
                  'entropy_choice/bidding': 1.330615234375,
                  'entropy_choice/king call': 1.2776429653167725,
                  'entropy_choice/play': 1.1987472715831937,
                  'entropy_choice/talon pick': 1.1964586973190308,
                  'entropy_weight/announcements': 0.01,
                  'entropy_weight/bidding': 0.01,
                  'entropy_weight/contract choice': 0.01,
                  'entropy_weight/discard': 0.01,
                  'entropy_weight/king call': 0.01,
                  'entropy_weight/play': 0.01,
                  'entropy_weight/talon pick': 0.01,
                  'env/illegal_actions': 0.0,
                  'forced_share/bidding': 0.0,
                  'forced_share/king call': 0.0,
                  'forced_share/play': 0.0,
                  'forced_share/talon pick': 0.0,
                  'grad/actor': 23.98700523376465,
                  'grad/critic': 0.07554653286933899,
                  'grad/trunk_cards': 0.20729616284370422,
                  'grad/trunk_entropy': 0.035727158188819885,
                  'grad/trunk_partner': 1.94729483127594,
                  'grad/trunk_policy': 4.068779945373535,
                  'grad/trunk_q': 1.380631446838379,
                  'grad/trunk_value_head': 20.946880340576172,
                  'loss/cards': 1.4867658615112305,
                  'loss/critic': 0.008133649826049805,
                  'loss/entropy': -0.011855257749557495,
                  'loss/partner': 0.9713535904884338,
                  'loss/policy': -0.0077832648530602455,
                  'loss/q': 0.10990041494369507,
                  'loss/total': 1.8240379095077515,
                  'loss/value_head': 3.0776944160461426,
                  'opponents/frozen_share': 0.0,
                  'ppo/approx_kl': 0.09378090500831604,
                  'ppo/behaviour_mismatch': 5.960464477539062e-07,
                  'ppo/clip_fraction': 0.49695122241973877,
                  'reward/mean_abs': 0.2316666543483734,
                  'reward/std': 0.2312946766614914,
                  'rollout/decision_age_max': 0.0,
                  'rollout/decision_age_mean': 0.0,
                  'rollout/decisions': 164.0,
                  'rollout/decisions_per_seat_deal_max': 6.0,
                  'rollout/decisions_per_seat_deal_mean': 4.1,
                  'rollout/played': 192.0,
                  'rollout/played_own_seats': 192.0,
                  'rollout/seat_deals': 40.0,
                  'rollout/tokens_per_seat_deal_max': 36.0,
                  'rollout/tokens_per_seat_deal_mean': 21.525,
                  'rollout/trained_share': 0.8541666666666666,
                  'rollout/trained_share_own_seats': 0.8541666666666666,
                  'task/score': 0.2316666543483734},
                 {'actions/ANNOUNCE': 0.030534351145038167,
                  'actions/BID': 0.22900763358778625,
                  'actions/DISCARD': 0.1297709923664122,
                  'actions/PLAY': 0.5419847328244275,
                  'actions/TALON': 0.06870229007633588,
                  'aux/card_accuracy': 0.22498755599800896,
                  'aux/card_guess': 0.3140036704944935,
                  'aux/partner_accuracy': 0.39603960396039606,
                  'aux/partner_accuracy_hidden': 0.4098360655737705,
                  'aux/partner_guess': 0.44554455445544555,
                  'critic/explained_variance': 0.030749797821044922,
                  'entropy/announcements': 1.2325243949890137,
                  'entropy/bidding': 1.2697713216145834,
                  'entropy/discard': 1.3082673689898323,
                  'entropy/mean': 1.164931297302246,
                  'entropy/play': 1.074246473715339,
                  'entropy/talon pick': 1.274809307522244,
                  'entropy_choice/announcements': 1.2325243949890137,
                  'entropy_choice/bidding': 1.2697713216145834,
                  'entropy_choice/discard': 1.3082673689898323,
                  'entropy_choice/play': 1.074246473715339,
                  'entropy_choice/talon pick': 1.274809307522244,
                  'entropy_weight/announcements': 0.01,
                  'entropy_weight/bidding': 0.01,
                  'entropy_weight/contract choice': 0.01,
                  'entropy_weight/discard': 0.01,
                  'entropy_weight/king call': 0.01,
                  'entropy_weight/play': 0.01,
                  'entropy_weight/talon pick': 0.01,
                  'env/illegal_actions': 0.0,
                  'forced_share/announcements': 0.0,
                  'forced_share/bidding': 0.0,
                  'forced_share/discard': 0.0,
                  'forced_share/play': 0.0,
                  'forced_share/talon pick': 0.0,
                  'grad/actor': 10.050457954406738,
                  'grad/critic': 0.03557794541120529,
                  'grad/trunk_cards': 0.08087271451950073,
                  'grad/trunk_entropy': 0.013084480538964272,
                  'grad/trunk_partner': 0.48871365189552307,
                  'grad/trunk_policy': 1.0336841344833374,
                  'grad/trunk_q': 0.46961697936058044,
                  'grad/trunk_value_head': 5.155843734741211,
                  'loss/cards': 1.496636986732483,
                  'loss/critic': 0.009135548956692219,
                  'loss/entropy': -0.011649312973022461,
                  'loss/partner': 1.6046643257141113,
                  'loss/policy': -0.01072367187589407,
                  'loss/q': 0.08274691551923752,
                  'loss/total': 0.5958950519561768,
                  'loss/value_head': 0.5243932604789734,
                  'opponents/frozen_share': 0.13221153846153846,
                  'ppo/approx_kl': -0.008245007134974003,
                  'ppo/behaviour_mismatch': 4.76837158203125e-07,
                  'ppo/clip_fraction': 0.24045801162719727,
                  'reward/mean_abs': 0.3383333384990692,
                  'reward/std': 0.28117313981056213,
                  'rollout/decision_age_max': 0.0,
                  'rollout/decision_age_mean': 0.0,
                  'rollout/decisions': 131.0,
                  'rollout/decisions_per_seat_deal_max': 6.0,
                  'rollout/decisions_per_seat_deal_mean': 4.366666666666666,
                  'rollout/played': 224.0,
                  'rollout/played_own_seats': 169.0,
                  'rollout/seat_deals': 30.0,
                  'rollout/tokens_per_seat_deal_max': 41.0,
                  'rollout/tokens_per_seat_deal_mean': 26.8,
                  'rollout/trained_share': 0.5848214285714286,
                  'rollout/trained_share_own_seats': 0.7751479289940828,
                  'task/score': 0.3383333384990692},
                 {'actions/ANNOUNCE': 0.1357142857142857,
                  'actions/BID': 0.22142857142857142,
                  'actions/KING': 0.08571428571428572,
                  'actions/PLAY': 0.5571428571428572,
                  'aux/card_accuracy': 0.23711340206185566,
                  'aux/card_guess': 0.3028865979381443,
                  'aux/partner_accuracy': 0.0,
                  'aux/partner_accuracy_hidden': 0.0,
                  'aux/partner_guess': 0.4618055423100789,
                  'critic/explained_variance': -0.023872852325439453,
                  'entropy/announcements': 1.2901571173416941,
                  'entropy/bidding': 1.2463826825541835,
                  'entropy/king call': 1.1109789212544758,
                  'entropy/mean': 1.1316872835159302,
                  'entropy/play': 1.0769608326447315,
                  'entropy_choice/announcements': 1.2901571173416941,
                  'entropy_choice/bidding': 1.2463826825541835,
                  'entropy_choice/king call': 1.1109789212544758,
                  'entropy_choice/play': 1.0769608326447315,
                  'entropy_weight/announcements': 0.01,
                  'entropy_weight/bidding': 0.01,
                  'entropy_weight/contract choice': 0.01,
                  'entropy_weight/discard': 0.01,
                  'entropy_weight/king call': 0.01,
                  'entropy_weight/play': 0.01,
                  'entropy_weight/talon pick': 0.01,
                  'env/illegal_actions': 0.0,
                  'forced_share/announcements': 0.0,
                  'forced_share/bidding': 0.0,
                  'forced_share/king call': 0.0,
                  'forced_share/play': 0.0,
                  'grad/actor': 3.9460268020629883,
                  'grad/critic': 0.01753753051161766,
                  'grad/trunk_cards': 0.0532979741692543,
                  'grad/trunk_entropy': 0.014604400843381882,
                  'grad/trunk_partner': 0.6973001956939697,
                  'grad/trunk_policy': 1.3100979328155518,
                  'grad/trunk_q': 0.41892609000205994,
                  'grad/trunk_value_head': 1.1010122299194336,
                  'loss/cards': 1.4589027166366577,
                  'loss/critic': 0.005478802137076855,
                  'loss/entropy': -0.011316872835159301,
                  'loss/partner': 1.7608964443206787,
                  'loss/policy': -0.010637111030519009,
                  'loss/q': 0.057772111147642136,
                  'loss/total': 0.3994736075401306,
                  'loss/value_head': 0.13564440608024597,
                  'opponents/frozen_share': 0.10863095238095238,
                  'ppo/approx_kl': 0.02698516845703125,
                  'ppo/behaviour_mismatch': 4.76837158203125e-07,
                  'ppo/clip_fraction': 0.28214284777641296,
                  'reward/mean_abs': 0.3129032254219055,
                  'reward/std': 0.21016761660575867,
                  'rollout/decision_age_max': 0.0,
                  'rollout/decision_age_mean': 0.0,
                  'rollout/decisions': 140.0,
                  'rollout/decisions_per_seat_deal_max': 6.0,
                  'rollout/decisions_per_seat_deal_mean': 4.516129032258065,
                  'rollout/played': 256.0,
                  'rollout/played_own_seats': 238.0,
                  'rollout/seat_deals': 31.0,
                  'rollout/tokens_per_seat_deal_max': 38.0,
                  'rollout/tokens_per_seat_deal_mean': 24.677419354838708,
                  'rollout/trained_share': 0.546875,
                  'rollout/trained_share_own_seats': 0.5882352941176471,
                  'task/score': 0.3129032254219055}]}
