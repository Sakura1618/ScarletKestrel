"""Re-read the score evidence independently. Does not launch a game or edit raw runs."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re

from . import audit, wasm
from .workspace import ROOT, M1, INPUT, SKY, CANDIDATE, SIM, digest, require, schedule, check


def read(path):
    return json.loads(path.read_bytes())


def replay(directory, row, *, countries=audit.US_MIRROR):
    evidence = directory / "replay"
    cert = read(evidence / "verified.json")
    require(cert["checks"] == row["ticks"] and cert["final"] == row["final"], "bad replay receipt")
    check(evidence / "match.json", cert["sha256"])
    require(read(evidence / "exit.json")["returncode"] == 0, "recording error")
    slot, board = schedule(row["id"])
    record = read(evidence / "match.json")
    require(record["header"]["seed"] == slot["seed"] and record["header"]["map_name"] == board["file"]
            and record["startup"]["map_sha256"] == board["source_sha256"]
            and record["startup"]["map_payload_len"] == board["byte_length"]
            and record["startup"]["tick_ms"] == 66 and record["startup"]["every_frame_network"],
            "wrong recording identity")
    lines = (evidence / "stdout.txt").read_text(encoding="utf8").splitlines()
    expected = f"{row['ticks']} hashes through tick {row['ticks']}: {row['final']}"
    require(audit.one(lines, "verified ") == expected, "missing engine recomputation")
    r_open, _ = audit.admission(lines, read(directory / "config.json"), countries=countries)
    require(r_open == row["opening"], "replay admission changed")
    frames = (directory / "frames.txt").read_text("ascii").splitlines()
    require(len(record["ticks"]) == len(frames) == row["ticks"], "truncated recording")
    for tick, (line, entry) in enumerate(zip(frames, record["ticks"]), 1):
        require(entry["tick"] == tick and entry["state_hash"] == int(line.split()[1], 16),
                f"replay mismatch at {tick}")
    require(record["ending"]["state_hash"] == int(row["final"], 16), "wrong replay ending")
    return cert


def verify_single(directory, number, sha, bench, kind, candidate=CANDIDATE):
    config = read(directory / "config.json")
    slot, board = schedule(number)
    require(config["id"] == number and config["kind"] == kind and config["match"] == slot
            and config["map"] == board and config["ticks"] == 40000 and config["sim"] == bench
            and config["candidate"] == CANDIDATE.name and config["sha256"] == sha, "config drift")
    require(read(directory / "exit.json")["returncode"] == 0 and not (directory / "error.json").exists(),
            "simulation or evidence error")
    require(read(directory / "cmd.json") == [
        str(SIM), "--scenario", "skirmish", "--map", board["file"], "--ra2-dir", str(ROOT/"lab/retail"),
        "--computers", "2", "--watchers", "1", "--difficulty", "vera", "--country", "America",
        "--seed", str(slot["seed"]), "--sk-first", str(slot["candidate_start"]), "--threads", "2",
        "--ticks", "40000", "--bot", "1="+str(candidate), "--standard-bot", "1",
        *(["--bot", "2="+str(candidate.with_name(SKY.name))] if slot["opponent"] == "skylyn" else []),
        "--frame-hashes", "frames.txt"], "unapproved command")
    calculated = audit.review(directory, config)
    require(calculated == read(directory / "result.json"), "score report mismatch")
    return calculated


def player_events(directory):
    # Records emitted by this player alone. Never parse spectator status as observations.
    pattern = re.compile(r"^module_log tick=(\d+) ScarletKestrel\.wasm \(seat 2\): SK (\w+)((?: -?\d+)*)$")
    for line in (directory/"stdout.txt").read_text(encoding="utf8").splitlines():
        if m := pattern.fullmatch(line):
            yield int(m[1]), m[2], [int(v) for v in m[3].split()]


def metrics(directory, row):
    slot, board = schedule(row["id"])
    events = list(player_events(directory))
    def first(tag):
        return next((t for t, name, _ in events if name == tag), None)
    def args(tag):
        return next((values for _, name, values in events if name == tag), [])
    bot = row["bots"]["1"]
    own = audit.roster(row["end"]["houses"])["Computer1"]
    end = row["end"]
    seen = end["first"]
    shot = end["last_tank_fire"]
    values = args("scout_visual")
    checks = {
        "economy": all(seen.get(k) for k in ["GACNST", "GAPOWR", "GAPILE", "GAREFN",
                                             "CMIN", "ore_loaded", "ore_paid", "GAWEAP", "MTNK"])
                    and seen["ore_loaded"] < seen["ore_paid"] and end["paid_unload_ticks"] > 0,
        "scouting": len(values) == 4 and first("scout") is not None and first("scout_away") is not None
                    and first("scout") < first("scout_away") <= first("scout_visual")
                    and values[0] >= 144 and values[1] <= 100 and values[2] > 0,
        "offense": first("assault") is not None and shot is not None and shot >= first("assault")
                   and seen.get("tank_fire") is not None and own["kills"] > 0,
        "budget": bot["ops_p99"] <= 350000 and bot["ops_max"] <= 500000,
        "control": not bot["dropout"] and not bot["aided"] and bot["guard"]["policy"] == "StandardPlayer",
        "complete": row["result"] in ("win", "loss", "draw", "timeout"),
    }
    contact = args("contact")
    return dict(id=row["id"], opponent=slot["opponent"], seed=slot["seed"], start=slot["candidate_start"],
                map=board["file"], name=board["name"], outcome=row["result"], ticks=row["ticks"],
                final=row["final"], yard=seen.get("GACNST"), power=seen.get("GAPOWR"),
                barracks=seen.get("GAPILE"), refinery=seen.get("GAREFN"), miner=seen.get("CMIN"),
                loaded=seen.get("ore_loaded"), deposit=seen.get("ore_paid"), paid_ticks=end["paid_unload_ticks"],
                factory=seen.get("GAWEAP"), tank=seen.get("MTNK"), scout=first("scout"),
                scout_away=first("scout_away"), scout_visual=first("scout_visual"), found_base=first("found_base"),
                contact=first("contact"), contact_own_tanks=contact[0] if contact else None,
                contact_dogs=contact[1] if contact else None, contact_objects=contact[2] if contact else None,
                contact_cash=contact[3] if contact else None, intercept=first("intercept"),
                assault=first("assault"), assault_size=(args("assault") or [None])[0],
                first_fire=seen.get("tank_fire"), last_fire_frame=shot, peak_tanks=end["peak_tanks"],
                spent=own["spent"], low_power=end["low_power"], own_losses=own["units_lost"],
                buildings_lost=own["buildings_lost"], kills=own["kills"],
                observed_tanks=end["observed"].get("MTNK", 0), p99=bot["ops_p99"], peak=bot["ops_max"],
                guards=bot["guard"]["samples"], rejects=sum(k=="refused" for _,k,_ in events),
                status=checks, sha256=row["candidate"], frames=row["frames"])


def verify(root, supplements=(), all_replays=False):
    verify_log = read(root/"verified.json")
    env = read(root/"environment.json")
    module = root / CANDIDATE.name
    sha = digest(module)
    require(env["inputs"] == INPUT and env["options"] == audit.PROFILE, "unapproved source inputs")
    require(read(root/"module.json") == dict(wasm.inspect(module), sha256=sha), "module audit mismatch")
    require(verify_log["candidate"] == sha and tuple(verify_log["scheduled"]) == M1, "wrong schedule or build")
    bench = env["files"][str(SIM.relative_to(ROOT))]
    grouped = read(root/"results.json")
    require(tuple(r["id"] for r in grouped) == M1, "missing or duplicate schedule")
    paired = (root/"paired-test.txt").read_text(encoding="utf8")
    require("1 passed; 0 failed" in paired and all(f"scarlet variant {i}:" in paired for i in range(4)),
            "missing guest checks")
    repeats = {}
    for folder in (root, *supplements):
        if folder != root:
            origin = read(folder/"origin.json")
            require(origin["original"] == root.name and origin["results"] == digest(root/"results.json"),
                    "wrong supplemental proof")
        proof = read(folder/"verified.json")
        require(proof["candidate"] == sha, "mixed candidates")
        for r in proof["repeated"]:
            i = r["id"]
            require(i in M1 and i not in repeats, "duplicate replay")
            repeats[i] = (folder / f"repeat-{i:03}", r)
    require({1, 8, 14, 19} <= repeats.keys(), "missing key replays")
    if all_replays:
        require(set(M1) == repeats.keys(), "incomplete replay set")
    output = []
    for expected in grouped:
        n = expected["id"]
        src = root / f"{n:03}"
        row = verify_single(src, n, sha, bench, "round")
        require(row == expected, "aggregate mismatch")
        item = metrics(src, row)
        if n in repeats:
            folder, proof = repeats[n]
            other = verify_single(folder, n, sha, bench, "repeat")
            require(proof == {"id":n,"hash":row["final"], "frames":row["frames"],"ticks":row["ticks"]},
                    "wrong repeated run")
            for key in ("frames","candidate","final","result","ticks","opening","bots","end"):
                require(row[key] == other[key], f"{n} divergent {key}")
            cert = replay(folder, row)
            item.update(replay_sha256=cert["sha256"], replay=str((folder/"replay/match.json").relative_to(ROOT)))
        output.append(item)
    return output


def summary(data):
    return {opponent: dict(Counter(r["outcome"] for r in data if r["opponent"] == opponent))
            for opponent in ("vera", "skylyn")}


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("round", type=Path)
    parser.add_argument("proof", nargs="*", type=Path)
    parser.add_argument("--all-replays", action="store_true")
    args = parser.parse_args()
    rows = verify(args.round.resolve(), [s.resolve() for s in args.proof], args.all_replays)
    print(summary(rows), "ticks", sum(r["ticks"] for r in rows),
          "recomputed replay hashes",sum(r["ticks"] for r in rows if r.get("replay")))
    failed = {r["id"]: r["status"] for r in rows if not all(r["status"].values())}
    require(not failed, f"M1 gate failed {failed}")
    print("M1 evidence OK",rows[0]["sha256"])
