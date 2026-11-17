#!/usr/bin/env python3
"""Plays the corpus of gen.py in OUR client, one script at a time (`pz-client -nosound pzr --profile faithful script FILE --then-exit`, no window).

    python3 tools/parity/turning_audit/run_ours.py --corpus .local/turnaudit/corpus --out .local/turnaudit/ours [--client BIN] [--prefix ad_] [--idle-variant X|Y] [--skip-loaded]

A script with a head `load` is not played (our client has no such header: its character is never loaded); `--skip-loaded` is the default."""
import argparse
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
import idle_variant  # noqa: E402
import scripts as sc  # noqa: E402


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--corpus", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--client", type=Path, default=ROOT / "crates" / "target" / "release" / "pz-client")
    ap.add_argument("--prefix", default="")
    ap.add_argument("--idle-variant", choices=["X", "Y"])
    ap.add_argument("--every", type=int, default=1, help="play only every Nth script (a sample)")
    args = ap.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    extra = idle_variant.pin_arguments(args.idle_variant) if args.idle_variant else []
    started, played = time.time(), 0
    for index, f in enumerate(sorted(args.corpus.rglob("*.jsonl"))):
        if index % args.every:
            continue
        head = sc.read_jsonl(f)[0]
        if not head["name"].startswith(args.prefix) or head.get("load"):
            continue
        cmd = ["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=6G", "-p", "MemorySwapMax=0", str(args.client), "-nosound", "pzr",
               "--position-log", str(args.out / f"{head['name']}.jsonl"), "--profile", "faithful", "script", str(f), "--then-exit", *extra]
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=300)
        if r.returncode:
            print("FAILED", head["name"], r.stderr[-300:])
            continue
        played += 1
    print(f"played {played} scripts in {time.time() - started:.0f} s into {args.out}")


if __name__ == "__main__":
    main()
