"""Read-only comparison of terminal outcomes and our own SK event streams.

Matching these events does not assert equal world states for different modules.
Use m3_verify --proof for byte-for-byte event and state reproduction of one guest.
"""
from argparse import ArgumentParser
from hashlib import sha256
import json
from pathlib import Path

from . import m3, m3_study
from .verify import player_events,read
from .workspace import ROOT,require,save


def fingerprint(events):
    return sha256(json.dumps(events,separators=(",",":"),ensure_ascii=False).encode("utf8")).hexdigest()


def compare(left,right,keys=None):
    specs=[read(root/"m3.json") for root in (left,right)]
    if keys is None:
        require(specs[0]["schedule"]==specs[1]["schedule"],"mismatched runs need an explicit paired selection")
        keys=specs[0]["schedule"]
    require(tuple(keys)==m3.select("cases",",".join(keys)),"invalid pair ordering")
    for spec in specs:
        require(set(keys)<=set(spec["schedule"]) and "study" not in spec,"missing or unscored cases")
    details=[]
    for key in keys:
        paths=(left/key,right/key)
        rows=[read(d/"result.json") for d in paths]
        for r,s in zip(rows,specs):
            require(r["key"]==key and r["candidate"]==s["sha256"],"mixed trace identity")
        events=[list(player_events(d)) for d in paths]
        require(all(v and v[0][:2]==(1,"standard") for v in events),"no standard guest stream")
        delta=None
        if events[0]!=events[1]:
            i=next((i for i,(a,b) in enumerate(zip(*events)) if a!=b),min(map(len,events)))
            delta=dict(index=i,before=events[0][i:i+1],after=events[1][i:i+1])
        ticks=[r["ticks"] for r in rows]
        verdicts=[r["result"] for r in rows]
        details.append(dict(key=key,ticks=ticks,results=verdicts,events=list(map(len,events)),
                            digests=list(map(fingerprint,events)),first_change=delta))
    return dict(before=left.name,after=right.name,modules=[s["sha256"] for s in specs],games=len(keys),
                matching_events=sum(d["first_change"] is None for d in details),
                matching_lengths=sum(len(set(d["ticks"]))==1 for d in details),
                matching_verdicts=sum(len(set(d["results"]))==1 for d in details),evidence=details)


if __name__=="__main__":
    cli=ArgumentParser()
    cli.add_argument("before")
    cli.add_argument("after")
    cli.add_argument("--selection",nargs=2,metavar=("GROUPS","IDS"))
    cli.add_argument("--save",type=Path)
    cli.add_argument("--equal",action="store_true")
    a=cli.parse_args()
    result=compare(m3_study.locate(a.before),m3_study.locate(a.after),
                   m3.select(*a.selection) if a.selection else None)
    if a.save:
        out=a.save.resolve()
        require(out.is_relative_to(ROOT/"experiments/m3") and out.suffix==".json","unexpected output")
        save(out,result)
    print({k:v for k,v in result.items() if k!="evidence"})
    if a.equal:
        require(result["games"]==result["matching_events"]==result["matching_lengths"]==
                result["matching_verdicts"],"observable behavior differs")
