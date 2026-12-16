"""Tests for spec 012 (first full training run), written from its criteria before the code (D73).

The name of each test starts with its criterion number. Stages (a) to (c) and the configs
of stage (e) are tested here; the runs and their evaluations (criteria 18, 20 to 27) are
checked from their files.

The bots come from `tarok_env.Bots` (stage (a)); the eight seatings from
`tarok_train.evaluate.match` and `--seatings 8` (stage (b)).
"""

import json
import os
import shutil
import subprocess
from pathlib import Path

import numpy as np
import pytest
import torch

from tarok_train import contract as C
from tarok_train import ppo, rollout, train

from test_spec007 import CPU, MOCK_TOML
from test_spec008 import ci_cfg, engine, state_with
from test_spec015 import rule_checkpoint, trained_checkpoint

REPO = Path(__file__).resolve().parents[3]
SRC = REPO / "src"
TRAIN = SRC / "train"
CONFIGS = TRAIN / "configs"
RESULTS = SRC / "bots" / "results"
DATA = Path(__file__).resolve().parent / "data"
FOUR_SEATINGS_REFERENCE = DATA / "spec012-four-seatings.json"
KINDS = ("random", "silent-random", "rule-v0")


def module():
    engine()
    import tarok_env

    return tarok_env


def evaluate_module():
    engine()
    from tarok_train import evaluate

    return evaluate


# --------------------------------------------------------------------------
# Stage (a): the bots in the binding (criteria 1 to 6)
# --------------------------------------------------------------------------


def test_c01_the_binding_depends_on_the_bots_without_their_default_feature():
    text = (TRAIN / "tarok_env" / "Cargo.toml").read_text(encoding="utf-8")
    line = next(line for line in text.splitlines() if line.startswith("tarok-bots"))
    assert 'path = "../../bots"' in line and "default-features = false" in line, line


