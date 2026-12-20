"""Tests for spec 042: the network learns from the search.

Criterion 3 (Python reads a row into the same input and the same legal cards as the engine gives),
criterion 4 (three variants, one config each, the same labels and passes) and the soft target of
reading 2. The labels of 32 deals in `tests/data/s042-labels` were written by
`src/bots/src/bin/search_labels.rs` (base seed 4242900, a seed of no other measurement).

The name of each test starts with its criterion number. The tests that need `tarok_env` are
skipped where it is not built; with TAROK_REQUIRE_ENV=1 (set in CI) that is a failure.
"""

import dataclasses
import os
import tomllib
from pathlib import Path

import numpy as np
import pytest
import torch

from tarok_train import contract as C
from tarok_train import search_learn as S
from tarok_train import weights as W

ROOT = Path(__file__).resolve().parents[3]
FIXTURE = Path(__file__).resolve().parent / "data" / "s042-labels"
MODEL = ROOT / "models" / "tarok-c4" / "model.safetensors"
CONFIGS = ROOT / "src" / "train" / "configs" / "search-learn"


def env():
    if os.environ.get("TAROK_REQUIRE_ENV") == "1":
        import tarok_env
    else:
        tarok_env = pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")
    if not hasattr(tarok_env, "Observer"):
        pytest.skip("tarok_env is older than spec 042")
    return tarok_env


@pytest.fixture(scope="module")
def labels():
    return S.read_labels(FIXTURE)


def small_run(cfg):
    """The config on the fixtures, on the processor."""
    data = FIXTURE.relative_to(ROOT).as_posix()
    cfg["run"].update(train_labels=data, held_labels=data, device="cpu")
    for name, x in cfg["extra"].items():
        x.update(train_labels=f"{data}-{name}", held_labels=f"{data}-{name}")
    cfg["learn"]["deals_per_batch"] = 2
    return cfg


@pytest.fixture(scope="module")
def observed(labels):
    observer = env().Observer(MODEL.read_bytes(), home_suits=True)
    picks = np.arange(len(labels))
    return observer, picks, S.observe(observer, labels, picks)


def test_the_file_form(labels):
    assert S.DEAL_DTYPE.itemsize == 224 and S.ROW_DTYPE.itemsize == 120
    assert len(labels) == 32
    assert len(labels.rows) >= 1000
    rows = labels.rows
    assert np.all(rows["n"] >= 2) and np.all(rows["n"] <= S.MAX_LEGAL)
    legal = np.arange(S.MAX_LEGAL)[None, :] < rows["n"][:, None]
    assert np.all(np.where(legal, rows["slots"] != S.NO_SLOT, rows["slots"] == S.NO_SLOT))
    assert np.allclose(np.where(legal, rows["probs"], 0).sum(1), 1.0, atol=1e-5)
    # About one card in four is the network's own draw (reading 1).
    assert 0.15 < rows["own"].mean() < 0.35
    # A row of the points rule names one of its legal cards.
    rule = rows["points"] != S.NO_SLOT
    assert rule.any()
    assert np.all((rows["slots"][rule] == rows["points"][rule, None]).any(1))


