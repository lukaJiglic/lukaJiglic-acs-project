"""The checks of a run with drawn rules (spec 036, criterion 28).

Two parts:

- `check_start`: the start checkpoint (after `rule_inputs.py`) against the base checkpoint. On
  stored states of random Default play, the start's actor and critic outputs under each preset
  equal the base's under the Default (criterion 16 on the real checkpoint).
- `check_log`: the run's TensorBoard log against the base run's. No NaN; no illegal action; the
  deal sums of the reward zero; each phase's entropy within half and twice the base's mean over
  its last 100 updates; `loss/critic` and `loss/critic_difference` under 1.5 times the base's;
  the trained seats' mean reward in the Default runs (without the deals of a guided bid, spec 039), over updates 51 to 100 and each later 100,
  not below zero by more than three standard errors; the cumulative share of each plan value
  within four binomial standard errors of its planned share (D298).

The entropy and the losses are read over the last 100 updates logged (fewer early in a run).
The standard error of the Default reward is that of the per-update means in its window. The
binomial standard error counts runs, not seat-deals: the plan draws once per run of 24 deals,
so the number of runs is the deals played divided by 24.

Run (cmd, from src\\train, venv active):

    python -m tarok_train.rules_check --run runs\\RUN --base runs\\BASE --config configs\\toggles-check.toml
    python -m tarok_train.rules_check --start runs\\BASE\\checkpoint-001000.pt runs\\toggles-check-start.pt

A run that also draws the switch S6 (spec 037, criterion 22) gets more checks:

- `check_switch_off`: the start (after `rule_inputs.py --new-actions`) equals its base on Default
  states, at the legal slots.
- `check_new_actions`: the started model plays 5,000 switch-on deals in all seats. Its share of
  odprti berač bids (slot 10), overall and where berač (slot 8) is masked, is at most a tenth of
  berač's share; its share of raises (slot 89) at most a tenth of announced valat's (slot 81).
  Each limit has three standard errors on top. The check also asks that the run would try each
  new action at least 200 times: an action the start never samples is never learnt.
- in `check_log`: the two new contracts together stay under 5% of the switch-on deals, over
  updates 51 to 100 and each later 100. Each contract's declarer win rate is read every 200 of
  its deals; a fall over two reads in a row is reported, it does not fail the run.

    python -m tarok_train.rules_check --switch-start runs\\BASE\\checkpoint-001000.pt runs\\START.pt

Prints one line per check and exits 1 when any check fails. Writes nothing.
"""

from __future__ import annotations

import argparse
import math
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np

from .full_report import PHASES, scalars
from .rules import DEFAULT_LETTERS, PLAY_TOGGLES, RULE_LETTERS, SCORING_TOGGLES

WINDOW = 100
DEALS_PER_RUN = 24
SIGMAS = 3.0
SHARE_SIGMAS = 4.0  # D298: 26 share checks read at ten checkpoints
GUIDED_BIDS = 200  # spec 039, criterion 10: guided bids by update 100
PROBABILITY_RISE = 10.0  # spec 039, criterion 17: the bid's own probability, 300 updates after its loss is on
LEARNT = 0.01  # spec 039, criterion 17: from this probability on the bid counts as learnt
LEARNT_WITH_FLOOR = 0.05  # spec 039, criterion 24: the floor itself holds the bid near 0.01
BID_FALL = 5.0  # spec 039, criterion 24: nats under the best BID_WINDOW-update mean so far
BID_WINDOW = 10
LOSS_TAGS = ("loss/critic", "loss/critic_difference")
DEAL_SUM_LIMIT = 1e-3  # points; a seat-deal's rewards sum to zero up to float error
START_LIMIT = 1e-5
NEW_CONTRACTS = ("odprti_berac", "barvni_valat")  # spec 037: the names in the log's tags
NEW_CONTRACT_LIMIT = 0.05  # spec 037, criterion 22: of the switch-on deals, both together
READ_DEALS = 200  # spec 037, criterion 22: deals of a new contract per win-rate read
SWITCH_FEATURE = 1368  # docs/encoding.md, G2: the switch S6 is on
BERAC, ODPRTI_BERAC, VALAT_SAID, RAISE = 8, 10, 81, 89  # action slots


