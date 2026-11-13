#!/usr/bin/env python3
"""The circle-after-run comparison (owner report 2026-11-11): stock against ours per update and per circle, from position logs of the same key script.

    python3 tools/parity/player_motion/circle_report.py --stock .local/golden/player_motion/circle-a --ours .local/motion-circle/ours \
        [--scenarios circle_run_asdw_8,circle_owner] [--detail circle_run_asdw_8 --range 120:200] [--json OUT.json]

Per scenario and side (stock runs of one scenario are `<name>.jsonl`, `<name>@2.jsonl`...; clean runs only, a run with a hitch is listed and skipped):
 - the circle window: from the first key change after the lead-in to the last key release of the script;
 - `crawl`: updates in the window with a direction key held and a speed under CRAWL_SHARE of the steady speed of the run (the steady speed is the
   90th percentile of the speeds of the whole run: the gait's own speed), the number of stretches of such updates, the longest stretch;
 - `turn_around` / `turn_90` / `turning`: updates with the animation variables isTurningAround, isTurning90, isTurning true;
 - `obstacle`: updates in the window with an obstacle node live (vault, climb, trees: the stock climbs the fence and the trees of the start field; ours is stopped
   by them) or a collision in the log: a run with a non-zero count is not a locomotion comparison;
 - `turn_clip`: updates a turn-around clip node is live in the base layer; `no_node`: updates with no locomotion node (run, sprint, walk) live;
 - `loco_births`: how many updates a locomotion node appears that was not live in the update before (the run clip restarted);
 - `body_step`: mean and maximum of the body angle's step per update (degrees), `mean_speed`, `distance` over the window.
The per-update table (`--detail`) lists, for both sides side by side: keys, speed, body step, flags, the locomotion clips' weight, base nodes.
Python 3.11+, standard library only."""
import argparse
import json
import math
import statistics
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import logs  # noqa: E402
import scripts as sc  # noqa: E402

CRAWL_SHARE = 0.25          # a speed under this share of the lead-in's steady speed counts as a crawl
LOCO_NODES = ("defaultRun", "defaultSprint", "defaultWalk", "defaultSneakWalk", "defaultSneakRun")
LOCO_CLIPS = ("Bob_Run", "Bob_Walk", "Bob_Sprint")
MOVE_KEYS = set("WASD")
OBSTACLE_NODES = ("vault", "climb", "inTrees", "collide", "bump", "fall", "left", "right")     # nodes the stock plays at a fence, a tree or a wall


def flag(vars_, name):
    value = (vars_ or {}).get(name)
    if value is None:
        value = (vars_ or {}).get(name.lower())
    return str(value).lower() == "true"


def read_run(path, settle=sc.SETTLE):
    """Records of logs.load plus the animation variable flags and the live base-layer node names (kept apart from `nodes`, which the stock lists
    in text order)."""
    header, records = logs.load(path, settle)
    raw = [l for l in logs.read_lines(path) if l.get("kind") == "update"]
    stock = header.get("side") == "stock"
    by_su = {(l["su"] if stock else l["n"] - 1 - settle): l for l in raw}
    for r in records:
        anim = by_su[r["su"]].get("anim") or {}
        vars_ = anim.get("debug_vars") if stock else anim.get("vars")
        r["turning"], r["t90"], r["tround"] = (flag(vars_, n) for n in ("isTurning", "isTurning90", "isTurningAround"))
        r["hit"] = bool(by_su[r["su"]].get("hit")) or any(n.startswith(OBSTACLE_NODES) for n in r["nodes"] + r["turn_nodes"])
        r["loco"] = sum(w for c, w in r["tracks"].items() if c in LOCO_CLIPS)
    return header, records


def stretches(flags):
    """Runs of consecutive true values: [(first index, length)]."""
    out, start = [], None
    for i, f in enumerate(flags + [False]):
        if f and start is None:
            start = i
        elif not f and start is not None:
            out.append((start, i - start))
            start = None
    return out


def window_of(records):
    """(first, end) indices of the circle window: from the second key change to the last update that holds a direction key."""
    changes = [i for i in range(1, len(records)) if records[i]["keys"] != records[i - 1]["keys"]]
    moving = [i for i, r in enumerate(records) if MOVE_KEYS & set(r["keys"])]
    if len(changes) < 2 or not moving:
        return 0, 0
    return changes[1], moving[-1] + 1


