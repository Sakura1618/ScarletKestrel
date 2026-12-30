"""Both positions, both opponents and all nine factions, short permission probes only."""
import argparse
from pathlib import Path
from . import arena, audit, develop, m3
from .verify import read
from .workspace import BOTS, SIM, digest, check, save, schedule, require

PROBE = BOTS/"Probe.wasm"
FIXTURES = tuple(f"{p}-{n}" for p in m3.PAIRS for n in (13,14,19,20))


def validate(root):
    checks = []
    check(SIM,m3.BENCH)
    check(develop.FROZEN,m3.PROFILE)
    with develop.profiles():
        for key in FIXTURES:
            folder = root/key
            pair, index = key.split("-")
            n = int(index)
            s,b = schedule(n)
            cfg = dict(kind="probe",id=n,candidate=PROBE.name,sha256=digest(PROBE),ticks=60,
                       sim=m3.BENCH,map=b,match=s)
            cmd = arena.command(n,PROBE,60)
            j = cmd.index("--country")
            cmd[j:j+2] = ["--countries",",".join(m3.CLI[side] for side in pair)]
            require(read(folder/"cmd.json")==cmd+["--frame-hashes","frames.txt"]
                    and read(folder/"exit.json")=={"returncode":0}, "wrong probe command")
            result = audit.review(folder,cfg,countries=m3.countries(pair))
            require(result["result"]=="timeout", "failed seat preflight")
            log = (folder/"stdout.txt").read_text("utf8")
            require(all(f"Probe.wasm (seat 2): probe {k} OK" in log for k in ("visibility","writes","foreign")),
                    "missing negative test")
            checks.append(dict(pair=pair,id=n,sha256=result["stdout_sha256"],frames=result["frames"],
                               samples=result["bots"]["1"]["guard"]["samples"]))
    return dict(registry=m3.SIDES,engine=m3.BENCH,probe=digest(PROBE),checks=checks)


def run():
    with develop.profiles():
        root = arena.new_run("m3-admission")
        def case(key):
            pair, index = key.split("-")
            cmd = arena.command(int(index),PROBE,60)
            j = cmd.index("--country")
            cmd[j:j+2] = ["--countries",",".join(m3.CLI[side] for side in pair)]
            arena.invoke(root/key,cmd+["--frame-hashes","frames.txt"])
        arena.parallel(case,FIXTURES,6)
    return root


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("evidence",nargs="?",type=Path)
    a = p.parse_args()
    root = a.evidence or run()
    evidence = validate(root)
    if not (root/"verified.json").exists():
        save(root/"verified.json",evidence)
    else:
        require(read(root/"verified.json")["checks"]==evidence["checks"], "changed admission")
    print(root, len(evidence["checks"]), "admitted")