@dataclass
class Check:
    name: str
    ok: bool
    detail: str

    def line(self) -> str:
        return f"{'ok  ' if self.ok else 'FAIL'} {self.name}: {self.detail}"


def planned_values(plan: dict) -> list:
    """(toggle, letter, planned share of seat-deals) for every value of every toggle drawn."""
    d, p = plan["default_share"], plan["play_share"]
    out = []
    for toggle in plan["toggles"]:
        letters = RULE_LETTERS[toggle]
        default = DEFAULT_LETTERS[toggle]
        for letter in letters:
            if toggle in SCORING_TOGGLES:
                other = (1.0 - d) / len(letters)
            elif toggle in PLAY_TOGGLES:
                other = (1.0 - d) * p
            else:
                raise ValueError(f"{toggle} is not drawn by a rules plan")
            share = other if letter != default else 1.0 - (len(letters) - 1) * other
            out.append((toggle, letter, share))
    switch = plan.get("switch_share", 0.0)
    if switch > 0.0:  # spec 037: S6 a (on) in that share of the drawn runs
        on = (1.0 - d) * switch
        out += [("S6", "a", on), ("S6", "b", 1.0 - on)]
    return out


def planned_default(plan: dict) -> float:
    """The planned share of runs played exactly under the Default."""
    d, p = plan["default_share"], plan["play_share"]
    drawn_default = 1.0
    for toggle in plan["toggles"]:
        if toggle in SCORING_TOGGLES:
            drawn_default *= 1.0 / len(RULE_LETTERS[toggle])
        else:
            drawn_default *= 1.0 - p
    drawn_default *= 1.0 - plan.get("switch_share", 0.0)  # spec 037: the switch on is not the Default
    return d + (1.0 - d) * drawn_default


def _series(values: dict, tag: str) -> dict:
    return values.get(tag, {})


def _window_mean(series: dict, last: int, count: int = WINDOW) -> float:
    steps = [s for s in series if last - count < s <= last]
    return float(np.mean([series[s] for s in steps])) if steps else math.nan


def base_levels(base: Path) -> dict:
    """The base run's mean over its last 100 updates: each phase's entropy and each loss."""
    values = scalars(Path(base))
    last = max(_series(values, "loss/total"))
    tags = [f"entropy/{phase}" for phase in PHASES] + list(LOSS_TAGS)
    return {tag: _window_mean(_series(values, tag), last) for tag in tags}


def win_rate_reads(values: dict, name: str) -> list:
    """(last update, deals, win rate) of each read: one per READ_DEALS deals of the contract."""
    deals, wins = _series(values, f"rules/{name}_deals"), _series(values, f"rules/{name}_declarer_wins")
    reads, played, won = [], 0.0, 0.0
    for update in sorted(deals):
        played += deals[update]
        won += wins.get(update, 0.0)
        if played >= READ_DEALS:
            reads.append((update, int(played), won / played))
            played = won = 0.0
    return reads


def new_contract_checks(values: dict, last: int) -> list:
    """Spec 037, criterion 22: how often the two new contracts are played, and how they go."""
    report = []
    share, deals = _series(values, "rules/switch_deal_share"), _series(values, "deals/count")
    played = [_series(values, f"rules/{name}_deals") for name in NEW_CONTRACTS]
    for start, end in [(51, 100)] + [(s, s + 99) for s in range(101, last + 1, WINDOW)]:
        if end > last:
            break
        steps = range(start, end + 1)
        missing = [s for s in steps if s not in share or s not in deals or any(s not in p for p in played)]
        name = f"new contracts {start}-{end}"
        on = 0.0 if missing else sum(share[s] * deals[s] for s in steps)
        if missing or on <= 0:
            report.append(Check(name, False, f"no counts in the log for {len(missing)} updates" if missing else "no switch-on deal"))
            continue
        new = sum(p[s] for p in played for s in steps)
        report.append(Check(name, new / on < NEW_CONTRACT_LIMIT, f"{new:.0f} of {on:.0f} switch-on deals, {new / on:.2%} (limit {NEW_CONTRACT_LIMIT:.0%})"))
    for name in NEW_CONTRACTS:
        reads = win_rate_reads(values, name)
        rates = [rate for _, _, rate in reads]
        text = ", ".join(f"{rate:.1%} to update {update}" for update, _, rate in reads) or f"no read yet (fewer than {READ_DEALS} deals)"
        if any(a > b > c for a, b, c in zip(rates, rates[1:], rates[2:])):
            text += "; REPORT: the win rate fell over two reads in a row"
        report.append(Check(f"wins {name}", True, text))
    return report


