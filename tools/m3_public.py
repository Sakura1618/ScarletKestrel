"""Validate the public names and foundations used for occupied buildings.

Read only the installed rules and art metadata. No scenarios or enemy states.
"""
import re
import sys

from .workspace import ROOT, ENGINE, DATA, require, verify_retail

REGISTRY=ROOT/"bot/src/seat/shelters.rs"


def section_data(content):
    sections={}
    current={}
    for line in content.decode("latin1").splitlines():
        v=line.split(";",1)[0].strip()
        if v.startswith("[") and "]" in v:
            current=sections.setdefault(v[1:v.index("]")].strip().upper(),{})
        elif "=" in v:
            k,value=v.split("=",1)
            current[k.strip().lower()]=value.strip()
    return sections


def foundations():
    verify_retail()
    sys.path.insert(0,str(ENGINE/"tools"))
    try:
        from mix_reader import MixArchive,mix_id
    finally:
        sys.path.pop(0)

    def read(archive,name):
        src=MixArchive(DATA/archive)
        try:
            return src.read(next(e for e in src.entries if e.id==mix_id(name)))
        finally:
            src.close()

    rules=section_data(read("expandmd01.mix","rulesmd.ini"))
    local=read("ra2md.mix","localmd.mix")
    entries,start=MixArchive._parse(local)
    item=next(v for v in entries if v.id==mix_id("artmd.ini"))
    art=section_data(local[start+item.offset:start+item.offset+item.size])
    result={}
    for name,data in rules.items():
        if not name.startswith("CA") or data.get("canbeoccupied","").lower() not in ("yes","true","1"):
            continue
        image=data.get("image",name).upper()
        match=re.fullmatch(r"([1-9])x([1-9])",art[image]["foundation"].lower())
        require(match,"unrecognized civilian footprint")
        result[name]=tuple(map(int,match.groups()))
    return result


def verify():
    expected=foundations()
    found=re.findall(r'\("([A-Z0-9]+)", (\d+), (\d+)\)',REGISTRY.read_text("utf8"))
    require(len(expected)==len(found)==162 and {n:(int(w),int(h)) for n,w,h in found}==expected,
            "public type or foundation mismatch")
    return expected


if __name__=="__main__":
    print(len(verify()),"public garrison foundations verified")
