"""Spec 043: the bids learn from whole deals.

The labels come from `src/bots/src/bin/bid_labels.rs`. At one open bid or contract choice of a
deal (two or more options to which the network gives 2% or more) the deal was played to its end
once per option, all four seats by the network with the search. The result of an option is the
seat's entry minus the mean of the other three.

**What learns.** The 13 rows of the policy output for pass and the 12 contracts (slots 0 to 12).
These slots are legal only in the bidding and in the contract choice, so every other decision, and
every other output, stays what it was, bit for bit. The network below them is not changed: it gives
each decision 256 numbers, and the rows read them.

**The loss**, over the labelled decisions:

- minus the mean result of the policy over the options played, in points;
- plus `near_points` times KL(new policy, old policy). With 2 points this is the rule of the search
  in card play (`play_choice.rs`, LAMBDA): the best policy is the old one times e^(result / 2);
- plus `ridge` times the squared change of the rows, read from inputs scaled to spread 1;
- at the bids with no second option of 2% the new policy is held at the old one (`sure_weight`
  times KL(old policy, new policy)): nothing was tried there. They come from whole deals of
  spec 042 as they fell, because a deal without any open bid has no label.

The second term is taken over the options played, with the policy normalised over them. So that no
probability moves to an option that nothing is known about, the shares of the options not played,
and of the played ones together, are held like the sure bids.

The loss has no random part, so the fit is the same for every run. `ridge` is picked by
cross-validation on the training labels: each fold is judged by rows fitted on the others, and the
run stops if the gain is not proven there. The held-back labels are read once, for criteria 3 and 5;
a file beside them says so, and a second reading is refused.

Run: `python -m tarok_train.bid_learn CONFIG --out FOLDER` from `src/train`.
"""

from __future__ import annotations

import argparse
import json
import time
import tomllib
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import torch

from . import contract as C
from . import search_learn as S
from . import weights as W

MAGIC = b"S043"
VERSION = 1
MAX_OPTIONS = 12
N_BIDS = 13  # the slots of pass and of the 12 contracts
# How the header of a weight file of this run begins to say what changed; `export.py` knows it by this.
CHANGED = "spec 043: the rows 0 to 12 of heads.policy"
PASS = 0
ENA = 4

ROW_DTYPE = np.dtype(
    [
        ("deal", "<u4"),
        ("decision", "u1"),
        ("seat", "u1"),
        ("n", "u1"),
        ("phase", "u1"),  # 0 a bid, 1 the contract choice
        ("open", "u1"),
        ("taroks", "u1"),
        ("zero", "u1", (2,)),
        ("slots", "u1", (MAX_OPTIONS,)),
        ("contracts", "u1", (MAX_OPTIONS,)),  # the contract played, plus 128 if the seat declared
        ("results", "<f4", (MAX_OPTIONS,)),
        ("shares", "<f4", (MAX_OPTIONS,)),
    ]
)


class RunStopped(RuntimeError):
    """A check of the run's plan failed; the run gets a written review (D269)."""


# ---- the label files ----


def read_part(path) -> tuple[int, np.ndarray, np.ndarray]:
    """(deals looked at, deals, rows) of one part file; row k belongs to deal k."""
    data = Path(path).read_bytes()
    if data[:4] != MAGIC:
        raise ValueError(f"{path}: not a label part (no {MAGIC!r})")
    version, looked_at, n = (int(x) for x in np.frombuffer(data[4:16], dtype="<u4"))
    if version != VERSION:
        raise ValueError(f"{path}: label version {version}, expected {VERSION}")
    end = 16 + n * S.DEAL_DTYPE.itemsize
    if len(data) != end + n * ROW_DTYPE.itemsize:
        raise ValueError(f"{path}: {len(data)} bytes do not fit {n} deals")
    deals = np.frombuffer(data[16:end], dtype=S.DEAL_DTYPE)
    rows = np.frombuffer(data[end:], dtype=ROW_DTYPE)
    if not np.array_equal(deals["index"], rows["deal"]):
        raise ValueError(f"{path}: the rows do not follow the deals")
    return looked_at, deals, rows


