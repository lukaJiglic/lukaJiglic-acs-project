"""Spec 032, criteria 26 and 27: h of each temperature against rule-v0, and the
paired per-deal difference of h between temperatures.

All matches use seed 32100, so deal d is the same deal in the same eight
seatings in every file. h_d = (a_d - b_d) / 2 as in the arena (`per_deal`,
`statistics`); the interval is mean +- 1.96 sd / sqrt(n).

Run from src/bots:  python results/s032-paired.py

The deals files (`*-deals.json`) are not tracked (results/.gitignore); a
clone writes them again with s032-tempered-matches.sh and s032-matches.sh.
"""

import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent

# T in hundredths -> match name. T = 0 and T = 1 are the matches of criterion 5.
MATCHES = {
    0: "s032-likely-everywhere-vs-rule-v0-32100",
    50: "s032-tempered-0.5-vs-rule-v0-32100",
    100: "s032-likely-before-play-vs-rule-v0-32100",
    150: "s032-tempered-1.5-vs-rule-v0-32100",
    200: "s032-tempered-2-vs-rule-v0-32100",
    300: "s032-tempered-3-vs-rule-v0-32100",
}


def interval(values):
    n = len(values)
    m = sum(values) / n
    sd = math.sqrt(sum((v - m) ** 2 for v in values) / (n - 1))
    se = sd / math.sqrt(n)
    return m, m - 1.96 * se, m + 1.96 * se


def per_deal_h(name):
    data = json.loads((HERE / f"{name}-deals.json").read_text(encoding="utf-8"))
    out = []
    for deal in data["deals"]:
        s = deal["seatings"]
        a = sum(s[k]["rewards"][k % 4] for k in range(0, 4)) / 4
        b = sum(s[k]["rewards"][k % 4] for k in range(4, 8)) / 4
        out.append((a - b) / 2)
    return data["seed"], out


def main():
    h = {}
    print("T     h mean    low       high      points/deal  run s")
    for t, name in MATCHES.items():
        if not (HERE / f"{name}-deals.json").exists():
            print(f"{t / 100:<5} missing: {name}")
            continue
        seed, values = per_deal_h(name)
        assert seed == 32100, name
        summary = json.loads((HERE / f"{name}.json").read_text(encoding="utf-8"))
        want = summary["statistics"]["h"]["mean"]
        m, lo, hi = interval(values)
        assert abs(m - want) < 1e-6, f"{name}: h {m} against the summary's {want}"
        h[t] = values
        secs = summary.get("seconds", summary.get("run_seconds", ""))
        print(f"{t / 100:<5} {m:+.5f}  {lo:+.5f}  {hi:+.5f}  {m * 50:+.3f}       {secs}")
    print()
    print("paired difference h(T1) - h(T2), per deal, same deals")
    ts = sorted(h)
    for i, t1 in enumerate(ts):
        for t2 in ts[i + 1:]:
            assert len(h[t1]) == len(h[t2])
            d = [x - y for x, y in zip(h[t1], h[t2])]
            m, lo, hi = interval(d)
            mark = "differs" if lo > 0 or hi < 0 else "no difference shown"
            print(f"{t1 / 100:<4} - {t2 / 100:<4} {m:+.5f}  [{lo:+.5f}, {hi:+.5f}]  {mark}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
