#!/usr/bin/env python3
"""Our side of the player-motion harness: plays each key script of the catalog in `pz-client pzr script FILE --then-exit` (no window) and
leaves one position log per scenario in the output folder.

    python3 tools/parity/player_motion/probe.py --out .local/engine/new/player_motion [--scenarios reversal,turn_run_d_a]
"""
import argparse
import os
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import idle_variant  # noqa: E402
import scripts as sc  # noqa: E402

CLIENT = ROOT / "crates" / "target" / "release" / "pz-client"


def build():
    subprocess.run(["cargo", "build", "--release", "-p", "pz-client", "--manifest-path", str(ROOT / "crates" / "Cargo.toml")], check=True, cwd=ROOT)


def play(script_path, log_path, extra):
    Path(log_path).parent.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, PZR_AUDIO="nosound")      # the client is silent: no sound device is touched
    cmd = [str(CLIENT), "-nosound", "pzr", "--position-log", str(log_path), "--profile", "faithful",
           "script", str(script_path), "--then-exit", *extra]
    result = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=600)
    if result.returncode != 0:
        raise SystemExit(f"{' '.join(cmd)}\n{result.stderr}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--scenarios", default="all")
    ap.add_argument("--script", action="append", default=[], metavar="FILE.jsonl", help="a key script of your own (repeatable); with it the catalog is not played unless --scenarios is given")
    ap.add_argument("--no-build", action="store_true")
    ap.add_argument("--client-arg", action="append", default=[], help="an extra argument for pz-client (repeatable)")
    ap.add_argument("--idle-variant", choices=["X", "Y"], help="pin the idle blend to the variant of a stock capture (default: ours draws it); the matrix reads it from each golden")
    args = ap.parse_args()
    args.client_arg = [*args.client_arg, *idle_variant.pin_arguments(args.idle_variant)]
    if not args.no_build:
        build()
    names = sc.select(args.scenarios) if (args.scenarios != "all" or not args.script) else []
    scripts_dir = args.out / "scripts"
    started = time.time()
    for name in names:
        script = scripts_dir / f"{name}.jsonl"
        sc.write_jsonl(sc.catalog()[name], script)
        play(script, args.out / f"{name}.jsonl", args.client_arg)
    for path in args.script:
        lines = sc.read_jsonl(path)
        play(Path(path), args.out / f"{lines[0]['name']}.jsonl", args.client_arg)
        names.append(lines[0]["name"])
    print(f"played {len(names)} scripts in {time.time() - started:.1f} s into {args.out}")


if __name__ == "__main__":
    main()
