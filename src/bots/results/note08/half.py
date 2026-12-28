"""Choose on the first half of the draws, judge on the other half under the likelihood of the seats' actions.
The judge is a model (seats play like the network), so this is the value of a weighting if that model holds."""
import re
src = open(__file__.replace("half.py", "an.py")).read().split("deal = np.array")[0]
exec(src)
deal = np.array([r["deal"] for r in R]); ud, ix = np.unique(deal, return_inverse=True); B = rng.integers(0, len(ud), (1000, len(ud)))
exec("def ci" + open(__file__.replace("half.py", "an.py")).read().split("def ci")[1].split("names = None")[0])
G = {}; role = np.array([r["role"] for r in R])
def part(r, s):
    q = dict(r); q["k"] = s.stop - s.start; q["places"] = r["places"][s]; q["v"] = r["v"][:, s]
    q["L"] = np.concatenate([r["L"][s], r["L"][-1:]]); return q
for r in R:
    h = r["k"] // 2
    a = {}
    for x, y in ((slice(0, h), slice(h, 2 * h)), (slice(h, 2 * h), slice(0, h))):
        c, e = part(r, x), part(r, y)
        wc, _ = weights(c); we, _ = weights(e)
        base = choose(c, wc["uniform"])
        for j in ("all a=.5", "all a=1"):
            val = e["v"].astype(float) @ we[j]
            for n, w in wc.items(): a[(j, n)] = a.get((j, n), 0) + (val[choose(c, w)] - val[base]) / 2
            a[(j, "network alone")] = a.get((j, "network alone"), 0) + (val[r["best"]] - val[base]) / 2
            a[(j, "judge's own best")] = a.get((j, "judge's own best"), 0) + (val.max() - val[base]) / 2
    for n, v in a.items(): G.setdefault(n, []).append(v)
d = role >= 2
for (j, n), v in G.items():
    v = np.array(v); print(f"judge {j:9s} {n:20s} all {ci(v)} | defence {ci(v*d, d)} | declarer's side {ci(v*~d, ~d)}")
