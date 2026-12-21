"""Export a checkpoint's actor network as a weight file (spec 020, criteria 1 to 4, 22, 39).

Run (cmd, from the repo root, venv active; needs cargo for the golden check):

    python -m tarok_train.export --checkpoint src\\train\\runs\\<run>\\checkpoint-006000.pt --out models\\tarok-c1 --name tarok-c1

Writes `<out>/model.safetensors` (f16 by default; `--dtype f32` for tests) with the actor
only: no critic, optimiser, frozen network or pool. Tensor names are those of the
PyTorch state_dict. The header's metadata holds the format, the network's kind and
sizes, the encoding and its sizes, the activation, the LayerNorm epsilon, the engine
version, the update count and the checkpoint's SHA-256 (criterion 2).

Then the golden check (criterion 22): 10,000 golden states (`golden.py`), the Rust
forward pass through `net_golden` with the f32 and the f16 file, against PyTorch
(criteria 19 to 21, with the release limits of D186). Then the play check (D186 B): the
f16-rounded network against the original on 10,000 deals in eight seatings; the 95%
interval of h must hold 0. When all pass, `<out>/MODEL.md` is written as a draft
(criterion 39); when one fails, no MODEL.md is written, the weight file is removed and the exit code is 1.
`--no-golden` skips the checks and the MODEL.md (for tests). `--dtype f32` runs the golden
check only and writes no MODEL.md: a release is f16. An existing MODEL.md in the folder is
removed first, as it describes the file being replaced; a filled one must be filled again.

A run of spec 043 (`tarok_train.bid_learn`) writes no checkpoint: its weight file, f16 already,
is given as `--checkpoint`. Rounding changes nothing there, so the play check is left out.

Refused with one line and exit code 2: a checkpoint of the mock environment; an
encoding version other than 1; an unknown network kind; an output folder that already
holds a model.safetensors, unless `--overwrite` is given (criterion 4).
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import torch

from . import contract as C
from . import golden as G
from . import rules as R
from . import weights as W
from .model import build_network

ENGINE_DIR = Path(__file__).resolve().parents[2] / "engine"
ROOT = Path(__file__).resolve().parents[3]


def refuse(message: str) -> int:
    print(message)
    return 2


def from_search_learn(data: dict):
    """(checkpoint data, None) or (None, reason) for a checkpoint of `tarok_train.search_learn` (spec
    042). The run started from a weight file: the sizes, the versions and the trained rules are that
    file's. Its measured rules are not: they were measured of another network."""
    if data["variant"] != "one":
        return None, f"the checkpoint holds the variant '{data['variant']}', more than one network: only 'one' is exported as a release"
    run = data["config"]["run"]
    _, meta = W.load_network(ROOT / run["model"])
    kind, sizes = W.sizes_from_metadata(meta)
    if kind != "transformer":
        return None, f"the checkpoint started from a network of kind '{kind}': a run of spec 042 is a transformer"
    prefix = "main."
    return {
        **from_metadata(meta, kind, sizes, f"s042-{data['variant']}", int(run["seed"])),
        "updates": int(data["steps"]),
        "model": {name[len(prefix):]: value for name, value in data["state"].items() if name.startswith(prefix)},
        "started_from": f"Started from `{run['model']}`, SHA-256 `{G.sha256(ROOT / run['model'])}`. {int(data['steps']):,} steps on the labels of the search (spec 042).",
    }, None


def from_metadata(meta: dict, kind: str, sizes: dict, name: str, seed: int) -> dict:
    """What a checkpoint holds beside its weights, from the header of the weight file a run started from."""
    return {
        "config": {
            "model": {
                **sizes,
                "policy_init_scale": 1.0,  # not used: the weights are loaded over it
                "encoding_version": int(meta["encoding_version"]),
                "cache_initial_tokens": 32,  # speed of the play check only, as in the configs
                "act_bucket_tokens": 8,
            },
            "env": {"kind": "engine"},
            "run": {"name": name, "seed": seed},
        },
        "network": kind,
        "encoding_version": int(meta["encoding_version"]),
        "engine_version": meta["engine_version"],
        R.TRAINED_KEY: {toggle: list(letters) for toggle, letters in R.from_text(meta[R.TRAINED_KEY]).items()},
    }


