"""Spec 037 part 1 (odprti berač and barvni valat), the Python side.

Criterion 3: the binding passes the switch in the rules dict, and whole deals of both
contracts go through `play_deal`, `record_json` and `replay_record`. Criterion 4: the
trainer's `switch_share`, its logs, and the training signals of both contracts checked on
1,000 deals of each. Criterion 5: `rule_inputs.py --new-actions` (reading 2).

Criterion 8, E8: `tools/eval_ladder.py` runs a match with the switch on
through spec 036's `--rules` flag, and its paired table per contract lists
both new contracts. The match needs the arena binary built
(`cargo build --release` in src/bots); without it the test is skipped.
"""

from __future__ import annotations

import copy
import json
import math
import os
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))

import eval_ladder as EL  # noqa: E402


def test_c8_the_switch_has_its_own_rules_tag():
    assert EL.rules_tag("S6=a") == "-rules-S6a"
    assert EL.rules_tag("default") == ""


@pytest.mark.skipif(not EL.ARENA.exists(), reason="the arena binary is not built")
def test_c8_e8_lists_both_contracts_with_the_switch_on(tmp_path):
    out = tmp_path / "match"
    opp = EL.Opponent("random", 37_008)
    args = EL.arena_args(Path("unused"), opp, out, deals=400, rules="S6=a")
    # A is rule-v0 here, not a net: no model needed.
    i = args.index("--a")
    args[i + 1:i + 6] = ["rule-v0"]
    assert "--rules" in args and args[args.index("--rules") + 1] == "S6=a"
    subprocess.run(args, check=True, capture_output=True)
    # The arena writes <out>.json and <out>-deals.json, as eval_ladder reads.
    table = EL.paired_from_file(out.with_name(out.name + "-deals.json"))
    named = {r["contract"] for side in ("as_a", "as_b") for r in table[side]}
    assert {"odprti berac", "barvni valat"} <= named, named
    # The new contracts sit in the engine's order, before valat.
    rows = [r["contract"] for r in table["as_b"]]
    known = [c for c in rows if c in EL.ORDER]
    assert known == sorted(known, key=EL.ORDER.index)


# ---- criteria 3 to 5 need the binding ----

if os.environ.get("TAROK_REQUIRE_ENV") == "1":
    import tarok_env
else:
    tarok_env = pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")

import torch  # noqa: E402

from tarok_train import contract as C  # noqa: E402
from tarok_train import env as engine_env  # noqa: E402
from tarok_train import ppo, rule_inputs, train  # noqa: E402
from tarok_train import rules as R  # noqa: E402
from tarok_train.model import TransformerNet, build_critic, build_network  # noqa: E402

SWITCH = {"default_share": 0.0, "play_share": 0.0, "toggles": [], "switch_share": 1.0}
ODPRTI, BARVNI = C.BIDS.index("odprti berac") - 1, C.BIDS.index("barvni valat") - 1  # ladder 9, 10
CONFIGS = Path(__file__).resolve().parents[1] / "configs"
CPU = torch.device("cpu")


def steer(mask: np.ndarray, rng: np.random.Generator) -> np.ndarray:
    """Random legal actions pushed toward the two contracts: the first solo bid mostly stands,
    odprti berač is bid now and then, and a declarer who may raise mostly does."""
    n = len(mask)
    action = engine_env._random_legal(mask, rng)
    solo = mask[:, 5:8]
    pick = 5 + np.argmax(solo * rng.random(solo.shape), axis=1)
    action = np.where(mask[:, 0] & ~solo.any(axis=1) & (rng.random(n) < 0.9), 0, action)
    action = np.where(solo.any(axis=1) & (rng.random(n) < 0.7), pick, action)
    action = np.where(mask[:, 10] & (rng.random(n) < 0.05), 10, action)
    return np.where(mask[:, 89] & (rng.random(n) < 0.8), 89, action)


# ---- criterion 3: the binding ----


def test_c3_the_plan_dict_carries_the_switch():
    tables = tarok_env.Tables(64, 5, 1, SWITCH)
    assert tables.rules_plan == SWITCH
    assert all("S6=a" in tables.rules(t) for t in range(64))
    # An old dict without the key reads as 0: the switch is never drawn.
    old = tarok_env.Tables(64, 5, 1, {"default_share": 0.0, "play_share": 0.0, "toggles": ["S25"]})
    assert old.rules_plan["switch_share"] == 0.0
    assert all("S6=b" in old.rules(t) for t in range(64))
    for bad in (-0.1, 1.5):
        with pytest.raises(ValueError, match="switch_share"):
            tarok_env.Tables(4, 1, 1, dict(SWITCH, switch_share=bad))


