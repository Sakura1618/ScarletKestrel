"""Fail-closed referee. Receives stdout and frame records, never sends observations."""
import json
import re
from .workspace import CONFIG, INPUT, SKY, MANIFEST, require, digest, schedule

PROFILE = json.loads((CONFIG / "battle.json").read_bytes())
ZERO = set(MANIFEST["identity"]["require_zero_candidate_audit"])
BOT = re.compile(
    r"bot seat=(\d+) house=(\S+) launch_seat=(\d+) file=(.+?) sha256=([0-9a-f]{64}) "
    r"stopped=(yes|no) stop_tick=(\d+|-) frames=(\d+) ops_p50=(\d+) ops_p99=(\d+) "
    r"ops_max=(\d+) domains=(0x\w+) domains_seen=(0x\w+) reason=(.*)"
)
FIELDS = ("seat", "house", "launch", "file", "sha256", "stopped", "stop_tick", "frames",
          "ops_p50", "ops_p99", "ops_max", "domains", "domains_seen", "reason")


def one(lines, key):
    found = [s[len(key):] for s in lines if s.startswith(key)]
    require(len(found) == 1, f"missing or duplicate {key}")
    return found[0]


def rowset(rows, key):
    out = {r[key]: r for r in rows}
    require(len(out) == len(rows), f"duplicate {key}")
    return out


def roster(rows):
    by_name = rowset(rows, "name")
    require(set(by_name) == {"Watcher0", "Computer1", "Computer2"}, "unexpected participant")
    w = by_name["Watcher0"]
    require(w["observer"] and w["human"] and not w["objects"] and w["start_slot"] is None
            and not w["bot"] and w["spent"] == w["built"] == 0, "observer participated")
    return by_name


US_MIRROR = ((0, "Americans", "AMCV"),) * 2


def admission(lines, config, *, countries=US_MIRROR):
    slot, board = schedule(config["id"])
    launch, host, state = (json.loads(one(lines, k+" ")) for k in ("sk_launch", "sk_rules", "sk_open"))
    require(launch["mode"]["id"] == 1 and launch["mode"]["class"] == "Battle"
            and launch["mode"]["override_file"] == "MPBattleMD.ini", "wrong game mode")
    require(launch["selected_map_file"] == board["file"] and state["seed"] == slot["seed"], "wrong map/seed")
    require(launch["ai_player_count"] == len(launch["opponents"]) == 2 and len(launch["humans"]) == 1
            and launch["humans"][0]["role"] == "Observer", "wrong lobby")
    require(launch["options"] == PROFILE["launch_options"] and host == PROFILE["host"]
            and state["options"] == PROFILE["options"], "unapproved options")
    require(not any(launch.get(k) for k in ("mod_ai_slots", "original_ai_slots", "legacy_commander_slots",
                                           "previous_vera_slots")), "AI override")
    require(state["bot_budget"] == 500000 and state["player_bot_policy"], "budget or economy drift")
    for k in ("phobos", "npatch", "ares", "match_cheat", "automation", "fix_original_bugs", "building_queue",
              "per_factory_queues", "terrain_deformation"):
        require(state[k] is False, f"non-stock {k}")
    known = PROFILE["maps"].get(board["file"])
    require(known and all(state[k] == v for k, v in known.items()), "unfrozen map or rule hash")
    src = state["source"]
    require(src["kind"] == "mix" and src["logical_name"] == board["file"]
            and src["source_archive"].lower() in ("multimd.mix", "multi.mix")
            and src["payload_len"] == board["byte_length"] and src["source_sha256"] == board["source_sha256"]
            and state["effective_digest"] == board["effective_digest"], "not the registered retail MIX payload")
    seats = rowset(launch["bot_seats"], "raw_slot_index")
    expected = {}
    if config["candidate"]:
        expected[1] = (config["candidate"], config["sha256"], "StandardPlayer")
    if config["kind"] == "m3_self":
        require(slot["opponent"]=="vera" and config["candidate"]=="ScarletKestrel.wasm"
                and config.get("scored") is False and config.get("selfplay") is True,
                "invalid self-play mode")
        expected[2] = (config["candidate"],config["sha256"],"StandardPlayer")
    elif slot["opponent"] == "skylyn" or config["kind"] == "duel":
        expected[2] = (SKY.name, INPUT["skylyn_bot_sha256"], "Compatibility")
    require(set(seats) == set(expected), "unexpected bot seats")
    rows = roster(state["houses"])
    for n, start in enumerate((slot["candidate_start"], slot["opponent_start"]), 1):
        country, house_type, unit = countries[n-1]
        requested = launch["opponents"][n-1]
        require(requested["country"] == country, "wrong requested country")
        require(requested["start_position"] == {"Position": start} and requested["raw_slot_index"] == n
                and requested["difficulty"] == "Vera" and requested["team"] == "None"
                and not requested["country_random"], "wrong seat assignment")
        h = rows[f"Computer{n}"]
        spot = state["waypoints"][start]
        require(h["start_slot"] == start and spot == state["mp_starts"][str(start)]
                and h["objects"] == [[unit, *spot]], "actual start or force mismatch")
        require(not h["human"] and not h["defeated"] and not h["observer"] and h["country"] == house_type
                and h["credits"] == 10000 and h["spent"] == 0
                and h["profile"] == "Adaptive" and h["handicap"] ==
                {"income_cut": 0, "no_commander": False, "vera_seat": 0}, "handicap, opening or commander mismatch")
        if n in expected:
            name, sha, policy = expected[n]
            require(seats[n]["file"] == name and seats[n]["sha256"] == sha
                    and seats[n].get("policy", "Compatibility") == policy, "launch identity or policy")
            require(h["policy"] == policy and h["bot_row"] == n and h["bot"] and h["mask"] == 15
                    and h["player_economy"] and h["kind"] == "computer, bot", "actual runtime seat policy")
        else:
            require(not h["bot"] and h["mask"] == 0 and h["kind"] == "computer, VERA AI", "missing native VERA")
    return state, expected


