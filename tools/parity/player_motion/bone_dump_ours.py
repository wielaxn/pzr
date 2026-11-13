#!/usr/bin/env python3
"""Plays scenarios of `scripts.py` in our client without a window and writes our bone dumps at the scripts' `shots` (`pzr script FILE --bone-dump DIR`).

    python3 tools/parity/player_motion/bone_dump_ours.py --scenarios armleft_pose --out .local/bonelog/armleft-ours [--binary COPY]
    python3 tools/parity/player_motion/bone_dump_ours.py --scenarios pose_aim --out .local/bonelog/pose-ours
    python3 tools/parity/player_motion/bone_dump_ours.py --script FILE.jsonl --out DIR           # a script of your own (its head needs "shots")

The files are `<scenario>_<update>.json` in the shape of the stock agent's dumps (`docs/parity/oracle.md`, "Bone dumps"), so `twist_check.py DIR`
rebuilds them and `bone_compare.py OURS STOCK` compares them with the stock's. The zoom lines of a script are dropped and its pointer offsets scaled by
the zoom, as `armleft.py headless` does (no camera). Each client is silent (`-nosound`)."""
import argparse
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import armleft  # noqa: E402
import probe  # noqa: E402
import scripts as sc  # noqa: E402


def dump_one(script, out):
    """Plays one script file, its position log beside the dumps; returns the dump folder."""
    folder = out / "dumps"
    folder.mkdir(parents=True, exist_ok=True)
    log = out / "logs" / (script.stem + ".jsonl")
    cmd = [str(probe.CLIENT), "-nosound", "pzr", "--position-log", str(log), "--profile", "faithful",
           "script", str(script), "--then-exit", "--bone-dump", str(folder)]
    log.parent.mkdir(parents=True, exist_ok=True)
    result = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=600)
    if result.returncode != 0:
        raise SystemExit(f"{' '.join(cmd)}\n{result.stderr}")
    return folder


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--scenarios", help="a scenario or group of scripts.py")
    ap.add_argument("--script", action="append", default=[], type=Path, help="a key script of your own, played as it is")
    ap.add_argument("--binary", type=Path, default=probe.CLIENT)
    args = ap.parse_args()
    probe.CLIENT = args.binary
    scripts_dir = args.out / "scripts"
    scripts_dir.mkdir(parents=True, exist_ok=True)
    files = list(args.script)
    if args.scenarios:
        cat = sc.catalog()
        for name in sc.select(args.scenarios):
            path = scripts_dir / f"{name}.jsonl"
            sc.write_jsonl(armleft.headless_script(cat[name]), path)
            files.append(path)
    for path in files:
        dump_one(path, args.out)
    print(f"played {len(files)} scripts, dumps in {args.out / 'dumps'}")


if __name__ == "__main__":
    main()