def test_c3_the_state_keeps_the_switch_plan():
    env = engine_env.EngineEnv(12, 31, 2, rules=dict(SWITCH, default_share=0.5))
    env.run_random(2000, 3)
    state = env.get_state()
    assert state["rules_plan"]["switch_share"] == 1.0
    other = engine_env.EngineEnv(12, 31, 1, rules=dict(SWITCH, default_share=0.5))
    other.set_state(state)
    assert [other.rules(t) for t in range(12)] == [env.rules(t) for t in range(12)]
    assert np.array_equal(other.observe()["state"], env.observe()["state"])
    with pytest.raises(ValueError, match="rules plan"):
        engine_env.EngineEnv(12, 31, 1, rules=dict(SWITCH, default_share=0.5, switch_share=0.5)).set_state(state)
    # A state saved before spec 037 has no switch_share: it fits a plan with 0.
    plain = {"default_share": 0.5, "play_share": 0.5, "toggles": ["S25"]}
    env = engine_env.EngineEnv(6, 8, 1, rules=plain)
    env.run_random(500, 1)
    state = env.get_state()
    del state["rules_plan"]["switch_share"]
    engine_env.EngineEnv(6, 8, 1, rules=dict(plain, switch_share=0.0)).set_state(state)


def is_odprti_berac(entries) -> bool:
    """The entries of an odprti berač deal without radelci: the declarer's 90 times the kontra,
    the others 0. No other contract's value has the odd factor 45."""
    nonzero = [abs(e) for e in entries if e]
    return len(nonzero) == 1 and nonzero[0] in {90 * 2**k for k in range(5)}


def deal_with(slot: int) -> tuple:
    """A deal under S6=a whose slots hold `slot`: (seed, dealer, choices, slots, entries).

    Random choices bid odprti berač now and then; the deal counts when odprti berač is
    played, not overbid. The raise is the first action of the
    announcements after a solo exchange; it is found by trying each choice at the first
    action after the last discard."""
    rng = np.random.default_rng(37)
    for seed in range(5000):
        choices = [int(c) for c in rng.integers(0, 1 << 30, size=400)]
        entries, _, slots = tarok_env.play_deal(seed, seed % 4, choices, rules="S6=a")
        if slot == 10 and slot in slots and is_odprti_berac(entries):
            return seed, seed % 4, choices, slots, entries
        if slot != 89:
            continue
        after = [k for k in range(1, len(slots)) if 23 <= slots[k - 1] <= 76 and not 23 <= slots[k] <= 76]
        for k in after[:1]:
            for pick in range(24):
                tried = choices[:k] + [pick] + choices[k + 1 :]
                entries, _, slots = tarok_env.play_deal(seed, seed % 4, tried, rules="S6=a")
                if slots[k] == 89:
                    return seed, seed % 4, tried, slots, entries
    raise AssertionError(f"no deal with slot {slot}")


@pytest.mark.parametrize("slot, contract", [(10, "odprti berac"), (89, "barvni valat")])
def test_c3_a_whole_deal_of_each_contract_plays_records_and_replays(slot, contract):
    seed, dealer, choices, slots, entries = deal_with(slot)
    record = tarok_env.record_json(seed, dealer, slots, rules="S6=a")
    assert json.loads(record)["entries"] == entries
    if contract == "barvni valat":  # the raise always makes barvni valat: 125 times the kontra
        assert sorted(abs(e) for e in entries)[:3] == [0, 0, 0]
        assert max(abs(e) for e in entries) in {125 * 2**k for k in range(5)}
    assert tarok_env.replay_record(record) == entries
    assert tarok_env.replay_record(record, rules="S6=a") == entries
    with pytest.raises(ValueError, match="played under"):
        tarok_env.replay_record(record, rules="default")
    # Under the Default the same choices never reach the slot: it is not legal.
    assert slot not in tarok_env.play_deal(seed, dealer, choices)[2]
    with pytest.raises(ValueError, match="not a legal action"):
        tarok_env.record_json(seed, dealer, slots)


# ---- criterion 4: the trainer ----


