"""Spec 032, criterion 18: the fine-tune against tarok-c1 on the same deals of rule-v0.

Both matches use seed 32100 and likely-before-play, so deal d is the same deal
in the same eight seatings. The paired difference h(fine-tune) - h(tarok-c1)
per deal shows whether the change against rule-v0 is more than noise.

Run from src/bots:  python results/s032-finetune-paired.py

The deals files are not tracked; a clone writes them with
s032-finetune-matches.sh and s032-matches.sh.
"""

import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("paired", HERE / "s032-paired.py")
paired = importlib.util.module_from_spec(spec)
spec.loader.exec_module(paired)

NEW = "s032-finetune-vs-rule-v0-32100"
OLD = "s032-likely-before-play-vs-rule-v0-32100"


def main():
    seed_new, new = paired.per_deal_h(NEW)
    seed_old, old = paired.per_deal_h(OLD)
    assert seed_new == seed_old == 32100 and len(new) == len(old)
    for name, values in ((NEW, new), (OLD, old)):
        summary = json.loads((HERE / f"{name}.json").read_text(encoding="utf-8"))
        m, _, _ = paired.interval(values)
        assert abs(m - summary["statistics"]["h"]["mean"]) < 1e-6, name
    deals = [json.loads((HERE / f"{n}-deals.json").read_text(encoding="utf-8"))["deals"] for n in (NEW, OLD)]
    for x, y in zip(*deals):
        assert (x["deal_seed"], x["dealer"]) == (y["deal_seed"], y["dealer"]), "different deals"
    for name, values in ((NEW, new), (OLD, old)):
        m, lo, hi = paired.interval(values)
        print(f"{name}: h {m:+.5f} [{lo:+.5f}, {hi:+.5f}], {m * 50:+.3f} points per deal")
    m, lo, hi = paired.interval([x - y for x, y in zip(new, old)])
    mark = "differs" if lo > 0 or hi < 0 else "no difference shown"
    print(f"fine-tune - tarok-c1: {m:+.5f} [{lo:+.5f}, {hi:+.5f}], {m * 50:+.3f} points per deal, {mark}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
