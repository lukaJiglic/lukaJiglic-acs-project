"""Tests for spec 043: the bids learn from whole deals.

The labels in `tests/data/s043-labels` were written by `src/bots/src/bin/bid_labels.rs`
(`tarok-c5`, base seed 4343900, a seed of no other measurement).

The name of each test starts with its criterion number. The tests that need `tarok_env` are
skipped where it is not built; with TAROK_REQUIRE_ENV=1 (set in CI) that is a failure.
"""

import os
import shutil
from pathlib import Path
from types import SimpleNamespace

import numpy as np
import pytest
import torch

from tarok_train import bid_learn as B
from tarok_train import contract as C
from tarok_train import weights as W

ROOT = Path(__file__).resolve().parents[3]
FIXTURE = Path(__file__).resolve().parent / "data" / "s043-labels"
MODEL = ROOT / "models" / "tarok-c5" / "model.safetensors"
CONFIG = ROOT / "src" / "train" / "configs" / "bid-learn" / "s043.toml"
N = 60


def env():
    if os.environ.get("TAROK_REQUIRE_ENV") == "1":
        import tarok_env
    else:
        tarok_env = pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")
    return tarok_env


@pytest.fixture(scope="module")
def labels():
    return B.read_labels(FIXTURE, N)


@pytest.fixture(scope="module")
def network():
    net, _ = W.load_network(MODEL)
    return net.eval().requires_grad_(False)


@pytest.fixture(scope="module")
def x(labels, network):
    observer = env().Observer(MODEL.read_bytes(), home_suits=True)
    return B.inputs(network, observer, *labels, torch.device("cpu"), 0.02, deals_per_batch=17)


def random_rows(scale=0.1, seed=3):
    g = torch.Generator().manual_seed(seed)
    return B.Rows(scale * torch.randn(B.N_BIDS, 16, generator=g), scale * torch.randn(B.N_BIDS, generator=g))


def planted(n=4000, seed=5, noise=70.0, effect=20.0):
    """Two options per decision, pass and ena. Where the first number is above 0, ena is worth
    `effect` points more than a pass, else as much less; each result has the luck of a deal."""
    rng = np.random.default_rng(seed)
    h = rng.standard_normal((n, 16)).astype(np.float32)
    truth = np.where(h[:, 0] > 0, effect, -effect)
    results = np.zeros((n, B.N_BIDS), dtype=np.float32)
    results[:, B.PASS] = rng.normal(0, noise, n)
    results[:, B.ENA] = truth + rng.normal(0, noise, n)
    tried = np.zeros((n, B.N_BIDS), dtype=bool)
    tried[:, [B.PASS, B.ENA]] = True
    t = torch.from_numpy
    sure = rng.standard_normal((500, 16)).astype(np.float32)
    x = B.Inputs(t(h), t(tried.copy()), t(tried), t(results), torch.zeros(n, B.N_BIDS), t(sure), torch.ones(500, B.N_BIDS, dtype=torch.bool))
    return x, truth


LEARN = {"max_not_played": 0.005, "max_sure_changed": 0.01, "near_points": 2.0, "sure_weight": 20.0, "ridges": [1.0, 10.0], "folds": 4, "iterations": 100, "min_share": 0.02}


def test_the_file_form(labels):
    deals, rows = labels
    assert B.ROW_DTYPE.itemsize == 132
    assert len(deals) == len(rows) == N
    n = np.arange(B.MAX_OPTIONS)[None, :] < rows["n"][:, None]
    assert np.all(rows["n"] >= 2)
    assert np.all(np.where(n, rows["slots"] < B.N_BIDS, rows["slots"] == 255))
    assert np.all(rows["shares"][n] >= 0.02) and np.all(rows["results"][~n] == 0)
    # The deal kept is the one of the first option.
    assert np.all(deals["actions"][np.arange(N), rows["decision"]] == rows["slots"][:, 0])
    entries = deals["entries"]
    own = entries[np.arange(N), rows["seat"]]
    assert np.allclose(rows["results"][:, 0], own - (entries.sum(1) - own) / 3, atol=1e-3)