def test_c03_python_reads_the_engine_input_and_legal_cards(labels, observed):
    """On every labelled position (over 1,000): the legal cards of the row are the legal card
    slots of the input's mask, and `tarok-c4` in Python reads the input to the probabilities the
    engine's network gave when the row was made."""
    _, picks, obs = observed
    batch = S.make_batch(obs, labels, picks, 5.0, "cpu")
    rows = labels.rows
    start = np.concatenate([[0], np.cumsum(np.bincount(obs["deal"], minlength=len(picks)))])
    owner = np.repeat(np.arange(len(picks)), labels.row_start[1:] - labels.row_start[:-1])
    at = start[owner] + rows["decision"]
    assert len(at) >= 1000
    to_net, mask = obs["to_net"], obs["mask"]
    card_slots = np.arange(C.ACTION_GROUPS["PLAY"][0], C.ACTION_GROUPS["PLAY"][0] + C.N_CARDS)
    for i, r in zip(at, rows):
        want = sorted(int(to_net[i, s]) for s in r["slots"][: r["n"]])
        got = sorted(int(to_net[i, s]) for s in card_slots if mask[i, to_net[i, s]])
        assert want == got, (i, want, got)
        assert sorted(np.flatnonzero(mask[i])) == want

    net, _ = W.load_network(MODEL)
    with torch.no_grad():
        out = net.forward_deals(batch.tokens, batch.points, batch.state, batch.mask)
    p = torch.softmax(out.logits, -1)
    card = (batch.card & batch.valid).numpy()
    # The network's probability of each labelled card, from the batch's target positions.
    got, want = [], []
    flat_target_probs = {}
    for k, (i, r) in enumerate(zip(at, rows)):
        flat_target_probs[int(i)] = {int(to_net[i, s]): float(q) for s, q in zip(r["slots"][: r["n"]], r["probs"][: r["n"]])}
    # Map each decision of the batch back to its observation row.
    deal, seat, decision = obs["deal"], obs["seat"].astype(np.int64), obs["decision"]
    reordered = np.any(obs["places"] != np.arange(4)[None, :], axis=1)
    key = (deal * 4 + seat) * 2 + reordered
    order = np.lexsort((decision, key))
    new = np.ones(len(order), dtype=bool)
    new[1:] = key[order][1:] != key[order][:-1]
    group = np.cumsum(new) - 1
    position = np.arange(len(order)) - np.flatnonzero(new)[group]
    for row_index, g, s in zip(order, group, position):
        if row_index in flat_target_probs:
            assert card[g, s]
            for slot, q in flat_target_probs[row_index].items():
                got.append(float(p[g, s, slot]))
                want.append(q)
    assert len(want) >= 2000
    assert np.max(np.abs(np.array(got) - np.array(want))) < 2e-3


def test_c03_each_sequence_extends_the_one_before(observed):
    """Within a seat's sequence of one suit order, a decision's tokens start with every earlier
    decision's: so one pass of the transformer reads them all."""
    _, _, obs = observed
    deal, seat, decision = obs["deal"], obs["seat"].astype(np.int64), obs["decision"]
    reordered = np.any(obs["places"] != np.arange(4)[None, :], axis=1)
    key = (deal * 4 + seat) * 2 + reordered
    tokens, n = obs["tokens"], obs["n_tokens"]
    checked = 0
    for k in np.unique(key):
        idx = np.flatnonzero(key == k)
        idx = idx[np.argsort(decision[idx])]
        last = idx[-1]
        for i in idx[:-1]:
            assert n[i] <= n[last]
            assert np.array_equal(tokens[i, : n[i]], tokens[last, : n[i]])
            checked += 1
    assert checked > 1000
    # The called suit is read as pik: after a call of another suit the order is not the identity.
    assert reordered.any()


def test_reading2_the_soft_target():
    means = np.array([[0.0, 10.0, -5.0] + [0] * 9], dtype=np.float32)
    probs = np.array([[0.5, 0.25, 0.25] + [0] * 9], dtype=np.float32)
    n = np.array([3])
    for t in (2.0, 5.0, 10.0):
        w = S.soft_shares(means, probs, n, t)[0]
        assert np.isclose(w.sum(), 1.0) and np.all(w[3:] == 0)
        expect = probs[0, :3] * np.exp(means[0, :3] / t)
        assert np.allclose(w[:3], expect / expect.sum())
    # A larger t stays nearer the network's shares.
    assert S.soft_shares(means, probs, n, 10.0)[0, 0] > S.soft_shares(means, probs, n, 2.0)[0, 0]


def test_reading2_the_points_rule_gets_the_whole_share(labels, observed):
    _, picks, obs = observed
    batch = S.make_batch(obs, labels, picks, 5.0, "cpu")
    rule = (batch.rule & batch.card & batch.valid).numpy()
    assert rule.any()
    assert int(rule.sum()) == int((labels.rows["points"] != S.NO_SLOT).sum())
    target = batch.target.numpy()
    assert np.allclose(target[rule].max(-1), 1.0)
    card = (batch.card & batch.valid).numpy()
    assert np.allclose(target[card].sum(-1), 1.0, atol=1e-5)
    # Held decisions: before the card play, not the king call, never labelled.
    held = (batch.held & batch.valid).numpy()
    assert held.any() and not (held & card).any()
    assert not (held & batch.king.numpy()).any()


