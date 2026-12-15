"""Spec 037 part 4: the check run's config and checks (criteria 21 and 22), written before the tool.

`tarok_train/rules_check.py` gets the checks of a run that draws the switch (S6): the start
against the base with the switch off, the shares of the new actions at the start, the share of
deals in the two new contracts, and their declarers' win rate.
"""

from __future__ import annotations

import copy
import math
from pathlib import Path

import numpy as np
import pytest

from tarok_train import rules_check as RC

pytest.importorskip("tensorboard")

from test_spec036_part5 import PLAY, SCORING, base_row, failed, write_log  # noqa: E402

PLAN = {"default_share": 0.5, "play_share": 0.5, "toggles": SCORING + PLAY, "switch_share": 0.5}
CONFIGS = Path(__file__).resolve().parents[1] / "configs"
DEALS = 512.0
SWITCH_SHARE = 0.25  # half of the non-Default half


def run_row(rng, odprti=1.0, barvni=0.0, odprti_wins=0.0) -> dict:
    """One update of a healthy run with the switch: one deal of odprti berač in 128 switch-on deals."""
    row = base_row(0)
    row.update({"env/illegal_actions": 0.0, "reward/deal_sum_abs_max": 1e-6, "deals/count": DEALS})
    row["rules/seat_deals"] = 1600.0
    for toggle, letter, share in RC.planned_values(PLAN):
        row[f"rules/{toggle}_{letter}"] = share
    row["rules/default_share"] = RC.planned_default(PLAN)
    row["rules/default_seat_deals"] = 800.0
    row["rules/default_reward"] = float(rng.normal(0.0, 1.0))
    row["rules/switch_deal_share"] = SWITCH_SHARE
    row["rules/odprti_berac_deals"] = odprti
    row["rules/odprti_berac_declarer_wins"] = odprti_wins
    row["rules/barvni_valat_deals"] = barvni
    row["rules/barvni_valat_declarer_wins"] = 0.0
    return row


@pytest.fixture(scope="module")
def base(tmp_path_factory):
    return write_log(tmp_path_factory.mktemp("base"), [base_row(u) for u in range(1, 301)])


def rows_of(count, **kwargs):
    rng = np.random.default_rng(37)
    return [run_row(rng, **kwargs) for _ in range(count)]


# ---- criterion 21: the config ----


def test_c21_the_config_is_the_base_key_by_key():
    from tarok_train import train

    check = train.load_config(CONFIGS / "contracts-check.toml")
    base_cfg = train.load_config(CONFIGS / "toggles-check.toml")
    changed = {
        (section, key)
        for section in base_cfg
        for key in base_cfg[section]
        if check[section][key] != base_cfg[section][key]
    }
    assert changed == {("run", "name"), ("run", "seed"), ("rules", "switch_share")}
    assert check["run"]["name"] == "contracts-check"
    assert check["rules"]["switch_share"] == 0.5  # open point A (a): half of the non-Default runs
    assert check["run"]["updates"] == 1000
    seeds = [train.load_config(p)["run"]["seed"] for p in CONFIGS.glob("*.toml") if p.name != "contracts-check.toml"]
    assert check["run"]["seed"] not in seeds


# ---- criterion 22: the log ----


def test_c22_a_healthy_run_passes_every_check(tmp_path, base):
    report = RC.check_log(write_log(tmp_path / "run", rows_of(300)), base, PLAN)
    assert failed(report) == set()
    names = {check.name for check in report}
    assert {"share S6_a", "new contracts 51-100", "new contracts 101-200", "new contracts 201-300"} <= names


def test_c22_too_many_new_contracts_fail_from_update_100(tmp_path, base):
    # 128 switch-on deals per update: 7 new contracts are 5.5%.
    rows = rows_of(300)
    for row in rows[100:200]:
        row["rules/odprti_berac_deals"], row["rules/barvni_valat_deals"] = 4.0, 3.0
    report = RC.check_log(write_log(tmp_path / "run", rows), base, PLAN)
    assert failed(report) == {"new contracts 101-200"}


def test_c22_the_first_window_is_update_51_to_100(tmp_path, base):
    # Untrained play may bid high in the first updates; the limit holds from update 100.
    rows = rows_of(150)
    for row in rows[:40]:
        row["rules/odprti_berac_deals"] = 40.0
    report = RC.check_log(write_log(tmp_path / "run", rows), base, PLAN)
    assert not [n for n in failed(report) if n.startswith("new contracts")]


def test_c22_without_the_switch_there_is_no_new_contract_check(tmp_path, base):
    plan = {**PLAN, "switch_share": 0.0}
    rows = rows_of(120)
    report = RC.check_log(write_log(tmp_path / "run", rows), base, plan)
    assert not [c for c in report if c.name.startswith(("new contracts", "wins"))]


def test_c22_a_log_without_the_counts_fails(tmp_path, base):
    rows = rows_of(120)
    for row in rows:
        del row["rules/odprti_berac_deals"]
    assert any(n.startswith("new contracts") for n in failed(RC.check_log(write_log(tmp_path / "run", rows), base, PLAN)))