def body_steps(records):
    return [math.degrees(logs.angle_difference(b["body"], a["body"])) for a, b in zip(records, records[1:]) if a["body"] is not None and b["body"] is not None]


def measure(records, laps_updates=None):
    first, end = window_of(records)
    win = records[first:end]
    if not win:
        return None
    speeds = sorted(r["speed"] for r in records)
    steady = speeds[int(0.9 * (len(speeds) - 1))]
    crawl = [bool(MOVE_KEYS & set(r["keys"])) and r["speed"] < CRAWL_SHARE * steady for r in win]
    runs = stretches(crawl)
    names = [set(n for n in r["nodes"] if n in LOCO_NODES) for r in records]
    births = sum(1 for i in range(first, end) if names[i] - names[i - 1])
    steps = body_steps(records[first - 1:end])
    return {
        "window_updates": len(win), "steady_speed": round(steady, 3), "mean_speed": round(statistics.mean(r["speed"] for r in win), 3),
        "min_speed": round(min(r["speed"] for r in win), 3), "distance": round(sum(r["speed"] for r in win) / logs.UPDATES_PER_SECOND, 2),
        "crawl_updates": sum(crawl), "crawl_stretches": len(runs), "crawl_longest": max((n for _, n in runs), default=0),
        "turn_around": sum(r["tround"] for r in win), "turn_90": sum(r["t90"] for r in win), "turning": sum(r["turning"] for r in win),
        "turn_clip": sum(1 for r in win if any(n.startswith("turn_") for n in r["nodes"] + r["turn_nodes"])),
        "obstacle": sum(1 for r in win if r["hit"]),
        "no_node": sum(1 for i in range(first, end) if not names[i]), "loco_births": births,
        "body_step_mean": round(statistics.mean(steps), 3) if steps else None, "body_step_max": round(max(steps), 3) if steps else None,
    }


def stock_runs(folder, name):
    """Paths of the clean runs of a scenario in a stock folder, and the number of runs skipped for a hitch."""
    paths = sorted(Path(folder).glob(f"{name}.jsonl")) + sorted(Path(folder).glob(f"{name}@*.jsonl"))
    clean = [p for p in paths if logs.is_clean(p)]
    return clean, len(paths) - len(clean)


SPEED_DIFF = 0.25           # tiles a second: a speed difference above this is a difference (the stock's clean runs agree to 0.02)
CIRCLE_FROM = sc.CIRCLE_LEAD   # the first update after the lead-in run (the start turn from rest, 0 to 50, is a separate comparison: start_run_*)
POSITION_DIFF = 0.05        # tiles: the path difference (as displacement from the place at update 0) above which the paths have parted


def first_differences(stock, ours):
    """The first script update at which each of speed, the turn flags, the live locomotion nodes, the body angle and the path part, and the path error
    over the whole run: {name: su or None, ...}."""
    s, o = {r["su"]: r for r in stock}, {r["su"]: r for r in ours}
    common = sorted(set(s) & set(o))
    if not common:
        return {}
    ox, oy = o[common[0]]["x"] - s[common[0]]["x"], o[common[0]]["y"] - s[common[0]]["y"]

    def first(test):
        return next((u for u in common if test(s[u], o[u])), None)

    errors = [math.hypot(o[u]["x"] - ox - s[u]["x"], o[u]["y"] - oy - s[u]["y"]) for u in common]
    return {
        "speed": first(lambda a, b: abs(a["speed"] - b["speed"]) > SPEED_DIFF and a["su"] > 0),
        "turn_flags": first(lambda a, b: (a["turning"], a["t90"], a["tround"]) != (b["turning"], b["t90"], b["tround"])),
        "loco_nodes": first(lambda a, b: {n for n in a["nodes"] if n in LOCO_NODES} != {n for n in b["nodes"] if n in LOCO_NODES}),
        "body": first(lambda a, b: logs.angle_difference(a["body"], b["body"]) > 0.03),
        "turn_flags_in_circle": first(lambda a, b: a["su"] >= CIRCLE_FROM and (a["turning"], a["t90"], a["tround"]) != (b["turning"], b["t90"], b["tround"])),
        "speed_in_circle": first(lambda a, b: a["su"] >= CIRCLE_FROM and abs(a["speed"] - b["speed"]) > SPEED_DIFF),
        "path": next((u for u, e in zip(common, errors) if e > POSITION_DIFF), None),
        "path_err_rms": round(math.sqrt(sum(e * e for e in errors) / len(errors)), 3), "path_err_max": round(max(errors), 3),
    }


