"""Read only the external stress-test meter, never available to the policy."""
import argparse
import re
from pathlib import Path
from .verify import read
from .workspace import check, require, save, digest, CANDIDATE

ROW=re.compile(r"M3 load ([012])/([012]) town ([01]): 12 samples peak (\d+) orders (\d+)")


def measures(log):
    rows={}
    for line in log.splitlines():
        if not line.startswith("M3 load "):
            continue
        match=ROW.fullmatch(line)
        require(match,"malformed load record")
        a,b,town,peak,orders=map(int,match.groups())
        key="ASY"[a]+"ASY"[b]+("-urban" if town else "-open")
        require(0<peak<=500000 and orders>0 and key not in rows,"incomplete or excessive load")
        rows[key]=dict(peak=peak,orders=orders)
    require(len(rows)==18,"not all nine stress pairs with two roster shapes were exercised")
    return dict(peak=max(v["peak"] for v in rows.values()),scenarios=len(rows),samples=12*len(rows),profiles=rows)


def validate(root):
    meta=read(root/"verified.json")
    check(root/CANDIDATE.name,meta["module"])
    check(root/"host.txt",meta["log_sha256"])
    data=measures((root/"host.txt").read_text("utf8",errors="replace"))
    return dict(data,root=root.name,module=meta["module"],fixture=meta["test_sha256"],
                host=meta["engine"],verified=digest(root/"verified.json"))


def compare(a,b):
    require(a["fixture"]==b["fixture"] and a["host"]==b["host"],"different load environment")
    require(all(a["profiles"][k]["orders"]==b["profiles"][k]["orders"] for k in a["profiles"]),
            "order counts differ")
    return dict(first=a,next=b,peak_delta=b["peak"]-a["peak"])


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("trial",type=Path)
    cli.add_argument("--against",type=Path)
    cli.add_argument("--save",type=Path)
    opts=cli.parse_args()
    data=validate(opts.trial)
    print(data["root"],data["peak"],"peak,",data["samples"],"stress samples")
    if opts.against:
        data=compare(validate(opts.against),data)
        print("change in peak",data["peak_delta"])
    if opts.save:
        save(opts.save,data)