def test_c02_a_gap_or_too_few_decisions_are_refused(tmp_path):
    with pytest.raises(ValueError, match="the config says"):
        B.read_labels(FIXTURE, 10_000)
    parts = sorted(FIXTURE.glob("part-*.bin"))
    assert len(parts) >= 2
    (tmp_path / parts[1].name).write_bytes(parts[1].read_bytes())
    with pytest.raises(ValueError, match="is missing"):
        B.read_labels(tmp_path, 1)


def test_c02_the_label_seeds_are_new():
    cfg = B.load_config(CONFIG)
    assert cfg["labels"]["train_decisions"] >= 100_000 and cfg["labels"]["held_decisions"] >= 20_000
    seeds = {cfg["labels"]["train_base_seed"], cfg["labels"]["held_base_seed"], 4343900}
    assert len(seeds) == 3
    for path in (ROOT / "src" / "train" / "configs").rglob("*.toml"):
        if path != CONFIG:
            assert not any(str(s) in path.read_text(encoding="utf-8").replace("_", "") for s in seeds), path


def test_c01_the_rows_read_what_the_engine_read(labels, x, network):
    """The shares that the label program wrote are those of the rows on the numbers read here."""
    _, rows = labels
    p = (B.rows_of(network).logp(x.h, x.legal).exp() * x.legal).numpy()
    for k, r in enumerate(rows):
        slots = r["slots"][: r["n"]]
        assert np.allclose(p[k, slots], r["shares"][: r["n"]], atol=1e-4)
        assert set(np.flatnonzero(x.tried[k].numpy())) == set(slots)
        assert np.allclose(x.results[k].numpy()[slots], r["results"][: r["n"]])
        assert p[k].argmax() == slots[0]
    assert len(x.sure_h) > N
    sure = B.rows_of(network).logp(x.sure_h, x.sure_legal).exp() * x.sure_legal
    assert bool((sure.max(-1).values > 0.5).all())


def test_c07_every_other_output_is_the_same_bit_for_bit(network, tmp_path):
    """Reading 4: only the 13 rows change, and no later decision reads them."""
    tensors, meta = W.read(MODEL)
    g = torch.Generator().manual_seed(1)
    old = B.rows_of(network)
    new = B.Rows(old.weight + torch.randn(old.weight.shape, generator=g), old.bias + 1.0)
    path = tmp_path / "main.safetensors"
    W.write(path, B.apply_rows(tensors, new), meta)
    changed, _ = W.load_network(path)
    for name, value in changed.state_dict().items():
        before = network.state_dict()[name]
        if name.startswith("heads.policy."):
            assert not torch.equal(value[: B.N_BIDS], before[: B.N_BIDS])
            assert torch.equal(value[B.N_BIDS :], before[B.N_BIDS :])
        else:
            assert torch.equal(value, before), name
    h = torch.randn(5, network.heads.policy.in_features, generator=g)
    mask = torch.ones(5, C.N_ACTIONS, dtype=torch.bool)
    mask[:, : B.N_BIDS] = False
    a, b = network.heads(h, mask), changed.eval().heads(h, mask)
    for one, two in zip(a, b):
        assert torch.equal(one, two)


def test_c07_bids_and_later_decisions_never_share_a_slot(labels):
    """The rows 0 to 12 are legal in the bidding and the contract choice only."""
    deals, _ = labels
    observer = env().Observer(MODEL.read_bytes(), home_suits=True)
    obs = observer.observe(*(np.ascontiguousarray(deals[k]) for k in ("seed", "dealer", "actions")))
    bid = obs["phase"] <= 1
    assert bid.any() and (~bid).any()
    assert not obs["mask"][~bid][:, : B.N_BIDS].any()
    assert not obs["mask"][bid][:, B.N_BIDS :].any()


