#!/usr/bin/env python3
"""Reads the trial results of ours (`ours.json` of ours_run.py) or of the stock (`stock.json` of stock_to_json.py) and prints, per trial, the steps with their updates and the swings.

    python3 tests/oracle/bug_swing_shove/report.py RESULT.json [RESULT2.json ...] [--trial REGEX] [--detail NAME] [--json OUT]

Both sides give the same record: per trial the steps (the update each was asked at and answered at), the per-update rows (`n`, `speed`, `pos`, `layers` with their nodes and the clips
playing: name, time, share or weight) and the events the Lua saw (`OnWeaponSwing`, `OnWeaponSwingHitPoint`, `OnPlayerAttackFinished`, each with the update of the logger).
A SWING is a run of updates (a gap of up to GAP updates joins) in which a clip of an attack or shove plays with a share or weight above MIN_SHARE; the table gives its first and
last update, the clips with their first update, and what the keys and the speed were at its start. Updates are the client's own counter relative to the trial's first row.
"""
import argparse
import json
import re
import sys
from pathlib import Path

ATTACK_CLIP = re.compile(r"^Bob_(Attack|Shove|AimShove|Stomp|PistolWhip)", re.I)
MIN_SHARE = 0.02
GAP = 3


def clips_of(row):
    """The attack clips playing in a row: {clip: highest share}."""
    found = {}
    for layer in row["layers"]:
        for node in layer["nodes"]:
            for clip, _time, share in node["clips"]:
                if ATTACK_CLIP.match(clip) and share >= MIN_SHARE:
                    found[clip] = max(found.get(clip, 0.0), share)
    return found


CONTINUES = 0.03       # a clip time that is at most this much later than one of the update before is the same clip going on (a clip step is 0.007 to 0.02 an update)
RESTART_BELOW = 0.12   # a clip that appears or jumps back at a time under this starts a new swing


def attack_times(row):
    """The times of the attack clips playing in a row, one per track (a clip blended in two layers counts once per distinct time)."""
    times = set()
    for layer in row["layers"]:
        for node in layer["nodes"]:
            for clip, time, share in node["clips"]:
                if ATTACK_CLIP.match(clip) and share >= MIN_SHARE:
                    times.add((clip, round(time, 3)))
    return times


def swing_starts(rows):
    """The updates at which a swing's clip STARTS: an attack clip whose time does not continue any attack clip of the update before and is under RESTART_BELOW. A replay of the swing
    (a second start while the first one's clip still fades out, or after it) is a second start; a clip that goes on is not."""
    starts, previous = [], set()
    for row in rows:
        now = attack_times(row)
        for clip, time in now:
            continues = any(c == clip and 0.0 <= time - t <= CONTINUES for c, t in previous)
            if not continues and time < RESTART_BELOW:
                if not starts or starts[-1][0] != row["n"]:
                    starts.append((row["n"], clip))
        previous = now
    return starts


def swings_of(rows):
    """The swings: [{start, end, clips: {clip: first update}, ...}] in the rows' own update counts; a swing is one start of swing_starts and runs to the update its clip
    leaves (the next start or the last update an attack clip plays, the gap GAP joins the fade-out of a clip)."""
    starts = swing_starts(rows)
    swings = []
    for index, (n, clip) in enumerate(starts):
        if swings and swings[-1]["start"] == n:
            swings[-1]["clips"].setdefault(clip, n)
            continue
        row = next(r for r in rows if r["n"] == n)
        swings.append({"start": n, "end": n, "clips": {clip: n}, "keys": row.get("keys"), "speed": row.get("speed"), "state": row.get("state")})
    last = None
    for row in rows:
        if attack_times(row):
            for swing in swings:
                if swing["start"] <= row["n"]:
                    last = swing
            if last is not None:
                last["end"] = row["n"]
    return swings


def describe_steps(trial, origin):
    out = []
    for item in trial["steps"]:
        step = item["step"]
        what = f"{step[1]} {step[2]}" + (f" {'down' if step[3] else 'up'}" if len(step) > 3 and step[1] in ("key", "button") else "") if step[1] != "move" else f"move {step[2]},{step[3]}"
        asked = item["asked_update"]
        out.append(f"{what}@{asked - origin if asked is not None else '?'}")
    return "  ".join(out)


def analyse(trial):
    rows = trial["rows"]
    if not rows:
        return {"name": trial["name"], "error": "no rows"}
    origin = trial["start_update"] if trial.get("start_update") is not None else rows[0]["n"]
    return {"name": trial["name"], "origin": origin, "steps": describe_steps(trial, origin), "events": trial.get("events", ""),
            "swings": [{"start": s["start"] - origin, "end": s["end"] - origin, "length": s["end"] - s["start"] + 1, "clips": {c: n - origin for c, n in s["clips"].items()},
                        "keys": s["keys"], "speed": s["speed"]} for s in swings_of(rows)],
            "rows": len(rows)}


def detail(trial, origin, first=None, last=None):
    lines = []
    for row in trial["rows"]:
        u = row["n"] - origin
        if (first is not None and u < first) or (last is not None and u > last):
            continue
        layer_text = " | ".join(f"{layer.get('state')}:" + ",".join(f"{node['name']}[{'/'.join(c[0].replace('Bob_', '') + '@' + format(c[1], '.2f') + 'x' + format(c[2], '.2f') for c in node['clips'])}]" for node in layer["nodes"]) for layer in row["layers"])
        lines.append(f"{u:5d} keys={row.get('keys', ''):<6} aim={row.get('aim')} v={row.get('speed')} {layer_text}")
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("results", nargs="+")
    parser.add_argument("--trial", default="")
    parser.add_argument("--detail", default="")
    parser.add_argument("--range", default="", help="FIRST:LAST updates for --detail")
    parser.add_argument("--json", default="")
    args = parser.parse_args()
    summary = {}
    for path in args.results:
        data = json.loads(Path(path).read_text())
        print(f"== {path}  ({data.get('binary', data.get('label', ''))})")
        for trial in data["trials"]:
            if args.trial and not re.search(args.trial, trial["name"]):
                continue
            if args.detail and args.detail == trial["name"]:
                origin = trial["start_update"] if trial.get("start_update") is not None else trial["rows"][0]["n"]
                first, _, last = args.range.partition(":")
                print(detail(trial, origin, int(first) if first else None, int(last) if last else None))
                continue
            a = analyse(trial)
            summary.setdefault(path, []).append(a)
            if args.detail:
                continue
            print(f"{a['name']}: {len(a.get('swings', []))} swing(s)  events: {a.get('events', '')}")
            print(f"    steps: {a.get('steps')}")
            for s in a.get("swings", []):
                print(f"    swing updates {s['start']}..{s['end']} ({s['length']}), keys '{s['keys']}', speed {s['speed']}, clips {s['clips']}")
    if args.json:
        Path(args.json).write_text(json.dumps(summary, indent=1))


if __name__ == "__main__":
    sys.exit(main())