def check_log(
    run: Path, base: Path, plan: dict, until: int = 0, share_sigmas: float = SHARE_SIGMAS, warmup: int = 0,
    learnt: float = LEARNT,
) -> list:
    """The log checks. `until`: the update the log must reach (a checkpoint's), 0 for any.
    `share_sigmas`: the limit of the share checks in binomial standard errors. `warmup`: the
    updates without the policy loss at a guided bid (spec 039). `learnt`: see `guided_checks`."""
    values = scalars(Path(run))
    levels = base_levels(base)
    last = max(_series(values, "loss/total"))
    report = []
    if until:
        report.append(Check("updates", last >= until, f"the log reaches update {last}, the check asks {until}"))

    bad = sorted(
        tag for tag, series in values.items() if any(not math.isfinite(v) for v in series.values())
    )
    report.append(Check("nan", not bad, f"tags with NaN or inf: {bad}" if bad else f"none up to update {last}"))
    illegal_series = _series(values, "env/illegal_actions")
    illegal = sum(illegal_series.values())
    report.append(
        Check("illegal", bool(illegal_series) and illegal == 0, f"{illegal:g} illegal actions" if illegal_series else "no env/illegal_actions in the log")
    )
    deal_sum = max(_series(values, "reward/deal_sum_abs_max").values(), default=math.nan)
    report.append(Check("deal_sum", deal_sum <= DEAL_SUM_LIMIT, f"largest |deal sum| {deal_sum:.3g} (limit {DEAL_SUM_LIMIT})"))

    for phase in PHASES:
        tag = f"entropy/{phase}"
        level, now = levels[tag], _window_mean(_series(values, tag), last)
        ratio = now / level if level > 0 else math.nan
        report.append(Check(tag, 0.5 <= ratio <= 2.0, f"{now:.4f}, {ratio:.2f} times the base's {level:.4f}"))
    for tag in LOSS_TAGS:
        level, now = levels[tag], _window_mean(_series(values, tag), last)
        ratio = now / level if level > 0 else math.nan
        report.append(Check(tag, ratio < 1.5, f"{now:.4f}, {ratio:.2f} times the base's {level:.4f}"))

    reward, weight = _series(values, "rules/default_reward"), _series(values, "rules/default_seat_deals")
    for start, end in [(51, 100)] + [(s, s + 99) for s in range(101, last + 1, WINDOW)]:
        if end > last:
            break
        steps = [s for s in range(start, end + 1) if s in reward and weight.get(s, 0) > 0]
        means = np.array([reward[s] for s in steps])
        if len(means) < 2:
            report.append(Check(f"default_reward {start}-{end}", False, "too few updates with Default runs"))
            continue
        mean = float(np.average(means, weights=[weight[s] for s in steps]))
        se = float(means.std(ddof=1) / math.sqrt(len(means)))
        report.append(
            Check(f"default_reward {start}-{end}", mean >= -SIGMAS * se, f"{mean:+.3f} (SE {se:.3f}, {len(means)} updates)")
        )

    seat_deals = _series(values, "rules/seat_deals")
    total = sum(seat_deals.values())
    runs = sum(_series(values, "deals/count").values()) / DEALS_PER_RUN
    shares = [(f"share {t}_{l}", f"rules/{t}_{l}", s) for t, l, s in planned_values(plan)]
    shares.append(("share default", "rules/default_share", planned_default(plan)))
    for name, tag, planned in shares:
        series = _series(values, tag)
        got = sum(series.get(s, 0.0) * n for s, n in seat_deals.items()) / total if total else math.nan
        se = math.sqrt(planned * (1.0 - planned) / runs) if runs else math.nan
        ok = abs(got - planned) <= share_sigmas * se
        report.append(Check(name, ok, f"{got:.4f}, planned {planned:.4f} (SE {se:.4f} over {runs:.0f} runs)"))
    if plan.get("switch_share", 0.0) > 0.0:
        report += new_contract_checks(values, last)
    if _series(values, "guided/bids"):
        report += guided_checks(values, last, warmup, learnt)
    return report


