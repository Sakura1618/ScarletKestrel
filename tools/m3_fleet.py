"""Unscored self-play. Two identical independent guests, both StandardPlayer.

Use the existing development board/seed/start pairs. No original opponent is
present. This diagnostic never enters a VERA or SkyLyn bracket or reward.
"""
import argparse
import json
from collections import Counter
from pathlib import Path
import re
import shutil

from . import arena, audit, develop, m3, m3_verify, wasm
from .workspace import ROOT, CANDIDATE, SIM, require, save, check, schedule, digest
from .verify import read, replay


def keys(groups,selection):
    cases=m3.select(groups,selection)
    require(all(schedule(m3.decode(k)[1])[0]["opponent"]=="vera" for k in cases),
            "self-play takes one copy of each development pair")
    return cases


def config(key,spec):
    pair,idx=m3.decode(key)
    pos,board=schedule(idx)
    return dict(id=idx,key=key,kind="m3_self",scored=False,selfplay=True,candidate=CANDIDATE.name,
                countries=m3.countries(pair),positions=[pos["candidate_start"],pos["opponent_start"]],
                seed=pos["seed"],map=board,sha256=spec["sha256"],module=spec["module"],
                ticks=40000,sim=m3.BENCH)


def command(pair,idx,bot,ticks):
    base=m3.command(pair,idx,bot,ticks)
    require(schedule(idx)[0]["opponent"]=="vera" and base.count("--bot")==1 and
            base.count("--standard-bot")==1 and bot==develop.pinned_path(digest(bot)),"not a clean initial seat")
    return [*base,"--bot","2="+str(bot),"--standard-bot","2"]


def signals(folder,seat):
    """Read the two players' logs separately after the match, never as a shared view."""
    pattern=re.compile(r"^module_log tick=(\d+) ScarletKestrel\.wasm \(seat "+str(seat+1)+r"\): SK (\w+)((?: -?\d+)*)$")
    events=[]
    for line in (folder/"stdout.txt").read_text("utf8").splitlines():
        if match:=pattern.fullmatch(line):
            t,name,args=match.groups()
            events.append((int(t),name,list(map(int,args.split()))))
    require(events and events[0]==(1,"standard",[]),"wrong self-play admission")
    counts=Counter(tag for _,tag,_ in events)
    points={(v[1],v[2]) for _,tag,v in events if tag=="fleet"}
    return dict(positions=len(points),
                berth=any(v[1]>0 for _,tag,v in events if tag=="coast"),
                events={k:counts[k] for k in ["offshore","keel","escort","salvo","sea_range","fleet","refused"]},
                naval_targets=sum(tag=="salvo" and v[0] in (12,13,16) for _,tag,v in events),
                first={k:next((t for t,tag,_ in events if tag==k),None) for k in ("offshore","keel","salvo","escort")})


def inspect(folder,key,spec):
    cfg=read(folder/"config.json")
    require(cfg==json.loads(json.dumps(config(key,spec))),"changed self-play configuration")
    pair,idx=m3.decode(key)
    pair_defs=m3.countries(pair)
    guest=develop.pinned_path(spec["sha256"])
    check(guest,spec["sha256"])
    cmd=command(pair,idx,guest,40000)
    require(read(folder/"cmd.json")==cmd+["--frame-hashes","frames.txt"]
            and read(folder/"exit.json")=={"returncode":0},"invalid self-play invocation")
    row=audit.review(folder,cfg,countries=pair_defs)
    require(set(row["bots"])=={"1","2"} and row["result"] in ("win","loss","draw","timeout"),"invalid seats")
    for actor in row["bots"].values():
        require(actor["sha256"]==spec["sha256"] and actor["guard"]["policy"]=="StandardPlayer"
                and not actor["aided"] and not actor["dropout"] and not actor["stopped"]
                and actor["guard"]["mask_intersection"]==15 and actor["guard"]["first_policy_change"] is None
                and actor["ops_p99"]<=350000 and actor["ops_max"]<=500000,"failed guard")
    return row


