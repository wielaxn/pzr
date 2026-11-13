#!/usr/bin/env python3
"""The A and D spam comparison (owner report 2026-11-11): stock against ours over the alternation window of each `adspam_*` scenario.

    python3 tools/parity/player_motion/adspam_report.py --stock .local/golden/player_motion/adspam-a --ours .local/motion-adspam/ours \
        [--scenarios adspam_core,adspam_owner] [--detail adspam_rest_run_e_p4 --range 75:140] [--json OUT.json]

Per scenario and side (stock runs of one scenario are `<name>.jsonl`, `<name>@2.jsonl`...; clean runs only, a run with a hitch is listed and skipped).
The window is the head's `window` of the catalog (the first press to the end of the alternation; the whole run from the first key for `adspam_owner`):
 - `forward`: net displacement of the window projected on the body's direction at its first update (tiles; positive: ahead); `net`: the length of the
   net displacement, `net_dir`: its direction in degrees (east 0, south 90); `dist`: the path length; `speed`: mean speed (tiles a second);
 - `crawl`: updates in the window with a direction key held and a speed under CRAWL_SPEED (an absolute speed: from rest there is no steady speed);
 - `t`, `t90`, `tA`: updates with the animation variables isTurning, isTurning90, isTurningAround true; `no_node`: updates with no locomotion node
   live and no turn clip; `births`: updates a locomotion node appears that was not live in the update before;
 - `carry`: the path length by the dominant clip of the update (the base-layer clip of the highest weight), the largest three: which clip carries the
   travel.
The first line of a block is the stock's runs (the spread of the clean repeats), then ours and the first update (script update) at which the speed,
the turn flags, the live locomotion nodes, the body angle and the path part. Python 3.11+, standard library only."""
import argparse
import json
import math
import statistics
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import circle_report as cr  # noqa: E402
import logs  # noqa: E402
import scripts as sc  # noqa: E402

CRAWL_SPEED = 0.5          # tiles a second: a direction key held and a slower step is a crawl
MOVE_KEYS = set("WASD")
OBSTACLE_CLIPS = ("Valult", "Vault", "Trees", "Climb", "Fence")     # clips the stock plays at a fence or a tree: a run with one in its window is not a locomotion comparison


def window_of(name, records):
    """(first, end) script updates of the alternation window."""
    lines = sc.catalog().get(name)
    if lines and "window" in lines[0]:
        return tuple(lines[0]["window"])
    moving = [r["su"] for r in records if MOVE_KEYS & set(r["keys"])]
    return (moving[0], moving[-1] + 1) if moving else (0, 0)


def dominant_clip(record):
    return max(record["tracks"].items(), key=lambda kv: kv[1])[0] if record["tracks"] else "-"


def measure(name, records):
    first, end = window_of(name, records)
    by_su = {r["su"]: r for r in records}
    win = [by_su[u] for u in range(first, end + 1) if u in by_su]
    if len(win) < 2:
        return None
    start, last = win[0], win[-1]
    dx, dy = last["x"] - start["x"], last["y"] - start["y"]
    body = start["body"] if start["body"] is not None else 0.0
    steps = [math.hypot(b["x"] - a["x"], b["y"] - a["y"]) for a, b in zip(win, win[1:])]
    carry = {}
    for record, step in zip(win[1:], steps):
        clip = dominant_clip(record)
        carry[clip] = carry.get(clip, 0.0) + step
    top = sorted(carry.items(), key=lambda kv: -kv[1])[:3]
    names = {r["su"]: {n for n in r["nodes"] if n in cr.LOCO_NODES} for r in records}
    births = sum(1 for r in win if r["su"] - 1 in names and names[r["su"]] - names[r["su"] - 1])
    return {
        "updates": len(win), "forward": round(dx * math.cos(body) + dy * math.sin(body), 3), "net": round(math.hypot(dx, dy), 3),
        "net_dir": round(math.degrees(math.atan2(dy, dx)), 1), "dist": round(sum(steps), 2),
        "speed": round(sum(steps) / (len(steps) / logs.UPDATES_PER_SECOND), 3),
        "crawl": sum(1 for r in win if MOVE_KEYS & set(r["keys"]) and r["speed"] < CRAWL_SPEED),
        "t": sum(r["turning"] for r in win), "t90": sum(r["t90"] for r in win), "tA": sum(r["tround"] for r in win),
        "no_node": sum(1 for r in win if not any(n in cr.LOCO_NODES for n in r["nodes"]) and not any(n.startswith("turn_") for n in r["nodes"] + r["turn_nodes"])),
        "births": births, "body0_deg": round(math.degrees(body) % 360, 1),
        "carry": [(c, round(v, 2)) for c, v in top],
        "obstacle": sum(1 for r in win if r["hit"]),
        "vault": sum(1 for r in win if any(k in c for c in r["tracks"] for k in OBSTACLE_CLIPS)),
    }


