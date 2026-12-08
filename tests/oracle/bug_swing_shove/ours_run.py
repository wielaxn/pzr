#!/usr/bin/env python3
"""BUG-DOUBLE-SWING and BUG-SHOVE-LOOK in OUR client: the trials of `trials.py` played with real X input in one started game, one `--position-log` for the run.

    python3 tests/oracle/bug_swing_shove/ours_run.py --out .local/golden/bug_swing_shove/ours-a [--only REGEX] [--binary PATH] [--shots]

One client on a private Xvfb (`-nosound` in front of `pzr`, scratch home and cache, no `WAYLAND_DISPLAY`), under the client lock. Per trial the character is put at the start
place, given the trial's item, the steps are sent at their times (REAL events, so each lands within a few updates), and the update each step was sent at is read from the
position log (`started_unix_ms` plus the row's `ms`). Writes `ours.json`: per trial the steps with their updates, the rows of the position log reduced to what the analysis
needs (update, keys, aim flag, speed, place, the layers' states and nodes, the playing clips), and the Lua logger's events (`OnWeaponSwing` and the others with the logger's update).
With `--shots` every shove trial is played once for each of SHOT_OFFSETS (named `NAME@OFFSET`) with one picture that many updates after the shove key went down by the wall clock; `ours.json` has per trial `shots`: the update the picture was taken at and the clips playing then.
Analysis: `report.py ours.json`.
"""
import argparse
import json
import re
import shutil
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from ours_session import Ours, ROOT, lock_or_exit  # noqa: E402
import trials as T  # noqa: E402

XDO_KEY = {"shift": "Shift_L", "ctrl": "Control_L", "space": "space", "F8": "F8", "s": "s", "a": "a", "w": "w", "d": "d"}
SETTLE_S = 3.0
UPDATE_S = 1.0 / 60.0
LOGGER_LOAD = ('local r=getFileReader("ours_logger.lua",false) local t={} while true do local l=r:readLine() if l==nil then break end t[#t+1]=l end r:close() '
               'local f,e=loadstring(table.concat(t,"\\n")) if not f then return e end return f()')
SHOT_OFFSETS = (3, 6, 9, 12, 15, 18, 21, 24, 30)   # updates after the shove key went down: one picture per trial, the trial repeated for each


def equip(o, item, given):
    """Puts `item` ("Base.X" or "Base.X:both" or None) in the hands; items are given once per run."""
    o.exec("local p=getSpecificPlayer(0) p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) return 'cleared'")
    if not item:
        return
    name, _, hands = item.partition(":")
    if name not in given:
        given[name] = o.ask(f"give {name} 10", "gave").split()[1]
    o.ask(f"hold {given[name]} {'both' if hands == 'both' else 'primary'}", "hands")


def release_everything(o):
    for key in ("shift", "s", "a", "F8", "ctrl", "space"):
        o.key(XDO_KEY[key], False)
    for button in (1, 3):
        o.button(button, False)


def send(o, step):
    kind = step[1]
    if kind == "key":
        o.key(XDO_KEY[step[2]], bool(step[3]))
    elif kind == "button":
        o.button(step[2], bool(step[3]))
    elif kind == "move":
        o.move(step[2], step[3])


def play(o, trial, shots, taken):
    """Sends the steps at their times; returns the list of (step, wall time asked, wall time answered) and the wall time of the trial's start and end."""
    steps = sorted(trial["steps"], key=lambda s: s[0])
    sent = []
    start = time.time() + 0.3
    shove_at = next((s[0] for s in steps if s[1] == "key" and s[2] == "space" and s[3] == 1), None) if trial.get("shot") is not None else None
    for index, step in enumerate(steps):
        wait = start + step[0] * UPDATE_S - time.time()
        if wait > 0:
            time.sleep(wait)
        asked = time.time()
        send(o, step)
        sent.append({"step": step, "asked": asked, "answered": time.time()})
        if shots and shove_at is not None and step[0] == shove_at and step[1] == "key" and step[3] == 1:
            take_shot(o, trial["name"], trial["shot"], asked, taken)
    end = start + trial["updates"] * UPDATE_S
    time.sleep(max(0.0, end - time.time()))
    return sent, start, end


def take_shot(o, name, offset, asked, taken):
    """One picture `offset` updates after the key went down (the wall clock), with the time the grab took."""
    wait = asked + offset * UPDATE_S - time.time()
    if wait > 0:
        time.sleep(wait)
    before = time.time()
    o.shot(name)
    taken[name] = (before, time.time())


def reduce_row(row):
    layers = []
    for layer in row["anim"]["layers"]:
        nodes = [{"name": n["name"], "weight": n["weight"], "leaving": n["leaving"],
                  "clips": [[t["clip"], round(t["time"], 3), round(t["share"], 3)] for t in n["tracks"] if t["share"] > 0.0]} for n in layer["nodes"]]
        layers.append({"state": layer["state"], "nodes": nodes})
    return {"n": row["n"], "ms": row["ms"], "keys": row["keys"], "aim": row["aim"], "speed": round(row["speed"], 3), "pos": [round(v, 3) for v in row["pos"][:2]],
            "facing": round(row["facing"], 3), "gait": row["gait"], "state": row["anim"]["state"], "layers": layers, "hit": row["hit"]}


