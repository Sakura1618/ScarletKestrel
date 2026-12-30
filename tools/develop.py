"""M2 development-only paired experiments. No privileged features enter the guest."""
import argparse
from collections import Counter
from contextlib import contextmanager
from copy import deepcopy
import json
from pathlib import Path
import shutil
from . import arena, audit, wasm
from .verify import read, summary, verify_single
from .workspace import (ROOT, LAB, CONFIG, INPUT, CANDIDATE, SKY, DEV, M1, SIM,
                        check, digest, require, save, schedule)


ALL = tuple(range(1,97))
FROZEN = CONFIG/"development.json"


@contextmanager
def profiles():
    profile = audit.PROFILE
    maps = read(FROZEN)
    require(set(maps)=={schedule(i)[1]["file"] for i in ALL} and len(maps)==len(DEV), "wrong split")
    require(all(maps[k] == v for k, v in profile["maps"].items()), "M1 map drift")
    audit.PROFILE = {**deepcopy(profile), "maps":maps}
    try:
        yield
    finally:
        audit.PROFILE = profile


def select(name):
    if name == "all":
        return ALL
    if name == "opening":
        return M1
    if name == "quick":
        return (1,2,13,14)
    if name in ("vera", "skylyn", "v16", "s16", "both32"):
        return tuple(i for i in ALL if
            (name == "both32" or schedule(i)[0]["opponent"] == ("vera" if name in ("vera","v16") else "skylyn"))
            and (name in ("vera","skylyn") or schedule(i)[0]["seed"]==1021))
    ids=tuple(int(x) for x in name.split(","))
    require(ids and len(set(ids))==len(ids) and set(ids)<=set(ALL), "invalid development entries")
    require(all(((i-1)^1)+1 in ids for i in ids), "both starts required")
    return ids


def pinned_path(sha):
    return LAB/"match-bots"/sha/CANDIDATE.name


def pin(module):
    sha=digest(module)
    out=pinned_path(sha)
    out.parent.mkdir(exist_ok=True,parents=True)
    for src,dst,key in ((module,out,sha),(SKY,out.with_name(SKY.name),INPUT["skylyn_bot_sha256"])):
        if not dst.exists():
            shutil.copyfile(src,dst)
        check(dst,key)
    return out


def match(root, number, bot, spec, *, repeat=False, replay=False):
    slot,board=schedule(number)
    out=root/(("repeat-" if repeat else "")+f"{number:03}")
    cfg=dict(id=number,kind="m2_repeat" if repeat else "m2",match=slot,map=board,ticks=40000,
             candidate=bot.name,sha256=spec["sha256"],module=spec["module"],sim=spec["bench"])
    check(bot,cfg["sha256"])
    try:
        arena.invoke(out, arena.command(number,bot,40000)+["--frame-hashes","frames.txt"])
        save(out/"config.json",cfg)
        data=audit.review(out,cfg)
        save(out/"result.json",data)
        player=data["bots"]["1"]
        print(out.name,data["result"],data["ticks"],"p99",player["ops_p99"],"peak",player["ops_max"],flush=True)
        if replay:
            save_path=out/"replay/verified.json"
            cert=arena.record(out,cfg,data,bot)
            save(save_path,cert)
        return data
    except Exception as error:
        if out.exists() and not (out/"error.json").exists():
            save(out/"error.json",dict(config=cfg,error=str(error)))
        raise


def standings(rows):
    counts=summary(rows_to_scores(rows))
    complete=tuple(r["id"] for r in rows)==ALL
    healthy=all(r["result"] in ("win","loss","draw","timeout")
                and not r["bots"]["1"]["aided"] and not r["bots"]["1"]["dropout"]
                and r["bots"]["1"]["ops_p99"]<=350000 for r in rows)
    passed=complete and healthy and all(counts[k].get("win",0)>=34 for k in ("vera","skylyn"))
    return dict(counts=counts,full=complete,healthy=healthy,threshold=passed,
                peak=max(r["bots"]["1"]["ops_max"] for r in rows),
                max_p99=max(r["bots"]["1"]["ops_p99"] for r in rows),
                ticks=sum(r["ticks"] for r in rows))


def rows_to_scores(rows):
    return [dict(outcome=r["result"],opponent=schedule(r["id"])[0]["opponent"]) for r in rows]


def run(label,selection,change,jobs,source=CANDIDATE,code=ROOT/"bot",parameters=None):
    ids=select(selection)
    with profiles():
        root=arena.new_run("m2-"+label,code)
        print(root,flush=True)
        bot=pin(source)
        sha=digest(bot)
        shutil.copyfile(bot,root/CANDIDATE.name)
        spec=dict(schedule=ids,change=change,sha256=sha,bench=digest(SIM),module=wasm.inspect(bot),
                  condition=label,selection=selection,profile=digest(FROZEN),parameters=parameters)
        save(root/"m2.json",spec)
        shutil.copytree(code,root/"source",ignore=shutil.ignore_patterns("target"))
        arena.paired_check(root)
        rows=arena.parallel(lambda i:match(root,i,bot,spec),ids,jobs)
        check(SIM,spec["bench"])
        save(root/"results.json",rows)
        report=standings(rows)
        save(root/"score.json",report)
        print(json.dumps(report),flush=True)
        return root


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("label")
    parser.add_argument("selection")
    parser.add_argument("change")
    parser.add_argument("--jobs",type=int,choices=range(1,9),default=6)
    opts=parser.parse_args()
    run(opts.label,opts.selection,opts.change,opts.jobs)
