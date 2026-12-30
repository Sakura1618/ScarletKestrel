"""Pinned sources and an isolated, allowlisted retail installation (stdlib only)."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
from datetime import datetime, timezone

ROOT = Path(__file__).resolve().parents[1]
LAB = ROOT / "lab"
DATA, BOTS = LAB / "retail", LAB / "Bots"
ENGINE, SDK = ROOT / "external/vera20k", ROOT / "external/wasm-sdk"
CONFIG = ROOT / "evaluation"
SOURCES = json.loads((CONFIG / "sources.json").read_bytes())
PLAN = CONFIG / "绯隼AI-原版评测清单.json"
CANDIDATE = BOTS / "ScarletKestrel.wasm"
SIM = LAB / "bin/sim-bench.exe"
DEV = {1, 2, 4, 5, 10, 11, 13, 23}
M1 = (1, 2, 7, 8, 13, 14, 19, 20)


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def digest(path):
    with Path(path).open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def save(path, obj):
    with Path(path).open("x", encoding="utf-8", newline="\n") as f:
        json.dump(obj, f, indent=2, sort_keys=True, ensure_ascii=False)
        f.write("\n")


def stamp():
    return datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%S%fZ")


def check(path, expected):
    require(digest(path) == expected, f"SHA-256 mismatch: {path}")


check(PLAN, SOURCES["manifest_sha256"])
check(ROOT / "docs/绯隼AI-项目规划书.md", SOURCES["plan_sha256"])
MANIFEST = json.loads(PLAN.read_bytes())
INPUT = MANIFEST["local_inputs"]
SKY = BOTS / Path(INPUT["skylyn_bot"]).name


def schedule(number):
    # No path, random map or out-of-plan override in this adapter.
    slot = next((r for r in MANIFEST["matches"] if r["id"] == number), None)
    require(slot and slot["group"] == "development" and slot["map_id"] in DEV, "locked match")
    board = next(m for m in MANIFEST["maps"] if m["id"] == slot["map_id"])
    require(board["group"] == "development" and board["starts"] == 2, "locked map")
    require(slot["candidate_country"] == slot["opponent_country"] == "Americans", "M1 mirror only")
    require({slot["candidate_start"], slot["opponent_start"]} == {0, 1}, "not a pair")
    return slot, board


def output(cmd, cwd=ROOT):
    return subprocess.check_output(cmd, cwd=cwd, encoding="utf-8").strip()


def environment():
    env = {k: v for k, v in os.environ.items()
           if not k.upper().startswith(("RA2", "VERA", "YR_", "PHOBOS", "RAYON_"))}
    env.update(RA2_DIR=str(DATA), RAYON_NUM_THREADS="2")
    return env


def verify_retail():
    allowed = (INPUT["retail_archives_sha256"] | SOURCES["retail_dependencies"])
    require(set(p.name for p in DATA.iterdir()) == set(allowed), "unexpected retail file")
    for name, expected in allowed.items():
        check(DATA / name, expected)
    check(SKY, INPUT["skylyn_bot_sha256"])


def provision():
    LAB.mkdir(exist_ok=True)
    for folder in (DATA, BOTS, LAB / "bin", LAB / "scratch"):
        folder.mkdir(exist_ok=True)
        require(folder.resolve().parent == LAB.resolve(), "redirected lab folder")
    check(INPUT["engine"], INPUT["engine_sha256"])
    for name, expected in (INPUT["retail_archives_sha256"] | SOURCES["retail_dependencies"]).items():
        original = Path(INPUT["retail_data"]) / name
        check(original, expected)
        if not (DATA / name).exists():
            shutil.copyfile(original, DATA / name)
    check(INPUT["skylyn_bot"], INPUT["skylyn_bot_sha256"])
    if not SKY.exists():
        shutil.copyfile(INPUT["skylyn_bot"], SKY)
    verify_retail()
    pins = {}
    for name, repo in (("sdk", SDK), ("engine", ENGINE)):
        pins[name] = output(["git", "rev-parse", "HEAD"], repo)
        require(pins[name] == SOURCES[name]["commit"], "unexpected revision")
    pins.update(rust=output(["rustc", "-vV"]), cargo=output(["cargo", "-V"]),
                python=output(["python", "-V"]), git=output(["git", "--version"]),
                targets=output(["rustup", "target", "list", "--installed"]),
                source_inputs=INPUT, sources=SOURCES)
    require("wasm32-unknown-unknown" in pins["targets"].splitlines(), "missing Wasm target")
    save(LAB / f"inputs-{stamp()}.json", pins)


if __name__ == "__main__":
    provision()
    print("Validated archives, engine, bot and SDK.", DATA)