def read_position_log(path):
    lines = [json.loads(line) for line in Path(path).read_text().splitlines() if line.startswith("{")]
    header = lines[0]
    return header, [r for r in lines[1:] if r.get("kind") == "update"]


def rows_between(header, rows, t0, t1):
    base = header["started_unix_ms"]
    lo, hi = t0 * 1000 - base, t1 * 1000 - base
    return [r for r in rows if lo <= r["ms"] <= hi]


def update_of(header, rows, wall):
    base = header["started_unix_ms"]
    ms = wall * 1000 - base
    for r in rows:
        if r["ms"] >= ms:
            return r["n"]
    return rows[-1]["n"] if rows else None


def shot_facts(header, rows, origin, span):
    """The update a picture was taken at (the middle of the grab, the trial's own count) and the attack clips playing in that update's row: the picture shows that pose."""
    n = update_of(header, rows, (span[0] + span[1]) / 2)
    row = next((r for r in rows if r["n"] == n), None)
    clips = [[t["clip"], round(t["time"], 3), round(t["share"], 3)] for layer in row["anim"]["layers"] for node in layer["nodes"] for t in node["tracks"]
             if t["share"] > 0.02 and t["clip"].startswith("Bob_") and ("Shove" in t["clip"] or "Attack" in t["clip"])] if row else []
    return {"update": n - origin if n is not None else None, "grab_ms": round((span[1] - span[0]) * 1000), "clips": clips}


def finish(out, result):
    """The position log is complete once the client has exited: cut each trial's rows out of it and write ours.json."""
    path = out / "position.jsonl"
    if not path.exists():
        (out / "ours.json").write_text(json.dumps(result, default=str))
        return
    header, rows = read_position_log(path)
    for trial in result["trials"]:
        segment = rows_between(header, rows, trial["start"] - 0.1, trial["end"] + 0.2)
        trial["steps"] = [dict(step=s["step"], asked_update=update_of(header, rows, s["asked"]), answered_update=update_of(header, rows, s["answered"])) for s in trial.pop("sent")]
        trial["start_update"] = update_of(header, rows, trial.pop("start"))
        trial.pop("end")
        trial["rows"] = [reduce_row(r) for r in segment]
        trial["shots"] = {name: shot_facts(header, rows, trial["start_update"], span) for name, span in trial.pop("taken").items()}
    (out / "ours.json").write_text(json.dumps(result, default=str))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", required=True)
    parser.add_argument("--only", default="", help="a regex on the trial names")
    parser.add_argument("--binary", default=str(ROOT / "crates" / "target" / "release" / "pz-client"))
    parser.add_argument("--window", default="1280x720", type=lambda t: tuple(int(v) for v in t.lower().split("x")))
    parser.add_argument("--shots", action="store_true")
    parser.add_argument("--repeat", type=int, default=1)
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    wanted = [t for t in T.all_trials() if re.search(args.only, t["name"])] if args.only else T.all_trials()
    if args.shots:
        wanted = [dict(t, name=f"{t['name']}@{off}", shot=off) for t in wanted if t["name"].startswith("S_") for off in SHOT_OFFSETS] + [t for t in wanted if not t["name"].startswith("S_")]
    lock = lock_or_exit()
    o = Ours(out, args.binary, args.window)
    result = {"binary": args.binary, "binary_mtime": time.ctime(Path(args.binary).stat().st_mtime), "window": list(args.window), "trials": []}
    try:
        result["start"] = o.boot()
        shutil.copy(HERE / "ours_logger.lua", o.cache / "Lua" / "ours_logger.lua")
        result["logger"] = o.exec(LOGGER_LOAD)
        given = {}
        for repeat in range(args.repeat):
            for trial in wanted:
                release_everything(o)
                o.ask(f"stand_at {trial['start'][0]} {trial['start'][1]}", "stood")
                equip(o, trial["item"], given)
                o.exec("BUGSWING_RESET() return 'reset'")
                time.sleep(SETTLE_S)
                taken = {}
                sent, start, end = play(o, trial, args.shots, taken)
                release_everything(o)
                o.exec("BUGSWING_DUMP()")
                time.sleep(0.5)
                events = ""
                dump = o.cache / "Lua" / "bug_swing_rows.txt"
                if dump.exists():
                    tail = [l for l in dump.read_text().splitlines() if l.startswith("#events")]
                    events = tail[-1] if tail else ""
                result["trials"].append({"name": trial["name"], "repeat": repeat, "item": trial["item"], "sent": sent, "start": start, "end": end, "events": events, "taken": taken})
                print(f"{trial['name']}: {events}", flush=True)
    except Exception as error:
        result["error"] = repr(error)
        print("error", repr(error))
    finally:
        o.stop()
        lock.close()
    finish(out, result)
    return 1 if "error" in result else 0


if __name__ == "__main__":
    sys.exit(main())
