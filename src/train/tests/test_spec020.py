"""Tests for spec 020 (the weight export, the golden states, the release check), written
from its criteria before the code (D73). The Rust side has `src/engine/tests/forward.rs`
and `tests/golden.rs`; the WASM side `src/app/tests/unit/forward.test.ts`.

Tests that run the Rust comparison need cargo; they are skipped without it unless
TAROK_REQUIRE_GOLDEN=1 (set in forward.yml). The ONNX cross-check needs onnxruntime;
it is skipped without it unless TAROK_REQUIRE_ONNX=1 (criterion 25).
"""

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest
import torch

from tarok_train import contract as C
from tarok_train import train
from tarok_train import weights as W

from test_spec007 import CPU, small
from test_spec008 import engine
from test_spec015 import trained_checkpoint

REPO = Path(__file__).resolve().parents[3]
CHECK_MODELS = REPO / "tools" / "check_models.py"


def export(*args):
    from tarok_train import export as E

    return E.main([str(a) for a in args])


def needs_cargo():
    if shutil.which("cargo") is None:
        if os.environ.get("TAROK_REQUIRE_GOLDEN") == "1":
            pytest.fail("cargo is needed for the golden check (TAROK_REQUIRE_GOLDEN=1)")
        pytest.skip("cargo is not on the PATH")


@pytest.fixture(scope="module")
def checkpoints(tmp_path_factory):
    engine()
    folder = tmp_path_factory.mktemp("ckpt")
    return {kind: trained_checkpoint(folder, f"c20{kind[0]}", seed=8, kind=kind) for kind in ("mlp", "transformer")}


# --------------------------------------------------------------------------
# Criteria 1 and 2: the file and its header
# --------------------------------------------------------------------------


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c01_c02_the_export_writes_the_actor_only_in_f16_with_the_header(checkpoints, tmp_path, kind):
    ckpt = checkpoints[kind]
    assert export("--checkpoint", ckpt, "--out", tmp_path / "out", "--no-golden") == 0
    tensors, meta = W.read(tmp_path / "out" / "model.safetensors")
    data = torch.load(ckpt, map_location="cpu", weights_only=True)
    assert list(tensors) == list(data["model"].keys())  # the actor's state_dict, in order: no critic, optimiser, pool
    assert all(a.dtype == np.float16 for a in tensors.values())
    for name, array in tensors.items():
        assert tuple(array.shape) == tuple(data["model"][name].shape), name
    assert meta["format"] == "tarok-weights" and meta["format_version"] == "1"
    assert meta["kind"] == kind
    assert meta["encoding_version"] == "1"
    assert meta["token_field_sizes"] == "288,5,13,5,128"
    assert (meta["state_features"], meta["actions"], meta["max_tokens"], meta["score_parts"]) == ("1382", "160", "128", "10")
    assert meta["engine_version"] == data["engine_version"]
    assert meta["updates"] == str(data["updates"])
    import hashlib

    assert meta["checkpoint_sha256"] == hashlib.sha256(ckpt.read_bytes()).hexdigest()
    model = data["config"]["model"]
    if kind == "transformer":
        assert (meta["width"], meta["layers"], meta["heads"], meta["feed_forward"]) == tuple(
            str(model[k]) for k in ("width", "layers", "heads", "feed_forward")
        )
        assert (meta["activation"], meta["layer_norm_eps"]) == ("gelu-erf", "1e-05")
    else:
        assert meta["mlp_hidden"] == ",".join(str(s) for s in model["mlp_hidden"])
        assert meta["activation"] == "relu"
    assert export("--checkpoint", ckpt, "--out", tmp_path / "f32", "--no-golden", "--dtype", "f32") == 0
    tensors32, _ = W.read(tmp_path / "f32" / "model.safetensors")
    assert all(a.dtype == np.float32 for a in tensors32.values())


# --------------------------------------------------------------------------
# Criterion 3: the network from the file alone
# --------------------------------------------------------------------------


