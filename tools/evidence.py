"""Local-only immutable archive and integrity checks for a named set of runs."""
import argparse
import hashlib
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from .workspace import ROOT, digest, require, save
from .verify import read

STORE = ROOT / "experiments"
ALLOWED = {".txt", ".json"}


def files(folder):
    require(folder.is_dir() and folder.resolve().parent == (ROOT/"runs").resolve(), "expected runs/<id>")
    for path in sorted(folder.rglob("*")):
        if path.is_file():
            require(path.resolve().is_relative_to(folder.resolve()), "evidence link outside run")
            snapshot = path.relative_to(folder).parts[0] == "source" and path.suffix in {".rs",".toml",".lock"}
            adapter = path.parent == folder/"runner" and path.suffix == ".py" and (folder/"m3.json").exists()
            proof = path.parent == folder/"runner" and path.suffix == ".py" and folder.name.startswith("m3-proof-")
            require(path.suffix in ALLOWED or path.name == "ScarletKestrel.wasm" or snapshot or adapter or proof,
                    "unexpected file")
            yield path


def preserve(name, runs, store=STORE):
    require(name.isascii() and name.replace("-","").isalnum(), "invalid archive name")
    archive = store / (name + ".zip")
    manifest = store / (name + ".json")
    require(not manifest.exists() and not archive.exists(), "evidence already frozen")
    inventory = {}
    with ZipFile(archive, "x", compression=ZIP_DEFLATED, compresslevel=7) as z:
        for folder in runs:
            for path in files(folder):
                key = path.relative_to(ROOT).as_posix()
                require(key not in inventory, "duplicate experiment")
                inventory[key] = digest(path)
                z.write(path,key)
    save(manifest, dict(archive=archive.name, sha256=digest(archive), files=inventory))
    check_archive(manifest, raw=True)


def check_archive(manifest, raw=False):
    data = read(manifest)
    archive = manifest.parent / data["archive"]
    require(archive.parent.resolve()==manifest.parent.resolve(), "bad archive path")
    require(digest(archive) == data["sha256"], "zip mismatch")
    with ZipFile(archive) as z:
        require(sorted(z.namelist()) == sorted(data["files"]), "inventory mismatch")
        for key, expected in data["files"].items():
            path = ROOT/key
            require(path.resolve().is_relative_to((ROOT/"runs").resolve()), "non-run evidence")
            require(hashlib.sha256(z.read(key)).hexdigest() == expected, key)
            if raw:
                require(digest(path) == expected, f"raw file changed: {key}")
    print(f"Verified {len(data['files'])} files in {archive.name} ({archive.stat().st_size:,} bytes)")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    sub = p.add_subparsers(dest="action",required=True)
    new = sub.add_parser("preserve")
    new.add_argument("name")
    new.add_argument("runs", type=Path, nargs="+")
    verify = sub.add_parser("check")
    verify.add_argument("manifest", type=Path)
    verify.add_argument("--raw", action="store_true")
    args = p.parse_args()
    if args.action == "preserve":
        preserve(args.name, [r.resolve() for r in args.runs])
    else:
        check_archive(args.manifest, args.raw)
