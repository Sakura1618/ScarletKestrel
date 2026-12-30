"""Offline comparison of a complete verified P round with the frozen E29 baseline."""
import argparse
import csv
import json
import os
from pathlib import Path
from statistics import median
from urllib.parse import quote

from .m2plus import REFERENCE
from .m2_report import breakdown, result_rows
from .verify import player_events, read
from .workspace import ROOT, require, save


BASE_PROOF = ROOT/"runs/m2-proof-20261230T104439424488Z"
EVENTS = ("flank", "diverted", "turned", "advance", "breach", "search", "in_bay")


def annotate(folder, row, old):
    require(all(row[k] == old[k] for k in ("id", "file", "map_id", "seed", "start", "opponent")),
            "not a paired comparison")
    events = list(player_events(folder))
    def first(name):
        return next((t for t, tag, v in events if tag==name),None)
    expansion = [t for t,tag,v in events if tag=="build" and v==[4]]
    row.update({f"e29_{k}":old[k] for k in ("outcome","ticks","first_push","regroups","final")})
    row.update({k:first(k) for k in EVENTS})
    row.update(second_refinery_order=expansion[1] if len(expansion)>1 else None,
               restored=row["outcome"]=="win" and old["outcome"]!="win",
               advance_count=sum(tag=="advance" for t,tag,v in events),
               search_samples=sum(tag=="search" for t,tag,v in events))
    return row


def compare(rows):
    info=breakdown(rows)
    for op,stats in info.items():
        games=[r for r in rows if r["opponent"]==op]
        stats.update(median_ticks=median(r["ticks"] for r in games),
                     median_first_push=median(r["first_push"] for r in games if r["first_push"]),
                     e29_median_ticks=median(r["e29_ticks"] for r in games),
                     e29_median_first_push=median(r["e29_first_push"] for r in games if r["e29_first_push"]),
                     e29_wins=sum(r["e29_outcome"]=="win" for r in games),
                     ticks=sum(r["ticks"] for r in games),
                     restored=[r["id"] for r in games if r["restored"]],
                     regressed=[r["id"] for r in games if r["outcome"]!="win" and r["e29_outcome"]=="win"],
                     events={k:[r["id"] for r in games if r[k]] for k in EVENTS})
    return info


def render(run,proof,out):
    tally, latest=result_rows(run, proof)
    past, baseline=result_rows(ROOT/"runs"/REFERENCE,BASE_PROOF)
    require(len(latest)==len(baseline)==96,"missing games")
    entries=[annotate(run/f"{a['id']:03}",a,b) for a,b in zip(latest,baseline,strict=True)]
    specs=read(run/"m2.json")
    summary=dict(round=run.name, proof=proof.name, baseline=REFERENCE,
        version=read_version(run), label=specs["condition"].split("-")[0].upper(),
        module=specs["sha256"], module_size=specs["module"]["bytes"],
        tally=tally, reference=past, detail=compare(entries))
    out.mkdir(parents=True,exist_ok=False)
    save(out/"summary.json",summary)
    with (out/"matches.csv").open("x",encoding="utf-8-sig",newline="") as f:
        writer=csv.DictWriter(f,fieldnames=list(entries[0]),lineterminator="\n")
        writer.writeheader()
        writer.writerows(entries)
    links={key:quote(os.path.relpath(ROOT/"runs"/summary[key],out).replace(chr(92),"/"))
           for key in ("round","proof","baseline")}
    page=Path(__file__).with_name("m2plus_page.html").read_text(encoding="utf8")
    data=json.dumps(dict(**summary,links=links,rows=entries),ensure_ascii=False,
                    separators=(",",":")).replace("<",r"\u003c")
    require(page.count("@@DATA@@")==1, "template drift")
    (out/"index.html").write_text(page.replace("@@DATA@@",data),encoding="utf8",newline="\n")
    print(out, summary["tally"])


def read_version(run):
    import tomllib
    with (run/"source/Cargo.toml").open("rb") as f:
        return tomllib.load(f)["package"]["version"]


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("score",type=Path)
    p.add_argument("proof",type=Path)
    p.add_argument("--out",type=Path,default=ROOT/"experiments/m2plus/report")
    args=p.parse_args()
    render(args.score.resolve(),args.proof.resolve(),args.out.resolve())
