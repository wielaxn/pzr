#!/usr/bin/env python3
"""Turns a position log (`pzr-position-log/1`, ours or the stock's) into a key script for the player-motion harness, one key set per update, so
that the stock and our client play the identical key schedule of a recording.

    python3 tools/parity/player_motion/circle_script.py LOG.jsonl --out .local/motion-circle/owner.jsonl [--name circle_owner] [--first-move-n N] [--last-n N] [--open-ground]

The log's rows number the updates from 1; the row's `keys` is the key set held for that update. Update 0 of the script is the update of the first row
that holds a direction key (or `--first-move-n`), the standing updates before it are the settle (120, as everywhere). The script keeps a line only where the
set changes. Keys: W A S D R P C.  Python 3.11+, standard library only."""
import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import scripts as sc  # noqa: E402

MOVE_KEYS = set("WASD")


def key_set(row):
    """The held keys of a row as the script letters (the log's `keys` plus the gait and sneak flags when the string lacks them)."""
    keys = set(row.get("keys") or "")
    if row.get("sneak"):
        keys.add("C")
    return "".join(k for k in "WASDRPC" if k in keys)


def script_from_log(path, name, first_move_n=None, tail=60, last_n=None):
    rows = [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]
    updates = [r for r in rows if r.get("kind") == "update"]
    first = first_move_n or next((r["n"] for r in updates if MOVE_KEYS & set(r.get("keys") or "")), updates[0]["n"])
    steps, previous, last = [], None, 0
    for r in updates:
        if r["n"] < first or (last_n and r["n"] > last_n):
            continue
        keys, u = key_set(r), r["n"] - first
        if keys != previous:
            steps.append({"u": u, "keys": keys})
            previous = keys
        last = u
    steps.append({"u": last + 1, "keys": ""}) if previous else None
    head = {"kind": "scenario", "name": name, "actor": "player", "start": list(sc.START), "facing": list(sc.FACING_START), "settle": sc.SETTLE,
            "updates": last + 1 + tail, "note": f"the key schedule of a recorded run, {last + 1} updates from the first direction key"}
    return [head, *steps], first


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("log", type=Path)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--name", default="circle_owner")
    ap.add_argument("--first-move-n", type=int)
    ap.add_argument("--open-ground", action="store_true", help="start at the open-ground place of the A and D scenarios (scripts.ADSPAM_START) instead of the scene start")
    ap.add_argument("--last-n", type=int, help="the last log update the script keeps (the script ends there, then the tail)")
    args = ap.parse_args()
    lines, first = script_from_log(args.log, args.name, args.first_move_n, last_n=args.last_n)
    if args.open_ground:
        lines[0]["start"] = list(sc.ADSPAM_START)
    sc.write_jsonl(lines, args.out)
    print(f"{args.out}: {len(lines) - 1} key lines, script update 0 = log update {first}, {lines[0]['updates']} updates")


if __name__ == "__main__":
    main()