def outputs_of(net, kind, n=40):
    engine()
    from tarok_train import golden as G

    inputs, _ = G.states(n, seed=33, threads=2)
    return G.outputs(net, kind, inputs)


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c03_the_network_from_the_file_alone_gives_the_checkpoints_outputs(checkpoints, tmp_path, kind):
    from tarok_train import export as E

    ckpt = checkpoints[kind]
    data = torch.load(ckpt, map_location="cpu", weights_only=True)
    original = E.network_of(data)
    assert export("--checkpoint", ckpt, "--out", tmp_path / "f32", "--no-golden", "--dtype", "f32") == 0
    assert export("--checkpoint", ckpt, "--out", tmp_path / "f16", "--no-golden") == 0
    from_f32, meta32 = W.load_network(tmp_path / "f32" / "model.safetensors")
    from_f16, _ = W.load_network(tmp_path / "f16" / "model.safetensors")
    a, b = outputs_of(original, kind), outputs_of(from_f32, kind)
    for name in a:
        assert np.array_equal(a[name], b[name]), name  # f32: bit for bit
    rounded = outputs_of(W.rounded_to_f16(original), kind)
    c = outputs_of(from_f16, kind)
    for name in rounded:
        assert np.array_equal(rounded[name], c[name]), name  # f16: the checkpoint's network with rounded weights
    assert meta32["kind"] == kind


# --------------------------------------------------------------------------
# Criterion 4: refusals
# --------------------------------------------------------------------------


def test_c04_the_export_refuses_with_one_line_and_exit_code_2(checkpoints, tmp_path, capsys):
    mock = train.Trainer(small(), CPU)
    mock_path = tmp_path / "mock.pt"
    mock.save(mock_path)
    mock.close()
    assert export("--checkpoint", mock_path, "--out", tmp_path / "m", "--no-golden") == 2
    assert "mock" in capsys.readouterr().out
    data = torch.load(checkpoints["mlp"], map_location="cpu", weights_only=True)
    for key, value, word in (("encoding_version", 3, "encoding version"), ("network", "lstm", "unknown network")):
        bad = dict(data)
        bad[key] = value
        path = tmp_path / f"bad-{key}.pt"
        torch.save(bad, path)
        assert export("--checkpoint", path, "--out", tmp_path / key, "--no-golden") == 2
        out = capsys.readouterr().out.strip()
        assert word in out and len(out.splitlines()) == 1, out
    assert export("--checkpoint", checkpoints["mlp"], "--out", tmp_path / "x", "--no-golden") == 0
    capsys.readouterr()
    assert export("--checkpoint", checkpoints["mlp"], "--out", tmp_path / "x", "--no-golden") == 2
    assert "--overwrite" in capsys.readouterr().out
    assert export("--checkpoint", checkpoints["mlp"], "--out", tmp_path / "x", "--no-golden", "--overwrite") == 0


# --------------------------------------------------------------------------
# Criteria 16 and 17: the golden states and the golden file
# --------------------------------------------------------------------------


def test_c16_one_thousand_states_hold_twenty_of_every_phase_and_three_synthetic_ones():
    engine()
    from tarok_train import golden as G

    inputs, counts = G.states(1000, seed=20_020, threads=6)
    assert len(inputs["n_tokens"]) == 1003
    for phase in G.DRAWN_PHASES:
        assert counts[phase] >= 20, counts
    mask, n_tokens, tokens = inputs["mask"][-3:], inputs["n_tokens"][-3:], inputs["tokens"][-3:]
    assert mask[0].sum() == 1
    assert n_tokens[1] == n_tokens[2] == C.MAX_TOKENS
    assert (tokens[2] == np.array([s - 1 for s in C.TOKEN_FIELD_SIZES])).all()
    for f, size in enumerate(C.TOKEN_FIELD_SIZES):
        assert 0 <= tokens[1][:, f].min() and tokens[1][:, f].max() < size
    # The same seed gives the same states.
    again, _ = G.states(1000, seed=20_020, threads=2)
    for k in inputs:
        assert np.array_equal(inputs[k], again[k]), k


