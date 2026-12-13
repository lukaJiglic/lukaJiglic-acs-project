"""Set the rule inputs of a checkpoint before a fine-tune with drawn rules (spec 036, criterion 16;
open point D).

A network trained on the Default saw only the Default's rule features: the G1 column of each
scoring toggle's Default value, and G2 at zero. The columns of the other values never got a
gradient and hold their first random values. Read as they are, a non-Default value would add an
untrained push to every decision.

This tool makes the network start as the base under every rule set. In the first layer that
reads the state, for each scoring toggle, every non-Default value's column is copied from its
Default value's column. The four G2 columns are set to zero. Under any rules the first layer then
gives what it gave under the Default. The first layers are the transformer's `state_proj`, the
MLP's first `trunk` layer and the critic's first layer. The rule features keep their places in
encoding version 2 (the suit order moves no rule feature), and the critic's features start with
the state's.

Run (cmd, from src\\train, venv active):

    python -m tarok_train.rule_inputs --checkpoint runs\\BASE\\checkpoint-001000.pt --out runs\\BASE\\checkpoint-001000-rules.pt

The output is the checkpoint with the actor's and the critic's weights changed and a note
`rule_inputs` added. Start the fine-tune from it with --init-from.
"""

from __future__ import annotations

import argparse
import hashlib
import sys
from pathlib import Path

import torch
from torch import nn

from . import contract as C
from .model import MLPNet, TransformerNet, build_critic, build_network
from .rules import DEFAULT_LETTERS, SCORING_TOGGLES

# The rule features of the state (spec 036, reading 13), as the engine writes them
# (`tarok_env.rule_slots()`; a test checks the two agree): G1 one-hot per scoring toggle, then
# G2: S14 b, S18 b, S40 b and the switch.
G1 = 1346
G2 = 1365
G1_WIDTHS = {"S15": 2, "S22": 2, "S25": 2, "S26": 2, "S28": 2, "S29": 2, "S31": 2, "S32": 3, "S33": 2}
G2_SLOTS = {"S14": G2, "S18": G2 + 1, "S40": G2 + 2, "S6": G2 + 3}


def rule_slots() -> list:
    """Every rule value with a feature of its own: (toggle, letter, feature), as the engine lists them."""
    slots, offset = [], G1
    for toggle in SCORING_TOGGLES:
        for value in range(G1_WIDTHS[toggle]):
            slots.append((toggle, "abc"[value], offset + value))
        offset += G1_WIDTHS[toggle]
    slots += [("S14", "b", G2_SLOTS["S14"]), ("S18", "b", G2_SLOTS["S18"]), ("S40", "b", G2_SLOTS["S40"]), ("S6", "a", G2_SLOTS["S6"])]
    return slots


def first_layers(net: nn.Module, critic: nn.Module) -> list:
    """The linear layers that read the state features: the actor's and the critic's."""
    if isinstance(net, TransformerNet):
        actor = net.state_proj
    elif isinstance(net, MLPNet):
        actor = net.trunk[0]
    else:
        raise TypeError(f"no rule inputs for a network of type {type(net).__name__}")
    layers = [actor, critic.net[0]]
    for layer in layers:
        if not isinstance(layer, nn.Linear) or layer.in_features < G2 + len(G2_SLOTS):
            raise TypeError("the first layer does not read the rule features")
    return layers


@torch.no_grad()
def set_rule_inputs(net: nn.Module, critic: nn.Module) -> None:
    """Copy each non-Default G1 column from its Default column and zero the G2 columns, in place."""
    slots = rule_slots()
    for layer in first_layers(net, critic):
        weight = layer.weight  # (out, in)
        for toggle in SCORING_TOGGLES:
            values = {letter: feature for t, letter, feature in slots if t == toggle}
            default = values[DEFAULT_LETTERS[toggle]]
            for letter, feature in values.items():
                if feature != default:
                    weight[:, feature] = weight[:, default]
        for feature in G2_SLOTS.values():
            weight[:, feature] = 0.0


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Set the rule inputs of a checkpoint (spec 036, criterion 16).")
    parser.add_argument("--checkpoint", required=True)
    parser.add_argument("--out", required=True, help="a new file; the checkpoint itself is never changed")
    args = parser.parse_args(argv)
    source, out = Path(args.checkpoint), Path(args.out)
    if out.exists() or out.resolve() == source.resolve():
        print(f"{out} exists: give a new file", file=sys.stderr)
        return 1
    data = torch.load(source, map_location="cpu", weights_only=True)
    cfg_model = data["config"]["model"]
    net = build_network(cfg_model, data["network"])
    critic = build_critic(cfg_model)
    net.load_state_dict(data["model"])
    critic.load_state_dict(data["critic"])
    set_rule_inputs(net, critic)
    data["model"] = net.state_dict()
    data["critic"] = critic.state_dict()
    data["rule_inputs"] = {"source": source.name, "source_sha256": sha256(source), "state_features": C.STATE_FEATURES}
    out.parent.mkdir(parents=True, exist_ok=True)
    torch.save(data, out)
    print(f"wrote {out}: the rule inputs of {source.name} set (non-Default G1 columns copied, G2 zero)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
