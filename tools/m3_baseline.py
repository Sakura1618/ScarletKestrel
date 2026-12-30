"""Verify P56 from its immutable Git object and compare the observed US mirror."""
from argparse import ArgumentParser
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
import subprocess
import tarfile

from . import m2_verify, m3, m3_verify, verify_p56
from .verify import read, player_events
from .workspace import ROOT, check, require, digest, CANDIDATE, output, save, SIM, SKY

PIN = "9feddabe41f79326d7ed1857875c96f338f9a574"
TAG = "v0.2.1-m2plus"
RELEASE = ROOT/"artifacts/0.2.1"
EXTRA = frozenset({"industry","side","ranks","spotted","sites","coast","minerals","civic","threat","raiders","defenses"})


def champion():
    require(output(["git","rev-parse",TAG+"^{commit}"])==PIN,"P56 tag moved")
    receipt = read(RELEASE/"receipt.json")
    require(receipt["receipt_sha256"]==verify_p56.checksum(receipt),"changed P56 receipt")
    require(receipt["module"]["sha256"]==m3.P56 and receipt["frame_checks"]==969383,"P56 drift")
    require(output(["git","rev-parse",receipt["source_tag"]+"^{commit}"])==receipt["source_commit"],
            "strategy tag moved")
    require(receipt["score"]==m3.P56_RUN.name,"wrong P56 match set")
    check(RELEASE/CANDIDATE.name,m3.P56)
    check(m3.P56_RUN/CANDIDATE.name,m3.P56)
    check(m3.P56_RUN/"results.json",receipt["aggregate_sha256"])
    proof = ROOT/"runs"/receipt["proof"]
    check(proof/"verified.json",receipt["proof_sha256"])
    check(SIM,receipt["bench_sha256"])
    check(SKY,receipt["opponent_sha256"])
    # Match the historical receipt against the release tree. Current source is expected to evolve.
    buf = subprocess.check_output(["git","archive","--format=tar",PIN],cwd=ROOT)
    with tarfile.open(mode="r:",fileobj=BytesIO(buf)) as archive:
        def data(name):
            member = archive.getmember(name)
            require(member.isfile(),"not a regular tagged file")
            return archive.extractfile(member).read()
        require(json.loads(data("artifacts/0.2.1/receipt.json"))==receipt,"different tagged receipt")
        for name,signature in receipt["files"].items():
            require(sha256(data(Path(name).as_posix())).hexdigest()==signature,"tag mismatch "+name)
    require(m2_verify.verify(m3.P56_RUN,proof=proof,full=True)==receipt["tally"],"invalid P56 score")
    return dict(tag=TAG,commit=PIN,sha256=m3.P56,files=len(receipt["files"]),tally=receipt["tally"])


def compare(root):
    m3_verify.verify(root)
    rows={r["key"]:r for r in read(root/"results.json") if r["key"].startswith("AA")}
    require(set(rows)==set(m3.select("AA","all")),"full mirror required")
    result=[]
    for original in read(m3.P56_RUN/"results.json"):
        n=f'{original["id"]:03}'
        row=rows["AA"+n]
        expected=list(player_events(m3.P56_RUN/n))
        actual=[e for e in player_events(root/("AA"+n)) if e[1] not in EXTRA]
        first=next((v for v,(a,b) in enumerate(zip(expected,actual)) if a!=b),min(len(expected),len(actual)))
        result.append(dict(key="AA"+n,baseline=original["ticks"],actual=row["ticks"],
                           result=row["result"],events_equal=expected==actual,
                           first_event_difference=None if expected==actual else dict(
                               at=first,baseline=expected[first:first+1],trial=actual[first:first+1])))
    return dict(batch=root.name,sha256=digest(root/CANDIDATE.name),omitted=sorted(EXTRA),
                wins=sum(r["result"]=="win" for r in result),
                same_ticks=sum(r["baseline"]==r["actual"] for r in result),
                same_events=sum(r["events_equal"] for r in result),games=result)


if __name__=="__main__":
    cli=ArgumentParser()
    cli.add_argument("round",type=Path,nargs="?")
    cli.add_argument("--save",type=Path)
    a=cli.parse_args()
    proof=dict(p56=champion())
    print(proof["p56"],flush=True)
    if a.round:
        proof["mirror"]=compare(a.round.resolve())
        print({k:v for k,v in proof["mirror"].items() if k!="games"})
    if a.save:
        save(a.save,proof)