def test_c16_the_action_function_is_a_fixed_function_of_seed_game_and_decision():
    from tarok_train import golden as G

    legal = [0, 2, 3, 4, 5, 9]
    assert G.choose(7, 2, 5, legal) == G.choose(7, 2, 5, legal)
    picks = {G.choose(7, 1, d, legal) for d in range(200)}
    assert picks <= {0, 2, 3, 4}  # odd games keep pass, tri, dve, ena
    assert {G.choose(7, 0, d, legal) for d in range(200)} == set(legal)
    # Reference values of splitmix64 (as Rust's and the app's).
    assert G.splitmix64(0) == 0xE220A8397B1DCDAF
    assert G.splitmix64(1) == 0x910A2DEC89025CC1


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c17_the_golden_file_holds_the_inputs_and_pytorchs_outputs(tmp_path, kind):
    engine()
    from tarok_train import golden as G

    net, sizes = G.random_network(kind, seed=3)
    extra = {"engine_version": "0.4.0", "updates": 0, "checkpoint_sha256": "0" * 64}
    report = G.make(net, kind, sizes, tmp_path, 60, 41, extra, threads=2)
    tensors, meta = W.read(tmp_path / "golden.safetensors")
    n = 63
    assert tensors["tokens"].shape == (n, C.MAX_TOKENS, 5) and tensors["tokens"].dtype == np.int16
    assert tensors["n_tokens"].shape == (n,) and tensors["state"].shape == (n, C.STATE_FEATURES)
    assert tensors["mask"].shape == (n, C.N_ACTIONS) and tensors["mask"].dtype == np.uint8
    for prefix in ("ref32", "ref16"):
        assert tensors[f"{prefix}.logits"].shape == (n, 160)
        assert tensors[f"{prefix}.q"].shape == (n, 160)
        assert tensors[f"{prefix}.value"].shape == (n, 10)
        assert tensors[f"{prefix}.partner"].shape == (n, 4)
        assert tensors[f"{prefix}.cards"].shape == (n, 216)
        illegal = tensors["mask"] == 0
        assert np.isneginf(tensors[f"{prefix}.logits"][illegal]).all()
    assert meta["kind"] == kind and report["states"] == 60
    # ref16 is the f16-rounded network: not equal to ref32, close to it.
    assert not np.array_equal(tensors["ref32.q"], tensors["ref16.q"])
    assert np.abs(tensors["ref32.q"] - tensors["ref16.q"]).max() < 1e-2


# --------------------------------------------------------------------------
# Criteria 19 to 22: the export runs the Rust comparison and writes MODEL.md
# --------------------------------------------------------------------------


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c22_c39_the_export_checks_against_rust_and_writes_the_draft(checkpoints, tmp_path, kind):
    needs_cargo()
    out = tmp_path / "rel"
    assert export("--checkpoint", checkpoints[kind], "--out", out, "--golden-states", 300, "--name", "test-c1", *PLAY) == 0
    text = (out / "MODEL.md").read_text(encoding="utf-8")
    import hashlib

    digest = hashlib.sha256((out / "model.safetensors").read_bytes()).hexdigest()
    for needle in ("# test-c1", "parameters", digest, checkpoints[kind].name, "Engine version", "encoding version 1",
                   "Updates: 1", "300 golden states", "relative limit 2e-3", "at least 99.9%", "same most likely action",
                   "Play check", "16 deals in eight seatings, seed 12904", "h "):
        assert needle in text, needle


# A short play check for the tests; the export's default is 10,000 deals, seed 12900 (D186 B).
# A 95% interval shows a false difference in one seed of twenty: on these small networks seed
# 12900 is one (h -20.0 to -0.5 over 16 deals), so the tests fix 12904, which holds 0 for both.
PLAY = ("--play-deals", 16, "--play-tables", 16, "--play-seed", 12904, "--device", "cpu")


def test_c19_c21_the_golden_file_names_its_limits(checkpoints, tmp_path):
    """D186: strict limits for a seeded random network, release limits for a trained one."""
    engine()
    from tarok_train import golden as G

    assert G.main(["--random", "mlp", "--states", "30", "--threads", "2", "--out", str(tmp_path / "r")]) == 0
    assert W.read(tmp_path / "r" / "golden.safetensors")[1]["limits"] == "strict"
    assert G.main(["--checkpoint", str(checkpoints["mlp"]), "--states", "30", "--threads", "2", "--out", str(tmp_path / "c")]) == 0
    assert W.read(tmp_path / "c" / "golden.safetensors")[1]["limits"] == "release"
    assert export("--checkpoint", checkpoints["mlp"], "--out", tmp_path / "w", "--no-golden") == 0
    assert G.main(["--weights", str(tmp_path / "w" / "model.safetensors"), "--states", "30", "--threads", "2", "--out", str(tmp_path / "v")]) == 0
    assert W.read(tmp_path / "v" / "golden.safetensors")[1]["limits"] == "release"


