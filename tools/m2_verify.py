"""Re-audit a development round independently; optionally replay all frozen slots."""
import argparse
from pathlib import Path
import shutil

from . import arena, develop, wasm
from .workspace import (ROOT, INPUT, SOURCES, CONFIG, CANDIDATE, SIM, SKY, check, digest,
                        require, save, verify_retail, schedule)
from .verify import read, verify_single, replay, player_events


def validate_guest(log):
    text=log.read_text("utf8",errors="replace")
    require("1 passed; 0 failed" in text and all(f"scarlet variant {n}:" in text for n in range(4)),
            "missing actual module invariance test")


def audit_round(root, full=False):
    spec = read(root/"m2.json")
    ids = develop.select(spec["selection"])
    require(tuple(spec["schedule"]) == ids, "schedule mismatch")
    module = root/CANDIDATE.name
    sha = spec["sha256"]
    check(module,sha)
    require(wasm.inspect(module)==spec["module"],"unapproved import or memory")
    validate_guest(root/"paired-test.txt")
    check(develop.FROZEN,spec["profile"])
    inputs = read(root/"environment.json")
    require(inputs["inputs"]==INPUT and inputs["sources"]==SOURCES and
            inputs["sdk"]==SOURCES["sdk"]["commit"] and inputs["engine"]==SOURCES["engine"]["commit"],
            "revision mismatch")
    require(inputs["files"][str(SIM.relative_to(ROOT))]==spec["bench"], "binary drift")
    require(inputs["files"][str(SKY.relative_to(ROOT))]==INPUT["skylyn_bot_sha256"], "wrong opponent")
    require(inputs["options"]==arena.audit.PROFILE,"wrong settings")
    require(not any(p.name.isdigit() and int(p.name) not in ids for p in root.iterdir()),"foreign result")
    for key,hash_ in inputs["source_files"].items():
        check(root/"source"/Path(key).relative_to("bot"),hash_)
    calculated=[]
    for n in ids:
        folder=root/f"{n:03}"
        row=verify_single(folder,n,sha,spec["bench"],"m2",develop.pinned_path(sha))
        require(read(folder/"config.json")["module"] == spec["module"],"mixed Wasm audit")
        calculated.append(row)
    require(calculated==read(root/"results.json"),"altered result")
    summary=develop.standings(calculated)
    require(read(root/"score.json")==summary,"incorrect tally")
    if full:
        require(ids==develop.ALL and summary["healthy"] and summary["threshold"], "M2 gate not met")
    return calculated,summary


def reproduce(source,jobs):
    # The scored directory is immutable. Every replay writes a new sibling.
    verify_retail()
    with develop.profiles():
        rows, summary=audit_round(source,full=True)
        spec=read(source/"m2.json")
        check(SIM,spec["bench"])
        dest=arena.new_run("m2-proof",source/"source")
        print(dest,flush=True)
        shutil.copyfile(source/CANDIDATE.name,dest/CANDIDATE.name)
        bot=develop.pin(dest/CANDIDATE.name)
        arena.paired_check(dest)
        save(dest/"origin.json",dict(root=source.name,spec=spec,results=digest(source/"results.json")))
        def run_one(row):
            i=row["id"]
            fresh=develop.match(dest,i,bot,spec,repeat=True,replay=True)
            return same_result(row,fresh,dest/f"repeat-{i:03}",source/f"{i:03}")
        checks=arena.parallel(run_one,rows,jobs)
        save(dest/"verified.json",dict(sha256=spec["sha256"],checks=checks,score=summary))
        print("Verified replay frames",sum(c["ticks"] for c in checks),flush=True)
        return dest


def same_result(row, fresh, folder, original):
    require(list(player_events(original)) == list(player_events(folder)), "guest event divergence")
    require((original/"frames.txt").read_bytes() == (folder/"frames.txt").read_bytes(),
            "per-step state and network checksum divergence")
    base = read(original/"cmd.json")
    require("--ticks" in base and base[-2:] == ["--frame-hashes","frames.txt"],
            "absent limit")
    expected = base[:-2]
    expected[expected.index("--ticks")+1] = str(row["ticks"])
    expected += ["--record-skirmish-replay","match.json","--verify-recording"]
    require(read(folder/"replay/cmd.json") == expected, "noncanonical replay command")
    for k in ("id","candidate","opening","end","final","ticks","frames","result","bots"):
        require(fresh[k]==row[k],f"{folder.name} divergent {k}")
    cert=replay(folder,row)
    return dict(id=row["id"],ticks=row["ticks"],state=row["final"],frames=row["frames"],replay=cert["sha256"])


def verify(root, proof=None, full=False):
    with develop.profiles():
        rows, summary = audit_round(root,full or proof is not None)
        if proof:
            spec=read(root/"m2.json")
            sha=spec["sha256"]
            check(proof/CANDIDATE.name,sha)
            validate_guest(proof/"paired-test.txt")
            origin=read(proof/"origin.json")
            require(origin["root"]==root.name and origin["spec"]==spec,"wrong proof parent")
            check(root/"results.json",origin["results"])
            checks=[]
            for row in rows:
                n=row["id"]
                folder=proof/f"repeat-{n:03}"
                again=verify_single(folder,n,sha,spec["bench"],"m2_repeat",develop.pinned_path(sha))
                checks.append(same_result(row,again,folder,root/f"{n:03}"))
            require(read(proof/"verified.json")==dict(sha256=sha,checks=checks,score=summary),
                    "invalid verification certificate")
        return summary


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("run",type=Path)
    modes=p.add_mutually_exclusive_group()
    modes.add_argument("--proof",type=Path)
    modes.add_argument("--reproduce",action="store_true")
    p.add_argument("--require-pass",action="store_true")
    p.add_argument("--jobs",type=int,choices=range(1,9),default=6)
    args=p.parse_args()
    source=args.run.resolve()
    proof=reproduce(source,args.jobs) if args.reproduce else args.proof
    print(verify(source,proof,args.require_pass))