def test_c4_every_config_has_switch_share_zero_and_later_keys_too():
    assert train.LATER_KEYS[("rules", "switch_share")] == 0.0
    paths = sorted(CONFIGS.glob("*.toml"))
    assert len(paths) >= 29
    for path in paths:
        # Part 4's check run is the one that draws the switch.
        want = 0.5 if path.name == "contracts-check.toml" else 0.0
        assert train.load_config(path)["rules"]["switch_share"] == want, path.name
    old = train.load_config(CONFIGS / "smoke-a-ci.toml")
    del old["rules"]["switch_share"]
    assert train.with_later_keys(old)["rules"]["switch_share"] == 0.0


def ci_cfg(rules, **overrides):
    cfg = train.load_config(CONFIGS / "smoke-a-ci.toml")
    cfg["rules"] = copy.deepcopy(rules)
    for dotted, value in overrides.items():
        section, key = dotted.split(".")
        cfg[section][key] = value
    train.validate_config(cfg)
    return cfg


@pytest.mark.parametrize("share", [-0.5, 1.5])
def test_c4_switch_share_out_of_range_is_refused(share):
    with pytest.raises(train.ConfigError, match="switch_share"):
        ci_cfg(dict(SWITCH, switch_share=share))
    with pytest.raises(train.ConfigError, match="switch_share"):
        ci_cfg({"default_share": 0.5, "play_share": 0.0, "toggles": ["S6"], "switch_share": 0.0})


def test_c4_the_plan_helpers_know_the_switch():
    assert not R.plan_is_default(SWITCH)
    assert R.plan_is_default(dict(SWITCH, switch_share=0.0))
    assert R.plan_is_default(dict(SWITCH, default_share=1.0))
    assert R.plan_is_default({"default_share": 0.0, "play_share": 0.0, "toggles": []})  # before spec 037
    assert engine_env.plan_is_default(SWITCH) == R.plan_is_default(SWITCH)
    assert R.trained_rules(SWITCH)["S6"] == ["a", "b"]
    assert R.trained_rules(dict(SWITCH, switch_share=0.0))["S6"] == ["b"]
    assert R.trained_rules(dict(SWITCH, default_share=1.0))["S6"] == ["b"]


def test_c4_the_run_logs_the_switch_and_the_new_contracts():
    trainer = train.Trainer(ci_cfg(dict(SWITCH, default_share=0.5), **{"ppo.seat_deals_per_update": 64}), CPU)
    try:
        stats = trainer.run(2)
    finally:
        trainer.close()
    for update in stats:
        assert 0.0 <= update["rules/switch_deal_share"] <= 1.0
        assert abs(update["rules/S6_a"] + update["rules/S6_b"] - 1.0) < 1e-9
        for name in ("odprti_berac", "barvni_valat"):
            assert 0 <= update[f"rules/{name}_declarer_wins"] <= update[f"rules/{name}_deals"]
    # With half the runs drawn, both kinds occur over two updates of 16 tables.
    assert 0.0 < sum(u["rules/switch_deal_share"] for u in stats) < 2.0


def test_c4_the_counts_follow_the_finished_deals():
    """`_count_rules` on known finished deals: the switch share by S6's letter, the deals of each
    new contract by its ladder index (9 and 10), and their declarer wins."""
    from types import SimpleNamespace

    trainer = train.Trainer(ci_cfg(SWITCH), CPU)
    try:
        engine = trainer.env
        n = 6
        codes = np.zeros((n, len(R.RULE_TOGGLES)), dtype=np.int64)  # every toggle on letter a
        codes[[1, 4], R.RULE_TOGGLES.index("S6")] = 1  # two deals with the switch off
        trainer.env = SimpleNamespace(
            finished_rules=codes,
            finished_contracts=np.array([9, 9, 10, 10, 11, 8]),  # 9 odprti berač, 10 barvni valat
            finished_declarer_wins=np.array([1, 0, 0, 1, 1, 1]),
        )
        trainer.rule_stats()  # zero the counts of the trainer's own start
        trainer._count_rules(np.arange(n), np.zeros((n, 4), dtype=np.float32))
        stats = trainer.rule_stats()
        trainer.env = engine
    finally:
        trainer.close()
    assert stats["rules/switch_deal_share"] == pytest.approx(4 / 6)
    assert (stats["rules/odprti_berac_deals"], stats["rules/odprti_berac_declarer_wins"]) == (2.0, 1.0)
    assert (stats["rules/barvni_valat_deals"], stats["rules/barvni_valat_declarer_wins"]) == (2.0, 1.0)