def read_labels(folder, decisions: int) -> tuple[np.ndarray, np.ndarray]:
    """The first `decisions` deals and rows of a folder, whose parts must follow without a gap."""
    parts = sorted(Path(folder).glob("part-*.bin"))
    deals, rows, start = [], [], 0
    for path in parts:
        looked_at, d, r = read_part(path)
        if path.name != f"part-{start:07d}.bin":
            raise ValueError(f"{folder}: part-{start:07d}.bin is missing")
        start += looked_at
        deals.append(d)
        rows.append(r)
    have = sum(map(len, rows))
    if have < decisions:
        raise ValueError(f"{folder}: {have} decisions, the config says {decisions}")
    return np.concatenate(deals)[:decisions], np.concatenate(rows)[:decisions]


# ---- the inputs of the rows ----


@dataclass
class Inputs:
    """What the rows read and what they are judged by. N labelled decisions, M bids held."""

    h: torch.Tensor  # (N, 256) the network's numbers at each labelled decision
    legal: torch.Tensor  # (N, 13)
    tried: torch.Tensor  # (N, 13) the options played
    results: torch.Tensor  # (N, 13) their results in points, 0 elsewhere
    q: torch.Tensor  # (N, 13) the network's own estimate of each bid, for the coach's sake
    sure_h: torch.Tensor  # (M, 256) the bids with two or more legal options that were not open
    sure_legal: torch.Tensor  # (M, 13)
    # The open decisions of each row's deal: one of them was picked, so a row stands for this many
    # decisions (D347). The weights of the loss and the means, or None for equal weights.
    open: torch.Tensor | None = None
    w: torch.Tensor | None = None

    def pick(self, rows) -> "Inputs":
        cut = lambda v: None if v is None else v[rows]  # noqa: E731
        return Inputs(self.h[rows], self.legal[rows], self.tried[rows], self.results[rows], self.q[rows], self.sure_h, self.sure_legal, cut(self.open), cut(self.w))


def weighted(x: Inputs, learn: dict) -> Inputs:
    """`x` with each row weighted by its open decisions, scaled to a mean of 1, when the config
    says so (D347); else with equal weights."""
    w = x.open / x.open.mean() if learn.get("weight_by_open", False) else None
    return Inputs(x.h, x.legal, x.tried, x.results, x.q, x.sure_h, x.sure_legal, x.open, w)


def check_seeds(deals: np.ndarray, base_seed: int, deal_seed) -> None:
    """Each deal is the one of its index and of the config's seed."""
    for d in deals:
        if deal_seed(base_seed, int(d["index"]), 0, 0) != int(d["seed"]):
            raise ValueError(f"deal {d['index']} does not come from the base seed {base_seed}")