def test_c01_cargo_tree_shows_tarok_bots_without_the_feature_arena():
    if shutil.which("cargo") is None:
        pytest.skip("cargo is not on the PATH")
    out = subprocess.run(
        ["cargo", "tree", "-e", "features", "--locked"],
        cwd=TRAIN / "tarok_env",
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    assert "tarok-bots v0.1.0" in out, out[:2000]
    assert 'tarok-bots feature "arena"' not in out
    assert 'tarok-bots feature "default"' not in out


def test_c02_the_fingerprint_lists_hold_the_bots_in_both_places():
    from tarok_train import env as engine_env

    assert engine_env.SOURCE_CRATES == {
        "engine": ("Cargo.toml",),
        "bots": ("Cargo.toml",),
        "train/tarok_env": ("Cargo.toml", "Cargo.lock", "build.rs"),
    }
    build = (TRAIN / "tarok_env" / "build.rs").read_text(encoding="utf-8")
    assert '("bots", &["Cargo.toml"])' in build


def test_c02_a_change_under_src_bots_src_changes_the_fingerprint(tmp_path):
    from tarok_train import env as engine_env

    root = tmp_path / "src"
    for crate in ("engine", "bots", "train/tarok_env"):
        base = SRC / crate
        for name in ("Cargo.toml", "Cargo.lock", "build.rs"):
            if (base / name).is_file():
                (root / crate).mkdir(parents=True, exist_ok=True)
                shutil.copy(base / name, root / crate / name)
        shutil.copytree(base / "src", root / crate / "src")
    before = engine_env.source_manifest(root)
    assert "bots/src/lib.rs\t" in before and "bots/Cargo.toml\t" in before
    assert "bots/tests/" not in before and "bots/results/" not in before
    lib = root / "bots" / "src" / "rule_v0.rs"
    lib.write_text(lib.read_text(encoding="utf-8") + "\n// changed\n", encoding="utf-8")
    after = engine_env.source_manifest(root)
    assert engine_env.manifest_hash(before) != engine_env.manifest_hash(after)


def test_c02_the_built_module_counted_the_bots():
    tarok_env = module()
    assert "bots/src/rule_v0.rs\t" in tarok_env.SOURCE_MANIFEST


def test_c02_the_bots_test_c02_and_the_crate_comment_name_three_crates():
    c02 = (SRC / "bots" / "tests" / "crate_and_view.rs").read_text(encoding="utf-8")
    assert '(\\"bots\\"' in c02  # the Rust test now expects ("bots" in the list
    assert '!list.contains("bots")' not in c02
    cargo = (SRC / "bots" / "Cargo.toml").read_text(encoding="utf-8")
    assert "never sees it" not in cargo


def test_c03_an_unknown_kind_or_letter_is_refused_with_the_valid_names():
    tarok_env = module()
    with pytest.raises(ValueError) as error:
        tarok_env.Bots("clever", 4, 1, "A")
    for name in KINDS:
        assert name in str(error.value)
    with pytest.raises(ValueError) as error:
        tarok_env.Bots("random", 4, 1, "C")
    assert "A" in str(error.value) and "B" in str(error.value)


def test_c04_act_gives_a_legal_slot_for_each_listed_table_and_refuses_bad_tables():
    tarok_env = module()
    from tarok_train.env import EngineEnv

    for kind in KINDS:
        env = EngineEnv(8, 77, 2)
        bots = tarok_env.Bots(kind, 8, 77, "A")
        obs = env.observe()
        rows = np.array([0, 3, 5], dtype=np.int64)
        slots = np.asarray(bots.act(env._tables, rows))
        assert slots.shape == (3,)
        assert obs["mask"][rows, slots].all(), kind
        with pytest.raises(ValueError):
            bots.act(env._tables, np.array([8], dtype=np.int64))
        with pytest.raises(ValueError):
            bots.act(env._tables, np.array([1, 1], dtype=np.int64))
    with pytest.raises(ValueError):
        tarok_env.Bots("random", 4, 77, "A").act(EngineEnv(8, 77, 2)._tables, np.array([0], dtype=np.int64))


@pytest.mark.parametrize("kind", KINDS)
def test_c05_two_thousand_deals_with_the_kind_in_all_four_seats_end_and_stay_legal(kind):
    tarok_env = module()
    from tarok_train.env import EngineEnv

    n = 2000
    env = EngineEnv(n, 12_005, 6)
    bots = tarok_env.Bots(kind, n, 12_005, "A")
    open_tables = np.ones(n, dtype=bool)
    for _ in range(400):
        if not open_tables.any():
            break
        obs = env.observe()
        rows = np.flatnonzero(open_tables)
        action = np.zeros(n, dtype=np.int64)
        action[rows] = bots.act(env._tables, rows)
        assert obs["mask"][rows, action[rows]].all()
        done, _, _ = env.step(action, hold=~open_tables)
        open_tables &= ~done
    assert not open_tables.any()
    assert env.illegal_actions == 0


def arena_files(seed: int, b: str):
    # The arena's files written on engine 0.7.0 (spec 041). They differ from the "-e060" files
    # only in deals with a pagat ultimo; those equal the "-e051" files of
    # spec 032 and the "-e050" files of spec 031 (35 points plus a card wins) in every deal;
    # only the engine version and the record header differ. The files without a suffix are
    # spec 011's, written on 0.4.0; a few deals score differently.
    stem = f"rule-v0-vs-{b}-{seed}-e070"
    summary = json.loads((RESULTS / f"{stem}.json").read_text(encoding="utf-8"))
    deals = json.loads((RESULTS / f"{stem}-deals.json").read_text(encoding="utf-8"))
    import tarok_env

    assert summary["engine_version"] == tarok_env.ENGINE_VERSION, "write the arena files again on this engine"
    return summary, deals


@pytest.mark.parametrize(("seed", "b"), [(1101, "random"), (1102, "silent-random")])
def test_c06_c08_c15_the_python_match_of_two_bots_is_the_arenas(seed, b):
    evaluate = evaluate_module()
    summary, deals = arena_files(seed, b)
    n = summary["deals"]
    result = evaluate.match(evaluate.BotPlayer("rule-v0"), evaluate.BotPlayer(b), deals=n, tables=n, seed=seed, threads=6)
    games = result["seatings_played"]
    assert len(games) == n
    for d, (mine, theirs) in enumerate(zip(games, deals["deals"])):
        assert len(mine) == 8
        for seating, (g, h) in enumerate(zip(mine, theirs["seatings"])):
            where = f"deal {d} seating {seating}"
            assert g["entries"] == h["entries"], where
            assert g["rewards"] == h["rewards"], where  # 32-bit rewards widened: equal to the digit
            assert g["contract"] == h["contract"], where
            assert g["declarer"] == h["declarer"], where
    for name in ("a", "b", "h", "s"):
        for key in ("mean", "low", "high", "sd"):
            assert result["statistics"][name][key] == pytest.approx(summary["statistics"][name][key], abs=1e-12), (name, key)
    for letter in ("A", "B"):
        mine, theirs = result["behaviour"][letter], summary["behaviour"][letter]
        assert mine["contracts_as_declarer"].keys() == theirs["contracts_as_declarer"].keys()
        for contract, numbers in theirs["contracts_as_declarer"].items():
            assert mine["contracts_as_declarer"][contract]["games"] == numbers["games"]
            assert mine["contracts_as_declarer"][contract]["declarer_share"] == pytest.approx(numbers["declarer_share"], abs=1e-12)
            assert mine["contracts_as_declarer"][contract]["win_rate"] == pytest.approx(numbers["win_rate"], abs=1e-12)
        assert mine["announcements_per_game"] == pytest.approx(theirs["announcements_per_game"], abs=1e-12)
        assert mine["kontras_per_game"] == pytest.approx(theirs["kontras_per_game"], abs=1e-12)
    assert result["behaviour"]["klop_rate"] == pytest.approx(summary["behaviour"]["klop_rate"], abs=1e-12)


# --------------------------------------------------------------------------
# Stage (b): eight seatings in evaluate.py (criteria 7 to 15)
# --------------------------------------------------------------------------


def test_c07_the_letters_of_the_eight_seatings_are_the_arenas():
    evaluate = evaluate_module()
    assert [evaluate.letters(s) for s in range(8)] == [
        ["A", "B", "B", "B"],
        ["B", "A", "B", "B"],
        ["B", "B", "A", "B"],
        ["B", "B", "B", "A"],
        ["B", "A", "A", "A"],
        ["A", "B", "A", "A"],
        ["A", "A", "B", "A"],
        ["A", "A", "A", "B"],
    ]


def test_c07_c08_a_and_b_of_a_deal_are_the_lone_seats_mean_reward_and_h_decides():
    evaluate = evaluate_module()
    result = evaluate.match(evaluate.BotPlayer("rule-v0"), evaluate.BotPlayer("random"), deals=30, tables=16, seed=4242, threads=2)
    for d, seatings in enumerate(result["seatings_played"]):
        a = sum(float(seatings[k]["rewards"][k]) for k in range(4)) / 4.0
        b = sum(float(seatings[k]["rewards"][k - 4]) for k in range(4, 8)) / 4.0
        assert result["a_d"][d] == a and result["b_d"][d] == b
        for k in range(8):
            assert isinstance(seatings[k]["rewards"][0], float)
            assert np.float32(seatings[k]["rewards"][0]) == seatings[k]["rewards"][0]  # a 32-bit value, widened
    h = (np.array(result["a_d"]) - np.array(result["b_d"])) / 2.0
    sd = h.std(ddof=1)
    assert result["statistics"]["h"]["mean"] == pytest.approx(h.mean(), abs=1e-12)
    assert result["statistics"]["h"]["sd"] == pytest.approx(sd, abs=1e-12)
    assert result["statistics"]["h"]["low"] == pytest.approx(h.mean() - 1.96 * sd / np.sqrt(len(h)), abs=1e-12)
    assert result["deals_needed"]["0.05"] == np.ceil((1.96 * sd / 0.05) ** 2)
    assert result["deals_needed"]["0.1"] == np.ceil((1.96 * sd / 0.1) ** 2)


def test_c12_rule_v0_against_itself_gives_h_zero_in_every_deal():
    evaluate = evaluate_module()
    result = evaluate.match(evaluate.BotPlayer("rule-v0"), evaluate.BotPlayer("rule-v0"), deals=40, tables=20, seed=4343, threads=2)
    assert all(a == b for a, b in zip(result["a_d"], result["b_d"]))
    assert result["statistics"]["h"]["mean"] == 0.0


def run_evaluation(*args):
    evaluate = evaluate_module()
    return evaluate.main([*map(str, args), "--threads", "2", "--device", "cpu"])


def test_c09_c10_c11_the_file_of_eight_seatings_against_each_fixed_opponent(tmp_path):
    checkpoint = rule_checkpoint(tmp_path, "c09", seed=8, updates=1, lowest=True)
    tarok_env = module()
    for kind in KINDS:
        args = ["--checkpoint", checkpoint, "--deals", 12, "--tables", 6, "--seed", 21, "--seatings", 8, "--opponent", kind]
        assert run_evaluation(*args) == 0
        path = checkpoint.parent / f"match-000001-vs-{kind}-s21-d12.json"
        first = path.read_text(encoding="utf-8")
        result = json.loads(first)
        for key in ("a", "b", "h", "s"):
            assert {"mean", "low", "high", "sd"} <= set(result["statistics"][key])
        assert set(result["old_rule"]) == {"a", "b"}
        assert len(result["a_d"]) == len(result["b_d"]) == 12
        assert {"0.05", "0.1"} == set(result["deals_needed"])
        assert result["seed"] == 21 and result["deals"] == 12 and result["seatings"] == 8
        assert result["engine_version"] == tarok_env.ENGINE_VERSION
        assert result["engine_sources"] == tarok_env.SOURCE_HASH
        assert result["a_name"].startswith("c09-mlp") and result["b_name"] == kind
        assert {"A", "B", "klop_rate"} <= set(result["behaviour"])
        assert run_evaluation(*args) == 2  # criterion 9: not replaced without --overwrite
        assert run_evaluation(*args, "--overwrite") == 0
        assert path.read_text(encoding="utf-8") == first  # criterion 11: the same command, the same file


def test_c09_two_evaluations_of_one_checkpoint_with_other_seeds_or_deals_get_two_files(tmp_path):
    checkpoint = rule_checkpoint(tmp_path, "c09b", seed=8, updates=1, lowest=True)
    base = ["--checkpoint", checkpoint, "--tables", 6, "--seatings", 8, "--opponent", "rule-v0"]
    assert run_evaluation(*base, "--deals", 6, "--seed", 31) == 0
    assert run_evaluation(*base, "--deals", 12, "--seed", 31) == 0
    assert run_evaluation(*base, "--deals", 6, "--seed", 41) == 0
    names = sorted(path.name for path in checkpoint.parent.glob("match-*.json"))
    assert names == [
        "match-000001-vs-rule-v0-s31-d12.json",
        "match-000001-vs-rule-v0-s31-d6.json",
        "match-000001-vs-rule-v0-s41-d6.json",
    ]


def test_c10_c11_a_checkpoint_as_opponent_samples_and_the_same_command_gives_the_same_file(tmp_path):
    a = trained_checkpoint(tmp_path, "c10a", seed=8)
    b = trained_checkpoint(tmp_path, "c10b", seed=9, stamp="20260101-000001")
    args = ["--checkpoint", a, "--opponent", b, "--deals", 10, "--tables", 5, "--seed", 51, "--seatings", 8]
    assert run_evaluation(*args) == 0
    path = a.parent / f"match-000001-vs-{b.parent.name}-000001-s51-d10.json"
    first = path.read_text(encoding="utf-8")
    result = json.loads(first)
    assert result["b_name"].startswith("c10b-mlp")
    assert run_evaluation(*args, "--overwrite") == 0
    assert path.read_text(encoding="utf-8") == first


def test_c13_the_training_seed_is_refused_and_records_replay(tmp_path):
    checkpoint = rule_checkpoint(tmp_path, "c13", seed=8, updates=1, lowest=True)
    base = ["--checkpoint", checkpoint, "--deals", 12, "--tables", 6, "--seatings", 8, "--opponent", "random"]
    assert run_evaluation(*base, "--seed", 7) == 2  # chunks 7 and 8: 8 is the training seed
    assert run_evaluation(*base, "--seed", 9, "--records", 4) == 0
    result = json.loads((checkpoint.parent / "match-000001-vs-random-s9-d12.json").read_text(encoding="utf-8"))
    assert result["records_exported"] == result["records_replayed_equal"] == 4


def four_seating_run(folder: Path) -> dict:
    """The evaluation of the reference: a fixed-rule checkpoint, four seatings, random legal play."""
    checkpoint = rule_checkpoint(folder, "ref", seed=8, updates=1, lowest=True)
    assert run_evaluation("--checkpoint", checkpoint, "--deals", 24, "--tables", 12, "--seed", 31) == 0
    return json.loads((checkpoint.parent / "evaluation-000001.json").read_text(encoding="utf-8"))


@pytest.mark.machine
def test_c14_four_seatings_give_the_file_of_the_code_before_this_spec(tmp_path):
    reference = json.loads(FOUR_SEATINGS_REFERENCE.read_text(encoding="utf-8"))
    now = four_seating_run(tmp_path)
    for result in (reference, now):
        # The labels of the engine, not the numbers: the reference was written on 0.4.0.
        for label in ("engine_sources", "engine_version", "checkpoint_engine_version"):
            result.pop(label)
    assert now == reference


# --------------------------------------------------------------------------
# Stage (c): monitors (criteria 16 and 17)
# --------------------------------------------------------------------------


def hand_built(deals_spec):
    """Seat-deals from (contract, declarer_won, bids[, opponent_first]) rows. Each deal stores the
    declarer and one opponent. `bids`: (action slot, legal count) of the declarer's bidding decisions.
    With `opponent_first` the opponent (seat 0) is stored before the declarer (seat 2), so the deal's
    monitors read the opponent's seat-deal and must turn its sign."""
    store = rollout.Rollout(zero_sum=True)
    declarer, opponent = C.ROLES.index("declarer"), C.ROLES.index("opponent")
    game = C.SCORE_PARTS.index("game")
    bidding, play = C.PHASES.index("bidding"), C.PHASES.index("play")
    for table, (contract, won, bids, *flag) in enumerate(deals_spec):
        opponent_first = bool(flag and flag[0])
        d_seat, o_seat = (2, 0) if opponent_first else (0, 1)
        declarer_rows = [(d_seat, declarer, bidding, slot, legal) for slot, legal in bids] + [(d_seat, declarer, play, 90, 2)]
        opponent_rows = [(o_seat, opponent, play, 91, 2)]
        rows = opponent_rows + declarer_rows if opponent_first else declarer_rows + opponent_rows
        for seat, role, phase, action, legal in rows:
            mask = np.zeros((1, C.N_ACTIONS), dtype=bool)
            mask[0, action] = True
            if legal > 1:
                mask[0, (action + 1) % C.N_ACTIONS] = True
            store.add(
                tokens=np.zeros((1, C.MAX_TOKENS, 5), dtype=np.int16),
                tables=np.array([table]),
                seat=np.array([seat]),
                deal=np.zeros(1, dtype=np.int64),
                n_tokens=np.full(1, 4),
                state=state_with(B1=phase, B2=C.BIDS.index(contract), B4=role)[None],
                mask=mask,
                critic_extra=np.zeros((1, C.CRITIC_EXTRA), dtype=np.float32),
                partner_target=np.zeros(1, dtype=np.int64),
                card_target=np.zeros((1, C.N_CARDS), dtype=np.int64),
                action=np.array([action]),
                logp=np.zeros(1, dtype=np.float32),
                value=np.zeros((1, C.N_SCORE_PARTS), dtype=np.float32),
            )
        parts = np.zeros((1, 4, C.N_SCORE_PARTS), dtype=np.float32)
        value = 1.0 if won else -1.0
        parts[0, :, game] = -value / 3  # a solo: the declarer against three
        parts[0, d_seat, game] = value
        store.finish([table], [0], parts.sum(axis=-1), parts)
    return store.take()


def test_c16_declarer_wins_per_contract_leave_out_klop():
    deals = hand_built(
        [
            ("solo tri", True, []),
            ("solo tri", False, [], True),
            ("solo tri", True, [], True),
            ("solo ena", False, [], True),
            ("klop", True, []),
        ]
    )
    stats = ppo.deal_stats(deals)
    assert stats["deals/declarer_wins_solo_tri"] == pytest.approx(2 / 3)
    assert stats["deals/declarer_wins_solo_ena"] == 0.0
    assert "deals/declarer_wins_klop" not in stats
    assert "deals/declarer_wins_dve" not in stats  # a contract that does not occur is not logged
    assert stats["deals/declarer_wins"] == pytest.approx(2 / 4)


def test_c16_the_pass_share_counts_bidding_decisions_with_a_choice():
    pass_slot = C.ACTION_GROUPS["BID"][0]
    deals = hand_built(
        [
            ("solo tri", True, [(pass_slot, 2), (pass_slot + 3, 2), (pass_slot, 1)]),  # the forced pass is left out
            ("solo ena", True, [(pass_slot, 3), (pass_slot + 5, 2)]),
        ]
    )
    stats = ppo.deal_stats(deals)  # real deals only: the mock's states are noise
    assert stats["bids/pass_share"] == pytest.approx(2 / 4)


def test_c17_the_report_joins_the_log_parts_of_a_resumed_run(tmp_path, capsys):
    from tarok_train import full_report

    out = tmp_path / "run"
    assert train.main(["--config", str(MOCK_TOML), "--out-dir", str(out), "--updates", "3"]) == 0
    checkpoint = next(out.rglob("checkpoint-000003.pt"))
    assert train.main(["--resume", str(checkpoint), "--updates", "5"]) == 0
    folder = checkpoint.parent
    table = full_report.monitor_table(folder, every=2)
    assert [row["update"] for row in table] == [1, 2, 4, 5]
    assert all("entropy/play" in row or "loss/total" in row for row in table)
    text = full_report.report(folder, every=2)
    assert "| 5 |" in text and "| 1 |" in text
    assert "log parts: 2" in text


# --------------------------------------------------------------------------
# Stage (e): the configs (criterion 19)
# --------------------------------------------------------------------------

CHANGED = {"run": {"name", "seed", "updates", "checkpoint_every", "time_limit_minutes"}}


@pytest.mark.parametrize(
    ("name", "base", "seed"),
    [
        ("full-c-mlp", "check-c-mlp", 12),
        ("full-c-transformer", "check-c-transformer", 12),
        ("full-c-mlp-s2", "check-c-mlp", 13),
        ("full-c-transformer-s2", "check-c-transformer", 13),
    ],
)
def test_c19_each_config_is_its_check_config_but_five_keys(name, base, seed):
    cfg = train.load_config(CONFIGS / f"{name}.toml")
    old = train.load_config(CONFIGS / f"{base}.toml")
    assert cfg.keys() == old.keys()
    for section in cfg:
        if not isinstance(cfg[section], dict):
            assert cfg[section] == old[section], section
            continue
        assert cfg[section].keys() == old[section].keys(), section
        for key in cfg[section]:
            if key in CHANGED.get(section, ()):
                continue
            assert cfg[section][key] == old[section][key], (section, key)
    run = cfg["run"]
    assert run["name"] == ("full-c" if not name.endswith("-s2") else "full-c-s2")
    assert (run["seed"], run["updates"], run["checkpoint_every"], run["time_limit_minutes"]) == (seed, 3000, 100, 720)
    assert cfg["ppo"]["collection"] == "aligned"


# --------------------------------------------------------------------------
# After the review pass: chunks, the agents' rows, the generators, the log parts
# --------------------------------------------------------------------------


def test_c03_c06_a_later_chunk_keys_its_bots_with_its_own_engine_seed():
    """Deals 0 to 9 with seed S and deals 10 to 19 as the first chunk of seed S + 1: two chunks of
    random bots give what two matches of one chunk each give."""
    evaluate = evaluate_module()
    both = evaluate.match(evaluate.BotPlayer("random"), evaluate.BotPlayer("silent-random"), deals=20, tables=10, seed=600, threads=2)
    first = evaluate.match(evaluate.BotPlayer("random"), evaluate.BotPlayer("silent-random"), deals=10, tables=10, seed=600, threads=2)
    second = evaluate.match(evaluate.BotPlayer("random"), evaluate.BotPlayer("silent-random"), deals=10, tables=10, seed=601, threads=2)
    assert both["a_d"] == first["a_d"] + second["a_d"]
    assert both["b_d"] == first["b_d"] + second["b_d"]
    assert both["seatings_played"] == first["seatings_played"] + second["seatings_played"]


class Watched:
    """A player whose agent checks every call: open tables only, and only its letter's seats."""

    def __init__(self, inner):
        self.inner = inner
        self.name = inner.name
        self.training_seed = None
        self.calls = 0

    def make(self, env, chunk_seed, letter):
        agent = self.inner.make(env, chunk_seed, letter)
        state = {"open": np.ones(env.n, dtype=bool)}
        original_step = env.step

        def step(action, hold=None):
            done, reward, parts = original_step(action, hold)
            state["open"] &= ~done
            return done, reward, parts

        env.step = step

        def watched(rows, obs):
            self.calls += 1
            assert state["open"][rows].all(), "an agent was asked for a table whose deal has ended"
            assert len(set(rows.tolist())) == len(rows)
            return agent(rows, obs)

        return watched


def test_c07_an_agent_is_asked_only_for_open_tables_and_seats_of_its_letter():
    evaluate = evaluate_module()
    a, b = Watched(evaluate.BotPlayer("rule-v0")), Watched(evaluate.BotPlayer("random"))
    seen = []
    original = evaluate.play_letters

    def spy(env, seat_letters, agents):
        def checked(letter):
            def agent(rows, obs):
                assert all(seat_letters[s] == letter for s in obs["seat"][rows]), "an agent was asked for another letter's seat"
                seen.append(letter)
                return agents[letter](rows, obs)

            return agent

        return original(env, seat_letters, {letter: checked(letter) for letter in agents})

    evaluate.play_letters = spy
    try:
        evaluate.match(a, b, deals=12, tables=6, seed=700, threads=2)
    finally:
        evaluate.play_letters = original
    assert a.calls > 0 and b.calls > 0 and set(seen) == {"A", "B"}


def test_c07_c10_a_transformer_plays_the_eight_seatings_under_the_hold_flag(tmp_path):
    evaluate = evaluate_module()
    checkpoint = trained_checkpoint(tmp_path, "c07t", seed=8, kind="transformer")
    data = torch.load(checkpoint, map_location="cpu", weights_only=True)
    net = evaluate.load_network(data, "cpu")
    player = evaluate.NetworkPlayer(evaluate.network_agent(net, data["config"]["model"], "cpu", 801), "c07t-transformer", 8)
    result = evaluate.match(player, evaluate.BotPlayer("rule-v0"), deals=8, tables=4, seed=800, threads=2, records=2)
    assert len(result["a_d"]) == 8
    assert result["records_replayed_equal"] == 2


def test_c10_the_command_line_seeds_a_with_the_seed_and_b_with_the_seed_plus_one(tmp_path, monkeypatch):
    evaluate = evaluate_module()
    a = trained_checkpoint(tmp_path, "c10s", seed=8)
    b = trained_checkpoint(tmp_path, "c10t", seed=9, stamp="20260101-000002")
    seeds = []
    real = evaluate.network_agent

    def recording(net, cfg_model, device, seed):
        seeds.append(seed)
        return real(net, cfg_model, device, seed)

    monkeypatch.setattr(evaluate, "network_agent", recording)
    assert run_evaluation("--checkpoint", a, "--opponent", b, "--deals", 4, "--tables", 4, "--seed", 61, "--seatings", 8) == 0
    assert sorted(seeds) == [61, 62]


def test_c13_the_match_refuses_the_training_seed_of_b_too():
    evaluate = evaluate_module()
    b = evaluate.BotPlayer("random")
    b.training_seed = 901
    with pytest.raises(ValueError, match="B's training run"):
        evaluate.match(evaluate.BotPlayer("rule-v0"), b, deals=20, tables=10, seed=900, threads=2)


def test_c09_a_match_with_no_spread_writes_strict_json():
    evaluate = evaluate_module()
    result = evaluate.match(evaluate.BotPlayer("rule-v0"), evaluate.BotPlayer("rule-v0"), deals=6, tables=6, seed=950, threads=2)
    result.pop("seatings_played")
    text = json.dumps(evaluate.finite_or_none(result), allow_nan=False)
    assert json.loads(text)["t"] is None


def test_c17_a_later_log_part_replaces_the_earlier_ones_from_its_first_update(tmp_path):
    from torch.utils.tensorboard import SummaryWriter

    from tarok_train import full_report

    first = SummaryWriter(log_dir=str(tmp_path))
    first.add_scalar("parameters/mlp", 9.0, 0)
    for step in (1, 2, 3, 4):
        first.add_scalar("loss/total", float(step), step)
    first.add_scalar("deals/contract_valat", 0.5, 4)  # a rare tag in the part that is replaced
    first.close()
    later = SummaryWriter(log_dir=str(tmp_path), filename_suffix=".later")
    later.add_scalar("parameters/mlp", 9.0, 0)
    for step in (3, 4, 5):
        later.add_scalar("loss/total", 10.0 * step, step)
    later.close()
    data = full_report.scalars(tmp_path)
    assert data["loss/total"] == {1: 1.0, 2: 2.0, 3: 30.0, 4: 40.0, 5: 50.0}
    assert "deals/contract_valat" not in data
    assert len(full_report.log_parts(tmp_path)) == 2

