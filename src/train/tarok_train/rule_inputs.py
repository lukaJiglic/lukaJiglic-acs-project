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

Spec 037, reading 2 (`--new-actions`): the inputs and outputs of odprti berač and barvni valat
start from their neighbours. Each new input copies the input of the closest decision the network
knows, or starts at zero (`NEW_TOKENS`, `NEW_STATE`, `ZERO_STATE`). The policy outputs of slots 10
and 89 copy slots 8 and 81 with a bias of -ln 10, a tenth as likely at the start; their Q outputs
copy the same slots. This mode leaves the rule features of spec 036 alone: its base, spec 036's
check run, has trained them.

Run (cmd, from src\\train, venv active):

    python -m tarok_train.rule_inputs --checkpoint runs\\BASE\\checkpoint-001000.pt --out runs\\BASE\\checkpoint-001000-rules.pt

and for spec 037:

    python -m tarok_train.rule_inputs --new-actions --checkpoint runs\\BASE\\checkpoint-001000.pt --out runs\\BASE\\checkpoint-001000-new-actions.pt

The output is the checkpoint with the actor's and the critic's weights changed and a note
`rule_inputs` (or `new_action_inputs`) added. Start the fine-tune from it with --init-from.
"""

from __future__ import annotations

import argparse
import hashlib
import math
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


# Spec 037, reading 2. Event tokens (field 0; docs/encoding.md section 3): new -> source, or None
# for a row of zeros.
NEW_TOKENS = {
    12: 10,  # BID odprti berač <- BID berač
    25: 23,  # CONTRACT odprti berač <- CONTRACT berač
    26: 27,  # CONTRACT barvni valat <- CONTRACT valat
    158: 150,  # ANNOUNCE_BARVNI_VALAT <- ANNOUNCE valat
    267: None,  # HAND_SHOWN: no neighbour
}
# State features (section 4): new -> source; and the features that start at zero.
NEW_STATE = {720: 718, 721: 722}  # B2 odprti berač <- berač; B2 barvni valat <- valat
D3 = 868  # the raise was made
ZERO_STATE = (D3, G2_SLOTS["S6"])
# Action slots (section 5): new -> source. The policy bias of a new slot is the source's minus
# ln 10.
NEW_SLOTS = {10: 8, 89: 81}  # odprti berač <- berač; the raise <- announce valat
NEW_BIAS = -math.log(10.0)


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


@torch.no_grad()
def set_new_action_inputs(net: nn.Module, critic: nn.Module) -> None:
    """Spec 037, reading 2, in place: the new tokens, state columns and outputs from their sources."""
    if isinstance(net, TransformerNet):
        events = net.fields[0].weight  # (288, width)
        for new, source in NEW_TOKENS.items():
            if source is None:
                events[new] = 0.0
            else:
                events[new] = events[source]
    for layer in first_layers(net, critic):
        weight = layer.weight
        for new, source in NEW_STATE.items():
            weight[:, new] = weight[:, source]
        for feature in ZERO_STATE:
            weight[:, feature] = 0.0
    heads = net.heads
    for new, source in NEW_SLOTS.items():
        heads.policy.weight[new] = heads.policy.weight[source]
        heads.policy.bias[new] = heads.policy.bias[source] + NEW_BIAS
        heads.q.weight[new] = heads.q.weight[source]
        heads.q.bias[new] = heads.q.bias[source]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Set the rule inputs of a checkpoint (spec 036, criterion 16).")
    parser.add_argument("--checkpoint", required=True)
    parser.add_argument("--out", required=True, help="a new file; the checkpoint itself is never changed")
    parser.add_argument("--new-actions", action="store_true",
                        help="spec 037, reading 2: start the inputs and outputs of the two new contracts "
                             "from their neighbours; the rule features are left alone")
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
    note = {"source": source.name, "source_sha256": sha256(source), "state_features": C.STATE_FEATURES}
    if args.new_actions:
        set_new_action_inputs(net, critic)
        data["new_action_inputs"] = note
    else:
        set_rule_inputs(net, critic)
        data["rule_inputs"] = note
    data["model"] = net.state_dict()
    data["critic"] = critic.state_dict()
    out.parent.mkdir(parents=True, exist_ok=True)
    torch.save(data, out)
    if args.new_actions:
        print(f"wrote {out}: the new actions of {source.name} start from their neighbours (spec 037)")
    else:
        print(f"wrote {out}: the rule inputs of {source.name} set (non-Default G1 columns copied, G2 zero)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
