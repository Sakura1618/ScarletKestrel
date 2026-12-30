"""One-command local check for the frozen 0.2.1 release, independent of the mutable candidate build."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

from . import build, evidence, m2_verify, wasm
from .verify import read
from .workspace import (ROOT, LAB, CANDIDATE, SIM, SKY, check, require,
                        stamp, verify_retail)


RELEASE = ROOT / "artifacts/0.2.1"
HISTORY = ROOT / "experiments/m2plus"


def under(root, key):
    path=(root/key).resolve()
    require(path.is_relative_to(root.resolve()), f"unexpected path {key}")
    return path


def checksum(receipt):
    content={k:v for k,v in receipt.items() if k!="receipt_sha256"}
    payload=json.dumps(content,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode("utf8")
    return hashlib.sha256(payload).hexdigest()


def validate(receipt, archives=False, rebuild=False):
    require(checksum(receipt)==receipt["receipt_sha256"],"receipt content drift")
    require(receipt["version"]=="0.2.1" and receipt["condition"]=="P56","wrong release")
    module=RELEASE / CANDIDATE.name
    sha=receipt["module"]["sha256"]
    check(module,sha)
    require(receipt["module"]==dict(wasm.inspect(module),sha256=sha),"module inspection mismatch")
    for key, value in receipt["files"].items():
        check(under(ROOT,key),value)
    score=under(ROOT/"runs",receipt["score"])
    proof=under(ROOT/"runs",receipt["proof"])
    check(score/module.name,sha)
    check(score/"results.json",receipt["aggregate_sha256"])
    check(proof/"verified.json",receipt["proof_sha256"])
    check(SIM,receipt["bench_sha256"])
    check(SKY,receipt["opponent_sha256"])
    verify_retail()
    build.validate_sources()
    env=read(score/"environment.json")
    require(env["git"]==receipt["source_commit"] and env["dirty"]=="","unfrozen source")
    for key, value in env["files"].items():
        check(under(ROOT,key),value)
    for key, value in env["source_files"].items():
        check(under(ROOT,key),value)
    summary=m2_verify.verify(score,proof=proof,full=True)
    require(summary==receipt["tally"] and summary["ticks"]==receipt["frame_checks"],
            "incorrect score")
    require(summary["counts"]=={"skylyn":{"win":48},"vera":{"win":48}},
            "P56 did not reproduce its published result")
    rows=read(score/"results.json")
    for r in rows:
        require(all(not b["aided"] and not b["dropout"] for b in r["bots"].values()),
                "aid or control loss")
    if archives:
        inventory=read(HISTORY/"inventory.json")
        for pack in inventory["packages"]:
            idx=under(HISTORY/"archives",Path(pack["name"]).with_suffix(".json"))
            data=read(idx)
            require(data["sha256"]==pack["sha256"] and len(data["files"])==pack["files"],
                    "archive index drift")
            evidence.check_archive(idx,raw=True)
    if rebuild:
        out=LAB/"scratch"/("p56-rebuild-"+stamp())
        out.mkdir()
        subprocess.run(["cargo","+"+build.RUST,"build","--release","--locked","--offline",
                        "--target-dir",str(out)],cwd=ROOT/"bot",check=True)
        check(out/"wasm32-unknown-unknown/release/scarlet_kestrel.wasm",sha)
        print("Clean Cargo target matched",sha)
    print("0.2.1 / P56",summary)
    return summary


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("--archives",action="store_true")
    cli.add_argument("--rebuild",action="store_true")
    options=cli.parse_args()
    validate(read(RELEASE/"receipt.json"), **vars(options))
