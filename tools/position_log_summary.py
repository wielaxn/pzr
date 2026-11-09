#!/usr/bin/env python3
"""Summarises a position log written by `pz-client --single-player --position-log FILE.jsonl`.

    python3 tools/position_log_summary.py FILE.jsonl [--rows 20] [--json]
    python3 tools/position_log_summary.py --check FILE.jsonl [--report REPORT.json]

The log is JSON lines: a header (`"kind":"header"`, format `pzr-position-log/1`), one `"kind":"update"` line for each noted game
update (60 a second) and, when the client ended in order, an `"kind":"end"` line. A client that was killed leaves no end line and may
leave a last line cut short; that line is ignored. The summary prints:

  * the duration (wall clock and updates) and the distance walked;
  * the least distance from the player's centre to a blocked edge of its square, and where;
  * the longest time spent within NEAR_EDGE tile of a blocked edge with the keys pushing into it;
  * every crossing: two consecutive places in different squares where the edge between them was blocked, by the facts in the log
    (the blocked sides and corners of the square the player left, or the same edge seen from the square it came to);
  * a table of the places where the player was stopped against an edge.

`--check` is for tests: it exits 1 when the log is not well formed (header first, strictly rising update numbers, finite places, the
fields of every update line), and with `--report` when the last place differs from the final place of the client's run report
(`play.player`). It prints one line and nothing else.
"""
import argparse
import json
import math
import sys
from pathlib import Path

FORMAT = "pzr-position-log/1"
UPDATES_PER_SECOND = 60.0
# A player this close to a blocked edge, with the keys pushing into it, is "against" it (the stock stops about 0.45 tile short).
NEAR_EDGE = 0.5
# The keys must push into the edge with at least this share of their direction (a key pair along the edge has none).
PUSH_MINIMUM = 0.1
# Two consecutive noted places further apart than this are a jump (the spawn, a teleport), not a step.
JUMP_TILES = 3.0
# A step of an update shorter than this is standing still.
STANDING_STEP = 1e-3
REQUIRED_UPDATE_FIELDS = ("n", "ms", "keys", "pos", "sq", "hit", "edges", "corners", "cam")
SIDE_NORMALS = {"N": (0, -1), "S": (0, 1), "W": (-1, 0), "E": (1, 0)}
# World direction of each key on the screen (north is towards smaller y): W goes north-west, S south-east, A south-west, D north-east.
KEY_DIRECTIONS = {"W": (-1, -1), "S": (1, 1), "A": (-1, 1), "D": (1, -1)}
OPPOSITE = {"N": "S", "S": "N", "W": "E", "E": "W", "NE": "SW", "SW": "NE", "SE": "NW", "NW": "SE"}
STEP_NAMES = {(0, -1): "N", (0, 1): "S", (-1, 0): "W", (1, 0): "E", (1, -1): "NE", (1, 1): "SE", (-1, 1): "SW", (-1, -1): "NW"}


def read_log(path):
    """Returns (header, updates, end, notes). Lines that do not parse are noted and skipped (a killed client cuts its last line)."""
    header, updates, end, notes = None, [], None, []
    lines = Path(path).read_text().splitlines()
    for number, text in enumerate(lines, 1):
        if not text.strip():
            continue
        try:
            line = json.loads(text)
        except json.JSONDecodeError:
            notes.append(f"line {number} is not JSON" + (" (cut short by a kill)" if number == len(lines) else ""))
            continue
        kind = line.get("kind")
        if kind == "header":
            if header is None:
                header = line
            else:
                notes.append(f"line {number}: a second header; only the first run is summarised")
                break
        elif kind == "update":
            updates.append(line)
        elif kind == "end":
            end = line
    return header, updates, end, notes


def check_log(header, updates):
    """The problems of a log that is not well formed; empty when it is."""
    problems = []
    if header is None:
        return ["no header line"]
    if header.get("format") != FORMAT:
        problems.append(f"format is {header.get('format')!r}, not {FORMAT!r}")
    previous = 0
    for line in updates:
        missing = [key for key in REQUIRED_UPDATE_FIELDS if key not in line]
        if missing:
            problems.append(f"update {line.get('n')}: missing {missing}")
            break
        if line["n"] <= previous:
            problems.append(f"update numbers do not rise: {previous} then {line['n']}")
            break
        previous = line["n"]
        if not all(isinstance(v, (int, float)) and math.isfinite(v) for v in line["pos"]):
            problems.append(f"update {line['n']}: the place is not finite")
            break
    if not updates:
        problems.append("no update lines")
    return problems


