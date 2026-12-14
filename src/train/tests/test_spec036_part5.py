"""Spec 036 part 5: the checks of the check run (criterion 28), written before the tool.

`tarok_train/rules_check.py` reads a run's TensorBoard log and the base run's, and the start
checkpoint against the base checkpoint. Each check is tested on a passing log and on a log
with one planted fault.
"""

from __future__ import annotations

import copy
import math
from pathlib import Path

import numpy as np
import pytest

from tarok_train import rules_check as RC

pytest.importorskip("tensorboard")
from torch.utils.tensorboard import SummaryWriter  # noqa: E402

PHASES = ["bidding", "contract choice", "king call", "talon pick", "discard", "announcements", "play"]
SCORING = ["S15", "S22", "S25", "S26", "S28", "S29", "S31", "S32", "S33"]
PLAY = ["S14", "S18", "S40"]
PLAN = {"default_share": 0.5, "play_share": 0.5, "toggles": SCORING + PLAY}
DEALS_PER_UPDATE = 512.0
SEAT_DEALS = 1600.0


def base_row(update: int) -> dict:
    """One update of a base run: steady entropy and losses."""
    row = {f"entropy/{p}": 0.2 + 0.01 * i for i, p in enumerate(PHASES)}
    row.update({"loss/critic": 0.1, "loss/critic_difference": 0.006, "loss/total": 1.0})
    return row


def run_row(update: int, rng: np.random.Generator) -> dict:
    """One update of a healthy check run: the base's levels, shares as planned, rewards near 0."""
    row = base_row(update)
    row.update({"env/illegal_actions": 0.0, "reward/deal_sum_abs_max": 1e-6, "deals/count": DEALS_PER_UPDATE})
    row["rules/seat_deals"] = SEAT_DEALS
    for toggle, letter, share in RC.planned_values(PLAN):
        row[f"rules/{toggle}_{letter}"] = share
    row["rules/default_share"] = RC.planned_default(PLAN)
    row["rules/default_seat_deals"] = SEAT_DEALS / 2
    row["rules/default_reward"] = float(rng.normal(0.0, 1.0))
    return row


def write_log(folder: Path, rows: list) -> Path:
    folder.mkdir(parents=True, exist_ok=True)
    writer = SummaryWriter(str(folder))
    for update, row in enumerate(rows, start=1):
        for tag, value in row.items():
            writer.add_scalar(tag, value, update)
    writer.close()
    return folder


@pytest.fixture(scope="module")
def base(tmp_path_factory):
    return write_log(tmp_path_factory.mktemp("base"), [base_row(u) for u in range(1, 301)])


def run_rows(count=300, seed=28):
    rng = np.random.default_rng(seed)
    return [run_row(u, rng) for u in range(1, count + 1)]


def failed(report) -> set:
    return {check.name for check in report if not check.ok}


def test_the_planned_shares_follow_the_plan():
    shares = {(t, l): s for t, l, s in RC.planned_values(PLAN)}
    assert shares[("S15", "a")] == pytest.approx(0.75)
    assert shares[("S15", "b")] == pytest.approx(0.25)
    assert shares[("S28", "b")] == pytest.approx(0.75)  # S28's Default is b
    assert shares[("S32", "a")] == pytest.approx(0.5 + 0.5 / 3)
    assert shares[("S32", "c")] == pytest.approx(0.5 / 3)
    assert shares[("S14", "b")] == pytest.approx(0.25)  # drawn only in the non-Default half
    for toggle in SCORING + PLAY:
        assert sum(s for (t, _), s in shares.items() if t == toggle) == pytest.approx(1.0)
    assert RC.planned_default(PLAN) == pytest.approx(0.5 + 0.5 * (0.5**8 / 3) * 0.5**3)


def test_a_healthy_run_passes_every_check(tmp_path, base):
    run = write_log(tmp_path / "run", run_rows())
    report = RC.check_log(run, base, PLAN)
    assert failed(report) == set()
    names = {check.name for check in report}
    for expected in ("nan", "illegal", "deal_sum", "entropy/play", "loss/critic", "loss/critic_difference", "default_reward 51-100", "share S32_c", "share default"):
        assert expected in names


@pytest.mark.parametrize(
    "fault, name",
    [
        (lambda r: r.update({"entropy/bidding": 0.05}), "entropy/bidding"),  # under half
        (lambda r: r.update({"entropy/play": 0.9}), "entropy/play"),  # over twice
        (lambda r: r.update({"loss/critic": 0.2}), "loss/critic"),
        (lambda r: r.update({"loss/critic_difference": 0.01}), "loss/critic_difference"),
        (lambda r: r.update({"loss/total": math.nan}), "nan"),
        (lambda r: r.update({"env/illegal_actions": 1.0}), "illegal"),
        (lambda r: r.update({"reward/deal_sum_abs_max": 0.5}), "deal_sum"),
        # 0.15 instead of 0.25 in the last 100 of 300 updates: 6 standard errors at the end (D298's limit is 4).
        (lambda r: r.update({"rules/S40_b": 0.15, "rules/S40_a": 0.85}), "share S40_b"),
        (lambda r: r.update({"rules/default_share": 0.40}), "share default"),
    ],
)
def test_each_planted_fault_fails_its_check(tmp_path, base, fault, name):
    rows = run_rows()
    for row in rows[200:]:
        fault(row)
    report = RC.check_log(write_log(tmp_path / "run", rows), base, PLAN)
    assert name in failed(report)


