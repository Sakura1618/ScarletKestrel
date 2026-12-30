"""Decode optional own-seat snapshots. No access to referee or replay data."""
import argparse
from collections import Counter
from math import dist
from pathlib import Path
from .verify import player_events
from .workspace import schedule

def samples(run, number):
    schedule(number)
    data = {}
    for tick, event, values in player_events(run / f"{number:03}"):
        if event == "trace":
            data[tick] = {"home": values[:2], "goal": values[2:4], "aim": values[4:],
                          "own": [], "seen": []}
        elif event in ("own", "seen") and tick in data:
            for v in values:
                k, mode = divmod(v // 1000000, 100)
                data[tick][event].append((k, mode, divmod(v % 1000000, 1000)))
    return data

def explain(s, detail=False):
    seen = s["seen"]
    units = [(k,m,p) for k,m,p in s["own"] if k in (8,9,10) and (k!=10 or not any(
             x[0] in (8,9) for x in s["own"]))]
    at = s["aim"]
    pts = [p for _,_,p in units]
    r = sorted(round(dist(p,at),1) for p in pts)
    near = [min((dist(p,x[2]) for x in seen),default=999) for p in pts]
    grouped = max((sum(dist(p,q)<=5 for q in pts) for p in pts),default=0)
    count = Counter(m for k,m,_ in units)
    strengths = Counter(k for k,_,_ in seen)
    print(f"aim {str(at):10} live {len(pts):2} blob5 {grouped:2} range {str([r[0],r[len(r)//2],r[-1]] if r else []):20}",
          f"in5 {sum(v<=5 for v in near):2} in7 {sum(v<=7 for v in near):2}",
          f"missions {str(dict(count)):25} visible {dict(strengths)}")
    if detail:
        for name,items in (("own",units), ("seen",seen)):
            print(" ",name," ".join(f"{k}/{m}@{p[0]},{p[1]}" for k,m,p in items))

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("run",type=Path)
    p.add_argument("ids",type=int,nargs="+")
    p.add_argument("--from-tick",type=int,default=2100)
    p.add_argument("--to-tick",type=int,default=5200)
    p.add_argument("--every",type=int,default=1)
    p.add_argument("--detail",action="store_true")
    a=p.parse_args()
    for n in a.ids:
        print(n)
        entries = [(t,s) for t,s in samples(a.run,n).items() if a.from_tick<=t<=a.to_tick]
        for t,s in entries[::a.every]:
            print(f"{t:5} ",end="")
            explain(s,a.detail)