def push_direction(keys):
    """The world direction (east, south) of the held keys as a unit vector, or (0, 0). Forward wins over backward; left and right cancel."""
    vertical = "W" if "W" in keys else ("S" if "S" in keys else "")
    horizontal = "" if ("A" in keys) == ("D" in keys) else ("A" if "A" in keys else "D")
    east = south = 0
    for key in (vertical, horizontal):
        if key:
            east += KEY_DIRECTIONS[key][0]
            south += KEY_DIRECTIONS[key][1]
    length = math.hypot(east, south)
    return (east / length, south / length) if length else (0.0, 0.0)


def pushed_edges(line):
    """The blocked sides of the update's square that the keys push into and the player stands within NEAR_EDGE of: [(side, gap, blocker)]."""
    direction = push_direction(line.get("keys", ""))
    found = []
    for side, (blocker, gap) in line["edges"].items():
        normal = SIDE_NORMALS[side]
        if gap <= NEAR_EDGE and direction[0] * normal[0] + direction[1] * normal[1] > PUSH_MINIMUM:
            found.append((side, gap, blocker))
    return found


def distance_walked(updates):
    total, jumps = 0.0, 0
    for before, after in zip(updates, updates[1:]):
        if before["pos"][2] != after["pos"][2]:
            continue
        step = math.hypot(after["pos"][0] - before["pos"][0], after["pos"][1] - before["pos"][1])
        if step > JUMP_TILES:
            jumps += 1
        else:
            total += step
    return total, jumps


def closest_blocked_edge(updates):
    """(gap, update line, side, blocker) of the least distance from a centre to a blocked edge of its square, or None."""
    best = None
    for line in updates:
        for side, (blocker, gap) in line["edges"].items():
            if best is None or gap < best[0]:
                best = (gap, line, side, blocker)
    return best


def longest_push(updates):
    """The longest run of consecutive updates against a blocked edge with the keys pushing: (seconds, first, last, side, blocker)."""
    best, run = None, []
    for line in updates + [None]:
        against = pushed_edges(line) if line is not None else []
        if against and run and line["n"] - run[-1][0]["n"] <= 1:
            run.append((line, against))
            continue
        if run:
            seconds = (run[-1][0]["n"] - run[0][0]["n"] + 1) / UPDATES_PER_SECOND
            if best is None or seconds > best[0]:
                nearest = min(run[-1][1], key=lambda edge: edge[1])
                best = (seconds, run[0][0], run[-1][0], nearest[0], nearest[2])
        run = [(line, against)] if against else []
    return best


def crossings(updates):
    """Consecutive places in different squares with a blocked edge between them, by the log's own facts; and the pairs that cannot be judged."""
    found, unchecked = [], 0
    for before, after in zip(updates, updates[1:]):
        if before["pos"][2] != after["pos"][2]:
            continue
        step = (after["sq"][0] - before["sq"][0], after["sq"][1] - before["sq"][1])
        if step == (0, 0):
            continue
        name = STEP_NAMES.get(step)
        if name is None:
            unchecked += 1
            continue
        if after["n"] - before["n"] > 1 and max(abs(step[0]), abs(step[1])) > 1:
            unchecked += 1
            continue
        blocker = (before["edges"].get(name) or [None])[0] or before["corners"].get(name)
        blocker = blocker or (after["edges"].get(OPPOSITE[name]) or [None])[0] or after["corners"].get(OPPOSITE[name])
        if blocker:
            found.append({"from_update": before["n"], "to_update": after["n"], "from": before["pos"][:2], "to": after["pos"][:2],
                          "direction": name, "blocker": blocker, "keys": before["keys"]})
    return found, unchecked


