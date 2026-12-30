"""Independent readback of M3 scores, counterparts and per-step recorded states."""
import argparse
from pathlib import Path
import shutil

from . import arena, audit, develop, m3, m2_verify, wasm
from .verify import read, replay, player_events
from .workspace import (ROOT, SIM, SKY, INPUT, SOURCES, CANDIDATE, DATA,
                        check, require, digest, schedule, verify_retail, save)


def canonical(key, sha):
    # Reconstruct the command from the sealed development registry, never from the run.
    pair, n = m3.decode(key)
    slot, board = schedule(n)
    actor = develop.pinned_path(sha)
    names = dict(A="America",S="Russia",Y="Yuri")
    flags = ["--country","America"] if pair=="AA" else ["--countries",",".join(names[k] for k in pair)]
    return [str(SIM), "--scenario", "skirmish", "--map", board["file"], "--ra2-dir", str(DATA),
            "--computers","2","--watchers","1","--difficulty","vera", *flags,
            "--seed",str(slot["seed"]), "--sk-first",str(slot["candidate_start"]),
            "--threads","2","--ticks","40000","--bot","1="+str(actor),"--standard-bot","1",
            *(["--bot","2="+str(actor.with_name(SKY.name))] if slot["opponent"]=="skylyn" else []),
            "--frame-hashes","frames.txt"]


def verify_one(folder, key, spec, repeat=False):
    pair, n = m3.decode(key)
    cfg = read(folder/"config.json")
    require(cfg==m3.config(key,spec,repeat), "wrong config "+key)
    require(read(folder/"cmd.json")==canonical(key,spec["sha256"]), "command drift "+key)
    require(read(folder/"exit.json")=={"returncode":0} and not (folder/"error.json").exists(),
            "failed simulation "+key)
    row = dict(audit.review(folder,cfg,countries=m3.countries(pair)),key=key)
    require(row==read(folder/"result.json") and row["id"]==n, "score mismatch "+key)
    return row


def check_environment(root, spec, source):
    check(root/CANDIDATE.name,spec["sha256"])
    check(develop.FROZEN,m3.PROFILE)
    require(spec["bench"]==m3.BENCH and spec["profile"]==m3.PROFILE, "changed protocol")
    require(wasm.inspect(root/CANDIDATE.name)==spec["module"],"invalid imports or memory")
    m2_verify.validate_guest(root/"paired-test.txt")
    env = read(root/"environment.json")
    require(env["inputs"]==INPUT and env["sources"]==SOURCES and env["options"]==audit.PROFILE
            and env["engine"]==SOURCES["engine"]["commit"] and env["sdk"]==SOURCES["sdk"]["commit"],
            "unapproved environment")
    require(env["files"][str(SIM.relative_to(ROOT))]==m3.BENCH
            and env["files"][str(SKY.relative_to(ROOT))]==INPUT["skylyn_bot_sha256"], "platform drift")
    files = [source/k for k in ("Cargo.lock","Cargo.toml",".cargo/config.toml")] + list((source/"src").rglob("*.rs"))
    require(env["source_files"]=={str(Path("bot")/p.relative_to(source)):digest(p) for p in files},
            "source snapshot differs")
    if (root/"runner").is_dir():
        for k, sha in env["files"].items():
            if Path(k).parent==Path("tools"):
                check(root/"runner"/Path(k).name, sha)
    return env


def audit_round(root, full=False):
    spec = read(root/"m3.json")
    keys = m3.select(spec["groups"],spec["selection"])
    require(keys==tuple(spec["schedule"]), "schedule drift")
    env = check_environment(root,spec,root/"source")
    folders = {p.name for p in root.iterdir() if p.is_dir()} - {"source","runner"}
    require(folders==set(keys) and (root/"runner").is_dir(), "unregistered or missing fixtures")
    rows = [verify_one(root/key,key,spec) for key in keys]
    require(read(root/"results.json")==rows, "aggregate differs")
    summary = m3.standings(rows)
    require(summary==read(root/"score.json"), "wrong standings")
    if full:
        require(summary["full"] and summary["healthy"] and summary["mirror_wins"]==96,
                "incomplete, unhealthy or American mirror regression")
        require(env["dirty"]=="", "score on uncommitted changes")
        require(all(not r["bots"]["1"]["aided"] for r in rows), "aid detected")
    return rows, summary


def compare(root, proof, row, again):
    key = row["key"]
    folder = proof/("repeat-"+key)
    require(list(player_events(root/key))==list(player_events(folder)), "player event divergence "+key)
    require((root/key/"frames.txt").read_bytes()==(folder/"frames.txt").read_bytes(),
            "per-frame hash divergence "+key)
    for field in ("key","id","candidate","opening","end","final","ticks","frames","result","bots"):
        require(again[field]==row[field], f"{key} divergent {field}")
    cmd = canonical(key,row["candidate"])[:-2]
    cmd[cmd.index("--ticks")+1] = str(row["ticks"])
    require(read(folder/"replay/cmd.json")==cmd+["--record-skirmish-replay","match.json","--verify-recording"],
            "wrong recording arguments")
    cert = replay(folder,row,countries=m3.countries(key[:2]))
    return dict(key=key,ticks=row["ticks"],state=row["final"],frames=row["frames"],replay=cert["sha256"])


def reproduce(root, jobs, partial=False):
    verify_retail()
    check(SIM,m3.BENCH)
    with develop.profiles():
        rows, summary = audit_round(root,full=not partial)
        spec = read(root/"m3.json")
        dest = arena.new_run("m3-proof",root/"source")
        print(dest,flush=True)
        shutil.copyfile(root/CANDIDATE.name,dest/CANDIDATE.name)
        shutil.copytree(ROOT/"tools",dest/"runner",ignore=shutil.ignore_patterns("__pycache__","*.html"))
        bot = develop.pin(dest/CANDIDATE.name)
        arena.paired_check(dest)
        save(dest/"origin.json",dict(root=root.name,spec=spec,results=digest(root/"results.json")))
        def repeat(row):
            fresh = m3.play(dest,row["key"],bot,spec,repeat=True,record=True)
            return compare(root,dest,row,fresh)
        checks = arena.parallel(repeat,rows,jobs)
        save(dest/"verified.json",dict(sha256=spec["sha256"],checks=checks,score=summary))
        return dest


def verify(root, proof=None, full=False):
    with develop.profiles():
        rows, summary = audit_round(root,full)
        if proof:
            spec = read(root/"m3.json")
            check_environment(proof,spec,root/"source")
            require(read(proof/"origin.json")==dict(root=root.name,spec=spec,results=digest(root/"results.json")),
                    "wrong proof source")
            checks = []
            for row in rows:
                key = row["key"]
                again = verify_one(proof/("repeat-"+key),key,spec,True)
                checks.append(compare(root,proof,row,again))
            require(read(proof/"verified.json")==dict(sha256=spec["sha256"],checks=checks,score=summary),
                    "proof summary drift")
        return summary


if __name__=="__main__":
    p = argparse.ArgumentParser()
    p.add_argument("round",type=Path)
    modes = p.add_mutually_exclusive_group()
    modes.add_argument("--proof",type=Path)
    modes.add_argument("--reproduce",action="store_true")
    p.add_argument("--full",action="store_true",help="require a frozen 864-match score and 96 mirror wins")
    p.add_argument("--jobs",type=int,choices=range(1,9),default=7)
    a = p.parse_args()
    root = a.round.resolve()
    proof = reproduce(root,a.jobs,partial=not a.full) if a.reproduce else a.proof
    print(verify(root,proof,a.full))