def test_reading2_where_the_search_overrides_the_rule_its_card_gets_the_share(labels, observed):
    """The card the agent plays, not the rule's; "against the rule" still compares with the rule's."""
    _, picks, obs = observed
    rows = labels.rows.copy()
    k = int(np.flatnonzero((rows["points"] != S.NO_SLOT) & (rows["own"] == 0))[0])
    other = next(int(s) for s in rows["slots"][k][: rows["n"][k]] if s != rows["points"][k])
    rows["played"][k] = other
    changed = S.Labels(deals=labels.deals, rows=rows, row_start=labels.row_start)
    a = S.make_batch(obs, labels, picks, 5.0, "cpu")
    b = S.make_batch(obs, changed, picks, 5.0, "cpu")
    differs = (a.target != b.target).any(-1)
    assert int(differs.sum()) == 1
    at = int(np.flatnonzero((obs["deal"] == rows["deal"][k]) & (obs["decision"] == rows["decision"][k]))[0])
    assert int(b.target[differs][0].argmax()) == int(obs["to_net"][at, other])
    assert int(b.rule_card[differs][0]) == int(obs["to_net"][at, rows["points"][k]])
    assert torch.equal(a.rule_card, b.rule_card)


def test_c02_a_folder_with_a_gap_or_too_few_deals_is_refused(tmp_path):
    part = (FIXTURE / "part-0000000.bin").read_bytes()
    (tmp_path / "part-0000000.bin").write_bytes(part)
    assert len(S.read_labels(tmp_path, 32)) == 32
    with pytest.raises(ValueError, match="32 deals, the config says 33"):
        S.read_labels(tmp_path, 33)
    (tmp_path / "part-0000064.bin").write_bytes(part)
    with pytest.raises(ValueError, match="without a gap"):  # the same deals twice
        S.read_labels(tmp_path)


def test_c02_a_gap_between_the_deals_is_refused(tmp_path, monkeypatch):
    part = (FIXTURE / "part-0000000.bin").read_bytes()
    for name in ("part-0000000.bin", "part-0000064.bin"):
        (tmp_path / name).write_bytes(part)
    read = S.read_part

    def shifted(path):
        deals, rows = read(path)
        if Path(path).name == "part-0000064.bin":
            deals, rows = deals.copy(), rows.copy()
            deals["index"] += 64
            rows["deal"] += 64
        return deals, rows

    monkeypatch.setattr(S, "read_part", shifted)
    with pytest.raises(ValueError, match="without a gap"):
        S.read_labels(tmp_path)


def test_reading2_after_the_networks_own_draw_the_rules_card_stands_in(labels, observed):
    """The file does not hold the search's card there, so neither the drawn card nor a blend of
    the means is the target."""
    _, picks, obs = observed
    batch = S.make_batch(obs, labels, picks, 5.0, "cpu")
    rows = labels.rows
    ks = np.flatnonzero((rows["points"] != S.NO_SLOT) & (rows["own"] == 1) & (rows["played"] != rows["points"]))
    assert len(ks) > 0
    spot = batch.rule & batch.card & batch.valid
    got = batch.target[spot].gather(-1, batch.rule_card[spot][:, None])
    want = ((rows["points"] != S.NO_SLOT) & ((rows["own"] == 1) | (rows["played"] == rows["points"]))).sum()
    assert int((got == 1.0).sum()) == int(want)


def test_the_run_stops_when_a_check_fails(tmp_path, monkeypatch):
    good = {"cross_entropy": {"variant": 0.50, "tarok-c4": 0.55}, "held_same_share": 0.981}
    S.check_measure(good)
    with pytest.raises(S.RunStopped, match="not below"):
        S.check_measure({**good, "cross_entropy": {"variant": 0.55, "tarok-c4": 0.55}})
    with pytest.raises(S.RunStopped, match="stayed the same"):
        S.check_measure({**good, "held_same_share": 0.979})
    env()
    cfg = small_run(S.load_config(CONFIGS / "s042-one.toml"))
    cfg["eval"].update(every=0, deals=2)
    plain = S.total_loss
    monkeypatch.setattr(S, "total_loss", lambda terms, w: plain(terms, w) * float("nan"))
    with pytest.raises(S.RunStopped, match="step 1"):
        S.run(cfg, ROOT, tmp_path / "run", steps=2, partial=True)
    assert not (tmp_path / "run" / "checkpoint.pt").exists()


def test_d338_a_folder_of_another_contract_is_refused(tmp_path):
    env()
    cfg = small_run(S.load_config(CONFIGS / "s042-one.toml"))
    cfg["extra"]["klop"]["train_labels"] = cfg["extra"]["berac"]["train_labels"]
    with pytest.raises(ValueError, match="not every deal is a klop deal"):
        S.run(cfg, ROOT, tmp_path / "run", steps=1, partial=True)