def test_c22_the_win_rate_is_read_every_200_deals_and_two_falls_are_reported(tmp_path, base):
    rows = rows_of(300, odprti=2.0)  # 200 deals every 100 updates
    for index, row in enumerate(rows):
        row["rules/odprti_berac_declarer_wins"] = (1.6, 1.2, 0.8)[index // 100]
    reads = RC.win_rate_reads({f"rules/odprti_berac_{k}": {u + 1: r[f"rules/odprti_berac_{k}"] for u, r in enumerate(rows)} for k in ("deals", "declarer_wins")}, "odprti_berac")
    assert [round(rate, 3) for _, _, rate in reads] == [0.8, 0.6, 0.4]
    report = {c.name: c for c in RC.check_log(write_log(tmp_path / "run", rows), base, PLAN)}
    assert "two reads in a row" in report["wins odprti_berac"].detail
    assert report["wins odprti_berac"].ok  # reported, not a stop (criterion 22)
    steady = {c.name: c for c in RC.check_log(write_log(tmp_path / "run2", rows_of(300, odprti=2.0, odprti_wins=1.0)), base, PLAN)}
    assert "two reads in a row" not in steady["wins odprti_berac"].detail
    assert "no read yet" in steady["wins barvni_valat"].detail


# ---- criterion 22: the start ----

torch = pytest.importorskip("torch")
pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")


@pytest.fixture(scope="module")
def starts(tmp_path_factory):
    """A small untrained base and its start after `rule_inputs.py --new-actions`."""
    from tarok_train import rule_inputs, train

    folder = tmp_path_factory.mktemp("starts")
    trainer = train.Trainer(train.load_config(CONFIGS / "smoke-a-ci.toml"), torch.device("cpu"))
    try:
        trainer.save(folder / "base.pt")
    finally:
        trainer.close()
    assert rule_inputs.main(["--checkpoint", str(folder / "base.pt"), "--out", str(folder / "start.pt"), "--new-actions"]) == 0
    return folder


def test_c22_the_start_equals_the_base_with_the_switch_off(starts):
    assert failed(RC.check_switch_off(starts / "base.pt", starts / "start.pt")) == set()
    # A start whose other outputs moved fails.
    data = torch.load(starts / "start.pt", weights_only=True)
    data = copy.deepcopy(data)
    name = next(k for k in data["model"] if k.endswith("heads.policy.bias"))
    data["model"][name][8] += 0.5  # berač, legal in most bidding states
    torch.save(data, starts / "moved.pt")
    assert failed(RC.check_switch_off(starts / "base.pt", starts / "moved.pt")) == {"start, switch off"}


def test_c22_the_start_bids_the_new_contracts_at_a_tenth(starts):
    report = RC.check_new_actions(starts / "start.pt", deals=600, tables=200, seed=3)
    names = {c.name for c in report}
    assert names == {"start odprti berac", "start odprti berac, berac legal", "start odprti berac, berac masked", "start raise", "tries odprti berac", "tries raise"}
    # An untrained network has no reason to pass, so only the share its making promises is asserted.
    by = {c.name: c for c in report}
    assert by["start odprti berac, berac legal"].ok, by["start odprti berac, berac legal"].detail


def test_c22_a_start_without_the_low_bias_fails(starts):
    data = torch.load(starts / "start.pt", weights_only=True)
    name = next(k for k in data["model"] if k.endswith("heads.policy.bias"))
    data["model"][name][10] += 2 * math.log(10.0)
    torch.save(data, starts / "loud.pt")
    assert "start odprti berac, berac legal" in failed(RC.check_new_actions(starts / "loud.pt", deals=600, tables=200, seed=3))


def test_c22_the_limit_is_a_tenth_plus_three_standard_errors():
    check = RC.tenth_check("x", new=(10, 1000), source=(100, 1000))  # 1.0% against 10%
    assert check.ok
    assert RC.tenth_check("x", new=(19, 1000), source=(100, 1000)).ok  # 1.9%: 2.1 standard errors over
    assert not RC.tenth_check("x", new=(30, 1000), source=(100, 1000)).ok
    assert RC.tenth_check("x", new=(0, 0), source=(100, 1000)).ok  # never legal: nothing to check


def test_c22_the_reads_check_covers_the_switch(starts):
    # At the start the switch's own columns are zero, so the outputs are the same with it on.
    names = {c.name: c for c in RC.check_reads(starts / "start.pt", states=200, switch=True)}
    assert not names["reads the switch"].ok
    data = torch.load(starts / "start.pt", weights_only=True)
    name = next(k for k in data["model"] if data["model"][k].ndim == 2 and data["model"][k].shape[1] == 1382)
    data["model"][name][:, 1368] = 0.1
    torch.save(data, starts / "reads.pt")
    names = {c.name: c for c in RC.check_reads(starts / "reads.pt", states=200, switch=True)}
    assert names["reads the switch"].ok


def test_c22_a_start_that_never_tries_a_new_action_fails(starts):
    # The real start (the 036 model) gives odprti berač about 1e-7: the run would never sample it.
    assert not RC.tries_check("x", per_deal=6e-7, run_deals=128_000).ok
    assert RC.tries_check("x", per_deal=0.01, run_deals=128_000).ok
    loud = {c.name: c for c in RC.check_new_actions(starts / "start.pt", deals=200, tables=200, seed=4)}
    assert loud["tries odprti berac"].ok, loud["tries odprti berac"].detail
    data = torch.load(starts / "start.pt", weights_only=True)
    name = next(k for k in data["model"] if k.endswith("heads.policy.bias"))
    data["model"][name][10] -= 16.0
    torch.save(data, starts / "silent.pt")
    silent = {c.name: c for c in RC.check_new_actions(starts / "silent.pt", deals=200, tables=200, seed=4)}
    assert not silent["tries odprti berac"].ok