def bid_fall(series: dict) -> int | None:
    """The first update at which the mean log-probability of the bid lies more than BID_FALL nats
    under the best mean of BID_WINDOW updates in a row before it (spec 039, criterion 24). None: never."""
    steps = sorted(series)
    best = -math.inf
    for k, step in enumerate(steps):
        if series[step] < best - BID_FALL:
            return step
        if k + 1 >= BID_WINDOW:
            best = max(best, float(np.mean([series[s] for s in steps[k + 1 - BID_WINDOW : k + 1]])))
    return None


def guided_checks(values: dict, last: int, warmup: int = 0, learnt: float = LEARNT) -> list:
    """Spec 039, criteria 10 and 17, for a run with guided bids: at least GUIDED_BIDS of them by
    update 100, and then what the bid learns.

    A log with the advantage at the guided bids (part 4) is read by two numbers: the mean
    advantage over the 50 updates before the bid's loss is on (at update 100 without a warm-up)
    is above 0, and 300 updates later the network's own probability of the bid is at least
    PROBABILITY_RISE times that of the first 50 updates. A bid whose probability is `learnt` or
    more (LEARNT, or LEARNT_WITH_FLOOR in a run with a floor) passes both: the critic then expects the bid, so its advantage goes to 0.

    An older log has only the declarers' mean entry, which at update 300 may not be below that
    of updates 51 to 100 (criterion 10). Its noise is larger than any change it could show.
    """
    report = []
    made = sum(v for step, v in _series(values, "guided/bids").items() if step <= 100)
    if last >= 100:
        report.append(Check("guided bids by update 100", made >= GUIDED_BIDS, f"{made:.0f} (at least {GUIDED_BIDS} wanted)"))

    def mean(tag, weight, start, end):
        counts, series = _series(values, weight), _series(values, tag)
        count = sum(counts.get(s, 0.0) for s in range(start, end + 1))
        total = sum(counts.get(s, 0.0) * series.get(s, 0.0) for s in range(start, end + 1))
        return total / count if count else math.nan

    if not _series(values, "guided/bid_advantage"):
        if last >= 300:
            tags = "guided/guided_entry", "guided/guided_played"
            early, late = mean(*tags, 51, 100), mean(*tags, 251, 300)
            report.append(Check("guided entry at update 300", late >= early, f"{late:+.1f} points, {early:+.1f} at update 100"))
        return report
    held = _series(values, "guided/logp_mean")
    if held:  # part 5
        fall = bid_fall(held)
        now = f"mean log-probability {held[max(held)]:.2f} at update {max(held)}"
        report.append(Check("the bid is held", fall is None, now if fall is None else f"lost at update {fall}; {now}"))
        # With a floor near 0.01 a learnt bid can be lost by less than BID_FALL nats. Reported, not a check.
        if last >= 100:
            shares = [mean("guided/probability", "guided/spots", end - 49, end) for end in range(100, last + 1, 50)]
            text = f"{shares[-1]:.3f} over the last 50 updates read, best {max(shares):.3f}"
            if max(shares) >= learnt > shares[-1]:
                text += "; REPORT: the bid was learnt and has fallen back"
            report.append(Check("the bid's probability", True, text))
    on = max(warmup, 100)
    if last >= on:
        gain = mean("guided/bid_advantage", "guided/bid_advantage_count", on - 49, on)
        chance = mean("guided/probability", "guided/spots", on - 49, on)
        report.append(Check(
            f"guided advantage at update {on}", gain > 0.0 or chance >= learnt,
            f"{gain:+.1f} points over 50 updates (above 0 wanted), the bid's probability {chance:.2e}",
        ))
    if last >= warmup + 300:
        tags = "guided/probability", "guided/spots"
        early, late = mean(*tags, 1, 50), mean(*tags, warmup + 251, warmup + 300)
        report.append(Check(
            f"guided probability at update {warmup + 300}", late >= min(PROBABILITY_RISE * early, learnt),
            f"{late:.2e}, {early:.2e} in the first 50 updates (at least {PROBABILITY_RISE:g} times that, or {learnt:g}, wanted)",
        ))
    return report


