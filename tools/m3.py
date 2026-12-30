"""Cross-country development schedule. The CLI never accepts custom maps or seeds."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import shutil

from . import arena, audit, develop, wasm
from .verify import read
from .workspace import (ROOT, SIM, BOTS, INPUT, SKY, CANDIDATE, check, digest,
                        require, save, schedule)

# Menu index, actual house type, unique starting MCV. All checked separately.
SIDES = {"A": (0, "Americans", "AMCV"), "S": (8, "Russians", "SMCV"), "Y": (9, "YuriCountry", "PCV")}
CLI = {"A": "America", "S": "Russia", "Y": "Yuri"}
PAIRS = tuple(a+b for a in SIDES for b in SIDES)
BENCH = "c34b438ba67e303a3e238c80b03d9b37db723f53ea39c7cd19a0c35ccbb1d162"
PROFILE = "e38943ee778aee554340e4eab89ccd35b0cf2ac0a41c125c40bd52efb191beeb"
P56 = "ae793f22cfd0ca8ac1c864aeb69877bb602313f2460704b2c8413c86b1ccd7d3"
P56_RUN = ROOT/"runs/m2-p56-final-20261230T155750798174Z"
FULL = tuple(f"{p}{n:03}" for p in PAIRS for n in develop.ALL)


def countries(pair):
    require(pair in PAIRS, "invalid countries")
    return tuple(SIDES[s] for s in pair)


def decode(key):
    require(key in FULL, "unregistered M3 fixture")
    return key[:2], int(key[2:])


def select(groups, selection):
    # Explicit subset for paired investigations, preserving different cases per pairing.
    if groups == "cases":
        keys = selection.split(",")
    else:
        pairs = {"all": PAIRS, "cross": PAIRS[1:]}.get(groups, groups.split(","))
        ids = develop.select(selection)
        keys = [f"{p}{n:03}" for p in pairs for n in ids]
    wanted = set(keys)
    require(keys and len(wanted) == len(keys) and wanted <= set(FULL), "invalid or duplicate fixtures")
    for key in keys:
        pair, i = decode(key)
        require(f"{pair}{((i-1)^1)+1:03}" in wanted, "both starts required")
    return tuple(k for k in FULL if k in wanted)


def command(pair, number, bot, ticks):
    countries(pair)
    cmd = arena.command(number, bot, ticks)
    if pair != "AA":
        k = cmd.index("--country")
        cmd[k:k+2] = ["--countries", ",".join(CLI[c] for c in pair)]
    return cmd


def config(key, spec, repeat=False):
    pair, n = decode(key)
    slot, board = schedule(n)
    a, b = countries(pair)
    return dict(id=n, key=key, kind="m3_repeat" if repeat else "m3",
                match={**slot, "candidate_country":a[1], "opponent_country":b[1]},
                map=board, ticks=40000, candidate=CANDIDATE.name, sha256=spec["sha256"],
                module=spec["module"], sim=BENCH)


def play(root, key, bot, spec, repeat=False, record=False):
    cfg = config(key, spec, repeat)
    pair, n = decode(key)
    out = root/(("repeat-" if repeat else "")+key)
    check(bot, cfg["sha256"])
    check(bot.with_name(SKY.name), INPUT["skylyn_bot_sha256"])
    def prepare(number, actor, ticks):
        return command(pair, number, actor, ticks)
    try:
        arena.invoke(out, prepare(n,bot,40000)+["--frame-hashes", "frames.txt"])
        save(out/"config.json",cfg)
        row = dict(audit.review(out,cfg,countries=countries(pair)), key=key)
        save(out/"result.json",row)
        pl = row["bots"]["1"]
        print(out.name, row["result"], row["ticks"], "p99", pl["ops_p99"], "peak", pl["ops_max"], flush=True)
        if record:
            cert = arena.record(out,cfg,row,bot,countries=countries(pair),prepare=prepare)
            save(out/"replay/verified.json",cert)
        require(not pl["aided"] and not pl["dropout"], "candidate disqualified or stopped")
        return row
    except Exception as exc:
        if out.exists() and not (out/"error.json").exists():
            save(out/"error.json",dict(config=cfg,error=str(exc)))
        raise


def standings(rows):
    require(len({r["candidate"] for r in rows}) == 1, "mixed or absent candidates")
    keys = tuple(r["key"] for r in rows)
    require(keys == select("cases",",".join(keys)), "wrong order")
    counts = {}
    for r in rows:
        p, n = decode(r["key"])
        require(n == r["id"], "wrong schedule index")
        opponent = schedule(n)[0]["opponent"]
        counts.setdefault(p,{}).setdefault(opponent,Counter())[r["result"]] += 1
    healthy = all(r["result"] in ("win","loss","timeout","draw")
                  and not r["bots"]["1"]["aided"] and not r["bots"]["1"]["dropout"]
                  and r["bots"]["1"]["ops_p99"] <= 350000 for r in rows)
    return dict(counts=counts, total=len(rows), full=keys==FULL, healthy=healthy,
                mirror_wins=sum(r["key"][:2]=="AA" and r["result"]=="win" for r in rows),
                wins=sum(r["result"]=="win" for r in rows),
                peak=max(r["bots"]["1"]["ops_max"] for r in rows),
                max_p99=max(r["bots"]["1"]["ops_p99"] for r in rows),
                ticks=sum(r["ticks"] for r in rows))


def run(label, groups, selection, change, jobs=7, source=CANDIDATE, code=ROOT/"bot", params=None):
    keys = select(groups,selection)
    require(re.fullmatch(r"[a-z][a-z0-9-]{1,48}",label) and change.strip(), "missing trial label or purpose")
    check(SIM,BENCH)
    check(develop.FROZEN,PROFILE)
    with develop.profiles():
        root = arena.new_run("m3-"+label,code)
        print(root,flush=True)
        bot = develop.pin(source)
        sha = digest(bot)
        shutil.copyfile(bot,root/CANDIDATE.name)
        spec = dict(schedule=keys,groups=groups,selection=selection,label=label,change=change,
                    sha256=sha,bench=BENCH,module=wasm.inspect(bot),profile=PROFILE,parameters=params)
        save(root/"m3.json",spec)
        shutil.copytree(code,root/"source",ignore=shutil.ignore_patterns("target"))
        shutil.copytree(ROOT/"tools",root/"runner",ignore=shutil.ignore_patterns("__pycache__","*.html"))
        arena.paired_check(root)
        rows = arena.parallel(lambda k:play(root,k,bot,spec),keys,jobs)
        check(SIM,BENCH)
        check(bot,sha)
        save(root/"results.json",rows)
        report = standings(rows)
        save(root/"score.json",report)
        print(json.dumps(report),flush=True)
        return root


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("label")
    p.add_argument("groups")
    p.add_argument("selection")
    p.add_argument("change")
    p.add_argument("--jobs",type=int,choices=range(1,9),default=7)
    a = p.parse_args()
    run(a.label,a.groups,a.selection,a.change,a.jobs)
