"""Synthetic supply decision under a full visible roster. No scoring simulation is patched."""
import argparse
import os
import re
from pathlib import Path
import shutil
import subprocess
import sys

from . import build, wasm
from .m3_hidden import UNIT
from .verify import read
from .workspace import ROOT, ENGINE, SOURCES, CANDIDATE, check, digest, output, require, stamp, save

HOST=ROOT/"external/vera20k-m3-supply"
BRANCH="feature/scarlet-m3-supply-tests"
CASE=ROOT/"tests/host/supply.rs"
TEST="scarlet_m3_supply_pressure"


def prepare():
    build.validate_sources()
    if not HOST.exists():
        subprocess.run(["git","worktree","add","-b",BRANCH,str(HOST),SOURCES["engine"]["commit"]],
                       cwd=ENGINE,check=True)
    require(output(["git","rev-parse","HEAD"],HOST)==SOURCES["engine"]["commit"]
            and output(["git","branch","--show-current"],HOST)==BRANCH,"wrong supply test worktree")
    src=subprocess.check_output(["git","show","HEAD:"+UNIT.as_posix()],cwd=HOST).decode("utf8")
    expected=src.rstrip()+"\n\n"+CASE.read_text("utf8")
    path=HOST/UNIT
    current=path.read_text("utf8")
    if current!=expected:
        prior=ROOT/"lab/scratch/supply-host-input"
        # Accept exactly the previous generated file when a test is revised.
        require(current==src or (prior.is_file() and prior.read_text("utf8")==current),
                "unrecognized local edits in test host")
        prior.parent.mkdir(exist_ok=True,parents=True)
        prior.write_text(expected,encoding="utf8",newline="\n")
        path.write_text(expected,encoding="utf8",newline="\n")
    require(output(["git","diff","--name-only","HEAD"],HOST)==UNIT.as_posix()
            and not output(["git","ls-files","--others","--exclude-standard"],HOST),
            "supply test host contains other modifications")
    return digest(path)


ROW=re.compile(r"M3 supply ([0-5]) samples ([0-9]+) peak ([0-9]+) sales \[([0-9]*)\] pressure (true|false)")


def check_log(content):
    require("1 passed; 0 failed" in content and TEST in content,"supply test did not pass")
    result={}
    for line in content.splitlines():
        if not line.startswith("M3 supply "):
            continue
        row=ROW.fullmatch(line)
        require(row,"malformed supply result")
        name,n,peak,sale,contact=row.groups()
        require(name not in result and int(n)==97 and 0<int(peak)<=500000,"invalid supply samples")
        require((contact=="true")==(name!="5") and bool(sale)==(int(name)<=2),"unexpected supply response")
        result[name]=dict(samples=int(n),peak=int(peak),sale=int(sale) if sale else None)
    require(set(result)==set("012345"),"missing supply profiles")
    at=result["0"]["sale"]
    require(48<=at==result["1"]["sale"] and at+48<=result["2"]["sale"]<=192,
            "sale not deferred after losing sight")
    return result


def command():
    return [sys.executable,"-m","tools.cargo_run","--","test","--locked","--offline","-p",
            "vera20k-sim-ext","--lib",TEST,"--","--ignored","--nocapture","--test-threads","1"]


def metadata(dest,module,host):
    check(dest/CANDIDATE.name,digest(module))
    rows=check_log((dest/"host.txt").read_text("utf8",errors="replace"))
    require(read(dest/"cmd.json")==command(),"changed host command")
    return dict(module=digest(module),wasm=wasm.inspect(module),engine=SOURCES["engine"]["commit"],
                test_sha256=host,log_sha256=digest(dest/"host.txt"),test=digest(CASE),driver=digest(Path(__file__)),
                profiles=rows,scenarios=len(rows),samples=sum(r["samples"] for r in rows.values()),
                peak=max(r["peak"] for r in rows.values()))


def run(module):
    host=prepare()
    wasm.inspect(module)
    dest=ROOT/"lab/scratch"/("m3-supply-"+stamp())
    dest.mkdir()
    print(dest,flush=True)
    shutil.copyfile(module,dest/CANDIDATE.name)
    env=dict(os.environ,SCARLET_MODULE=str(dest/CANDIDATE.name),RUSTUP_TOOLCHAIN=build.RUST,CARGO_BUILD_JOBS="4")
    args=command()
    subprocess.run(args[:3]+["--trim-cache","--dry-run","--if-low-space"],cwd=HOST,env=env,check=True)
    save(dest/"cmd.json",args)
    log=dest/"host.txt"
    with log.open("xb") as f:
        result=subprocess.run(args,cwd=HOST,env=env,stdout=f,stderr=subprocess.STDOUT)
    print("\n".join(log.read_text("utf8",errors="replace").splitlines()[-14:]),flush=True)
    require(result.returncode==0,"supply isolation test failed")
    save(dest/"verified.json",metadata(dest,module,host))
    final=ROOT/"runs"/dest.name
    require(not final.exists(),"supply run collision")
    dest.rename(final)
    print(final,flush=True)
    return final


def validate(dest,module):
    from .m3_checks import synthetic_hash
    expected=synthetic_hash("\n\n"+CASE.read_text("utf8"))
    data=metadata(dest,module,expected)
    require(data==read(dest/"verified.json"),"supply probe changed")
    return data


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("module",type=Path)
    args=cli.parse_args()
    print(validate(run(args.module.resolve()),args.module.resolve())["peak"],"peak supply operations")