def bot_outputs(lines, state, expected, ticks):
    guards = rowset([json.loads(x[9:]) for x in lines if x.startswith("sk_guard ")], "row")
    require(set(guards) == set(expected), "wrong guards")
    require(sum(x.startswith("bot ") for x in lines) == sum(x.startswith("bot_audit ") for x in lines)
            == len(expected), "missing bot or audit")
    data = {}
    for n, (name, sha, policy) in expected.items():
        match = BOT.fullmatch(f"bot seat={n} " + one(lines, f"bot seat={n} "))
        require(match, "malformed bot row")
        bot = dict(zip(FIELDS, match.groups()))
        for field in ("frames", "ops_p50", "ops_p99", "ops_max", "launch", "seat", "domains", "domains_seen"):
            bot[field] = int(bot[field], 0)
        require(bot["house"] == f"Computer{n}" and bot["launch"] == n+1 and bot["file"] == name
                and bot["sha256"] == sha, "wrong module")
        bot["stopped"] = bot["stopped"] == "yes"
        pairs = one(lines, f"bot_audit seat={n} ").split()
        counters = {k: int(v, 0) for k, v in (p.split("=") for p in pairs)}
        require(len(pairs) == 6 and set(counters) == ZERO, "incomplete counters")
        guard = guards[n]
        require(guard["samples"] == ticks + 1 and guard["policy"] == policy
                and guard["house"] == roster(state["houses"])[bot["house"]]["index"], "missing frame coverage")
        require(0 <= bot["ops_p50"] <= bot["ops_p99"] <= bot["ops_max"] <= 500000, "invalid ops")
        if bot["stopped"]:
            require(bot["stop_tick"].isdigit() and bot["frames"]+1 == int(bot["stop_tick"]) <= ticks
                    and bot["reason"] != "-", "unproven stop")
        else:
            require(bot["frames"] == ticks and bot["stop_tick"] == bot["reason"] == "-", "missing frames")
        bot.update(audit=counters, guard=guard,
                   aided=any(counters.values()) or guard["first_assistance"] is not None,
                   dropout=bot["stopped"] or any(guard[k] is not None for k in
                       ("first_loss", "first_missing", "first_policy_change"))
                   or guard["mask_intersection"] != 15 or bot["domains"] != 15 or bot["domains_seen"] != 15)
        data[str(n)] = bot
    return data


def adjudicate(decided, defeated, ticks, limit, bots):
    own, other = bots.get("1", {}), bots.get("2", {})
    if own.get("aided") or own.get("guard", {}).get("first_policy_change") is not None:
        return "disqualified"
    if own.get("dropout"):
        return "technical_loss"
    if other.get("dropout"):
        return "opponent_failure"
    if not decided:
        require(ticks == limit, "early cutoff")
        return "timeout"
    require(any(defeated), "decision with two survivors")
    if all(defeated):
        return "draw"
    return "loss" if defeated[0] else "win"


def check_frames(path, ticks, final):
    count = 0
    last = None
    with path.open("r", encoding="ascii") as f:
        for count, line in enumerate(f, 1):
            n, last, check = line.split()
            require(int(n) == count and re.fullmatch("[0-9a-f]{16}", last)
                    and re.fullmatch("[0-9a-f]{8}", check), "broken frame sequence")
    require(count == ticks and last == final, "frame hash mismatch")
    return digest(path)


def review(directory, config, *, countries=US_MIRROR):
    lines = (directory / "stdout.txt").read_text(encoding="utf8").splitlines()
    state, expected = admission(lines, config, countries=countries)
    end = json.loads(one(lines, "sk_result "))
    ticks, limit = end["ticks"], config["ticks"]
    require(0 < ticks <= limit <= 40000, "invalid tick count")
    final = one(lines,"final_hash=")
    frames = check_frames(directory / "frames.txt", ticks, final)
    rows = roster(end["houses"])
    require(rows["Watcher0"]["defeated"], "watcher did not sit out")
    bots = bot_outputs(lines, state, expected, ticks)
    defeated = [rows[f"Computer{n}"]["defeated"] for n in [1, 2]]
    result = adjudicate(end["decided"], defeated, ticks, limit, bots)
    if end["decided"]:
        left = one(lines, f"tick={ticks} match decided, left: ")
        require(all((f"Computer{n}" in left) != defeated[n-1] for n in (1, 2)), "winner discrepancy")
    else:
        require(not any(" match decided, left:" in x for x in lines), "inconsistent timeout")
    if config["kind"] in ("round", "repeat", "smoke", "m2", "m2_repeat", "m3", "m3_repeat"):
        require(any(re.fullmatch(r"module_log tick=1 ScarletKestrel\.wasm \(seat 2\): SK standard", x)
                    for x in lines) or result == "technical_loss", "candidate failed admission")
    return dict(id=config["id"], kind=config["kind"], candidate=config["sha256"], result=result,
                ticks=ticks, final=final, frames=frames, opening=state, end=end, bots=bots,
                stdout_sha256=digest(directory / "stdout.txt"), stderr_sha256=digest(directory / "stderr.txt"))
