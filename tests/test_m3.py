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


class PromotionTests(unittest.TestCase):
    def test_only_complete_and_healthy_trials_can_lead(self):
        from tools.m3_race import rank
        def result(outcomes):
            return rank([dict(key=f"SS{i:03}",result=outcome,ticks=1000)
                         for i,outcome in enumerate(outcomes,1)])
        self.assertLess(result(["win","win"]),result(["win","loss"]))
        self.assertLess(result(["loss","loss"]),result(["win","opponent_failure"]))
        self.assertLess(result(["win","win","loss","loss"]),result(["win","loss","win","loss"]))
        with self.assertRaises(ValueError):
            result(["win"])

    def test_tunables_refuse_context_and_duplicate_trials(self):
        from tools import m3_race,m3_sweep
        text=(ROOT/"bot/src/tuning.rs").read_text("utf8")
        for name in ("SEED","HOUSE","START","ID","MATCH","FOG","OPPONENT","MAP_NAME","MAP_ID","COUNTRY"):
            with self.assertRaises(KeyError):
                m3_sweep.tune(text,{name:1})
        with self.assertRaises(ValueError):
            m3_sweep.tune(text,{"FIRST_SQUAD":True})
        with self.assertRaises(ValueError):
            m3_race.prepare(dict(label="c99-check",base={"FIRST_SQUAD":17},groups="SS",variants=[{},{}],
                                 stages=[dict(selection="1,2",advance=1)]),text)

    def test_relocate_rewrites_only_one_known_sdk_dependency(self):
        import tempfile
        from pathlib import Path
        from tools.m3_rebuild import relocate
        from tools.workspace import LAB, SDK
        source=(ROOT/"bot/Cargo.toml").read_text("utf8")
        with tempfile.TemporaryDirectory(dir=LAB) as tmp:
            dest=Path(tmp)/"candidate"
            dest.mkdir()
            file=dest/"Cargo.toml"
            for prefix in ["../", "../../../", "../../../../"]:
                file.write_text(source.replace("../external/",prefix+"external/"),encoding="utf8")
                relocate(dest)
                text=file.read_text("utf8")
                dep=text.split('path = "')[1].split('"')[0]
                self.assertEqual((dest/dep).resolve(),SDK/"rust/vera20k-sdk")
                relocate(dest)
                self.assertEqual(text,file.read_text("utf8"))
            for invalid in [source.replace("external/","remote/"),source+source]:
                file.write_text(invalid,encoding="utf8")
                with self.assertRaises(ValueError):
                    relocate(dest)
                self.assertEqual(file.read_text("utf8"),invalid)

    def test_reports_require_both_real_starts(self):
        from tools import m3_report
        vals=[dict(start=i,opponent="vera",pair="SS",map_id=2,seed=1021,result="win",
                   p99=500,peak=600,key=f"SS{13+i:03}",ticks=1000,guard=1001,refused=0) for i in range(2)]
        self.assertEqual(m3_report.aggregate(vals)["doubles"],1)
        vals[1]["result"]="opponent_failure"
        self.assertEqual(m3_report.aggregate(vals)["doubles"],0)
        with self.assertRaises(ValueError):
            m3_report.aggregate(vals[:1])
        with self.assertRaises(ValueError):
            m3_report.aggregate(vals+vals)
        with self.assertRaises(ValueError):
            m3_report.standings(vals)

    def test_observation_boundary(self):
        import re
        root=ROOT/"bot/src"
        for p in root.rglob("*.rs"):
            code=p.read_text("utf8").split("#[cfg(test)]")[0]
            self.assertIsNone(re.search(r"\b(1021|2467|9733)\b",code),str(p))
            for field in ("Prop::Country","Prop::Side","Prop::IsSpectator","Prop::DisguiseType",
                          "Prop::BotDigest","Prop::MapId","Prop::Difficulty","Prop::NearbyEnemyCount",
                          "Prop::Target,","get(Rules","lookup(NameKind::House","Action::"):
                self.assertNotIn(field,code)
            if p.parent==root:
                self.assertNotIn("vera20k_sdk",code)
            if p.name!="view.rs":
                self.assertNotIn("Find::",code)
                self.assertNotIn("vera20k_sdk::get",code)

    def test_racing_tiebreak_is_explicit_and_uses_current_wins_first(self):
        from tools.m3_race import selection_key
        quick=dict(index=0,score=(0,-12,-6,60000),prior_perfect=False)
        clean=dict(index=1,score=(0,-12,-6,62000),prior_perfect=True)
        self.assertLess(selection_key(quick),selection_key(clean))
        self.assertLess(selection_key(clean,True),selection_key(quick,True))
        fewer=dict(clean,score=(0,-11,-5,45000))
        self.assertLess(selection_key(quick,True),selection_key(fewer,True))