@torch.no_grad()
def inputs(net, observer, deals: np.ndarray, rows: np.ndarray | None, device, min_share: float, deals_per_batch: int = 128) -> Inputs:
    """The frozen network's numbers at every bid and contract choice of the deals. Without `rows`
    only the sure bids are kept."""
    out = {k: [] for k in ("h", "legal", "tried", "results", "q", "sure_h", "sure_legal", "open")}
    weight, bias = net.heads.policy.weight[:N_BIDS], net.heads.policy.bias[:N_BIDS]
    for i in range(0, len(deals), deals_per_batch):
        part = deals[i : i + deals_per_batch]
        row = np.zeros(0, ROW_DTYPE) if rows is None else rows[i : i + deals_per_batch]
        obs = observer.observe(
            np.ascontiguousarray(part["seed"]),
            np.ascontiguousarray(part["dealer"]),
            np.ascontiguousarray(part["actions"]),
        )
        bid = obs["phase"] <= 1  # bidding, contract choice
        if np.any(obs["places"][bid] != np.arange(4)):
            raise ValueError("a bid is read in another suit order than the identity")
        if obs["mask"][bid][:, N_BIDS:].any():
            raise ValueError("a bid has a legal slot past the contracts")
        if obs["mask"][~bid][:, :N_BIDS].any():
            raise ValueError("a decision after the bidding has a legal bid")
        at = np.flatnonzero(bid)
        tokens = torch.from_numpy(obs["tokens"][at]).to(device, torch.long)
        length = torch.from_numpy(obs["n_tokens"][at]).to(device, torch.long)
        longest = max(int(length.max()), 1)
        state = torch.from_numpy(obs["state"][at]).to(device)
        h = net.norm(net.trunk_deals(tokens[:, :longest], length[:, None], state[:, None])[:, longest:])[:, 0]
        legal = torch.from_numpy(obs["mask"][at][:, :N_BIDS]).to(device)
        p = torch.softmax((h @ weight.T + bias).masked_fill(~legal, -torch.inf), -1)
        is_open = ((p >= min_share) & legal).sum(-1) >= 2
        # The labelled decision of each deal.
        where = {(int(d), int(k)): j for j, (d, k) in enumerate(zip(obs["deal"][at], obs["decision"][at]))}
        own = np.array([where[(d, int(r["decision"]))] for d, r in enumerate(row)], dtype=np.int64)
        if np.any(obs["seat"][at][own] != row["seat"]):
            raise ValueError("a row does not stand at a decision of its seat")
        n = np.arange(MAX_OPTIONS)[None, :] < row["n"][:, None]
        d_idx, o_idx = np.nonzero(n)
        tried = np.zeros((len(row), N_BIDS), dtype=bool)
        results = np.zeros((len(row), N_BIDS), dtype=np.float32)
        tried[d_idx, row["slots"][d_idx, o_idx]] = True
        results[d_idx, row["slots"][d_idx, o_idx]] = row["results"][d_idx, o_idx]
        own_t = torch.from_numpy(own).to(device)
        tried_t = torch.from_numpy(tried).to(device)
        if not legal[own_t][tried_t].all():
            raise ValueError("an option that was played is not legal")
        shares = torch.zeros(len(row), N_BIDS)
        shares[d_idx, row["slots"][d_idx, o_idx].astype(np.int64)] = torch.from_numpy(row["shares"][d_idx, o_idx])
        if len(row) and float(((p[own_t] * tried_t).cpu() - shares).abs().max()) > 1e-3:
            raise ValueError("the labels were written with another network")
        sure = (legal.sum(-1) >= 2) & ~is_open
        sure[own_t] = False
        out["open"].append(torch.from_numpy(row["open"].astype(np.float64)).to(device))
        for k, v in (("h", h[own_t]), ("legal", legal[own_t]), ("tried", tried_t), ("results", torch.from_numpy(results).to(device)), ("q", net.heads.q(h[own_t])[:, :N_BIDS]), ("sure_h", h[sure]), ("sure_legal", legal[sure])):
            out[k].append(v)
    return Inputs(**{k: torch.cat(v) if v else None for k, v in out.items()})


# ---- the fit ----


@dataclass
class Rows:
    """The 13 rows of the policy output."""

    weight: torch.Tensor  # (13, 256)
    bias: torch.Tensor  # (13,)

    def logp(self, h, legal):
        """The log of the policy; 0 at the illegal slots."""
        logits = h @ self.weight.T + self.bias
        return torch.log_softmax(logits.masked_fill(~legal, -torch.inf), -1).masked_fill(~legal, 0.0)


def rows_of(net) -> Rows:
    return Rows(net.heads.policy.weight[:N_BIDS].detach().clone(), net.heads.policy.bias[:N_BIDS].detach().clone())


def terms(new: Rows, old: Rows, x: Inputs) -> dict:
    """The parts of the loss, in points where they are results."""
    logp, logp0 = new.logp(x.h, x.legal), old.logp(x.h, x.legal)

    def split(lp):
        """The log share of the options played together, and of each among them."""
        mass = torch.logsumexp(lp.masked_fill(~x.tried, -torch.inf), -1, keepdim=True)
        return mass, (lp - mass).masked_fill(~x.tried, 0.0)

    (mass, among), (mass0, among0) = split(logp), split(logp0)
    share = among.exp() * x.tried
    rest = x.legal & ~x.tried
    # The mean over the options is taken out: it does not change the loss's slope, only its noise.
    centre = (x.results * x.tried).sum(-1, keepdim=True) / x.tried.sum(-1, keepdim=True)

    def mean(v):
        return v.mean() if x.w is None else (v * x.w).sum() / x.w.sum()

    out = {
        "result": mean((share * (x.results - centre)).sum(-1)),
        "near": mean((share * (among - among0)).sum(-1)),
        "rest": mean((mass0.exp() * (mass0 - mass))[:, 0] + (logp0.exp() * rest * (logp0 - logp)).sum(-1)),
    }
    if len(x.sure_h):
        s, s0 = new.logp(x.sure_h, x.sure_legal), old.logp(x.sure_h, x.sure_legal)
        out["sure"] = (s0.exp() * x.sure_legal * (s0 - s)).sum(-1).mean()
    else:
        out["sure"] = out["near"] * 0.0
    return out