def load_networks(path: Path) -> tuple:
    """(actor, critic, network kind, the checkpoint's data) on the CPU."""
    import torch

    from .model import build_critic, build_network

    data = torch.load(path, map_location="cpu", weights_only=True)
    net = build_network(data["config"]["model"], data["network"]).eval()
    critic = build_critic(data["config"]["model"]).eval()
    net.load_state_dict(data["model"])
    critic.load_state_dict(data["critic"])
    return net, critic, data["network"], data


def check_start(base_checkpoint: Path, start_checkpoint: Path, states: int = 500) -> list:
    """The start's outputs under each preset against the base's under the Default."""
    import tarok_env

    rows = stored_states(states)
    base_net, base_critic, kind, _ = load_networks(base_checkpoint)
    start_net, start_critic, _, _ = load_networks(start_checkpoint)
    want = outputs(base_net, base_critic, kind, rows, rows["state"], rows["critic"])
    report = []
    for preset in tarok_env.RULE_PRESETS:
        text = tarok_env.rules_text(preset)
        got = outputs(start_net, start_critic, kind, rows, under(rows["state"], text), under(rows["critic"], text))
        largest = max(float((a - b).abs().max()) for a, b in zip(want, got))
        report.append(Check(f"start {preset}", largest < START_LIMIT, f"largest difference {largest:.3g} on {states} states"))
    return report


def check_switch_off(base_checkpoint: Path, start_checkpoint: Path, states: int = 500) -> list:
    """Spec 037: with the switch off the start equals its base. The Q of slots 10 and 89 is copied
    from 8 and 81, so the outputs per slot are compared at the legal slots."""
    import torch

    rows = stored_states(states)
    base_net, base_critic, kind, _ = load_networks(base_checkpoint)
    start_net, start_critic, _, _ = load_networks(start_checkpoint)
    mask = torch.from_numpy(rows["mask"])
    largest = 0.0
    for index, (a, b) in enumerate(
        zip(
            outputs(base_net, base_critic, kind, rows, rows["state"], rows["critic"]),
            outputs(start_net, start_critic, kind, rows, rows["state"], rows["critic"]),
        )
    ):
        gap = (a - b).abs()
        if index == 1:  # Q per slot
            gap = gap.masked_fill(~mask, 0.0)
        largest = max(largest, float(gap.max()))
    return [Check("start, switch off", largest < START_LIMIT, f"largest difference {largest:.3g} on {states} states")]


def tenth_check(name: str, new: tuple, source: tuple) -> Check:
    """(times taken, times legal) of a new action and of its source: at most a tenth of the
    source's share, plus three standard errors of the difference."""
    if not new[1]:
        return Check(name, True, "never legal")
    p, q = new[0] / new[1], source[0] / max(source[1], 1)
    se = math.sqrt(p * (1 - p) / new[1] + q * (1 - q) / max(source[1], 1) / 100.0)
    limit = q / 10.0 + SIGMAS * se
    return Check(name, p <= limit, f"{new[0]} of {new[1]} ({p:.3%}); its source {source[0]} of {source[1]} ({q:.3%}); limit {limit:.3%}")


def tries_check(name: str, per_deal: float, run_deals: float) -> Check:
    """Whether a run would try the action at all: the tries its start policy expects over the run's
    switch-on deals. PPO learns only from actions it samples; with fewer than READ_DEALS tries the
    run says nothing about the action (found on the real start, 2026-12-15)."""
    tries = per_deal * run_deals
    return Check(name, tries >= READ_DEALS, f"{tries:.3g} tries expected over {run_deals:.0f} switch-on deals (at least {READ_DEALS} wanted)")


