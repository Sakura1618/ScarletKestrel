"""One immutable entry per invocation. Summaries never pool versions as wins."""
from collections import Counter
import argparse
import csv
from pathlib import Path
from .workspace import ROOT, digest, schedule, save, require
from .verify import read

RESULTS = ("win","loss","timeout","draw","technical_loss","opponent_failure","disqualified")


def collect(run):
    spec=read(run/"m2.json")
    env=read(run/"environment.json")
    aggregate=read(run/"results.json")
    require([r["id"] for r in aggregate]==spec["schedule"],f"invalid cases {run}")
    meta=dict(name=spec["condition"],directory=run.name,commit=env["git"],sha256=digest(run/"ScarletKestrel.wasm"),
              selection=spec.get("selection","opening"),cases=len(aggregate),
              cases_sha256=digest(run/"results.json"),change=spec.get("change","A compared with post-attack regroup"))
    for key in ("vera","skylyn"):
        rows=[r for r in aggregate if schedule(r["id"])[0]["opponent"]==key]
        counts=Counter(r["result"] for r in rows)
        meta[key+"_cases"]=len(rows)
        for k in RESULTS:
            meta[key+"_"+k]=counts[k]
        meta[key+"_pairs"]=sum(r["result"]=="win" and any(s["id"]==r["id"]+1 and s["result"]=="win"
                                for s in rows) for r in rows if r["id"]%2)
    meta.update(steps=sum(r["ticks"] for r in aggregate),peak=max(r["bots"]["1"]["ops_max"] for r in aggregate),
                p99=max(r["bots"]["1"]["ops_p99"] for r in aggregate),
                violations=sum(r["bots"]["1"]["aided"] or r["bots"]["1"]["dropout"] for r in aggregate))
    return meta


def ledger():
    return sorted((collect(x) for x in (ROOT/"runs").glob("m2-*")
                   if (x/"results.json").exists() and (x/"m2.json").exists()),
                  key=lambda r: r["directory"][-22:])


def export(file):
    rows=ledger()
    with file.open("x",encoding="utf-8-sig",newline="") as f:
        writer=csv.DictWriter(f,fieldnames=list(rows[0]),lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    print(file,len(rows),"batches",sum(r["cases"] for r in rows),"scored or failed slots")


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--out",type=Path)
    args=p.parse_args()
    if args.out:
        export(args.out)
    else:
        for r in ledger():
            print(f"{r['name']:18} {r['sha256'][:9]}   V {r['vera_win']:2}/{r['vera_cases']:<2}   "
                  f"S {r['skylyn_win']:2}/{r['skylyn_cases']:<2}  TO {r['vera_timeout']+r['skylyn_timeout']:2}  "
                  f"other stops {r['skylyn_opponent_failure']:2}")
