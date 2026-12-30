"""Nine contact profiles in a real isolated host. No scoring simulation is patched."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys

from . import build, wasm
from .m3_hidden import UNIT
from .verify import read
from .workspace import ROOT, ENGINE, SOURCES, CANDIDATE, check, digest, output, require, stamp, save

HOST=ROOT/"external/vera20k-m3-cross"
BRANCH="feature/scarlet-m3-cross-tests"
CASE=ROOT/"tests/host/cross.rs"
TEST="scarlet_m3_cross_observations"


def prepare():
    build.validate_sources()
    if not HOST.exists():
        subprocess.run(["git","worktree","add","-b",BRANCH,str(HOST),SOURCES["engine"]["commit"]],
                       cwd=ENGINE,check=True)
    require(output(["git","rev-parse","HEAD"],HOST)==SOURCES["engine"]["commit"]
            and output(["git","branch","--show-current"],HOST)==BRANCH,"wrong cross test worktree")
    src=subprocess.check_output(["git","show","HEAD:"+UNIT.as_posix()],cwd=HOST).decode("utf8")
    expected=src.rstrip()+"\n\n"+CASE.read_text("utf8")
    path=HOST/UNIT
    current=path.read_text("utf8")
    if current!=expected:
        prior=ROOT/"lab/scratch/cross-host-input"
        # Accept exactly the previous generated file when a test is revised.
        require(current==src or (prior.is_file() and prior.read_text("utf8")==current),
                "unrecognized local edits in test host")
        prior.parent.mkdir(exist_ok=True,parents=True)
        prior.write_text(expected,encoding="utf8",newline="\n")
        path.write_text(expected,encoding="utf8",newline="\n")
    require(output(["git","diff","--name-only","HEAD"],HOST)==UNIT.as_posix()
            and not output(["git","ls-files","--others","--exclude-standard"],HOST),
            "cross test host contains other modifications")
    return digest(path)


def check_log(content):
    require("1 passed; 0 failed" in content and TEST in content,"contact test did not pass")
    for a in range(3):
        for b in range(3):
            for n in range(8):
                code=f"M3 contact {a}/{b} variant {n}: 15 samples"
                require(content.count(code)==1,"missing or duplicated "+code)


def command():
    return [sys.executable,"-m","tools.cargo_run","--","test","--locked","--offline","-p",
            "vera20k-sim-ext","--lib",TEST,"--","--ignored","--nocapture","--test-threads","1"]


def metadata(dest,module,host):
    check(dest/CANDIDATE.name,digest(module))
    check_log((dest/"host.txt").read_text("utf8",errors="replace"))
    require(read(dest/"cmd.json")==command(),"changed host command")
    return dict(module=digest(module),wasm=wasm.inspect(module),engine=SOURCES["engine"]["commit"],
                test_sha256=host,log_sha256=digest(dest/"host.txt"),test=digest(CASE),driver=digest(Path(__file__)),
                profiles=9,states=8,scenarios=72,samples=1080)


def run(module):
    host=prepare()
    wasm.inspect(module)
    dest=ROOT/"runs"/("m3-cross-"+stamp())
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
    require(result.returncode==0,"cross-country isolation test failed")
    save(dest/"verified.json",metadata(dest,module,host))
    return dest


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("module",type=Path)
    args=cli.parse_args()
    run(args.module.resolve())