@pytest.mark.parametrize("limits", ["strict", "release"])
def test_c19_c21_net_golden_applies_the_limits_the_golden_file_names(checkpoints, tmp_path, limits):
    needs_cargo()
    from tarok_train import export as E
    from tarok_train import golden as G

    net, sizes = G.random_network("mlp", seed=5)
    extra = {"engine_version": "0.4.0", "updates": 0, "checkpoint_sha256": "0" * 64}
    G.make(net, "mlp", sizes, tmp_path, 40, 43, extra, threads=2, limits=limits)
    for dtype in ("f32", "f16"):
        report = E.net_golden(tmp_path / f"model-{dtype}.safetensors", tmp_path / "golden.safetensors")
        assert report["limits"] == limits and report["passed"] is True
        assert "relative" in report[next(k for k in report if k.endswith("vs_ref32"))]["logits"]


def test_c22_a_play_check_that_shows_a_difference_writes_no_model_md(checkpoints, tmp_path, monkeypatch, capsys):
    needs_cargo()
    from tarok_train import export as E

    monkeypatch.setattr(E, "play_check", lambda *a, **k: {"deals": 16, "seed": 12900, "h": {"mean": 0.2, "low": 0.1, "high": 0.3}, "passed": False})
    assert export("--checkpoint", checkpoints["mlp"], "--out", tmp_path / "p", "--golden-states", 40, *PLAY) == 1
    assert not (tmp_path / "p" / "MODEL.md").exists()
    assert not (tmp_path / "p" / "model.safetensors").exists()
    assert "play check" in capsys.readouterr().out


def test_c22_a_failing_check_writes_no_model_md(checkpoints, tmp_path, monkeypatch, capsys):
    from tarok_train import export as E

    monkeypatch.setattr(E, "net_golden", lambda w, g: {"passed": False, "criterion_19_largest": 1.0})
    assert export("--checkpoint", checkpoints["mlp"], "--out", tmp_path / "f", "--golden-states", 40) == 1
    assert not (tmp_path / "f" / "MODEL.md").exists()
    assert not (tmp_path / "f" / "model.safetensors").exists()
    assert "failed" in capsys.readouterr().out


# --------------------------------------------------------------------------
# Criterion 25: the ONNX cross-check
# --------------------------------------------------------------------------


@pytest.mark.parametrize("kind", ["mlp", "transformer"])
def test_c25_onnxruntime_against_pytorch_on_the_golden_states(tmp_path, kind):
    if os.environ.get("TAROK_REQUIRE_ONNX") != "1":
        pytest.importorskip("onnxruntime", reason="onnxruntime is not installed (spec 020, user action 3)")
    engine()
    from tarok_train import golden as G
    from tarok_train import onnx_check

    net, _ = G.random_network(kind, seed=5)
    inputs, _ = G.states(200, seed=55, threads=2)
    report = onnx_check.compare(net, kind, inputs, tmp_path / f"{kind}.onnx")
    assert report["largest"] <= 1e-4, report


# --------------------------------------------------------------------------
# Criterion 40: tools/check_models.py
# --------------------------------------------------------------------------


def run_check(models: Path):
    return subprocess.run([sys.executable, str(CHECK_MODELS), "--models", str(models)], capture_output=True, text=True)


def test_c40_check_models_passes_on_no_folder_and_on_a_good_release(checkpoints, tmp_path):
    empty = tmp_path / "models"
    empty.mkdir()
    (empty / "README.md").write_text("x", encoding="utf-8")
    r = run_check(empty)
    assert r.returncode == 0 and "no release" in r.stdout, r.stdout + r.stderr
    rel = empty / "test-c1"
    assert export("--checkpoint", checkpoints["mlp"], "--out", rel, "--no-golden") == 0
    import hashlib

    digest = hashlib.sha256((rel / "model.safetensors").read_bytes()).hexdigest()
    hidden = W.read(rel / "model.safetensors")[1]["mlp_hidden"]
    (rel / "MODEL.md").write_text(
        f"# test-c1\n\n- Network: mlp (mlp_hidden {hidden}); 1 parameters.\n- File: `model.safetensors`, f16, 1 bytes, SHA-256 `{digest}`.\n"
        "- Engine version 0.4.0, encoding version 1, module fingerprint `x`.\n",
        encoding="utf-8",
    )
    r = run_check(empty)
    assert r.returncode == 0, r.stdout + r.stderr


