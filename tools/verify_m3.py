"""Seal or re-read the local M3 development release. No publishing or game installation."""
import argparse
import json
from pathlib import Path
import re
import shutil

from . import (build, evidence, m3, m3_baseline, m3_checks, m3_ledger, m3_navy,
               m3_provenance, m3_quality, m3_rebuild, m3_supply, verify_p56, wasm)
from .verify import read
from .workspace import (ROOT, CANDIDATE, LAB, SKY, SIM, DEV, CONFIG, digest, check, require, save,
                        stamp, verify_retail)

BASE=m3_ledger.BASE
ARCHIVES=m3_ledger.STORE
VERSION="0.3.0"
RELEASE=ROOT/"artifacts"/VERSION


def child(root,name,pattern):
    require(type(name) is str and re.fullmatch(pattern,name),"unexpected evidence identifier")
    loc=(root/name).resolve()
    require(loc.parent==root.resolve() and loc.name==name,"redirected evidence")
    return loc


def run(name,kind):
    return child(ROOT/"runs",name,r"m3-"+kind+r"-[0-9]{8}T[0-9]{12}Z")


def resolve(spec):
    required={"score","proof","tag","hidden","cross","admission","report","ui"}
    require(required<=set(spec)<=required|{"supply","quality"},"wrong seal inputs")
    require(re.fullmatch(r"m3-c[0-9]+",spec["tag"]),"expected a local M3 tactic tag")
    require(spec["score"].startswith(spec["tag"]+"-matrix-"),"score label differs from strategy tag")
    return dict(score=run(spec["score"],r"c[0-9]+-matrix"),proof=run(spec["proof"],"proof"),
                hidden=run(spec["hidden"],"hidden"),cross=run(spec["cross"],"cross"),
                admission=run(spec["admission"],"admission"),
                supply=run(spec["supply"],"supply") if "supply" in spec else None,
                quality=run(spec["quality"],"quality") if "quality" in spec else None,
                report=child(BASE,spec["report"],r"[a-z][a-z0-9-]+"),
                ui=child(BASE,spec["ui"],r"[a-z0-9-]+\.json"),tag=spec["tag"])


def diagnostics(*,raw=False):
    """Inventory unscored probes and historical replay packages separately."""
    covered=set()
    history={}
    for index in sorted(ARCHIVES.glob("*.json")):
        if re.fullmatch(r"c[0-9]+-c[0-9]+|release-c[0-9]+-matrix",index.stem):
            continue
        require(re.fullmatch(r"(capacity|disguise|fleet|isolation|proof|supply|quality)-c[0-9]+|hidden-early",index.stem),
                "unrecognized diagnostic archive")
        inventory=read(index)
        require(inventory["archive"]==index.with_suffix(".zip").name,"wrong diagnostic inventory")
        names=set()
        for key in inventory["files"]:
            parts=Path(key).parts
            require(len(parts)>2 and parts[0]=="runs" and ".." not in parts and
                    re.fullmatch(r"m3-(cross|hidden|fleet|proof|supply|quality)-[0-9]{8}T[0-9]{12}Z",parts[1]),
                    "invalid diagnostic run")
            names.add(parts[1])
        require(names and covered.isdisjoint(names),"missing or repeated diagnostic run")
        covered.update(names)
        if raw:
            evidence.check_archive(index,raw=True)
            expected={f.relative_to(ROOT).as_posix() for name in names for f in evidence.files(ROOT/"runs"/name)}
            require(expected==set(inventory["files"]),"incomplete diagnostic archive")
        history[index.name]=dict(index=digest(index),sha256=inventory["sha256"],runs=sorted(names),
                                 files=len(inventory["files"]))
    return history,covered


def archive_coverage(score,extra,*,raw=False,seal=False):
    """All indexed experiment packages, plus the current release's replay and test evidence."""
    history=m3_ledger.verified_index()
    seen=set()
    count=0
    group=None
    for pack in history["packages"]:
        name=pack["name"]
        require(re.fullmatch(r"c\d+-c\d+\.zip",name),"unknown study name")
        key=Path(name).stem+".json"
        index=ARCHIVES/key
        records=m3_ledger.RECORDS/key
        check(index,pack["index"])
        check(records,pack["record"])
        manifest=read(index)
        require(manifest["archive"]==name and manifest["sha256"]==pack["sha256"]
                and len(manifest["files"])==pack["files"],"archive index drift")
        rows=read(records)
        listed={Path(k).parts[1] for k in manifest["files"]}
        require(listed=={r["run"] for r in rows} and len(rows)==len(listed)
                and not seen.intersection(listed),"study inventory mismatch")
        seen.update(listed)
        count+=sum(r["summary"]["total"] for r in rows)
        if score.name in listed:
            s=next(r for r in rows if r["run"]==score.name)
            require(s["summary"]==read(score/"score.json") and s["results"]==digest(score/"results.json")
                    and s["sha256"]==digest(score/CANDIDATE.name),"release round absent from ledger")
            group=key
        if raw:
            evidence.check_archive(index,raw=True)
    require(group and count==history["totals"]["games"] and len(seen)==history["totals"]["batches"],
            "missing experiment coverage")
    appendix,others=diagnostics(raw=raw)
    supplemental={folder.name for folder in extra}
    require(others.isdisjoint(supplemental),"duplicate diagnostic and release runs")
    if seal:
        all_runs={p.name for p in (ROOT/"runs").glob("m3-*") if p.is_dir()}
        require(all_runs==seen|others|supplemental,"unarchived M3 experiments")
    extra_name="release-"+read(score/"m3.json")["label"]
    extra_idx=ARCHIVES/(extra_name+".json")
    if seal and not extra_idx.exists():
        evidence.preserve(extra_name,extra,store=ARCHIVES)
    support=read(extra_idx)
    expected={p.relative_to(ROOT).as_posix():digest(p) for folder in extra for p in evidence.files(folder)}
    require(support["archive"]==extra_name+".zip" and support["files"]==expected,
            "supplementary evidence mismatch")
    if raw:
        evidence.check_archive(extra_idx,raw=True)
    return dict(scores=group,diagnostics=appendix,supplement=extra_idx.name,checksum=digest(extra_idx),totals=history["totals"],
                inventory=digest(BASE/"inventory.json"),ledger=digest(BASE/"trials.csv"))


