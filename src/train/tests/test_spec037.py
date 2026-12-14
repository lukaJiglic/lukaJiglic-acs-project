"""Spec 037 part 1 (odprti berač and barvni valat), the Python side.

Criterion 8, E8: `tools/eval_ladder.py` runs a match with the switch on
through spec 036's `--rules` flag, and its paired table per contract lists
both new contracts. The match needs the arena binary built
(`cargo build --release` in src/bots); without it the test is skipped.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))

import eval_ladder as EL  # noqa: E402


def test_c8_the_switch_has_its_own_rules_tag():
    assert EL.rules_tag("S6=a") == "-rules-S6a"
    assert EL.rules_tag("default") == ""


@pytest.mark.skipif(not EL.ARENA.exists(), reason="the arena binary is not built")
def test_c8_e8_lists_both_contracts_with_the_switch_on(tmp_path):
    out = tmp_path / "match"
    opp = EL.Opponent("random", 37_008)
    args = EL.arena_args(Path("unused"), opp, out, deals=400, rules="S6=a")
    # A is rule-v0 here, not a net: no model needed.
    i = args.index("--a")
    args[i + 1:i + 6] = ["rule-v0"]
    assert "--rules" in args and args[args.index("--rules") + 1] == "S6=a"
    subprocess.run(args, check=True, capture_output=True)
    # The arena writes <out>.json and <out>-deals.json, as eval_ladder reads.
    table = EL.paired_from_file(out.with_name(out.name + "-deals.json"))
    named = {r["contract"] for side in ("as_a", "as_b") for r in table[side]}
    assert {"odprti berac", "barvni valat"} <= named, named
    # The new contracts sit in the engine's order, before valat.
    rows = [r["contract"] for r in table["as_b"]]
    known = [c for c in rows if c in EL.ORDER]
    assert known == sorted(known, key=EL.ORDER.index)
