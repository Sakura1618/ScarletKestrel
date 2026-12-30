"""Bind an individual development score to complete tracked source and runner trees.

Trial sources from parameter sweeps are relocatable and archived separately.
A release requires a single tag and byte equality without path normalization.
"""
import argparse
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import re
import subprocess
import tarfile

from . import audit, develop, m3, m3_verify
from .verify import read
from .workspace import CANDIDATE, ROOT, SIM, SKY, INPUT, check, digest, require, save, schedule


def tree(ref, folders):
    require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._/-]*",ref),"unexpected revision")
    rev=subprocess.check_output(["git","rev-parse","--verify",ref+"^{commit}"],cwd=ROOT,text=True).strip()
    raw=subprocess.check_output(["git","archive","--format=tar",rev,"--",*folders],cwd=ROOT)
    manifest={}
    with tarfile.open(fileobj=BytesIO(raw)) as source:
        for entry in source:
            if entry.isdir():
                continue
            require(entry.isfile() and entry.name not in manifest,"unexpected tracked member")
            manifest[entry.name]=sha256(source.extractfile(entry).read()).hexdigest()
    require(manifest,"no tracked files")
    return rev,manifest


def snapshots(root, tag, *, proof=None, unified=False, live=False):
    score_env=read(root/"environment.json")
    spec=read(root/"m3.json")
    require(not score_env["dirty"],"uncommitted score")
    strategy,source=tree(tag,["bot"])
    runner,tracked=tree(score_env["git"],["tools","evaluation","patches","tests"])
    require(runner==score_env["git"],"invalid recorded runner revision")
    if unified:
        require(runner==strategy,"tactic and runner were not tagged together")
    scripts={k:v for k,v in tracked.items() if k.startswith("tools/") and k.endswith(".py")}
    env_files={k:v for k,v in tracked.items() if k.startswith("patches/") and k.endswith(".patch")}
    env_files.update(scripts)
    env_files["evaluation/battle.json"]=tracked["evaluation/battle.json"]
    env_files[SIM.relative_to(ROOT).as_posix()]=m3.BENCH
    env_files[SKY.relative_to(ROOT).as_posix()]=INPUT["skylyn_bot_sha256"]
    require(source=={"bot/"+p.relative_to(root/"source").as_posix():digest(p)
                     for p in (root/"source").rglob("*") if p.is_file()},"guest tree not identical to tag")
    for node in [root,*([proof] if proof else [])]:
        env=read(node/"environment.json")
        require({Path(k).as_posix():v for k,v in env["source_files"].items()}==source,
                "incomplete source attestation")
        require({Path(k).as_posix():v for k,v in env["files"].items()}==env_files,
                "incomplete or modified evaluation dependencies")
        actual={"tools/"+p.relative_to(node/"runner").as_posix():digest(p)
                for p in (node/"runner").rglob("*") if p.is_file()}
        require(actual==scripts,"runner snapshot differs from recorded Git revision")
        if unified:
            require(not env["dirty"] and env["git"]==strategy,"revision drift during reproduction")
        check(node/CANDIDATE.name,spec["sha256"])
    if live:
        for k,v in (tracked|source).items():
            check(ROOT/k,v)
        require({p.name for p in (ROOT/"tools").glob("*.py")}=={Path(k).name for k in scripts},
                "untracked runner scripts")
        check(CANDIDATE,spec["sha256"])
    check(SIM,m3.BENCH)
    check(SKY,INPUT["skylyn_bot_sha256"])
    actor=develop.pinned_path(spec["sha256"])
    check(actor,spec["sha256"])
    check(actor.with_name(SKY.name),INPUT["skylyn_bot_sha256"])
    return dict(strategy=strategy,runner=runner,tag=tag,sha256=spec["sha256"],source=source,platform=tracked)


def ensure_control(row):
    """Stricter check for freezing. No opponent failure can pass this test."""
    slot,_=schedule(row["id"])
    expected={"1":"StandardPlayer"}
    if slot["opponent"]=="skylyn":
        expected["2"]="Compatibility"
    require(set(row["bots"])==set(expected),"incorrect external controller set")
    require(row["result"] in ("win","loss","draw","timeout"),"invalid verdict")
    for number,policy in expected.items():
        info=row["bots"][number]
        g=info["guard"]
        require(g["policy"]==policy and g["mask_intersection"]==15 and g["samples"]==row["ticks"]+1
                and all(g[k] is None for k in ("first_assistance","first_loss","first_missing","first_policy_change")),
                "policy, support or domain coverage mismatch")
        require(info["domains"]==info["domains_seen"]==15 and info["frames"]==row["ticks"]
                and not info["aided"] and not info["dropout"] and not info["stopped"]
                and info["audit"]==dict.fromkeys(audit.ZERO,0),"bot not in exclusive control")
        require(info["ops_max"]<=500000 and (number!="1" or info["ops_p99"]<=350000),"budget exceeded")


def verify(score,tag,proof=None,*,unified=False,live=False):
    data=snapshots(score,tag,proof=proof,unified=unified,live=live)
    tally=m3_verify.verify(score,proof,full=True)
    rows=read(score/"results.json")
    for row in rows:
        ensure_control(row)
    return dict(**data,score=score.name,results=digest(score/"results.json"),tally=tally,
                proof=proof.name if proof else None,certificate=digest(proof/"verified.json") if proof else None)


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("score",type=Path)
    parser.add_argument("tag")
    parser.add_argument("--proof",type=Path)
    parser.add_argument("--unified",action="store_true")
    parser.add_argument("--live",action="store_true")
    parser.add_argument("--save",type=Path)
    opts=parser.parse_args()
    info=verify(opts.score.resolve(),opts.tag,opts.proof.resolve() if opts.proof else None,
                unified=opts.unified,live=opts.live)
    if opts.save:
        save(opts.save,info)
    print(info["score"],info["sha256"],len(info["source"]),len(info["platform"]),info["tally"]["wins"])
