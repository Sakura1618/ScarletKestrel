"""Cold, offline reconstruction from an archived guest (including copied search trees)."""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess

from . import build,wasm
from .verify import read
from .workspace import ROOT, LAB, SDK, CANDIDATE, SOURCES, require, check, digest, output, save, stamp


def relocate(code):
    manifest=code/"Cargo.toml"
    # Workspace-relative SDK path is the only change allowed during relocation.
    actual=manifest.read_text("utf8")
    path=Path(os.path.relpath(SDK/"rust/vera20k-sdk",code)).as_posix()
    text,n=re.subn(r'(?m)^vera20k-sdk = \{ path = "(?:\.\./)+external/wasm-sdk/rust/vera20k-sdk" \}$',
                   'vera20k-sdk = { path = "'+path+'" }',actual)
    require(n==1,"unexpected SDK dependency")
    manifest.write_text(text,encoding="utf8",newline="\n")


def rebuild(root):
    root=root.resolve()
    require(root.parent==ROOT/"runs" and root.name.startswith("m3-c"),"not an archived M3 round")
    build.validate_sources()
    spec=read(root/"m3.json")
    env=read(root/"environment.json")
    check(root/CANDIDATE.name,spec["sha256"])
    require(env["sdk"]==SOURCES["sdk"]["commit"] and env["rust"]==output(["rustc","+"+build.RUST,"-vV"]),
            "toolchain or SDK mismatch")
    source=root/"source"
    dest=LAB/"scratch"/("m3-rebuild-"+stamp())
    code=dest/"bot"
    code.mkdir(parents=True)
    for key,hash_ in env["source_files"].items():
        name=Path(key).relative_to("bot")
        require(name.as_posix() in ("Cargo.toml","Cargo.lock",".cargo/config.toml") or
                (name.parts[0]=="src" and name.suffix==".rs"),"unexpected recorded input")
        require((source/name).resolve().is_relative_to(source),"invalid recorded path")
        check(source/name,hash_)
        (code/name).parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(source/name,code/name)
    relocate(code)
    cargo=["cargo","+"+build.RUST,"build","--locked","--offline","--release","--target-dir",str(dest/"target")]
    log=dest/"build.txt"
    with log.open("xb") as stream:
        subprocess.run(cargo,cwd=code,stdout=stream,stderr=subprocess.STDOUT,check=True)
    product=dest/"target/wasm32-unknown-unknown/release/scarlet_kestrel.wasm"
    check(product,spec["sha256"])
    require(wasm.inspect(product)==spec["module"] and product.read_bytes()==(root/CANDIDATE.name).read_bytes(),
            "inconsistent rebuilt guest")
    data=dict(round=root.name,sha256=spec["sha256"],bytes=spec["module"]["bytes"],files=len(env["source_files"]),
              sdk=env["sdk"],cold=True,offline=True,rust=env["rust"],log=digest(log),command=cargo)
    save(dest/"verified.json",data)
    print(dest.name,root.name,spec["sha256"],flush=True)
    return data


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("round",nargs="+",type=Path)
    p.add_argument("--save",type=Path)
    a=p.parse_args()
    results=[rebuild(root) for root in a.round]
    if a.save:
        save(a.save,results)