def from_bid_learn(path: Path):
    """(checkpoint data, None) or (None, reason) for the weight file of `tarok_train.bid_learn` (spec 043)."""
    from .bid_learn import CHANGED

    try:
        net, meta = W.load_network(path)
    except Exception as error:  # whatever the reader says: not one of ours
        return None, f"the checkpoint cannot be read: {path} is not a weight file of this project ({type(error).__name__})"
    if not meta.get("changed", "").startswith(CHANGED):
        return None, f"{path} is a weight file, but not one of a run of spec 043: give the run's checkpoint"
    kind, sizes = W.sizes_from_metadata(meta)
    run = path.resolve().parent.parent.name  # RUN/weights/main.safetensors
    return {
        **from_metadata(meta, kind, sizes, run, 0),
        "updates": int(meta["updates"]),
        "model": net.state_dict(),
        "started_from": f"Only the 13 bid rows of the policy differ from the weight file the run started from, SHA-256 `{meta['checkpoint_sha256']}` (spec 043).",
    }, None


def load(path: Path):
    """(checkpoint data, None) or (None, reason)."""
    if not path.is_file():
        return None, f"the checkpoint cannot be read: there is no file {path}"
    if path.suffix == ".safetensors":
        return from_bid_learn(path)
    try:
        data = torch.load(path, map_location="cpu", weights_only=True)
    except Exception as error:  # whatever the unpickler says: not one of ours
        return None, f"the checkpoint cannot be read: {path} is not a checkpoint of tarok_train.train ({type(error).__name__})"
    if isinstance(data, dict) and {"variant", "state", "config", "steps"} <= data.keys():
        return from_search_learn(data)
    if not isinstance(data, dict) or any(k not in data for k in ("config", "network", "updates", "model", "encoding_version")):
        return None, f"the checkpoint cannot be read: {path} is not a checkpoint of tarok_train.train"
    kind = data["config"].get("env", {}).get("kind")
    if kind != "engine":
        return None, f"the checkpoint comes from a run on the {kind} environment: only runs on the engine are exported"
    if data["encoding_version"] not in C.ENCODING_VERSIONS:
        return None, f"the checkpoint was made for encoding version {data['encoding_version']}; the export writes versions {C.ENCODING_VERSIONS}"
    if data["network"] not in ("transformer", "mlp"):
        return None, f"the checkpoint holds an unknown network kind '{data['network']}': use transformer or mlp"
    return data, None


def network_of(data: dict):
    net = build_network(data["config"]["model"], data["network"])
    net.load_state_dict(data["model"])
    return net.float().cpu().eval()


def net_golden(weights: Path, golden: Path) -> dict:
    """Runs the Rust comparison (criteria 19 to 21) and returns its JSON report."""
    result = subprocess.run(
        ["cargo", "run", "--quiet", "--release", "--bin", "net_golden", "--", "--weights", str(weights), "--golden", str(golden)],
        cwd=ENGINE_DIR,
        capture_output=True,
        text=True,
    )
    if result.returncode == 2 or not result.stdout.strip():
        raise RuntimeError(f"net_golden failed: {result.stderr.strip()[-2000:]}")
    return json.loads(result.stdout)


def play_check(net, data: dict, deals: int, tables: int, seed: int, threads: int, device: str) -> dict:
    """D186 B: the f16-rounded network (A) against the original (B), `deals` deals in the eight
    seatings of D25. No difference is shown when the 95% interval of h holds 0."""
    from .evaluate import NetworkPlayer, match, network_agent

    if device == "auto":
        device = "cuda" if torch.cuda.is_available() else "cpu"
    cfg_model = data["config"]["model"]
    training_seed = data["config"]["run"]["seed"]
    original = net.to(device).eval()
    rounded = W.rounded_to_f16(net).to(device).eval()
    player_a = NetworkPlayer(network_agent(rounded, cfg_model, device, seed), "f16-rounded", training_seed)
    player_b = NetworkPlayer(network_agent(original, cfg_model, device, seed + 1), "original", training_seed)
    with torch.no_grad():
        result = match(player_a, player_b, deals, tables, seed, threads)
    h = result["statistics"]["h"]
    net.cpu()
    return {"deals": deals, "seed": seed, "h": {k: h[k] for k in ("mean", "low", "high")}, "passed": h["low"] <= 0.0 <= h["high"]}