def fit(old: Rows, x: Inputs, learn: dict, ridge: float, steps: int | None = None) -> Rows:
    """The rows with the least loss, by L-BFGS from the old ones."""
    h = x.h.double()
    mean, spread = h.mean(0), h.std(0).clamp(min=1e-6)
    old = Rows(old.weight.double(), old.bias.double())
    x = Inputs(h, x.legal, x.tried, x.results.double(), x.q, x.sure_h.double(), x.sure_legal, x.open, None if x.w is None else x.w.double())
    # The change of the rows, on the inputs scaled to mean 0 and spread 1.
    change = torch.zeros(N_BIDS, h.shape[1] + 1, dtype=torch.float64, device=h.device, requires_grad=True)

    def rows() -> Rows:
        w = change[:, :-1] / spread
        return Rows(old.weight + w, old.bias + change[:, -1] - w @ mean)

    opt = torch.optim.LBFGS([change], max_iter=steps or int(learn["iterations"]), history_size=20, line_search_fn="strong_wolfe", tolerance_grad=1e-9, tolerance_change=1e-12)

    def closure():
        opt.zero_grad()
        t = terms(rows(), old, x)
        loss = -t["result"] + float(learn["near_points"]) * t["near"] + float(learn["sure_weight"]) * (t["sure"] + t["rest"])
        loss = loss + ridge * (change[:, :-1] ** 2).sum()
        loss.backward()
        return loss

    opt.step(closure)
    with torch.no_grad():
        new = rows()
        if not (torch.isfinite(new.weight).all() and torch.isfinite(new.bias).all()):
            raise RunStopped("the fit gave a number that is not finite")
        return Rows(new.weight.float(), new.bias.float())


# ---- the measures ----


def interval(x: np.ndarray, w: np.ndarray | None = None) -> dict:
    """The mean and its 95% interval over the decisions; with `w`, the weighted mean and the
    interval of a ratio of sums (D347)."""
    x = np.asarray(x, dtype=np.float64)
    if len(x) < 2:
        return {"n": len(x), "mean": float(x.mean()) if len(x) else 0.0, "low": None, "high": None}
    if w is None:
        m, half = x.mean(), 1.96 * x.std(ddof=1) / np.sqrt(len(x))
    else:
        w = np.asarray(w, dtype=np.float64)
        m = float((w * x).sum() / w.sum())
        half = 1.96 * np.sqrt((w**2 * (x - m) ** 2).sum() * len(x) / (len(x) - 1)) / w.sum()
    return {"n": len(x), "mean": float(m), "low": float(m - half), "high": float(m + half)}


def weights_of(x: Inputs) -> np.ndarray | None:
    return None if x.w is None else x.w.double().cpu().numpy()


def choices(rows: Rows, x: Inputs) -> torch.Tensor:
    """The most likely slot of each labelled decision, among the options played."""
    logits = x.h @ rows.weight.T + rows.bias
    return logits.masked_fill(~x.tried, -torch.inf).argmax(-1)


