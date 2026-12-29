"""Tests for tools/change_agent.py: the app's agent becomes another release.

Run from the repository root:  python -m unittest discover -s tools/tests -v
Standard library only.
"""
from __future__ import annotations

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import change_agent as ca  # noqa: E402

OLD, NEW = "tarok-x1", "tarok-x2"
OLD_BYTES, NEW_BYTES = b"old weights", b"new weights"
SHA = {OLD: hashlib.sha256(OLD_BYTES).hexdigest(), NEW: hashlib.sha256(NEW_BYTES).hexdigest()}


def release(root: Path, name: str, weights: bytes) -> Path:
    folder = root / "models" / name
    folder.mkdir(parents=True)
    sha = hashlib.sha256(weights).hexdigest()
    (folder / "model.safetensors").write_bytes(weights)
    (folder / "MODEL.md").write_text(f"SHA-256 `{sha}`\n", encoding="utf-8")
    (folder / "signals.json").write_text(json.dumps({"weights": {"sha256": sha}}), encoding="utf-8")
    (folder / "coach.json").write_text("{}", encoding="utf-8")
    steps = [{"temperature_hundredths": t, "deals": 10000,
              "points_per_deal": {"mean": 8.75 - t / 100, "low": 8.44 - t / 100, "high": 8.96 - t / 100}}
             for t in (0, 150)]
    (folder / "strength.json").write_text(json.dumps({"model": name, "date": "2027-01-05", "steps": steps}),
                                          encoding="utf-8")
    return folder


