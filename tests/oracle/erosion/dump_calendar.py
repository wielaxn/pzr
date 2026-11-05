#!/usr/bin/env python3
"""Season calendar dump for a range of years on the stock dedicated server (spec writer research, R-erosion-calendar).

    python3 tests/oracle/erosion/dump_calendar.py NAME FIRST LAST [--sandbox K=V ...]

Writes `.local/golden/erosion/<NAME>.jsonl`. The calendar depends on the sandbox world temperature (`--sandbox Temperature=N`).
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
    ap.add_argument("first", type=int)
    ap.add_argument("last", type=int)
    ap.add_argument("--sandbox", action="append", default=[])
    ap.add_argument("--port", type=int, default=17261)
    ap.add_argument("--jopt", action="append", default=[])
    args = ap.parse_args(argv)
    text = (HERE / "probes" / "erosion_calendar.lua.in").read_text().replace("{{FIRST}}", str(args.first)).replace("{{LAST}}", str(args.last))
    out_dir = ROOT / ".local" / "golden" / "erosion"
    probe = out_dir / f"{args.name}.probe.lua"
    probe.write_text(text)
    rp = [str(probe), "--out", str(out_dir / f"{args.name}.jsonl"), "--port", str(args.port), "--timeout", "600"]
    for s in args.sandbox:
        rp += ["--sandbox", s]
    for j in args.jopt:
        rp += ["--jopt=" + j]
    return run_probe.main(rp)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
