#!/usr/bin/env python3
"""Plays ours for the recorded runs (`owner_arm`, `owner_adadad2`; scripts.py `RECORDINGS`) and prints the report against the stock.

    python3 tools/parity/player_motion/owner_replay.py --stock .local/golden/player_motion/owner-a [--stock DIR] --out .local/owner-replay/run-a [--binary COPY] [--scenarios owner_rec]
    python3 tools/parity/player_motion/owner_replay.py --stock ... --out ... --no-play          # only the report of an earlier play

The stock side is captured first, with the client lock, by
    python3 tools/oracle/player_motion_stock.py --scenarios owner_rec --repeat 3 --size 1280x720 --lock-wait 14400 --out .local/golden/player_motion/owner-a
(the recordings are read from `PM_RECORDINGS`, default `.local/recordings`: `arm.jsonl`, `adadad2.jsonl`; a scenario exists when its file does).
Ours is played twice, headless (`pzr script`, no window, `-nosound`): `<out>/ours` with the aim of the recording (what the person's pointer made), and
`<out>/ours-stockaim` with the aim of the stock's reference run (its own flag and direction per update), so that a difference left there is not the pointer's.
The binary is copied first (another agent may rebuild the release client while this runs); `--binary` names a copy to use. Report: owner_report.py."""
import argparse
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import matrix as mx  # noqa: E402
import owner_report as report  # noqa: E402
import probe  # noqa: E402
import recording_script as rs  # noqa: E402
import scripts as sc  # noqa: E402


def play(out, binary, names, folders):
    cat = sc.catalog()
    probe.CLIENT = binary
    for name in names:
        scripts = out / "scripts"
        scripts.mkdir(parents=True, exist_ok=True)
        sc.write_jsonl(cat[name], scripts / f"{name}.jsonl")
        headless = sc.recording_headless(name)
        sc.write_jsonl(headless, scripts / f"{name}.headless.jsonl")
        probe.play(scripts / f"{name}.headless.jsonl", out / "ours" / f"{name}.jsonl", [])
        ref = report.reference_run(folders, name)
        if ref is not None:
            sc.write_jsonl(rs.headless_from_stock(cat[name], ref), scripts / f"{name}.stockaim.jsonl")
            probe.play(scripts / f"{name}.stockaim.jsonl", out / "ours-stockaim" / f"{name}.jsonl", [])
        print(f"played {name} (aim of the stock run {ref.name if ref else 'none'})", flush=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", action="append", default=[], type=Path)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--binary", type=Path, help="a copy of the release client (default: a copy of crates/target/release/pz-client is made in --out)")
    ap.add_argument("--scenarios", default="owner_rec")
    ap.add_argument("--no-play", action="store_true")
    ap.add_argument("--window", action="append", default=[], metavar="NAME=a:b")
    args = ap.parse_args()
    folders = mx.golden_folders(args.stock)
    names = sc.select(args.scenarios)
    args.out.mkdir(parents=True, exist_ok=True)
    if not args.no_play:
        binary = args.binary
        if binary is None:
            binary = args.out / "pz-client-snapshot"
            shutil.copy2(mx.CLIENT, binary)
        play(args.out, binary.resolve(), names, folders)
    cmd = [sys.executable, str(HERE / "owner_report.py"), "--ours", str(args.out / "ours"), "--ours-stock-aim", str(args.out / "ours-stockaim"),
           "--scenarios", args.scenarios, "--scratch", str(args.out / "trunc")]
    for f in args.stock:
        cmd += ["--stock", str(f)]
    for w in args.window:
        cmd += ["--window", w]
    return subprocess.run(cmd, cwd=ROOT).returncode


if __name__ == "__main__":
    sys.exit(main())
