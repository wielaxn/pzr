#!/usr/bin/env python3
"""Gate of the Q339 cosmetic fix (the drawn arms of a held aim stay in the aim pose through taps of a movement key), on a recorded run.

    python3 tools/parity/player_motion/tap_hold_check.py RECORDING.jsonl [--binary COPY] [--out DIR] [--taps 87:358]

From a position log (`recording_script.py`) it plays three headless scripts in our client with `--bone-log`:
  taps   the recording as it is, with the switch on (`--profile faithful-cosmetic`) and off (`--profile faithful`);
  steady the recording with the tapped key held from the first tap to the last, so the aim layer is at full weight: the steady aim pose
         (faithful, the stock's own mix).
and checks
  1. the sim rows (position log rows, the body angles of the bone log, the clip tracks without the held tracks) of switch on and off are equal;
  2. with the switch on, the arm bones' (upper arm, forearm, hand, fingers) local matrices of the taps run stay within `--local-within` per element
     of the steady run's, over the updates where the steady run itself has settled (`--compare-from` script update to the end of the window
     before the pointer swings);
  3. the same numbers with the switch off (the stock's, for contrast), and the model-space positions of the arm bones (the spine and pelvis are
     not the aim's: they keep the stock's frozen pose through a tap, so the model positions differ by their sway; reported, not gated).
The recording's own settle is read from the script head (`settle`). Each client is silent (`-nosound`) and runs under a memory cap when
`systemd-run` exists. Python 3.11+, standard library only."""
import argparse
import json
import math
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
DEFAULT_BINARY = ROOT / "crates" / "target" / "release" / "pz-client"
ARM_BONES = ("UpperArm", "Forearm", "Hand", "Finger")
HOLD_LAYER = 15
IGNORED_ROW_KEYS = ("ms", "frame")
MEMORY_CAP = "3G"


def read_jsonl(path):
    return [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]


def make_scripts(recording, out, taps):
    out.mkdir(parents=True, exist_ok=True)
    subprocess.run([sys.executable, str(HERE / "recording_script.py"), str(recording), "--name", "tap_hold", "--out", str(out)],
                   check=True, capture_output=True, text=True)
    rows = read_jsonl(out / "tap_hold.headless.jsonl")
    first, last = taps
    steady = [r for r in rows if not ("keys" in r and first < r["u"] < last)]
    path = out / "tap_hold_steady.headless.jsonl"
    path.write_text("\n".join(json.dumps(r, separators=(",", ":")) for r in steady) + "\n")
    return out / "tap_hold.headless.jsonl", path, rows[0].get("settle", 0)


def play(binary, script, profile, folder):
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    cmd = [str(binary), "-nosound", "pzr", "--position-log", str(folder / "pos.jsonl"), "--profile", profile,
           "script", str(script), "--then-exit", "--bone-log", str(folder / "bones")]
    if shutil.which("systemd-run"):
        cmd = ["systemd-run", "--user", "--scope", "-q", "-p", f"MemoryMax={MEMORY_CAP}", "-p", "MemorySwapMax=0", "--"] + cmd
    subprocess.run(cmd, cwd=ROOT, check=True, capture_output=True, text=True, timeout=900)


def positions(folder):
    rows = read_jsonl(folder / "pos.jsonl")[1:]
    return [{k: v for k, v in r.items() if k not in IGNORED_ROW_KEYS} for r in rows]


def bones(folder):
    lines = read_jsonl(folder / "bones" / "bones.jsonl")
    return lines[0], {r["n"]: r for r in lines[1:]}


def sim_tracks(row):
    return [(t["name"], t["layer"], t["weight"]) for t in row["tracks"] if t["layer"] != HOLD_LAYER]


def sim_rows_equal(on, off):
    """The first differing update of the position log, the body angles or the clip weights, or None."""
    on_pos, off_pos = positions(on), positions(off)
    if on_pos != off_pos:
        return next(i for i, (a, b) in enumerate(zip(on_pos, off_pos)) if a != b)
    (_, on_rows), (_, off_rows) = bones(on), bones(off)
    for n in sorted(on_rows):
        if on_rows[n]["player"] != off_rows[n]["player"] or sim_tracks(on_rows[n]) != sim_tracks(off_rows[n]):
            return n
    return None


def arm_indices(header):
    names = [b["name"] if isinstance(b, dict) else b for b in header["bones"]]
    return [i for i, n in enumerate(names) if any(k in n for k in ARM_BONES)]


def model_position(row, bone):
    m = row["model"][bone]
    return (m[3], m[7], m[11])


def arm_distance(rows, steady, arms, updates):
    """The largest local-matrix element difference and model-position distance of the arm bones over `updates`."""
    local = model = 0.0
    for n in updates:
        for bone in arms:
            local = max(local, max(abs(a - b) for a, b in zip(rows[n]["local"][bone], steady[n]["local"][bone])))
            model = max(model, math.dist(model_position(rows[n], bone), model_position(steady[n], bone)))
    return local, model


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("recording", type=Path)
    ap.add_argument("--binary", type=Path, default=DEFAULT_BINARY)
    ap.add_argument("--out", type=Path, default=ROOT / ".local" / "tap-hold")
    ap.add_argument("--taps", default="87:358", help="script updates of the first and the last tap of the key")
    ap.add_argument("--compare-from", type=int, default=114, help="script update from which the steady run has settled")
    ap.add_argument("--compare-to", type=int, default=278, help="script update the steady run stays comparable to (before a pointer swing)")
    ap.add_argument("--local-within", type=float, default=0.01)
    args = ap.parse_args()
    first, last = (int(x) for x in args.taps.split(":"))
    taps, steady_script, settle = make_scripts(args.recording, args.out / "scripts", (first, last))
    runs = {"on": ("faithful-cosmetic", taps), "off": ("faithful", taps), "steady": ("faithful", steady_script)}
    for name, (profile, script) in runs.items():
        play(args.binary, script, profile, args.out / name)
    failed = False
    differing = sim_rows_equal(args.out / "on", args.out / "off")
    print(f"sim rows, switch on against off: {'equal' if differing is None else f'first difference at update {differing}'}")
    failed |= differing is not None
    header, on_rows = bones(args.out / "on")
    _, off_rows = bones(args.out / "off")
    _, steady_rows = bones(args.out / "steady")
    arms = arm_indices(header)
    updates = range(settle + args.compare_from, settle + args.compare_to + 1)
    for label, rows in (("switch on", on_rows), ("switch off", off_rows)):
        local, model = arm_distance(rows, steady_rows, arms, updates)
        print(f"{label}: arm bones against the steady aim pose, updates {args.compare_from} to {args.compare_to}: local matrices {local:.4f}, model positions {model:.3f}")
        if label == "switch on" and local > args.local_within:
            failed = True
    print("FAIL" if failed else "PASS")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