class FrontStudyTests(unittest.TestCase):
    def test_sample_windows_and_absent_data(self):
        from tools.m3_front import analyze
        log={"assault":[(3100,[18,1,1])],
             "ranks":[(3005,[20,0,0,2,0,0]),(3305,[23,0,0,0,1,0]),
                      (3605,[26,0,0,8,3,0]),(4805,[18,0,0,0,9,0])],
             "spotted":[(3605,[8,0,0,1,0,0]),(4805,[0,0,0,0,0,0]),
                        (5105,[2,0,0,2,0,0])],"base":[(4201,[0,120,1,1,0,0])]}
        data=analyze(log)
        self.assertEqual(data["first_fire_sample"],3605)
        self.assertEqual(data["rifles_on_contact"],26)
        self.assertEqual(data["rifles_after_1200"],18)
        self.assertEqual(data["visible_miners"],1)
        self.assertEqual(data["low_funds"],4201)
        self.assertIsNone(data["rifles_4500"])
        self.assertIsNone(analyze({})["visible_miners"])

    def test_deltas_never_combine_different_games(self):
        from tools.m3_front import paired
        a=dict(key="YS001",verdict="loss")
        b=dict(key="YS001",verdict="win")
        c=dict(key="YS002",verdict="win")
        self.assertEqual(paired([a],[b]),{"gain":["YS001"]})
        self.assertEqual(paired([b],[a]),{"regression":["YS001"]})
        with self.assertRaises(ValueError):
            paired([a],[c])

class CrossHostTests(unittest.TestCase):
    def test_host_receipt_needs_each_family_pair_and_perturbation(self):
        from tools import m3_cross
        labels=[f"M3 contact {a}/{b} variant {case}: 15 samples" for a in range(3)
                for b in range(3) for case in range(8)]
        header=f"test {m3_cross.TEST} ok\n1 passed; 0 failed\n"
        complete=header+"\n".join(labels)
        m3_cross.check_log(complete)
        for invalid in [complete.replace(labels[-1],""),complete+labels[0],
                        complete.replace("1 passed; 0 failed","0 passed; 1 failed")]:
            with self.assertRaises(ValueError):
                m3_cross.check_log(invalid)

class MetadataTests(unittest.TestCase):
    def test_release_rejects_opponent_failure_and_assistance_even_if_verdict_is_win(self):
        from tools.m3_provenance import ensure_control
        source=m3.P56_RUN/"007/result.json"
        if not source.exists():
            self.skipTest("requires local P56 files")
        row=read(source)
        ensure_control(row)
        for seat in ("1","2"):
            for k,bad in (("frames",0),("domains",3),("stopped",True),("aided",True),("audit",{}),("dropout",True)):
                fake=deepcopy(row)
                fake["bots"][seat][k]=bad
                with self.assertRaises(ValueError):
                    ensure_control(fake)
            for k in ("first_loss","first_policy_change","first_missing","first_assistance","mask_intersection","samples"):
                fake=deepcopy(row)
                fake["bots"][seat]["guard"][k]=0
                with self.assertRaises(ValueError):
                    ensure_control(fake)
        row["bots"].pop("2")
        with self.assertRaises(ValueError):
            ensure_control(row)

    def test_git_inputs_are_verified_as_exact_trees(self):
        from tools.m3_provenance import tree
        for invalid in ["--all","bad revision","@{0}",""]:
            with self.assertRaises(ValueError):
                tree(invalid,["bot"])

class EvidenceCoverageTests(unittest.TestCase):
    def test_report_check_requires_every_link_and_size(self):
        from tools.m3_checks import interface
        rows=[dict(width=w,cases=864,links=6916,errors=[]) for w in (1400,1024,740,390,320)]
        self.assertEqual(interface(rows,True,True),6916)
        for bad in [rows[1:],rows[:-1]+[rows[0]],[dict(r,links=4324) for r in rows],
                    [dict(r,errors=["overflow"]) for r in rows]]:
            with self.assertRaises(ValueError):
                interface(bad,True,True)