@torch.no_grad()
def gains(new: Rows, old: Rows, x: Inputs) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Per labelled decision: the result of the new choice minus that of the old one, and both
    choices."""
    a, b = choices(new, x), choices(old, x)
    r = lambda c: x.results.gather(1, c[:, None])[:, 0]  # noqa: E731
    return (r(a) - r(b)).double().cpu().numpy(), a.cpu().numpy(), b.cpu().numpy()


@torch.no_grad()
def measure(new: Rows, old: Rows, x: Inputs, taroks: np.ndarray) -> dict:
    """Criteria 3 and 5 on held-back decisions, and what else is worth seeing. The slots rise with
    the contract, so a lower slot bids less."""
    gain, a, b = gains(new, old, x)

    def same(h, legal):
        top = lambda r: (h @ r.weight.T + r.bias).masked_fill(~legal, -torch.inf).argmax(-1)  # noqa: E731
        return float((top(new) == top(old)).double().mean()) if len(h) else 1.0

    full = (x.h @ new.weight.T + new.bias).masked_fill(~x.legal, -torch.inf).argmax(-1).cpu().numpy()
    few = (b == ENA) & (taroks <= 3)
    # The coach and "Zakaj?" show the network's own estimates, which do not learn here.
    q = x.q.cpu().numpy()
    q_gain = q[np.arange(len(a)), a] - q[np.arange(len(b)), b]
    return {
        "gain": interval(gain),
        "gain_weighted": interval(gain, weights_of(x)) if x.w is not None else None,
        "bids_less": interval(gain[a < b]),
        "bids_more": interval(gain[a > b]),
        "changed_share": float((a != b).mean()),
        "choice_not_played_share": float((full != a).mean()),
        "changed_to_a_lower_estimate_share": float((q_gain[a != b] < 0).mean()) if (a != b).any() else 0.0,
        "pass_share": {"old": float((b == PASS).mean()), "new": float((a == PASS).mean())},
        "ena_with_3_taroks_or_fewer": {"old": int(few.sum()), "new": int(((a == ENA) & (taroks <= 3)).sum()), "gain": interval(gain[few])},
        "sure_bids_same_share": same(x.sure_h, x.sure_legal),
        "terms": {k: float(v) for k, v in terms(new, old, x).items()},
    }


def misses(m: dict, learn: dict) -> list[str]:
    """What of criteria 3 and 5, and of the two limits of the plan, is not met."""
    above = lambda v: v is not None and v > 0  # noqa: E731
    out = []
    if not above(m["gain"]["low"]):
        out.append("criterion 3: the gain is not above 0 with the whole interval")
    for name in ("bids_less", "bids_more"):
        if not m[name]["mean"] > 0:
            out.append(f"criterion 5: the mean of {name} is not above 0")
    if m["choice_not_played_share"] > float(learn["max_not_played"]):
        out.append("the new network chooses options that were not played")
    if 1 - m["sure_bids_same_share"] > float(learn["max_sure_changed"]):
        out.append("sure bids changed")
    return out


def cross_validate(old: Rows, x: Inputs, learn: dict, seed: int) -> dict:
    """The gain of each ridge on decisions its rows were not fitted on."""
    n, folds = len(x.h), int(learn["folds"])
    fold = np.random.default_rng([seed, 43]).permutation(n) % folds
    out = {}
    for ridge in learn["ridges"]:
        gain = np.zeros(n)
        w = weights_of(x)
        for k in range(folds):
            rows = fit(old, x.pick(torch.from_numpy(np.flatnonzero(fold != k)).to(x.h.device)), learn, float(ridge))
            test = np.flatnonzero(fold == k)
            gain[test] = gains(rows, old, x.pick(torch.from_numpy(test).to(x.h.device)))[0]
        out[float(ridge)] = interval(gain, w)
    return out


def pick_ridge(cv: dict) -> float:
    """The ridge with the best gain; a tie goes to the larger one. The run stops if 0 lies in its
    interval: the best of several means is above 0 by luck most of the time."""
    best = max(cv, key=lambda r: (cv[r]["mean"], r))
    if not (cv[best]["low"] or 0.0) > 0:
        raise RunStopped(f"no proven gain on decisions it was not fitted on: {cv}")
    return best


# ---- the run ----


def load_config(path) -> dict:
    with open(path, "rb") as handle:
        cfg = tomllib.load(handle)
    for key in ("near_points", "sure_weight", "ridges", "folds", "iterations", "min_share", "max_not_played", "max_sure_changed"):
        if key not in cfg["learn"]:
            raise ValueError(f"[learn] needs '{key}'")
    return cfg


def apply_rows(tensors: dict, rows: Rows) -> dict:
    """The weight file's arrays with the 13 rows in place; every other number is the same."""
    out = {k: v.copy() for k, v in tensors.items()}
    for name, value in (("heads.policy.weight", rows.weight), ("heads.policy.bias", rows.bias)):
        out[name][:N_BIDS] = value.cpu().numpy().astype(out[name].dtype)
    return out


READ_ONCE = "read-once.json"


