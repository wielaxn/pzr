#!/usr/bin/env python3
"""Checks the file formats of spec/ui/map-knowledge.md (KF1 header, KF2, KF4, A4, A7, A8) against the files a map oracle run saved.

  python3 tests/oracle/map/check_files.py .local/golden/maps/<run-id>

Reads <run>/files/* (client__InGameMap.ini, client__map_symbols.bin, server__map_visited_server__<user>.zip, server__servermap_symbols.bin,
server__hidden_authors.ini) and <run>/mod_output.jsonl (the `symbols` and `settings` rows the mod logged before saving).
"""
import io
import json
import struct
import sys
import zipfile
from pathlib import Path

SETTINGS_ORDER = ["WorldMap.CenterX", "WorldMap.CenterY", "WorldMap.HighlightStreet", "WorldMap.Isometric", "WorldMap.LargeStreetLabel", "WorldMap.PlaceNames",
                  "WorldMap.Players", "WorldMap.ShowPrintMedia", "WorldMap.ShowStreetNames", "WorldMap.ShowSymbolsUI", "WorldMap.Symbols", "WorldMap.TerrainImage",
                  "WorldMap.Zoom", "MiniMap.Zoom", "MiniMap.Isometric", "MiniMap.ShowSymbols", "MiniMap.StartVisible", "MiniMap.TerrainImage"]


class Buf:
    def __init__(self, data):
        self.d, self.p = data, 0

    def take(self, n):
        if self.p + n > len(self.d):
            raise EOFError(f"truncated at {self.p}")
        b = self.d[self.p:self.p + n]
        self.p += n
        return b

    def u8(self):
        return self.take(1)[0]

    def i16(self):
        return struct.unpack(">h", self.take(2))[0]

    def i32(self):
        return struct.unpack(">i", self.take(4))[0]

    def f32(self):
        return struct.unpack(">f", self.take(4))[0]

    def string(self):
        return self.take(self.i16()).decode("utf-8")


def parse_symbol_block(b, with_network=False):
    """A4 symbol block (after the file header): returns the list of symbols as dicts."""
    version = b.i16()
    fonts = []
    if version >= 2:
        fonts = [b.string() for _ in range(b.u8())]
    count = b.i32()
    out = []
    for _ in range(count):
        net = None
        if with_network:
            net = {"id": b.i32(), "author": b.string()}
            flags = b.u8()
            net["everyone"], net["faction"], net["safehouse"] = bool(flags & 1), bool(flags & 2), bool(flags & 4)
            net["players"] = [b.string() for _ in range(b.u8())] if flags & 8 else []
        kind = b.u8()
        s = {"kind": "text" if kind == 0 else "texture", "x": b.f32(), "y": b.f32(), "ax": b.f32(), "ay": b.f32(), "scale": b.f32()}
        s["rot"] = b.f32() if version >= 2 else 0.0
        s["rgba"] = [b.u8() for _ in range(4)]
        s["collide"] = bool(b.u8())
        flags = b.u8() if version >= 2 else 0
        s["matchPerspective"], s["applyZoom"] = bool(flags & 1), bool(flags & 2)
        s["minZoom"] = b.f32() if flags & 4 else 0.0
        s["maxZoom"] = b.f32() if flags & 8 else 24.0
        if kind == 0:
            s["text"], s["translated"] = b.string(), bool(b.u8())
            s["layer"] = fonts[b.u8()] if version >= 2 else "text-note"
        else:
            s["id"] = b.string()
        if net:
            s["net"] = net
        out.append(s)
    return version, fonts, out


def main(argv):
    run = Path(argv[1])
    files = run / "files"
    rows = [json.loads(l) for l in open(run / "mod_output.jsonl") if l.strip()]
    failed = 0

    def report(name, ok, detail):
        nonlocal failed
        failed += 0 if ok else 1
        print(f"{'ok  ' if ok else 'FAIL'} {name}: {detail}")

    ini = files / "client__InGameMap.ini"
    if ini.exists():
        lines = [l.rstrip("\n") for l in ini.read_text().splitlines()]
        body = [l for l in lines if l.strip() and not l.startswith("#")]
        comments = [l for l in lines if l.startswith("#")]
        names = [l.split("=", 1)[0] for l in body[1:]]
        report("KF4 first line", body[0] == "Version=1", body[0])
        report("KF4 option order", names == SETTINGS_ORDER, f"{len(names)} options")
        report("KF4 comment line holds the value", all(c[2:] == b.split("=", 1)[1] for c, b in zip(comments, body[1:])), f"{len(comments)} comment lines")
    else:
        report("KF4", False, "no client__InGameMap.ini")

    sy = files / "client__map_symbols.bin"
    if sy.exists():
        b = Buf(sy.read_bytes())
        magic, world = b.take(4), b.i32()
        report("A4 header", magic == b"WMSY" and world == 251, f"{magic!r} {world}")
        version, fonts, syms = parse_symbol_block(b)
        report("A4 block", version == 2 and b.p == len(b.d), f"version {version}, fonts {fonts}, {len(syms)} symbols, consumed {b.p} of {len(b.d)}")
        logged = next((r for r in rows if r.get("kind") == "symbols"), None)
        if logged:
            user = [r for r in logged["rows"] if r.get("user")]
            ok = len(user) == len(syms)
            for want, got in zip(user, syms):
                ok = ok and abs(want["x"] - got["x"]) < 1e-3 and abs(want["y"] - got["y"]) < 1e-3 and got["scale"] and abs(want["scale"] - got["scale"]) < 1e-3
                ok = ok and all(abs(round(w * 255) - g) <= 1 for w, g in zip(want["rgba"], got["rgba"]))
            report("A4 matches logged symbols", ok, f"{len(user)} logged, {len(syms)} saved")
    else:
        report("A4", False, "no client__map_symbols.bin")

    for z in sorted(files.glob("server__map_visited_server__*.zip")):
        zf = zipfile.ZipFile(z)
        names = zf.namelist()
        data = zf.read(names[0])
        world = struct.unpack(">i", data[:4])[0]
        arr = data[4:]
        nz = [(i, v) for i, v in enumerate(arr) if v]
        report(f"KF2 {z.name}", world == 251 and len(names) == 1, f"entry {names}, world {world}, array {len(arr)} bytes, {len(nz)} nonzero")
        bad = [(i, v) for i, v in nz if any(((v >> (2 * k)) & 3) not in (0, 3) for k in range(4))]
        report("KF2 units hold both flags", not bad, f"{len(bad)} bytes with a one-flag unit" if bad else "every set unit is 3")

    ss = files / "server__servermap_symbols.bin"
    if ss.exists():
        d = ss.read_bytes()
        report("A7 empty server file", d[:4] == b"WMSY" and struct.unpack(">ii", d[4:12]) == (251, 2) and len(d) == 17, f"{len(d)} bytes {d.hex()}")
    ha = files / "server__hidden_authors.ini"
    if ha.exists():
        report("A8 hidden authors", ha.stat().st_size == 0, f"{ha.stat().st_size} bytes")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