def model_md(name: str, data: dict, checkpoint: Path, out: Path, kind: str, sizes: dict, parameters: int, golden_report: dict, f32: dict, f16: dict, play: dict) -> str:
    weight_file = out / "model.safetensors"
    size = weight_file.stat().st_size
    run_info = checkpoint.parent / "run-info.json"
    config_file = json.loads(run_info.read_text(encoding="utf-8")).get("config_file") if run_info.exists() else None
    # The sizes as the header writes them, so check_models.py can compare the two.
    sizes_text = ", ".join(f"{k} {','.join(map(str, v)) if isinstance(v, (list, tuple)) else v}" for k, v in sizes.items())
    folder = checkpoint.parent.name
    if checkpoint.suffix == ".safetensors":  # RUN/weights/main.safetensors
        folder = f"{checkpoint.resolve().parent.parent.name}/{folder}"
    lines = [
        f"# {name}",
        "",
        f"Draft written by `python -m tarok_train.export` on {dt.date.today().isoformat()} (spec 020, criterion 39). The evaluation fields are filled by the person who releases it, from the evaluation files.",
        "",
        "## Weights",
        "",
        f"- Network: {kind} ({sizes_text}); {parameters:,} parameters.",
        f"- File: `model.safetensors`, f16, {size:,} bytes, SHA-256 `{G.sha256(weight_file)}`.",
        "- Format: safetensors, metadata `format` = tarok-weights, version 1 (spec 020, criterion 2).",
        "",
        "## Source",
        "",
        f"- Checkpoint: `{checkpoint.name}` in `{folder}`, SHA-256 `{G.sha256(checkpoint)}`.",
        f"- Config file: `{config_file or data['config']['run']['name']}`.",
        f"- Engine version {data.get('engine_version')}, encoding version {data['encoding_version']}, module fingerprint `{data.get('engine_sources')}`.",
        f"- Rules (spec 036): trained `{R.to_text(R.model_rules(data)[0])}`; measured `{R.to_text(R.model_rules(data)[1])}`.",
        (
            f"- {data['started_from']}"
            if "started_from" in data
            else f"- Updates: {data['updates']:,}. Decisions of the trained network's seats: {data.get('decisions', 0):,}; of past checkpoints' seats: {data.get('frozen_decisions', 0):,}."
        ),
        "",
        "## Golden check (criteria 19 to 21)",
        "",
        f"- {golden_report['states']:,} golden states, seed {golden_report['state_seed']}, plus 3 synthetic; per phase: "
        + ", ".join(f"{k} {v}" for k, v in golden_report["per_phase"].items())
        + f"; the longest has {golden_report['longest_tokens']} tokens.",
        f"- Limits: {f16['limits']} (D186, D187).",
        f"- Rust f32 against PyTorch f32: largest difference {f32['criterion_19_largest']:.3g}; relative {f32['criterion_19_largest_relative']:.3g} "
        "(relative limit 2e-3: difference / max(1, |value|)).",
        f"- Rust f16 against PyTorch with f16 weights: {f16['criterion_20_largest']:.3g}; relative {f16['criterion_20_largest_relative']:.3g} (relative limit 2e-3).",
        f"- Rust f16 against PyTorch f32: {f16['criterion_21_largest']:.3g}; same most likely action in "
        f"{f16['criterion_21_same_action_share']:.2%} of the states (at least 99.9%); largest probability difference "
        f"{f16['criterion_21_largest_probability_diff']:.3g}.",
        "",
        "## Play check (D186 B)",
        "",
        (
            "- Not played: the source's weights are f16 already, so the release and its source are the same numbers."
            if play is None
            else f"- The f16-rounded network against the original: {play['deals']:,} deals in eight seatings, seed {play['seed']}. "
            f"h {play['h']['mean']:+.4f} ({play['h']['low']:+.4f} to {play['h']['high']:+.4f}): "
            + ("no difference shown." if play["passed"] else "a difference is shown.")
        ),
        "",
        "## Evaluation",
        "",
        "- (to fill in from the evaluation files)",
        "",
        "## Licence",
        "",
        "- (to fill in)",
        "",
    ]
    return "\n".join(lines)


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Export a checkpoint's actor as a weight file (spec 020).")
    parser.add_argument("--checkpoint", required=True)
    parser.add_argument("--out", required=True, help="a folder; gets model.safetensors (and MODEL.md after the golden check)")
    parser.add_argument("--dtype", choices=("f16", "f32"), default="f16")
    parser.add_argument("--overwrite", action="store_true")
    parser.add_argument("--name", default=None, help="the release's name for MODEL.md (default: the folder's name)")
    parser.add_argument("--golden-states", type=int, default=10_000, help="criterion 22: 10,000 at every export")
    parser.add_argument("--state-seed", type=int, default=20_020)
    parser.add_argument("--no-golden", action="store_true", help="skip the golden check, the play check and MODEL.md")
    parser.add_argument("--play-deals", type=int, default=10_000, help="D186 B: deals of the play check, each in eight seatings")
    parser.add_argument("--play-tables", type=int, default=2_000, help="tables per chunk of the play check")
    parser.add_argument("--play-seed", type=int, default=12_900)
    parser.add_argument("--device", default="auto", help="for the play check: auto, cuda or cpu")
    parser.add_argument("--threads", type=int, default=6)
    parser.add_argument(
        "--measured", nargs="+", default=[], metavar="VALUE",
        help="spec 036, criterion 31: rule values that passed the evaluation, as S14b; each must be a trained one",
    )
    args = parser.parse_args(argv)

    checkpoint = Path(args.checkpoint)
    data, reason = load(checkpoint)
    if data is None:
        return refuse(reason)
    out = Path(args.out)
    if (out / "model.safetensors").exists() and not args.overwrite:
        return refuse(f"{out / 'model.safetensors'} exists: it is replaced only with --overwrite")
    kind = data["network"]
    net = network_of(data)
    sizes = W.sizes_of(data["config"]["model"], kind)
    meta = W.metadata_for(
        kind, sizes, data.get("engine_version"), data["updates"], G.sha256(checkpoint), data["encoding_version"]
    )
    # Spec 036, criterion 15: the rule values the weights were trained on, and those measured.
    # A checkpoint from before spec 036 has neither: the Default.
    trained, measured = R.model_rules(data)
    for value in args.measured:
        toggle, letter = value[:-1], value[-1:]
        if toggle not in (*R.PLAY_TOGGLES, "S6"):  # spec 036, reading 14
            return refuse(f"--measured {value}: only play-changing values and the switch are measured")
        if letter not in trained[toggle]:
            return refuse(f"--measured {value}: not a value the checkpoint was trained on")
        measured = R.merged(measured, {toggle: [letter]})
    data[R.MEASURED_KEY] = measured  # MODEL.md reads it from here
    meta[R.TRAINED_KEY] = R.to_text(trained)
    meta[R.MEASURED_KEY] = R.to_text(measured)
    out.mkdir(parents=True, exist_ok=True)
    # An old MODEL.md describes the old file: it goes, and a new draft is written if the checks pass.
    (out / "MODEL.md").unlink(missing_ok=True)
    dtype = np.float16 if args.dtype == "f16" else np.float32
    W.write(out / "model.safetensors", W.state_dict_arrays(net, dtype), meta)
    parameters = sum(p.numel() for p in net.parameters())
    print(f"wrote {out / 'model.safetensors'}: {kind}, {args.dtype}, {parameters:,} parameters")
    if args.no_golden:
        return 0
    try:
        return checked(args, data, checkpoint, out, net, kind, sizes, meta, parameters)
    except BaseException:
        # A check that cannot run leaves no weight file behind, as a failed one.
        (out / "model.safetensors").unlink(missing_ok=True)
        raise


