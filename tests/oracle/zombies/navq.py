#!/usr/bin/env python3
"""Submits navigation research jobs to the persistent server of navrun.py (spec writer, written for this project).

    navq.py cases NAME FILE.json [--wait S]   FILE holds {"size": 14, "cases": [...]} (see navlib.lua); the lines go to .local/nav/results/NAME.jsonl
    navq.py lua NAME FILE.lua [--wait S]      the library plus the file, run as one block; the lines are printed and kept in the same place
The queue folder is `.local/nav/queue`. Prints the lines (capped) and returns 0 when a `fin` line came."""
import argparse
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
QUEUE = ROOT / ".local" / "nav" / "queue"
RESULTS = ROOT / ".local" / "nav" / "results"
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(ROOT / "tools"))
import regen_tables  # noqa: E402  (the navigation case files are generated, not committed)


def lua_literal(v):
    import sim  # noqa: E402
    return sim.lua_literal(v)


def scenario_to_case(line):
    """A scenario line (pzr-sim-scenario/1 with the arena extension of spec/sim/navigation.md) as a library case.
    setup.arena: a built block near the bot; setup.map: absolute world coordinates (the map's own buildings), with `mods` changing map objects."""
    setup = line["setup"]
    ar = setup.get("arena")
    mp = setup.get("map")
    if ar is None:
        ar = {"size": 0, "things": list(mp.get("things", []))}
    things = [{"kind": "wall", "x": w[0], "y": w[1], "dir": w[2]} for w in ar.get("walls", [])]
    things += [{"kind": "block", "x": b[0], "y": b[1]} for b in ar.get("blocks", [])]
    things += [{"kind": "door", "x": d[0], "y": d[1], "dir": d[2], "open": bool(d[3]), "locked": bool(d[4]) if len(d) > 4 else False} for d in ar.get("doors", [])]
    things += [{"kind": "window", "x": w[0], "y": w[1], "dir": w[2], "state": w[3] if len(w) > 3 else "closed"} for w in ar.get("windows", [])]
    things += ar.get("things", [])
    queries = []
    for s in line["steps"]:
        if s["op"] != "path":
            continue
        q = [s["from"][0], s["from"][1], s["to"][0], s["to"][1], s.get("actor", "zombie")]
        if "level" in s or "to_level" in s:
            q += [s.get("level", 0), s.get("to_level", s.get("level", 0))]
        queries.append(q)
    case = {"id": line["id"], "things": things, "queries": queries}
    if "origin" in ar:         # an arena at fixed absolute squares (needs them clear): origin [x, y] and, for a block that is not square, height
        case["_arena"] = {"origin": ar["origin"], "size": ar.get("size", 14), "height": ar.get("height", ar.get("size", 14))}
    if mp is not None:
        case["mods"] = mp.get("mods", [])
    for key in ("ticks", "settle"):
        if key in line:
            case[key] = line[key]
    return case, (None if mp is not None else ar.get("size", 14))


def load_spec(path):
    regen_tables.require(path, ROOT)       # a generated case file that is missing is made first
    text = Path(path).read_text()
    if path.endswith(".jsonl"):
        lines = [json.loads(ln) for ln in text.splitlines() if ln.strip() and not ln.startswith("#")]
        pairs = [scenario_to_case(ln) for ln in lines]
        if any("_arena" in p[0] for p in pairs):
            # arenas at fixed places: consecutive cases with the same place form one run; the runs go one after another in one block
            specs = []
            for case, _size in pairs:
                a = case.pop("_arena", None)
                key = json.dumps(a, sort_keys=True)
                if not specs or specs[-1]["key"] != key:
                    specs.append({"key": key, "size": a["size"], "height": a["height"], "origin": a["origin"], "cases": []})
                specs[-1]["cases"].append(case)
            for sp in specs:
                del sp["key"]
            return {"specs": specs}
        if any(p[1] is None for p in pairs):
            return {"size": 0, "origin": [0, 0], "cases": [p[0] for p in pairs]}
        return {"size": max(p[1] for p in pairs), "cases": [p[0] for p in pairs]}
    return json.loads(text)


def submit(name, text, wait):
    RESULTS.mkdir(parents=True, exist_ok=True)
    logical = name
    name = f"{name}-{int(time.time())}"     # a unique queue name: the server may still be reading an older job of the same name
    (QUEUE / f"{name}.wait").write_text(str(wait))
    tmp = QUEUE / f"{name}.tmp"
    tmp.write_text(text)
    tmp.rename(QUEUE / f"{name}.lua")
    t0 = time.time()
    out = QUEUE / f"{name}.out"
    while time.time() - t0 < wait + 30:
        if out.exists():
            lines = out.read_text().splitlines()
            (RESULTS / f"{logical}.jsonl").write_text("\n".join(lines) + "\n")
            return lines
        time.sleep(0.5)
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("mode", choices=["cases", "lua"])
    ap.add_argument("name")
    ap.add_argument("file")
    ap.add_argument("--wait", type=int, default=240)
    ap.add_argument("--show", type=int, default=400)
    args = ap.parse_args()
    lib = (Path(__file__).with_name("navlib.lua")).read_text()
    if args.mode == "cases":
        spec = load_spec(args.file)
        if "specs" in spec:       # several arena runs (each with its own origin) in one block
            text = lib + f"\nNAVCASES = {lua_literal(spec['specs'])}\nNav.runMany(NAVCASES, emit)\n"
        else:
            text = lib + f"\nNAVCASES = {lua_literal(spec)}\nNav.run(NAVCASES, emit)\n"
    else:
        text = lib + "\n" + Path(args.file).read_text()
    lines = submit(args.name, text, args.wait)
    if lines is None:
        print("no answer")
        return 2
    for ln in lines[: args.show]:
        print(ln[:600])
    return 0 if any('"kind":"fin"' in ln for ln in lines) else 1


if __name__ == "__main__":
    sys.exit(main())
