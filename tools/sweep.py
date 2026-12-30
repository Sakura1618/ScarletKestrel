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

RANGES = {"COMMIT": (0,4), "FRONT": (0,40), "MASS": (3,12), "TURNBACK": (0,3), "TURN": (0,36), "DEPTH": (0,30), "STORM": (0,2), "TECH": (0,4), "DEEP": (0,24), "RELIEF": (0,10), "RAID": (0,5), "ARMOR_RADIUS2": (0,81), "SILENCE": (0,2), "RETURN": (0,4), "SECURE": (0,1500), "ARC": (0,32), "LEG": (20,80), "JOIN": (2,22), "RESUME": (12,144), "DRILL": (0,360), "STEP": (24,300), "ARMOR": (5,14), "FOCUS": (0,2), "OUTPOST2": (0,36), "CLEAN": (0,2), "EXIT": (0,2), "REFIT": (5,18), "BAND": (1,30), "QUORUM": (1,20), "WIDTH": (6,36), "BACK": (0,30), "SIDE": (0,2), "FIRST_GROUP": (6,38), "WAVE_LIMIT": (15,62), "RESERVE": (0,22),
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
    path=bot/"src/seat/tuning.rs"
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
