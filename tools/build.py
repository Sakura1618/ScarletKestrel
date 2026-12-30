"""Build pinned engine tools, isolated probes and versioned bot modules."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from .workspace import (ROOT, ENGINE, SDK, SOURCES, LAB, BOTS, CANDIDATE, SIM, output, stamp,
                        require, provision, save, digest)
from .wasm import inspect

PATCH = ROOT / "patches/vera20k-v0.5.4.patch"
RUST = "1.99.1"


def run(args, cwd=ROOT, **kw):
    subprocess.run(args, cwd=cwd, check=True, **kw)


def sources():
    for key, path in (("engine", ENGINE), ("sdk", SDK)):
        pin = SOURCES[key]
        if not path.exists():
            flags = ["--branch", pin["tag"], "--depth", "1"] if key == "engine" else []
            run(["git", "clone", *flags, pin["url"], str(path)])
            run(["git", "switch", "--detach", pin["commit"]], path)
            if key == "engine":
                run(["git", "switch", "-c", "feature/scarlet-referee"], path)
        require(output(["git", "rev-parse", "HEAD"], path) == pin["commit"], f"unapproved {key}")
    require(not output(["git", "status", "--porcelain"], SDK), "SDK modified")
    if not output(["git", "status", "--porcelain"], ENGINE):
        run(["git", "apply", "--check", str(PATCH)], ENGINE)
        run(["git", "apply", str(PATCH)], ENGINE)
        run(["git", "add", "-N", "src/bin/scarlet_referee.rs"], ENGINE)
    validate_sources()


def validate_sources():
    require(not output(["git", "status", "--porcelain"], SDK), "unapproved SDK changes")
    for key, path in (("engine", ENGINE), ("sdk", SDK)):
        require(output(["git", "rev-parse", "HEAD"], path) == SOURCES[key]["commit"], f"{key} pin")
    diff = subprocess.check_output(["git", "diff", "--binary", "--full-index", "HEAD"], cwd=ENGINE)
    require(diff == PATCH.read_bytes(), "engine differs from checked referee patch")
    require(not output(["git", "ls-files", "--others", "--exclude-standard"], ENGINE), "unexpected engine files")


def engine(test=False):
    validate_sources()
    env = dict(os.environ, CARGO_BUILD_JOBS="11", RUSTUP_TOOLCHAIN=RUST)
    runner = [sys.executable, "-m", "tools.cargo_run"]
    run(runner + ["--trim-cache", "--dry-run", "--if-low-space"], ENGINE, env=env)
    folder = LAB / ("build-" + stamp())
    folder.mkdir()
    if test:
        commands = {
            "host": ["test", "--locked", "-p", "vera20k-sim-ext", "--lib", "standard_reads::tests",
                     "--", "--skip", "player_proxy_tests", "--skip", "offline_async_tests"],
            "seats": ["test", "--locked", "-p", "vera20k-core", "--lib", "--bin", "sim-bench",
                      "--", "scarlet_referee", "standard_bot_flag_names_an_existing_bot_seat",
                      "bot_statistics_match_sorting", "skirmish_roster_tests"]}
    else:
        commands = {"build": ["build", "--locked", "--profile", "fast", "-p", "vera20k-core",
                              "--bin", "sim-bench", "--bin", "vera20k-play"]}
    for label, cmd in commands.items():
        path = folder / (label+".txt")
        print(path, flush=True)
        with path.open("xb") as out:
            run(runner + ["--", *cmd], ENGINE, stdout=out, stderr=subprocess.STDOUT, env=env)
        print("\n".join(path.read_text("utf8", errors="replace").splitlines()[-5:]))
    if not test:
        for bin_name in ("sim-bench", "vera20k-play"):
            exe = subprocess.check_output(runner + ["--resolve", bin_name, "--profile", "fast"],
                                          encoding="utf8", cwd=ENGINE, env=env).strip()
            shutil.copyfile(exe, SIM.with_name(bin_name+".exe"))
        save(folder/"receipt.json", dict(bench=digest(SIM), patch=digest(PATCH), rust=RUST, sources=SOURCES))


def module(probes=False, tank_first=False):
    require(output(["git","rev-parse","HEAD"], SDK) == SOURCES["sdk"]["commit"]
            and not output(["git","status","--porcelain"], SDK), "unapproved SDK")
    cwd = ROOT / ("tests/probe" if probes else "bot")
    cmd = ["cargo", "+"+RUST, "build", "--release", "--locked"]
    target = cwd / "target/wasm32-unknown-unknown/release"
    if probes:
        for name, extra in (("Probe", []), ("Trap", ["--features", "stop"])):
            run(cmd + extra, cwd)
            shutil.copyfile(target / "seat_probe.wasm", BOTS / (name+".wasm"))
        return
    if tank_first:
        cmd += ["--features", "tank-first"]
    run(cmd, cwd)
    src = target / "scarlet_kestrel.wasm"
    info = inspect(src)
    identity = digest(src)
    cache = LAB / "candidates" / identity
    if not cache.exists():
        cache.mkdir(parents=True)
        shutil.copyfile(src, cache / CANDIDATE.name)
        save(cache/"build.json", dict(info=info, sha256=identity, sdk=SOURCES["sdk"], rust=RUST))
        shutil.copytree(cwd, cache/"bot", ignore=shutil.ignore_patterns("target"))
    require(digest(cache / CANDIDATE.name) == identity, "corrupted historical build")
    shutil.copyfile(src, CANDIDATE)
    print(CANDIDATE, identity, json.dumps(info))


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("component", choices=["setup","engine","engine-tests","probe","bot","tank-first"])
    which = p.parse_args().component
    if which == "setup":
        sources()
        provision()
        engine()
        module(True)
    elif which.startswith("engine"):
        engine(test=which.endswith("tests"))
    else:
        module(which == "probe", which == "tank-first")
