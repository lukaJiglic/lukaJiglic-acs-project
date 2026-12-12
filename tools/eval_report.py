"""E6: one report of the evaluation suite (docs/specs/033-evaluation-suite.md,
criteria 12 and 18).

Reads the JSON files of E1 to E8 and the playout bot from
src/bots/results/eval/<label>/ and writes docs/eval/<label>.md: one section
per part, each table with its seed, its size and the engine version, and
the run time of each part with their total. A part without its file is
named as not run. The report is written, never edited by hand.

Run from the repository root (cmd):

    python tools\\eval_report.py tarok-c2
    python tools\\eval_report.py tarok-c1

Standard library only.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RESULTS = ROOT / "src" / "bots" / "results" / "eval"
DOCS = ROOT / "docs" / "eval"

# The parts in report order, with the file each is read from.
PARTS = [
    ("E1", "Strength ladder", "ladder.json"),
    ("E8", "A paired comparison per contract", "paired.json"),
    ("E2", "Decision loss per kind", "decision-loss.json"),
    ("E3", "Contract and claim table", "contract-table.json"),
    ("E4", "Fixed test hands", "test-hands.json"),
    ("E5", "The user's games", "user-games.json"),
    ("E7", "Team play", "team-play.json"),
    ("G6", "The model against the playout bot", "g6-search-*.json"),
]


# ------------------------------------------------------------------ numbers
# Every helper takes None (a missing number) and prints a dash.

def times(x: float | None, k: float) -> float | None:
    return None if x is None else x * k


def signed(x: float | None, digits: int = 2) -> str:
    return "–" if x is None else f"{x:+.{digits}f}"


def plain(x: float | None, digits: int = 2) -> str:
    return "–" if x is None else f"{x:.{digits}f}"


def share(x: float | None, digits: int = 1) -> str:
    return "–" if x is None else f"{100 * x:.{digits}f}%"


def count(n: int | None) -> str:
    return "–" if n is None else f"{n:,}"


def duration(seconds: float | None) -> str:
    """Seconds as h, min and s: '2 h 3 min', '5 min 7 s', '42 s', 'under 1 s'."""
    if seconds is None:
        return "–"
    if seconds < 1:
        return "under 1 s"
    s = round(seconds)
    h, rest = divmod(s, 3600)
    m, s = divmod(rest, 60)
    if h:
        return f"{h} h {m} min"
    if m:
        return f"{m} min {s} s"
    return f"{s} s"


def interval(low: float | None, high: float | None, digits: int = 2) -> str:
    return f"{signed(low, digits)} to {signed(high, digits)}"


def table(head: list[str], rows: list[list[str]]) -> str:
    out = ["| " + " | ".join(head) + " |", "|" + "|".join("---" for _ in head) + "|"]
    out += ["| " + " | ".join(r) + " |" for r in rows]
    return "\n".join(out)


def load(path: Path) -> dict | None:
    if not path.exists():
        return None
    return json.loads(path.read_text(encoding="utf-8"))


def not_run(name: str) -> str:
    return f"Not run for this model: `{name}` is missing."


def seconds_of(d: dict) -> float:
    return d.get("seconds") or 0.0


# ------------------------------------------------------------------ the parts

def e1(d: dict) -> tuple[str, float]:
    rows = d["rows"]
    body = [
        f"The model against each opponent in the arena, choice rule `{d.get('choice', '–')}`, "
        "eight seatings per deal. h is half the paired difference per seating (D158); "
        "points per deal are h × 50.",
        "",
        table(["Opponent", "h", "interval", "points per deal", "interval", "seed",
               "deals × 8 seatings", "engine", "run time"],
              [[r["opponent"], signed(r.get("h"), 3), interval(r.get("h_low"), r.get("h_high"), 3),
                signed(r.get("points_per_deal")), interval(r.get("points_low"), r.get("points_high")),
                str(r.get("seed", "–")), count(r.get("deals")), r.get("engine_version", "–"),
                duration(r.get("seconds"))]
               for r in rows]),
    ]
    return "\n".join(body), sum(seconds_of(r) for r in rows)


def e8(d: dict, ladder: dict | None = None) -> tuple[str, float]:
    engines = {r["opponent"]: r.get("engine_version", "–") for r in (ladder or {}).get("rows", [])}
    out = ["From E1's deal files: in each deal and seat, the model alone in that seat against "
           "the opponent alone in it, on the same cards. Grouped by the contract that seat "
           "declared. Two differences, the model minus the opponent: the seat's paper entry, "
           "and its paper reward × 50 (the entry less the mean of the other three; D262)."]
    for opp, block in d.items():
        for side, words in [("as_a", "declared by the model"), ("as_b", f"declared by {opp}")]:
            out += ["", f"Against {opp}, {words} (seed {block.get('seed', '–')}, "
                    f"{count(block.get('deals'))} deals, {count(block.get('pairs'))} pairs, "
                    f"engine {engines.get(opp, '–')} as in E1):", "",
                    table(["Contract", "count", "entry", "interval", "reward × 50", "interval"],
                          [[r["contract"], count(r.get("count")), signed(r.get("mean")),
                            interval(r.get("low"), r.get("high")), signed(r.get("rel_mean")),
                            interval(r.get("rel_low"), r.get("rel_high"))]
                           for r in block.get(side, [])])]
    return "\n".join(out), 0.0


LOSS_HEAD = ["Kind", "positions", "loss", "interval", "cross-fitted", "over 5 points",
             "chosen is best"]


def loss_rows(kinds: list[dict]) -> list[list[str]]:
    return [[k["kind"], count(k.get("positions")), plain(k.get("loss", {}).get("mean")),
             interval(k.get("loss", {}).get("low"), k.get("loss", {}).get("high")),
             signed(k.get("loss_cross_fitted", {}).get("mean")), share(k.get("share_over_5")),
             share(k.get("share_chosen_is_best"))] for k in kinds]


def worst(kinds: list[dict], n: int = 3) -> list[str]:
    rows = []
    for k in kinds:
        for w in k.get("worst_ten", [])[:n]:
            rows.append([k["kind"], str(w.get("deal")), str(w.get("step")), str(w.get("seat")),
                         str(w.get("chosen")), str(w.get("best")), plain(w.get("loss"))])
    return [table(["Kind", "deal", "step", "seat", "chosen", "best", "loss"], rows)] if rows else []


def e2(d: dict) -> tuple[str, float]:
    out = [
        f"Positions from the model's self-play ({count(d.get('self_play', {}).get('deals'))} deals), "
        f"{d.get('per_kind')} per kind, seed {d.get('seed')}, engine {d.get('engine_version')}. "
        f"{d.get('redraws_per_action')} redraws per action, at most {d.get('cap_on_actions')} "
        "actions (the chosen one and the model's most likely others), one playout per redraw. "
        "The loss is the best mean minus the chosen one's in points per deal (reading 2), "
        "biased up; the cross-fitted loss is biased down. Positions without enough redraws: "
        f"{d.get('positions_without_enough_redraws', 0)}.",
        "",
        table(LOSS_HEAD, loss_rows(d.get("kinds", []))),
        "",
        "The three worst positions per kind:",
        "",
    ] + worst(d.get("kinds", []))
    return "\n".join(out), seconds_of(d)


def e3(d: dict) -> tuple[str, float]:
    m, r = d["model"], d["rule_v0"]
    out = [f"The model's self-play and `rule-v0`'s on the same deals: {count(m.get('deals'))} deals, "
           f"seed {m.get('seed')}, engine {m.get('engine_version')}.", ""]
    names = [c["contract"] for c in m["contracts"]]
    names += [c["contract"] for c in r["contracts"] if c["contract"] not in names]
    bm = {c["contract"]: c for c in m["contracts"]}
    br = {c["contract"]: c for c in r["contracts"]}

    def cells(c):
        if c is None:
            return ["–", "–", "–"]
        return [share(c.get("share")), share(c.get("declarer_win_rate")),
                signed(c.get("declarer_mean_points"), 1)]

    out.append("Mean points are the declarer's paper entry (not reward × 50).")
    out.append("")
    out.append(table(["Contract", "model share", "win", "mean entry", "rule-v0 share", "win",
                      "mean entry"], [[n] + cells(bm.get(n)) + cells(br.get(n)) for n in names]))

    def keyed(rows, key):
        return {key(x): x for x in rows}

    ck = lambda c: (c["bonus"], c["side"])
    cm, cr = keyed(m["claims"], ck), keyed(r["claims"], ck)
    claim_keys = list(cm) + [k for k in cr if k not in cm]

    def claim(c):
        if c is None:
            return ["–", "–"]
        return [plain(times(c.get("rate_per_deal"), 100), 1), share(c.get("success_rate"))]

    out += ["", "Claims per 100 deals and how often they were made:", "",
            table(["Bonus", "side", "model rate", "made", "rule-v0 rate", "made"],
                  [[k[0], k[1]] + claim(cm.get(k)) + claim(cr.get(k)) for k in claim_keys])]
    kk = lambda k: (k["target"], k["level"])
    km, kr = keyed(m["kontras"], kk), keyed(r["kontras"], kk)
    said = [k for k in list(km) + [x for x in kr if x not in km]
            if (km.get(k) or {}).get("count") or (kr.get(k) or {}).get("count")]

    def kontra(k):
        if k is None:
            return ["–", "–"]
        return [plain(times(k.get("rate_per_deal"), 100), 2), share(k.get("success_rate"))]

    out += ["", "Kontras per 100 deals and the success of the side that said them (levels said "
            "at least once by either):", "",
            table(["Target", "level", "model rate", "success", "rule-v0 rate", "success"],
                  [[k[0], k[1]] + kontra(km.get(k)) + kontra(kr.get(k)) for k in said])]
    return "\n".join(out), seconds_of(d)


def e4(d: dict) -> tuple[str, float]:
    t = d["total"]
    n = t["hands"]
    bots = [("model", "model"), ("rule_v0", "rule-v0"), ("search_32_8", "playout bot 32:8"),
            ("search_128_8", "playout bot 128:8")]
    present = [(k, name) for k, name in bots if k in t]
    out = [f"{n} hands with a named best action, each checked by playouts (spec 033, criterion 8). "
           f"Seed of the playout bot {d.get('seed', '–')}, engine {d.get('engine_version')}. "
           f"The model passes {t['model']} of {n}.", "",
           table(["Kind", "hands"] + [name for _, name in present],
                 [[k["kind"], str(k["hands"])] + [str(k[key]) for key, _ in present]
                  for k in d["kinds"]] +
                 [["all", str(n)] + [str(t[key]) for key, _ in present]])]
    failed = [h for h in d["hands"] if not h["model_passes"]]
    if failed:
        out += ["", "Hands the model fails:", "",
                table(["Hand", "title", "named", "model", "model's probability of the named"],
                      [[h["id"], h["title"], h["named"], h["model"],
                        share(h.get("model_probability_of_named"))] for h in failed])]
    return "\n".join(out), seconds_of(d)


def e5(d: dict) -> tuple[str, float]:
    models = d.get("models_in_sessions", [])
    nets = sorted({f"{m['model']} at T = {m['temperature_hundredths'] / 100:g}" for m in models
                   if m.get("model") and m.get("temperature_hundredths") is not None})
    levels = ", ".join(f"{k} {v}" for k, v in d.get("deals_by_level", {}).items())
    out = [f"The app's export: {d.get('sessions')} sessions, {count(d.get('deals'))} finished deals "
           f"({levels or 'none'}). Seed {d.get('seed')}, engine {d.get('engine_version')}, "
           f"{d.get('redraws_per_action')} redraws per action, at most {d.get('cap_on_actions')} "
           f"actions, measured with `{d.get('model_label')}`. The chosen action is the recorded "
           f"one. The level \"net\" was played by: {', '.join(nets) or 'no session'}.",
           "", "### The agent's moves (the bot seats at the level \"net\")", "",
           table(LOSS_HEAD, loss_rows(d["agent"]["kinds"])),
           "", "### The user's moves (seat 0, all levels)", "",
           table(LOSS_HEAD, loss_rows(d["user"]["kinds"]))]
    for name, t in d.get("other_bots", {}).items():
        if t.get("positions"):
            out += ["", f"### The {name}' moves", "", table(LOSS_HEAD, loss_rows(t["kinds"]))]
    for level, t in d.get("user_by_level", {}).items():
        if t.get("positions"):
            out += ["", f"### The user's moves at the level \"{level}\"", "",
                    table(LOSS_HEAD, loss_rows(t["kinds"]))]
    return "\n".join(out), seconds_of(d)


def e7(d: dict) -> tuple[str, float]:
    sp = d["model_self_play"]
    rows = {}
    for s in sp["smearing"]:
        key = (s["group"], s["side"], "known" if s["partner_public"] else "hidden")
        rows.setdefault(key, {})[s["chooser"]] = s

    def of(c, who, field):
        return (c.get(who) or {}).get(field)

    out = [f"{count(d.get('deals_played'))} deals of the model's self-play, "
           f"{count(d.get('deals_with_a_partner'))} with a partner; seed {sp.get('seed')}, "
           f"engine {sp.get('engine_version')}. At each spot a teammate wins the trick so far.",
           "", "Share of spots where the seat gives the teammate its highest-point card (of "
           "spots where the values differ), and the mean card points given (of all spots):", "",
           table(["Group", "side", "partner", "spots", "where values differ", "model",
                  "rule-v0", "random", "model points", "rule-v0 points", "random points"],
                 [[g, side, known, count(of(c, "model", "spots")),
                   count(of(c, "model", "value_spots")),
                   share(of(c, "model", "highest_share")), share(of(c, "rule-v0", "highest_share")),
                   share(of(c, "random", "highest_share")), plain(of(c, "model", "mean_points")),
                   plain(of(c, "rule-v0", "mean_points")), plain(of(c, "random", "mean_points"))]
                  for (g, side, known), c in rows.items()]),
           "", "Share of spots where the seat takes the trick from the teammate (of spots where "
           "it can take it or leave it):", "",
           table(["Group", "side", "partner", "spots", "model", "rule-v0", "random"],
                 [[g, side, known, count(of(c, "model", "take_or_keep_spots")),
                   share(of(c, "model", "overtake_share")), share(of(c, "rule-v0", "overtake_share")),
                   share(of(c, "random", "overtake_share"))]
                  for (g, side, known), c in rows.items()])]
    leads = sp.get("called_leads", [])
    if leads:
        by = {}
        for x in leads:
            b = by.setdefault(x["leader"], [0, 0, 0])
            b[0] += x["count"]
            b[1] += x["count"] * x["trick"]
            b[2] += x["count"] if x["trick"] <= 3 else 0
        out += ["", "Every lead of the called suit, by the leader's role and the trick "
                "(criterion 14):", "",
                table(["Leader", "leads", "mean trick", "in tricks 1 to 3"],
                      [[who, count(b[0]), plain(b[1] / b[0], 1) if b[0] else "–",
                        share(b[2] / b[0]) if b[0] else "–"] for who, b in by.items()])]
    ag = d.get("against_rule_v0_play")
    if ag:
        out += ["", f"The same deals played out by `rule-v0` in all seats (seed {ag.get('seed')}, "
                f"engine {ag.get('engine_version')}): the declarer side's card points and wins, the "
                "model's play minus `rule-v0`'s.", "",
                table(["Group", "deals", "card points", "interval", "wins", "interval"],
                      [[g["group"], count(g["deals"]),
                        signed(g["card_points_model_minus_rule_v0"].get("mean")),
                        interval(g["card_points_model_minus_rule_v0"].get("low"),
                                 g["card_points_model_minus_rule_v0"].get("high")),
                        signed(g["declarer_won_model_minus_rule_v0"].get("mean"), 3),
                        interval(g["declarer_won_model_minus_rule_v0"].get("low"),
                                 g["declarer_won_model_minus_rule_v0"].get("high"), 3)]
                       for g in ag["by_group"] if g.get("deals")])]
    return "\n".join(out), seconds_of(d)


def g6(files: list[dict]) -> tuple[str, float]:
    rows = []
    for d in sorted(files, key=lambda f: f["search"]["budget"]["redraws_per_action"]):
        h = d["statistics"]["h"]
        b = d["search"]["budget"]
        per = d["search"].get("seconds_per_searched_decision")
        rows.append([f"{b['redraws_per_action']} redraws, cap {b['cap_on_actions']}",
                     signed(h.get("mean"), 3), interval(h.get("low"), h.get("high"), 3),
                     signed(times(h.get("mean"), 50), 1),
                     interval(times(h.get("low"), 50), times(h.get("high"), 50), 1),
                     "–" if per is None else f"{1000 * per:.1f} ms",
                     str(d.get("seed")), f"{count(d.get('deals'))} deals × {d.get('seatings')}",
                     str(d.get("engine_version")), duration(d.get("seconds"))])
    out = ["The model against the playout bot (`rule-v0` playouts on redrawn deals, D251). "
           "h is the model minus the bot; no pass or fail (G6). The time per decision is wall "
           "time on one thread.", "",
           table(["Budget", "h", "interval", "points per deal", "interval", "time per decision",
                  "seed", "size", "engine", "run time"], rows)]
    return "\n".join(out), sum(seconds_of(d) for d in files)


RENDER = {"E1": e1, "E2": e2, "E3": e3, "E4": e4, "E5": e5, "E7": e7}


# ------------------------------------------------------------------ the report

def render(label: str, folder: Path) -> str:
    sections = []
    times_ = []
    for part, title, name in PARTS:
        if part == "G6":
            files = [json.loads(p.read_text(encoding="utf-8"))
                     for p in sorted(folder.glob(name)) if not p.name.endswith("-deals.json")]
            body, secs = g6(files) if files else (not_run("g6-search-<R>-<K>.json"), None)
        else:
            d = load(folder / name)
            if d is None:
                body, secs = not_run(name), None
            elif part == "E8":
                body, secs = e8(d, load(folder / "ladder.json"))
            else:
                body, secs = RENDER[part](d)
        sections.append(f"## {part}. {title}\n\n{body}")
        times_.append((part, title, secs))
    run = [[p, t, "not run" if s is None else ("from E1's deals" if p == "E8" else duration(s))]
           for p, t, s in times_]
    total = sum(s for _, _, s in times_ if s)
    missing = [p for p, _, s in times_ if s is None]
    head = (f"# Evaluation of {label}\n\n"
            f"Written by `tools/eval_report.py` from `src/bots/results/eval/{label}/` "
            "(spec 033, criterion 12). Do not edit by hand: run the script again.\n\n"
            "Points per deal are the seat's paper reward × 50 (E1's unit), unless a table "
            "says otherwise.")
    timing = ("## Run times\n\nEach part's run time as its file records it (criterion 18). "
              "The runs used different thread counts; see each file.\n\n"
              + table(["Part", "", "run time"], run)
              + f"\n\nTotal of the parts run: {duration(total)}."
              + (f" Not run: {', '.join(missing)}." if missing else ""))
    return "\n\n".join([head, timing] + sections) + "\n"


def split_sections(text: str) -> dict[str, str]:
    """The report's sections by part (E1, ..., G6, 'Run times')."""
    out = {}
    for block in re.split(r"^## ", text, flags=re.M)[1:]:
        name, _, body = block.partition("\n")
        key = "Run times" if name.startswith("Run times") else name.split(".")[0]
        out[key] = body
    return out


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("label", help="the model's folder under src/bots/results/eval, e.g. tarok-c2")
    args = ap.parse_args(argv)
    folder = RESULTS / args.label
    if not folder.is_dir():
        print(f"{folder}: no such folder", file=sys.stderr)
        return 2
    DOCS.mkdir(parents=True, exist_ok=True)
    out = DOCS / f"{args.label}.md"
    out.write_text(render(args.label, folder), encoding="utf-8", newline="\n")
    print(f"wrote {out.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
