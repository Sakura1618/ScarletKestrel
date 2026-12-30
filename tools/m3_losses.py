"""Describe the unconverted attacks in a complete round using only seat-local signals.

The referee validates the matches before this report is produced. No world
snapshot, opponent action, map layout or end-of-match unit tally is a feature.
"""
import argparse
from collections import Counter
import csv
from statistics import median

from . import m3, m3_front, m3_study, m3_verify
from .verify import read
from .workspace import ROOT, require, digest, save, schedule


def diagnostic(events):
    def first(name):
        return next((t for t,_ in events.get(name,[])),None)
    def during(tag,left,span):
        return [row for t,row in events.get(tag,()) if left<=t<left+span]
    def has_armor(v):
        return v[2]>0 or v[3]>0
    front=m3_front.analyze(events)
    push=front["push"]
    breach=front["breach"]
    if push is None:
        stage="no_push"
    elif breach is None:
        stage="no_breach"
    else:
        stage="post_breach"
    line=front["line"]
    force=next((a[0] for _,a in events.get("assault",[])),None)
    start=push or 0
    low=next((t for t,a in events.get("ranks",[]) if push is not None
              and t>=push and sum(a[:3])<=7),None)
    armor=next((t for t,a in events.get("spotted",[]) if has_armor(a) and t>=start),None)
    turned=next(iter(events.get("turned",[])),None)
    fire=front["first_fire_sample"]
    near=during("recon",line or 0,360) if line else []
    end=events.get("base",[])
    return dict(stage=stage,first_sighting=first("contact"),first_structure=first("found_base"),
                line=line,observed_rifle_peak=max((r[0] for r in near),default=None),
                first_push=push,push_size=force,
                first_rearm_sample=fire,rifles_at_rearm=front["rifles_on_contact"],
                rifles_1200_later=front["rifles_after_1200"],
                first_low_cash=front["low_funds"],first_armor_or_miner_sample=armor,
                first_low_ranks=low,first_breach=breach,first_regroup=first("regroup"),
                regroups=front["regroups"],yard_sale=front["sale_order"],oil_request=front["oil_order"],
                flank=first("flank"),arc=first("arc"),
                empty_turn=bool(turned and turned[1][0]==0),retries=len(events.get("blocked",[])),
                last_base_sample=end[-1][0] if end else None,last_cash=end[-1][1][0] if end else None,
                last_miners=end[-1][1][3] if end else None)


def group(rows):
    def med(k):
        v=[r[k] for r in rows if r[k] is not None]
        return dict(n=len(v),median=median(v) if v else None)
    return dict(n=len(rows),stages=dict(Counter(r["stage"] for r in rows)),
                results=dict(Counter(r["outcome"] for r in rows)),
                low_ranks=sum(r["first_low_ranks"] is not None for r in rows),
                regrouped=sum(r["regroups"]>0 for r in rows),
                empty_turn=sum(r["empty_turn"] for r in rows),
                attacks=med("first_push"),rifles_at_rearm=med("rifles_at_rearm"),
                rifles_1200_later=med("rifles_1200_later"),low_cash=med("first_low_cash"))


def build(root,tag):
    require(tag.isascii() and tag.replace("-","").isalnum(),"invalid diagnostics name")
    summary=m3_verify.verify(root,full=True)
    rows=[]
    for row in read(root/"results.json"):
        key=row["key"]
        pair,index=m3.decode(key)
        slot,board=schedule(index)
        rows.append(dict(key=key,pair=pair,opponent=slot["opponent"],map_id=board["id"],
                         start=slot["candidate_start"],seed=slot["seed"],
                         outcome=row["result"],ticks=row["ticks"],**diagnostic(m3_study.observe(root/key))))
    fail=[r for r in rows if r["outcome"]!="win"]
    require(len(rows)==864 and len(fail)==len(rows)-summary["wins"],"unbalanced diagnostics")
    report=dict(batch=root.name,results=digest(root/"results.json"),failures=group(fail),by_opponent={})
    for target in ("vera","skylyn"):
        subset=[r for r in rows if r["opponent"]==target]
        report["by_opponent"][target]=dict(
            wins=group([r for r in subset if r["outcome"]=="win"]),
            unconverted={k:group([r for r in subset if r["outcome"]!="win" and r["pair"]==k])
                         for k in m3.PAIRS})
    folder=ROOT/"experiments/m3/analysis"
    folder.mkdir(parents=True,exist_ok=True)
    table=folder/(tag+".csv")
    record=folder/(tag+".json")
    require(not table.exists() and not record.exists(),"diagnostics already exist")
    with table.open("x",encoding="utf-8-sig",newline="") as f:
        writer=csv.DictWriter(f,fieldnames=list(rows[0]),lineterminator="\n")
        writer.writeheader()
        writer.writerows(fail)
    report["csv"]=digest(table)
    save(record,report)
    print(root.name,report["failures"])
    return report


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("round")
    cli.add_argument("tag")
    opts=cli.parse_args()
    build(m3_study.locate(opts.round),opts.tag)
