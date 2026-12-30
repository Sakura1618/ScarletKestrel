"""Audit and preserve M2 reinforcement batches without modifying the original M2 report."""
from argparse import ArgumentParser
import csv
from pathlib import Path
import re

from . import develop, evidence, ledger, m2_verify
from .verify import read, player_events
from .workspace import ROOT, digest, require, save


BASE = ROOT / "experiments/m2plus"
STORE = BASE / "archives"
PATTERN = re.compile(r"^m2-p(\d{2,3})(?:[a-z]|-).*")
REFERENCE = "m2-e29-full-20261230T103901332808Z"


def trials(start=0, end=999):
    rows = []
    for p in (ROOT / "runs").glob("m2-p*"):
        tag = PATTERN.fullmatch(p.name)
        if tag and start <= int(tag[1]) <= end:
            require((p / "results.json").is_file(), f"unfinished experiment {p.name}")
            rows.append(p)
    require(rows, "empty trial selection")
    return sorted(rows, key=lambda p: p.name[-22:])


def verdicts(run):
    return {r["id"]: r["result"] for r in read(run / "results.json")}


def compare(before, after):
    """Compare on the exact same planned IDs. Keep denominators and failures explicit."""
    require(after and set(after) <= set(before), "non-overlapping schedule")
    gain = [i for i, outcome in after.items() if before[i] != "win" and outcome == "win"]
    lost = [i for i, outcome in after.items() if before[i] == "win" and outcome != "win"]
    return {"new_wins": sorted(gain), "wins_lost": sorted(lost)}


def compare_clean(raw, cleaned):
    ignored = {"trace", "seen", "own"}
    def events(run, number):
        return [x for x in player_events(run / f"{number:03}") if x[1] not in ignored]
    first = read(raw / "results.json")
    second = read(cleaned / "results.json")
    require(tuple(r["id"] for r in first) == develop.ALL, "need complete reference")
    for a, b in zip(first, second, strict=True):
        n = a["id"]
        for key in ("id", "result", "ticks", "end"):
            require(a[key] == b[key], f"clean build differs at {n} {key}")
        require(events(raw, n) == events(cleaned, n), f"seat event mismatch at {n}")
    return dict(reference=raw.name, cleaned=cleaned.name, games=len(second),
                ignored_events=sorted(ignored), equal=["id", "outcome", "ticks", "end", "player_events"])


def reaudit(folders):
    out = []
    baseline = verdicts(ROOT / "runs" / REFERENCE)
    with develop.profiles():
        for root in folders:
            rows, summary = m2_verify.audit_round(root)
            result = {r["id"]: r["result"] for r in rows}
            out.append(dict(run=root.name, module=digest(root / "ScarletKestrel.wasm"),
                            summary=summary, versus_E29=compare(baseline, result),
                            cases=len(rows), results_sha256=digest(root / "results.json"),
                            non_wins={i:v for i,v in result.items() if v!="win"}))
    return out


def write_register(folders):
    rows = [ledger.collect(f) for f in folders]
    require(len(set(r["name"] for r in rows))==len(rows), "duplicate trial name")
    record = BASE / "reaudit.json"
    table = BASE / "trials.csv"
    require(not record.exists() and not table.exists(), "register already exists")
    runs = reaudit(folders)
    totals = dict(batches=len(rows), cases=sum(r["cases"] for r in rows),
                  ticks=sum(r["steps"] for r in rows),
                  opponent_failures=sum(r["skylyn_opponent_failure"] for r in rows),
                  technical_losses=sum(r[k+"_technical_loss"] for r in rows for k in ("vera","skylyn")),
                  violations=sum(r["violations"] for r in rows))
    save(record, dict(totals=totals, batches=runs))
    with table.open("x", encoding="utf-8-sig", newline="") as f:
        output = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        output.writeheader()
        output.writerows(rows)
    print(totals)


def archive(label, folders):
    STORE.mkdir(parents=True,exist_ok=True)
    print(label, len(folders), "batches", flush=True)
    evidence.preserve(label, folders, store=STORE)


def check_all():
    manifests = sorted(STORE.glob("*.json"))
    used = set()
    verified = 0
    packages = []
    for path in manifests:
        evidence.check_archive(path, raw=True)
        data=read(path)
        keys=set(data["files"])
        require(not keys.intersection(used), "duplicate evidence path")
        used.update(keys)
        verified+=len(keys)
        packages.append(dict(name=data["archive"], sha256=data["sha256"], files=len(keys)))
    folders = trials()
    expected = {p.relative_to(ROOT).as_posix() for f in folders for p in evidence.files(f)}
    require(expected <= used, "unarchived trials")
    for proof in (ROOT / "runs").glob("m2-proof-*"):
        if (proof / "origin.json").exists() and PATTERN.fullmatch(read(proof / "origin.json")["root"]):
            require((proof / "verified.json").exists(), "unfinished proof")
            expected.update(p.relative_to(ROOT).as_posix() for p in evidence.files(proof))
    require(used == expected, "missing proof or unexpected files")
    result = dict(packages=packages, files=verified, trials=len(folders))
    print("Checked", verified, "files in", len(packages), "archives")
    return result


if __name__=="__main__":
    parser=ArgumentParser()
    args=parser.add_subparsers(dest="action",required=True)
    freeze=args.add_parser("freeze")
    freeze.add_argument("start",type=int)
    freeze.add_argument("end",type=int)
    proof=args.add_parser("proof")
    proof.add_argument("path",type=Path)
    args.add_parser("register")
    args.add_parser("check")
    cfg=parser.parse_args()
    if cfg.action=="freeze":
        archive(f"p{cfg.start:02}-p{cfg.end:02}",trials(cfg.start,cfg.end))
    elif cfg.action=="proof":
        dest=cfg.path.resolve()
        scored=ROOT / "runs" / read(dest/"origin.json")["root"]
        match=PATTERN.fullmatch(scored.name)
        require(match and scored.resolve().parent==(ROOT/"runs").resolve(), "wrong proof family")
        m2_verify.verify(scored,proof=dest)
        archive(f"proof-p{match[1]}",[dest])
    elif cfg.action=="register":
        write_register(trials())
    elif cfg.action=="check":
        check_all()
