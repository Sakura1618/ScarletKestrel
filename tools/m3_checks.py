"""Independent receipt checks for M3 probes, ship evidence and the offline report."""
import csv
from hashlib import sha256
from io import StringIO
import json
import os
from pathlib import Path
import subprocess

from . import m3, m3_admit, m3_capacity, m3_cross, m3_hidden, m3_report, wasm
from .verify import read
from .workspace import (ROOT, ENGINE, CANDIDATE, SOURCES, require, digest, check)


def synthetic_hash(fragment):
    src=subprocess.check_output(["git","show","HEAD:"+m3_hidden.UNIT.as_posix()],cwd=ENGINE)
    return sha256((src.decode("utf8").rstrip()+fragment).encode("utf8")).hexdigest()


def hidden_result(dest,module):
    check(dest/CANDIDATE.name,digest(module))
    log=dest/"host.txt"
    content=log.read_text("utf8",errors="replace")
    require("3 passed; 0 failed" in content,"missing controlled comparisons")
    expected=m3_cross.command()
    expected[expected.index(m3_cross.TEST)]="scarlet_m3_visibility"
    require(read(dest/"cmd.json")==expected,"unexpected host test command")
    for side in range(3):
        for case in range(5):
            require(content.count(f"M3 family {side} variant {case}: 10 ordered samples")==1,
                    "incomplete host log")
    result=dict(module=digest(module),wasm=wasm.inspect(module),engine=SOURCES["engine"]["commit"],
                test_sha256=synthetic_hash(m3_hidden.fixture()),log_sha256=digest(log),
                driver=digest(m3_hidden.__file__),families=3,scenarios=15,samples=150)
    require(result==read(dest/"verified.json"),"isolated host receipt mismatch")
    return result


def cross_result(dest,module):
    expected=synthetic_hash("\n\n"+m3_cross.CASE.read_text("utf8"))
    data=m3_cross.metadata(dest,module,expected)
    require(data==read(dest/"verified.json"),"cross-observation receipt mismatch")
    return data


def probes(admission,hidden,cross,module):
    gate=m3_admit.validate(admission)
    require(json.loads(json.dumps(gate))==read(admission/"verified.json"),"admission receipt mismatch")
    return dict(permissions=len(gate["checks"]),admission=digest(admission/"verified.json"),
                families=hidden_result(hidden,module),contacts=cross_result(cross,module),
                capacity=m3_capacity.validate(cross))


def interface(receipts,proof,reference):
    widths=[1400,1024,740,390,320]
    require([r["width"] for r in receipts]==widths,"missing viewport")
    count=len(m3.FULL)
    links=count*(4+3*int(proof)+int(reference))+4
    require(all(r["cases"]==count and r["links"]==links and not r["errors"] for r in receipts),
            "incomplete interactive report")
    return links


def report(folder,score,proof,record):
    """Regenerate the exported rows and markup in memory. Never edit an existing report."""
    summary=read(folder/"summary.json")
    rows=[m3_report.compact(r,score) for r in read(score/"results.json")]
    baseline=None
    if summary["base"]:
        baseline=(ROOT/"runs"/summary["base"]).resolve()
        require(baseline.parent==ROOT/"runs" and baseline.name.startswith("m3-c"),"invalid report baseline")
        prior=read(baseline/"results.json")
        require([r["key"] for r in prior]==list(m3.FULL),"incomplete comparison matrix")
        for prev,cur in zip(prior,rows):
            cur.update(prior=prev["result"],prior_ticks=prev["ticks"])
    meta=dict(source=score.name,sha256=digest(score/CANDIDATE.name),healthy=record["tally"]["healthy"],
              source_commit=record["strategy"],runner_commit=record["runner"],results=digest(score/"results.json"),
              proof=proof.name if proof else None,base=baseline.name if baseline else None,
              label=read(score/"m3.json")["label"],stats=m3_report.standings(rows))
    require(meta==summary,"report summary mismatch")
    relative=lambda p:Path(os.path.relpath(p,folder)).as_posix() if p else None
    data=dict(meta=meta,rows=rows,paths=dict(source=relative(score),proof=relative(proof),base=relative(baseline),
              log=relative(m3_report.BASE/"README.md"),design=relative(ROOT/"docs/M3.md")))
    text=json.dumps(data,ensure_ascii=False,separators=(",",":")).replace("<","\\u003c")
    page=(ROOT/"tools/m3_page.html").read_text("utf8")
    require(page.count("__MATRIX__")==1 and page.replace("__MATRIX__",text)==(folder/"index.html").read_text("utf8"),
            "interactive page is stale or modified")
    csv_file=StringIO()
    writer=csv.DictWriter(csv_file,fieldnames=list(rows[0]),lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    require(csv_file.getvalue().encode("utf-8-sig")==(folder/"matches.csv").read_bytes(),"CSV mismatch")
    return {name:digest(folder/name) for name in ["index.html","matches.csv","summary.json"]}
