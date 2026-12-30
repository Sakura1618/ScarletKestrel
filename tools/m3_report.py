"""Publish a local development matrix only from complete, independently re-read matches."""
import argparse
from collections import Counter, defaultdict
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import tarfile
from io import BytesIO
from statistics import median

from . import m3, m3_verify, m3_study
from .workspace import ROOT, DEV, require, save, schedule, digest, CANDIDATE
from .verify import read

BASE = ROOT/"experiments/m3"
OPPONENTS = ("vera","skylyn")
STATES = ("win","loss","timeout","draw","opponent_failure","disqualified","technical_loss")


def compact(row, root):
    key = row["key"]
    group, n = m3.decode(key)
    s,b = schedule(n)
    events = m3_study.observe(root/key)
    def at(tag):
        return events[tag][0][0] if events[tag] else None
    actor = row["bots"]["1"]
    enemy = row["bots"].get("2")
    observed = row["end"]["observed"]
    vessels = {k:v for k,v in observed.items() if k in
               ("DEST","HYD","CARRIER","DRED","BSUB","CMISL","DMISL","HORNET")}
    return dict(key=key,id=n,pair=group,opponent=s["opponent"],map_id=b["id"],file=b["file"],
                name=b["name"].split("（")[0],seed=s["seed"],start=s["candidate_start"],
                result=row["result"],ticks=row["ticks"],final=row["final"],frames=row["frames"],
                p99=actor["ops_p99"],peak=actor["ops_max"],guard=actor["guard"]["samples"],
                policy=actor["guard"]["policy"],mask=actor["guard"]["mask_intersection"],
                aid=actor["aided"],dropout=actor["dropout"],opponent_stop=bool(enemy and enemy["dropout"]),
                scout=at("scout"),sight=at("contact"),line=at("line"),assault=at("assault"),
                breach=at("breach"),regroup=len(events["regroup"]),sea=at("offshore"),
                ships=" ".join(f"{k}×{v}" for k,v in sorted(vessels.items())),
                refused=max((vals[2] for _,vals in events["counters"]),default=0))


def aggregate(rows):
    paired = defaultdict(dict)
    for row in rows:
        k = row["opponent"],row["pair"],row["map_id"],row["seed"]
        require(row["start"] not in paired[k],"duplicate start")
        paired[k][row["start"]] = row["result"]
    require(all(set(m)=={0,1} for m in paired.values()) and paired, "incomplete pair")
    double = sum(all(k=="win" for k in m.values()) for m in paired.values())
    counts = Counter(r["result"] for r in rows)
    require(set(counts)<=set(STATES),"unknown verdict")
    return dict(planned=len(rows),wins=counts["win"],results=dict(counts),pairs=len(paired),
                doubles=double,by_start=[sum(r["result"]=="win" and r["start"]==n for r in rows) for n in (0,1)],
                ticks=sum(r["ticks"] for r in rows),median=median(r["ticks"] for r in rows),
                max_p99=max(r["p99"] for r in rows),peak=max(r["peak"] for r in rows),
                heaviest=max(rows,key=lambda r:r["peak"])["key"],
                guards=sum(r["guard"] for r in rows),immediate_rejections=sum(r["refused"] for r in rows))


def standings(rows):
    require(tuple(r["key"] for r in rows)==m3.FULL, "incomplete or mixed matrix")
    out = {}
    for op in OPPONENTS:
        subset=[r for r in rows if r["opponent"]==op]
        scores={k:aggregate([r for r in subset if r["pair"]==k]) for k in m3.PAIRS}
        boards={str(n):aggregate([r for r in subset if r["map_id"]==n]) for n in sorted(DEV)}
        require(len(subset)==432 and all(s["planned"]==48 for s in scores.values()) and
                all(s["planned"]==54 for s in boards.values()),"unbalanced matrix")
        out[op]=dict(total=aggregate(subset),matchups=scores,boards=boards)
    return dict(total=aggregate(rows),by_opponent=out)


def strategy_revision(root,tag=None):
    env=read(root/"environment.json")
    ref=tag or env["git"]
    require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._/-]*", ref), "unexpected Git revision")
    commit=subprocess.check_output(["git","rev-parse","--verify",ref+"^{commit}"],cwd=ROOT,text=True).strip()
    snapshot=subprocess.check_output(["git","archive","--format=tar",commit,"bot"],cwd=ROOT)
    with tarfile.open(fileobj=BytesIO(snapshot)) as archive:
        for k in env["source_files"]:
            name=Path(k).as_posix()
            require(archive.extractfile(name).read()==(root/"source"/Path(k).relative_to("bot")).read_bytes(),
                    "Wasm source not from that Git revision: "+name)
    return commit


def build(root, folder, proof=None, baseline=None, tag=None):
    root = root.resolve()
    folder = folder.resolve()
    require(folder.is_relative_to(BASE) and not folder.exists(),"new M3 report folder required")
    tally = m3_verify.verify(root,proof,full=proof is not None)
    require(tally["full"],"need all 864 games")
    rows = [compact(r,root) for r in read(root/"results.json")]
    stats = standings(rows)
    require(tally["wins"]==stats["total"]["wins"] and tally["ticks"]==stats["total"]["ticks"],
            "report differs from referee")
    if baseline:
        check = m3_verify.verify(baseline)
        require(check["full"],"reference is partial")
        past = {r["key"]:r for r in read(baseline/"results.json")}
        for r in rows:
            prev=past[r["key"]]
            r.update(prior=prev["result"],prior_ticks=prev["ticks"])
    meta = dict(source=root.name,sha256=digest(root/CANDIDATE.name),healthy=tally["healthy"],
                source_commit=strategy_revision(root,tag),runner_commit=read(root/"environment.json")["git"],
                results=digest(root/"results.json"),
                proof=proof.name if proof else None,base=baseline.name if baseline else None,
                label=read(root/"m3.json")["label"],stats=stats)
    relative = lambda path:Path(os.path.relpath(path,folder)).as_posix() if path else None
    data = dict(meta=meta,rows=rows,paths=dict(source=relative(root),proof=relative(proof),base=relative(baseline),
                log=relative(BASE/"README.md"),design=relative(ROOT/"docs/M3.md")))
    template = (ROOT/"tools/m3_page.html").read_text("utf8")
    require(template.count("__MATRIX__")==1, "template marker")
    content = json.dumps(data,ensure_ascii=False,separators=(",",":")).replace("<","\\u003c")
    folder.mkdir(parents=True)
    save(folder/"summary.json",meta)
    with (folder/"matches.csv").open("x", encoding="utf-8-sig", newline="") as f:
        writer=csv.DictWriter(f,fieldnames=list(rows[0]),lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    (folder/"index.html").write_text(template.replace("__MATRIX__",content),encoding="utf8",newline="\n")
    print(folder,meta["stats"]["total"])


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("round",type=Path)
    p.add_argument("output",type=Path)
    p.add_argument("--proof",type=Path)
    p.add_argument("--baseline",type=Path)
    p.add_argument("--tag",help="verify the strategy tree separately from the runner revision")
    a=p.parse_args()
    build(a.round,a.output,a.proof.resolve() if a.proof else None,a.baseline.resolve() if a.baseline else None,a.tag)