def stops(updates):
    """Episodes of consecutive updates with the step blocked: the places where the player met an edge."""
    episodes, run = [], []
    for line in updates + [None]:
        if line is not None and line["hit"] and (not run or line["n"] - run[-1]["n"] <= 1):
            run.append(line)
            continue
        if run:
            episodes.append(episode_of(run))
        run = [line] if line is not None and line["hit"] else []
    return episodes


def episode_of(run):
    first, last = run[0], run[-1]
    gaps = [gap for line in run for _, (_, gap) in line["edges"].items()]
    return {
        "update": first["n"], "seconds": first["ms"] / 1000.0, "updates": len(run),
        "place": last["pos"][:2], "sides": last["hit"]["sides"], "by": last["hit"]["by"],
        "gap": min(gaps) if gaps else None, "keys": first["keys"],
        "stopped": (last.get("speed") or 0.0) < STANDING_STEP * UPDATES_PER_SECOND,
    }


def summary_of(header, updates, end, notes):
    first, last = updates[0], updates[-1]
    walked, jumps = distance_walked(updates)
    found, unchecked = crossings(updates)
    closest = closest_blocked_edge(updates)
    push = longest_push(updates)
    return {
        "format": header["format"], "build": header.get("build"), "install": header.get("install"),
        "settings": header.get("settings"), "start": header.get("start"), "zoom": header.get("zoom"),
        "every": header.get("every", 1), "ended_in_order": end is not None, "notes": notes,
        "updates_logged": len(updates), "first_update": first["n"], "last_update": last["n"],
        "wall_seconds": (last["ms"] - first["ms"]) / 1000.0,
        "game_seconds": (last["n"] - first["n"]) / UPDATES_PER_SECOND,
        "distance": walked, "jumps": jumps,
        "closest_blocked_edge": None if closest is None else {
            "gap": closest[0], "update": closest[1]["n"], "place": closest[1]["pos"][:2], "side": closest[2], "blocker": closest[3]},
        "longest_push": None if push is None else {
            "seconds": push[0], "from_update": push[1]["n"], "to_update": push[2]["n"], "place": push[2]["pos"][:2],
            "side": push[3], "blocker": push[4]},
        "crossings": found, "unchecked_pairs": unchecked,
        "stops": stops(updates),
        "final_place": last["pos"],
    }


def print_summary(summary, rows):
    out = print
    out(f"position log {summary['format']}: {summary['updates_logged']} updates ({summary['first_update']} to {summary['last_update']}), "
        f"every {summary['every']}, {'ended in order' if summary['ended_in_order'] else 'no end line (the client was killed or is still running)'}")
    out(f"install {summary['install']}  build {summary['build']}  settings {summary['settings']}  zoom {summary['zoom']}  start {summary['start']}")
    for note in summary["notes"]:
        out(f"note: {note}")
    out(f"duration: {summary['wall_seconds']:.1f} s of wall clock, {summary['game_seconds']:.1f} s of game")
    out(f"distance walked: {summary['distance']:.2f} tiles" + (f" (+{summary['jumps']} jumps left out)" if summary["jumps"] else ""))
    edge = summary["closest_blocked_edge"]
    if edge:
        out(f"closest blocked edge: {edge['gap']:.3f} tile ({edge['side']} side, {edge['blocker']}) at update {edge['update']}, "
            f"place ({edge['place'][0]:.3f}, {edge['place'][1]:.3f})")
    else:
        out("closest blocked edge: none seen (no blocked edge on any square the player stood on)")
    push = summary["longest_push"]
    if push:
        out(f"longest push within {NEAR_EDGE} tile of a blocked edge: {push['seconds']:.2f} s (updates {push['from_update']} to {push['to_update']}, "
            f"{push['side']} side, {push['blocker']}) at ({push['place'][0]:.3f}, {push['place'][1]:.3f})")
    else:
        out(f"longest push within {NEAR_EDGE} tile of a blocked edge: none")
    out(f"crossings of a blocked edge: {len(summary['crossings'])}" + (f" ({summary['unchecked_pairs']} pairs could not be judged)" if summary["unchecked_pairs"] else ""))
    for crossing in summary["crossings"][:rows]:
        out(f"  updates {crossing['from_update']} to {crossing['to_update']}: ({crossing['from'][0]:.3f}, {crossing['from'][1]:.3f}) to "
            f"({crossing['to'][0]:.3f}, {crossing['to'][1]:.3f}) went {crossing['direction']} over a {crossing['blocker']} (keys {crossing['keys'] or '-'})")
    out(f"stops against an edge: {len(summary['stops'])}")
    if summary["stops"]:
        out(f"  {'update':>7} {'t(s)':>7} {'x':>10} {'y':>10} {'sides':<5} {'by':<7} {'gap':>6} {'keys':<5} {'updates':>7} stopped")
        for stop in summary["stops"][:rows]:
            gap = "-" if stop["gap"] is None else f"{stop['gap']:.3f}"
            out(f"  {stop['update']:>7} {stop['seconds']:>7.1f} {stop['place'][0]:>10.3f} {stop['place'][1]:>10.3f} {stop['sides']:<5} "
                f"{stop['by'] or '-':<7} {gap:>6} {stop['keys'] or '-':<5} {stop['updates']:>7} {'yes' if stop['stopped'] else 'no'}")
        if len(summary["stops"]) > rows:
            out(f"  ... {len(summary['stops']) - rows} more (--rows)")


