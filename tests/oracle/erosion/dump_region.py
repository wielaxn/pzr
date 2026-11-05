#!/usr/bin/env python3
"""Per-square erosion dump of a box of chunks from the stock dedicated server (spec writer research, R-erosion-table).

    python3 tests/oracle/erosion/dump_region.py NAME X0 X1 Y0 Y1 [--date D,M0,Y] [--sandbox K=V ...] [--clock-steps N] [--no-fields]

Box in square coordinates (inclusive), at most 100 chunks per run (the server's memory). Writes
`.local/golden/erosion/<NAME>.jsonl` (lines of `erosion_dump.lua.in`). `--date` gives the game's day number (date minus one),
month 0-11 and year to the live season object before loading. `--clock-steps N` calls the erosion timer N times first (one
call is ten game minutes; with the sandbox `ErosionDays=1` and `TimeSinceApo=1`, 144 calls are 100 erosion ticks).
`--no-fields` runs without debug mode and without the reflection reads (control run: sprite lists only).
"""
import argparse
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run_probe  # noqa: E402

ROOT = HERE.parents[2]


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("name")
    ap.add_argument("x0", type=int)
    ap.add_argument("x1", type=int)
    ap.add_argument("y0", type=int)
    ap.add_argument("y1", type=int)
    ap.add_argument("--date")
    ap.add_argument("--sandbox", action="append", default=[])
    ap.add_argument("--clock-steps", type=int, default=0)
    ap.add_argument("--no-fields", action="store_true")
    ap.add_argument("--port", type=int, default=17261)
    ap.add_argument("--jopt", action="append", default=[])
    args = ap.parse_args(argv)
    chunks = [(wx, wy) for wy in range(args.y0 // 8, args.y1 // 8 + 1) for wx in range(args.x0 // 8, args.x1 // 8 + 1)]
    if len(chunks) > 100:
        raise SystemExit(f"{len(chunks)} chunks; at most 100 per run")
    text = (HERE / "probes" / "erosion_dump.lua.in").read_text()
    text = text.replace("{{CHUNKS}}", "{" + ",".join(f"{{{a},{b}}}" for a, b in chunks) + "}")
    text = text.replace("{{DATE}}", "{" + args.date + "}" if args.date else "nil")
    text = text.replace("{{DEBUG_FIELDS}}", "false" if args.no_fields else "true")
    text = text.replace("{{CLOCK_STEPS}}", str(args.clock_steps))
    out_dir = ROOT / ".local" / "golden" / "erosion"
    out_dir.mkdir(parents=True, exist_ok=True)
    probe = out_dir / f"{args.name}.probe.lua"
    probe.write_text(text)
    rp = [str(probe), "--out", str(out_dir / f"{args.name}.jsonl"), "--port", str(args.port), "--timeout", "900"]
    for s in args.sandbox:
        rp += ["--sandbox", s]
    if args.no_fields:
        rp.append("--ndebug")
    for j in args.jopt:
        rp += ["--jopt=" + j]
    return run_probe.main(rp)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
