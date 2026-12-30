"""Read-only preflight of all stock development maps with two physical starts."""
from . import audit
from .arena import new_run, parallel, invoke
from .workspace import SIM, DATA, CONFIG, BOTS, DEV, digest, schedule, save, require
import json


def main():
    root = new_run("m2-admit")
    print(root,flush=True)
    cases = [i for i in range(1,97) if schedule(i)[0]["seed"]==1021 and schedule(i)[0]["opponent"]=="vera"]
    require(len(cases)==2*len(DEV), "bad plan")
    probe = BOTS/"Probe.wasm"
    def opening(n):
        s,b = schedule(n)
        folder=root/f"{n:03}"
        cmd=[str(SIM), "--scenario","skirmish","--map",b["file"],"--ra2-dir",str(DATA),
             "--computers","2","--watchers","1","--difficulty","vera","--country","America",
             "--seed",str(s["seed"]),"--sk-first",str(s["candidate_start"]),"--threads","2","--ticks","60",
             "--bot","1="+str(probe),"--standard-bot","1","--frame-hashes","frames.txt"]
        invoke(folder,cmd)
        config=dict(kind="probe",id=n,candidate=probe.name,sha256=digest(probe),ticks=60,
                    sim=digest(SIM),map=b,match=s)
        save(folder/"config.json",config)
        opened=json.loads(audit.one((folder/"stdout.txt").read_text(encoding="utf8").splitlines(),"sk_open "))
        return folder,config,opened

    profiles = {}
    for folder,config,state in parallel(opening,cases,6):
        b=config["map"]
        name=b["file"]
        values={key:state[key] for key in ("ini_hash","rule_hash","mp_starts")}
        require(values == profiles.setdefault(name,values), "nonidentical paired rules")
        require(values == audit.PROFILE["maps"].setdefault(name,values), "M1 drift")
        result=audit.review(folder,config)
        require(result["result"]=="timeout","probe did not remain in full control")
        lines=(folder/"stdout.txt").read_text(encoding="utf8")
        require(all(f"probe {k} OK" in lines for k in ("visibility","writes","foreign")), "probe rejection")
        save(folder/"result.json",result)
        print(config["id"],name,state["source"]["source_archive"],values,flush=True)
    save(root/"verified.json",profiles)
    prior=CONFIG/"development.json"
    if prior.exists():
        require(json.loads(prior.read_bytes()) == profiles,"map validation changed")
    else:
        save(prior,profiles)
    print("development profiles OK",flush=True)

if __name__=="__main__":
    main()