def test_reading3_the_best_policy_is_the_old_one_times_the_results():
    """With no limit on the rows, each decision's policy is the old share times e^(result / 2)."""
    n = 5
    h = torch.eye(n)
    tried = torch.zeros(n, B.N_BIDS, dtype=torch.bool)
    tried[:, [0, 3, 4]] = True
    g = torch.Generator().manual_seed(2)
    results = torch.where(tried, 4 * torch.randn(n, B.N_BIDS, generator=g), torch.zeros(()))
    old = B.Rows(torch.randn(B.N_BIDS, n, generator=g), torch.zeros(B.N_BIDS))
    x = B.Inputs(h, tried.clone(), tried, results, results, h[:0], tried[:0])
    new = B.fit(old, x, LEARN, ridge=0.0, steps=2000)
    best = torch.softmax(old.logp(h, tried) + results / 2 + torch.where(tried, 0.0, -torch.inf), -1)
    assert torch.allclose(new.logp(h, tried).exp() * tried, best, atol=1e-3)


def test_reading3_an_option_that_was_not_played_gains_nothing():
    """The same with legal options that were not played: their shares stay, and the played ones
    share the rest as their results say."""
    n = 5
    h = torch.eye(n)
    tried = torch.zeros(n, B.N_BIDS, dtype=torch.bool)
    tried[:, [0, 4]] = True
    legal = tried.clone()
    legal[:, [3, 5, 8]] = True
    g = torch.Generator().manual_seed(4)
    results = torch.where(tried, 10 * torch.randn(n, B.N_BIDS, generator=g), torch.zeros(()))
    old = B.Rows(torch.randn(B.N_BIDS, n, generator=g), torch.zeros(B.N_BIDS))
    x = B.Inputs(h, legal, tried, results, results, h[:0], tried[:0])
    p = B.fit(old, x, LEARN, ridge=0.0, steps=2000).logp(h, legal).exp() * legal
    p0 = old.logp(h, legal).exp() * legal
    assert torch.allclose(p * ~tried, p0 * ~tried, atol=1e-3)
    best = torch.softmax(old.logp(h, legal) + results / 2 + torch.where(tried, 0.0, -torch.inf), -1)
    assert torch.allclose(p * tried, best * (p0 * tried).sum(-1, keepdim=True), atol=1e-3)


def test_reading3_a_planted_worth_is_learned_and_judged_on_other_deals():
    x, truth = planted()
    old = random_rows()
    cv = B.cross_validate(old, x, LEARN, seed=1)
    assert all(v["low"] > 0 for v in cv.values()), cv
    new = B.fit(old, x, LEARN, B.pick_ridge(cv))
    ena = B.choices(new, x).numpy() == B.ENA
    assert (ena == (truth > 0)).mean() > 0.8
    # The bids where nothing was tried stay.
    assert float(B.terms(new, old, x)["sure"]) < 0.1


def test_reading3_luck_alone_gives_no_proven_gain():
    x, _ = planted(effect=0.0)
    for v in B.cross_validate(random_rows(), x, LEARN, seed=1).values():
        assert v["low"] < 0 < v["high"]


def test_the_fit_is_the_same_twice():
    x, _ = planted(n=500)
    a, b = (B.fit(random_rows(), x, LEARN, 1.0) for _ in range(2))
    assert torch.equal(a.weight, b.weight) and torch.equal(a.bias, b.bias)


def test_the_run_stops_without_a_gain():
    for low, mean in ((-0.3, -0.1), (-0.1, 0.1), (0.0, 0.1)):
        with pytest.raises(B.RunStopped):
            B.pick_ridge({1.0: {"mean": mean, "low": low}, 3.0: {"mean": -1.0, "low": -2.0}})
    good = {1.0: {"mean": 0.2, "low": 0.1}, 3.0: {"mean": 0.2, "low": 0.1}, 9.0: {"mean": 0.1, "low": 0.05}}
    assert B.pick_ridge(good) == 3.0


