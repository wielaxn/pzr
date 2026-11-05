#!/usr/bin/env python3
"""Per-square erosion dump of an explicit list of chunks (spec writer research, erosion data spec).

    python3 tests/oracle/erosion/dump_chunks.py NAME CHUNKFILE [--date D,M0,Y] [--sandbox K=V ...] [--clock-steps N] [--port P]

CHUNKFILE: one `wx wy` per line (chunk numbers, square / 8), at most 100 lines. Same output as dump_region.py (version 2 of
the probe: two extra columns, the exterior flag and the attached picture names), written to `.local/golden/erosion/NAME.jsonl`.
Research tool; nothing here is engine code.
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
    ap.add_argument("chunkfile", type=Path)
    ap.add_argument("--date")
    ap.add_argument("--sandbox", action="append", default=[])
    ap.add_argument("--clock-steps", type=int, default=0)
    ap.add_argument("--port", type=int, default=17261)
    args = ap.parse_args(argv)
    chunks = [tuple(int(v) for v in line.split()) for line in args.chunkfile.read_text().splitlines() if line.strip()]
    if len(chunks) > 100:
        raise SystemExit(f"{len(chunks)} chunks; at most 100 per run")
    text = (HERE / "probes" / "erosion_dump2.lua.in").read_text()
    text = text.replace("{{CHUNKS}}", "{" + ",".join(f"{{{a},{b}}}" for a, b in chunks) + "}")
    text = text.replace("{{DATE}}", "{" + args.date + "}" if args.date else "nil")
    text = text.replace("{{DEBUG_FIELDS}}", "true")
    text = text.replace("{{CLOCK_STEPS}}", str(args.clock_steps))
    out_dir = ROOT / ".local" / "golden" / "erosion"
    out_dir.mkdir(parents=True, exist_ok=True)
    probe = out_dir / f"{args.name}.probe.lua"
    probe.write_text(text)
    rp = [str(probe), "--out", str(out_dir / f"{args.name}.jsonl"), "--port", str(args.port), "--timeout", "900"]
    for s in args.sandbox:
        rp += ["--sandbox", s]
    return run_probe.main(rp)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
