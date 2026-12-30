"""Bounded successive elimination on paired development fixtures.

Rank only by terminal verdicts and simulation length. Each stage starts with
a new fixed set of games. A predeclared optional tiebreak prefers an unbeaten
prior history before comparing speed. No prior wins enter the current tally.
"""
from pathlib import Path
import argparse
from collections import Counter
import json
import os
import re
import shutil
import subprocess

from . import m3, m3_sweep
from .verify import read
from .workspace import ROOT, LAB, SDK, stamp, digest, require, save, CANDIDATE
from .build import RUST


def rank(outcomes):
    # A controller failure invalidates a variant regardless of the victories elsewhere.
    keys = tuple(r["key"] for r in outcomes)
    require(keys==m3.select("cases",",".join(keys)), "unpaired study")
    invalid = sum(r["result"] not in ("win","loss","draw","timeout") for r in outcomes)
    wins = [r["ticks"] for r in outcomes if r["result"]=="win"]
    doubles = sum(a["result"]==b["result"]=="win" for a,b in zip(outcomes[::2],outcomes[1::2]))
    # A slower defeat never outranks a win.
    return (invalid,-len(wins),-doubles,sum(wins))


def selection_key(entry, prefer_perfect=False):
    invalid, wins, doubles, time=entry["score"]
    return (invalid,wins,doubles,int(prefer_perfect and not entry["prior_perfect"]),time,entry["index"])


def prepare(spec, source):
    label=spec["label"]
    require(re.fullmatch(r"c\d{2,4}-[a-z0-9-]+",label) and spec["stages"],"bad recipe")
    require(type(spec.get("perfect_tiebreak",False)) is bool, "bad tiebreak")
    choices=[]
    known=set()
    for item in spec["variants"]:
        params={**spec["base"],**item}
        text=m3_sweep.tune(source,params)
        require(text not in known,"duplicate parameters")
        choices.append((params,text))
        known.add(text)
    remain=len(choices)
    for stage in spec["stages"]:
        m3.select(spec["groups"],stage["selection"])
        k=stage["advance"]
        require(type(k) is int and 1<=k<=remain,"invalid advancement")
        remain=k
    return choices


def race(recipe,jobs,code_root=ROOT/"bot"):
    spec=read(recipe)
    choices=prepare(spec,(code_root/"src/tuning.rs").read_text("utf8"))
    root=LAB/"sweeps"/("m3-"+spec["label"]+"-"+stamp())
    work=root/"bot"
    shutil.copytree(code_root,work,ignore=shutil.ignore_patterns("target"))
    manifest=work/"Cargo.toml"
    loc=Path(os.path.relpath(SDK,work)).as_posix()
    manifest.write_text(manifest.read_text().replace("../external/wasm-sdk",loc),newline="\n")
    save(root/"design.json",spec)
    print("Study", root,flush=True)
    entrants=list(range(len(choices)))
    history=[]
    archives={}
    unbeaten=set(entrants)
    for number,stage in enumerate(spec["stages"],1):
        table=[]
        for index in entrants:
            params,text=choices[index]
            label=f'{spec["label"]}-s{number}-{index+1:02}'
            if index in archives:
                snapshot=archives[index]
                module=snapshot/CANDIDATE.name
                code=snapshot/"source"
            else:
                (work/"src/tuning.rs").write_text(text,encoding="utf8",newline="\n")
                subprocess.run(["cargo","+"+RUST,"build","--release","--offline","--locked"],cwd=work,check=True)
                module=work/"target/wasm32-unknown-unknown/release/scarlet_kestrel.wasm"
                code=work
            run=m3.run(label,spec["groups"],stage["selection"],
                       spec["question"]+" Stage "+str(number),jobs,module,code,
                       dict(settings=params,design=digest(root/"design.json"),variant=index+1,stage=number))
            archives.setdefault(index,run)
            require(digest(run/CANDIDATE.name)==digest(archives[index]/CANDIDATE.name),"binary drift")
            score=rank(read(run/"results.json"))
            row=dict(index=index,run=run.name,score=score,params=params,sha=digest(run/CANDIDATE.name),prior_perfect=index in unbeaten)
            if -score[1]!=len(m3.select(spec["groups"],stage["selection"])):
                unbeaten.discard(index)
            table.append(row)
            save(root/(label+".json"),row)
        table.sort(key=lambda e:selection_key(e,spec.get("perfect_tiebreak",False)))
        valid=[r for r in table if r["score"][0]==0 and read(ROOT/"runs"/r["run"]/"score.json")["healthy"]]
        entrants=[r["index"] for r in valid[:stage["advance"]]]
        history.append(dict(stage=number,table=table,advance=entrants))
        save(root/f"stage-{number}.json",history[-1])
        print("Ranking",number,[(r["index"]+1,-r["score"][1]) for r in table],"advanced",[i+1 for i in entrants],flush=True)
        if not entrants:
            break
    result=dict(study=root.name,design=spec,history=history)
    save(root/"table.json",result)
    store=ROOT/"experiments/m3/search/results"
    store.mkdir(exist_ok=True,parents=True)
    save(store/(root.name+".json"),result)
    return result


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("recipe",type=Path)
    parser.add_argument("--jobs",type=int,choices=range(1,9),default=6)
    args=parser.parse_args()
    race(args.recipe,args.jobs)
