"""Run and preserve the release regression suites against a local M3 tag."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys

from . import build, m3, m3_provenance, wasm
from .workspace import (ROOT, LAB, CANDIDATE, SIM, check, digest, output, require,
                        save, stamp, verify_retail)
from .verify import read

CARGO=["cargo","+"+build.RUST]
PY=[sys.executable,"-X","utf8","-m"]
NATIVE="x86_64-pc-windows-msvc"
WASM="wasm32-unknown-unknown"
LIB=["--manifest-path","bot/Cargo.toml","--locked","--lib","--target"]


def commands():
    return {
        "format":CARGO+["fmt","--manifest-path","bot/Cargo.toml","--","--check"],
        "native":CARGO+["test",*LIB,NATIVE],
        "lint-native":CARGO+["clippy",*LIB,NATIVE,"--","-D","warnings"],
        "lint-wasm":CARGO+["clippy",*LIB,WASM,"--","-D","warnings"],
        "python":PY+["unittest","discover","-s","tests","-v"],
        "callbacks":["node","tests/suite.mjs","--history"],
        "footprints":PY+["tools.m3_public"],
        "engine":PY+["tools.build","engine-tests"],
    }


def callback_suites(manifest):
    spec={}
    for names,guest in re.findall(r"for\(const name of (\[[^\]]+\])\)exercise\(name(,modulePath)?\);",manifest):
        key="current" if guest else "historical"
        values=json.loads(names)
        require(key not in spec and values and len(values)==len(set(values)),"duplicate callback tests")
        spec[key]=values
    require(set(spec)=={"current","historical"},"missing callback suite")
    return spec


def results(folder):
    def log(name):
        return (folder/(name+".txt")).read_text("utf8",errors="replace")
    def cargo(name):
        tests=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;",log(name))
        require(tests and sum(int(a) for a,b in tests)>0,"incomplete Rust suite "+name)
        return dict(passed=sum(int(a) for a,b in tests),ignored=sum(int(b) for a,b in tests))
    py=re.search(r"Ran (\d+) tests? in ",log("python"))
    require(py and int(py[1])>0 and log("python").strip().endswith("OK"),"incomplete Python suite")
    guest=log("callbacks")
    require(guest.splitlines()[0]=="Candidate "+digest(folder/CANDIDATE.name),"wrong callback module")
    manifest=(folder/"suite.txt").read_text("utf8")
    sets={key:re.findall("^"+key+r" ([a-z]+) ",guest,re.M) for key in ["current","historical"]}
    require(sets==callback_suites(manifest),"missing or unrecognized callback tests")
    require("162 public garrison foundations verified" in log("footprints"),"public rules mismatch")
    return dict(python=int(py[1]),native=cargo("native"),callbacks=sets,foundations=162,
                host=cargo("host"),seats=cargo("seats"))


def clean(tag):
    require(re.fullmatch(r"m3-c[0-9]+",tag),"invalid M3 tactic tag")
    sha,tree=m3_provenance.tree(tag,["bot","tests","tools","evaluation","patches"])
    require(sha==output(["git","rev-parse","HEAD"]),"run before leaving the tactic tag")
    require(not output(["git","status","--porcelain","--","bot","tools","patches","tests","evaluation"]),
            "uncommitted test or tactics")
    for name,ref in tree.items():
        check(ROOT/name,ref)
    check(SIM,m3.BENCH)
    verify_retail()
    build.validate_sources()
    return sha


def run(tag):
    sha=clean(tag)
    info=wasm.inspect(CANDIDATE)
    module=digest(CANDIDATE)
    folder=LAB/"scratch"/("m3-quality-"+stamp())
    folder.mkdir()
    print(folder,flush=True)
    shutil.copyfile(CANDIDATE,folder/CANDIDATE.name)
    shutil.copyfile(ROOT/"tests/suite.mjs",folder/"suite.txt")
    cmds=commands()
    save(folder/"commands.json",cmds)
    for name,argv in cmds.items():
        log=folder/(name+".txt")
        print(name,flush=True)
        with log.open("xb") as out:
            subprocess.run(argv,cwd=ROOT,stdout=out,stderr=subprocess.STDOUT,check=True)
        if name=="engine":
            for part in ["host","seats"]:
                files=[Path(t) for t in log.read_text("utf8",errors="replace").splitlines()
                       if t.endswith(part+".txt")]
                require(len(files)==1 and files[0].resolve().parent.parent==LAB,"ambiguous engine test log")
                shutil.copyfile(files[0],folder/(part+".txt"))
    check(CANDIDATE,module)
    require(clean(tag)==sha,"tested revision changed")
    metrics=results(folder)
    record=dict(tag=tag,git=sha,module=module,wasm=info,bench=digest(SIM),suites=metrics,
                checksums={f.name:digest(f) for f in sorted(folder.iterdir())})
    save(folder/"verified.json",record)
    dest=ROOT/"runs"/folder.name
    require(not dest.exists(),"reused regression directory")
    folder.rename(dest)
    print(dest,metrics,flush=True)
    return dest


def validate(dest,tag,module):
    meta=read(dest/"verified.json")
    check(dest/CANDIDATE.name,digest(module))
    require(meta["module"]==digest(module) and meta["wasm"]==wasm.inspect(module),"wrong regression module")
    rev,tests=m3_provenance.tree(tag,["tests"])
    check(dest/"suite.txt",tests["tests/suite.mjs"])
    require(meta["tag"]==tag and meta["git"]==rev,"wrong regression tag")
    require(m3.BENCH==meta["bench"] and results(dest)==meta["suites"],"regression evidence changed")
    require({p.name:digest(p) for p in dest.iterdir() if p.name!="verified.json"}==meta["checksums"],
            "regression files differ")
    cmd=read(dest/"commands.json")
    require(cmd==commands(),"suite commands changed")
    return meta


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("tag")
    cli.add_argument("--verify",type=Path)
    opts=cli.parse_args()
    validate(opts.verify.resolve() if opts.verify else run(opts.tag),opts.tag,CANDIDATE)
