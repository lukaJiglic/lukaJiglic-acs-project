"""Does the policy use its belief? Spots where a card that cannot win is given to a trick."""
import pickle, sys, numpy as np
R = []
for i, f in enumerate(sys.argv[1:]):
    for r in pickle.load(open(f, "rb")): r["deal"] += 100000 * i; R.append(r)
PTS = lambda c: (5 if c in (0, 20, 21) else 1) if c < 22 else {4: 2, 5: 3, 6: 4, 7: 5}.get((c - 22) % 8, 1)
def wins(cards):  # index of the winning card, normal contracts
    if {0, 20, 21} <= set(cards): return cards.index(0)
    t = [c for c in cards if c < 22]
    if t: return cards.index(max(t))
    s = (cards[0] - 22) // 8
    return cards.index(max(c for c in cards if (c - 22) // 8 == s and c >= 22))
rows = []
for q, r in enumerate(R):
    if r["pos"] == 0 or r["role"] not in (0, 1, 2): continue
    ev = [e for e in r["ev"] if 159 <= e["e"] <= 212][-r["pos"]:]
    cards = [int(e["e"]) - 159 for e in ev]; seats = [int(e["s"]) for e in ev]
    w = seats[wins(cards)]
    legal = [int(s) - 90 for s in r["slots"]]
    lose = [i for i, c in enumerate(legal) if wins(cards + [c]) != len(cards)]
    if len(lose) < 2: continue
    p = np.array([PTS(legal[i]) for i in lose], float)
    if p.max() - p.min() < 2: continue
    pi = r["pi"][lose]
    if pi.sum() < .02: continue
    pi = pi / pi.sum(); give = float((pi * (p - p.min())).sum() / (p.max() - p.min()))
    v = r["vr"][lose]; gain = v[p == p.max()].mean() - v[p == p.min()].mean()
    d, pa = r["declarer"], r["partner"]
    if r["role"] == 0: mate = w == pa
    elif r["role"] == 1: mate = w == d
    else: mate = w != d and w != pa
    pp = r["pp"].astype(bool)
    known = pp[1:].sum() == 1 or (r["role"] == 2 and w == d)
    x = np.where(pp, r["ph"], -np.inf); x = np.exp(x - x.max()); x /= x.sum()
    last = r["pos"] == 3
    rows.append((r["deal"], known, mate, x[w], give, last, r["role"], r["points"] != 255, gain))
A = np.array(rows, float); print(len(A), "spots")
def show(m, t):
    if m.sum(): print(f"{t:60s} n {int(m.sum()):4d}  points given (0 lowest, 1 highest) {A[m,4].mean():.3f}  se {A[m,4].std()/max(m.sum(),1)**.5:.3f}  worth of the highest over the lowest {A[m,8].mean():+.2f} se {A[m,8].std()/max(m.sum(),1)**.5:.2f}  head {A[m,3].mean():.2f}")
for k in (1, 0):
    for t in (1, 0): show((A[:,1] == k) & (A[:,2] == t), f"side of the winner {'known' if k else 'hidden'}, {'team-mate' if t else 'opponent'}")
h = A[:,1] == 0
for lo, hi in ((0, .35), (.35, .55), (.55, .75), (.75, .9), (.9, 1.01)):
    m = h & (A[:,3] >= lo) & (A[:,3] < hi); show(m, f"hidden, head says team-mate {lo}-{hi}; truth {A[m,2].mean() if m.sum() else 0:.2f}")
if h.sum() > 5: print("hidden: correlation of the head's share with the points given", np.corrcoef(A[h,3], A[h,4])[0,1])

for ro in (0, 1, 2):
    for k in (1, 0):
        for t in (1, 0): show((A[:,6] == ro) & (A[:,1] == k) & (A[:,2] == t), f"role {ro}, {'known' if k else 'hidden'}, {'team-mate' if t else 'opponent'}")
for la in (1, 0):
    for k in (1, 0):
        for t in (1, 0): show((A[:,5] == la) & (A[:,1] == k) & (A[:,2] == t), f"{'last to play' if la else 'not last'}, {'known' if k else 'hidden'}, {'team-mate' if t else 'opponent'}")

# Intervals by deal of the difference between a team-mate's trick and an opponent's.
rng=np.random.default_rng(1); u,ix=np.unique(A[:,0],return_inverse=True)
def ci(f,n=2000):
    o=[]
    by=[np.flatnonzero(ix==i) for i in range(len(u))]
    for _ in range(n):
        j=np.concatenate([by[i] for i in rng.integers(0,len(u),len(u))]); o.append(f(A[j]))
    return f(A),np.nanpercentile(o,2.5),np.nanpercentile(o,97.5)
for last in (None,1,0):
    s=lambda a:np.ones(len(a),bool) if last is None else a[:,5]==last
    gap=lambda a,k:a[s(a)&(a[:,1]==k)&(a[:,2]==1),4].mean()-a[s(a)&(a[:,1]==k)&(a[:,2]==0),4].mean()
    print("last" if last else "all" if last is None else "not last","known: team-mate minus opponent %.3f (%.3f to %.3f)"%ci(lambda a:gap(a,1)),"hidden %.3f (%.3f to %.3f)"%ci(lambda a:gap(a,0)))
