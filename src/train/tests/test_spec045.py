"""Spec 045: the network that ends drawn deals."""

import json
import os
from pathlib import Path

import numpy as np
import pytest
import torch
from tarok_train import open_value as V

GOLDEN = Path(__file__).resolve().parents[2] / "bots" / "tests" / "data" / "open-value"


def tiny():
    torch.manual_seed(45)
    net = V.OpenValue([8, 6])
    with torch.no_grad():
        for p in net.parameters():
            p.normal_(std=0.3)
        net.first.weight[V.EMPTY] = 0
    return net.eval()


def positions(n: int):
    rng = np.random.default_rng(45)
    numbers = np.full((n, V.MOST), V.EMPTY)
    for row in numbers:
        k = rng.integers(40, V.MOST)
        row[:k] = np.sort(rng.choice(V.FEATURES, k, replace=False))
    return torch.from_numpy(numbers), torch.from_numpy(rng.integers(-120, 120, (n, 4)) / V.POINTS).float()


def test_c4_the_golden_answers_are_those_of_pytorch():
    """The same file is read by `src/bots/tests/finisher.rs`."""
    numbers, rule = positions(20)
    with torch.no_grad():
        answer = V.POINTS * tiny()(numbers, rule)
    if os.environ.get("TAROK_WRITE_GOLDEN"):
        GOLDEN.mkdir(parents=True, exist_ok=True)
        V.save(GOLDEN / "net.safetensors", tiny(), {"network": {"hidden": [8, 6]}})
        rows = [
            {"numbers": [int(x) for x in row if x != V.EMPTY], "rule": (V.POINTS * r).tolist(), "answer": a.tolist()}
            for row, r, a in zip(numbers, rule, answer)
        ]
        (GOLDEN / "answers.json").write_text(json.dumps(rows) + "\n", newline="\n")
    rows = json.loads((GOLDEN / "answers.json").read_text())
    with torch.no_grad():
        read = V.POINTS * V.load(GOLDEN / "net.safetensors")(numbers, rule)
    assert np.allclose(np.array([r["answer"] for r in rows]), read.numpy(), atol=1e-3)
    assert np.allclose(answer.numpy(), read.numpy(), atol=1e-3)


def test_swapped_suits_moves_whole_suits_and_the_called_king_with_them():
    numbers, _ = positions(200)
    group = torch.arange(200) // 2
    moved = V.swapped_suits(numbers, group, torch.Generator().manual_seed(1))
    same = numbers.clone()
    same[1::2] = same[::2]
    twins = V.swapped_suits(same, group, torch.Generator().manual_seed(1))
    assert torch.equal(twins[::2], twins[1::2])  # one order for the cards of a decision
    cards = numbers < V.CARD_BLOCKS * 54
    tarok = cards & (numbers % 54 < 22)
    called = (numbers >= V.CALLED) & (numbers < V.CALLED + 4)
    suited = cards & ~tarok
    assert torch.equal(moved[~suited & ~called], numbers[~suited & ~called])
    assert torch.equal(moved[suited] // 54, numbers[suited] // 54)
    assert torch.equal((moved[suited] % 54 - 22) % 8, (numbers[suited] % 54 - 22) % 8)
    for before, after in zip(numbers, moved):
        to = {}
        pairs = [((int(b) % 54 - 22) // 8, (int(a) % 54 - 22) // 8) for b, a in zip(before, after) if b < 540 and b % 54 >= 22]
        pairs += [(int(b) - V.CALLED, int(a) - V.CALLED) for b, a in zip(before, after) if V.CALLED <= b < V.CALLED + 4]
        for b, a in pairs:
            assert to.setdefault(b, a) == a
        assert len(set(to.values())) == len(to)


def test_off_mean_compares_the_cards_of_one_decision_only():
    x = torch.tensor([1.0, 3.0, 10.0, 20.0, 30.0])
    apart, count = V.off_mean(x, torch.tensor([0, 0, 1, 1, 1]), 2)
    assert apart.tolist() == pytest.approx([-1, 1, -10, 0, 10])
    assert count.tolist() == [2, 3]


def test_the_label_files_are_read_card_by_card(tmp_path):
    def card(numbers, results):
        return bytes([len(numbers)]) + np.array(numbers, "<u2").tobytes() + np.array(results, "<f4").tobytes()

    first = (7).to_bytes(4, "little") + bytes([1, 3, 2, 2])
    first += card([5, V.CONTRACT + 5, 600], range(8)) + card([6], range(8, 16))
    second = (9).to_bytes(4, "little") + bytes([2, 11, 1, 1]) + card([1, 2, 3], range(16, 24))
    head = lambda *x, by=0: V.MAGIC[by] + np.array(x, "<u8").tobytes()
    (tmp_path / "part-0000000.bin").write_bytes(head(1, 45, 0, 500) + first + second)
    labels = V.Labels(tmp_path)
    assert (labels.deal.tolist(), labels.seat.tolist(), labels.trick.tolist()) == ([7, 9], [1, 2], [3, 11])
    assert (labels.drawn.tolist(), labels.varied.tolist()) == ([False, True], [True, False])
    assert V.CONTRACTS[labels.contract[0]] == "solo-dve"
    lines, group = labels.cards_of(np.array([1, 0]))
    assert (lines.tolist(), group.tolist()) == ([2, 0, 1], [0, 1, 1])
    assert labels.numbers[1, :2].tolist() == [6, V.EMPTY]
    assert (V.POINTS * labels.net[2]).tolist() == pytest.approx([20, 21, 22, 23])
    second_only = labels.only(np.array([1]))
    assert (second_only.deal.tolist(), second_only.numbers[0, :3].tolist()) == ([9], [1, 2, 3])
    for other in (head(2, 45, 500, 500), head(1, 46, 500, 500), head(1, 45, 100, 500), head(1, 45, 500, 500, by=1), b""):
        (tmp_path / "part-0000500.bin").write_bytes(other)
        with pytest.raises(ValueError, match="not a label file of this set"):
            V.Labels(tmp_path)