def describe(spec,*,archives=False,seal=False,rebuild=False):
    paths=resolve(spec)
    score,proof=paths["score"],paths["proof"]
    module=score/CANDIDATE.name
    verify_retail()
    build.validate_sources()
    record=m3_provenance.verify(score,paths["tag"],proof=proof,unified=True,live=True)
    rows=read(score/"results.json")
    tally=record["tally"]
    require(tally["full"] and tally["mirror_wins"]==96 and tally["healthy"],"release ineligible")
    require({d.name for d in proof.iterdir() if d.is_dir()}=={"runner"}|{"repeat-"+k for k in m3.FULL},
            "incomplete or unrelated proof members")
    pairs={pair:{op:tally["counts"][pair][op].get("win",0) for op in ("vera","skylyn")} for pair in m3.PAIRS}
    totals={op:sum(row[op] for row in pairs.values()) for op in ("vera","skylyn")}
    guards=sum(r["bots"]["1"]["guard"]["samples"] for r in rows)
    require(sum(totals.values())==tally["wins"] and guards==tally["ticks"]+864,"aggregate mismatch")
    checks=m3_checks.probes(paths["admission"],paths["hidden"],paths["cross"],module)
    publication=m3_checks.report(paths["report"],score,proof,record)
    ui=read(paths["ui"])
    per_width=m3_checks.interface(ui,True,bool(read(paths["report"]/"summary.json")["base"]))
    reference=m3_baseline.champion()
    mirror=m3_baseline.compare(score)
    require(mirror["wins"]==96,"American mirror regression")
    sea=m3_navy.water_report(score)
    if rebuild:
        m3_rebuild.rebuild(score)
    extra=[proof,paths["hidden"],paths["cross"],paths["admission"]]
    if paths["supply"] is not None:
        checks["supply"]=m3_supply.validate(paths["supply"],module)
        extra.append(paths["supply"])
    if paths["quality"] is not None:
        checks["regression"]=m3_quality.validate(paths["quality"],paths["tag"],module)
        extra.append(paths["quality"])
    history=archive_coverage(score,extra,raw=archives,seal=seal)
    summary=dict(version=VERSION,stage="M3",scope="development",maps=sorted(DEV),inputs=spec,
                provenance=record,module=dict(wasm.inspect(module),sha256=digest(module)),
                bench=digest(SIM),skylyn=digest(SKY),schedule=digest(CONFIG/"development.json"),
                hosts=checks,champion=reference,mirror=mirror,navy=sea,
                pairs=pairs,totals=totals,frame_checks=tally["ticks"],guards=guards,
                report=publication,ui=digest(paths["ui"]),links=per_width,history=history)
    # Tuples in the raw event traces use JSON arrays in the receipt.
    return json.loads(json.dumps(summary))


def seal(spec):
    require(not RELEASE.exists(),"release already exists")
    info=describe(spec,archives=True,seal=True,rebuild=True)
    stage=LAB/"scratch"/("m3-package-"+stamp())
    stage.mkdir()
    score=resolve(spec)["score"]
    shutil.copyfile(score/CANDIDATE.name,stage/CANDIDATE.name)
    check(stage/CANDIDATE.name,info["module"]["sha256"])
    info["receipt_sha256"]=verify_p56.checksum(info)
    save(stage/"receipt.json",info)
    require(read(stage/"receipt.json")==info,"receipt write failed")
    require(not RELEASE.exists(),"release collision")
    stage.rename(RELEASE)
    return info


def verify(*,archives=False,rebuild=False):
    receipt=read(RELEASE/"receipt.json")
    require(receipt["receipt_sha256"]==verify_p56.checksum(receipt),"receipt digest mismatch")
    check(RELEASE/CANDIDATE.name,receipt["module"]["sha256"])
    expected=describe(receipt["inputs"],archives=archives,rebuild=rebuild)
    require(receipt==dict(expected,receipt_sha256=receipt["receipt_sha256"]),"release mismatch")
    return receipt


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("--seal",type=Path,help="new local development release from reviewed evidence inputs")
    cli.add_argument("--archives",action="store_true",help="also read all compressed evidence and original files")
    cli.add_argument("--rebuild",action="store_true",help="recompile in a new empty Cargo target")
    args=cli.parse_args()
    info=seal(read(args.seal)) if args.seal else verify(archives=args.archives,rebuild=args.rebuild)
    print(info["version"],info["module"]["sha256"],info["totals"],info["frame_checks"],"ticks")
