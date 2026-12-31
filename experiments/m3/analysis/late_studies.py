"""Audit paired late-game experiments without using world state for optimization."""
import argparse
import csv
import json
from collections import Counter
from pathlib import Path

from tools import m3, m3_race
from tools.m3_study import locate, observe
from tools.verify import read
from tools.workspace import ROOT, require, digest, CANDIDATE

HERE=Path(__file__).resolve().parent
SEARCH=HERE.parent/"search"
STUDIES=("c157-rejoin","c158-escort","c159-extension","c161-capacity")


def trial(label,recipe,stage,entry,baseline):
    spec=recipe["stages"][stage-1]
    folder=ROOT/"runs"/entry["run"]
    identity=read(folder/"m3.json")
    keys=m3.select(recipe["groups"],spec["selection"])
    params={**recipe["base"],**recipe["variants"][entry["index"]]}
    require(entry["params"]==params==identity["parameters"]["settings"],"parameter drift")
    require(identity["parameters"]["stage"]==stage and tuple(identity["schedule"])==keys,"wrong stage")
    require(entry["sha"]==identity["sha256"]==digest(folder/CANDIDATE.name),"mixed binary")
    games=read(folder/"results.json")
    require([r["key"] for r in games]==list(keys) and all(r["candidate"]==entry["sha"] for r in games),
            "not the same fixtures")
    require(list(m3_race.rank(games))==entry["score"],"ranking drift")
    counts=Counter(r["result"] for r in games)
    score=m3.standings(games)
    require(read(folder/"score.json")==score,"result summary drift")
    observed=Counter()
    for key in keys:
        log=observe(folder/key)
        for tag in ("fresh_escort","extension","extension_cancel"):
            observed[tag]+=bool(log.get(tag))
    require(all(baseline[key]["result"]=="win" for key in keys),"baseline is not unbeaten")
    won=[r for r in games if r["result"]=="win"]
    diff={r["key"]:r["ticks"]-baseline[r["key"]]["ticks"] for r in won}
    clean=score["healthy"] and len(won)==len(keys)
    return dict(study=label,stage=stage,variant=entry["index"]+1,games=len(keys),wins=len(won),
                failures=counts["opponent_failure"],timeouts=counts["timeout"],healthy=score["healthy"],
                unbeaten_here=clean,unbeaten_to_date=clean and entry["prior_perfect"],
                wins_ge_30000=sum(r["ticks"]>=30000 for r in won),
                wins_ge_36000=sum(r["ticks"]>=36000 for r in won),
                slowest_win=max((r["ticks"] for r in won),default=None),
                faster=sum(d<0 for d in diff.values()),slower=sum(d>0 for d in diff.values()),
                elapsed_change_on_common_wins=sum(diff.values()),**dict(observed),
                nonwins=" ".join(r["key"]+"="+r["result"] for r in games if r["result"]!="win"),
                parameters=json.dumps(params,sort_keys=True),run=folder.name,sha256=entry["sha"])


def compare(label):
    require(label in STUDIES,"unregistered experiment")
    files=list((SEARCH/"results").glob("m3-"+label+"-*.json"))
    require(len(files)==1,"finish the study before summarizing")
    race=read(files[0])
    design=read(SEARCH/(label+".json"))
    patch=SEARCH/(label.split("-")[0]+"-strategy.patch")
    require(race["design"]==design and design["strategy_patch"]==digest(patch),"study inputs changed")
    baseline={r["key"]:r for r in read(locate("c156-matrix")/"results.json")}
    out=[]
    advance=list(range(len(design["variants"])))
    for stage,phase in enumerate(race["history"],1):
        table=phase["table"]
        require(sorted(row["index"] for row in table)==sorted(advance),"unexpected entrant")
        ranked=[trial(label,design,stage,row,baseline) for row in table]
        count=design["stages"][stage-1]["advance"]
        advance=[r["variant"]-1 for r in ranked if r["healthy"]][:count]
        require(advance==phase["advance"],"stage advancement drift")
        out.extend(ranked)
    return out


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("study",choices=STUDIES)
    args=cli.parse_args()
    rows=compare(args.study)
    with (HERE/(args.study+".csv")).open("x",encoding="utf-8-sig",newline="") as fp:
        writer=csv.DictWriter(fp,fieldnames=list(rows[0]),lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    print(len(rows),"trials checked",sum(r["games"] for r in rows),"games")