def spread(values):
    return (round(min(values), 3), round(max(values), 3)) if values else None


def rng(values, digits=2):
    return f"{min(values):.{digits}f}" if min(values) == max(values) else f"{min(values):.{digits}f}..{max(values):.{digits}f}"


def summary(result):
    """One line per scenario: net progress along the facing (tiles), path length, crawl updates, stock's clean runs (a range when they differ) against ours,
    the first update the path parts by 0.05 tile, and `V` when the stock plays an obstacle clip in the window (not a locomotion comparison)."""
    print(f"{'scenario':34} {'runs':>4} {'stock fwd':>12} {'ours fwd':>9} {'stock dist':>12} {'ours dist':>9} {'crawl s/o':>11} {'tA s/o':>9} {'path part':>9}  note")
    for name, row in result.items():
        stock = [m for m in row["stock"] if m]
        ours = row.get("ours")
        if not stock or not ours:
            continue
        note = "V" if any(m["vault"] for m in stock) else ""
        first = (row.get("first_diff") or {}).get("path")
        print(f"{name:34} {len(stock):4} {rng([m['forward'] for m in stock]):>12} {ours['forward']:9.2f} {rng([m['dist'] for m in stock]):>12} {ours['dist']:9.2f} "
              f"{rng([m['crawl'] for m in stock], 0):>6}/{ours['crawl']:<4} {stock[0]['tA']:>4}/{ours['tA']:<4} {str(first):>9}  {note}")


def detail(stock, ours, first, last):
    cr.detail(stock, ours, first, last)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", type=Path)
    ap.add_argument("--ours", type=Path, required=True)
    ap.add_argument("--scenarios", default="adspam_core")
    ap.add_argument("--detail")
    ap.add_argument("--range", default="45:120")
    ap.add_argument("--json", type=Path)
    ap.add_argument("--quiet", action="store_true", help="no first-difference lines")
    ap.add_argument("--summary", action="store_true", help="one line per scenario: the stock's clean runs (range) against ours")
    args = ap.parse_args()
    names = []
    for item in args.scenarios.split(","):
        names += [item] if item.startswith("adspam_owner") else sc.select(item)
    result = {}
    for name in names:
        row = {}
        ours_path = args.ours / f"{name}.jsonl"
        ours = cr.read_run(ours_path)[1] if ours_path.exists() else None
        if ours:
            row["ours"] = measure(name, ours)
        paths, skipped = cr.stock_runs(args.stock, name) if args.stock else ([], 0)
        runs = [cr.read_run(p)[1] for p in paths]
        row["stock"] = [measure(name, r) for r in runs]
        row["stock_skipped"] = skipped
        if runs and ours:
            row["first_diff"] = cr.first_differences(runs[0], ours)
        result[name] = row
    if args.summary:
        summary(result)
        return
    print(f"{'scenario':34} {'side':7} {'fwd':>7} {'net':>6} {'dir':>6} {'dist':>6} {'speed':>6} {'crawl':>5} {'t':>4} {'t90':>4} {'tA':>4} {'nonode':>6} {'births':>6} {'obst':>4}  carry")
    for name, row in result.items():
        for i, m in enumerate(row["stock"]):
            if m:
                print(f"{name:34} {'stock' + str(i + 1):7} {m['forward']:7.2f} {m['net']:6.2f} {m['net_dir']:6.1f} {m['dist']:6.2f} {m['speed']:6.2f} {m['crawl']:5} {m['t']:4} {m['t90']:4} {m['tA']:4} {m['no_node']:6} {m['births']:6} {m['obstacle']:4}  {m['carry']}")
        m = row.get("ours")
        if m:
            print(f"{name:34} {'ours':7} {m['forward']:7.2f} {m['net']:6.2f} {m['net_dir']:6.1f} {m['dist']:6.2f} {m['speed']:6.2f} {m['crawl']:5} {m['t']:4} {m['t90']:4} {m['tA']:4} {m['no_node']:6} {m['births']:6} {m['obstacle']:4}  {m['carry']}")
        if row.get("first_diff") and not args.quiet:
            f = row["first_diff"]
            print(f"{'':34} first part: " + " ".join(f"{k}={f[k]}" for k in ("speed", "turn_flags", "loco_nodes", "body", "path")) + f" path_err_rms={f['path_err_rms']} max={f['path_err_max']}")
        if row["stock_skipped"]:
            print(f"{'':34} ({row['stock_skipped']} stock runs with a hitch skipped)")
    if args.detail:
        a, b = (int(x) for x in args.range.split(":"))
        stock_paths, _ = cr.stock_runs(args.stock, args.detail) if args.stock else ([], 0)
        stock = cr.read_run(stock_paths[0])[1] if stock_paths else []
        detail(stock, cr.read_run(args.ours / f"{args.detail}.jsonl")[1], a, b)
    if args.json:
        args.json.write_text(json.dumps(result, indent=1) + "\n")


if __name__ == "__main__":
    main()