class ChangeAgent(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        release(self.root, OLD, OLD_BYTES)
        release(self.root, NEW, NEW_BYTES)
        self.write("src/app/src/model/shipped.ts", f"'../models/{OLD}/signals.json' '../models/{OLD}/strength.json'\n")
        self.write("src/app/engine-wasm/tests/net_level.rs", f'const SHA: &str = "{SHA[OLD]}";\nname: "{OLD}-copy"\n')
        self.write("src/app/engine-wasm/tests/golden/net-parity.json", f'{{"model_sha256":"{SHA[OLD]}"}}')
        self.write(ca.LEVEL_LINES, f"const f = '{OLD}'\n    expect(x).toEqual([\n"
                   f"      '+1,0 točke na igro proti Pravilom (0,9 do 1,1), 9 iger · {OLD}, 1. 12. 2026',\n"
                   f"      '+0,5 točke na igro proti Pravilom (0,4 do 0,6), 9 iger · {OLD}, 1. 12. 2026',\n    ])\n")
        self.write("docs/demo.md", f"The seeds fit `{OLD}`.\nAn older one: `{OLD}0`.\n")
        self.write("docs/progress.md", f"{OLD} was released.\n")

    def write(self, name: str, text: str) -> None:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.encode("utf-8"))

    def read(self, name: str) -> str:
        return (self.root / name).read_bytes().decode("utf-8")

    def test_the_code_names_the_new_agent_and_its_weights(self):
        changed = ca.change(self.root, NEW)
        self.assertEqual(self.read("src/app/src/model/shipped.ts"),
                         f"'../models/{NEW}/signals.json' '../models/{NEW}/strength.json'\n")
        self.assertEqual(self.read("src/app/engine-wasm/tests/net_level.rs"),
                         f'const SHA: &str = "{SHA[NEW]}";\nname: "{NEW}-copy"\n')
        self.assertIn("src/app/src/model/shipped.ts", changed)

    def test_a_belief_network_of_the_release_is_named_and_taken_away_again(self):
        # Spec 054, criterion 7.
        shipped = "src/app/src/model/shipped.ts"
        self.write(shipped, self.read(shipped) + "export const SHIPPED_BELIEF: URL | null = null\n")
        folder = self.root / "models" / NEW
        (folder / "belief.safetensors").write_bytes(b"guess")
        with self.assertRaisesRegex(SystemExit, "MODEL.md does not name"):
            ca.change(self.root, NEW)
        with (folder / "MODEL.md").open("a", encoding="utf-8") as f:
            f.write(hashlib.sha256(b"guess").hexdigest())
        ca.change(self.root, NEW)
        self.assertIn("export const SHIPPED_BELIEF: URL | null = "
                      f"new URL('../../../../models/{NEW}/belief.safetensors', import.meta.url)\n", self.read(shipped))
        ca.change(self.root, OLD)
        self.assertIn("export const SHIPPED_BELIEF: URL | null = null\n", self.read(shipped))
        self.assertNotIn(NEW, self.read(shipped))

    def test_a_shipped_file_without_the_line_is_refused(self):
        path = self.root / "models" / NEW / "belief.safetensors"
        path.write_bytes(b"guess")
        with (path.parent / "MODEL.md").open("a", encoding="utf-8") as f:
            f.write(hashlib.sha256(b"guess").hexdigest())
        before = self.read("src/app/src/model/shipped.ts")
        with self.assertRaisesRegex(SystemExit, "SHIPPED_BELIEF"):
            ca.change(self.root, NEW)
        self.assertEqual(self.read("src/app/src/model/shipped.ts"), before)

    def test_the_level_lines_are_written_from_strength_json(self):
        ca.change(self.root, NEW)
        text = self.read(ca.LEVEL_LINES)
        self.assertIn(f"      '+8,8 točke na igro proti Pravilom (8,4 do 9,0), 10.000 iger · {NEW}, 5. 1. 2027',\n", text)
        self.assertIn(f"      '+7,3 točke na igro proti Pravilom (6,9 do 7,5), 10.000 iger · {NEW}, 5. 1. 2027',\n", text)
        self.assertNotIn(OLD, text)

    def test_what_a_program_or_a_person_writes_is_left_and_listed(self):
        before = self.read("src/app/engine-wasm/tests/golden/net-parity.json")
        ca.change(self.root, NEW)
        self.assertEqual(self.read("src/app/engine-wasm/tests/golden/net-parity.json"), before)
        files = ["docs/demo.md", "docs/progress.md", "src/app/src/model/shipped.ts", f"models/{OLD}/MODEL.md"]
        self.write("models/README.md", f"The app precaches `{OLD}`.\n")
        self.assertEqual(ca.left(self.root, OLD, [*files, "models/README.md"]),
                         [("docs/demo.md", 1, f"The seeds fit `{OLD}`."),
                          ("models/README.md", 1, f"The app precaches `{OLD}`.")])

    def test_a_folder_that_does_not_fit_together_is_refused_and_nothing_changes(self):
        shipped = self.read("src/app/src/model/shipped.ts")
        cases = {
            "coach.json": lambda f: f.unlink(),
            "signals.json": lambda f: f.write_text(json.dumps({"weights": {"sha256": SHA[OLD]}}), encoding="utf-8"),
            "strength.json": lambda f: f.write_text(json.dumps({"model": OLD, "steps": []}), encoding="utf-8"),
            "MODEL.md": lambda f: f.write_text("no hash", encoding="utf-8"),
        }
        for name, spoil in cases.items():
            with self.subTest(name):
                path = self.root / "models" / NEW / name
                good = path.read_bytes()
                spoil(path)
                with self.assertRaisesRegex(SystemExit, name.replace(".", r"\.")):
                    ca.change(self.root, NEW)
                self.assertEqual(self.read("src/app/src/model/shipped.ts"), shipped)
                path.write_bytes(good)

    def test_the_same_agent_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "already"):
            ca.change(self.root, OLD)

    def test_a_dry_run_writes_nothing(self):
        shipped = self.read("src/app/src/model/shipped.ts")
        self.assertIn("src/app/src/model/shipped.ts", ca.change(self.root, NEW, dry=True))
        self.assertEqual(self.read("src/app/src/model/shipped.ts"), shipped)


if __name__ == "__main__":
    unittest.main()
