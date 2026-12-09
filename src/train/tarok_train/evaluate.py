"""A checkpoint on seeded deals: against random legal play (spec 008, criteria 7, 8 and 15),
or against another checkpoint (spec 015, criteria 11 to 15).

Run (cmd, from the repo root, venv active):

    python -m tarok_train.evaluate --checkpoint src\\train\\runs\\<run folder>\\checkpoint-000200.pt --deals 2000 --seed 2008 --records 100
    python -m tarok_train.evaluate --checkpoint <the same> --deals 2000 --seed 2008 --untrained
    python -m tarok_train.evaluate --checkpoint <A> --opponent <B> --deals 2000 --seed 5151
    python -m tarok_train.evaluate --checkpoint <the same> --opponent silent-random --deals 2000 --seed 2008

`--opponent` names who plays the three other seats: `random` (the default), `silent-random`
or a checkpoint. `silent-random` (spec 018) is random legal play that says "done" at every
turn of the round of announcements: random legal play announces a valat in almost every deal
of deal flow B, the silent one never says anything in the round. Its result goes to
`evaluation-NNNNNN-vs-silent-random.json` and reports where the interval lies (above zero,
below zero, or neither), not "beats random". The JSON's `opponent_kind` is random,
silent-random or checkpoint.

Every deal is played four times: with the agent in seat 0, 1, 2 and 3, and random
legal play in the other three seats. The cards of a deal depend only on the seed and
the deal's number, so the four seatings see the same cards. The value of a deal is
the mean of the agent's four rewards. Reported: the mean over the deals and its 95%
interval (mean plus and minus 1.96 standard errors over the deals). The agent "beats
random" when the lower end of the interval is above zero.

The agent samples from its policy, as in training. With `--untrained` the network
of the checkpoint's config is built with the run's seed and no weights are loaded:
the same network before its first update.

The random numbers of the sampling come from one generator per network for the whole
evaluation, seeded with `--seed` (the opponent's with `--seed` + 1). No chunk of deals
and no seating gets the numbers of another one. (Until the review of spec 015 every
environment started a new generator from the same seed. A table index then met the same
numbers in every chunk, the deal values were tied to each other, and the interval was too
narrow for policies that depend little on the cards. Files made before that fix cannot
be repeated to the digit with this code.)

`--records N` exports the first N deals (agent in seat 0) as game records of spec 006
and replays each one: the replay must give the entries the environment reported.

Against random legal play this is a test of the wiring, not a measure of playing strength.

With `--opponent B` the three other seats are played by checkpoint B, which samples from
its policy too, with its own seeded generator. The value of a deal is then what one seat of
A earns among three seats of B: above zero means A does better in that company than B does.
The result goes to `evaluation-NNNNNN-vs-<run folder of B>-MMMMMM.json` next to A (N: A's
updates, M: B's), so it never replaces the file of the evaluation against random play, and
two runs of one name give two files. The same pair with another seed, other deals or other
tables has the same file name: an existing file is replaced only with `--overwrite`. No
chunk of deals may use the training seed of A or of B.
"""

from __future__ import annotations

import argparse
import json
import math
import sys
import time
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import torch

import tarok_env

from . import contract as C
from . import suits
from .env import EngineEnv
from .train import warn_if_other_sources
from .model import Actor, build_network

SEATS = 4


def interval(values) -> tuple:
    """(mean, low, high): the mean and its 95% interval, 1.96 standard errors on each side."""
    values = np.asarray(values, dtype=np.float64)
    mean = float(values.mean())
    error = float(values.std(ddof=1) / np.sqrt(len(values))) if len(values) > 1 else float("inf")
    return mean, mean - 1.96 * error, mean + 1.96 * error


def first_legal(rows, obs) -> np.ndarray:
    """The lowest legal slot at each of the tables `rows`. A fixed rule for the tests."""
    return obs["mask"][rows].argmax(axis=1)


class RandomLegal:
    """Random legal play: every legal slot with the same chance."""

    def __init__(self, seed: int):
        self.rng = np.random.default_rng(seed)

    def __call__(self, rows, obs) -> np.ndarray:
        mask = obs["mask"][rows]
        scores = self.rng.random(mask.shape, dtype=np.float32)
        scores[~mask] = -1.0
        return scores.argmax(axis=1)


DONE_SLOT = C.ACTION_GROUPS["ANNOUNCE_DONE"][0]  # legal in the round of announcements, and only there


class SilentRandom(RandomLegal):
    """Random legal play that says nothing in the round of announcements (spec 018, criterion 6).

    Outside the round: every legal slot with the same chance, the same numbers as `RandomLegal`
    with the same seed. In the round ("done" is legal there and nowhere else): "done" at every
    turn, so no announcement and no kontra. The numbers are drawn for every table whatever its
    phase, so the stream does not depend on how many tables stand in the round.
    """

    def __call__(self, rows, obs) -> np.ndarray:
        action = super().__call__(rows, obs)
        return np.where(obs["mask"][rows][:, DONE_SLOT], DONE_SLOT, action)


# The fixed opponents of `--opponent`, by name: the file name of the result and its JSON name it.
FIXED_OPPONENTS = {
    "random": ("random legal play", RandomLegal),
    "silent-random": ("random legal play, \"done\" at every turn of the round of announcements (silent-random)", SilentRandom),
}


