"""Exercise M3 boundary independently from match output counters."""
from collections import Counter
from copy import deepcopy
import unittest
from tools import m3, develop, audit, m3_verify
from tools.workspace import ROOT, digest, schedule, DEV, CANDIDATE, SKY, INPUT
from tools.verify import read


class CrossCountry(unittest.TestCase):
    def test_design_balance(self):
        self.assertEqual(m3.FULL, m3.select("all","all"))
        self.assertEqual(len(m3.FULL),864)
        self.assertEqual(len(m3.select("cross","all")),768)
        for pair in m3.PAIRS:
            for op in ["vera","skylyn"]:
                keys = m3.select(pair,op)
                cases = [schedule(m3.decode(k)[1])[0] for k in keys]
                self.assertEqual(len(cases),48)
                self.assertEqual({op},{s["opponent"] for s in cases})
                self.assertEqual(set(DEV),{s["map_id"] for s in cases})
                self.assertEqual({1021:16,2467:16,9733:16},Counter(s["seed"] for s in cases))
                self.assertEqual({0:24,1:24},Counter(s["candidate_start"] for s in cases))
                counts = Counter((s["map_id"],s["seed"],s["candidate_start"]) for s in cases)
                self.assertEqual(set(counts.values()),{1})

    def test_counterfeit_pairs_and_reserved_identities_refused(self):
        for group,cases in [("AS","97,98"), ("YA","145,146"), ("SA,SA","v16"),
                            ("cases","AA004,AS003"), ("cases","SA097,SA098"), ("cases","AA01,AA02"),
                            ("AZ","all"), ("AY","1"), ("cases","SS001,SS002,SS002")]:
            with self.subTest(group=group,cases=cases), self.assertRaises(ValueError):
                m3.select(group,cases)

    def test_command_independent_check(self):
        with develop.profiles():
            for k in m3.FULL:
                pair,n = m3.decode(k)
                cmd = m3.command(pair,n,develop.pinned_path(m3.P56),40000)
                self.assertEqual(cmd+["--frame-hashes","frames.txt"],m3_verify.canonical(k,m3.P56))
                self.assertEqual(cmd[cmd.index("--standard-bot")+1],"1")
                self.assertNotIn("--income-cut",cmd)
                if pair=="AA":
                    self.assertEqual(cmd[cmd.index("--country")+1],"America")
                else:
                    self.assertIn("--countries",cmd)
        self.assertEqual(m3.countries("AA"),audit.US_MIRROR)
        self.assertEqual(m3.countries("SY"),((8,"Russians","SMCV"),(9,"YuriCountry","PCV")))

    def test_old_champion_unchanged(self):
        path=ROOT/"artifacts/0.2.1"/CANDIDATE.name
        self.assertEqual(digest(path),m3.P56)
        self.assertEqual(read(path.parent/"receipt.json")["module"]["sha256"],m3.P56)

    def test_mixed_candidates_and_opponent_failure(self):
        def item(k):
            return dict(key=k,id=int(k[2:]),candidate=m3.P56,result="win",ticks=1,
                        bots={"1":dict(aided=False,dropout=False,ops_p99=100,ops_max=100)})
        rows=[item(k) for k in m3.FULL]
        data=m3.standings(rows)
        self.assertTrue(data["full"] and data["healthy"])
        self.assertEqual(data["mirror_wins"],96)
        rows[6]["result"]="opponent_failure"
        data=m3.standings(rows)
        self.assertFalse(data["healthy"])
        self.assertEqual(data["wins"],863)
        self.assertEqual(data["mirror_wins"],95)
        rows[6]["candidate"]="wrong"
        with self.assertRaises(ValueError):
            m3.standings(rows)

    def test_seat_rejects_wrong_country_or_mcv(self):
        import json
        source=m3.P56_RUN/"013"
        if not source.is_dir():
            self.skipTest("requires local scored evidence")
        lines=(source/"stdout.txt").read_text("utf8").splitlines()
        cfg=read(source/"config.json")
        with develop.profiles():
            audit.admission(lines,cfg)
            with self.assertRaises(ValueError):
                audit.admission(lines,cfg,countries=m3.countries("AY"))
            for prefix,key in [("sk_launch ","country"),("sk_open ","objects"),("sk_open ","country")]:
                data=json.loads(audit.one(lines,prefix))
                if prefix=="sk_launch ":
                    data["opponents"][0][key]=8
                else:
                    row=audit.roster(data["houses"])["Computer1"]
                    if key=="country":
                        row[key]="Russians"
                    else:
                        row[key][0][0]="SMCV"
                mutated=[prefix+json.dumps(data) if s.startswith(prefix) else s for s in lines]
                with self.assertRaises(ValueError):
                    audit.admission(mutated,cfg)