class FrozenDeliveryTests(unittest.TestCase):
    def test_only_named_matrix_and_dedicated_local_inputs(self):
        from tools.verify_m3 import resolve
        config=dict(score="m3-c211-matrix-20261230T200459627699Z",
                    proof="m3-proof-20261230T211808395569Z",tag="m3-c211",
                    hidden="m3-hidden-20261230T195753790228Z",
                    cross="m3-cross-20261230T211808395569Z",
                    admission="m3-admission-20261230T162600674182Z",
                    report="report",ui="checks-c211.json")
        self.assertEqual(resolve(config)["score"].parent,ROOT/"runs")
        for name,val in [("ui","../ui.json"),("report","../report"),("proof",config["score"]),
                         ("score",config["score"].replace("matrix","partial")),
                         ("tag","main"),("extra","field")]:
            with self.assertRaises(ValueError):
                resolve(dict(config,**{name:val}))

    def test_existing_harness_detects_tampering_without_starting_an_engine(self):
        from tools import m3_checks
        source=ROOT/"runs/m3-cross-20261230T233249402284Z"
        if not source.is_dir():
            self.skipTest("requires local host fixture")
        data=read(source/"verified.json")
        if data["driver"]!=digest(m3_checks.m3_cross.__file__) or data["test"]!=digest(m3_checks.m3_cross.CASE):
            self.skipTest("historical fixture has a different harness")
        self.assertEqual(m3_checks.cross_result(source,source/CANDIDATE.name)["samples"],1080)
        with self.assertRaises(ValueError):
            m3_checks.cross_result(source,ROOT/"artifacts/0.2.1"/CANDIDATE.name)

class FleetIsolationTests(unittest.TestCase):
    def test_self_play_reuses_pairs_only_once(self):
        from tools import m3_fleet
        self.assertEqual(m3_fleet.keys("AS","73,74"),("AS073","AS074"))
        for selection in ("73","79,80","73,74,79,80","97,98"):
            with self.assertRaises(ValueError):
                m3_fleet.keys("YY",selection)

    def test_no_diagnostic_can_be_reclassified_as_a_scored_fixture(self):
        from tools import m3_fleet
        import json
        folder=ROOT/"runs/m3-fleet-20261230T213940689692Z/SY073"
        if not folder.exists():
            self.skipTest("requires local self-play control")
        cfg=read(folder/"config.json")
        lines=(folder/"stdout.txt").read_text("utf8").splitlines()
        countries=m3.countries("SY")
        with develop.profiles():
            _,actors=audit.admission(lines,cfg,countries=countries)
            self.assertEqual(actors[1],actors[2])
            for key,value in [("scored",True),("kind","m3"),("selfplay",False)]:
                with self.assertRaises(ValueError):
                    audit.admission(lines,dict(cfg,**{key:value}),countries=countries)
            entry=json.loads(audit.one(lines,"sk_launch "))
            entry["bot_seats"][1]["policy"]="Compatibility"
            changed=["sk_launch "+json.dumps(entry) if s.startswith("sk_launch ") else s for s in lines]
            with self.assertRaises(ValueError):
                audit.admission(changed,cfg,countries=countries)
            trial=read(folder.parent/"m3.json")
            with self.assertRaises(ValueError):
                m3_verify.verify_one(folder,"SY073",trial)
        self.assertEqual(m3_fleet.signals(folder,1)["events"]["keel"],0)

class LossReportTests(unittest.TestCase):
    def test_no_unobserved_breach_or_unsampled_zero(self):
        from tools.m3_losses import diagnostic, group
        blank=diagnostic({})
        self.assertEqual(blank["stage"],"no_push")
        self.assertIsNone(blank["last_cash"])
        self.assertIsNone(blank["rifles_1200_later"])
        self.assertIsNone(group([])["attacks"]["median"])
        events={"assault":[(2000,[18,4,1])],"ranks":[(1805,[5,0,0,0,0,5]),
               (3005,[6,1,0,4,0,1])],"base":[(3001,[0,130,1,1,0,0])],
               "spotted":[(1805,[2,0,0,1,0,0]),(3005,[1,0,2,0,3,0])]}
        seen=diagnostic(events)
        self.assertEqual(seen["stage"],"no_breach")
        self.assertEqual(seen["first_low_ranks"],3005)
        self.assertEqual(seen["first_armor_or_miner_sample"],3005)
        self.assertEqual(seen["last_cash"],0)
        self.assertEqual(diagnostic(dict(events,breach=[(2800,[])]))["stage"],"post_breach")

