"""Small fail-closed policy check for release Wasm, before the engine's validator."""
from io import BytesIO
from .workspace import require

READ_AND_ORDER = {"get", "find", "order", "lookup", "frame", "log"}


def take(stream, size):
    data = stream.read(size)
    require(len(data) == size, "truncated Wasm")
    return data


def leb(stream):
    value = 0
    for i in range(5):
        x = take(stream, 1)[0]
        value |= (x & 127) << (i * 7)
        if x < 128:
            return value
    raise ValueError("invalid LEB128")


def name(stream):
    return take(stream, leb(stream)).decode("utf8")


def inspect(path):
    data = path.read_bytes()
    s = BytesIO(data)
    require(take(s, 8) == b"\0asm\x01\0\0\0", "wrong Wasm version")
    imports, exports, memory = [], [], []
    while s.tell() < len(data):
        tag = leb(s)
        raw = take(s, leb(s))
        field = BytesIO(raw)
        if tag == 2:
            for _ in range(leb(field)):
                ns, fn, kind = name(field), name(field), leb(field)
                require(kind == 0 and ns == "vera:sim@1.0" and fn in READ_AND_ORDER,
                        f"unapproved import {ns}:{fn}")
                leb(field)
                imports.append(fn)
        elif tag == 5:
            for _ in range(leb(field)):
                flags = leb(field)
                require(flags <= 1, "shared or non-MVP memory")
                initial = leb(field)
                maximum = leb(field) if flags else 512
                require(0 < initial <= maximum <= 512, "memory limit")
                memory.append(initial)
        elif tag == 7:
            for _ in range(leb(field)):
                key, kind, _ = name(field), leb(field), leb(field)
                if kind == 0:
                    exports.append(key)
    require(len(memory) == 1 and {"get", "order", "find", "frame"} <= set(imports)
            and sorted(exports) == ["on_frame", "on_scenario_start"], "not a candidate")
    return dict(imports=sorted(imports), exports=sorted(exports), initial_pages=memory[0],
                host_max_pages=512, bytes=len(data))
