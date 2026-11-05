#!/usr/bin/env python3
"""Erosion dump of one chunk whose first 40 squares get one map plant or bush of each kind (spec writer research, bloom windows).

    python3 tests/oracle/erosion/dump_kinds.py NAME WX WY [--date D,M0,Y] [--port P]

Plants: the map picture `d_plants_1_N` that gives kind k (N = k below 8, 32 + (k - 8) for 8 to 15, 48 + (k - 16) for 16 to 23) on squares 0 to 23 of the
chunk; bushes: `f_bushes_1_k` for k = 0 to 15 on squares 24 to 39. The kinds then show their flowering state at the date, whatever the
square's own draw would have given. Output as dump_chunks.py (version 2).
"""
import argparse
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run_probe  # noqa: E402

ROOT = HERE.parents[2]


def injection():
    rows = []
    for k in range(24):
        n = k if k < 8 else (32 + k - 8 if k < 16 else 48 + k - 16)
        rows.append([f"d_plants_1_{n}"])
    for k in range(16):
        rows.append([f"f_bushes_1_{k}"])
    return rows


def lua_table(rows):
    return "{" + ",".join("{" + ",".join(f'"{s}"' for s in r) + "}" for r in rows) + "}"


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("name")
    ap.add_argument("wx", type=int)
    ap.add_argument("wy", type=int)
    ap.add_argument("--date")
    ap.add_argument("--port", type=int, default=17291)
    a = ap.parse_args(argv)
    text = (HERE / "probes" / "erosion_inject.lua.in").read_text()
    text = text.replace("{{INJECT}}", lua_table(injection())).replace("{{CHUNKS}}", f"{{{{{a.wx},{a.wy}}}}}")
    text = text.replace("{{DATE}}", "{" + a.date + "}" if a.date else "nil").replace("{{DEBUG_FIELDS}}", "true").replace("{{CLOCK_STEPS}}", "0")
    out_dir = ROOT / ".local" / "golden" / "erosion"
    probe = out_dir / f"{a.name}.probe.lua"
    probe.write_text(text)
    return run_probe.main([str(probe), "--out", str(out_dir / f"{a.name}.jsonl"), "--port", str(a.port), "--timeout", "600"])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