def test_c4_rules_check_plans_the_switch():
    from tarok_train import rules_check as RC

    plan = {"default_share": 0.5, "play_share": 0.5, "toggles": ["S25"], "switch_share": 0.4}
    shares = {(t, l): v for t, l, v in RC.planned_values(plan)}
    assert shares[("S6", "a")] == pytest.approx(0.2) and shares[("S6", "b")] == pytest.approx(0.8)
    assert RC.planned_default(plan) == pytest.approx(0.5 + 0.5 * 0.5 * 0.6)
    old = {"default_share": 0.5, "play_share": 0.5, "toggles": ["S25"]}
    assert RC.planned_default(old) == pytest.approx(0.75)
    assert not any(t == "S6" for t, _, _ in RC.planned_values(old))


def test_c4_a_default_plan_logs_no_switch():
    trainer = train.Trainer(ci_cfg({"default_share": 1.0, "play_share": 0.0, "toggles": [], "switch_share": 0.0}), CPU)
    try:
        stats = trainer.run(1)
    finally:
        trainer.close()
    assert not any(name.startswith("rules/") for name in stats[0])


def test_c4_the_signals_agree_with_the_engine_on_1000_deals_of_each():
    """Steered random play under S6=a. On every decision of the two contracts: the true place
    of each unseen card is a possible place; the critic's hidden features hold that place; no
    seat has a partner. After odprti berač's first trick F3 names every card of the declarer's
    open hand for the other seats.
    At each end: the parts sum to the reward, the reward is zero-sum, the declarer's game part
    is the contract's value times a power of two, with the sign of its win flag."""
    env = engine_env.EngineEnv(256, 37, 4, rules=SWITCH)
    rng = np.random.default_rng(37)
    b2, _ = C.CONTRACT_BLOCK
    b3, _ = C.DECLARER_BLOCK
    f4, width = C.UNSEEN_BLOCK
    a1, _ = C.STATE_BLOCKS["A1"]
    f3, _ = C.STATE_BLOCKS["F3"]
    open_rows = 0
    hidden = C.STATE_FEATURES
    talon_or_discards = hidden + 162
    declarer_role = C.ROLE_BLOCK[0] + C.ROLES.index("declarer")
    counts = {ODPRTI: 0, BARVNI: 0}
    wins = {ODPRTI: 0, BARVNI: 0}
    rows = {ODPRTI: 0, BARVNI: 0}
    steps = 0
    while min(counts.values()) < 1000:
        steps += 1
        assert steps < 5000, counts
        obs = env.observe()
        state = obs["state"]
        for ladder in counts:
            mine = np.flatnonzero(state[:, b2 + ladder + 1] > 0.5)  # B2 holds the 13 bids, naprej first
            if not len(mine):
                continue
            rows[ladder] += len(mine)
            s = state[mine]
            unseen = s[:, f4 : f4 + width] > 0.5
            target = obs["card_target"][mine]
            places = ppo.possible_places(torch.from_numpy(s)).numpy()
            truth = np.take_along_axis(places, target[:, :, None], axis=2)[:, :, 0]
            assert truth[unseen].all(), ladder
            critic = obs["critic"][mine]
            for r, card in zip(*np.nonzero(unseen)):
                seat = target[r, card]
                if seat:
                    assert critic[r, hidden + 54 * (seat - 1) + card] == 1.0
                else:
                    assert critic[r, talon_or_discards + card] + critic[r, talon_or_discards + 54 + card] >= 1.0
            assert (obs["partner_target"][mine] == C.PARTNER_NONE).all()
            assert (critic[:, hidden + 270 : hidden + 274] == 0.0).all()
            if ladder == ODPRTI:
                open_hand = (s[:, a1 : a1 + 54].sum(axis=1) <= 10) & (s[:, declarer_role] < 0.5)
                for r in np.flatnonzero(open_hand):
                    declarer = int(np.argmax(s[r, b3 : b3 + 4]))  # relative seat, 1 to 3
                    held = unseen[r] & (target[r] == declarer)
                    certain = s[r, f3 + 54 * (declarer - 1) : f3 + 54 * declarer] > 0.5
                    assert certain[held].all()  # the open hand: F3 holds each of its cards
                    open_rows += 1
        done, reward, parts = env.step(steer(obs["mask"], rng))
        finished = env.finished_contracts
        won = env.finished_declarer_wins
        assert ((won >= 0) == done).all()
        for ladder, value in ((ODPRTI, 90), (BARVNI, 125)):
            for t in np.flatnonzero(finished == ladder):
                counts[ladder] += 1
                wins[ladder] += int(won[t])
                assert np.allclose(parts[t].sum(axis=1), reward[t], atol=1e-4)
                assert abs(float(reward[t].sum())) < 1e-4
                game = parts[t, :, 0] * C.REWARD_SCALE
                declarer = int(np.argmax(np.abs(game)))
                times = abs(game[declarer]) / value
                assert any(abs(times - 2**k) < 1e-3 for k in range(6)), (ladder, game)
                assert (game[declarer] > 0) == bool(won[t])
    assert rows[ODPRTI] > 1000 and rows[BARVNI] > 1000 and open_rows > 1000
    # Odprti berač is both won and lost. Random play never takes all twelve tricks of a
    # barvni valat; its wins are checked on the raise hands of src/bots (criterion 9).
    assert 0 < wins[ODPRTI] < counts[ODPRTI], (wins[ODPRTI], counts[ODPRTI])
    assert wins[BARVNI] < counts[BARVNI]


