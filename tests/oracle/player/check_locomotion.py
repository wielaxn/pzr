#!/usr/bin/env python3
"""Reads a client motion run of the locomotion probes (tests/oracle/player/locomotion_*.lua) and prints the numbers the specs spec/sim/player-locomotion.md and
spec/sim/player-collision.md cite. Usage: check_locomotion.py mod_output.jsonl [part ...]   (parts: collide sneak trees ground stairs walkto surfaces; default all)

Speeds are tiles per second between two updates of the recorded stretch over the time the updates' frame multipliers add up to (tf / 30 s each), taken as the
median over windows of 30 updates once the stretch is 40 updates old (past the start-up curve of client-rates G4, which is 50 updates for a run: the window
starts at 70 for runs and sprints). Standard library only.
"""
import json
import math
import statistics
import sys


def load(path):
    rows, evs = {}, []
    for line in open(path):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "row":
            rows.setdefault(r["tag"], []).append(r)
        elif r.get("kind") == "ev":
            evs.append(r)
    return rows, evs


def dist(a, b):
    return math.hypot(a["x"] - b["x"], a["y"] - b["y"])


def speed_windows(rs, start, win=30):
    """Median speed of windows of `win` updates, moving rows only, from update `start` on."""
    out = []
    for i in range(start, len(rs) - win, win // 2):
        a, b = rs[i]["p"], rs[i + win]["p"]
        t = sum(r["tf"] for r in rs[i + 1:i + win + 1]) / 30.0
        if t > 0:
            out.append(dist(a, b) / t)
    return out


def median_speed(rs, start):
    w = [s for s in speed_windows(rs, start) if s > 0.05]
    return statistics.median(w) if w else None


def moving_start(rs):
    for i, r in enumerate(rs):
        if i and dist(r["p"], rs[i - 1]["p"]) > 0.005:
            return i
    return 0


def states(rs):
    out, last = [], None
    for r in rs:
        st = r["p"]["st"]
        if st != last:
            out.append([st, 1])
            last = st
        else:
            out[-1][1] += 1
    return out


def part_collide(rows, evs):
    print("== collide: stop distance at the wall x = 10725 (west face), lateral offsets and gaits")
    for tag in sorted(rows):
        rs = rows[tag]
        if tag.startswith("wallE_"):
            xs = [r["p"]["x"] for r in rs]
            print(f"{tag}: end x {xs[-1]:.3f} (short by {10725 - xs[-1]:.3f}), max x {max(xs):.3f}, y {rs[0]['p']['y']:.2f} -> {rs[-1]['p']['y']:.2f}, states {states(rs)[:4]}")
        elif tag.startswith("wallA_"):
            a, b = rs[0]["p"], rs[-1]["p"]
            print(f"{tag}: from {a['x']:.2f},{a['y']:.2f} to {b['x']:.3f},{b['y']:.3f} (x short {10725 - b['x']:.3f}), slide along y {b['y'] - a['y']:+.2f}, states {states(rs)[:4]}")
    print("== wall end and closed door")
    for ev in evs:
        if ev.get("ev") in ("wall_end", "no_wall_end"):
            print(ev)
    for tag in sorted(rows):
        if tag.startswith("corner_") or tag.startswith("door_closed_"):
            rs = rows[tag]
            a, b = rs[0]["p"], rs[-1]["p"]
            print(f"{tag}: from {a['x']:.3f},{a['y']:.3f} to {b['x']:.3f},{b['y']:.3f}, states {states(rs)[:5]}")
    print("== zombie contact")
    for tag in sorted(rows):
        if tag.startswith("zbump_") or tag.startswith("zoverlap_"):
            rs = rows[tag]
            ds = []
            for r in rs:
                if r["z"]:
                    ds.append(math.hypot(r["p"]["x"] - r["z"][0]["x"], r["p"]["y"] - r["z"][0]["y"]))
            line = f"{tag}: {len(rs)} updates, player {rs[0]['p']['x']:.3f},{rs[0]['p']['y']:.3f} -> {rs[-1]['p']['x']:.3f},{rs[-1]['p']['y']:.3f}"
            if ds:
                line += f", distance to zombie min {min(ds):.3f} first {ds[0]:.3f} last {ds[-1]:.3f}; every 5th: " + " ".join(f"{d:.3f}" for d in ds[::5][:14])
            print(line + f", states {states(rs)[:6]}")
    for ev in evs:
        if ev.get("ev") in ("zbump_end", "zoverlap_end", "player_down", "no_zombie"):
            print(ev)


def part_sneak(rows, evs):
    print("== sneak: variables and speeds at full endurance")
    for ev in evs:
        if ev.get("ev") == "vars":
            print({k: ev[k] for k in ev if k in ("tag", "walk", "run", "sneaking", "nearWall", "endurance", "idle", "limp")})
    for tag in sorted(rows):
        if tag.startswith(("stand_", "sneak_")):
            rs = rows[tag]
            s0 = moving_start(rs)
            gait = tag.split("_")[1]
            sp = median_speed(rs, s0 + (70 if gait != "walk" else 40))
            print(f"{tag}: speed {sp if sp is None else round(sp, 4)} tiles/s (moving from update {s0} of {len(rs)}), end endurance {rs[-1]['p'].get('end_')}, states {states(rs)[:3]}")


def part_trees(rows, evs):
    print("== trees")
    for ev in evs:
        if ev.get("ev") in ("arm_square", "trees_flags", "tree_found", "tree_size_absent", "tree_row_not_free"):
            print(ev)
    for tag in sorted(rows):
        if tag.startswith("tree_"):
            rs = rows[tag]
            s0 = moving_start(rs)
            ws = [round(s, 3) for s in speed_windows(rs, s0, 20)]
            print(f"{tag}: windows of 20 updates (tiles/s) {ws[:14]}")


def part_ground(rows, evs):
    print("== ground")
    for ev in evs:
        if ev.get("ev") in ("ground", "no_street", "no_sand"):
            print(ev)
    for tag in sorted(rows):
        if tag.startswith("field_"):
            rs = rows[tag]
            s0 = moving_start(rs)
            print(f"{tag}: speed {median_speed(rs, s0 + (70 if 'run' in tag else 40))}")


def part_stairs(rows, evs):
    print("== stairs with run-up (z by y, speeds on the stairs squares y 10168..10165)")
    for ev in evs:
        if ev.get("ev", "").startswith("stairs_runup"):
            print(ev)
    for tag in sorted(rows):
        if tag.startswith("stairs_runup_"):
            rs = rows[tag]
            on = [r for r in rs if 10165.0 <= r["p"]["y"] <= 10168.0]
            flat = [r for r in rs if 10170.0 <= r["p"]["y"] <= 10174.0]
            sp_on = speed_windows(on, 0, min(20, max(4, len(on) // 3))) if len(on) > 8 else []
            sp_flat = speed_windows(flat, 0, 20) if len(flat) > 25 else []
            print(f"{tag}: on stairs {len(on)} updates, speeds {[round(s, 3) for s in sp_on]}; flat before {[round(s, 3) for s in sp_flat]}; z at y 10167.5/10166.5/10165.5: "
                  + ", ".join(f"{min(rs, key=lambda r: abs(r['p']['y'] - y))['p']['z']:.3f}" for y in (10167.5, 10166.5, 10165.5)))


def part_walkto(rows, evs):
    print("== walk-to")
    for ev in evs:
        if ev.get("ev", "").startswith("walkto"):
            print(ev)
    for tag in sorted(rows):
        if tag.startswith("walkto_"):
            rs = rows[tag]
            s0 = moving_start(rs)
            print(f"{tag}: speed {median_speed(rs, s0 + 50)} end {rs[-1]['p']['x']:.3f},{rs[-1]['p']['y']:.3f}, states {states(rs)[:5]}")


def part_surfaces(rows, evs):
    print("== surfaces")
    for ev in evs:
        if ev.get("ev") == "surface_run":
            print(ev)
    for tag in sorted(rows):
        if tag.startswith("surf_"):
            rs = rows[tag]
            s0 = moving_start(rs)
            print(f"{tag}: speed {median_speed(rs, s0 + (70 if tag.endswith('run') else 40))}")



def part_toggle(rows, evs):
    print("== toggles, auto-walk, umbrella, Athletic")
    for ev in evs:
        if ev.get("ev", "").startswith(("toggle_", "run_tap", "autowalk", "umbrella", "athletic")):
            print(ev)
    for tag in sorted(rows):
        if tag.startswith(("toggle_", "autowalk", "umbrella_", "athletic_")):
            rs = rows[tag]
            s0 = moving_start(rs)
            gait = "run" if ("sprint" in tag or "umbrella" in tag) else "walk"
            print(f"{tag}: {len(rs)} updates, moving from {s0}, speed {median_speed(rs, s0 + (70 if gait != 'walk' else 40))}, states {states(rs)[:5]}, "
                  f"sprint flag true in {sum(1 for r in rs if r['p']['flags'].get('isSprinting'))} rows, run flag in {sum(1 for r in rs if r['p']['flags'].get('isRunning'))}")


def part_drunk(rows, evs):
    print("== drunk")
    for ev in evs:
        if ev.get("ev", "").startswith("drunk"):
            print(ev)
    for tag in sorted(rows):
        if tag.startswith("drunk_"):
            rs = rows[tag]
            ys = [r["p"]["y"] for r in rs]
            print(f"{tag}: y spread {max(ys) - min(ys):.3f}, end {rs[-1]['p']['x']:.2f},{rs[-1]['p']['y']:.2f}, states {states(rs)[:5]}")

PARTS = {"toggle": part_toggle, "drunk": part_drunk, "collide": part_collide, "sneak": part_sneak, "trees": part_trees, "ground": part_ground, "stairs": part_stairs, "walkto": part_walkto, "surfaces": part_surfaces}

if __name__ == "__main__":
    rows, evs = load(sys.argv[1])
    for name in (sys.argv[2:] or list(PARTS)):
        PARTS[name](rows, evs)