def run(cfg: dict, root: Path, out: Path, held: bool = True) -> dict:
    """The whole run. Without `held` it stops after the cross-validation."""
    import tarok_env

    started = time.time()
    r, learn, labels = cfg["run"], cfg["learn"], cfg["labels"]
    marker = root / r["held_labels"] / READ_ONCE
    if held and marker.exists():
        raise RunStopped(f"the held-back labels were read before: {marker}")
    if labels["train_base_seed"] == labels["held_base_seed"]:
        raise ValueError("the training and the held-back labels have the same seed")
    device = torch.device(r.get("device", "cuda") if torch.cuda.is_available() else "cpu")
    model_path = root / r["model"]
    net, meta = W.load_network(model_path)
    tensors, _ = W.read(model_path)
    net = net.to(device).eval().requires_grad_(False)
    observer = tarok_env.Observer(model_path.read_bytes(), home_suits=True)
    old = rows_of(net)

    def read(part):
        deals, rows = read_labels(root / r[f"{part}_labels"], int(labels[f"{part}_decisions"]))
        check_seeds(deals, int(labels[f"{part}_base_seed"]), tarok_env.deal_seed)
        x = inputs(net, observer, deals, rows, device, float(learn["min_share"]))
        # A deal without an open bid has no label, so the labelled deals are not a fair sample of the
        # sure bids. They are taken from deals of spec 042 as they fell.
        more = S.read_labels(root / r[f"{part}_sure_deals"]).deals[: int(labels[f"{part}_sure_count"])]
        s = inputs(net, observer, more, None, device, float(learn["min_share"]))
        x.sure_h, x.sure_legal = s.sure_h, s.sure_legal
        return weighted(x, learn), rows

    x, _ = read("train")
    cv = cross_validate(old, x, learn, int(r["seed"]))
    summary = {
        "decisions": len(x.h),
        "sure_bids": len(x.sure_h),
        "cross_validation": {str(k): v for k, v in cv.items()},
        "device": str(device),
    }
    out.mkdir(parents=True, exist_ok=True)

    def write():
        summary["seconds"] = time.time() - started
        (out / "summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")

    write()
    ridge = pick_ridge(cv)
    summary["ridge"] = ridge
    if not held:
        write()
        return summary
    new = fit(old, x, learn, ridge)
    summary["train_terms"] = {k: float(v) for k, v in terms(new, old, x).items()}
    data = dict(meta)
    data.pop("measured_rules", None)  # measured of the old network, not of this one
    # No training checkpoint stands behind the file: it is the base with 13 rows in place.
    data["checkpoint_sha256"] = S.sha256(model_path)
    data["updates"] = "0"
    data["changed"] = f"{CHANGED}, fitted on whole deals; checkpoint_sha256 is the weight file it started from"
    path = out / "weights" / "main.safetensors"
    path.parent.mkdir(parents=True, exist_ok=True)
    W.write(path, apply_rows(tensors, new), data)
    summary["weights"] = {"path": str(path), "sha256": S.sha256(path)}
    # The held-back labels are judged with the rows as the file holds them.
    written, _ = W.load_network(path)
    y, rows = read("held")
    marker.write_text(json.dumps({"out": str(out), "weights": summary["weights"]["sha256"]}), encoding="utf-8")
    summary["measure"] = measure(rows_of(written.to(device)), old, y, rows["taroks"])
    summary["misses"] = misses(summary["measure"], learn)
    write()
    return summary


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Spec 043: the bids learn from whole deals.")
    parser.add_argument("config")
    parser.add_argument("--out", required=True, help="the run's folder")
    parser.add_argument("--cross-validate-only", action="store_true", help="stop before the final fit; the held-back labels are not read")
    parser.add_argument("--train-decisions", type=int, default=None, help="fewer decisions than the config, with --cross-validate-only")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parents[3]), help="the repository")
    args = parser.parse_args(argv)
    cfg = load_config(args.config)
    if args.train_decisions is not None:
        if not args.cross_validate_only:
            parser.error("--train-decisions is for --cross-validate-only")
        cfg["labels"]["train_decisions"] = args.train_decisions
    print(json.dumps(run(cfg, Path(args.root), Path(args.out), held=not args.cross_validate_only), indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
