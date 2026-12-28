"""Reads the stream of inference_probe, asks the network for the likelihood of the other seats' actions
on every draw, keeps a small record per position. compact.py WEIGHTS OUT.pkl < stream"""
import sys, pickle, time
import numpy as np, torch
sys.path.insert(0, sys.argv[3])
from tarok_train.weights import load_network
net, _ = load_network(sys.argv[1]); net = net.cuda()
inp = sys.stdin.buffer
def take(n):
    b = b""
    while len(b) < n:
        c = inp.read(n - len(b))
        if not c: return None
        b += c
    return b
H = "deal trick pos role n h k points best called king_played declarer contract partner nd ng nnz ne".split()
recs, t0 = [], time.time()
@torch.inference_mode()
def logp(groups, group, length, slot, mask, nnz, index, value):
    n = len(group); out = np.zeros((n, 3), np.float32)
    start = np.concatenate([[0], np.cumsum(nnz.astype(np.int64))]).astype(np.int64)
    row = np.repeat(np.arange(n), nnz)
    legal = np.unpackbits(mask, axis=1, bitorder="little")[:, :160].astype(bool)
    for g, (_, tok) in enumerate(groups):
        ids = np.flatnonzero(group == g)
        T = torch.from_numpy(tok.astype(np.int64)).cuda()[None]
        for c in range(0, len(ids), 512):
            i = ids[c:c+512]
            a, b = start[i[0]], start[i[-1] + 1]
            back = np.full(n, -1); back[i] = np.arange(len(i))
            r = back[row[a:b]]; ok = r >= 0
            st = torch.zeros(len(i), 1382, device="cuda")
            st[torch.from_numpy(r[ok]).cuda(), torch.from_numpy(index[a:b][ok].astype(np.int64)).cuda()] = torch.from_numpy(value[a:b][ok]).cuda()
            m = torch.from_numpy(legal[i]).cuda()
            lo = net.forward_deals(T, torch.from_numpy(length[i].astype(np.int64)).cuda()[None], st[None], m[None]).logits[0]
            s = torch.from_numpy(slot[i].astype(np.int64)).cuda()[:, None]
            nl = m.sum(1).float()
            p1 = torch.softmax(lo, -1).gather(1, s)[:, 0]; p2 = torch.softmax(lo / 2, -1).gather(1, s)[:, 0]
            out[i, 0] = torch.log(.98 * p1 + .02 / nl).cpu(); out[i, 1] = torch.log(.9 * p1 + .1 / nl).cpu(); out[i, 2] = torch.log(.98 * p2 + .02 / nl).cpu()
    return out
while (head := take(4)) is not None:
    b = take(int(np.frombuffer(head, "<u4")[0])); at = 0
    def rd(dt, n):
        global at
        v = np.frombuffer(b, dt, n, at); at += v.nbytes; return v
    r = dict(zip(H, map(int, rd("<u4", len(H)))))
    n, h, k, nd = r["n"], r["h"], r["k"], r["nd"]
    r["slots"] = rd("u1", n); r["pi"] = rd("<f4", n); r["cards"] = rd("u1", h); r["true"] = rd("u1", h); r["bits"] = rd("u1", h)
    r["places"] = rd("u1", k * h).reshape(k, h)
    r["ph"] = rd("<f4", 4); r["ch"] = rd("<f4", 216).reshape(54, 4); r["pp"] = rd("u1", 4)
    r["v"] = rd("<f4", n * k).reshape(n, k).astype(np.float16); r["vr"] = rd("<f4", n); r["vn"] = rd("<f4", n)
    ev = rd(np.dtype([("e", "<u2"), ("s", "u1"), ("t", "u1"), ("p", "u1")]), r["ne"]); r["ev"] = ev
    groups = []
    for _ in range(r["ng"]):
        s, m = rd("<u4", 2); groups.append((int(s), rd("<i2", int(m) * 5).reshape(-1, 5)))
    draw = rd("<u2", nd); group = rd("u1", nd); length = rd("u1", nd); slot = rd("u1", nd); phase = rd("u1", nd); rule = rd("u1", nd)
    mask = rd("u1", nd * 20).reshape(nd, 20); nnz = rd("<u2", nd); index = rd("<u2", r["nnz"]); value = rd("<f4", r["nnz"])
    assert at == len(b)
    lp = logp(groups, group, length, slot, mask, nnz, index, value)
    L = np.zeros((k + 1, 4, 5), np.float32)  # per draw (the last is the truth), phase: three log-likelihoods, rule misses, decisions
    for j in range(3): np.add.at(L, (draw, phase, j), lp[:, j])
    np.add.at(L, (draw, phase, 3), 1 - rule); np.add.at(L, (draw, phase, 4), 1)
    r["L"] = L
    recs.append({a: (np.array(x) if isinstance(x, np.ndarray) else x) for a, x in r.items()})
    if len(recs) % 100 == 0:
        print(len(recs), round(time.time() - t0), flush=True); pickle.dump(recs, open(sys.argv[2], "wb"))
pickle.dump(recs, open(sys.argv[2], "wb")); print("done", len(recs), round(time.time() - t0))
