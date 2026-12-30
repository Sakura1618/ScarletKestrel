"""M2+ scoring boundaries and evidence packaging regression tests."""
from pathlib import Path
import re
import unittest
from tempfile import TemporaryDirectory

from tools import audit, develop, m2plus, m2plus_report, sweep, wasm
from tools.workspace import ROOT, digest, save
from tools.verify import read


class ReinforcementTests(unittest.TestCase):
    def test_only_original_development_schedule(self):
        self.assertEqual(tuple(range(1,97)),develop.select("all"))
        for invalid in ("1,2,97,98","145,146","-1,0","81","79,80,79,80"):
            with self.assertRaises(ValueError):
                develop.select(invalid)

    def test_new_wins_require_wins(self):
        old={1:"loss",2:"timeout",3:"win",4:"win",5:"loss",6:"loss"}
        new={1:"win",2:"win",3:"opponent_failure",4:"timeout",5:"technical_loss",6:"disqualified"}
        self.assertEqual(m2plus.compare(old,new),{"new_wins":[1,2],"wins_lost":[3,4]})
        for other in ({}, {97:"win"}):
            with self.assertRaises(ValueError):
                m2plus.compare(old,other)

    def test_sweep_only_accepts_named_global_integers(self):
        sample="pub const DRILL:i32=180;"
        self.assertIn("=120;",sweep.tune(sample,{"DRILL":120}))
        for value in (False,0,99999,"10",6.5):
            with self.assertRaises(ValueError):
                sweep.tune(sample,{"DRILL":value})
        for name in ("NAME","MAP_ID","SLOT","SEED","HIDDEN","BOT","LOCATION","PLAYER"):
            with self.assertRaises(KeyError):
                sweep.tune(sample,{name:1})
        with self.assertRaises(ValueError):
            sweep.tune(sample+sample,{"DRILL":120})

    def test_opponent_takeover_is_never_restored(self):
        self.assertEqual(audit.adjudicate(True,[False,True],9,40000,{"2":{"dropout":True}}),
                         "opponent_failure")
        self.assertEqual(audit.adjudicate(False,[False,False],40000,40000,{}),"timeout")
        self.assertEqual(audit.adjudicate(True,[False,True],9,40000,{"1":{"aided":True}}),
                         "disqualified")

    def test_report_needs_a_real_pair(self):
        ref=dict(id=1,file="a",map_id=1,seed=1021,start=0,opponent="vera")
        for key,value in dict(id=2,file="b",map_id=2,seed=2467,start=1,opponent="skylyn").items():
            with self.assertRaisesRegex(ValueError,"paired comparison"):
                m2plus_report.annotate(None,dict(ref),{**ref,key:value})

    def test_diagnostics_cannot_mask_an_order_timing_change(self):
        with TemporaryDirectory() as tmp:
            p=Path(tmp)
            runs=[p/"log",p/"clean"]
            for r in runs:
                r.mkdir()
                save(r/"results.json",[dict(id=i,ticks=500,end={},result="win") for i in develop.ALL])
                for i in develop.ALL:
                    folder=r/f"{i:03}"
                    folder.mkdir()
                    line="module_log tick=9 ScarletKestrel.wasm (seat 2): SK "
                    text=line+"assault 5 0 1\n"
                    if r==runs[0]:
                        text+=line+"trace 5 8 36 15 40 19\n"
                    (folder/"stdout.txt").write_text(text,encoding="utf8")
            self.assertEqual(m2plus.compare_clean(*runs)["games"],96)
            (runs[1]/"012/stdout.txt").write_text(
                "module_log tick=21 ScarletKestrel.wasm (seat 2): SK assault 5 0 1\n",encoding="utf8")
            with self.assertRaisesRegex(ValueError,"event mismatch at 12"):
                m2plus.compare_clean(*runs)

    def test_pure_policy_has_no_simulation_imports(self):
        for name in ("assault","regroup","strategy","economy","tuning"):
            code=(ROOT/f"bot/src/{name}.rs").read_text("utf8").split("#[cfg(test)]")[0]
            for forbidden in ("vera20k_sdk", "Techno(", "Prop::", "include_str!", "Waypoint::",
                              "std::env", "include_bytes!", "SystemTime"):
                self.assertNotIn(forbidden,code)
            self.assertFalse(re.search(r"\b(1021|2467|9733)\b",code))
        live=(ROOT/"bot/src/seat/view.rs").read_text("utf8")
        for required in ["Prop::Visible", "Relation::Enemy", "Prop::Revealed", "Prop::WeaponReady"]:
            self.assertIn(required,live)
        for forbidden in ("Prop::MapId","Prop::IsSpectator","Prop::BotDigest","Prop::Target,",
                          "Prop::NearbyEnemyCount","Prop::DisguiseType","Prop::ControlGroup"):
            self.assertNotIn(forbidden,live)

    def test_legacy_artifact_is_preserved(self):
        module=ROOT/"artifacts/0.2.0/ScarletKestrel.wasm"
        self.assertEqual(digest(module),read(module.parent/"receipt.json")["module"]["sha256"])
        self.assertEqual(sorted(wasm.inspect(module)["imports"]),["find","frame","get","log","lookup","order"])