def test_c03_c05_the_measures():
    h = torch.eye(4)
    tried = torch.zeros(4, B.N_BIDS, dtype=torch.bool)
    tried[:, [0, 3, 4]] = True
    results = torch.zeros(4, B.N_BIDS)
    results[:, 0], results[:, 3], results[:, 4] = 1.0, 2.0, 5.0

    def rows(slots):
        w = torch.zeros(B.N_BIDS, 4)
        w[slots, range(4)] = 9.0
        return B.Rows(w, torch.zeros(B.N_BIDS))

    x = B.Inputs(h, tried.clone(), tried, results, -results, h[:0], tried[:0])
    # Old: ena, ena, pass, dve. New: pass, ena, ena, ena.
    m = B.measure(rows([0, 4, 4, 4]), rows([4, 4, 0, 3]), x, np.array([2, 3, 3, 5]))
    assert m["gain"]["mean"] == pytest.approx((-4 + 0 + 4 + 3) / 4)
    assert (m["bids_less"]["n"], m["bids_less"]["mean"]) == (1, -4.0)
    assert (m["bids_more"]["n"], m["bids_more"]["mean"]) == (2, 3.5)
    assert m["changed_share"] == 0.75
    few = m["ena_with_3_taroks_or_fewer"]
    assert (few["old"], few["new"], few["gain"]["mean"]) == (2, 2, -2.0)
    # The estimates are the results turned round: each change for more bids goes to a lower one.
    assert m["changed_to_a_lower_estimate_share"] == pytest.approx(2 / 3)


def test_c03_c05_what_counts_as_a_miss():
    good = {
        "gain": {"mean": 0.5, "low": 0.1},
        "bids_less": {"mean": 1.0},
        "bids_more": {"mean": 1.0},
        "choice_not_played_share": 0.0,
        "sure_bids_same_share": 1.0,
    }
    assert B.misses(good, LEARN) == []
    for change in (
        {"gain": {"mean": 0.5, "low": -0.1}},
        {"bids_less": {"mean": -0.1}},
        {"bids_more": {"mean": 0.0}},
        {"choice_not_played_share": 0.01},
        {"sure_bids_same_share": 0.98},
    ):
        assert len(B.misses(good | change, LEARN)) == 1, change


def test_c02_labels_of_another_seed_or_network_are_refused(labels, network):
    tarok_env = env()
    deals, rows = labels
    B.check_seeds(deals, 4343900, tarok_env.deal_seed)
    with pytest.raises(ValueError, match="does not come from"):
        B.check_seeds(deals, 4343901, tarok_env.deal_seed)
    other = rows.copy()
    other["shares"][:, :2] = other["shares"][:, 1::-1]
    observer = tarok_env.Observer(MODEL.read_bytes(), home_suits=True)
    with pytest.raises(ValueError, match="another network"):
        B.inputs(network, observer, deals, other, torch.device("cpu"), 0.02)


def test_the_sure_bids_of_deals_without_a_label(labels, network, x):
    """Without rows every bid that is not open is kept, and nothing else."""
    observer = env().Observer(MODEL.read_bytes(), home_suits=True)
    only = B.inputs(network, observer, labels[0], None, torch.device("cpu"), 0.02, deals_per_batch=17)
    assert len(only.h) == 0
    assert torch.equal(only.sure_h, x.sure_h)


def test_a_whole_run_writes_weights_the_engine_reads(tmp_path, monkeypatch):
    env()
    for part in ("train", "held"):
        shutil.copytree(FIXTURE, tmp_path / part)
    cfg = B.load_config(CONFIG)
    cfg["run"].update(model=str(MODEL), device="cpu")
    cfg["run"].update(train_labels="train", held_labels="held", train_sure_deals="sure", held_sure_deals="sure")
    cfg["labels"].update(train_decisions=N, held_decisions=N, train_sure_count=20, held_sure_count=20)
    cfg["labels"].update(train_base_seed=4343900)
    cfg["learn"].update(ridges=[300.0, 1000.0], folds=2, iterations=20)
    # The old deals are 832 MB and not in the repository: the fixture's stand in for them.
    monkeypatch.setattr(B.S, "read_labels", lambda _: SimpleNamespace(deals=B.read_labels(FIXTURE, N)[0]))
    with pytest.raises(ValueError, match="does not come from"):  # the held-back part says another seed
        monkeypatch.setattr(B, "pick_ridge", lambda cv: 300.0)  # 60 decisions prove nothing
        B.run(cfg, tmp_path, tmp_path / "a")
    cfg["labels"].update(held_base_seed=4343900)
    with pytest.raises(ValueError, match="same seed"):
        B.run(cfg, tmp_path, tmp_path / "b")
    # One folder for both is the fixture's only way to a whole run.
    monkeypatch.setattr(B, "check_seeds", lambda *_: None)
    cfg["labels"].update(held_base_seed=4343902)
    summary = B.run(cfg, tmp_path, tmp_path / "c")
    path = Path(summary["weights"]["path"])
    env().Observer(path.read_bytes(), home_suits=True)
    _, meta = W.read(path)
    assert "measured_rules" not in meta
    assert "spec 043" in meta["changed"] and meta["checkpoint_sha256"] == B.S.sha256(MODEL)
    assert summary["measure"]["gain"]["n"] == N
    assert isinstance(summary["misses"], list)
    with pytest.raises(B.RunStopped, match="read before"):
        B.run(cfg, tmp_path, tmp_path / "d")


