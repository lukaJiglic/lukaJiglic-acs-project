"""Pools the parts of the match: mean and 95% interval over all deals, in points per seat and deal."""
import json, math, pathlib, sys
here = pathlib.Path(__file__).parent
parts = [json.loads((here / f"part-{s}.json").read_text()) for s in range(4450021, 4450029) if (here / f"part-{s}.done").exists()]
if len(parts) != 8:
    sys.exit(f"{len(parts)} of 8 parts are done; no look before the end")
out = {}
for k in "abhs":
    n = [p["deals"] for p in parts]
    m = [p["statistics"][k]["mean"] for p in parts]
    sd = [p["statistics"][k]["sd"] for p in parts]
    N = sum(n)
    mean = sum(a * b for a, b in zip(n, m)) / N
    ss = sum((c - 1) * s * s + c * (x - mean) ** 2 for c, s, x in zip(n, sd, m))
    half = 1.96 * math.sqrt(ss / (N - 1) / N)
    out[k] = {"mean": 50 * mean, "low": 50 * (mean - half), "high": 50 * (mean + half)}
out["deals"] = N
out["seeds"] = [p["seed"] for p in parts]
out["parts_h"] = [50 * p["statistics"]["h"]["mean"] for p in parts]
out["a_name"], out["b_name"] = parts[0]["a"], parts[0]["b"]
out["seconds"] = sum(p["seconds"] for p in parts)
print(json.dumps(out, indent=1))
