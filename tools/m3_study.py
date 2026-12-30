"""Offline features restricted to the player's SK stream and the terminal verdict.

No observer statistics, snapshots, frame hashes or opponent logs enter a study.
Choice of cases is a test-set filter, never exported to the Wasm.
"""
from collections import Counter, defaultdict
from pathlib import Path
import argparse
from statistics import median

from . import m3
from .verify import read, player_events
from .workspace import ROOT, schedule, require


def locate(label):
    root = Path(label)
    if root.is_dir():
        return root.resolve()
    found = [p for p in (ROOT/"runs").glob("m3-"+label+"-*") if (p/"m3.json").exists()]
    require(len(found)==1, f"Expected one run for {label}, found {len(found)}")
    return found[0]


def observe(folder):
    by_tag = defaultdict(list)
    for step, tag, args in player_events(folder):
        by_tag[tag].append((step,args))
    return by_tag


def sample(folder):
    row = read(folder/"result.json")
    pair,n = m3.decode(folder.name)
    slot,board = schedule(n)
    require(row["key"]==folder.name, "fixture mismatch")
    obs = observe(folder)
    def first(name):
        return obs[name][0][0] if obs[name] else None
    def value(name, i=0):
        return obs[name][0][1][i] if obs[name] else None
    def base(i,want):
        return next((t for t,a in obs["base"] if a[i]>=want),None)
    def high(name,index):
        return max((v[index] for _,v in obs[name]),default=0)
    return dict(key=folder.name,pair=pair,n=n,op=slot["opponent"],board=board["file"],
                start=slot["candidate_start"],seed=slot["seed"],outcome=row["result"],ticks=row["ticks"],
                first_scout=first("scout"),visual=first("scout_visual"),contact=first("contact"),
                sight=first("found_base"),line=first("line"),assault=first("assault"),size=value("assault"),
                regroup=len(obs["regroup"]),breach=first("breach"),flank=first("flank"),hold=first("intercept"),
                two_miners=base(3,2),factory=base(4,1),tank=base(5,1),armor=high("base",5),
                idle=high("counters",1),refused=high("counters",2),block=len(obs["blocked"]),
                early_foot=high("recon",0),early_scout=high("recon",1),early_tanks=high("recon",4),
                early_untyped=high("recon",5))


def collect(root):
    spec = read(root/"m3.json")
    return [sample(root/key) for key in spec["schedule"] if (root/key/"result.json").exists()]


def compare(previous, after):
    common = {a["key"]:a for a in previous}
    wins, losses = [], []
    for b in after:
        a = common.get(b["key"])
        require(a is not None and all(b[k]==a[k] for k in ("pair","op","start","board","seed")),
                "not a paired comparison")
        if b["outcome"]=="win" and a["outcome"]!="win":
            wins.append(b["key"])
        elif b["outcome"]!="win" and a["outcome"]=="win":
            losses.append(b["key"])
    return dict(gains=wins,regressions=losses)


def describe(rows, detail=False):
    split = defaultdict(list)
    for r in rows:
        split[r["pair"],r["op"]].append(r)
    for k,data in sorted(split.items()):
        losses = [v for v in data if v["outcome"]!="win"]
        def mid(col):
            vals = [v[col] for v in data if v[col] is not None]
            return median(vals) if vals else None
        print(*k,dict(Counter(v["outcome"] for v in data)),"median",mid("ticks"),"attack",mid("assault"),
              "line",sum(v["line"] is not None for v in data),"regroup",mid("regroup"),
              "rejected",sum(v["refused"] for v in data), "blocked",sum(v["block"] for v in data))
        if detail:
            for v in losses:
                print(" ",v["key"],v["outcome"]," ".join(f"{n}={v[n]}" for n in
                    ("ticks","sight","line","early_foot","early_scout","size","assault","breach","regroup","armor")))


if __name__=="__main__":
    p = argparse.ArgumentParser()
    p.add_argument("trial")
    p.add_argument("--against")
    p.add_argument("--detail",action="store_true")
    a = p.parse_args()
    rows = collect(locate(a.trial))
    describe(rows,a.detail)
    if a.against:
        print(compare(collect(locate(a.against)),rows))