# ---- criterion 5: the new inputs and outputs start from their neighbours ----


# Reading 2's table, written out here so the test does not read it from the tool.
SPEC_TOKENS = {12: 10, 25: 23, 26: 27, 158: 150, 267: None}
SPEC_STATE = {720: 718, 721: 722}
SPEC_ZERO = (868, 1368)  # D3 and G2's switch
SPEC_SLOTS = {10: 8, 89: 81}
NEW_FEATURES = (720, 721, 868)  # B2 odprti berač, B2 barvni valat, D3
NEW_EVENTS = (12, 25, 158, 267)  # token 26 is never written: the raise writes 158 (encoding.md)


def switch_states(count=500, seed=37):
    """`count` observations of steered play under S6=a, about half in the two contracts, with
    each new state feature and each new token in at least ten rows."""
    env = engine_env.EngineEnv(100, seed, 2, rules=SWITCH)
    rng = np.random.default_rng(seed)
    names = ("tokens", "n_tokens", "state", "mask", "critic")
    chunks = {name: [] for name in names}
    b2, _ = C.CONTRACT_BLOCK
    for _ in range(400):
        obs = env.observe()
        new = (obs["state"][:, b2 + ODPRTI + 1] > 0.5) | (obs["state"][:, b2 + BARVNI + 1] > 0.5)
        pick = np.flatnonzero(new | (rng.random(env.n) < 0.2))
        for name in names:
            chunks[name].append(np.array(obs[name][pick], copy=True))
        env.step(steer(obs["mask"], rng))
    rows = {name: np.concatenate(parts) for name, parts in chunks.items()}
    events = rows["tokens"][..., 0]
    rare = [rows["state"][:, f] > 0.5 for f in NEW_FEATURES] + [(events == t).any(axis=1) for t in NEW_EVENTS]
    keep = set()
    for has in rare:
        keep.update(rng.choice(np.flatnonzero(has), size=10, replace=False).tolist())
    rest = np.setdiff1d(np.arange(len(events)), sorted(keep))
    keep = sorted(keep) + rng.choice(rest, size=count - len(keep), replace=False).tolist()
    return {name: value[keep] for name, value in rows.items()}


def replaced(rows: dict) -> dict:
    """The rows with each new input replaced by its source (reading 2): tokens 12, 25, 26 and
    158 become 10, 23, 27 and 150; B2 720 and 721 move to 718 and 722; D3 and G2 1368 are zero.
    Token 267 stays: its row of the embedding is zero in both nets."""
    out = {name: value.copy() for name, value in rows.items()}
    events = out["tokens"][..., 0]
    for new, source in SPEC_TOKENS.items():
        if source is not None:
            events[events == new] = source
    for key in ("state", "critic"):
        for new, source in SPEC_STATE.items():
            out[key][:, source] += out[key][:, new]
            out[key][:, new] = 0.0
        for feature in SPEC_ZERO:
            out[key][:, feature] = 0.0
    return out


def run(net, critic, kind, rows):
    """Every output, the policy unmasked (all slots legal) so each logit can be compared."""
    tokens = torch.from_numpy(rows["tokens"]).long()
    length = torch.from_numpy(rows["n_tokens"]).long()
    mask = torch.ones(rows["mask"].shape, dtype=torch.bool)
    state = torch.from_numpy(rows["state"])
    with torch.no_grad():
        out = net.forward_prefix(tokens, length, state, mask) if kind == "transformer" else net(state, mask)
        value = critic(torch.from_numpy(rows["critic"]))
    return out, value


