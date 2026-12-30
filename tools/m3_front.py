"""Compare a push using the player's own observations and the final verdict only.

Counts describe current on-map units, not kills. A lost sighting is not evidence
of a kill, and money is a sampled balance, not income. Missing samples are null.
"""
from collections import Counter, defaultdict
import argparse
from statistics import median

from . import m3
from .m3_study import locate, observe
from .verify import read
from .workspace import require, save, ROOT


def analyze(log):
    def first(tag):
        return next((t for t,_ in log.get(tag,())),None)
    def during(tag, start, end, column):
        if start is None:
            return []
        return [v[column] for t,v in log.get(tag,()) if start<=t<end]
    def sampled(tag, start, window, column):
        if start is None:
            return None
        return next(iter(during(tag,start,start+window,column)),None)
    push=first("assault")
    fight=next((t for t,v in log.get("ranks",()) if push is not None and t>=push and v[3]>0),None)
    at=lambda delay: None if fight is None else fight+delay
    empty=next((t for t,b in log.get("base",()) if b[0]<100 and 0<t<=7200),None)
    peak=max(during("ranks",0,7201,0),default=None)
    return dict(line=first("line"),push=push,first_fire_sample=fight,breach=first("breach"),
                low_funds=empty,oil_order=first("prospect"),sale_order=first("sale"),
                peak_rifles=peak,rifles_4500=sampled("ranks",4500,300,0),
                rifles_6000=sampled("ranks",6000,300,0),
                rifles_on_contact=sampled("ranks",fight,300,0),
                rifles_after_1200=sampled("ranks",at(1200),300,0),
                at_front=sampled("ranks",at(1200),300,4),
                rearming=sampled("ranks",fight,300,3),
                visible_rifles=sampled("spotted",fight,300,0),
                visible_miners=max(during("spotted",fight,at(1201),3),default=None),
                regroups=len(log.get("regroup",())))


def subset(root,group,selection):
    keys=m3.select(group,selection)
    require(set(keys)<=set(read(root/"m3.json")["schedule"]),"study absent from round")
    out=[]
    for key in keys:
        folder=root/key
        result=read(folder/"result.json")
        require(result["key"]==key,"wrong game")
        out.append(dict(key=key,verdict=result["result"],ticks=result["ticks"],**analyze(observe(folder))))
    return out


def stats(rows):
    result={"n":len(rows),"verdicts":dict(Counter(r["verdict"] for r in rows))}
    if not rows:
        return result
    for col in rows[0]:
        if col in ("key","verdict"):
            continue
        values=[v[col] for v in rows if v[col] is not None]
        result[col]=dict(n=len(values),median=median(values) if values else None)
    return result


def paired(before,after):
    require([v["key"] for v in before]==[v["key"] for v in after],"unpaired rows")
    delta=defaultdict(list)
    for a,b in zip(before,after):
        won=a["verdict"]=="win"
        win=b["verdict"]=="win"
        if won!=win:
            delta["gain" if win else "regression"].append(a["key"])
    return dict(delta)


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("group")
    cli.add_argument("selection")
    cli.add_argument("rounds",nargs="+")
    cli.add_argument("--save",type=str)
    args=cli.parse_args()
    results=[]
    for name in args.rounds:
        root=locate(name)
        rows=subset(root,args.group,args.selection)
        report=dict(batch=root.name,rows=rows,all=stats(rows),
                    wins=stats([r for r in rows if r["verdict"]=="win"]),
                    losses=stats([r for r in rows if r["verdict"]=="loss"]))
        if results:
            report["paired_against_first"]=paired(results[0]["rows"],rows)
        results.append(report)
        print(name,report["all"]["verdicts"],report.get("paired_against_first",""))
        for group in ("all","wins","losses"):
            v=report[group]
            cols=["line","push","first_fire_sample","rifles_on_contact","rifles_after_1200","low_funds","breach"]
            print(group,*(f'{k}={v[k]["median"]}({v[k]["n"]})' for k in cols if k in v))
    if args.save:
        require(args.save.isascii() and args.save.replace("-","").isalnum(),"invalid report name")
        path=ROOT/"experiments/m3/analysis"
        path.mkdir(exist_ok=True)
        save(path/(args.save+".json"),dict(group=args.group,selection=args.selection,rounds=results))
