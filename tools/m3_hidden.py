"""Independent actual-host visibility injection. Only a Rust unit test is added in its own worktree."""
import argparse
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys

from . import build,wasm
from .workspace import ROOT, LAB, ENGINE, SOURCES, CANDIDATE, check, digest, output, require, stamp, save

HOST=ROOT/"external/vera20k-m3-tests"
UNIT=Path("src/sim/ext_modules/standard_reads_tests.rs")
BRANCH="feature/scarlet-m3-visibility"
FAMILIES=(
    ("MTNK","AMCV","CMIN","FV","ADOG","E1","GACNST","GAPOWR","GAPILE","GAREFN","GAWEAP"),
    ("HTNK","SMCV","HARV","HTK","DOG","E2","NACNST","NAPOWR","NAHAND","NAREFN","NAWEAP"),
    ("LTNK","PCV","SMIN","YTNK","BRUTE","INIT","YACNST","YAPOWR","YABRCK","YAREFN","YAWEAP"),
)


def fixture():
    # The shipping sim and original verifier remain unchanged. Use the project's
    # already validated synthetic arena; vary the tech tree, never the policy.
    text=(ENGINE/UNIT).read_text("utf8")
    base=text[text.index("// Run only on explicit request with a local candidate"):]
    require(base.count("#[test]")==1 and "fn scarlet_replay_identical_observations_in_real_guest()" in base,
            "unexpected template")
    base=base.replace("        sim.resolve_type_handles(&rules);",'''        if variant==4 {
            sim.spawn_object("GAWEAP","Americans",18,22,0,&rules).unwrap();
            sim.spawn_object("GAPOWR","Americans",22,21,0,&rules).unwrap();
        }
        sim.resolve_type_handles(&rules);''')
    base=base.replace("for variant in 1..=3 {","for variant in 1..=4 {")
    cases=[]
    for i,types in enumerate(FAMILIES):
        names=dict(zip(FAMILIES[0],types))
        instance=re.sub("|".join(map(re.escape,FAMILIES[0])),lambda m:names[m[0]],base)
        instance=instance.replace("scarlet_replay_identical_observations_in_real_guest",f"scarlet_m3_visibility_{i}")
        instance=instance.replace('eprintln!("scarlet variant',f'''assert!(trace.iter().flat_map(|(_,_,logs)|logs).any(|s|s.contains("SK side {i}")), "wrong observed production tree");
        eprintln!("M3 family {i} variant''')
        cases.append(instance)
    return "\n\n"+"\n".join(cases)


def prepare():
    build.validate_sources()
    if not HOST.exists():
        subprocess.run(["git","worktree","add","-b",BRANCH,str(HOST),SOURCES["engine"]["commit"]],cwd=ENGINE,check=True)
    require(output(["git","rev-parse","HEAD"],HOST)==SOURCES["engine"]["commit"]
            and output(["git","branch","--show-current"],HOST)==BRANCH,"wrong tests tree")
    code=subprocess.check_output(["git","show","HEAD:"+UNIT.as_posix()],cwd=HOST).decode("utf8")
    expected=code.rstrip()+fixture()
    path=HOST/UNIT
    current=path.read_text("utf8")
    if current==code:
        path.write_text(expected,encoding="utf8",newline="\n")
    else:
        require(current==expected,"refuse to overwrite test edits")
    require(output(["git","diff","--name-only","HEAD"],HOST)==UNIT.as_posix()
        and not output(["git","ls-files","--others","--exclude-standard"],HOST),"unapproved host edits")
    return digest(path)


def test(module):
    host=prepare()
    info=wasm.inspect(module)
    dest=ROOT/"runs"/("m3-hidden-"+stamp())
    dest.mkdir()
    print(dest,flush=True)
    shutil.copyfile(module,dest/CANDIDATE.name)
    cmd=[sys.executable,"-m","tools.cargo_run"]
    env=dict(os.environ,SCARLET_MODULE=str(dest/CANDIDATE.name),RUSTUP_TOOLCHAIN=build.RUST,CARGO_BUILD_JOBS="4")
    subprocess.run(cmd+["--trim-cache","--dry-run","--if-low-space"],cwd=HOST,env=env,check=True)
    args=cmd+["--","test","--locked","--offline","-p","vera20k-sim-ext","--lib","scarlet_m3_visibility",
              "--","--ignored","--nocapture","--test-threads","1"]
    save(dest/"cmd.json",args)
    log=dest/"host.txt"
    with log.open("xb") as f:
        result=subprocess.run(args,cwd=HOST,env=env,stdout=f,stderr=subprocess.STDOUT)
    content=log.read_text("utf8",errors="replace")
    print("\n".join(content.splitlines()[-23:]),flush=True)
    require(result.returncode==0 and "3 passed; 0 failed" in content,"guest isolation failure")
    for i in range(3):
        for j in range(5):
            require(f"M3 family {i} variant {j}: 10 ordered samples" in content,"coverage incomplete")
    check(dest/CANDIDATE.name,digest(module))
    save(dest/"verified.json",dict(module=digest(module),wasm=info,engine=SOURCES["engine"]["commit"],
        test_sha256=host,log_sha256=digest(log),driver=digest(Path(__file__)),families=3,scenarios=15,samples=150))
    return dest


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("module",type=Path)
    test(p.parse_args().module.resolve())