def checked(args, data, checkpoint, out, net, kind, sizes, meta, parameters) -> int:
    """The golden check, the play check and MODEL.md (criteria 22 and 39; D186)."""
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        extra = {"engine_version": data.get("engine_version"), "updates": data["updates"], "checkpoint_sha256": meta["checkpoint_sha256"]}
        report = G.make(net, kind, sizes, tmp, args.golden_states, args.state_seed, extra, args.threads, limits="release")
        f32 = net_golden(tmp / "model-f32.safetensors", tmp / "golden.safetensors")
        f16 = net_golden(tmp / "model-f16.safetensors", tmp / "golden.safetensors")
    print(json.dumps({"golden": report, "f32": f32, "f16": f16}, indent=1))
    if not (f32["passed"] and f16["passed"]):
        (out / "model.safetensors").unlink()
        print("the golden check failed: no MODEL.md is written, and the weight file is removed")
        return 1
    if args.dtype != "f16":
        return 0
    # A network that rounding leaves as it is would play itself, and chance alone fails one such match in twenty.
    rounded = W.rounded_to_f16(net).state_dict()
    same = all(torch.equal(value.float().cpu(), rounded[key]) for key, value in net.state_dict().items())
    play = None if same else play_check(net, data, args.play_deals, args.play_tables, args.play_seed, args.threads, args.device)
    print(json.dumps({"play_check": play}, indent=1))
    if play is not None and not play["passed"]:
        (out / "model.safetensors").unlink()
        print("the play check shows a difference between the f16-rounded and the original network: no MODEL.md is written, and the weight file is removed")
        return 1
    (out / "MODEL.md").write_text(model_md(args.name or out.name, data, checkpoint, out, kind, sizes, parameters, report, f32, f16, play), encoding="utf-8")
    print(f"wrote {out / 'MODEL.md'} (a draft: fill in the evaluation and the licence)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
