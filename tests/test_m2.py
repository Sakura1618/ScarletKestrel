import unittest
from collections import Counter
from tools import audit, develop, sweep
from tools.workspace import DEV, ROOT, schedule
from tools.verify import read


class DevelopmentTests(unittest.TestCase):
    def test_registry_does_not_unlock_holdout(self):
        previous = audit.PROFILE
        with develop.profiles():
            self.assertEqual(8,len(audit.PROFILE["maps"]))
            self.assertEqual(set(audit.PROFILE["maps"]),{schedule(n)[1]["file"] for n in develop.ALL})
            for bad in (97,145,792,0,100000):
                with self.assertRaises(ValueError):
                    schedule(bad)
        self.assertIs(previous,audit.PROFILE)

    def test_complete_mirrored_schedule(self):
        self.assertEqual(96,len(develop.select("all")))
        for op in ("vera","skylyn"):
            cases=develop.select(op)
            self.assertEqual(len(cases),48)
            rows=[schedule(n)[0] for n in cases]
            self.assertEqual(set(DEV),{r["map_id"] for r in rows})
            self.assertEqual({0:24,1:24},Counter(r["candidate_start"] for r in rows))
            self.assertEqual({1021:16,2467:16,9733:16},Counter(r["seed"] for r in rows))
            for a,b in zip(rows[::2],rows[1::2]):
                self.assertEqual((a["map_id"],a["seed"],a["opponent"],a["candidate_start"]),
                                 (b["map_id"],b["seed"],op,b["opponent_start"]))

    def test_reject_unpaired_and_duplicate(self):
        for cases in ("1", "3,5","1,2,1","145,146","97,98"):
            with self.subTest(cases=cases),self.assertRaises(ValueError):
                develop.select(cases)

    def test_independent_threshold_and_integrity(self):
        def result(v,s):
            counters={"vera":v,"skylyn":s}
            rows=[]
            for n in develop.ALL:
                op=schedule(n)[0]["opponent"]
                counters[op]-=1
                rows.append(dict(id=n,result="win" if counters[op]>=0 else "loss",ticks=123,
                                 bots={"1":dict(aided=False,dropout=False,ops_p99=100,ops_max=200)}))
            return rows
        self.assertFalse(develop.standings(result(33,48))["threshold"])
        self.assertFalse(develop.standings(result(48,33))["threshold"])
        self.assertFalse(develop.standings(result(48,48)[:-1])["threshold"])
        rows=result(34,34)
        self.assertTrue(develop.standings(rows)["threshold"])
        rows[-1]["result"]="timeout"
        self.assertTrue(develop.standings(rows)["threshold"])
        rows[-1]["result"]="opponent_failure"
        self.assertFalse(develop.standings(rows)["threshold"])
        for flag in ("aided","dropout"):
            rows=result(48,48)
            rows[0]["bots"]["1"][flag]=True
            self.assertFalse(develop.standings(rows)["threshold"])

    def test_configuration_does_not_accept_context_keys(self):
        code=(ROOT/"bot/src/seat/tuning.rs").read_text(encoding="utf8")
        for forbidden in ("MAP","SEED","OPPONENT","SPAWN","COUNTRY"):
            with self.assertRaises(KeyError):
                sweep.tune(code,{forbidden:1})
        with self.assertRaises(ValueError):
            sweep.tune(code,{"RESERVE":-1})
        changed=sweep.tune(code,{"FIRST_GROUP":17})
        self.assertIn("FIRST_GROUP: usize = 17;",changed)

    def test_no_scenario_metadata_in_gameplay(self):
        text="\n".join(p.read_text(encoding="utf8").split("#[cfg(test)]")[0]
                       for p in (ROOT/"bot/src").rglob("*.rs"))
        for name in read(ROOT/"evaluation/development.json"):
            self.assertNotIn(name.casefold(),text.casefold())
        for bad in ("SkyLyn","BotSeat","BotDigest","Prop::Name","include_bytes!",
                    "Action::","Prop::Difficulty","budget_left(","Seed","map_id"):
            self.assertNotIn(bad,text)