def detail(stock, ours, first, last):
    s = {r["su"]: r for r in stock}
    o = {r["su"]: r for r in ours}
    print("   su keys  |  stock: speed  dbody T/90/A  loco  nodes                       |  ours: speed  dbody T/90/A  loco  nodes")

    def cell(r, prev):
        if r is None:
            return " " * 52
        d = math.degrees(logs.angle_difference(r["body"], prev["body"])) if prev and r["body"] is not None and prev["body"] is not None else 0.0
        t = "".join("1" if x else "." for x in (r["turning"], r["t90"], r["tround"]))
        nodes = ",".join(n[:16] for n in r["nodes"] + r["turn_nodes"]) or "-"
        return f"{r['speed']:5.2f} {d:5.2f} {t} {r['loco']:4.2f} {nodes[:30]:30}"

    for u in range(first, last):
        a, b = s.get(u), o.get(u)
        print(f"{u:5} {(a or b)['keys']:4} | {cell(a, s.get(u - 1))} | {cell(b, o.get(u - 1))}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", type=Path)
    ap.add_argument("--ours", type=Path, required=True)
    ap.add_argument("--scenarios", default="circle")
    ap.add_argument("--detail", help="print the per-update table of one scenario (first stock run)")
    ap.add_argument("--range", default="100:200", help="script updates of the detail table, a:b")
    ap.add_argument("--json", type=Path)
    args = ap.parse_args()
    names = []
    for item in args.scenarios.split(","):
        names += sc.select(item) if item != "circle_owner" else ["circle_owner"]
    result = {}
    for name in names:
        row = {}
        ours = args.ours / f"{name}.jsonl"
        if ours.exists():
            row["ours"] = measure(read_run(ours)[1])
        if args.stock:
            paths, skipped = stock_runs(args.stock, name)
            row["stock"] = [measure(read_run(p)[1]) for p in paths]
            row["stock_hitch_runs_skipped"] = skipped
        if row.get("stock") and ours.exists() and paths:
            row["first_diff"] = first_differences(read_run(paths[0])[1], read_run(ours)[1])
        result[name] = row
    columns = ("crawl_updates", "crawl_stretches", "crawl_longest", "mean_speed", "min_speed", "distance", "turn_around", "turn_90", "turn_clip", "no_node", "loco_births", "obstacle", "body_step_mean", "body_step_max")
    print(f"{'scenario':24} {'side':6} " + " ".join(f"{c[:11]:>11}" for c in columns))
    for name, row in result.items():
        for i, m in enumerate(row.get("stock", [])):
            print(f"{name:24} {'stock' + str(i + 1):6} " + " ".join(f"{(m or {}).get(c, ''):>11}" for c in columns))
        if row.get("ours"):
            print(f"{name:24} {'ours':6} " + " ".join(f"{row['ours'].get(c, ''):>11}" for c in columns))
        if row.get("stock_hitch_runs_skipped"):
            print(f"{'':24} ({row['stock_hitch_runs_skipped']} stock runs with a hitch skipped)")
    print("\nfirst script update at which ours parts from the first clean stock run (speed > %.2f tiles/s, turn flags, loco nodes, body > 0.03 rad, path > %.2f tiles):" % (SPEED_DIFF, POSITION_DIFF))
    for name, row in result.items():
        if row.get("first_diff"):
            print(f"{name:24} " + " ".join(f"{k}={v}" for k, v in row["first_diff"].items()))
    if args.detail:
        a, b = (int(x) for x in args.range.split(":"))
        stock_paths, _ = stock_runs(args.stock, args.detail) if args.stock else ([], 0)
        stock = read_run(stock_paths[0])[1] if stock_paths else []
        detail(stock, read_run(args.ours / f"{args.detail}.jsonl")[1], a, b)
    if args.json:
        args.json.write_text(json.dumps(result, indent=1) + "\n")


if __name__ == "__main__":
    main()
