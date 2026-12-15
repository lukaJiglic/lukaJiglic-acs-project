"""The checks of a run with drawn rules (spec 036, criterion 28).

Two parts:

- `check_start`: the start checkpoint (after `rule_inputs.py`) against the base checkpoint. On
  stored states of random Default play, the start's actor and critic outputs under each preset
  equal the base's under the Default (criterion 16 on the real checkpoint).
- `check_log`: the run's TensorBoard log against the base run's. No NaN; no illegal action; the
  deal sums of the reward zero; each phase's entropy within half and twice the base's mean over
  its last 100 updates; `loss/critic` and `loss/critic_difference` under 1.5 times the base's;
  the trained seats' mean reward in the Default runs, over updates 51 to 100 and each later 100,
  not below zero by more than three standard errors; the cumulative share of each plan value
  within four binomial standard errors of its planned share (D298).

The entropy and the losses are read over the last 100 updates logged (fewer early in a run).
The standard error of the Default reward is that of the per-update means in its window. The
binomial standard error counts runs, not seat-deals: the plan draws once per run of 24 deals,
so the number of runs is the deals played divided by 24.

Run (cmd, from src\\train, venv active):

    python -m tarok_train.rules_check --run runs\\RUN --base runs\\BASE --config configs\\toggles-check.toml
    python -m tarok_train.rules_check --start runs\\BASE\\checkpoint-001000.pt runs\\toggles-check-start.pt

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
LOSS_TAGS = ("loss/critic", "loss/critic_difference")
DEAL_SUM_LIMIT = 1e-3  # points; a seat-deal's rewards sum to zero up to float error
START_LIMIT = 1e-5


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


def check_log(run: Path, base: Path, plan: dict, until: int = 0, share_sigmas: float = SHARE_SIGMAS) -> list:
    """The log checks. `until`: the update the log must reach (a checkpoint's), 0 for any.
    `share_sigmas`: the limit of the share checks in binomial standard errors."""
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
    return report


def check_start(base_checkpoint: Path, start_checkpoint: Path, states: int = 500) -> list:
    """The start's outputs under each preset against the base's under the Default."""
    import tarok_env
    import torch

    from .model import build_critic, build_network

    def load(path):
        data = torch.load(path, map_location="cpu", weights_only=True)
        net = build_network(data["config"]["model"], data["network"]).eval()
        critic = build_critic(data["config"]["model"]).eval()
        net.load_state_dict(data["model"])
        critic.load_state_dict(data["critic"])
        return net, critic, data["network"]

    rows = stored_states(states)
    base_net, base_critic, kind = load(base_checkpoint)
    start_net, start_critic, _ = load(start_checkpoint)
    want = outputs(base_net, base_critic, kind, rows, rows["state"], rows["critic"])
    report = []
    for preset in tarok_env.RULE_PRESETS:
        text = tarok_env.rules_text(preset)
        got = outputs(start_net, start_critic, kind, rows, under(rows["state"], text), under(rows["critic"], text))
        largest = max(float((a - b).abs().max()) for a, b in zip(want, got))
        report.append(Check(f"start {preset}", largest < START_LIMIT, f"largest difference {largest:.3g} on {states} states"))
    return report


def check_reads(checkpoint: Path, states: int = 500, limit: float = 1e-4) -> list:
    """A trained checkpoint reads the rule inputs: under each preset but the Default its outputs
    differ from its own Default outputs by more than `limit` somewhere (review of part 5: a run
    whose observation kept the Default features would pass every log check). The start was equal
    under every preset (`check_start`), so a difference is what the run learned."""
    import tarok_env
    import torch

    from .model import build_critic, build_network

    data = torch.load(checkpoint, map_location="cpu", weights_only=True)
    net = build_network(data["config"]["model"], data["network"]).eval()
    critic = build_critic(data["config"]["model"]).eval()
    net.load_state_dict(data["model"])
    critic.load_state_dict(data["critic"])
    rows = stored_states(states)
    own = outputs(net, critic, data["network"], rows, rows["state"], rows["critic"])
    report = []
    for preset in tarok_env.RULE_PRESETS:
        if preset == "default":
            continue
        text = tarok_env.rules_text(preset)
        got = outputs(net, critic, data["network"], rows, under(rows["state"], text), under(rows["critic"], text))
        largest = max(float((a - b).abs().max()) for a, b in zip(own, got))
        report.append(Check(f"reads {preset}", largest > limit, f"largest difference from the Default {largest:.3g} (more than {limit:g} wanted)"))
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
    parser.add_argument("--states", type=int, default=500)
    parser.add_argument("--until", type=int, default=0, help="with --run: the update the log must reach")
    parser.add_argument("--checkpoint", help="with --run: also check that this checkpoint reads the rule inputs")
    parser.add_argument("--share-sigmas", type=float, default=SHARE_SIGMAS, help="the share checks' limit in standard errors")
    args = parser.parse_args(argv)
    if args.start:
        report = check_start(Path(args.start[0]), Path(args.start[1]), args.states)
    elif args.run and args.base and args.config:
        from .train import load_config

        report = check_log(Path(args.run), Path(args.base), load_config(Path(args.config))["rules"], args.until, args.share_sigmas)
        if args.checkpoint:
            report += check_reads(Path(args.checkpoint), args.states)
    else:
        parser.error("give --start, or --run, --base and --config")
    for check in report:
        print(check.line())
    failed = [check.name for check in report if not check.ok]
    print(f"{len(report) - len(failed)} of {len(report)} checks pass" + (f"; failed: {', '.join(failed)}" if failed else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