def network_agent(net, cfg_model: dict, device, seed: int):
    """`make_agent` for `evaluate`: the network samples from its masked policy.

    Every call of the result gives an agent for one environment of `n_tables` tables,
    with its own acting cache (the transformer). All of them draw from ONE generator,
    made here and seeded with `seed`: the environments of an evaluation are played one
    after the other, so each gets the next random numbers and none gets them twice.
    A new generator per environment from the same seed would give every chunk of deals
    and every seating the same numbers at the same table (review of spec 015, point 1).
    Make a new `network_agent` for a new evaluation.
    """
    device = torch.device(device)
    generator = torch.Generator(device=device).manual_seed(seed)
    # Spec 034: a network of version 2 reads its rows in the seat's canonical suit order. A config
    # from before the spec has no key: version 1.
    suit_map = suits.for_version(cfg_model.get("encoding_version", C.ENCODING_VERSION))
    names = ("seat", "deal", "n_tokens", "tokens", "state", "mask") + (("suit_order",) if suit_map else ())

    def make_agent(n_tables: int):
        actor = Actor(net, None, n_tables, device, cfg_model)

        def agent(rows, obs) -> np.ndarray:
            view = {name: obs[name][rows] for name in names}
            if suit_map is not None:
                view = suit_map.canonical(view)
            action, _, _ = actor.act(
                rows,
                view["seat"],
                view["deal"],
                view["n_tokens"],
                np.zeros(len(rows), dtype=bool),
                torch.from_numpy(view["tokens"]).to(device).long(),
                torch.from_numpy(view["state"]).to(device),
                torch.from_numpy(view["mask"]).to(device),
                generator,
            )
            action = action.cpu().numpy()
            return action if suit_map is None else suit_map.real_slots(view["suit_order"], action)

        return agent

    return make_agent


@dataclass
class Seating:
    """The first deal of every table of an environment, with the agent in one seat."""

    reward: np.ndarray  # (n,) the agent's reward
    entries: np.ndarray  # (n, 4) the paper entries of the deal
    slots: list  # the action slots of the deal, for the first `n_record` tables
    decisions: int  # decisions the agent took


def paper_reward(entries: np.ndarray) -> np.ndarray:
    """The reward on paper of each seat, (own entry - mean of the other three) / 50.

    A match scores by the paper entries (spec 032): the training reward also holds the
    failed-claim penalty (D210). The arithmetic is the engine's (`encode::rewards`,
    `paper_reward`): 64 bits, rounded once to 32. On the first deal of a table, with no
    radelci, it equals the training reward of engine 0.5.0 and older.
    """
    entries = np.asarray(entries, dtype=np.int64)
    total = entries.sum(axis=-1, keepdims=True)
    own = entries.astype(np.float64)
    return ((own - (total - entries).astype(np.float64) / 3.0) / 50.0).astype(np.float32)


def play_seating(env, agent_seat: int, agent, others, n_record: int = 0, others_skip_agent: bool = False) -> Seating:
    """Play the first deal of every table of a fresh `env`.

    agent(rows, obs) and others(rows, obs) return one legal slot for each of the tables
    `rows`. The agent is asked only where the seat to act is `agent_seat`. A table whose
    first deal has ended goes on with `others` in every seat until all are done; those
    later deals are not counted.

    others_skip_agent: False (random legal play, spec 008): `others` is asked for every
    table at every step and the agent's slot replaces its answer, so its stream of random
    numbers does not depend on the agent. True (a network as the opponent, spec 015):
    `others` is asked only for the tables the agent does not play at this step.
    """
    n = env.n
    all_rows = np.arange(n)
    reward = np.zeros(n, dtype=np.float32)
    entries = np.zeros((n, SEATS), dtype=np.int32)
    slots = [[] for _ in range(n_record)]
    open_tables = np.ones(n, dtype=bool)
    decisions = 0
    while open_tables.any():
        obs = env.observe()
        is_mine = open_tables & (obs["seat"] == agent_seat)
        mine = np.flatnonzero(is_mine)
        if others_skip_agent:
            action = np.zeros(n, dtype=np.int64)
            rest = np.flatnonzero(~is_mine)
            if len(rest):
                action[rest] = others(rest, obs)
        else:
            action = np.asarray(others(all_rows, obs)).astype(np.int64)
        if len(mine):
            action[mine] = agent(mine, obs)
            decisions += len(mine)
        for table in range(n_record):
            if open_tables[table]:
                slots[table].append(int(action[table]))
        done, _, _ = env.step(action)
        ended = done & open_tables
        if ended.any():
            entries[ended] = env.entries[ended]
            reward[ended] = paper_reward(entries[ended])[:, agent_seat]
        open_tables &= ~done
    return Seating(reward, entries, slots, decisions)


def replays_equal(record: str, entries) -> bool:
    """True if the game record replays in the engine to exactly these four entries."""
    try:
        return list(tarok_env.replay_record(record)) == [int(entry) for entry in entries]
    except ValueError:
        return False


