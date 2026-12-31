"""Tests for `belief_g9.py`: goal G9 with a belief network (spec 044, spec 024 criteria 6 and 7).

The rebuilt decisions must be those of the record; `measure` itself compares the even guess and the
number of cards of every one, so a wrong deal, order or mask stops it."""

import json
import os

import numpy as np
import pytest

from tarok_train import belief as B
from tarok_train import belief_g9 as G
from tarok_train import contract as C
from tarok_train import signals as S

FOLDER = B.ROOT / "models" / "tarok-c7"


@pytest.fixture(scope="module", autouse=True)
def module():
    if os.environ.get("TAROK_REQUIRE_ENV") != "1":
        pytest.importorskip("tarok_env", reason="the tarok_env module is not built (maturin develop --release)")


def test_the_measure_on_a_few_deals(tmp_path):
    out = tmp_path / "g9.json"
    assert G.main([str(FOLDER), str(out), "--deals", "40", "--tables", "20", "--threads", "2"]) == 0
    r = json.loads(out.read_text(encoding="utf-8"))
    play, whole = r["card_play"], r["release"]
    assert 0 < play["decisions"] < whole["decisions"] and play["cards"] < whole["cards"]
    # The trained network beats the head on the same cards, already on 40 deals.
    assert play["belief"]["value"] > play["head"]["value"] + 0.03
    assert whole["belief"]["value"] > r["head"]["head"]["value"]


def test_an_even_guess_has_no_skill():
    deal, one = np.repeat(np.arange(10), 3), np.ones(30)
    even = G.skill(deal, one, one, S.Settings(resamples=50))
    assert even == {"value": 0.0, "low": 0.0, "high": 0.0} or abs(even["value"]) < 1e-12
    assert G.skill(deal, 0.9 * one, one, S.Settings(resamples=50))["low"] == pytest.approx(0.1)


def test_the_agent_does_not_ask_in_klop_and_berac():
    assert [C.BIDS[i] for i in G.NEGATIVE] == ["klop", "berac", "odprti berac"]
