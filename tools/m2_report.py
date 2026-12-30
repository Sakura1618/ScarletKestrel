"""Produce a browsable local M2 report only after validating the full round and repeat."""
import argparse
from collections import Counter
import csv
import json
import os
from pathlib import Path
from urllib.parse import quote

from .workspace import ROOT, DEV, require, save, schedule, stamp
from .verify import player_events, read
from .m2_verify import verify


def result_rows(root, proof):
    summary=verify(root, proof=proof, full=True)
    rows=[]
    for r in read(root/"results.json"):
        n=r["id"]
        here=root/f"{n:03}"
        repeat=proof/f"repeat-{n:03}"
        slot,board=schedule(n)
        events=list(player_events(here))
        cnt=Counter(k for _,k,_ in events)
        def first(k):
            return next((t for t,name,_ in events if k==name),None)
        bot=r["bots"]["1"]
        other=r["bots"].get("2")
        end=r["end"]
        anchor=end["first"]
        cert=read(repeat/"replay/verified.json")
        rows.append(dict(id=n,map_id=board["id"],name=board["name"].split("（")[0],file=board["file"],
            seed=slot["seed"],start=slot["candidate_start"],opponent=slot["opponent"],outcome=r["result"],
            ticks=r["ticks"],final=r["final"],frames=r["frames"],module=r["candidate"],
            policy=bot["guard"]["policy"],domain_mask=bot["guard"]["mask_intersection"],
            checks=bot["guard"]["samples"],assists=sum(bot["audit"].values()),stopped=bot["stopped"],
            opponent_policy="Compatibility" if other else "Adaptive",
            opponent_stopped=other["stopped"] if other else None,opponent_max=other["ops_max"] if other else None,
            peak=bot["ops_max"],p99=bot["ops_p99"],replayed=cert["checks"],replay_sha256=cert["sha256"],
            yard=anchor.get("GACNST"),barracks=anchor.get("GAPILE"),ore_paid=anchor.get("ore_paid"),
            scout=first("scout_visual"),contact=first("contact"),found_base=first("found_base"),
            pressure=first("line"),first_push=first("assault"),regroups=cnt["regroup"],
            withdrawal_orders=cnt["withdraw"],reassembled=cnt["assembled"],
            first_assembly=first("assembled"),low_power=end["low_power"],factory=anchor.get("GAWEAP"),
            first_tank=anchor.get("MTNK"),first_tank_fire=anchor.get("tank_fire")))
    return summary,rows


def breakdown(rows):
    result={}
    for op in ("vera","skylyn"):
        group=[r for r in rows if r["opponent"]==op]
        pairs=[group[i:i+2] for i in range(0,len(group),2)]
        for a,b in pairs:
            require((a["map_id"],a["seed"],a["start"],b["start"])==
                    (b["map_id"],b["seed"],0,1),"non-pair in analysis")
        def by(key,values):
            return {str(v):dict(Counter(x["outcome"] for x in group if x[key]==v)) for v in values}
        result[op]=dict(by_map=by("map_id",sorted(DEV)),by_start=by("start",[0,1]),
            by_seed=by("seed",sorted(set(r["seed"] for r in group))),
            pairs_won=sum(all(r["outcome"]=="win" for r in pair) for pair in pairs),
            pairs=len(pairs),timeouts=[r["id"] for r in group if r["outcome"]=="timeout"],
            losses=[r["id"] for r in group if r["outcome"]=="loss"],
            views=sum(bool(r["scout"]) for r in group),deposits=sum(bool(r["ore_paid"]) for r in group),
            regroup_cases=sum(bool(r["regroups"]) for r in group),
            reassembled_cases=sum(bool(r["reassembled"]) for r in group),
            mixed_infantry_cases=sum(bool(r["pressure"]) for r in group))
    return result


def render(root, proof, dest):
    totals,rows=result_rows(root,proof)
    by=breakdown(rows)
    dest.mkdir(parents=True)
    save(dest/"summary.json",dict(round=root.name,proof=proof.name,module=rows[0]["module"],
        tally=totals,detail=by))
    with (dest/"matches.csv").open("x",encoding="utf-8-sig",newline="") as f:
        w=csv.DictWriter(f,fieldnames=rows[0].keys(),lineterminator="\n")
        w.writeheader()
        w.writerows(rows)
    def rel(p):
        return quote(os.path.relpath(p,dest).replace("\\","/"))
    data=dict(round=rel(root),proof=rel(proof),tally=totals,detail=by,rows=rows)
    content=Path(__file__).with_name("m2_page.html").read_text(encoding="utf8")
    payload=json.dumps(data,ensure_ascii=False,separators=(",",":")).replace("<",r"\u003c")
    (dest/"index.html").write_text(content.replace("@@DATA@@",payload),encoding="utf8",newline="\n")
    print(dest,totals)


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("round",type=Path)
    p.add_argument("proof",type=Path)
    p.add_argument("--out",type=Path)
    args=p.parse_args()
    render(args.round.resolve(),args.proof.resolve(),(args.out or ROOT/"runs"/("m2report-"+stamp())).resolve())