@pytest.mark.parametrize("kind", ["transformer", "mlp"])
def test_c5_the_new_actions_start_from_their_neighbours(kind):
    torch.manual_seed(37)
    cfg_model = train.load_config(CONFIGS / "smoke-a-ci.toml")["model"]
    base, base_critic = build_network(cfg_model, kind).eval(), build_critic(cfg_model).eval()
    net, critic = copy.deepcopy(base), copy.deepcopy(base_critic)
    rule_inputs.set_new_action_inputs(net, critic)
    rows = switch_states()
    # The rows hold every new input that the state can hold.
    state = rows["state"]
    assert (state[:, 1368] == 1.0).all()  # G2: the switch
    for feature in NEW_FEATURES:
        assert (state[:, feature] > 0.5).sum() >= 10, feature
    events = rows["tokens"][..., 0]
    for token in NEW_EVENTS:
        assert (events == token).any(axis=1).sum() >= 10, token

    out, value = run(net, critic, kind, rows)
    ln10 = math.log(10.0)
    for new, source in SPEC_SLOTS.items():
        assert torch.allclose(out.logits[:, new], out.logits[:, source] - ln10, atol=1e-5)
        assert torch.allclose(out.q[:, new], out.q[:, source], atol=1e-6)
    # Every other output equals the base's on the rows with each new input replaced by its
    # source. The base's embedding of token 267 is zero too: it has no source.
    if kind == "transformer":
        with torch.no_grad():
            base.fields[0].weight[267] = 0.0
    want, want_value = run(base, base_critic, kind, replaced(rows))
    others = [s for s in range(C.N_ACTIONS) if s not in SPEC_SLOTS]
    pairs = [
        (out.logits[:, others], want.logits[:, others]),
        (out.q[:, others], want.q[:, others]),
        (out.value, want.value),
        (out.partner, want.partner),
        (out.cards, want.cards),
        (value, want_value),
    ]
    largest = max(float((a - b).abs().max()) for a, b in pairs)
    assert largest < 1e-4, largest


def test_c5_without_the_new_inputs_nothing_changes():
    """On Default rows (no new input, the switch off) the tool changes no output but slots 10 and 89."""
    torch.manual_seed(5)
    cfg_model = train.load_config(CONFIGS / "smoke-a-ci.toml")["model"]
    for kind in ("transformer", "mlp"):
        base, base_critic = build_network(cfg_model, kind).eval(), build_critic(cfg_model).eval()
        net, critic = copy.deepcopy(base), copy.deepcopy(base_critic)
        rule_inputs.set_new_action_inputs(net, critic)
        env = engine_env.EngineEnv(100, 5, 2)
        env.run_random(40, 1)
        obs = env.observe()
        rows = {name: np.array(obs[name], copy=True) for name in ("tokens", "n_tokens", "state", "mask", "critic")}
        a, av = run(net, critic, kind, rows)
        b, bv = run(base, base_critic, kind, rows)
        others = [s for s in range(C.N_ACTIONS) if s not in SPEC_SLOTS]
        assert float((a.logits[:, others] - b.logits[:, others]).abs().max()) < 1e-5
        assert float((av - bv).abs().max()) < 1e-5
        assert isinstance(net, TransformerNet) == (kind == "transformer")


def test_c5_the_command_writes_a_new_checkpoint(tmp_path):
    trainer = train.Trainer(ci_cfg({"default_share": 1.0, "play_share": 0.0, "toggles": [], "switch_share": 0.0}), CPU)
    try:
        trainer.run(1)
        trainer.save(tmp_path / "base.pt")
    finally:
        trainer.close()
    out = tmp_path / "base-new.pt"
    assert rule_inputs.main(["--new-actions", "--checkpoint", str(tmp_path / "base.pt"), "--out", str(out)]) == 0
    data = torch.load(out, map_location="cpu", weights_only=True)
    assert data["new_action_inputs"]["source"] == "base.pt"
    assert "rule_inputs" not in data
    weight = data["model"]["trunk.0.weight"]
    assert (weight[:, 720] == weight[:, 718]).all() and (weight[:, 721] == weight[:, 722]).all()
    assert (weight[:, 868] == 0).all() and (weight[:, 1368] == 0).all()
    assert (data["critic"]["net.0.weight"][:, 868] == 0).all()
    bias = data["model"]["heads.policy.bias"]
    assert abs(float(bias[10] - bias[8]) + math.log(10.0)) < 1e-6
    # A switch-on fine-tune starts from it.
    tuned = train.Trainer(ci_cfg(dict(SWITCH, default_share=0.5)), CPU)
    try:
        tuned.init_from(out)
        tuned.run(1)
    finally:
        tuned.close()