# ---- Batch 77 (D347): each row counts as often as its deal had open decisions ----


def test_d347_the_rows_carry_their_open_decisions(labels, x):
    _, rows = labels
    assert torch.equal(x.open, torch.from_numpy(rows["open"].astype(np.float64)))
    assert (x.open >= 1).all()


def test_d347_the_weights_follow_the_config(x):
    assert B.weighted(x, {}).w is None
    assert B.weighted(x, {"weight_by_open": False}).w is None
    w = B.weighted(x, {"weight_by_open": True}).w
    assert torch.allclose(w, x.open / x.open.mean())
    assert float(w.mean()) == pytest.approx(1.0)


def test_d347_a_row_of_weight_two_counts_as_two_rows():
    x, _ = planted(n=6)
    old, new = random_rows(seed=7), random_rows(seed=8)
    x.open = torch.tensor([2.0, 1, 1, 1, 1, 1], dtype=torch.float64)
    twice = B.Inputs(*(torch.cat([v[:1], v]) for v in (x.h, x.legal, x.tried, x.results, x.q)), x.sure_h, x.sure_legal)
    a, b = B.terms(new, old, B.weighted(x, {"weight_by_open": True})), B.terms(new, old, twice)
    for k in ("result", "near", "rest", "sure"):
        assert float(a[k]) == pytest.approx(float(b[k]), rel=1e-5, abs=1e-7), k


def test_d347_the_weighted_interval():
    g = np.array([1.0, -2.0, 3.0])
    assert B.interval(g, np.ones(3)) == pytest.approx(B.interval(g))
    rep = B.interval(np.array([1.0, 1.0, -2.0, 3.0]))
    got = B.interval(g, np.array([2.0, 1.0, 1.0]))
    assert got["mean"] == pytest.approx(rep["mean"])
    assert got["n"] == 3 and got["low"] < got["mean"] < got["high"]


def test_d347_the_pick_keeps_the_weights():
    x, _ = planted(n=10)
    x.open = torch.arange(1, 11, dtype=torch.float64)
    y = B.weighted(x, {"weight_by_open": True}).pick(torch.tensor([2, 5]))
    assert torch.allclose(y.w, torch.tensor([3.0, 6.0], dtype=torch.float64) / 5.5)


def test_d347_the_measure_shows_both_gains():
    x, _ = planted(n=200)
    x.open = torch.ones(200, dtype=torch.float64)
    x.open[:100] = 3.0
    old = random_rows(seed=7)
    new = B.fit(old, x, LEARN, 1.0)
    m = B.measure(new, old, B.weighted(x, {"weight_by_open": True}), np.full(200, 6))
    g = B.gains(new, old, x)[0]
    assert m["gain"]["mean"] == pytest.approx(g.mean())
    assert m["gain_weighted"]["mean"] == pytest.approx((3 * g[:100].sum() + g[100:].sum()) / 400)


