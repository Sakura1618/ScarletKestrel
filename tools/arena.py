"""Offline match runner. Append-only evidence, with a separate replay pass."""
import argparse
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import json
import os
import re
import subprocess
import sys
from .workspace import (ROOT, SIM, SKY, CANDIDATE, BOTS, DATA, CONFIG, ENGINE, SDK, M1,
                        SOURCES, INPUT, schedule, verify_retail, stamp, digest, output,
                        environment, require, save)
from . import audit, wasm
from .build import validate_sources


def new_run(kind, code=None):
    require(re.fullmatch("[A-Za-z0-9_-]+", kind), "invalid run name")
    verify_retail()
    validate_sources()
    code = code or ROOT/"bot"
    root = ROOT / "runs" / (kind + "-" + stamp())
    root.mkdir()
    files = [SIM, SKY, CONFIG / "battle.json", *sorted((ROOT / "tools").glob("*.py")),
             *sorted((ROOT / "patches").glob("*.patch"))]
    save(root / "environment.json", dict(
        dirty=output(["git", "status", "--porcelain", "--", "bot", "tools", "patches", "evaluation"]),
        source_files={str(Path("bot")/p.relative_to(code)):digest(p) for p in [
            code/"Cargo.toml", code/"Cargo.lock", code/".cargo/config.toml",
            *sorted((code/"src").rglob("*.rs"))] if p.exists()},
        inputs=INPUT, sources=SOURCES, git=output(["git", "rev-parse", "HEAD"]),
        engine=output(["git", "rev-parse", "HEAD"], ENGINE),
        sdk=output(["git", "rev-parse", "HEAD"], SDK), rust=output(["rustc", "-vV"]),
        python=sys.version, files={str(p.relative_to(ROOT)): digest(p) for p in files},
        options=audit.PROFILE))
    return root


def command(number, candidate, ticks):
    slot, board = schedule(number)
    require(board["file"] in audit.PROFILE["maps"], "map pending admission")
    cmd = [str(SIM), "--scenario", "skirmish", "--map", board["file"], "--ra2-dir", str(DATA),
           "--computers", "2", "--watchers", "1", "--difficulty", "vera", "--country", "America",
           "--seed", str(slot["seed"]), "--sk-first", str(slot["candidate_start"]),
           "--threads", "2", "--ticks", str(ticks)]
    if candidate:
        cmd += ["--bot", "1="+str(candidate), "--standard-bot", "1"]
    if candidate is None or slot["opponent"] == "skylyn":
        cmd += ["--bot", "2="+str(candidate.with_name(SKY.name) if candidate else SKY)]
    return cmd


def invoke(folder, cmd, stdin=None):
    folder.mkdir()
    save(folder / "cmd.json", cmd)
    if stdin is not None:
        (folder / "stdin.txt").write_bytes(stdin)
    with (folder / "stdout.txt").open("xb") as out, (folder / "stderr.txt").open("xb") as err:
        p = subprocess.run(cmd, cwd=folder, env=environment(), input=stdin, stdout=out, stderr=err)
    save(folder / "exit.json", dict(returncode=p.returncode))
    require(p.returncode == 0, f"engine exit {p.returncode} in {folder}")


def record(directory, config, result, candidate, *, countries=audit.US_MIRROR, prepare=command):
    cmd = prepare(config["id"], candidate, result["ticks"])
    folder = directory / "replay"
    invoke(folder, cmd + ["--record-skirmish-replay", "match.json", "--verify-recording"])
    lines = (folder / "stdout.txt").read_text(encoding="utf8").splitlines()
    opened, _ = audit.admission(lines, config, countries=countries)
    require(opened == result["opening"], "replay opening mismatch")
    verification = audit.one(lines, "verified ")
    m = re.fullmatch(r"(\d+) hashes through tick (\d+): ([a-f0-9]{16})", verification)
    require(m and int(m[1]) == int(m[2]) == result["ticks"] and m[3] == result["final"],
            "replay diverged")
    return dict(checks=int(m[1]), final=m[3], sha256=digest(folder / "match.json"))


def execute(root, label, number, kind, candidate=CANDIDATE, ticks=40000, replay=False):
    directory = root / label
    slot, board = schedule(number)
    require(kind in ("duel", "probe", "smoke", "round", "repeat"), "invalid run type")
    require((kind == "duel") == (candidate is None), "no candidate")
    require(0 < ticks <= 40000 and (ticks == 40000 or kind in ("probe", "smoke")), "invalid tick cap")
    config = dict(id=number, kind=kind, match=slot, map=board, ticks=ticks, sim=digest(SIM),
                  candidate=candidate.name if candidate else None,
                  sha256=digest(candidate) if candidate else None)
    if kind in ("round", "repeat", "smoke"):
        require(candidate == CANDIDATE and number in M1, "outside M1")
        config["module"] = wasm.inspect(candidate)
    cmd = command(number, candidate, ticks) + ["--frame-hashes", "frames.txt"]
    try:
        invoke(directory, cmd)
        save(directory / "config.json", config)
        result = audit.review(directory, config)
        save(directory / "result.json", result)
        print(f"{label} {result['result']} at {result['ticks']} hash={result['final']}", flush=True)
        if replay:
            meta = record(directory, config, result, candidate)
            save(directory / "replay/verified.json", meta)
        return result
    except Exception as error:
        if directory.exists() and not (directory / "error.json").exists():
            save(directory / "error.json", dict(config=config, error=str(error)))
        raise


