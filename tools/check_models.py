"""Check the releases under models/ (spec 020, criterion 40). Standard library only.

Run (cmd, from the repo root):

    python tools\\check_models.py

Every folder under models/ must hold `model.safetensors` and `MODEL.md`. The SHA-256
that MODEL.md gives for the weight file must match the file. The file's header must match
MODEL.md: the format (tarok-weights, version 1), the network kind, its sizes and the encoding version.
With no release folder the check passes and says so. Exit code 0 when everything holds,
1 when something does not.

A release trained with another engine version than the one in src/engine/Cargo.toml gets a
warning, not a failure (spec 031, criterion 5): the rules may have changed since, as with
35 points plus a card in engine 0.5.0 (D197). It still plays.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SIZE_KEYS = {"transformer": ("width", "layers", "heads", "feed_forward"), "mlp": ("mlp_hidden",)}


def header(path: Path) -> dict:
    with open(path, "rb") as handle:
        (length,) = struct.unpack("<Q", handle.read(8))
        return json.loads(handle.read(length))


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def engine_version(cargo: Path = ROOT / "src" / "engine" / "Cargo.toml") -> str:
    """The engine version in the engine crate's Cargo.toml."""
    match = re.search(r'^version = "([^"]+)"', cargo.read_text(encoding="utf-8"), re.MULTILINE)
    return match.group(1) if match else "unknown"


def engine_warning(folder: Path, engine: str) -> str:
    """A warning when MODEL.md names another engine version than `engine`; empty if the same."""
    card = folder / "MODEL.md"
    if not card.is_file():
        return ""
    found = re.search(r"Engine version ([0-9]+(?:\.[0-9]+)*)", card.read_text(encoding="utf-8"))
    trained = found.group(1) if found else "unknown"
    if trained == engine:
        return ""
    return (
        f"{folder.name}: trained with engine {trained}; the engine is now {engine}. "
        "The rules may differ (see src/engine/README.md); it still plays."
    )


def check_release(folder: Path) -> list:
    problems = []
    weights, card = folder / "model.safetensors", folder / "MODEL.md"
    for needed in (weights, card):
        if not needed.is_file():
            problems.append(f"{folder.name}: {needed.name} is missing")
    if problems:
        return problems
    text = card.read_text(encoding="utf-8")
    file_line = next((line for line in text.splitlines() if line.startswith("- File:")), "")
    match = re.search(r"SHA-256 `([0-9a-f]{64})`", file_line)
    if not match:
        problems.append(f"{folder.name}: MODEL.md gives no SHA-256 for model.safetensors on its '- File:' line")
    elif match.group(1) != sha256(weights):
        problems.append(f"{folder.name}: the SHA-256 in MODEL.md does not match model.safetensors")
    try:
        meta = header(weights).get("__metadata__", {})
    except (OSError, ValueError, struct.error) as error:
        return problems + [f"{folder.name}: model.safetensors has no readable header ({error})"]
    if meta.get("format") != "tarok-weights" or meta.get("format_version") != "1":
        problems.append(f"{folder.name}: the header's format is not tarok-weights version 1")
    network = re.search(r"^- Network: (\w+) \(([^)]*)\)", text, re.MULTILINE)
    if not network or network.group(1) != meta.get("kind"):
        problems.append(f"{folder.name}: MODEL.md's network kind does not match the header's kind ({meta.get('kind')})")
    else:
        # The sizes, as the header writes them: "width 256, layers 4, ..." or "mlp_hidden 512,512,256".
        keys = SIZE_KEYS.get(meta.get("kind"), ())
        written = dict(part.strip().split(" ", 1) for part in re.split(r", (?=[a-z_]+ )", network.group(2)) if " " in part.strip())
        for key in keys:
            if written.get(key) != meta.get(key):
                problems.append(f"{folder.name}: MODEL.md's {key} ({written.get(key)}) does not match the header's ({meta.get(key)})")
    encoding = re.search(r"encoding version (\d+)", text)
    if not encoding or encoding.group(1) != meta.get("encoding_version"):
        problems.append(f"{folder.name}: MODEL.md's encoding version does not match the header's ({meta.get('encoding_version')})")
    return problems


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Check the releases under models/ (spec 020, criterion 40).")
    parser.add_argument("--models", default=str(ROOT / "models"))
    args = parser.parse_args(argv)
    models = Path(args.models)
    folders = sorted(p for p in models.iterdir() if p.is_dir()) if models.is_dir() else []
    if not folders:
        print(f"{models}: no release folder; nothing to check")
        return 0
    problems = [p for folder in folders for p in check_release(folder)]
    engine = engine_version()
    for warning in filter(None, (engine_warning(folder, engine) for folder in folders)):
        print(f"WARN  {warning}")
    for problem in problems:
        print(f"FAIL  {problem}")
    if problems:
        return 1
    print(f"{len(folders)} release folder(s) checked: " + ", ".join(f.name for f in folders))
    return 0


if __name__ == "__main__":
    sys.exit(main())