def test_d347_the_rounds_have_new_seeds_and_weigh_by_open():
    seeds = {4343001, 4343002, 4343900, 4343990, 4343101}
    for k in (1, 2, 3):
        cfg = B.load_config(CONFIG.parent / f"s043-r{k}.toml")
        assert cfg["learn"]["weight_by_open"] is True
        assert f"s043-r{k}-labels" in cfg["run"]["train_labels"]
        new = {cfg["labels"]["train_base_seed"], cfg["labels"]["held_base_seed"]}
        assert not new & seeds, k
        seeds |= new
        before = "s043" if k == 1 else f"s043-r{k - 1}"
        assert cfg["run"]["model"].endswith(f"/{before}/weights/main.safetensors")


def run_weights(network, folder):
    """A weight file as a run of spec 043 writes it: `folder`/weights/main.safetensors."""
    from tarok_train import export as E

    tensors, meta = W.read(MODEL)
    rows = B.rows_of(network)
    new = B.Rows(rows.weight + 0.5, rows.bias - 0.25)
    data = {**meta, "updates": "0", "changed": f"{B.CHANGED}, a test", "checkpoint_sha256": E.G.sha256(MODEL)}
    data.pop("measured_rules")
    source = folder / "weights" / "main.safetensors"
    source.parent.mkdir(parents=True)
    W.write(source, B.apply_rows(tensors, new), data)
    return source, meta


def test_c08_the_weights_of_the_run_are_exported_as_a_release(network, tmp_path):
    """The run writes no training checkpoint: its weight file is the source of the release."""
    from tarok_train import export as E

    source, meta = run_weights(network, tmp_path / "s043-test")
    assert E.main(["--checkpoint", str(source), "--out", str(tmp_path / "out"), "--no-golden", "--measured", "S14b"]) == 0
    written, told = W.read(tmp_path / "out" / "model.safetensors")
    before, _ = W.read(source)
    assert set(written) == set(before)
    for name, value in before.items():
        assert written[name].dtype == value.dtype and np.array_equal(written[name], value), name
    assert told["trained_rules"] == meta["trained_rules"]
    assert "S14=ab" in told["measured_rules"] and "S40=a," in told["measured_rules"]
    assert told["engine_version"] == meta["engine_version"]
    assert told["checkpoint_sha256"] == E.G.sha256(source)


def test_c08_the_draft_names_the_run_and_plays_no_match_of_a_network_with_itself(network, tmp_path, monkeypatch):
    from tarok_train import export as E

    source, _ = run_weights(network, tmp_path / "s043-test")
    golden = {"states": 1, "state_seed": 1, "per_phase": {}, "longest_tokens": 1}
    keys = ("19_largest", "19_largest_relative", "20_largest", "20_largest_relative", "21_largest", "21_same_action_share", "21_largest_probability_diff")
    monkeypatch.setattr(E.G, "make", lambda *a, **k: golden)
    monkeypatch.setattr(E, "net_golden", lambda *a: {"passed": True, "limits": "release", **{f"criterion_{k}": 0.0 for k in keys}})
    monkeypatch.setattr(E, "play_check", lambda *a: pytest.fail("the network would play itself"))
    assert E.main(["--checkpoint", str(source), "--out", str(tmp_path / "out")]) == 0
    text = (tmp_path / "out" / "MODEL.md").read_text(encoding="utf-8")
    assert "`main.safetensors` in `s043-test/weights`" in text and "Config file: `s043-test`" in text
    assert E.G.sha256(MODEL) in text  # the file the run started from
    assert "Not played" in text


def test_c08_a_file_that_is_no_weight_file_is_refused_in_one_line(tmp_path, capsys):
    from tarok_train import export as E

    path = tmp_path / "other.safetensors"
    path.write_bytes(b"no weights")
    assert E.main(["--checkpoint", str(path), "--out", str(tmp_path / "out"), "--no-golden"]) == 2
    assert "not a weight file" in capsys.readouterr().out


def test_c08_another_weight_file_is_not_exported(tmp_path, capsys):
    from tarok_train import export as E

    assert E.main(["--checkpoint", str(MODEL), "--out", str(tmp_path / "out"), "--no-golden"]) == 2
    assert "spec 043" in capsys.readouterr().out
