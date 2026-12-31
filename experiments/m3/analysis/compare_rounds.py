"""Compare exported development scores. Never imported into the bot or the referee.

From the project root, run python -m experiments.m3.analysis.compare_rounds
c138 report delta-final. The two summaries must identify a baseline and its
direct successor. All timing comparisons use the same fixture on both sides.
"""
import argparse
from collections import defaultdict
import csv
import json
from pathlib import Path
import re
from statistics import median

from tools import m3
from tools.workspace import digest, require, save, schedule

OUT=Path(__file__).resolve().parent


def matrix(label):
    require(re.fullmatch("[a-z][a-z0-9-]+",label),"not an experiment name")
    root=OUT.parent/label
    require(root.resolve().parent==OUT.parent,"not a local report")
    meta=json.loads((root/"summary.json").read_bytes())
    path=root/"matches.csv"
    with path.open(encoding="utf-8-sig",newline="") as fp:
        rows=list(csv.DictReader(fp))
    require(meta["healthy"] and tuple(r["key"] for r in rows)==m3.FULL,"need one complete healthy matrix")
    for r in rows:
        group,n=m3.decode(r["key"])
        pos,board=schedule(n)
        require(r["pair"]==group and int(r["id"])==n and int(r["seed"])==pos["seed"]
                and int(r["start"])==pos["candidate_start"] and int(r["map_id"])==board["id"]
                and r["opponent"]==pos["opponent"],"fixture identity drift")
        require(0<int(r["ticks"])<=40000 and r["result"] in ("win","draw","loss","timeout"),
                "unknown outcome")
        require(r["policy"]=="StandardPlayer" and r["mask"]=="15" and int(r["guard"])==int(r["ticks"])+1
                and all(r[key]=="False" for key in ("aid","dropout","opponent_stop")),"bad admission")
    total=meta["stats"]["total"]
    require(total["wins"]==sum(r["result"]=="win" for r in rows) and
            total["ticks"]==sum(int(r["ticks"]) for r in rows),"report totals differ")
    return meta,rows,digest(path)


def compare(a,b):
    require(a["key"]==b["key"] and a["result"]==b["prior"] and a["ticks"]==b["prior_ticks"],
            "embedded comparison differs from the named baseline")
    then,now=a["result"]=="win",b["result"]=="win"
    ticks=int(b["ticks"])
    return dict(key=b["key"],opponent=b["opponent"],pair=b["pair"],board=int(b["map_id"]),
                start=int(b["start"]),seed=int(b["seed"]),previous=a["result"],result=b["result"],
                prior_ticks=int(a["ticks"]),ticks=ticks,first_attack=int(b["assault"]) if b["assault"] else None,
                regroups=int(b["regroup"]),won=now,retained=then and now,gained=now and not then,
                lost=then and not now,margin=40000-ticks if now else None)


def stats(rows):
    paired=defaultdict(dict)
    for item in rows:
        key=tuple(item[x] for x in ("opponent","pair","board","seed"))
        starts=paired[key]
        require(item["start"] not in starts,"repeated start")
        starts[item["start"]]=item["won"]
    require(all(set(v)=={0,1} for v in paired.values()),"incomplete pairs")
    delta=[v["ticks"]-v["prior_ticks"] for v in rows if v["retained"]]
    wins=sorted((v for v in rows if v["won"]),key=lambda v:v["ticks"])
    times=[v["ticks"] for v in wins]
    return dict(games=len(rows),wins=len(wins),pairs=len(paired),double_wins=sum(all(v.values()) for v in paired.values()),
                previous_wins=sum(v["previous"]=="win" for v in rows),
                gained=[v["key"] for v in rows if v["gained"]],lost=[v["key"] for v in rows if v["lost"]],
                common_wins=len(delta),faster=sum(t<0 for t in delta),slower=sum(t>0 for t in delta),
                identical_length=delta.count(0),common_win_ticks_delta=sum(delta),
                median_win_ticks=median(times) if times else None,
                p90_win_ticks=times[(len(times)*9-1)//10] if times else None,
                latest_win=wins[-1]["key"] if wins else None,latest_win_ticks=max(times,default=None),
                wins_ge_30000=sum(t>=30000 for t in times),wins_ge_36000=sum(t>=36000 for t in times),
                wins_after_regroup=sum(bool(v["regroups"]) for v in wins))


def build(before,after,stem):
    require(re.fullmatch("[a-z][a-z0-9-]+",stem),"use a new simple name")
    a,left,previous=matrix(before)
    b,right,current=matrix(after)
    require(b["base"]==a["source"],"wrong reference round")
    rows=[compare(x,y) for x,y in zip(left,right,strict=True)]
    groups={op:{pair:stats([r for r in rows if r["opponent"]==op and r["pair"]==pair])
                for pair in m3.PAIRS} for op in ("vera","skylyn")}
    by_opponent={op:stats([r for r in rows if r["opponent"]==op]) for op in groups}
    watch=[r for r in rows if r["gained"] or r["lost"] or not r["won"] or r["ticks"]>=30000]
    watch.sort(key=lambda v:(v["won"],-v["ticks"],v["key"]))
    index=OUT/(stem+".json")
    table=OUT/(stem+".csv")
    require(not table.exists() and not index.exists(),"comparison already exists")
    with table.open("x",encoding="utf-8-sig",newline="") as fp:
        writer=csv.DictWriter(fp,fieldnames=list(rows[0]),lineterminator="\n")
        writer.writeheader()
        writer.writerows(watch)
    info=dict(before=a["source"],after=b["source"],prior_table=previous,current_table=current,
              watchlist=digest(table),watch_rows=len(watch),all_games=stats(rows),
              by_opponent=by_opponent,by_pair=groups)
    save(index,info)
    print(info["all_games"])


if __name__=="__main__":
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument("baseline")
    cli.add_argument("successor")
    cli.add_argument("output")
    opts=cli.parse_args()
    build(opts.baseline,opts.successor,opts.output)