def run_check(path, report_path):
    header, updates, end, notes = read_log(path)
    problems = check_log(header, updates)
    if not problems and report_path:
        report = json.loads(Path(report_path).read_text())
        final = (report.get("play") or {}).get("player")
        last = updates[-1]["pos"]
        if final is None:
            problems.append("the report has no final place (play.player)")
        elif [last[0], last[1]] != [final[0], final[1]]:
            problems.append(f"the last place {last[:2]} is not the report's final place {final[:2]}")
    if problems:
        print("position log BAD: " + "; ".join(problems))
        return 1
    print(f"position log ok: {len(updates)} updates, last {updates[-1]['n']}, " + ("ended in order" if end else "no end line"))
    return 0


def selftest():
    """A made-up log: one crossing of a blocked edge, one free step, one stop; the tool must find exactly those."""
    def line(n, x, y, keys="D", edges=None, corners=None, hit=None):
        return {"kind": "update", "n": n, "ms": n * 16, "keys": keys, "pos": [x, y, 0], "sq": [int(x // 1), int(y // 1)],
                "hit": hit, "edges": edges or {}, "corners": corners or {}, "cam": {}, "speed": 2.0}
    wall = {"E": ["wall", 0.45]}
    updates = [line(1, 5.4, 5.5, edges=wall), line(2, 5.6, 5.5, edges=wall, hit={"sides": "E", "by": "wall"}),
               line(3, 6.1, 5.5), line(4, 6.2, 5.5)]
    found, unchecked = crossings(updates)
    assert [c["from_update"] for c in found] == [2] and unchecked == 0, found
    assert len(stops(updates)) == 1
    assert closest_blocked_edge(updates)[0] == 0.45
    assert push_direction("D")[0] > 0 > push_direction("D")[1]
    assert push_direction("AD") == (0.0, 0.0)
    print("selftest ok")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("log", nargs="?", help="the position log (JSON lines)")
    parser.add_argument("--selftest", action="store_true", help="run the tool's own test on a made-up log")
    parser.add_argument("--check", action="store_true", help="only check that the log is well formed; exit 1 when it is not")
    parser.add_argument("--report", help="with --check: the client's --report file; its final place must be the log's last place")
    parser.add_argument("--rows", type=int, default=20, help="the most rows of each table (default 20)")
    parser.add_argument("--json", action="store_true", help="print the summary as JSON")
    args = parser.parse_args()
    if args.selftest:
        return selftest()
    if args.log is None:
        parser.error("the position log file is needed")
    if args.check:
        return run_check(args.log, args.report)
    header, updates, end, notes = read_log(args.log)
    problems = check_log(header, updates)
    if problems:
        print("position log BAD: " + "; ".join(problems), file=sys.stderr)
        return 1
    summary = summary_of(header, updates, end, notes)
    if args.json:
        print(json.dumps(summary, indent=1))
    else:
        print_summary(summary, args.rows)
    return 0


if __name__ == "__main__":
    sys.exit(main())