def test_d338_klop_and_berac_are_learned_with_the_rest(labels):
    """Joined folders keep every row at its decision; in a set berač only the declarer has a
    target, and the defenders' free cards are held at `tarok-c4`."""
    klop, berac = (S.read_labels(Path(f"{FIXTURE}-{name}")) for name in ("klop", "berac"))
    assert set(klop.deals["contract"]) == {1} and set(berac.deals["contract"]) <= {2, 3, 4, 5}
    # The declarer sits in every place from the dealer.
    assert len({(int(d["contract"]) - 2 - int(d["dealer"])) % 4 for d in berac.deals}) == 4
    joined = S.join_labels([labels, klop, berac])
    assert len(joined) == len(labels) + len(klop) + len(berac)
    assert np.array_equal(joined.deals["index"], np.arange(len(joined)))
    assert np.array_equal(joined.deals["index"][np.searchsorted(joined.row_start, np.arange(len(joined.rows)), "right") - 1], joined.rows["deal"])
    observer = env().Observer(MODEL.read_bytes(), home_suits=True)
    ref, _ = W.load_network(MODEL)
    for name, part, first in (("klop", klop, len(labels)), ("berac", berac, len(labels) + len(klop))):
        picks = np.arange(first, first + len(part))
        batch = S.make_batch(S.observe(observer, joined, picks), joined, picks, 5.0, "cpu")
        card, held = batch.card & batch.valid, batch.held & batch.valid
        play = batch.state[..., S.PLAY] > 0.5
        assert int(card.sum()) == len(part.rows)
        assert not (card & held).any()
        free = play & batch.valid & (batch.mask.sum(-1) >= 2)
        if name == "klop":
            assert torch.equal(card, free) and not (held & play).any()
        else:
            assert not (card & batch.defence).any()
            assert torch.equal(held & play, free & batch.defence) and (held & play).any()
            assert torch.equal(card, free & ~batch.defence)
        # The engine's network and Python's read the replayed set deal alike.
        with torch.no_grad():
            p = torch.softmax(ref.forward_deals(batch.tokens, batch.points, batch.state, batch.mask).logits, -1)
        again = S.make_batch(S.observe(observer, part, np.arange(len(part))), part, np.arange(len(part)), 1e9, "cpu")
        soft = again.card & again.valid & ~again.rule
        assert torch.allclose(again.target[soft], p[soft], atol=2e-3)
        m = S.measure("one", S.build_variant("one", ref), ref, observer, part, np.arange(len(part)), 5.0, "cpu", 4)
        assert "play" not in m["held_by_phase"]


def test_c06_the_final_measure_has_over_20000_held_decisions(labels, observed):
    """Criterion 6 asks for 20,000; t is picked on deals the final measure does not use."""
    cfg = S.load_config(CONFIGS / "s042-one.toml")
    final, pick = S.eval_deals(cfg["labels"]["held_deals"], cfg["eval"])
    assert len(np.intersect1d(final, pick)) == 0 and len(pick) == 2000
    obs = observed[2]
    held = (obs["state"][:, S.PLAY] < 0.5) & ~obs["king_call"]
    assert held.sum() / len(labels) * len(final) > 20_000
    ref, _ = W.load_network(MODEL)
    nets = S.build_variant("one", ref)
    m = S.measure("one", nets, ref, observed[0], labels, np.arange(4), 5.0, "cpu", 4)
    assert m["held_same_share"] == 1.0
    assert sum(p["decisions"] for p in m["held_by_phase"].values()) == m["held_decisions"]
    assert {"bidding", "announcements"} <= set(m["held_by_phase"]) and "play" not in m["held_by_phase"]