def test_a_losing_default_window_fails(tmp_path, base):
    rows = run_rows()
    for row in rows[100:200]:
        row["rules/default_reward"] -= 2.0
    report = RC.check_log(write_log(tmp_path / "run", rows), base, PLAN)
    assert failed(report) == {"default_reward 101-200"}


def test_the_windows_follow_the_updates_logged(tmp_path, base):
    report = RC.check_log(write_log(tmp_path / "run", run_rows(120)), base, PLAN)
    names = {check.name for check in report}
    assert "default_reward 51-100" in names and "default_reward 101-200" not in names


def noisy_rows(count=1000, seed=36):
    """A healthy run whose shares carry the sampling noise of the plan: each update's runs
    drawn by the plan (as the engine draws them), 512 deals and so about 21 runs per update."""
    rng = np.random.default_rng(seed)
    rows = run_rows(count, seed)
    values = RC.planned_values(PLAN)
    for row in rows:
        runs = rng.poisson(DEALS_PER_UPDATE / RC.DEALS_PER_RUN)
        exact = rng.random(runs) < PLAN["default_share"]
        for toggle in SCORING + PLAY:
            letters = [l for t, l, _ in values if t == toggle]
            default = RC.DEFAULT_LETTERS[toggle]
            if toggle in SCORING:
                drawn = rng.choice(letters, size=runs)
            else:
                drawn = np.where(rng.random(runs) < PLAN["play_share"], [l for l in letters if l != default][0], default)
            drawn = np.where(exact, default, drawn)
            for letter in letters:
                row[f"rules/{toggle}_{letter}"] = float((drawn == letter).mean()) if runs else 0.0
        row["rules/default_share"] = float(exact.mean()) if runs else 0.0
    return rows


def test_with_sampling_noise_a_healthy_run_passes_at_four_sigma_at_every_checkpoint(tmp_path, base):
    # The review of part 5: 26 share checks at 3 standard errors, read at ten checkpoints, stop
    # about one healthy run in seven. At 4 the limit holds over the run.
    for seed_run in range(3):
        rows = noisy_rows(seed=36 + seed_run)
        for until in range(100, 1001, 100):
            report = RC.check_log(write_log(tmp_path / f"r{seed_run}-{until}", rows[:until]), base, PLAN, until, share_sigmas=4.0)
            assert not {n for n in failed(report) if n.startswith("share")}, (seed_run, until)


def test_a_log_that_stops_early_fails_the_update_check(tmp_path, base):
    report = RC.check_log(write_log(tmp_path / "run", run_rows(150)), base, PLAN, until=200)
    assert failed(report) == {"updates"}
    assert "updates" not in failed(RC.check_log(write_log(tmp_path / "run2", run_rows(200)), base, PLAN, until=200))


def test_a_log_without_the_illegal_action_monitor_fails(tmp_path, base):
    rows = run_rows()
    for row in rows:
        del row["env/illegal_actions"]
    assert "illegal" in failed(RC.check_log(write_log(tmp_path / "run", rows), base, PLAN))


def test_the_base_levels_are_the_last_100_updates(tmp_path):
    rows = [base_row(u) for u in range(1, 301)]
    for row in rows[:200]:
        row["loss/critic"] = 5.0
    levels = RC.base_levels(write_log(tmp_path / "base", rows))
    assert levels["loss/critic"] == pytest.approx(0.1)
    assert levels["entropy/bidding"] == pytest.approx(0.2)


# ---- the start: the rules checkpoint against the base (criteria 16 and 28) ----

torch = pytest.importorskip("torch")
pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")
from tarok_train import rule_inputs, train  # noqa: E402

CI_TOML = Path(__file__).resolve().parents[1] / "configs" / "smoke-a-ci.toml"


def test_the_start_check_passes_after_the_tool_and_fails_without(tmp_path):
    cfg = train.load_config(CI_TOML)
    trainer = train.Trainer(cfg, torch.device("cpu"))
    try:
        trainer.run(1)
        trainer.save(tmp_path / "base.pt")
    finally:
        trainer.close()
    assert rule_inputs.main(["--checkpoint", str(tmp_path / "base.pt"), "--out", str(tmp_path / "start.pt")]) == 0
    good = RC.check_start(tmp_path / "base.pt", tmp_path / "start.pt", states=200)
    assert failed(good) == set() and len(good) >= 4
    # Without the tool the untrained columns push the outputs under the other presets.
    bad = RC.check_start(tmp_path / "base.pt", tmp_path / "base.pt", states=200)
    assert "start default" not in failed(bad)
    assert failed(bad) & {"start pagat", "start majority", "start taroknet"}
    # A start checkpoint whose Default outputs differ from the base fails at once.
    data = torch.load(tmp_path / "start.pt", map_location="cpu", weights_only=True)
    moved = copy.deepcopy(data)
    for name, value in moved["critic"].items():
        if name.endswith("bias"):
            value += 0.5
            break
    torch.save(moved, tmp_path / "moved.pt")
    assert "start default" in failed(RC.check_start(tmp_path / "base.pt", tmp_path / "moved.pt", states=200))
    # A network that reads the rule inputs (the base: random, untrained columns) passes the read
    # check; the start, equal under every preset, fails it.
    assert failed(RC.check_reads(tmp_path / "base.pt", states=200)) == set()
    assert failed(RC.check_reads(tmp_path / "start.pt", states=200)) == {"reads pagat", "reads majority", "reads taroknet"}