def check_new_actions(start_checkpoint: Path, deals: int = 5000, tables: int = 500, seed: int = 3722, run_deals: float = 128_000) -> list:
    """Spec 037, criterion 22, update 0: the started model plays `deals` deals with the switch on
    in all four seats, sampling as in training. Counted at every decision of each table's first deal.

    A share is the times the action was taken over the decisions where it was legal. Where both are
    legal the start is at a tenth of berač by its making; where berač is masked, nothing promises it
    (spec 037, reading 2), and that also moves the overall share.

    `run_deals`: the switch-on deals of the planned run (1,000 updates of 512 deals, a quarter of
    them switch-on), for the expected number of tries."""
    import torch

    from .env import EngineEnv
    from .evaluate import chunk_seeds, network_agent

    net, _, kind, data = load_networks(start_checkpoint)
    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    make_agent = network_agent(net.to(device), data["config"]["model"], device, seed)
    plan = {"default_share": 0.0, "play_share": 0.0, "toggles": [], "switch_share": 1.0}
    counts = {key: np.zeros(2, dtype=np.int64) for key in ("berac", "open", "both", "open_alone", "valat", "raise")}

    def count(key, legal, taken):
        counts[key] += (int(taken.sum()), int(legal.sum()))

    expected = {ODPRTI_BERAC: 0.0, RAISE: 0.0}  # the summed probability of each new action
    chunks = chunk_seeds(deals, tables, seed)

    def add_expected(obs, rows):
        if not len(rows):
            return
        mask = torch.from_numpy(obs["mask"][rows]).to(device)
        state = torch.from_numpy(obs["state"][rows]).to(device)
        with torch.no_grad():
            if kind == "transformer":
                tokens = torch.from_numpy(obs["tokens"][rows]).long().to(device)
                out = net.forward_prefix(tokens, torch.from_numpy(obs["n_tokens"][rows]).long().to(device), state, mask)
            else:
                out = net(state, mask)
        chance = out.logits.masked_fill(~mask, float("-inf")).softmax(-1)
        for slot in expected:
            expected[slot] += float(chance[:, slot].double().sum())

    for chunk in chunks:
        env = EngineEnv(tables, chunk, 6, rules=plan)
        agent = make_agent(tables)
        rows = np.arange(tables)
        playing = np.ones(tables, dtype=bool)
        while playing.any():
            obs = env.observe()
            action = np.asarray(agent(rows, obs)).astype(np.int64)
            mask = obs["mask"]
            add_expected(obs, np.flatnonzero(playing & (mask[:, ODPRTI_BERAC] | mask[:, RAISE])))
            for key, slot in (("berac", BERAC), ("open", ODPRTI_BERAC), ("valat", VALAT_SAID), ("raise", RAISE)):
                legal = playing & mask[:, slot]
                count(key, legal, legal & (action == slot))
            alone = playing & mask[:, ODPRTI_BERAC] & ~mask[:, BERAC]
            count("open_alone", alone, alone & (action == ODPRTI_BERAC))
            both = playing & mask[:, ODPRTI_BERAC] & mask[:, BERAC]
            count("both", both, both & (action == ODPRTI_BERAC))
            done, _, _ = env.step(action)
            playing &= ~done
    got = {key: (int(v[0]), int(v[1])) for key, v in counts.items()}
    return [
        tenth_check("start odprti berac", got["open"], got["berac"]),
        tenth_check("start odprti berac, berac legal", got["both"], got["berac"]),
        tenth_check("start odprti berac, berac masked", got["open_alone"], got["berac"]),
        tenth_check("start raise", got["raise"], got["valat"]),
        tries_check("tries odprti berac", expected[ODPRTI_BERAC] / (len(chunks) * tables), run_deals),
        tries_check("tries raise", expected[RAISE] / (len(chunks) * tables), run_deals),
    ]


def check_reads(checkpoint: Path, states: int = 500, limit: float = 1e-4, switch: bool = False) -> list:
    """A trained checkpoint reads the rule inputs: under each preset but the Default its outputs
    differ from its own Default outputs by more than `limit` somewhere (review of part 5: a run
    whose observation kept the Default features would pass every log check). The start was equal
    under every preset (`check_start`), so a difference is what the run learned.

    `switch` (spec 037): also under the Default with only the switch on. Its inputs start at zero."""
    import tarok_env

    net, critic, kind, _ = load_networks(checkpoint)
    rows = stored_states(states)
    own = outputs(net, critic, kind, rows, rows["state"], rows["critic"])
    report = []
    for preset in tarok_env.RULE_PRESETS:
        if preset == "default":
            continue
        text = tarok_env.rules_text(preset)
        got = outputs(net, critic, kind, rows, under(rows["state"], text), under(rows["critic"], text))
        largest = max(float((a - b).abs().max()) for a, b in zip(own, got))
        report.append(Check(f"reads {preset}", largest > limit, f"largest difference from the Default {largest:.3g} (more than {limit:g} wanted)"))
    if switch:
        state, critic_rows = rows["state"].copy(), rows["critic"].copy()
        state[:, SWITCH_FEATURE] = critic_rows[:, SWITCH_FEATURE] = 1.0
        got = outputs(net, critic, kind, rows, state, critic_rows)
        largest = max(float((a - b).abs().max()) for a, b in zip(own, got))
        report.append(Check("reads the switch", largest > limit, f"largest difference from the switch off {largest:.3g} (more than {limit:g} wanted)"))
    return report


