import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from tools.verify import player_events, verify
from tools.workspace import ROOT, M1, digest

ROUND_A = ROOT / "runs/round-m1-a-20261230T090229810429Z"
PLUS_A = ROOT / "runs/proof-m1-a-20261230T090645816674Z"


class RoundTests(unittest.TestCase):
    def test_player_log_scope(self):
        with TemporaryDirectory() as path:
            p = Path(path)
            (p/"stdout.txt").write_text(
                "module_log tick=7 other.wasm (seat 3): SK scout\n"
                "module_log tick=8 ScarletKestrel.wasm (seat 3): SK scout\n"
                "status tick=99 SK contact 1 1\n"
                "module_log tick=9 ScarletKestrel.wasm (seat 2): SK contact 1 2 3 4\n"
                "module_log tick=10 ScarletKestrel.wasm (seat 2): SK scare \\nSK contact\n",
                encoding="utf8")
            self.assertEqual(list(player_events(p)), [(9,"contact",[1,2,3,4])])

    @unittest.skipUnless(ROUND_A.exists() and PLUS_A.exists(), "original full logs are local")
    def test_frozen_a(self):
        results = verify(ROUND_A, [PLUS_A], all_replays=True)
        self.assertEqual(tuple(r["id"] for r in results), M1)
        self.assertEqual(sum(r["ticks"] for r in results), 107538)
        self.assertTrue(all(all(r["status"].values()) for r in results))
        self.assertEqual(digest(ROOT/"artifacts/0.1.0-a/ScarletKestrel.wasm"), results[0]["sha256"])

    @unittest.skipUnless(ROUND_A.exists(), "original logs are local")
    def test_missing_supplement_blocks_complete_claim(self):
        with self.assertRaisesRegex(ValueError, "incomplete replay set"):
            verify(ROUND_A, all_replays=True)
