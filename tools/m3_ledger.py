"""Append-only M3 local evidence batches. Scoring, replay and diagnostics stay separate."""
import argparse
from collections import Counter
import csv
from io import StringIO
import json
from pathlib import Path
import re

from . import develop, evidence, m3_verify, m3
from .verify import read, player_events
from .workspace import ROOT, require, digest, save, schedule

BASE = ROOT/"experiments/m3"
STORE = BASE/"archives"
RECORDS = BASE/"records"


def batches(start, end):
    paths = []
    for path in (ROOT/"runs").glob("m3-c*"):
        match = re.fullmatch(r"m3-c(\d+)-.+",path.name)
        if match and start<=int(match[1])<=end:
            require((path/"score.json").exists(),f"unclosed batch {path.name}")
            paths.append(path)
    require(paths,"no completed M3 trials")
    return sorted(paths,key=lambda p:p.name[-22:])


def summary(root):
    rows, result = m3_verify.audit_round(root)
    trial = read(root/"m3.json")
    details = []
    for r in rows:
        key = r["key"]
        tags = Counter(tag for _,tag,_ in player_events(root/key))
        b = r["bots"]["1"]
        details.append(dict(key=key,outcome=r["result"],ticks=r["ticks"],p99=b["ops_p99"],peak=b["ops_max"],
                            guards=b["guard"]["samples"],events={s:tags[s] for s in
                            ("refused","blocked","regroup","flight","acquired","fleet","salvo") if tags[s]}))
    return dict(run=root.name,label=trial["label"],change=trial["change"],settings=trial["parameters"],
                sha256=trial["sha256"],results=digest(root/"results.json"),summary=result,details=details)


def freeze(start,end):
    folders = batches(start,end)
    name = f"c{start:02}-c{end:02}"
    previous = {r["run"] for p in RECORDS.glob("*.json") for r in read(p)}
    require(not any(p.name in previous for p in folders),"overlapping archive")
    for d in (RECORDS, STORE):
        d.mkdir(exist_ok=True,parents=True)
    with develop.profiles():
        reviewed = []
        for p in folders:
            row = summary(p)
            print(row["label"],row["summary"]["total"],"verified",flush=True)
            reviewed.append(row)
    evidence.preserve(name,folders,store=STORE)
    save(RECORDS/(name+".json"),reviewed)


def materialize(*, check=False):
    """Rebuild both indexes from immutable records without opening either for writing."""
    entries = []
    packages = []
    for path in sorted(RECORDS.glob("*.json")):
        index = STORE/path.name
        if check:
            evidence.check_archive(index,raw=True)
        data = read(index)
        covered = {Path(k).parts[1] for k in data["files"]}
        items = read(path)
        require(covered=={r["run"] for r in items},"archive and record differ")
        packages.append(dict(name=data["archive"],sha256=data["sha256"],files=len(data["files"]),
                             index=digest(index),record=digest(path)))
        entries.extend(items)
    require(len(entries)==len({r["run"] for r in entries}) and entries,"overlap or empty")
    entries.sort(key=lambda r:r["run"][-22:])
    totals = Counter()
    with StringIO(newline="") as fp:
        for i,entry in enumerate(entries):
            s = entry["summary"]
            details = entry["details"]
            c = Counter(v["outcome"] for v in details)
            require(len(details)==s["total"] and s["wins"]==c["win"],"tally drift")
            totals.update(c)
            totals.update(batches=1,games=len(details),ticks=s["ticks"],guards=sum(v["guards"] for v in details))
            row = dict(label=entry["label"],games=len(details),
                       **{k:c[k] for k in ("win","loss","timeout","draw","opponent_failure","technical_loss","disqualified")},
                       **{k:s[k] for k in ("healthy","ticks","peak","max_p99")},
                       change=entry["change"],settings=json.dumps(entry["settings"],sort_keys=True),
                       sha256=entry["sha256"],run=entry["run"],results=entry["results"],
                       non_wins=" ".join(r["key"]+"="+r["outcome"] for r in details if r["outcome"]!="win"))
            if i==0:
                writer=csv.DictWriter(fp,fieldnames=list(row),lineterminator="\n")
                writer.writeheader()
            writer.writerow(row)
        table=fp.getvalue().encode("utf-8-sig")
    return dict(totals=dict(totals),packages=packages),table


def verified_index():
    inventory,table=materialize()
    require(read(BASE/"inventory.json")==inventory,"published inventory differs from its records")
    require((BASE/"trials.csv").read_bytes()==table,"published trial table differs from its records")
    return inventory


def register(*, check=False):
    inventory,table=materialize(check=check)
    (BASE/"trials.csv").write_bytes(table)
    (BASE/"inventory.json").write_text(json.dumps(inventory,sort_keys=True,indent=2)+"\n",encoding="utf8",newline="\n")
    print(inventory["totals"])


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--freeze",nargs=2,type=int)
    parser.add_argument("--check",action="store_true")
    a=parser.parse_args()
    if a.freeze:
        freeze(*a.freeze)
    register(check=a.check)