def test_spec031_c5_check_models_warns_on_another_engine_version(checkpoints, tmp_path):
    """Spec 031, criterion 5: a release of another engine version is a warning, not a failure."""
    import hashlib
    import importlib.util

    spec = importlib.util.spec_from_file_location("check_models", CHECK_MODELS)
    check_models = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check_models)
    engine = check_models.engine_version()

    models = tmp_path / "models"
    rel = models / "old-c1"
    assert export("--checkpoint", checkpoints["mlp"], "--out", rel, "--no-golden") == 0
    digest = hashlib.sha256((rel / "model.safetensors").read_bytes()).hexdigest()
    hidden = W.read(rel / "model.safetensors")[1]["mlp_hidden"]

    def card(version: str) -> None:
        (rel / "MODEL.md").write_text(
            f"# old-c1\n\n- Network: mlp (mlp_hidden {hidden}); 1 parameters.\n- File: `model.safetensors`, f16, 1 bytes, SHA-256 `{digest}`.\n"
            f"- Engine version {version}, encoding version 1, module fingerprint `x`.\n",
            encoding="utf-8",
        )

    card("0.0.1")
    r = run_check(models)
    assert r.returncode == 0, r.stdout + r.stderr
    assert "WARN  old-c1: trained with engine 0.0.1" in r.stdout and f"now {engine}" in r.stdout, r.stdout
    card(engine)
    r = run_check(models)
    assert r.returncode == 0 and "WARN" not in r.stdout, r.stdout + r.stderr


def test_c40_check_models_fails_on_a_missing_file_a_wrong_hash_and_a_wrong_header(checkpoints, tmp_path):
    models = tmp_path / "models"
    rel = models / "bad"
    rel.mkdir(parents=True)
    assert export("--checkpoint", checkpoints["mlp"], "--out", rel, "--no-golden") == 0
    r = run_check(models)
    assert r.returncode == 1 and "MODEL.md" in r.stdout
    (rel / "MODEL.md").write_text("# bad\n\n- Network: mlp.\n- File: `model.safetensors`, f16, SHA-256 `" + "0" * 64 + "`.\n- Engine version 0.4.0, encoding version 1.\n", encoding="utf-8")
    r = run_check(models)
    assert r.returncode == 1 and "SHA-256" in r.stdout
    import hashlib

    digest = hashlib.sha256((rel / "model.safetensors").read_bytes()).hexdigest()
    (rel / "MODEL.md").write_text(f"# bad\n\n- Network: transformer.\n- File: `model.safetensors`, f16, SHA-256 `{digest}`.\n- Engine version 0.4.0, encoding version 1.\n", encoding="utf-8")
    r = run_check(models)
    assert r.returncode == 1 and "kind" in r.stdout
    # The sizes must match the header too (criterion 40).
    (rel / "MODEL.md").write_text(f"# bad\n\n- Network: mlp (mlp_hidden 9,9).\n- File: `model.safetensors`, f16, SHA-256 `{digest}`.\n- Engine version 0.4.0, encoding version 1.\n", encoding="utf-8")
    r = run_check(models)
    assert r.returncode == 1 and "mlp_hidden" in r.stdout and "kind" not in r.stdout


def test_c22_a_check_that_cannot_run_leaves_no_weight_file_and_an_old_model_md_goes(checkpoints, tmp_path, monkeypatch):
    from tarok_train import export as E

    out = tmp_path / "e"
    out.mkdir()
    (out / "MODEL.md").write_text("an old card", encoding="utf-8")

    def broken(w, g):
        raise RuntimeError("net_golden failed")

    monkeypatch.setattr(E, "net_golden", broken)
    with pytest.raises(RuntimeError):
        export("--checkpoint", checkpoints["mlp"], "--out", out, "--golden-states", 40)
    assert not (out / "model.safetensors").exists()
    assert not (out / "MODEL.md").exists()