def chunk_seeds(deals: int, tables: int, seed: int) -> list:
    """The engine seed of every chunk of tables: `seed`, `seed + 1`, ..."""
    return [seed + chunk for chunk in range((deals + tables - 1) // tables)]


def evaluate(
    make_agent,
    deals: int,
    tables: int,
    seed: int,
    threads: int,
    others=None,
    records: int = 0,
    training_seed=None,
    make_others=None,
    opponent_training_seed=None,
) -> dict:
    """`deals` seeded deals, each in four seatings.

    make_agent(n_tables) gives the agent of one environment. The other three seats are
    played by `others` (one callable for all environments: random legal play) or by
    make_others(n_tables) (an opponent with a state per environment: a network); give
    exactly one of the two. The deals are played in chunks of `tables` tables; chunk c
    uses the engine seed `seed + c`, so deal number d is table d mod `tables` of chunk
    d // `tables`, its first deal. `records`: export that many deals of the first chunk
    (agent in seat 0) as game records and replay them. `training_seed`: the seed of the run
    that made the agent; no chunk may use it, or its deals would be deals the agent trained
    on. `opponent_training_seed`: the same for the run that made the opponent.
    """
    if (others is None) == (make_others is None):
        raise ValueError("give either `others` (random legal play) or `make_others` (an opponent), not both and not neither")
    seeds = chunk_seeds(deals, tables, seed)
    if training_seed is not None and training_seed in seeds:
        raise ValueError(
            f"the evaluation would play a chunk of deals with the engine seed {training_seed}, the seed of the "
            f"training run (its chunks use the seeds {seeds[0]} to {seeds[-1]}): choose a seed outside that range"
        )
    if opponent_training_seed is not None and opponent_training_seed in seeds:
        raise ValueError(
            f"the evaluation would play a chunk of deals with the engine seed {opponent_training_seed}, the seed of the "
            f"opponent's training run (its chunks use the seeds {seeds[0]} to {seeds[-1]}): choose a seed outside that range"
        )
    if records > min(tables, deals):
        raise ValueError(f"at most {min(tables, deals)} records: they come from the first chunk of tables")
    rewards = np.zeros((deals, SEATS), dtype=np.float32)
    exported = []
    decisions = 0
    for chunk, first in enumerate(range(0, deals, tables)):
        n = min(tables, deals - first)
        for seat in range(SEATS):
            env = EngineEnv(n, seeds[chunk], threads)
            n_record = records if (chunk, seat) == (0, 0) else 0
            if make_others is None:
                seating = play_seating(env, seat, make_agent(n), others, n_record)
            else:
                seating = play_seating(env, seat, make_agent(n), make_others(n), n_record, others_skip_agent=True)
            rewards[first : first + n, seat] = seating.reward
            decisions += seating.decisions
            for table in range(n_record):
                # The first deal of a table: run 0, deal 0. Its dealer is the first dealer of the run.
                deal_seed = tarok_env.deal_seed(seeds[chunk], table, 0, 0)
                text = tarok_env.record_json(deal_seed, tarok_env.first_dealer(table, 0), seating.slots[table])
                exported.append({"table": table, "json": text, "entries": seating.entries[table].tolist()})
    values = rewards.mean(axis=1)
    mean, low, high = interval(values)
    return {
        "deals": deals,
        "seatings_per_deal": SEATS,
        "mean": mean,
        "low": low,
        "high": high,
        "beats_random": bool(low > 0),
        "mean_by_seat": rewards.mean(axis=0).tolist(),
        "agent_decisions": decisions,
        "values": values.tolist(),
        "rewards": rewards.tolist(),
        "records": exported,
        "records_exported": len(exported),
        "records_replayed_equal": sum(replays_equal(record["json"], record["entries"]) for record in exported),
    }


# ---- eight seatings (spec 012, stage (b)) -------------------------------------------------

SEATINGS_8 = 8
BOT_KINDS = ("random", "silent-random", "rule-v0")  # tarok_env.Bots, the bots of spec 011


def letters(seating: int) -> list:
    """Who sits where in seating 0 to 7, as the arena of spec 011 has it: seatings 0 to 3 put A
    alone in seat 0 to 3 among three B; seatings 4 to 7 put B alone in seat 0 to 3 among three A."""
    if not 0 <= seating < SEATINGS_8:
        raise ValueError(f"seating {seating}: there are eight, 0 to 7")
    alone, rest = ("A", "B") if seating < 4 else ("B", "A")
    out = [rest] * SEATS
    out[seating % 4] = alone
    return out


class BotPlayer:
    """A bot of spec 011 (`random`, `silent-random`, `rule-v0`), played by `tarok_env.Bots`.

    The random bots of table t and seat s of a chunk with engine seed S draw from the key
    (S, t, s, letter). In a chunk with the arena's seed, table t is the arena's deal t, so the
    draws are the arena's (criteria 3 and 6)."""

    def __init__(self, kind: str):
        if kind not in BOT_KINDS:
            raise ValueError(f"no bot {kind!r}: the bots are {', '.join(BOT_KINDS)}")
        self.kind = kind
        self.name = kind
        self.training_seed = None

    def make(self, env, chunk_seed: int, letter: str):
        bots = tarok_env.Bots(self.kind, env.n, chunk_seed, letter)
        return lambda rows, obs: env.bot_actions(bots, rows)


class NetworkPlayer:
    """A network that samples from its policy. `make_agent` comes from `network_agent`: one
    generator for the whole match, so no environment gets the numbers of another."""

    def __init__(self, make_agent, name: str, training_seed=None):
        self.make_agent = make_agent
        self.name = name
        self.training_seed = training_seed

    def make(self, env, chunk_seed: int, letter: str):
        return self.make_agent(env.n)


def play_letters(env, seat_letters: list, agents: dict):
    """The first deal of every table of a fresh `env`, each seat played by its letter's agent.

    A table whose deal has ended is held until all have ended (spec 009's hold flag), so no
    later deal is played and no agent is asked for it. Returns the paper rewards (n, 4), the
    paper entries (n, 4) and the slots of each table's deal."""
    n = env.n
    rewards = np.zeros((n, SEATS), dtype=np.float32)
    entries = np.zeros((n, SEATS), dtype=np.int32)
    seats_of = {letter: [seat for seat in range(SEATS) if seat_letters[seat] == letter] for letter in ("A", "B")}
    open_tables = np.ones(n, dtype=bool)
    taken, opened = [], []
    while open_tables.any():
        obs = env.observe()
        action = np.zeros(n, dtype=np.int64)
        for letter, seats in seats_of.items():
            rows = np.flatnonzero(open_tables & np.isin(obs["seat"], seats))
            if len(rows):
                action[rows] = agents[letter](rows, obs)
        taken.append(action)
        opened.append(open_tables.copy())
        done, _, _ = env.step(action, hold=~open_tables)
        ended = done & open_tables
        if ended.any():
            entries[ended] = env.entries[ended]
            rewards[ended] = paper_reward(entries[ended])
        open_tables &= ~done
    taken, opened = np.array(taken), np.array(opened)
    slots = [taken[opened[:, table], table].tolist() for table in range(n)]
    return rewards, entries, slots


def _sum(values) -> float:
    """A sum in the order of the values, as Rust's `Iterator::sum` (NumPy sums pairwise)."""
    total = 0.0
    for value in values:
        total += float(value)
    return total


def interval_of(values) -> dict:
    """Mean, 95% interval (1.96 standard errors) and standard deviation (n - 1), as the arena."""
    values = [float(value) for value in values]
    n = len(values)
    mean = _sum(values) / n
    sd = math.sqrt(_sum((value - mean) * (value - mean) for value in values) / (n - 1)) if n > 1 else float("inf")
    error = sd / math.sqrt(n)
    return {"mean": mean, "low": mean - 1.96 * error, "high": mean + 1.96 * error, "sd": sd}


def deals_needed(sd: float, half_width: float) -> float:
    """n = (1.96 sd / half width)^2, rounded up: the deals for that half-width of the interval."""
    return float(math.ceil((1.96 * sd / half_width) ** 2)) if math.isfinite(sd) else math.inf


def match_statistics(a_d, b_d) -> dict:
    """a, b, h = (a - b) / 2 (decides, D158) and s = (a + b) / 2, as the arena of spec 011."""
    a, b = np.asarray(a_d, dtype=np.float64), np.asarray(b_d, dtype=np.float64)
    h = interval_of((a - b) / 2.0)
    if h["low"] > 0:
        words = "A is ahead of B"
    elif h["high"] < 0:
        words = "A is behind B"
    else:
        words = "no difference shown"
    ma, mb = _sum(a) / len(a), _sum(b) / len(b)
    da, db = [x - ma for x in a], [y - mb for y in b]
    denominator = math.sqrt(_sum(x * x for x in da) * _sum(y * y for y in db))
    return {
        "statistics": {"a": interval_of(a), "b": interval_of(b), "h": h, "s": interval_of((a + b) / 2.0)},
        "words": words,
        "correlation": _sum(x * y for x, y in zip(da, db)) / denominator if denominator > 0 else None,
        "t": h["mean"] / (h["sd"] / math.sqrt(len(a))) if 0 < h["sd"] < math.inf else None,
    }


def finite_or_none(value):
    """A copy of nested dicts and lists with every NaN or infinity as None: strict JSON, as the arena's serde writes."""
    if isinstance(value, dict):
        return {key: finite_or_none(item) for key, item in value.items()}
    if isinstance(value, list):
        return [finite_or_none(item) for item in value]
    if isinstance(value, float) and not math.isfinite(value):
        return None
    return value


def behaviour_of(games: list) -> dict:
    """Per letter: the contracts it declared with their share of all games and win rate, its
    announcements and kontras per game; the klop rate. As the arena's summary (criterion 15)."""
    count = sum(len(seatings) for seatings in games)
    flat = [game for seatings in games for game in seatings]
    out = {}
    for letter in ("A", "B"):
        declared = {}
        for game in flat:
            if game["declarer"] is not None and game["letters"][game["declarer"]] == letter:
                entry = declared.setdefault(game["contract"], [0, 0])
                entry[0] += 1
                entry[1] += bool(game["declarer_won"])
        said = lambda key: sum(sum(game[key][s] for s in range(SEATS) if game["letters"][s] == letter) for game in flat) / count  # noqa: E731
        out[letter] = {
            "contracts_as_declarer": {
                name: {"games": games_won[0], "declarer_share": games_won[0] / count, "win_rate": games_won[1] / games_won[0]}
                for name, games_won in declared.items()
            },
            "announcements_per_game": said("announcements"),
            "kontras_per_game": said("kontras"),
        }
    out["klop_rate"] = sum(game["contract"] == "klop" for game in flat) / count
    return out


def match(player_a, player_b, deals: int, tables: int, seed: int, threads: int, records: int = 0) -> dict:
    """`deals` seeded deals, each in the eight seatings of D25 (spec 012, criteria 7 and 8).

    Deal d is table d mod `tables` of chunk d // `tables`, whose engine seed is `seed` + chunk,
    as in `evaluate`. With one chunk and the arena's seed the deals are the arena's. a_d is A's
    mean reward alone (seatings 0 to 3), b_d B's (seatings 4 to 7). The rewards are the engine's
    32-bit ones, widened to 64 bits; the means are taken in 64 bits, as the arena does.
    `records`: that many deals of the first chunk, seating 0, as game records, replayed.
    """
    seeds = chunk_seeds(deals, tables, seed)
    for player, who in ((player_a, "A"), (player_b, "B")):
        if player.training_seed is not None and player.training_seed in seeds:
            raise ValueError(
                f"the evaluation would play a chunk of deals with the engine seed {player.training_seed}, the seed of "
                f"{who}'s training run (its chunks use the seeds {seeds[0]} to {seeds[-1]}): choose a seed outside that range"
            )
    if records > min(tables, deals):
        raise ValueError(f"at most {min(tables, deals)} records: they come from the first chunk of tables")
    games = []
    exported = []
    for chunk, first in enumerate(range(0, deals, tables)):
        n = min(tables, deals - first)
        chunk_games = [[None] * SEATINGS_8 for _ in range(n)]
        for seating in range(SEATINGS_8):
            env = EngineEnv(n, seeds[chunk], threads)
            seat_letters = letters(seating)
            agents = {"A": player_a.make(env, seeds[chunk], "A"), "B": player_b.make(env, seeds[chunk], "B")}
            rewards, entries, slots = play_letters(env, seat_letters, agents)
            for table in range(n):
                deal_seed = tarok_env.deal_seed(seeds[chunk], table, 0, 0)
                dealer = tarok_env.first_dealer(table, 0)
                contract, declarer, won, said, kontras = tarok_env.deal_facts(deal_seed, dealer, slots[table])
                chunk_games[table][seating] = {
                    "letters": seat_letters,
                    "contract": contract,
                    "declarer": None if declarer < 0 else int(declarer),  # None in klop, as the arena
                    "declarer_won": won,
                    "entries": entries[table].tolist(),
                    "rewards": [float(value) for value in rewards[table]],
                    "announcements": list(said),
                    "kontras": list(kontras),
                }
                if chunk == 0 and seating == 0 and table < records:
                    text = tarok_env.record_json(deal_seed, dealer, slots[table])
                    exported.append({"table": table, "json": text, "entries": entries[table].tolist()})
        games.extend(chunk_games)
    a_d = [sum(seatings[k]["rewards"][k] for k in range(4)) / 4.0 for seatings in games]
    b_d = [sum(seatings[k]["rewards"][k - 4] for k in range(4, 8)) / 4.0 for seatings in games]
    result = {"deals": deals, "seatings": SEATINGS_8, "a_name": player_a.name, "b_name": player_b.name}
    result.update(match_statistics(a_d, b_d))
    a, b = result["statistics"]["a"], result["statistics"]["b"]
    # The rule before D158, still reported: each one-against-three interval on its own.
    result["old_rule"] = {
        "a": {**a, "above_zero": bool(a["low"] > 0), "below_zero": bool(a["high"] < 0)},
        "b": {**b, "above_zero": bool(b["low"] > 0), "below_zero": bool(b["high"] < 0)},
    }
    sd = result["statistics"]["h"]["sd"]
    result["deals_needed"] = {"0.05": deals_needed(sd, 0.05), "0.1": deals_needed(sd, 0.1)}
    result["behaviour"] = behaviour_of(games)
    result["a_d"], result["b_d"] = a_d, b_d
    result["records"] = exported
    result["records_exported"] = len(exported)
    result["records_replayed_equal"] = sum(replays_equal(record["json"], record["entries"]) for record in exported)
    result["seatings_played"] = games  # for the tests; not written to the file
    return result


CHECKPOINT_KEYS = ("config", "network", "updates", "model", "encoding_version")


def load_checkpoint(path: Path, who: str, other_engine: bool = False):
    """The data of a checkpoint of a run on the engine, or None with one printed line that says why not.

    A checkpoint made with another version of the engine, or before checkpoints held the
    engine's version, was trained on another game (spec 009, criterion 53). It is refused
    unless `other_engine` is set; then one line of warning is printed and it is taken.
    """
    if not path.is_file():
        print(f"{who} cannot be read: there is no file {path}")
        return None
    try:
        data = torch.load(path, map_location="cpu", weights_only=True)
    except Exception as error:  # whatever the unpickler says: the file is not one of ours
        print(f"{who} cannot be read: {path} is not a checkpoint of tarok_train.train ({type(error).__name__})")
        return None
    if not isinstance(data, dict) or any(key not in data for key in CHECKPOINT_KEYS):
        print(f"{who} cannot be read: {path} is not a checkpoint of tarok_train.train")
        return None
    if data["encoding_version"] not in C.ENCODING_VERSIONS:
        print(f"{who} was made for encoding version {data['encoding_version']}, this code reads {C.ENCODING_VERSIONS}")
        return None
    # A checkpoint from before spec 034 has no key in its config: it reads version 1.
    data["config"]["model"].setdefault("encoding_version", data["encoding_version"])
    if data["config"]["model"]["encoding_version"] != data["encoding_version"]:
        print(
            f"{who} says encoding version {data['encoding_version']}, its config "
            f"{data['config']['model']['encoding_version']}: it cannot be read"
        )
        return None
    kind = data["config"].get("env", {}).get("kind")
    if kind != "engine":
        # The mock environment has the same array sizes and another game: its network would play, and mean nothing.
        print(f"{who} ({path}) comes from a run on the {kind} environment: only checkpoints of runs on the engine are evaluated")
        return None
    if data.get("engine_version") != tarok_env.ENGINE_VERSION:
        made = (
            "no engine version recorded (it was made before checkpoints held one)"
            if data.get("engine_version") is None
            else f"engine version {data['engine_version']}"
        )
        if not other_engine:
            print(
                f"{who} was made with {made}; this code runs engine version {tarok_env.ENGINE_VERSION}. "
                "It was trained on another game. To evaluate it all the same, add --other-engine"
            )
            return None
        print(
            f"warning: {who} was made with {made}; this code runs engine version {tarok_env.ENGINE_VERSION}. "
            "It plays a game it was not trained on."
        )
    else:
        warn_if_other_sources(data, who)
    return data


def load_network(data: dict, device, untrained: bool = False):
    """The actor of a checkpoint on the device, in evaluation mode."""
    cfg = data["config"]
    torch.manual_seed(cfg["run"]["seed"])  # the trainer builds its network first, from this seed
    net = build_network(cfg["model"], data["network"])
    if not untrained:
        net.load_state_dict(data["model"])
    return net.to(device).eval()


def run_name(data: dict) -> str:
    return f"{data['config']['run']['name']}-{data['network']}"


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        description="A checkpoint on seeded deals, against random legal play (spec 008) or another checkpoint (spec 015)."
    )
    parser.add_argument("--checkpoint", required=True, help="a checkpoint of tarok_train.train")
    parser.add_argument("--deals", type=int, required=True, help="number of deals; each is played in four seatings (eight with --seatings 8)")
    parser.add_argument("--seed", type=int, required=True, help="seed of the deals; not the seed of the training run")
    parser.add_argument("--tables", type=int, default=500, help="deals played at the same time (memory of the acting cache)")
    parser.add_argument("--threads", type=int, default=6, help="threads of the engine")
    parser.add_argument("--device", default="auto", help="cuda, cpu or auto")
    parser.add_argument("--records", type=int, default=0, help="export this many deals as game records and replay them")
    parser.add_argument("--untrained", action="store_true", help="the same network before its first update")
    parser.add_argument(
        "--opponent",
        default="random",
        help="who plays the three other seats: random (random legal play, the default), silent-random "
        "(random legal play that says \"done\" at every turn of the round of announcements, spec 018) "
        "or a checkpoint (spec 015)",
    )
    parser.add_argument(
        "--overwrite",
        action="store_true",
        help="replace the result file of an earlier call: for the same pair of checkpoints with --opponent; "
        "against random play when the earlier file or the checkpoint belongs to another engine version (spec 009)",
    )
    parser.add_argument(
        "--other-engine",
        action="store_true",
        help="take a checkpoint made with another version of the engine, or before checkpoints held one (spec 009); a warning is printed",
    )
    parser.add_argument(
        "--seatings",
        type=int,
        choices=(4, 8),
        default=4,
        help="4 (the default): the checkpoint in each seat among three opponents, as before spec 012; "
        "8: the eight seatings of D25 and the half difference h of D158 (spec 012), against random, "
        "silent-random, rule-v0 (the bots of spec 011) or a checkpoint",
    )
    args = parser.parse_args(argv)

    path = Path(args.checkpoint)
    data = load_checkpoint(path, "the checkpoint", args.other_engine)
    if data is None:
        return 2
    cfg = data["config"]
    if args.seatings == 8:
        return main_match(args, path, data)
    if args.opponent == "rule-v0":
        print("the rule bot plays only in the eight seatings: add --seatings 8")
        return 2
    seeds = chunk_seeds(args.deals, args.tables, args.seed)
    if cfg["run"]["seed"] in seeds:
        print(
            f"the evaluation would use the seed of the training run ({cfg['run']['seed']}) for one of its chunks of "
            "deals: choose a seed outside that range, or the deals are training deals"
        )
        return 2
    opponent_path = opponent_data = None
    fixed = args.opponent if args.opponent in FIXED_OPPONENTS else None  # else: the path of a checkpoint
    if fixed is None:
        opponent_path = Path(args.opponent)
        opponent_data = load_checkpoint(opponent_path, "the opponent's checkpoint", args.other_engine)
        if opponent_data is None:
            return 2
        if opponent_data["config"]["run"]["seed"] in seeds:
            print(
                f"the evaluation would use the seed of the opponent's training run ({opponent_data['config']['run']['seed']}) "
                "for one of its chunks of deals: choose a seed outside that range, or the deals are training deals of the opponent"
            )
            return 2
    label = "untrained" if args.untrained else f"{data['updates']:06d}"
    if fixed == "silent-random":
        label = f"{label}-vs-silent-random"  # against random play the name stays the one of before
    if opponent_data is not None:
        # The opponent's run folder, not its run name: the folder carries the date and time of the run,
        # so two runs of one name (one config, several seeds) give two files.
        label = f"{label}-vs-{opponent_path.resolve().parent.name}-{opponent_data['updates']:06d}"
        existing = path.parent / f"evaluation-{label}.json"
        if existing.exists() and not args.overwrite:
            # Seed, deals and tables are not in the name: another call for this pair would replace the file.
            print(f"{existing.name} exists next to the checkpoint: it is replaced only with --overwrite")
            return 2
    else:
        # Against a fixed opponent (random play, silent random play) the file of an earlier call is
        # replaced, as before, with one exception
        # (spec 009): the earlier file, or this checkpoint, belongs to another engine version. Results
        # of two engines must not mix without a word. A file without the key was written on 0.2.0.
        existing = path.parent / f"evaluation-{label}.json"
        if existing.exists() and not args.overwrite:
            earlier = json.loads(existing.read_text(encoding="utf-8")).get("engine_version", "0.2.0")
            if args.other_engine or earlier != tarok_env.ENGINE_VERSION:
                print(
                    f"{existing.name} exists next to the checkpoint, written on engine version {earlier}; this call "
                    f"plays on {tarok_env.ENGINE_VERSION}. It is replaced only with --overwrite"
                )
                return 2
    device = args.device
    if device == "auto":
        device = "cuda" if torch.cuda.is_available() else "cpu"
    net = load_network(data, device, args.untrained)
    make_agent = network_agent(net, cfg["model"], device, args.seed)

    if opponent_data is None:
        opponents, kind = FIXED_OPPONENTS[fixed]
        result = evaluate(
            make_agent,
            args.deals,
            args.tables,
            args.seed,
            args.threads,
            kind(args.seed + 1),
            args.records,
            training_seed=cfg["run"]["seed"],
        )
        if fixed != "random":
            # "Beats random" belongs to the evaluation against random play. Here: where the interval lies.
            del result["beats_random"]
            result["above_zero"] = bool(result["low"] > 0)
            result["below_zero"] = bool(result["high"] < 0)
    else:
        # The opponent samples from its policy, as the agent does, from a generator of its own.
        opponent_net = load_network(opponent_data, device)
        opponents = (
            f"{run_name(opponent_data)}, {opponent_path.name} ({opponent_data['updates']} updates), samples from its policy"
        )
        result = evaluate(
            make_agent,
            args.deals,
            args.tables,
            args.seed,
            args.threads,
            records=args.records,
            training_seed=cfg["run"]["seed"],
            make_others=network_agent(opponent_net, opponent_data["config"]["model"], device, args.seed + 1),
            opponent_training_seed=opponent_data["config"]["run"]["seed"],
        )
        # "Beats random" belongs to the evaluation against random play. Here: where the interval lies.
        del result["beats_random"]
        result["above_zero"] = bool(result["low"] > 0)
        result["below_zero"] = bool(result["high"] < 0)
    records = result.pop("records")
    folder = path.parent / f"records-{label}"
    if opponent_data is not None and folder.is_dir():
        for stale in folder.glob("deal-*.json"):  # of the call that --overwrite replaces
            stale.unlink()
    if records:
        folder.mkdir(parents=True, exist_ok=True)
        for record in records:
            (folder / f"deal-{record['table']:04d}.json").write_text(record["json"], encoding="utf-8")
    result.update(
        {
            "checkpoint": None if args.untrained else path.name,
            "run": run_name(data),
            "updates": 0 if args.untrained else data["updates"],
            "fault": cfg["run"]["fault"],
            "opponents": opponents,
            "opponent_kind": fixed or "checkpoint",  # random, silent-random or checkpoint (spec 018)
            # The opponent's checkpoint; `folder` is its run folder, which tells two runs of one name apart.
            "opponent": None
            if opponent_data is None
            else {
                "checkpoint": opponent_path.name,
                "run": run_name(opponent_data),
                "updates": opponent_data["updates"],
                "folder": opponent_path.resolve().parent.name,
            },
            "agent": "samples from its policy",
            "seed": args.seed,
            "tables": args.tables,
            "threads": args.threads,
            "device": device,
            "engine_sources": tarok_env.SOURCE_HASH,
            # The engine that played these deals, and the one the agent's checkpoint was made with
            # and the opponent's (None: before checkpoints held it, or no opponent). They differ only with --other-engine.
            "engine_version": tarok_env.ENGINE_VERSION,
            "checkpoint_engine_version": data.get("engine_version"),
            "opponent_engine_version": None if opponent_data is None else opponent_data.get("engine_version"),
        }
    )
    (path.parent / f"evaluation-{label}.json").write_text(json.dumps(result, indent=1), encoding="utf-8")

    who = "the untrained network" if args.untrained else f"{path.name} ({result['updates']} updates)"
    if opponent_data is None:
        print(f"{result['run']}, {who}: {args.deals} deals, each in four seatings, against {opponents}")
    else:
        print(f"{result['run']}, {who}, in one seat: {args.deals} deals, each in four seatings, against three seats of {opponents}")
    print(
        f"mean reward per deal {result['mean']:+.4f}; 95% interval {result['low']:+.4f} to {result['high']:+.4f} "
        f"(reward 1 = 50 points of the paper score)"
    )
    print("by seat of the agent: " + ", ".join(f"{value:+.4f}" for value in result["mean_by_seat"]))
    if fixed == "random":
        print("beats random: " + ("yes, the whole interval is above zero" if result["beats_random"] else "no"))
    elif result["above_zero"] or result["below_zero"]:
        print(f"the whole interval is {'above' if result['above_zero'] else 'below'} zero")
    else:
        print("the interval includes zero")
    if records:
        print(
            f"game records: {result['records_exported']} exported, "
            f"{result['records_replayed_equal']} replay to the same entries"
        )
    return 0


def main_match(args, path: Path, data: dict) -> int:
    """`--seatings 8`: the checkpoint (A) against a bot or a checkpoint (B) in the eight seatings (spec 012)."""
    cfg = data["config"]
    device = args.device
    if device == "auto":
        device = "cuda" if torch.cuda.is_available() else "cpu"
    if args.opponent in BOT_KINDS:
        opponent_path = opponent_data = None
        player_b = BotPlayer(args.opponent)
        opponent_label = args.opponent
    else:
        opponent_path = Path(args.opponent)
        opponent_data = load_checkpoint(opponent_path, "the opponent's checkpoint", args.other_engine)
        if opponent_data is None:
            return 2
        net_b = load_network(opponent_data, device)
        # The opponent's run folder, not its run name: two runs of one name give two files.
        opponent_label = f"{opponent_path.resolve().parent.name}-{opponent_data['updates']:06d}"
        player_b = NetworkPlayer(
            network_agent(net_b, opponent_data["config"]["model"], device, args.seed + 1),
            run_name(opponent_data),
            opponent_data["config"]["run"]["seed"],
        )
    label = "untrained" if args.untrained else f"{data['updates']:06d}"
    stem = f"match-{label}-vs-{opponent_label}-s{args.seed}-d{args.deals}"
    out = path.parent / f"{stem}.json"
    if out.exists() and not args.overwrite:
        print(f"{out.name} exists next to the checkpoint: it is replaced only with --overwrite")
        return 2
    net_a = load_network(data, device, args.untrained)
    player_a = NetworkPlayer(network_agent(net_a, cfg["model"], device, args.seed), run_name(data), cfg["run"]["seed"])
    started = time.perf_counter()
    try:
        result = match(player_a, player_b, args.deals, args.tables, args.seed, args.threads, args.records)
    except ValueError as error:
        print(error)
        return 2
    seconds = time.perf_counter() - started
    result.pop("seatings_played")
    records = result.pop("records")
    folder = path.parent / f"{stem}-records"
    if folder.is_dir():
        for stale in folder.glob("deal-*.json"):  # of the call that --overwrite replaces
            stale.unlink()
    if records:
        folder.mkdir(parents=True, exist_ok=True)
        for record in records:
            (folder / f"deal-{record['table']:04d}.json").write_text(record["json"], encoding="utf-8")
    result.update(
        {
            "checkpoint": None if args.untrained else path.name,
            "updates": 0 if args.untrained else data["updates"],
            "opponent_kind": args.opponent if opponent_data is None else "checkpoint",
            "opponent": None
            if opponent_data is None
            else {
                "checkpoint": opponent_path.name,
                "run": run_name(opponent_data),
                "updates": opponent_data["updates"],
                "folder": opponent_path.resolve().parent.name,
            },
            "networks": "sample from their policies; A's generator is seeded with the seed, B's with the seed + 1",
            "unit": "reward on paper: (own entry - mean of the other three) / 50",
            "seed": args.seed,
            "tables": args.tables,
            "threads": args.threads,
            "device": device,
            "engine_sources": tarok_env.SOURCE_HASH,
            "engine_version": tarok_env.ENGINE_VERSION,
            "checkpoint_engine_version": data.get("engine_version"),
            "opponent_engine_version": None if opponent_data is None else opponent_data.get("engine_version"),
            # Criterion 26: the fingerprint each checkpoint was trained on, next to the module's.
            "checkpoint_engine_sources": data.get("engine_sources"),
            "opponent_engine_sources": None if opponent_data is None else opponent_data.get("engine_sources"),
        }
    )
    out.write_text(json.dumps(finite_or_none(result), indent=1, allow_nan=False), encoding="utf-8")
    st = result["statistics"]
    print(f"A {result['a_name']} ({label}) against B {result['b_name']}: {args.deals} deals in eight seatings, seed {args.seed}")
    for name, words in (("h", "half difference, decides (D158)"), ("a", "A alone among three B"), ("b", "B alone among three A"), ("s", "half sum")):
        i = st[name]
        print(f"{name} {i['mean']:+.4f} ({i['low']:+.4f} to {i['high']:+.4f}), sd {i['sd']:.4f}: {words}")
    print(f"{result['words']}; deals for a half-width of 0.05: {result['deals_needed']['0.05']:,.0f}")
    if records:
        print(f"game records: {result['records_exported']} exported, {result['records_replayed_equal']} replay to the same entries")
    print(f"{seconds:.1f} s; written {out.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