def stored_states(count: int = 500, seed: int = 16) -> dict:
    """`count` observations of random Default play: tokens, lengths, states, masks and critic rows."""
    from .env import EngineEnv

    env = EngineEnv(100, seed, 2)
    rows = {name: [] for name in ("tokens", "n_tokens", "state", "mask", "critic")}
    step = 0
    while sum(len(chunk) for chunk in rows["state"]) < count:
        env.run_random(7, step)
        obs = env.observe()
        for name in rows:
            rows[name].append(np.array(obs[name], copy=True))
        step += 1
    return {name: np.concatenate(chunks)[:count] for name, chunks in rows.items()}


def under(features: np.ndarray, rules_text: str) -> np.ndarray:
    """The rows with their rule features set to those of a text form."""
    import tarok_env

    out = features.copy()
    letters = dict(item.split("=") for item in rules_text.split(","))
    for toggle, letter, feature in tarok_env.rule_slots():
        out[:, feature] = 1.0 if letters[toggle] == letter else 0.0
    return out


def outputs(net, critic, kind, rows, state, critic_rows) -> list:
    import torch

    tokens = torch.from_numpy(rows["tokens"]).long()
    length = torch.from_numpy(rows["n_tokens"]).long()
    mask = torch.from_numpy(rows["mask"])
    state = torch.from_numpy(state)
    with torch.no_grad():
        out = net.forward_prefix(tokens, length, state, mask) if kind == "transformer" else net(state, mask)
        value = critic(torch.from_numpy(critic_rows))
    logits = out.logits.masked_fill(~mask, 0.0)
    return [logits, out.q, out.value, out.partner, out.cards, value]


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="The checks of a run with drawn rules (spec 036, criterion 28).")
    parser.add_argument("--run", help="the run folder")
    parser.add_argument("--base", help="the base run's folder")
    parser.add_argument("--config", help="the run's config (its [rules] plan)")
    parser.add_argument("--start", nargs=2, metavar=("BASE_CHECKPOINT", "START_CHECKPOINT"))
    parser.add_argument("--switch-start", nargs=2, metavar=("BASE_CHECKPOINT", "START_CHECKPOINT"), help="spec 037: the start of a run that draws the switch")
    parser.add_argument("--deals", type=int, default=5000, help="with --switch-start: switch-on deals played")
    parser.add_argument("--states", type=int, default=500)
    parser.add_argument("--until", type=int, default=0, help="with --run: the update the log must reach")
    parser.add_argument("--checkpoint", help="with --run: also check that this checkpoint reads the rule inputs")
    parser.add_argument("--share-sigmas", type=float, default=SHARE_SIGMAS, help="the share checks' limit in standard errors")
    args = parser.parse_args(argv)
    if args.start:
        report = check_start(Path(args.start[0]), Path(args.start[1]), args.states)
    elif args.switch_start:
        report = check_switch_off(Path(args.switch_start[0]), Path(args.switch_start[1]), args.states)
        report += check_new_actions(Path(args.switch_start[1]), args.deals)
    elif args.run and args.base and args.config:
        from .train import load_config

        cfg = load_config(Path(args.config))
        plan = cfg["rules"]
        learnt = LEARNT_WITH_FLOOR if cfg["guided"]["floor_weight"] > 0 else LEARNT
        report = check_log(Path(args.run), Path(args.base), plan, args.until, args.share_sigmas, cfg["guided"]["warmup"], learnt)
        if args.checkpoint:
            report += check_reads(Path(args.checkpoint), args.states, switch=plan["switch_share"] > 0.0)
    else:
        parser.error("give --start, --switch-start, or --run, --base and --config")
    for check in report:
        print(check.line())
    failed = [check.name for check in report if not check.ok]
    print(f"{len(report) - len(failed)} of {len(report)} checks pass" + (f"; failed: {', '.join(failed)}" if failed else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
