"""Reproducible offline parameter trials in independent source directories."""
import argparse
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
from . import develop
from .workspace import LAB, ROOT, SDK, stamp, require, save
from .build import RUST

RANGES = {"CASH_GATE": (0,10000), "MINIMUM": (1,4), "EXPAND_AFTER": (0,6), "MINER_AFTER": (0,6), "AIM": (12,120), "TARGET2": (12,225), "GROUP2": (12,400), "PRIORITY": (0,2), "WIDTH": (6,36), "BACK": (0,30), "BAND": (1,30), "QUORUM": (1,20),
          "TURN": (1,36), "DEPTH": (0,30), "SECURE": (0,1500), "DRILL": (12,360),
          "STEP": (24,300), "RESUME": (12,144), "ARMOR": (5,14),
          "FIRST_GROUP": (6,38), "WAVE_LIMIT": (15,62), "RESERVE": (0,22),
          "CONTACTS": (1,6), "DEPLOY_PERIOD": (12,96), "DEPLOY_RADIUS2": (8,64),
          "REORDER": (12,420), "REDIRECT": (12,240)}


def tune(source, params):
    s=source
    for field,v in sorted(params.items()):
        lo,hi=RANGES[field]
        require(type(v) is int and lo<=v<=hi and (field!="DEPLOY_PERIOD" or v%12==0),
                "invalid setting")
        s,n=re.subn(r"(pub const "+field+r":\s*\w+\s*=\s*)\d+;",lambda m:m[1]+str(v)+";",s)
        require(n==1, f"missing or duplicate setting: {field}")
    return s


def series(label,selection,variants,jobs):
    require(re.fullmatch(r"[a-zA-Z0-9_-]+",label),"trial label")
    develop.select(selection)
    root=LAB/"sweeps"/(label+"-"+stamp())
    bot=root/"bot"
    shutil.copytree(ROOT/"bot",bot,ignore=shutil.ignore_patterns("target"))
    manifest=bot/"Cargo.toml"
    relative=Path(os.path.relpath(SDK,bot)).as_posix()
    manifest.write_text(manifest.read_text().replace("../external/wasm-sdk",relative),newline="\n")
    path=bot/"src/tuning.rs"
    original=path.read_text()
    save(root/"grid.json",dict(cases=variants,selection=selection))
    print("Search",root,flush=True)
    for n,params in enumerate(variants,1):
        path.write_text(tune(original,params),newline="\n")
        subprocess.run(["cargo","+"+RUST,"build","--locked","--release"],cwd=bot,check=True)
        source=bot/"target/wasm32-unknown-unknown/release/scarlet_kestrel.wasm"
        directory=develop.run(f"{label}-{n:02}",selection,f"{label} {params}",jobs,source,bot,params)
        save(root/f"entry-{n:02}.json",dict(run=directory.name,settings=params))


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("label")
    p.add_argument("selection")
    p.add_argument("variants",type=json.loads)
    p.add_argument("--jobs",type=int,choices=range(1,9),default=6)
    args=p.parse_args()
    series(args.label,args.selection,args.variants,args.jobs)
