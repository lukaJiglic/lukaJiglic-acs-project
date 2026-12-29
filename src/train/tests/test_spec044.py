"""Tests for spec 044, part 2: the network that guesses the hidden cards.

Criterion 8 (both forms hold the same facts, and only the seat's own), criterion 9 (three forms with
a config each, the same data, steps and seeds) and the answers the judge in Rust reads. The 32 deals
in `tests/data/s044-deals` were written by `src/bots/src/bin/belief_deals.rs` (`mixed`, base seed
4430009, a seed of no other measurement).

The name of each test starts with its criterion number. The tests that need `tarok_env` are
skipped where it is not built; with TAROK_REQUIRE_ENV=1 (set in CI) that is a failure.
"""

import copy
import json
import os
import shutil
from pathlib import Path

import numpy as np
import pytest
import torch

from tarok_train import belief as B
from tarok_train import belief_data as D
from tarok_train import contract as C
from tarok_train import weights as W
from tarok_train.model import count_parameters

FIXTURE = Path(__file__).resolve().parent / "data" / "s044-deals"
CONFIGS = B.ROOT / "src" / "train" / "configs" / "belief"
FORMS = {form: B.load_config(CONFIGS / f"s044-{form}.toml") for form in B.FORMS}
SEAT_ONES = 7


@pytest.fixture(scope="module")
def observer():
    if os.environ.get("TAROK_REQUIRE_ENV") != "1":
        pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")
    return B.observer_of(B.ROOT / FORMS["rows"]["run"]["model"])


@pytest.fixture(scope="module")
def deals():
    return D.read_deals(FIXTURE, 32)


@pytest.fixture(scope="module")
def rows(observer, deals):
    return D.make_rows(observer, deals)


def on_the_fixture(form):
    cfg = copy.deepcopy(FORMS[form])
    data = FIXTURE.relative_to(B.ROOT).as_posix()
    cfg["run"].update(train=data, held=data, train_deals=32, device="cpu")
    cfg["learn"].update(deals_per_batch=4, warmup=1)
    cfg["check"].update(every=100, deals=4)
    del cfg["check"]["trial_seconds_per_step"]  # it is the graphics card's
    return cfg


def test_c07_the_file_form(deals):
    assert D.DEAL_DTYPE.itemsize == 266
    four_agents = (deals["who"] == D.AGENTS[0]).all(1)
    assert np.array_equal(four_agents, np.arange(32) % 2 == 0)
    assert np.all((deals["places"] == D.OUT).sum(1) == 6)
    for seat in range(4):
        assert np.all((deals["places"] == seat).sum(1) == 12)
    with pytest.raises(ValueError, match="33 are needed"):
        D.read_deals(FIXTURE, 33)


def test_c08_the_target_is_who_plays_the_card_later(deals, rows):
    """The plays that follow say where each unseen card lay: the seat to act plays it."""
    unseen = D.unseen(rows.state).numpy()
    checked = 0
    for i in range(0, len(rows), 7):
        d = deals[rows.deal[i]]
        real = np.empty(C.N_CARDS, dtype=int)
        real[:] = rows.target[i].numpy()[rows.net_card[i]]
        hidden = unseen[i][rows.net_card[i]]
        mine = rows.deal == rows.deal[i]
        plays = zip(rows.decision[mine], rows.seat[mine])
        later = {d["actions"][k] - 90: (seat - rows.seat[i]) % 4 for k, seat in plays if k >= rows.decision[i]}
        for card in np.flatnonzero(hidden):
            assert real[card] == later.get(card, 0)
            checked += 1
    assert checked > 3000


def test_c08_no_true_place_is_ruled_out(rows):
    ok = D.possible(rows.state).gather(-1, rows.target[..., None]).squeeze(-1)
    assert ok[D.unseen(rows.state)].all()


