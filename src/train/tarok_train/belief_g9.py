"""Goal G9 for a release with a belief network (spec 044): the Brier score of the guess about the
hidden cards against an even guess, on the deals of `signals.py` (spec 024, criteria 6 and 7).

From src/train with the venv active:

    python -m tarok_train.belief_g9 ..\\..\\models\\tarok-c7 ..\\eval\\g9-tarok-c7.json

The deals, the counted cards, the even guess and the interval are those of G9. The playing network
samples its moves at all four seats, as there. Three numbers come out:

- `card_play`: only the decisions where the agent asks the belief network, a choice of cards outside
  klop and berač. It says how good the guess is that the search uses; it is not G9. The belief network and the playing network's own head are judged on the same cards.
- `release`: every decision that G9 counts. The guess is the belief network's where the agent asks
  it, else the head's. This one answers G9. The head reads the deal in its own suit order, as in
  `signals.py`; the app reads the called suit as pik.
- `head`: every decision with the head alone, which is G9 as `signals.json` has it.
"""

from __future__ import annotations

import argparse
import json
from dataclasses import asdict
from pathlib import Path

import numpy as np
import torch

from . import belief as B
from . import belief_data as D
from . import contract as C
from . import signals as S
from . import weights as W

# Klop, berač and odprti berač in block B2, by bid slot: pass 0, klop 1 to valat 12. The agent does
# not ask there.
NEGATIVE = [1, 8, 10]
PER_BATCH = 50


def deals_of(record: dict, settings: S.Settings) -> np.ndarray:
    """The recorded deals in the form `belief_data.make_rows` reads. The places stay empty: the true
    ones come from the record."""
    import tarok_env

    out = np.zeros(settings.deals, dtype=D.DEAL_DTYPE)
    for chunk, actions in zip(record["chunks"], record["actions"], strict=True):
        for table, taken in enumerate(actions):
            d = out[chunk["first_deal"] + table]
            d["index"] = chunk["first_deal"] + table
            d["seed"] = tarok_env.deal_seed(chunk["seed"], table, 0, 0)
            d["dealer"] = tarok_env.first_dealer(table, 0)
            d["n_actions"] = len(taken)
            d["actions"] = 255
            d["actions"][: len(taken)] = taken
    return out


@torch.no_grad()
def guesses(net, observer, deals: np.ndarray, record: dict) -> dict:
    """Per card decision where the agent asks: deal, step, the summed Brier scores of the belief
    network and of the even guess, and the number of cards."""
    dec, full = record["decisions"], record["full"]
    at = {(int(d), int(s)): i for i, (d, s) in enumerate(zip(dec["deal"], dec["step"], strict=True))}
    out = S._Columns()
    for a in range(0, len(deals), PER_BATCH):
        rows = D.make_rows(observer, deals[a : a + PER_BATCH])
        contract = D.block(rows.state, "B2").numpy() > 0.5
        use = (rows.legal >= 2) & ~contract[:, NEGATIVE].any(1)
        logits = torch.cat([net(p).float() for p in rows.parts(B.ROWS_PER_PASS)])
        i = np.array([at[a + int(d), int(s)] for d, s in zip(rows.deal, rows.decision, strict=True)])
        true = torch.empty_like(rows.target)
        true.scatter_(1, torch.from_numpy(rows.net_card), torch.from_numpy(full["card_target"][i].astype(np.int64)))
        ok = D.possible(rows.state)
        unseen = D.unseen(rows.state)
        recorded = np.unpackbits(full["unseen"][i], axis=1, count=C.N_CARDS).astype(bool)
        if not np.array_equal(np.take_along_axis(unseen.numpy(), rows.net_card, axis=1), recorded):
            raise RuntimeError("the hidden cards of a rebuilt decision are not those of the record")
        probs = torch.softmax(logits.masked_fill(~ok & unseen[..., None], float("-inf")), dim=-1)
        scores = S.card_scores(probs, S.possible_places(rows.state), true, unseen)
        out.add(
            row=i[use],
            brier=scores["head"].double().numpy()[use],
            uniform=scores["uniform"].double().numpy()[use],
            cards=scores["cards"].double().numpy()[use],
        )
    return out.join()


def skill(deal, brier, uniform, settings: S.Settings) -> dict:
    """1 - Brier / Brier of the even guess, with the interval of G9 (bootstrap over deals)."""
    sums = S.unit_sums(deal, brier, uniform)
    return S.interval(S.bootstrap(sums, lambda t: 1 - S._ratio(t), settings.resamples, settings.seed))


def measure(folder: Path, settings: S.Settings) -> dict:
    from . import env as engine_env

    net, _ = W.load_network(folder / "model.safetensors")
    record = S.play_deals(net, S.ACT_CFG, settings, torch.device("cpu"), engine_env, keep=True)
    belief, _ = B.load(folder / "belief.safetensors")
    got = guesses(belief, B.observer_of(folder / "model.safetensors"), deals_of(record, settings), record)
    dec, row = record["decisions"], got["row"]
    if not np.allclose(got["uniform"], dec["c_uniform"][row], atol=1e-3) or not np.array_equal(got["cards"], dec["c_cards"][row]):
        raise RuntimeError("the rebuilt decisions are not those of the record")
    best = dec["c_head"].copy()
    best[row] = got["brier"]
    deal = dec["deal"]
    lines = {
        "card_play": {
            "belief": skill(deal[row], got["brier"], got["uniform"], settings),
            "head": skill(deal[row], dec["c_head"][row], got["uniform"], settings),
            "decisions": len(row),
            "cards": int(got["cards"].sum()),
        },
        "release": {"belief": skill(deal, best, dec["c_uniform"], settings), "decisions": len(deal), "cards": int(dec["c_cards"].sum())},
        "head": {"head": skill(deal, dec["c_head"], dec["c_uniform"], settings)},
    }
    return {
        "goal": "G9: the lower end of the interval of 1 - Brier / Brier of an even guess is at least 0.10",
        "settings": asdict(settings),
        "weights_sha256": S.sha256(folder / "model.safetensors"),
        "belief_sha256": S.sha256(folder / "belief.safetensors"),
        **lines,
        "met": lines["release"]["belief"]["low"] >= 0.10,
    }


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("folder", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--deals", type=int, default=5000)
    parser.add_argument("--tables", type=int, default=500)
    parser.add_argument("--threads", type=int, default=4)
    args = parser.parse_args(argv)
    result = measure(args.folder, S.Settings(deals=args.deals, tables=args.tables, threads=args.threads))
    args.out.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(json.dumps(result, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
