"""Guesses, weightings and the cards chosen from them. an.py A.pkl [B.pkl ...]; the files come from compact.py.
The block "the network finishes" holds only for runs without `fast`: those write zeros there."""
import pickle, sys, numpy as np
R = []
for i, f in enumerate(sys.argv[1:]):
    for r in pickle.load(open(f, "rb")): r["deal"] += 100000 * i; R.append(r)
rng = np.random.default_rng(0)
def soft(s, a):
    s = a * s; w = np.exp(s - s.max()); return w / w.sum()
def head_marg(r):
    m = np.zeros((r["h"], 4))
    for i, c in enumerate(r["cards"]):
        ok = np.array([(r["bits"][i] >> j) & 1 for j in range(4)], bool)
        if not ok.any(): ok[:] = True
        x = np.where(ok, r["ch"][c], -np.inf); x = np.exp(x - x.max()); m[i] = x / x.sum()
    return m
def places_marg(r):
    m = np.zeros((r["h"], 4))
    for i in range(r["h"]):
        ok = np.array([(r["bits"][i] >> j) & 1 for j in range(4)], float)
        if ok.sum() == 0: ok[:] = 1
        m[i] = ok / ok.sum()
    return m
def weights(r):
    k = r["k"]; L = r["L"][:k]; hm = head_marg(r); h = r["h"]
    lh = np.log(np.maximum(hm[np.arange(h)[None], r["places"]], 1e-3))
    un = (r["bits"] >> 4 & 1).astype(bool)
    ck = np.flatnonzero(r["cards"] == r["called"]) if r["called"] != 255 and not r["king_played"] else []
    lk = lh[:, ck[0]] if len(ck) and un[ck[0]] else np.zeros(k)
    lh = lh[:, un].sum(1)
    j = 0
    all_ = L[:, :, j].sum(1)
    d = {"uniform": np.full(k, 1 / k), "bids": soft(L[:, 0, j], 1), "before play": soft(L[:, :3, j].sum(1), 1), "cards played": soft(L[:, 3, j], 1),
         "all a=1": soft(all_, 1), "all a=.5": soft(all_, .5), "all a=.25": soft(all_, .25), "all e=.1": soft(L[:, :, 1].sum(1), 1), "all T=2": soft(L[:, :, 2].sum(1), 1),
         "king place": soft(lk, 1), "king place + a=.25": soft(lk + .25 * all_, 1), "king place + a=.5": soft(lk + .5 * all_, 1), "head a=.5 + a=.25": soft(.5 * lh + .25 * all_, 1), "plays a=.5": soft(L[:, 3, j], .5), "plays a=.25": soft(L[:, 3, j], .25),
         "head a=1": soft(lh, 1), "head a=.5": soft(lh, .5), "rule misses c=1": soft(-L[:, 3, 3], 1.), "rule misses c=.3": soft(-L[:, 3, 3], .3)}
    if k >= 128: d["app (first 128)"] = np.r_[np.full(128, 1 / 128), np.zeros(k - 128)]
    return d, hm
def marg(r, w):
    m = np.zeros((r["h"], 4)); p = r["places"]
    for j in range(4): m[:, j] = (w[:, None] * (p == j)).sum(0)
    return m
def choose(r, w):
    v = r["v"].astype(np.float64); mean = v @ w; pi = np.maximum(r["pi"], 1e-6)
    if r["points"] != 255:
        b = r["points"]; best = b; ess = 1 / (w ** 2).sum()
        for i in range(r["n"]):
            d = v[i] - v[b]; g = d @ w; se = np.sqrt(max(((d - g) ** 2) @ w, 0) / max(ess - 1, 1e-9))
            if g > 0 and g > 2 * se and mean[i] > mean[best]: best = i
        return best
    return int(np.argmax(mean + 2 * np.log(pi)))
deal = np.array([r["deal"] for r in R]); ud, ix = np.unique(deal, return_inverse=True)
B = rng.integers(0, len(ud), (1000, len(ud)))
def ci(num, den=None):
    num = np.asarray(num, float); den = np.ones_like(num) if den is None else np.asarray(den, float)
    a = np.bincount(ix, num, len(ud)); b = np.bincount(ix, den, len(ud))
    s = a[B].sum(1) / np.maximum(b[B].sum(1), 1e-9)
    return f"{num.sum() / max(den.sum(), 1e-9):+.3f} ({np.percentile(s, 2.5):+.3f} to {np.percentile(s, 97.5):+.3f})"