def test_c08_a_hidden_discard_is_no_tarok_no_king_and_not_the_declarers(rows):
    out = D.possible(rows.state)[:, :, 0]
    shown = rows.state[:, 432:486].sum(1) > 0
    declares = rows.state[:, 727] > 0
    assert shown.any() and not out[shown][:, :22].any() and not out[shown][:, list(C.KINGS)].any()
    assert not out[shown & declares].any()
    # The defence still finds discards among the other cards of the suits.
    assert out[shown & ~declares][:, 22:].any()
    # Under S14 b a tarok can be put down unseen.
    state = rows.state[shown & ~declares][:1].clone()
    state[:, 1365] = 1
    state[:, 1060:1222] = 0
    assert D.possible(state)[0, :22, 0].all()


def test_c08_the_rows_are_all_card_decisions_in_time(deals, rows):
    plays = sum(int(((d["actions"] >= 90) & (d["actions"] < 144)).sum()) for d in deals)
    assert len(rows) == plays == 32 * 48
    assert int(rows.group[-1]) + 1 == 32 * 4
    assert np.array_equal(np.bincount(rows.group), np.full(128, 12))
    first = rows.step == 0
    assert (rows.group.diff() == first[1:].int()).all()


def column(name):
    start = 0
    for fact, n in D.CARD_FACTS:
        if fact == name:
            return slice(start, start + n)
        start += n
    raise KeyError(name)