def detail(folder,key,spec,row):
    data=dict(case=key,ticks=row["ticks"],result_from_first_seat=row["result"],
              guest=spec["sha256"],observations=[signals(folder,i) for i in (1,2)],
              peak=max(x["ops_max"] for x in row["bots"].values()),frame_digest=row["frames"])
    if spec["record"]:
        cfg=read(folder/"config.json")
        cmd=command(key[:2],row["id"],develop.pinned_path(spec["sha256"]),row["ticks"])
        require(read(folder/"replay/cmd.json")==cmd+["--record-skirmish-replay","match.json","--verify-recording"],
                "incorrect replay")
        data["recording"]=replay(folder,row,countries=m3.countries(key[:2]))
    return data


def verify(root):
    spec=read(root/"m3.json")
    require(spec["study"]=="self-play" and spec["scored"] is False,"not self-play")
    cases=keys(spec["groups"],spec["selection"])
    require(list(cases)==spec["schedule"] and
            {v.name for v in root.iterdir() if v.is_dir()}=={"source","runner",*cases},"wrong self-play schedule")
    data=[]
    with develop.profiles():
        m3_verify.check_environment(root,spec,root/"source")
        for key in cases:
            folder=root/key
            row=inspect(folder,key,spec)
            require(row==read(folder/"result.json"),"changed self-play trace")
            data.append(detail(folder,key,spec,row))
    require(data==read(root/"diagnostic.json"),"wrong self-play report")
    return data


def run(groups,selection,module,source,jobs,record):
    cases=keys(groups,selection)
    check(SIM,m3.BENCH)
    with develop.profiles():
        root=arena.new_run("m3-fleet",source)
        print(root,flush=True)
        guest=develop.pin(module)
        shutil.copyfile(guest,root/CANDIDATE.name)
        shutil.copytree(source,root/"source",ignore=shutil.ignore_patterns("target"))
        shutil.copytree(ROOT/"tools",root/"runner",ignore=shutil.ignore_patterns("__pycache__","*.html"))
        spec=dict(study="self-play",scored=False,groups=groups,selection=selection,schedule=cases,
                  sha256=digest(guest),module=wasm.inspect(guest),bench=m3.BENCH,profile=m3.PROFILE,record=record)
        save(root/"m3.json",spec)
        arena.paired_check(root)
        def play(key):
            folder=root/key
            pair,idx=m3.decode(key)
            cfg=config(key,spec)
            try:
                arena.invoke(folder,command(pair,idx,guest,40000)+["--frame-hashes","frames.txt"])
                save(folder/"config.json",cfg)
                row=inspect(folder,key,spec)
                save(folder/"result.json",row)
                if record:
                    cert=arena.record(folder,cfg,row,guest,countries=m3.countries(pair),
                            prepare=lambda n,bot,ticks:command(pair,n,bot,ticks))
                    save(folder/"replay/verified.json",cert)
                report=detail(folder,key,spec,row)
                print(key,row["ticks"],[o["events"] for o in report["observations"]],flush=True)
                return report
            except Exception as exc:
                if folder.exists():
                    save(folder/"error.json",dict(error=str(exc)))
                raise
        details=arena.parallel(play,cases,jobs)
        save(root/"diagnostic.json",details)
    verify(root)
    return root


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("groups",nargs="?")
    p.add_argument("selection",nargs="?")
    p.add_argument("--jobs",type=int,choices=range(1,9),default=2)
    p.add_argument("--record",action="store_true")
    p.add_argument("--verify",type=Path)
    args=p.parse_args()
    if args.verify:
        print(len(verify(args.verify.resolve())),"isolated self-play games verified")
    else:
        run(args.groups,args.selection,CANDIDATE,ROOT/"bot",args.jobs,args.record)
