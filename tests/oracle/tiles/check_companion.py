#!/usr/bin/env python3
"""Check experiment E53: the values the stock server's companion-file managers give for every tile of the stock files
(run of .local/scratch/companion_probe.lua made by make_companion_probe.py) equal the reference reader
tools/oracle/pztilecompanion.py. Usage: check_companion.py RUN_DIR. Our own code."""
import json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap
import pztilecompanion as pc

MEDIA = pzmap.install_media()


def lines(run):
    for raw in open(Path(run) / "snapshots.jsonl"):
        d = json.loads(raw)
        if d.get("kind") == "out":
            yield from d["text"].split("\n")


def close(a, b, tol=1.5e-6):
    return abs(float(a) - float(b)) <= tol


def valid_shapes(shapes):
    """Shapes the game keeps (a shape missing a required key, or a cylinder with a radius not above 0 or no height, is
    dropped)."""
    def num(b, key):
        v = b.get(key)
        try:
            return int(v.strip()) / 10000.0
        except (AttributeError, ValueError):
            return 0.0 if v is not None else None
    n = 0
    for kind, b in shapes:
        if kind == "box":
            n += all(b.get(k) is not None for k in ("translate", "rotate", "min", "max"))
        elif kind == "cylinder":
            r1, r2, h = num(b, "radius1"), num(b, "radius2"), num(b, "height")
            n += (b.get("translate") is not None and b.get("rotate") is not None and r1 is not None and r1 > 0
                  and r2 is not None and r2 > 0 and h is not None and h >= 0)
        else:
            n += b.get("translate") is not None and (b.get("plane") or "").strip() in ("XY", "XZ", "YZ") and b.get("points") is not None
    return n


def main():
    run = sys.argv[1]
    seating = pc.read_seating(MEDIA / "seating.txt")
    seams = pc.read_seams(MEDIA / "seams.txt")
    models = pc.read_sprite_models(MEDIA / "spriteModels.txt")
    geometry = pc.read_geometry(MEDIA / "tileGeometry.txt")
    depth = pc.read_depth_assignments(MEDIA / "tileDepthTextureAssignments.txt")
    runtime_rows = {}
    bad = {k: [] for k in ("SEAT", "SEAM", "MODEL", "GEOM", "DEPTH", "ERR")}
    seen = {k: 0 for k in bad}
    for ln in lines(run):
        p = ln.split("|")
        kind = p[0]
        seen[kind] += 1
        if kind == "ERR":
            bad["ERR"].append(ln)
        elif kind == "SEAT":
            key = (p[1], int(p[2]), int(p[3]))
            want = seating[key]
            n = int(p[4])
            got = [(x.split("@")[0], tuple(float(v) for v in x.split("@")[1].split(","))) for x in p[5].split(";")] if p[5] else []
            ok = n == len(want["positions"]) and len(got) == n and all(
                g[0] == w[0] and all(close(a, b) for a, b in zip(g[1], w[1])) for g, w in zip(got, want["positions"]))
            for prop, val in (("BlockLeft", p[6]), ("BlockRight", p[7])):
                ok = ok and (val == "nil") == (prop not in want["props"]) and (val == "nil" or val == want["props"][prop])
            if not ok:
                bad["SEAT"].append((ln, want))
        elif kind == "SEAM":
            key = (p[1], int(p[2]), int(p[3]))
            want = seams[key]
            got = {x.split("=", 1)[0]: x.split("=", 1)[1] for x in p[4:]}
            for tag in ("E", "S", "BE", "BS"):
                w = ",".join(want[tag]) if want[tag] else "-"
                if got[tag] != w:
                    bad["SEAM"].append((ln, tag, w))
                    break
            else:
                m = (want["props"] or {}).get("master", "nil")
                if got["master"] != m:
                    bad["SEAM"].append((ln, "master", m))
        elif kind == "MODEL":
            key = (p[1], int(p[2]), int(p[3]))
            want = models[key]
            if p[4] == "nil":
                bad["MODEL"].append((ln, want))
                continue
            runtime = want.get("runtime")
            if runtime is None:
                tr = tuple(float(v) for v in p[6].split(","))
                ro = tuple(float(v) for v in p[7].split(","))
                wtr = tuple(float(v) for v in want["translate"].split())
                wro = tuple(float(v) for v in want["rotate"].split())
                ok = (p[4] == want["modelScript"] and p[5] == want.get("texture", "nil") and all(close(a, b, 1e-4) for a, b in zip(tr, wtr))
                      and all(close(a, b, 1e-4) for a, b in zip(ro, wro)) and close(p[8], want["scale"], 1e-4)
                      and p[9] == want.get("animation", "nil") and close(p[10], want.get("animationTime", "-1"), 1e-4)
                      and p[11] == "nil")
                if not ok:
                    bad["MODEL"].append((ln, want))
            else:
                runtime_rows.setdefault(runtime, set()).add(tuple(p[4:11]))
                if p[11] != runtime:
                    bad["MODEL"].append((ln, want))
        elif kind == "GEOM":
            key = (p[1], int(p[2]), int(p[3]))
            want = geometry[key]
            props = dict(x.split("=", 1) for x in p[5:])
            wp = want["props"] or {}
            ok = all((props[k] == "nil") == (k not in wp) and (k not in wp or props[k] == wp[k]) for k in props)
            ok = ok and int(p[4]) == valid_shapes(want["shapes"])
            if not ok:
                bad["GEOM"].append((ln, wp))
        elif kind == "DEPTH":
            name, got = p[1], p[2]
            want = depth.get(name, "nil")
            if got != want:
                bad["DEPTH"].append((ln, want))
    print("runtime strings:", len(runtime_rows))
    for rt, rows in sorted(runtime_rows.items()):
        print("  ", rt, len(rows), sorted(rows)[:1])
    for k, v in bad.items():
        print(f"{k}: lines {seen[k]}, differences {len(v)}", v[:3])
    return 1 if any(bad.values()) else 0


if __name__ == "__main__":
    sys.exit(main())