@pytest.mark.parametrize("variant", S.VARIANTS)
def test_reading4_each_variant_learns(labels, observed, variant):
    """One step of each variant on the fixture: the losses are finite, and the defence net or head
    gets a gradient only from the cards it plays."""
    observer, picks, _ = observed
    picks = picks[:8]
    batch = S.make_batch(S.observe(observer, labels, picks), labels, picks, 5.0, "cpu")
    ref, _ = W.load_network(MODEL)
    nets = S.build_variant(variant, ref)
    with torch.no_grad():
        ref_out = ref.forward_deals(batch.tokens, batch.points, batch.state, batch.mask)
    terms = S.losses(variant, nets, ref_out, batch)
    logits = S.variant_logits(variant, nets, batch)
    # At the start every variant is tarok-c4: the holds are zero.
    assert float(terms["held"]) < 1e-6 and float(terms["aux"]) < 1e-6
    assert torch.allclose(torch.softmax(logits, -1), torch.softmax(ref_out.logits, -1), atol=1e-5)
    loss = S.total_loss(terms, {"held_weight": 1.0, "aux_weight": 1.0})
    assert torch.isfinite(loss)
    loss.backward()
    if variant != "one":
        # Without a card in defence the defence net or head learns nothing.
        nets.zero_grad(set_to_none=True)
        alone = dataclasses.replace(batch, defence=torch.zeros_like(batch.defence))
        S.total_loss(S.losses(variant, nets, ref_out, alone), {"held_weight": 1.0, "aux_weight": 1.0}).backward()
        before = {id(p) for p in (nets["defence"].parameters() if variant == "two-networks" else nets["main"].defence.parameters())}
        own = [p for p in nets.parameters() if id(p) in before]
        assert own and all(p.grad is None or float(p.grad.abs().max()) == 0.0 for p in own)
    exported = S.exported_networks(variant, nets)
    assert set(exported) == ({"main"} if variant == "one" else {"main", "defence"})


@pytest.mark.parametrize("variant", S.VARIANTS)
def test_backward_one_network_after_the_other_gives_the_same_gradients(labels, observed, variant):
    """The two networks do not fit the card together, so each pass goes backward on its own."""
    observer, picks, _ = observed
    picks = picks[:4]
    batch = S.make_batch(S.observe(observer, labels, picks), labels, picks, 5.0, "cpu")
    ref, _ = W.load_network(MODEL)
    nets = S.build_variant(variant, ref)
    torch.manual_seed(1)
    with torch.no_grad():
        for p in nets.parameters():  # away from tarok-c4, so every term counts
            p.add_(0.01 * torch.randn_like(p))
        ref_out = ref.forward_deals(batch.tokens, batch.points, batch.state, batch.mask)
    weights = {"held_weight": 1.0, "aux_weight": 1.0}
    joint = S.losses(variant, nets, ref_out, batch)
    S.total_loss(joint, weights).backward()
    whole = {n: p.grad.clone() for n, p in nets.named_parameters() if p.grad is not None}
    nets.zero_grad(set_to_none=True)
    split = S.losses(variant, nets, ref_out, batch, weights)
    for k in joint:
        assert float(joint[k]) > 0 and float(split[k]) == pytest.approx(float(joint[k]), rel=1e-5)
    parts = {n: p.grad for n, p in nets.named_parameters() if p.grad is not None}
    assert set(parts) == set(whole)
    for n, g in whole.items():
        assert torch.allclose(parts[n], g, atol=1e-6), n
    # The card and held terms are the plain means over the logits the variant plays by.
    with torch.no_grad():
        logp = S.masked_log_softmax(S.variant_logits(variant, nets, batch))
        card = -(batch.target * logp).sum(-1)[batch.card & batch.valid].mean()
        ref_p = torch.softmax(ref_out.logits, -1)
        held = (ref_p * (S.masked_log_softmax(ref_out.logits) - logp)).sum(-1)[batch.held & batch.valid].mean()
    assert float(card) == pytest.approx(float(joint["card"]), rel=1e-5)
    assert float(held) == pytest.approx(float(joint["held"]), rel=1e-5)


def test_c04_three_configs_same_labels_and_passes():
    cfgs = {v: S.load_config(CONFIGS / f"s042-{v}.toml") for v in S.VARIANTS}
    assert {c["run"]["variant"] for c in cfgs.values()} == set(S.VARIANTS)
    for key in ("train_labels", "held_labels", "seed", "model"):
        assert len({c["run"][key] for c in cfgs.values()}) == 1, key
    learn = [{k: v for k, v in c["learn"].items()} for c in cfgs.values()]
    assert all(x == learn[0] for x in learn)
    # The same deals at every step.
    a = S.deal_order(1000, 62, 16, cfgs["one"]["run"]["seed"])
    b = S.deal_order(1000, 62, 16, cfgs["two-networks"]["run"]["seed"])
    assert np.array_equal(a, b)
    assert len(np.unique(a.ravel())) == 992  # one pass sees every deal at most once


