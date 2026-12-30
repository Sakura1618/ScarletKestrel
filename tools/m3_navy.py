"""Read-only outcome appendix for ship activity. Never used to select moves or set rewards."""
import argparse
from . import develop, m3_verify
from .m3_study import locate, observe
from .workspace import ROOT, save, require, digest

# Referee tallies only Computer1 creations. These three projectiles or planes
# are distinct records from player orders. No claim of damage, hits or kill credit.
CRAFT = {"CARRIER":"HORNET","DRED":"DMISL","BSUB":"CMISL"}
DOCK = {"A":"GAYARD","S":"NAYARD","Y":"YAYARD"}


def water_report(root):
    with develop.profiles():
        rows, result = m3_verify.audit_round(root)
    details = []
    for r in rows:
        k = r["key"]
        own = r["end"]["observed"]
        first = r["end"]["first"]
        harbor = DOCK[k[0]]
        log = observe(root/k)
        if not own.get(harbor):
            continue
        craft = {name:count for name,count in own.items() if name in [*CRAFT,"DEST","HYD"]}
        launches = {effect:own[effect] for unit,effect in CRAFT.items()
                    if unit in craft and effect in own and first[effect]>=first[unit]}
        cells = {(v[1],v[2]) for _,v in log["fleet"]}
        require(log["coast"] and any(v[1]>0 for _,v in log["coast"]),"no prior shoreline survey")
        details.append(dict(key=k,outcome=r["result"],ticks=r["ticks"],dock=harbor,
                            placement=first[harbor],vessels=craft,positions=len(cells),
                            attack_requests=len(log["salvo"]),rearming_samples=sum(v[4] for _,v in log["fleet"]),
                            own_launches=launches,guest=r["candidate"],stdout=r["stdout_sha256"]))
    return dict(batch=root.name,results=digest(root/"results.json"),total=result["total"],
                healthy=result["healthy"],with_shipyard=details)


if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("name")
    cli.add_argument("trials",nargs="+")
    a=cli.parse_args()
    require(a.name.isascii() and a.name.replace("-","").isalnum(), "invalid name")
    cases=[water_report(locate(s)) for s in a.trials]
    save(ROOT/"experiments/m3"/(a.name+".json"),cases)
    for case in cases:
        print(case["batch"],len(case["with_shipyard"]),"with legal shipyards")

