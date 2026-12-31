"""Bounded experiments. Copy source once per search and retain every parameter trial."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess

from . import m3, sweep
from .build import RUST
from .m3_rebuild import relocate
from .workspace import LAB, ROOT, stamp, save, require

BOUNDS = dict(sweep.RANGES, BARRACKS=(1,7), HOME_RIFLES=(0,50), FIELD_RIFLES=(0,250),
              COLUMN=(3,18), MINERS=(1,4), SCREEN=(0,8), FIRST_SQUAD=(5,55), SCOUTS=(0,6),
              FOREIGN_LIMIT=(20,170), PUSH_UNTIL=(0,25000), SUPPRESSION=(9,100),
              FIRE_TEAM=(1,30), VOLLEY_FRAMES=(12,168), ENGINEERS=(0,5), WELL_ENGINEERS=(0,5), WELL_INFANTRY=(12,75), INFILTRATE=(0,95), ENGINEER_RESERVE=(0,2400), ENGINEER_GAP=(0,32),
              CAPTURE_D2=(64,20000), FIRST_RAID=(0,1), FIELD_CREW=(0,1), RETREAT_COUNT=(0,16), REJOIN_COUNT=(5,40), REBUILD_WAIT=(600,9000), CREW_AFTER=(0,55), YARD_WEIGHT=(0,10000),
              NAVY_AFTER=(0,40000), SHIPS=(0,4), HEAVY_FLEET=(0,1), FLEET_FIRST=(0,1), DOCK_PATIENCE=(0,30),
              FLIGHT=(0,1), AIR_SCREEN=(0,10), BOMBERS=(1,12), AIR_PERIOD=(24,300),
              SPECIALISTS=(0,14), SPECIAL_AFTER=(0,45), EARLY_REFINERIES=(1,4), DRONES=(0,20),
              ORE_FIRST=(0,3), WAIT_MINES=(0,3), WALK=(0,1), SCOUT_DEADLINE=(2500,8000),
              OFFSET=(6,48), BYPASS_OFFSET=(6,48), SETBACK=(0,50), FORM_UP=(1,40), WHEEL=(0,3), FREE_FIRE=(0,1),
              ESCORT_COUNT=(0,5), KEEP_MINING=(0,4), DEPART=(0,65), CONVOY_FRAMES=(600,20000),
              RICH_MINES=(0,1), OVERLAP=(0,2000), CHARGE=(0,180), DRIVE=(12,144), BATTERY=(0,6), ESCORTS=(0,10), BATTERY_AFTER=(0,12),
              ALLIED_PUSH=(0,18000), YURI_PUSH=(0,24000), YURI_HOME=(0,35), YURI_FIELD=(0,200),
              YURI_SQUAD=(5,55), SOVIET_WHEEL=(0,3), YURI_WHEEL=(0,3), MARKSMEN=(0,8), TRAIN_AFTER=(1,36),
              PARAS=(0,1), BREACHERS=(0,1), READY_TEAM=(12,200), ALLIED_MINES=(1,3), WELL_REFINERIES=(1,3), WELL_SQUAD=(8,38), WELL_RADIUS2=(10,50), SCREEN_RADIUS2=(10,50), SCREEN_SQUAD=(8,38), GI_RESERVE=(5,55), ALLIED_RESUME=(2000,8600),
              SIGHT_RANGE=(0,1), GI_FIRE=(0,2), MARGIN=(0,12), MIX_AT=(0,5),
              ALLIED_MIX=(0,5),YURI_MIX=(0,5),YURI_MIX_HEAVY=(0,5),
              OIL_LIMIT=(0,4), OIL_RANGE=(64,2400), OIL_HOLD=(0,1),
              TOWERS=(0,5), STAND_UNTIL=(0,15000), FRONT=(2,14), COUNTER=(0,1),
              AIM_STYLE=(0,4), LEAD=(0,24), VOLLEYS=(1,8), SPREAD=(0,25), REJOIN=(5,36), SHARE=(2,8), FAN_ORDERS=(1,200),
              YURI_BARRACKS=(1,4), YURI_REINFORCE=(1,5), YURI_MINES=(1,5), REPLAN_UNTIL=(0,6000), REPLACE_BY=(0,21000),
              ARMOR_LEAD=(0,8), FOOT_SCREEN=(2,48), SUPPORT_RESUME=(0,12),
              YURI_REPLACE=(0,19000), SOVIET_REPLACE=(0,21000), RUSH_SQUAD=(6,60), COVERED_GROUP=(18,58), SCREEN_MODE=(1,2), COLUMN_AIM=(0,7), RELIEF_FUND=(0,5000), HEAVY_CONTACTS=(1,5), ARMED_MINERS=(0,5), ARMOR_CONFIRM=(0,900), OBJECTIVE_ONLY=(0,1), MOTOR=(0,4), MOTOR_AFTER=(15,70), MOTOR_LIMIT=(1,8), MOTOR_UNTIL=(7200,22000), MOTOR_RESERVE=(25,65), TRACKS=(0,4), PLATOON_GAP=(0,26), PLATOON_SHARE=(15,85), PLATOON_ENTRY=(0,3), TRACK_PERIOD=(12,120), TRACK_FOCUS=(16,100), TRACK_DISTANCE=(1,25), TRACK_STEP=(1,6), INCLUDE_MINERS=(0,1), MASS_PERCENT=(0,225), MASS_STYLE=(0,2), ADVANCE_GROUP=(12,48), PIVOT_GROUP=(12,48), REINFORCED_GROUP=(12,52), RUSH_MINES=(1,4), RUSH_END=(0,25000), RUSH_LIMIT=(0,270), FAST_SCREEN=(0,14), FAST_AFTER=(0,50), SCREEN_DELAY=(0,1450), AIRDROP_AFTER=(0,45), LANDING=(0,25), ARMOR_RESERVE=(0,15000), THICK_LINE=(0,12),
              CLEAR_DELAY=(0,1200), RELIEF=(0,16), AFTER_BREACH=(0,1), BLIND=(0,4), MUSTER_GAP=(0,24), MUSTER_SHARE=(15,90), GROUND_MINES=(0,3), HARVEST_MIN=(0,1500),
              CLONES=(0,7), PSI_NEAR=(0,12), CONTROL_RADIUS=(16,196), RHINO_RESERVE=(0,4000), OCCUPY=(0,12), QUARTER_RANGE=(6,55),
              KITE_RADIUS=(0,49), KITE_LENGTH=(1,6), MAX_STEPS=(0,26), WOUNDED=(0,95),
              EARLY_WARNING=(0,1), PIN_FIRE=(0,1), IGNORE_POST=(0,1), EMERGENCY=(0,3),
              GUNS=(0,12),GUN_END=(4000,17000), GUN_LEAD=(1,10), GUN_FOCUS=(0,120), DEVELOP=(0,3), ECON_MINES=(1,5),
              INTERCEPTORS=(0,5), COUNTER_PUSH=(6200,17000), MILITIA=(5,24), LIQUIDATE=(0,40), REPLACEMENT_CAP=(50,600), REINFORCED_SQUAD=(8,52), ROCKETS=(0,22), PATROL=(1,8), FLIGHT_ROLE=(1,4),
              PRIORITY=(0,7), FOCUS_FRAMES=(12,120), FIRE_MARGIN=(30,240), RUN_UP=(0,22), REST=(0,2), CLASSIFY=(0,1), URBAN_SQUAD=(0,51), URBAN_ROUTE=(0,3), OPEN_STYLE=(0,2), TOWN_STYLE=(0,2), RAID_GROUP=(25,48), RAID_STYLE=(0,2), ARMED_LINE=(0,5), HARD_GROUP=(18,48), MUSTER_DANGER=(1,20), HARD_DANGER=(1,20), HARD_GAP=(0,26), HARD_SHARE=(15,85), HARD_STYLE=(0,2), SHELTER_WEIGHT=(0,190), STALL_DELAY=(0,900), STALL_MIN=(0,1900), BRAWL=(0,2), BRAWL_REPLAN=(0,1), BRAWL_OIL=(0,1), CONSCRIPT_OIL=(0,2), YURI_WELL=(0,1), WELL_SCREEN=(0,48), OIL_AFTER=(0,65), LATE_PRESSURE=(0,2), INITIATE_GROUP=(8,48), INITIATE_GAP=(0,20), INITIATE_ROUTE=(0,3), INITIATE_FIRE=(0,7), BUILDUP_GROUP=(12,45), BUILDUP_FIRE=(0,7), GUARDIANS=(0,8), GUARD_AFTER=(10,60), GUARD_GAP=(0,12), GUARD_CASH=(0,2000), GUARD_TARGET=(0,2))


def tune(text, params):
    require(type(params) is dict and params, "nonempty settings required")
    for name, value in sorted(params.items()):
        lo, hi = BOUNDS[name]
        require(type(value) is int and lo<=value<=hi and (name!="DEPLOY_PERIOD" or value%12==0),
                "parameter outside search range")
        text, n = re.subn(r"(pub const "+name+r":\s*\w+\s*=\s*)\d+;",lambda m:m[1]+str(value)+";",text)
        require(n==1, "ambiguous or missing "+name)
    return text


def series(label,groups,ids,variants,change,jobs,code=ROOT/"bot"):
    require(re.fullmatch(r"[a-z][a-z0-9-]{1,36}",label) and variants and change.strip(), "empty search")
    m3.select(groups,ids)
    root = LAB/"sweeps"/("m3-"+label+"-"+stamp())
    bot = root/"bot"
    shutil.copytree(code,bot,ignore=shutil.ignore_patterns("target"))
    relocate(bot)
    path = bot/"src/tuning.rs"
    original = path.read_text("utf8")
    values = [tune(original,v) for v in variants]
    require(len(set(values))==len(values),"duplicate variants")
    save(root/"grid.json",dict(variants=variants,groups=groups,ids=ids,change=change))
    print("Grid",root,flush=True)
    for n,(params,text) in enumerate(zip(variants,values),1):
        path.write_text(text,encoding="utf8",newline="\n")
        subprocess.run(["cargo","+"+RUST,"build","--locked","--release","--offline"],cwd=bot,check=True)
        module = bot/"target/wasm32-unknown-unknown/release/scarlet_kestrel.wasm"
        out = m3.run(f"{label}-{n:02}",groups,ids,change,jobs,module,bot,params)
        save(root/f"entry-{n:02}.json",dict(run=out.name,settings=params))


if __name__=="__main__":
    p = argparse.ArgumentParser()
    p.add_argument("label")
    p.add_argument("groups")
    p.add_argument("ids")
    p.add_argument("variants",type=json.loads)
    p.add_argument("change")
    p.add_argument("--jobs",type=int,choices=range(1,9),default=7)
    series(**vars(p.parse_args()))
