#!/usr/bin/env python3
"""Check experiment E21 (two map folders) against the ENGINE: the lines the pz-world probe `maps` writes for the
E21 setting must equal the lines the oracle probe tests/oracle/maps/e21_probe.lua wrote (same selection and
multiset comparison as check_e21.py, which checks the reference reader instead).

    python3 tests/oracle/maps/check_e21_engine.py [RUN_DIR]     (default: newest explore run with e21 lines)

Runs the release probe (cargo) with the test mod written by make_map_mod.py. Exit status 0 when equal.
"""
import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_e21  # noqa: E402

ROOT = check_e21.ROOT
MOD = ROOT / ".local" / "scratch" / "map_mods" / "zzpzrmap"
OUT = ROOT / ".local" / "engine" / "map_e21.jsonl"


def engine_lines():
    chunks = " ".join(f"{wx},{wy}" for wx, wy in check_e21.CHUNKS)
    squares = " ".join(f"{x},{y},{z}" for x, y, z in check_e21.ROOM_AT)
    subprocess.run(["cargo", "run", "-q", "-p", "pz-world", "--release", "--example", "world_map_probe", "--", "maps",
                    "--mod", f"zzpzrmap={MOD}", "--map", "PzrTestMap;Muldraugh, KY", "--chunks", chunks,
                    "--why", "E21", "--room-at", squares, "--out", str(OUT)], check=True, cwd=ROOT)
    return [json.loads(t) for t in OUT.read_text().splitlines() if t.strip()]


def selected(lines):
    """The E21 selection of check_e21.predicted(), taken from the engine's lines."""
    cells = {(x["x"], x["y"]): x for x in lines if x["kind"] == "cell"}
    meta = next(x for x in lines if x["kind"] == "meta")
    out = [{"kind": "meta", "lot_directories": meta["lot_directories"], "buildings": meta["buildings"]}]
    for c in check_e21.CELLS:
        out.append(cells.get(c, {"kind": "nocell", "x": c[0], "y": c[1]}))
    keep = False
    for x in lines:
        if x["kind"] == "building":
            keep = check_e21.touches(x)
        if x["kind"] in ("building", "room") and keep:
            out.append(x)
        elif x["kind"] in ("chunk", "square", "roomat"):
            out.append(x)
    return out


def main():
    run = Path(sys.argv[1]) if len(sys.argv) > 1 else check_e21.newest_run()
    got, want = check_e21.canon(check_e21.oracle_lines(run)), check_e21.canon(selected(engine_lines()))
    missing, extra = want - got, got - want
    print(f"E21 run {run.name}: oracle lines {sum(got.values())}, engine {sum(want.values())}")
    for name, diff in (("engine but not oracle", missing), ("oracle but not engine", extra)):
        for text, n in list(diff.items())[:8]:
            print(f"  {name} (x{n}): {text[:600]}")
    ok = not missing and not extra
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