def test_c02_the_label_seeds_are_new():
    cfg = S.load_config(CONFIGS / "s042-one.toml")
    text = cfg["run"]
    assert text["train_labels"].endswith("train") and text["held_labels"].endswith("held")
    with open(CONFIGS / "s042-one.toml", "rb") as handle:
        raw = tomllib.load(handle)
    assert raw["labels"]["train_base_seed"] == 4242001 and raw["labels"]["held_base_seed"] == 4242002
    assert raw["labels"]["train_deals"] == 200_000 and raw["labels"]["held_deals"] == 10_000
    extra = raw["extra"]
    seeds = [4242001, 4242002] + [x[k] for x in extra.values() for k in ("train_base_seed", "held_base_seed")]
    assert len(set(seeds)) == 6
    # Three passes over all the training deals (D338).
    deals = raw["labels"]["train_deals"] + sum(x["train_deals"] for x in extra.values())
    assert raw["learn"]["steps"] * raw["learn"]["deals_per_batch"] == 3 * deals


@pytest.mark.parametrize("variant", S.VARIANTS)
def test_a_short_run_writes_weights_the_engine_reads(tmp_path, monkeypatch, variant):
    """Two steps on the processor, from the labels to the weight files."""
    monkeypatch.setattr(S, "check_measure", lambda m: None)  # two deals say nothing about the limits
    tarok_env = env()
    cfg = small_run(S.load_config(CONFIGS / f"s042-{variant}.toml"))
    cfg["eval"].update(every=1, deals=2)
    summary = S.run(cfg, ROOT, tmp_path / "run", steps=2, partial=True)
    assert summary["steps"] == 2 and summary["measure"]["card_rows"] > 0
    assert all(summary["measure"]["set_contracts"][k]["card_rows"] > 0 for k in ("klop", "berac"))
    assert set(summary["weights"]) == ({"main"} if variant == "one" else {"main", "defence"})
    for written in summary["weights"].values():
        tarok_env.Observer(Path(written["path"]).read_bytes())
        net, meta = W.load_network(written["path"])
        assert meta["trained_rules"] and "measured_rules" not in meta
        assert meta["updates"] == "2"


def search_learn_checkpoint(path, variant="one"):
    """What the run leaves behind, with the weights of the base."""
    nets = S.build_variant(variant, W.load_network(MODEL)[0])
    cfg = S.load_config(CONFIGS / f"s042-{variant}.toml")
    torch.save({"variant": variant, "state": nets.state_dict(), "config": cfg, "steps": 7}, path)
    return nets


def test_d341_a_checkpoint_of_the_run_is_exported_as_a_release(tmp_path):
    from tarok_train import export as E
    from tarok_train import rules as R

    nets = search_learn_checkpoint(tmp_path / "checkpoint.pt")
    out = tmp_path / "release"
    assert E.main(["--checkpoint", str(tmp_path / "checkpoint.pt"), "--out", str(out), "--no-golden", "--measured", "S14b", "S40b"]) == 0
    tensors, meta = W.read(out / "model.safetensors")
    _, base = W.read(MODEL)
    for name, value in nets["main"].state_dict().items():
        assert np.array_equal(tensors[name], value.numpy().astype(np.float16)), name
    assert meta["updates"] == "7"
    assert meta["checkpoint_sha256"] == S.sha256(tmp_path / "checkpoint.pt")
    for key in ("kind", "width", "layers", "heads", "feed_forward", "engine_version", "encoding_version"):
        assert meta[key] == base[key], key
    assert R.from_text(meta["trained_rules"]) == R.from_text(base["trained_rules"])
    # What was measured of the base does not count for the new network: only what the release names.
    expected = R.merged(R.rules_before_s41(), {"S14": ["b"], "S40": ["b"]})
    assert R.from_text(meta["measured_rules"]) == expected


def test_d341_a_run_with_a_network_for_the_defence_is_not_exported_as_one(tmp_path, capsys):
    from tarok_train import export as E

    search_learn_checkpoint(tmp_path / "checkpoint.pt", "two-networks")
    assert E.main(["--checkpoint", str(tmp_path / "checkpoint.pt"), "--out", str(tmp_path / "release"), "--no-golden"]) == 2
    assert "two-networks" in capsys.readouterr().out
    assert not (tmp_path / "release").exists()
