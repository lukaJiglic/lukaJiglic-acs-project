"""The ONNX cross-check of spec 020 (criterion 25; D54): the networks exported to ONNX
from PyTorch, onnxruntime on the CPU against PyTorch on the golden states, at most 1e-4.

The transformer is exported over all 128 token positions with the state token after
them: `PrefixAll`. A causal mask lets the state token see only the tokens before it, so
the padding positions after the decision's tokens change nothing. Its outputs equal
`forward_prefix`; the check compares onnxruntime with `forward_prefix` itself.

Needs `onnx`, `onnxscript` and `onnxruntime` (spec 020, user action 3).
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
import torch

from . import contract as C
from . import golden as G

OUTPUT_NAMES = ["logits", "q", "value", "partner", "cards"]


class PrefixAll(torch.nn.Module):
    """forward_prefix with a fixed shape: every row has 128 token positions and the state
    token at position n_tokens. Positions after the state token are masked out by the
    causal mask, so they need no special value."""

    def __init__(self, net):
        super().__init__()
        self.net = net

    def forward(self, tokens, n_tokens, state, mask):
        net = self.net
        b = tokens.shape[0]
        x = net.embed_tokens(tokens)  # (b, 128, width)
        x = torch.cat([x, x.new_zeros(b, 1, net.width)], dim=1)
        positions = torch.arange(C.MAX_TOKENS + 1, device=tokens.device)[None, :, None]
        is_state = positions == n_tokens[:, None, None]
        x = torch.where(is_state, net.embed_state(state).unsqueeze(1), x)
        for block in net.blocks:
            x = block(x, causal=True)
        h = (x * is_state).sum(dim=1)
        o = net.heads(net.norm(h), mask)
        return o.logits, o.q, o.value, o.partner, o.cards.reshape(b, -1)


class MlpAll(torch.nn.Module):
    def __init__(self, net):
        super().__init__()
        self.net = net

    def forward(self, state, mask):
        o = self.net(state, mask)
        return o.logits, o.q, o.value, o.partner, o.cards.reshape(state.shape[0], -1)


def compare(net, kind: str, inputs: dict, path: Path) -> dict:
    """Exports `net`, runs onnxruntime on the inputs, and returns the largest difference to PyTorch."""
    import onnxruntime as ort

    net = net.float().cpu().eval()
    tokens = torch.from_numpy(inputs["tokens"].astype(np.int64))
    n_tokens = torch.from_numpy(inputs["n_tokens"].astype(np.int64))
    state = torch.from_numpy(inputs["state"].astype(np.float32))
    mask = torch.from_numpy(inputs["mask"].astype(bool))
    if kind == "transformer":
        module, args, names = PrefixAll(net), (tokens[:2], n_tokens[:2], state[:2], mask[:2]), ["tokens", "n_tokens", "state", "mask"]
    else:
        module, args, names = MlpAll(net), (state[:2], mask[:2]), ["state", "mask"]
    batch = torch.export.Dim("batch")
    dynamic = {name: {0: batch} for name in names}
    torch.onnx.export(module, args, str(path), input_names=names, output_names=OUTPUT_NAMES, dynamic_shapes=dynamic, dynamo=True)
    session = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
    feeds = {"tokens": tokens.numpy(), "n_tokens": n_tokens.numpy(), "state": state.numpy(), "mask": mask.numpy()}
    got = session.run(OUTPUT_NAMES, {name: feeds[name] for name in names})
    reference = G.outputs(net, kind, inputs)
    largest, worst = 0.0, None
    for name, value in zip(OUTPUT_NAMES, got):
        ref = reference[name]
        finite = np.isfinite(ref)
        if not np.array_equal(np.isneginf(value), np.isneginf(ref)):
            return {"largest": float("inf"), "output": name, "reason": "-inf at other slots"}
        d = float(np.abs(value[finite] - ref[finite]).max()) if finite.any() else 0.0
        if d > largest:
            largest, worst = d, name
    return {"largest": largest, "output": worst, "states": len(inputs["n_tokens"])}
