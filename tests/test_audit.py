import json
from pathlib import Path
import tempfile
import shutil
import unittest

from tools import audit
from tools.workspace import ROOT, MANIFEST, M1, DEV, schedule
from tools.wasm import inspect

EVIDENCE = ROOT / "experiments/m0"


class AdmissionTests(unittest.TestCase):
    def test_full_manifest_partition(self):
        self.assertEqual(792, len(MANIFEST["matches"]))
        self.assertEqual(set(MANIFEST["groups"]["development"]), DEV)
        self.assertEqual(tuple(x["id"] for x in MANIFEST["matches"] if x["group"] == "development"
                               and x["map_id"] in (1, 2) and x["seed"] == 1021), M1)
        for row in MANIFEST["matches"]:
            if row["group"] != "development":
                with self.assertRaises(ValueError):
                    schedule(row["id"])
            else:
                self.assertEqual((row, row["map_id"]), (schedule(row["id"])[0], schedule(row["id"])[1]["id"]))
        for bad in (0, 793, -1):
            with self.assertRaises(ValueError):
                schedule(bad)

    def fixture(self, case, old="", new=""):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)/case
            shutil.copytree(EVIDENCE / case, directory)
            config = json.loads((directory/"config.json").read_bytes())
            if old:
                path = directory/"stdout.txt"
                raw = path.read_text(encoding="utf8")
                self.assertIn(old,raw)
                path.write_text(raw.replace(old,new), encoding="utf8", newline="\n")
            return audit.review(directory, config)

    def test_measured_timeout_and_real_trap(self):
        self.assertEqual("timeout", self.fixture("access")["result"])
        trap = self.fixture("trap")
        self.assertEqual("technical_loss", trap["result"])
        self.assertEqual(7, trap["bots"]["1"]["guard"]["first_missing"])

    def test_missing_invalid_and_forged(self):
        for before, after in [('sk_guard ', 'missing '), ('bot_audit seat=', 'missing seat='),
                              ('"StandardPlayer"', '"Compatibility"'), ('"mask":15', '"mask":14'),
                              ('"kind":"mix"', '"kind":"loose"'), ('"credits":10000', '"credits":13000'),
                              ('"role":"Observer"', '"role":"Player"'), ('"crates":false','"crates":true'),
                              ('"samples":61', '"samples":60'), ('"start_slot":1', '"start_slot":0'),
                              ('"AMCV",77,36', '"AMCV",36,77'), ('"income_cut":0','"income_cut":5'),
                              ('final_hash=', 'final_hash=00'), ('"profile":"Adaptive"', '"profile":"Vera"')]:
            with self.subTest(before=before):
                with self.assertRaises(ValueError):
                    self.fixture("access", before, after)

    def test_assistance_disqualifies(self):
        for field in audit.ZERO:
            v = "0x0" if field.endswith("production_end") else "0"
            with self.subTest(field=field):
                self.assertEqual("disqualified", self.fixture("access", f" {field}={v}", f" {field}=1")["result"])
        self.assertEqual("disqualified", self.fixture("access", '"first_assistance":null',
                                                      '"first_assistance":4')["result"])

    def test_transient_fallback(self):
        self.assertEqual("technical_loss", self.fixture("access", '"first_loss":null', '"first_loss":8')["result"])

    def test_outcomes(self):
        for defeated, expected in [([True, True],"draw"),([True,False],"loss"),([False,True],"win")]:
            self.assertEqual(expected, audit.adjudicate(True, defeated, 90, 90, {}))
        self.assertEqual("opponent_failure", audit.adjudicate(True, [False,True], 90, 90, {"2":{"dropout":True}}))
        self.assertEqual("technical_loss", audit.adjudicate(True, [False,True], 90, 90, {"1":{"dropout":True}}))
        with self.assertRaises(ValueError):
            audit.adjudicate(False, [False,False], 89, 90, {})

    def test_probe_cannot_be_scored(self):
        path = ROOT / "lab/Bots/Probe.wasm"
        if path.exists():
            with self.assertRaisesRegex(ValueError, "unapproved import"):
                inspect(path)
