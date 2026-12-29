"""The weight file of spec 020 (D177 A, D185): safetensors, written and read here with
NumPy only, the same format as `src/engine/src/net/weights.rs` reads.

Layout: 8 bytes, the header's length (little-endian u64); the header, JSON: per tensor
{"dtype", "shape", "data_offsets": [start, end]} and "__metadata__", a map of strings;
then the tensors' little-endian bytes. The header is padded with spaces to a multiple
of 8 bytes. Golden files (spec 020, criterion 17) use the same format.

The metadata of a weight file (criterion 2) has the keys of `metadata_for`. A network
is rebuilt from the file alone with `load_network` (criterion 3).
"""

from __future__ import annotations

import json
import struct
from pathlib import Path

import numpy as np
import torch

from . import contract as C
from .model import MLPNet, TransformerNet

FORMAT = "tarok-weights"
FORMAT_VERSION = "1"
DTYPES = {"F32": np.float32, "F16": np.float16, "I32": np.int32, "I16": np.int16, "I8": np.int8, "U8": np.uint8}
NAMES = {np.dtype(v): k for k, v in DTYPES.items()}


def write(path, tensors: dict, metadata: dict | None = None) -> None:
    """tensors: name -> NumPy array (float32, float16, int32, int16, int8 or uint8), in this order."""
    header, offset, blobs = {}, 0, []
    if metadata:
        header["__metadata__"] = {str(k): str(v) for k, v in metadata.items()}
    for name, array in tensors.items():
        array = np.ascontiguousarray(array)
        if array.dtype not in NAMES:
            raise ValueError(f"{name}: dtype {array.dtype} is not written here")
        blob = array.astype(array.dtype.newbyteorder("<"), copy=False).tobytes()
        header[name] = {"dtype": NAMES[array.dtype], "shape": list(array.shape), "data_offsets": [offset, offset + len(blob)]}
        offset += len(blob)
        blobs.append(blob)
    text = json.dumps(header, separators=(",", ":")).encode("utf-8")
    text += b" " * (-len(text) % 8)
    with open(path, "wb") as handle:
        handle.write(struct.pack("<Q", len(text)))
        handle.write(text)
        for blob in blobs:
            handle.write(blob)


def read(path) -> tuple:
    """(tensors: name -> NumPy array, metadata: dict of strings)."""
    data = Path(path).read_bytes()
    if len(data) < 8:
        raise ValueError(f"{path}: not a safetensors file (shorter than 8 bytes)")
    (length,) = struct.unpack("<Q", data[:8])
    if 8 + length > len(data):
        raise ValueError(f"{path}: not a safetensors file (the header runs past the end)")
    header = json.loads(data[8 : 8 + length])
    body = data[8 + length :]
    metadata = header.pop("__metadata__", {})
    tensors = {}
    for name, entry in header.items():
        start, end = entry["data_offsets"]
        dtype = np.dtype(DTYPES[entry["dtype"]]).newbyteorder("<")
        tensors[name] = np.frombuffer(body[start:end], dtype=dtype).reshape(entry["shape"]).astype(dtype.newbyteorder("="))
    return tensors, metadata


def sizes_of(cfg_model: dict, kind: str) -> dict:
    if kind == "transformer":
        return {k: cfg_model[k] for k in ("width", "layers", "heads", "feed_forward")}
    if kind == "mlp":
        return {"mlp_hidden": list(cfg_model["mlp_hidden"])}
    raise ValueError(f"unknown network kind '{kind}': use 'transformer' or 'mlp'")


def metadata_for(
    kind: str,
    sizes: dict,
    engine_version: str,
    updates: int,
    checkpoint_sha256: str,
    encoding_version: int = C.ENCODING_VERSION,
) -> dict:
    """The header metadata of criterion 2, with the same keys and texts as the Rust side.

    encoding_version: the version the network reads, 1 or 2 (spec 034).
    """
    if encoding_version not in C.ENCODING_VERSIONS:
        raise ValueError(f"no encoding version {encoding_version}: the versions are {C.ENCODING_VERSIONS}")
    meta = {
        "format": FORMAT,
        "format_version": FORMAT_VERSION,
        "encoding_version": str(encoding_version),
        "token_field_sizes": ",".join(str(s) for s in C.TOKEN_FIELD_SIZES),
        "state_features": str(C.STATE_FEATURES),
        "actions": str(C.N_ACTIONS),
        "max_tokens": str(C.MAX_TOKENS),
        "score_parts": str(C.N_SCORE_PARTS),
        "engine_version": str(engine_version),
        "updates": str(int(updates)),
        "checkpoint_sha256": checkpoint_sha256,
        "kind": kind,
    }
    if kind == "transformer":
        meta.update({k: str(sizes[k]) for k in ("width", "layers", "heads", "feed_forward")})
        meta["activation"] = "gelu-erf"
        meta["layer_norm_eps"] = "1e-05"
    else:
        meta["mlp_hidden"] = ",".join(str(s) for s in sizes["mlp_hidden"])
        meta["activation"] = "relu"
    return meta


def network_from_sizes(kind: str, sizes: dict) -> torch.nn.Module:
    """An untrained network of these sizes. The policy head's first scale does not matter: the weights are loaded over it."""
    if kind == "transformer":
        return TransformerNet(sizes["width"], sizes["layers"], sizes["heads"], sizes["feed_forward"], 1.0)
    if kind == "mlp":
        return MLPNet(list(sizes["mlp_hidden"]), 1.0)
    raise ValueError(f"unknown network kind '{kind}'")


def sizes_from_metadata(meta: dict) -> tuple:
    kind = meta["kind"]
    if kind == "transformer":
        return kind, {k: int(meta[k]) for k in ("width", "layers", "heads", "feed_forward")}
    if kind == "mlp":
        return kind, {"mlp_hidden": [int(s) for s in meta["mlp_hidden"].split(",")]}
    raise ValueError(f"unknown network kind '{kind}'")


def load_network(path) -> tuple:
    """(network in float32 on the CPU, in eval mode, metadata), from the weight file alone (criterion 3)."""
    tensors, meta = read(path)
    if meta.get("format") != FORMAT or meta.get("format_version") != FORMAT_VERSION:
        raise ValueError(f"{path}: not a {FORMAT} file of version {FORMAT_VERSION}")
    kind, sizes = sizes_from_metadata(meta)
    net = network_from_sizes(kind, sizes)
    state = {name: torch.from_numpy(np.asarray(array, dtype=np.float32)) for name, array in tensors.items()}
    net.load_state_dict(state, strict=True)
    return net.eval(), meta


def state_dict_arrays(net: torch.nn.Module, dtype) -> dict:
    """The network's state_dict as NumPy arrays of `dtype`, in state_dict order."""
    return {name: t.detach().cpu().float().numpy().astype(dtype) for name, t in net.state_dict().items()}


def rounded_to_f16(net: torch.nn.Module) -> torch.nn.Module:
    """A copy of the network with every weight rounded to f16 and back to f32."""
    import copy

    copy_net = copy.deepcopy(net).float().cpu()
    with torch.no_grad():
        for p in copy_net.parameters():
            p.copy_(p.half().float())
    return copy_net.eval()