def test_c08_the_card_facts_are_the_facts_of_the_flat_form(rows):
    """Built again from the state and the tokens, one decision at a time and without the module's code."""
    facts = D.card_facts(rows.state, rows.tokens).numpy()
    assert facts.shape == (len(rows), C.N_CARDS, D.CARD_WIDTH)
    state, tokens = rows.state.numpy(), rows.tokens.numpy()
    single = {"own": 0, "talon shown": 432, "taken": 486, "own discard": 540, "discard shown": 594, "klop talon": 648, "unseen": 1222, "own highest": 1276}
    many = {"played by": 54, "on the table": 270, "cannot hold": 898, "holds": 1060}
    won_seen = 0
    for i in range(0, len(rows), 11):
        f = {name: facts[i][:, column(name)] for name, _ in D.CARD_FACTS}
        for name, start in single.items():
            assert np.array_equal(f[name][:, 0], state[i, start : start + 54]), name
        for name, start in many.items():
            for k in range(f[name].shape[1]):
                assert np.array_equal(f[name][:, k], state[i, start + 54 * k : start + 54 * (k + 1)]), name
        trick, position, talon = np.zeros((54, 12)), np.zeros((54, 4)), np.zeros((54, 6))
        plays, shown = [], 0
        for event, seat, t, p, _ in tokens[i][: int(rows.n_tokens[i])]:
            if 159 <= event < 213:
                trick[event - 159, t - 1] = position[event - 159, p - 1] = 1
                plays.append((event - 159, seat, t))
            elif 32 <= event < 86:
                talon[event - 32, shown] = 1
                shown += 1
        assert np.array_equal(f["trick"], trick) and np.array_equal(f["position"], position)
        assert np.array_equal(f["talon place"], talon)
        # One card won each finished trick, and each seat as many as block E2 says.
        won = [(seat, t) for card, seat, t in plays if f["won"][card, 0]]
        assert sorted(t for _, t in won) == list(range(1, len(plays) // 4 + 1))
        for seat in range(4):
            assert sum(s == seat for s, _ in won) == round(12 * float(state[i, 873 + seat]))
        won_seen += len(won)
        suit = np.zeros(54)
        king = np.zeros(54)
        for s in np.flatnonzero(state[i, 731:735]):
            suit[22 + 8 * s : 30 + 8 * s] = 1
            king[29 + 8 * s] = 1
        assert np.array_equal(f["called suit"][:, 0], suit) and np.array_equal(f["called king"][:, 0], king)
    assert won_seen > 300


def test_c08_the_seat_and_table_facts(rows):
    state = rows.state.numpy()
    seats = D.seat_facts(rows.state, rows.tokens).numpy()
    table = D.table_facts(rows.state).numpy()
    assert seats.shape[1:] == (4, D.SEAT_WIDTH) and table.shape[1] == D.TABLE_WIDTH
    for k, start in enumerate((723, 735, 743, 747, 751, 768, 772, 869, 873, 877, 1378)):
        assert np.array_equal(seats[:, :, k], state[:, start : start + 4])
    assert np.array_equal(seats[:, :, 11:24].reshape(-1, 52), state[:, 776:828])
    assert np.array_equal(seats[:, 1:, 24:29].reshape(-1, 15), state[:, 883:898]) and not seats[:, 0, 24:30].any()
    assert np.array_equal(seats[:, 1:, 29], state[:, 1343:1346])
    said = np.zeros((len(rows), 4, 11))
    for i, t in enumerate(rows.tokens.numpy()):
        for event, seat, *_ in t[: int(rows.n_tokens[i])]:
            if 146 <= event < 157:
                said[i, seat, event - 146] = 1
    assert np.array_equal(seats[:, :, 30:], said)
    assert said.any()
    wanted = [state[:, a : a + n] for a, n in ((702, 8), (710, 13), (727, 4), (731, 4), (739, 4), (755, 13), (828, 10), (838, 30), (868, 1), (881, 2), (1346, 19), (1365, 13), (1330, 13))]
    assert np.array_equal(table, np.concatenate(wanted, axis=1))


def test_c09_the_configs_differ_in_the_form_only():
    def same(cfg):
        cfg = copy.deepcopy(cfg)
        del cfg["run"]["form"]
        cfg.pop("network", None)
        cfg["check"].pop("trial_seconds_per_step", None)
        return cfg

    assert same(FORMS["cards"]) == same(FORMS["flat"]) == same(FORMS["rows"])
    assert all(cfg["run"]["form"] == form for form, cfg in FORMS.items())
    assert FORMS["cards"]["network"]["layers"] == FORMS["flat"]["network"]["layers"]
    a, b = (count_parameters(B.build(FORMS[form])) for form in ("cards", "flat"))
    # The embedding of the state's type and the heads are part of both.
    assert abs(a - b) / a < 0.05
    assert 500_000 < a < 800_000


def test_c09_every_form_learns_the_same_deals():
    a = B.deal_order(1000, 40, 64, 44)
    assert np.array_equal(a, B.deal_order(1000, 40, 64, 44)) and not np.array_equal(a, B.deal_order(1000, 40, 64, 45))
    passes = a.reshape(-1)
    assert np.array_equal(np.sort(passes[:1000]), np.arange(1000)) and np.array_equal(np.sort(passes[1000:2000]), np.arange(1000))
    learn = FORMS["cards"]["learn"]
    rates = [B.rate(learn, s, 1000) for s in range(1000)]
    assert max(rates) == pytest.approx(learn["lr"]) and rates[-1] == pytest.approx(learn["lr_end"])


def test_c09_the_unfitted_rows_are_the_released_network(rows, observer):
    net, _ = W.load_network(B.ROOT / FORMS["rows"]["run"]["model"])
    form = B.build(FORMS["rows"])
    assert sum(p.numel() for p in form.parameters() if p.requires_grad) == 257 * 216
    n = 24
    few = D.Rows(**{f: getattr(rows, f)[:n] for f in rows.__dataclass_fields__})
    with torch.no_grad():
        out = form(few)
        for i in range(0, n, 5):
            alone = net.forward_prefix(few.tokens[i : i + 1], few.n_tokens[i : i + 1], few.state[i : i + 1], torch.ones(1, C.N_ACTIONS, dtype=torch.bool))
            assert torch.allclose(out[i], alone.cards[0], atol=2e-4)


def test_c08_an_answer_reads_its_own_decision_only(rows):
    """The same answer for a decision alone and among the others of its deal."""
    n = 36
    many = D.Rows(**{f: getattr(rows, f)[:n] for f in rows.__dataclass_fields__})
    for form in ("cards", "flat"):
        torch.manual_seed(1)
        net = B.build(FORMS[form]).eval()
        with torch.no_grad():
            whole = net(many)
            for i in (0, 7, 23, 35):
                one = D.Rows(**{f: getattr(rows, f)[i : i + 1] for f in rows.__dataclass_fields__})
                one.group, one.step = torch.zeros(1, dtype=torch.long), torch.zeros(1, dtype=torch.long)
                assert torch.allclose(net(one)[0], whole[i], atol=1e-4), form


@pytest.mark.parametrize("form", B.FORMS)
def test_c09_a_short_run_learns_and_its_file_gives_the_same_answers(form, observer, deals, rows, tmp_path):
    cfg = on_the_fixture(form)
    summary = B.train(cfg, tmp_path / form, steps=12)
    assert summary["steps"] == 12 and summary["held"][-1]["step"] == 12
    net, back = B.load(tmp_path / form / "weights.safetensors")
    assert back["run"]["form"] == form and back["learn"]["steps"] == 12
    untrained = B.build(cfg).eval()
    if form == "rows":
        assert all(torch.equal(a, b) for a, b in zip(net.trunk.parameters(), untrained.trunk.parameters()))
    held = B.measure(net, observer, deals[:4], torch.device("cpu"), 4)
    assert held["bits"] == pytest.approx(summary["held"][-1]["bits"], abs=1e-5)
    # It has seen these deals, so it must beat what it was before the run.
    assert held["bits"] < B.measure(untrained, observer, deals[:4], torch.device("cpu"), 4)["bits"]

    path = tmp_path / "answers.bin"
    n = B.predict(net, observer, deals[:6], path, torch.device("cpu"), per_batch=4)
    data = path.read_bytes()
    assert data[:4] == B.PREDICTION_MAGIC and len(data) == 4 + n * B.PREDICTION_DTYPE.itemsize
    out = np.frombuffer(data[4:], dtype=B.PREDICTION_DTYPE)
    key = out["deal"].astype(int) * 256 + out["decision"]
    assert np.all(np.diff(key) > 0)
    agent = (deals["who"][rows.deal, rows.seat] == 0) & (deals["negative"][rows.deal] == 0) & (rows.legal >= 2) & (rows.deal < 6)
    assert n == agent.sum()
    with torch.no_grad():
        want = net(rows).numpy()
    for i in np.flatnonzero(agent)[::9]:
        k = np.flatnonzero((out["deal"] == rows.deal[i]) & (out["decision"] == rows.decision[i]))
        assert np.allclose(out["logits"][k[0]], want[i][rows.net_card[i]], atol=1e-4)
    B.predict(net, observer, deals[:6], path, torch.device("cpu"), per_batch=4, over=2.0)
    half = np.frombuffer(path.read_bytes()[4:], dtype=B.PREDICTION_DTYPE)
    assert np.allclose(half["logits"], out["logits"] / 2, atol=1e-6)


def test_c09_a_step_in_parts_is_the_whole_step(rows):
    parts = list(rows.parts(100))
    assert sum(len(p) for p in parts) == len(rows) and max(len(p) for p in parts) <= 100
    assert all(int(p.step[0]) == 0 and int(p.group[0]) == 0 for p in parts)
    for form in ("cards", "flat"):
        torch.manual_seed(1)
        net = B.build(FORMS[form])
        few = next(rows.parts(240))
        B.card_loss(net(few), few)[0].sum().backward()
        whole = [p.grad.clone() for p in net.parameters() if p.grad is not None]
        net.zero_grad(set_to_none=True)
        for part in few.parts(60):
            B.card_loss(net(part), part)[0].sum().backward()
        for a, b in zip(whole, [p.grad for p in net.parameters() if p.grad is not None], strict=True):
            assert torch.allclose(a, b, rtol=1e-3, atol=1e-2)


def test_the_loss_counts_unseen_cards_and_possible_places(rows):
    logits = torch.zeros(len(rows), C.N_CARDS, B.PLACES)
    nll, cards, even = B.card_loss(logits, rows)
    assert torch.allclose(nll, even, atol=1e-4)
    assert torch.equal(cards, rows.state[:, 1222:1276].sum(1).long())
    # A sure and right answer costs nothing.
    nll, _, _ = B.card_loss(torch.nn.functional.one_hot(rows.target, 4) * 50.0, rows)
    assert float(nll.max()) < 1e-3


def test_a_run_stops_when_a_number_is_lost(tmp_path):
    cfg = on_the_fixture("cards")
    cfg["learn"]["lr"] = float("inf")
    with pytest.raises(B.RunStopped, match="the loss is"):
        B.train(cfg, tmp_path, steps=6)


def test_a_stopped_run_goes_on_as_if_nothing_had_happened(tmp_path, monkeypatch):
    def config():
        cfg = on_the_fixture("cards")
        cfg["check"]["every"] = 4
        return cfg

    real, calls = B.measure, []

    def measure(*args):
        # So short a run is worse than an even guess at first; that stop is not the question here.
        return {**real(*args), "even_bits": 99.0}

    monkeypatch.setattr(B, "measure", measure)
    whole = B.train(config(), tmp_path / "whole", steps=12)

    def stopped(*args):
        calls.append(1)
        if len(calls) == 2:
            raise KeyboardInterrupt
        return measure(*args)

    monkeypatch.setattr(B, "measure", stopped)
    with pytest.raises(KeyboardInterrupt):
        B.train(config(), tmp_path / "cut", steps=12)
    monkeypatch.setattr(B, "measure", measure)
    with pytest.raises(FileExistsError):
        B.train(config(), tmp_path / "cut", steps=12)
    with pytest.raises(ValueError, match="another config"):
        B.train(config(), tmp_path / "cut", steps=16, resume=True)
    # A run from before the saved state has its weights only: it goes on with an empty optimiser.
    shutil.copytree(tmp_path / "cut", tmp_path / "old", ignore=shutil.ignore_patterns("lock"))
    (tmp_path / "old" / "state.pt").unlink()

    with B.only_one(tmp_path / "cut"), pytest.raises(RuntimeError, match="another run"):
        B.train(config(), tmp_path / "cut", steps=12, resume=True)
    # A run that a rule has stopped does not go on.
    shutil.copytree(tmp_path / "cut", tmp_path / "slow", ignore=shutil.ignore_patterns("lock"))
    state = torch.load(tmp_path / "slow" / "state.pt", weights_only=True)
    state["so_far"] = json.dumps({**json.loads(state["so_far"]), "spent": 1e9})
    state["config"] = json.dumps({**json.loads(state["config"]), "check": {**json.loads(state["config"])["check"], "trial_seconds_per_step": 1}})
    torch.save(state, tmp_path / "slow" / "state.pt")
    slow = config()
    slow["check"]["trial_seconds_per_step"] = 1
    with pytest.raises(B.RunStopped, match="s per step"):
        B.train(slow, tmp_path / "slow", steps=12, resume=True)

    on = B.train(config(), tmp_path / "cut", steps=12, resume=True)
    with pytest.raises(FileExistsError, match="finished"):
        B.train(config(), tmp_path / "cut", steps=12, resume=True)
    assert [m["step"] for m in on["held"]] == [4, 8, 12] and on["steps_timed"] == 12
    assert on["restarted_without_optimiser_at"] is None
    assert on["held"][-1]["bits"] == pytest.approx(whole["held"][-1]["bits"], abs=1e-4)
    old = B.train(config(), tmp_path / "old", steps=12, resume=True)
    assert old["restarted_without_optimiser_at"] == 4 and old["steps_timed"] == 8


def test_c21_a_run_goes_on_from_finished_weights_with_a_second_folder(observer, deals, tmp_path):
    cfg = on_the_fixture("cards")
    B.train(cfg, tmp_path / "first", steps=6)
    data = cfg["run"]["train"]
    more = copy.deepcopy(cfg)
    more["run"].update(train_deals=20, more=data, more_deals=8, start=tmp_path / "first" / "weights.safetensors", stranger=data)
    more["check"]["stranger_deals"] = 2
    both = B.training_deals(more["run"])
    assert np.array_equal(both, np.concatenate([deals[:20], deals[:8]]))
    more["run"]["start"] = str(more["run"]["start"])
    more["learn"].update(lr=0.0, lr_end=0.0, rows_per_pass=16)
    summary = B.train(more, tmp_path / "second", steps=1)
    # With no learning rate the weights are those it started from.
    first, _ = B.load(tmp_path / "first" / "weights.safetensors")
    second, _ = B.load(tmp_path / "second" / "weights.safetensors")
    assert all(torch.equal(a, b) for a, b in zip(first.parameters(), second.parameters(), strict=True))
    assert summary["train_deals"] == 28
    assert summary["held"][0]["stranger_bits"] == pytest.approx(B.measure(first, observer, deals[:2], torch.device("cpu"), 4)["bits"], abs=1e-6)


# ---- the forward pass in Rust (criterion 15) ----

GOLDEN = B.ROOT / "src" / "bots" / "tests" / "data" / "belief"


def test_c15_the_golden_answers_are_those_of_pytorch(observer, deals, tmp_path):
    """`src/bots/tests/belief_net.rs` compares the forward pass in Rust with `answers.bin`: the small
    network of `net.safetensors` on the first four deals. With TAROK_WRITE_GOLDEN=1 both files are
    written."""
    weights = GOLDEN / "net.safetensors"
    if os.environ.get("TAROK_WRITE_GOLDEN") == "1":
        cfg = copy.deepcopy(FORMS["cards"])
        cfg["network"] = {"width": 16, "layers": 2, "heads": 2, "feed_forward": 32}
        torch.manual_seed(44)
        B.save(B.build(cfg), cfg, GOLDEN, 0).replace(GOLDEN / "written")
        (GOLDEN / "written").replace(weights)
        B.predict(B.load(weights)[0], observer, deals[:4], GOLDEN / "answers.bin", torch.device("cpu"))
    packed = GOLDEN / "packed.safetensors"
    if os.environ.get("TAROK_WRITE_GOLDEN") in ("1", "packed"):
        B.main(["pack", str(weights), str(packed)])
        B.predict(B.load(packed)[0], observer, deals[:4], GOLDEN / "packed-answers.bin", torch.device("cpu"))
    for file, answers in ((weights, "answers.bin"), (packed, "packed-answers.bin")):
        path = tmp_path / answers
        assert B.predict(B.load(file)[0], observer, deals[:4], path, torch.device("cpu")) > 50
        ours, golden = (np.frombuffer(p.read_bytes()[4:], dtype=B.PREDICTION_DTYPE) for p in (path, GOLDEN / answers))
        assert np.array_equal(ours["deal"], golden["deal"]) and np.array_equal(ours["decision"], golden["decision"])
        assert np.abs(ours["logits"] - golden["logits"]).max() < 1e-4


def test_c15_a_packed_weight_is_off_by_half_a_step_at_most():
    x = np.random.default_rng(3).normal(size=(5, 40)).astype(np.float32)
    x[2] = 0
    packed = B.pack({"a.weight": x, "a.bias": x[0]})
    assert packed["a.weight"].dtype == np.int8 and np.abs(packed["a.weight"]).max() == 127
    assert np.array_equal(packed["a.bias"], x[0])
    back = B.unpack(packed)
    assert set(back) == {"a.weight", "a.bias"} and np.array_equal(back["a.weight"][2], x[2])
    assert (np.abs(back["a.weight"] - x) <= 0.501 * packed["a.weight.scale"][:, None]).all()