class CapacityTests(unittest.TestCase):
    def test_comparison_requires_complete_and_identical_workloads(self):
        from tools.m3_capacity import compare,measures
        lines=[f"M3 load {a}/{b} town {n}: 12 samples peak 500000 orders 2"
               for a in range(3) for b in range(3) for n in range(2)]
        text="\n".join(lines)
        result=measures(text)
        self.assertEqual(result["samples"],216)
        for broken in ("\n".join(lines[1:]),text+"\n"+lines[1],
                       text.replace("500000","500001",1),text.replace("orders 2","orders 0",1)):
            with self.assertRaises(ValueError):
                measures(broken)
        a=dict(result,fixture="a",host="same")
        with self.assertRaises(ValueError):
            compare(a,dict(a,fixture="b"))
        with self.assertRaises(ValueError):
            compare(a,dict(measures(text.replace("orders 2","orders 3",1)),fixture="a",host="same"))

class EvidenceIndexTests(unittest.TestCase):
    def test_indexes_are_reconstructed_without_changes(self):
        from tools import m3_ledger
        from tools.workspace import LAB,save
        from pathlib import Path
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        with TemporaryDirectory(dir=LAB) as tmp, patch.object(m3_ledger,"BASE",Path(tmp)), \
             patch.object(m3_ledger,"materialize",return_value=({"packages":[]},b"two rows")):
            save(Path(tmp)/"inventory.json",{"packages":[]})
            table=Path(tmp)/"trials.csv"
            table.write_bytes(b"two rows")
            self.assertEqual(m3_ledger.verified_index(),{"packages":[]})
            table.write_bytes(b"one row")
            with self.assertRaisesRegex(ValueError,"trial table"):
                m3_ledger.verified_index()
            self.assertEqual(table.read_bytes(),b"one row")
            (Path(tmp)/"inventory.json").write_bytes(b"{}")
            with self.assertRaisesRegex(ValueError,"inventory"):
                m3_ledger.verified_index()

    def test_diagnostic_inventory_cannot_accept_scored_or_overlapping_cases(self):
        from tools import verify_m3
        from tools.workspace import LAB,save
        from pathlib import Path
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        with TemporaryDirectory(dir=LAB) as tmp, patch.object(verify_m3,"ARCHIVES",Path(tmp)):
            def record(index,root):
                save(Path(tmp)/(index+".json"),dict(archive=index+".zip",sha256="ignored",
                                                     files={"runs/"+root+"/cmd.json":"ignored"}))
            trial="m3-cross-20261230T211808395569Z"
            record("isolation-c01",trial)
            self.assertEqual(verify_m3.diagnostics()[1],{trial})
            record("isolation-c02",trial)
            with self.assertRaisesRegex(ValueError,"repeated"):
                verify_m3.diagnostics()
            (Path(tmp)/"isolation-c02.json").unlink()
            record("isolation-c02",trial.replace("cross","c01-matrix"))
            with self.assertRaisesRegex(ValueError,"invalid diagnostic run"):
                verify_m3.diagnostics()

class SupplyProbeTests(unittest.TestCase):
    def test_clock_sight_and_capacity_are_checked(self):
        from tools.m3_supply import TEST,check_log
        lines=[f"M3 supply {i} samples 97 peak 230000 sales {s} pressure {'true' if i!=5 else 'false'}"
               for i,s in enumerate(['[66]','[66]','[126]','[]','[]','[]'])]
        content="\n".join([TEST,*lines,"1 passed; 0 failed"])
        self.assertEqual(check_log(content)["2"]["sale"],126)
        for bad in [content.replace("[126]","[68]"),content.replace("samples 97","samples 96",1),
                    content.replace("230000","500001",1),content.replace("sales []","sales [66]",1),
                    content.replace(lines[2],""),content+"\n"+lines[-1]]:
            with self.assertRaises(ValueError):
                check_log(bad)

class QualityTests(unittest.TestCase):
    def test_callback_list_matches_the_current_and_historical_runners(self):
        from tools.m3_quality import callback_suites
        text=(ROOT/"tests/suite.mjs").read_text("utf8")
        sets=callback_suites(text)
        self.assertIn("pressure",sets["current"])
        self.assertIn("reserves",sets["historical"])
        with self.assertRaises(ValueError):
            callback_suites(text.replace('"seat"', '"seat","seat"'))
        with self.assertRaises(ValueError):
            callback_suites(text.replace("exercise(name);",""))