names = None; Br, Ll, Ch, E = {}, {}, {}, {}
KING = {}; TAR = {}; SUB = {}
for q, r in enumerate(R):
    d, hm = weights(r); un = np.flatnonzero(r["bits"] >> 4 & 1); t = r["true"]
    um = marg(r, d["uniform"])
    M = {"possible places": places_marg(r), "head": hm}
    for a, w in d.items():
        # Smoothed towards the plain redraw, as few draws carry the weight.
        lam = 0.0 if a == "uniform" else 0.05
        M[a] = (1 - lam) * marg(r, w) + lam * um
        E.setdefault(a, []).append(1 / (w ** 2).sum())
    for a, m in M.items():
        m = np.maximum(m, 1e-4); m = m / m.sum(1, keepdims=True)
        o = np.eye(4)[t]
        Br.setdefault(a, []).append(((m - o) ** 2).sum(1)[un].sum()); Ll.setdefault(a, []).append(-np.log2(m[np.arange(len(t)), t])[un].sum())
        # the called king while hidden
        ck = np.flatnonzero(r["cards"] == r["called"]) if r["called"] != 255 and not r["king_played"] else []
        if len(ck): KING.setdefault(a, []).append((q, m[ck[0], t[ck[0]]], int(np.argmax(m[ck[0]]) == t[ck[0]])))
        if r["declarer"] not in (0, 255):
            tk = r["cards"] < 22
            if tk.any(): TAR.setdefault(a, []).append((q, m[tk, r["declarer"]].sum(), (t[tk] == r["declarer"]).sum()))
        # groups of cards a player would infer something about
        ev = r["ev"]; led = {}; low = set()
        for e in ev:
            if 159 <= e["e"] <= 212 and e["s"] != 0:
                c = e["e"] - 159
                if c >= 22 and e["p"] == 1: led.setdefault((c - 22) // 8, set()).add(int(e["s"]))
                if c >= 22: low.add(((c - 22) // 8, int(e["s"])))
        for i in un:
            c = int(r["cards"][i])
            g = []
            if c >= 22:
                su = (c - 22) // 8
                if (c - 22) % 8 == 7 and c != r["called"] and any((su, s) in low for s in (1, 2, 3)): g.append("king of a suit someone followed without it")
                if su in led: g.append("suit card, the suit was led by another seat")
            else: g.append("tarok"); 
            if c in (19, 20, 21): g.append("XX, mond, skis")
            for x in g: SUB.setdefault(x, {}).setdefault(a, []).append((q, -np.log2(m[i, t[i]])))
    for a, w in d.items(): Ch.setdefault(a, []).append(choose(r, w))
    Ch.setdefault("network alone", []).append(r["best"])
    e = np.zeros(1); Ch.setdefault("true deal", []).append(int(np.argmax(r["vr"].astype(float) + 2 * np.log(np.maximum(r["pi"], 1e-6)))) if r["points"] == 255 else int(np.argmax(r["vr"] + 1e-3 * (np.arange(r["n"]) == r["points"]))))
nc = np.array([(r["bits"] >> 4 & 1).sum() for r in R])
tot = nc.sum()
print(f"{len(R)} positions, {len(ud)} deals, {tot} unseen cards")
print("rank of the truth: share of draws that explain the actions better:", ci([(r["L"][:-1, :, 0].sum(1) > r["L"][-1, :, 0].sum()).mean() for r in R]))
print("\nplaces of unseen cards: skill of Brier against 'uniform' redraws; bits per card; ESS")
b0 = np.array(Br["uniform"]); 
for a in Br: print(f"{a:20s} Brier {sum(Br[a])/tot:.4f}  skill {1 - sum(Br[a])/b0.sum():+.4f} | bits/card {ci(Ll[a], nc)} | saved {ci(np.array(Ll['uniform']) - Ll[a], nc)} | ESS {np.median(E[a]) if a in E else 0:.1f}")
print("\ncalled king hidden: probability on the true place, share right")
for a, v in KING.items():
    v = np.array(v); print(f"{a:20s} n {len(v)} p {v[:,1].mean():.3f} right {v[:,2].mean():.3f}")
print("\ntaroks in the declarer's hand (seen by others): mean, mean abs error")
for a, v in TAR.items():
    v = np.array(v); print(f"{a:20s} n {len(v)} said {v[:,1].mean():.2f} true {v[:,2].mean():.2f} abs err {abs(v[:,1]-v[:,2]).mean():.2f}")
print("\nbits per card by group")
for g, D in SUB.items():
    n = len(D["uniform"]); print(f"{g} (n {n}): " + ", ".join(f"{a} {np.mean([x[1] for x in D[a]]):.3f}" for a in ("possible places", "uniform", "head", "before play", "cards played", "all a=1", "all a=.5", "all a=.25")))
role = np.array([r["role"] for r in R]); trick = np.array([r["trick"] for r in R])
for key, nm in (("vr", "rule-v0 finishes"), ("vn", "the network finishes")):
    hid = np.array([r["called"] != 255 and not r["king_played"] and bool((r["cards"] == r["called"]).any()) for r in R])
    print(f"\npoints lost per decision against the best card on the true deal, {nm}; gain over even draws of the same number")
    reg = {a: np.array([r[key].max() - r[key][c] for r, c in zip(R, Ch[a])], float) for a in Ch}
    base = reg["uniform"]
    for a in reg:
        df = base - reg[a]; de = role >= 2
        print(f"{a:18s} loss {reg[a].mean():.3f} | gain all {ci(df)} | defence {ci(df*de, de)} | declarer's side {ci(df*~de, ~de)} | king hidden {ci(df*hid, hid)} | other card {np.mean(np.array(Ch[a]) != np.array(Ch.get('app (first 128)', Ch['uniform']))):.2f}")
print("\nby trick: bits saved per card (all a=1, head); defence share", (role >= 2).mean())
for lo, hi in ((1, 2), (3, 4), (5, 6), (7, 8), (9, 12)):
    s = (trick >= lo) & (trick <= hi); print(lo, hi, int(s.sum()), *(f"{a}: {((np.array(Ll['uniform']) - Ll[a]) * s).sum() / (nc * s).sum():.3f}" for a in ("head", "all a=1", "all a=.5")), f"uniform {(np.array(Ll['uniform']) * s).sum() / (nc * s).sum():.3f}")