def parallel(function, items, jobs):
    with ThreadPoolExecutor(jobs) as pool:
        pending = [pool.submit(function, item) for item in items]
    errors = [str(p.exception()) for p in pending if p.exception()]
    require(not errors, "\n".join(errors))
    return [p.result() for p in pending]


def m0(jobs):
    root = new_run("m0")
    print(root, flush=True)
    def case(key):
        if key == "play":
            cli = SIM.with_name("vera20k-play.exe")
            invoke(root/key, [str(cli), "--map", schedule(13)[1]["file"], "--opponents", "2",
                              "--spectate", "--max-ticks", "60", "--seed", "1021"],
                   b'{"cmd":"tick","ticks":60}\n')
            messages = [json.loads(x) for x in (root/key/"stdout.txt").read_bytes().splitlines()]
            require(messages[0]["event"] == "ready" and messages[-1]["event"] == "finished"
                    and messages[-1]["reason"] == "tick_limit" and messages[-1]["observation"]["tick"] == 60,
                    "play CLI failure")
            return {"ticks": 60, "cli": digest(cli)}
        if key in ("duel-a", "duel-b"):
            return execute(root, key, 13, "duel", None, replay=key == "duel-a")
        trap = key == "trap"
        probe = BOTS / ("Trap.wasm" if trap else "Probe.wasm")
        number = {"trap": 13, "access": 14, "swap-a": 1, "swap-b": 2}[key]
        result = execute(root, key, number, "probe", probe, 60)
        lines = (root/key/"stdout.txt").read_text(encoding="utf8")
        if trap:
            require(result["result"] == "technical_loss" and result["bots"]["1"]["guard"]["first_loss"] == 7,
                    "missed native takeover")
        else:
            for test in ("visibility", "writes", "foreign"):
                require(f"Probe.wasm (seat 2): probe {test} OK" in lines, "failed negative test")
            require(result["result"] == "timeout", "timeout check failed")
        return result
    keys = ["duel-a", "duel-b", "access", "trap", "swap-a", "swap-b", "play"]
    rows = parallel(case, keys, jobs)
    a, b = rows[:2]
    require(a["frames"] == b["frames"] and a["opening"] == b["opening"]
            and a["final"] == b["final"] and a["result"] in ("win","loss","draw"),
            "unverified or divergent reference run")
    save(root / "verified.json", dict(evidence=keys, frames=a["frames"], state=a["final"],
                                     ticks=a["ticks"], outcome_from_vera=a["result"], cli=rows[-1]))
    print("M0 OK", root)


def paired_check(root):
    # The test engine sees the exact module bytes submitted to this round.
    cmd = [sys.executable, "-m", "tools.cargo_run", "--", "test", "--locked", "-p",
           "vera20k-sim-ext", "--lib", "scarlet_replay_identical", "--", "--ignored", "--nocapture"]
    log = root / "paired-test.txt"
    with log.open("xb") as out:
        subprocess.run(cmd, cwd=ENGINE, env=dict(os.environ, SCARLET_MODULE=str(root / CANDIDATE.name)),
                       stdout=out, stderr=subprocess.STDOUT, check=True)
    data = log.read_text(encoding="utf8", errors="replace")
    require("1 passed; 0 failed" in data and all(f"scarlet variant {v}:" in data for v in range(4)),
            "hidden-state invariance test missing")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("action", choices=["m0", "round", "smoke"])
    p.add_argument("--jobs", type=int, choices=range(1, 5), default=2)
    p.add_argument("--id", type=int, choices=M1, default=13)
    p.add_argument("--ticks", type=int, default=6000)
    p.add_argument("--label", default="")
    args = p.parse_args()
    if args.action == "m0":
        m0(args.jobs)
        return
    root = new_run(args.action + ("-"+args.label if args.label else ""))
    print(root, flush=True)
    approved = digest(CANDIDATE)
    module = wasm.inspect(CANDIDATE)
    (root / "ScarletKestrel.wasm").write_bytes(CANDIDATE.read_bytes())
    save(root / "module.json", {**module, "sha256":approved})
    if args.action == "smoke":
        execute(root, f"{args.id:03}", args.id, "smoke", ticks=args.ticks)
        return
    paired_check(root)
    rows = parallel(lambda i: execute(root, f"{i:03}", i, "round"), M1, args.jobs)
    require(all(r["candidate"] == approved for r in rows), "module changed mid-round")
    save(root/"results.json", rows)
    # Non-scoring duplicates and recordings under distinct folders.
    def verify(i):
        ref = next(r for r in rows if r["id"] == i)
        again = execute(root, f"repeat-{i:03}", i, "repeat", replay=True)
        require(all(ref[k] == again[k] for k in ("frames","candidate","final","result","ticks","opening","bots","end")),
                "determinism failure")
        return dict(id=i, frames=ref["frames"], hash=ref["final"], ticks=ref["ticks"])
    verified = parallel(verify, M1, args.jobs)
    save(root/"verified.json", dict(repeated=verified, candidate=approved, scheduled=M1))
    from .verify import verify as audit_round, summary
    verified_round = audit_round(root, all_replays=True)
    save(root/"metrics.json", verified_round)
    print(summary(verified_round), root)
    failed = [r["id"] for r in verified_round if not all(r["status"].values())]
    require(not failed, f"evidence retained but M1 checks failed in {failed}")
    print("All evidence collected", root)


if __name__ == "__main__":
    main()
