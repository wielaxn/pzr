#!/usr/bin/env python3
"""The owner's arm report (aim or pan held, zoomed in, pointer below or above, moving left or right, and the aim ending into a gait): ours against the
stock, per update, for the `armleft_*` scenarios of `scripts.py`.

    python3 tools/parity/player_motion/armleft.py headless --scenarios armleft_core --out .local/armleft/ours-headless-a      # ours without a camera
    python3 tools/parity/player_motion/armleft.py report --stock .local/golden/player_motion/armleft-a --ours .local/armleft/ours-live-a [--scenarios armleft_core]
    python3 tools/parity/player_motion/armleft.py detail NAME --stock DIR --ours DIR [--range a:b]

`headless` plays the scripts in `pz-client pzr script` (no window, no camera): the zoom lines are dropped and the pointer offsets are scaled by the zoom (a
screen pixel is `zoom` world pixels), so the aim vector is what the stock's would be with no pan. `armleft_live.py` plays the same scripts with the real
camera. Both logs are lined up on the stock's update numbers by the first key line of the script (the stock logs `su` from update 0; a live log has the
update counter `n`, and `keys` per update). `report` prints, per scenario and per variable (facing, body, twist, the live nodes of every layer and their
weights, the clip the travel comes from), the first update the two differ by more than the tolerance and the numbers there; tolerances are the stock's own
spread between repeated pointer-driven runs (0.37 tile and 0.44 rad over a run, matrix report), so the node names and weights decide, not the place.
"""
import argparse
import json
import math
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import probe  # noqa: E402
import scripts as sc  # noqa: E402

FACING_TOLERANCE = 0.05       # rad: the pointer-driven stock repeats differ by more over a run (matrix report), so this only marks where the two part
WEIGHT_TOLERANCE = 0.1        # a node or clip weight


def headless_script(lines):
    """The script as our headless run can play it: no zoom lines, the pointer offsets in world pixels (screen pixels times the zoom)."""
    zoom = lines[0].get("zoom", 1.0)
    out = [dict(lines[0])]
    for line in lines[1:]:
        if "zoomscroll" in line and len(line) == 2:
            continue
        line = {k: v for k, v in line.items() if k != "zoomscroll"}
        if "mouse" in line:
            line["mouse"] = [round(line["mouse"][0] * zoom), round(line["mouse"][1] * zoom)]
        out.append(line)
    return out


def run_headless(args):
    probe.CLIENT = Path(args.binary)
    cat = sc.catalog()
    args.out.mkdir(parents=True, exist_ok=True)
    for name in sc.select(args.scenarios):
        script = args.out / "scripts" / f"{name}.jsonl"
        sc.write_jsonl(headless_script(cat[name]), script)
        probe.play(script, args.out / f"{name}.jsonl", args.client_arg)
    print(f"played {len(sc.select(args.scenarios))} scripts into {args.out}")


def read_log(path):
    rows = [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]
    return [r for r in rows if r.get("kind") == "update"]


def first_key_update(rows, first_key_u, side):
    """The log index of the update at which the first scripted key line takes effect (script update `first_key_u`, may be negative)."""
    if side == "stock":
        by_su = {r["su"]: i for i, r in enumerate(rows)}
        return by_su.get(first_key_u)
    # ours: the settle is part of the log (n counts from 0 at the first settle update); a live log has no settle marker: the first update with keys
    for i, r in enumerate(rows):
        if r.get("keys"):
            return i
    return None


def aligned(rows, side, script):
    """{script update: row} for a log, by the first key line of the script."""
    first = next((line["u"] for line in script[1:] if line.get("keys")), None)
    head = script[0]
    if side == "stock":
        return {r["su"]: r for r in rows if "su" in r}
    if side == "ours-headless":
        return {r["n"] - head["settle"]: r for r in rows if "n" in r}
    index = first_key_update(rows, first, side)
    if index is None or first is None:
        return {}
    return {first + (i - index): r for i, r in enumerate(rows)}


def nodes_of(row):
    """{(layer state, node): weight} of one log row, either side."""
    anim = row.get("anim") or {}
    out = {}
    for layer in anim.get("layers") or []:
        if isinstance(layer.get("nodes"), list) and layer["nodes"] and isinstance(layer["nodes"][0], dict):
            for node in layer["nodes"]:
                out[node["name"]] = out.get(node["name"], 0.0) + node["weight"]
        else:
            tracks = layer.get("tracks") or []
            # the stock's layer has node names and tracks, no node weight: the weight of a node is the sum of its tracks' weights (clip order)
            for name in layer.get("nodes") or []:
                out[name] = max(out.get(name, 0.0), sum(t[1] for t in tracks if isinstance(t, list)) or 1.0)
    return out


def clips_of(row):
    """{clip: summed weight} over the animator's tracks."""
    anim = row.get("anim") or {}
    out = {}
    if anim.get("tracks") and isinstance(anim["tracks"][0], dict) and "weight" in anim["tracks"][0]:
        for t in anim["tracks"]:
            out[t["clip"]] = out.get(t["clip"], 0.0) + t["weight"]
    else:
        for layer in anim.get("layers") or []:
            for node in layer.get("nodes") or []:
                if isinstance(node, dict):
                    for t in node.get("tracks") or []:
                        out[t["clip"]] = out.get(t["clip"], 0.0) + node["weight"] * t.get("share", 0.0)
    return out


def twist_of(row):
    """The spine twist target in degrees (the animation variable targetTwist, both sides; the stock's own getTwist is the applied twist, stepped to the maximum)."""
    value = ((row.get("anim") or {}).get("vars") or {}).get("targetTwist")
    return float(value) if value is not None else None


def angle_difference(a, b):
    return (a - b + math.pi) % (2 * math.pi) - math.pi


def compare_rows(stock_row, ours_row):
    """{variable: difference} for one update, the node and clip sets as the names that differ."""
    out = {}
    if stock_row.get("facing") is not None and ours_row.get("facing") is not None:
        out["facing"] = angle_difference(stock_row["facing"], ours_row["facing"])
    if stock_row.get("body") is not None and ours_row.get("body") is not None:
        out["body"] = angle_difference(stock_row["body"], ours_row["body"])
    s_twist, o_twist = twist_of(stock_row), twist_of(ours_row)
    if s_twist is not None and o_twist is not None:
        out["twist"] = s_twist - o_twist
    s_clips, o_clips = clips_of(stock_row), clips_of(ours_row)
    worst, name = 0.0, None
    for clip in set(s_clips) | set(o_clips):
        d = abs(s_clips.get(clip, 0.0) - o_clips.get(clip, 0.0))
        if d > worst:
            worst, name = d, clip
    out["clip_weight"] = (worst, name)
    return out


def load(directory, names):
    out = {}
    for name in names:
        path = Path(directory) / f"{name}.jsonl"
        if path.exists():
            out[name] = read_log(path)
    return out


def dominant_clips(row, count=3):
    clips = clips_of(row)
    return ", ".join(f"{k} {v:.2f}" for k, v in sorted(clips.items(), key=lambda kv: -kv[1])[:count] if v > 0.05)


def report(args):
    cat = sc.catalog()
    names = sc.select(args.scenarios)
    stock = load(args.stock, names)
    ours = load(args.ours, names)
    side = "ours-headless" if args.headless else "ours"
    for name in names:
        if name not in stock or name not in ours:
            continue
        script = cat[name]
        s_map, o_map = aligned(stock[name], "stock", script), aligned(ours[name], side, script)
        common = sorted(set(s_map) & set(o_map))
        if not common:
            print(f"{name}: no common updates")
            continue
        first = {}
        worst = {}
        for u in common:
            diff = compare_rows(s_map[u], o_map[u])
            near = [compare_rows(s_map[u + d], o_map[u])["clip_weight"] for d in (-1, 1) if u + d in s_map]
            diff["clip_weight"] = min([diff["clip_weight"], *near], key=lambda c: c[0])      # the stock's pointer events land one update either side: a weight is compared with the stock's neighbours too
            for var, d in diff.items():
                mag = d[0] if isinstance(d, tuple) else abs(d)
                tol = WEIGHT_TOLERANCE if var == "clip_weight" else (FACING_TOLERANCE if var in ("facing", "body") else 5.0)
                if mag > worst.get(var, (0, None))[0]:
                    worst[var] = (mag, u)
                if mag > tol and var not in first:
                    first[var] = u
        print(f"{name}  ({script[0]['note'][:110]})")
        for var in ("facing", "body", "twist", "clip_weight"):
            print(f"   {var:12s} first outside {first.get(var)}  worst {worst.get(var, ('-', None))}")
        if args.show is not None:
            for u in args.show:
                if u in s_map and u in o_map:
                    print(f"     u {u}: stock facing {s_map[u].get('facing'):.3f} body {s_map[u].get('body'):.3f} clips [{dominant_clips(s_map[u])}]")
                    print(f"            ours  facing {o_map[u].get('facing'):.3f} body {o_map[u].get('body'):.3f} clips [{dominant_clips(o_map[u])}]")


def detail(args):
    cat = sc.catalog()
    name = args.name
    script = cat[name]
    side = "ours-headless" if args.headless else "ours"
    s_map = aligned(read_log(Path(args.stock) / f"{name}.jsonl"), "stock", script)
    o_map = aligned(read_log(Path(args.ours) / f"{name}.jsonl"), side, script)
    a, b = (int(x) for x in args.range.split(":"))
    print(f"{name}: update | stock facing body twist nodes clips | ours facing body twist nodes clips")
    for u in range(a, b):
        s, o = s_map.get(u), o_map.get(u)
        if not s and not o:
            continue

        def cell(row):
            if not row:
                return "-"
            nodes = ",".join(f"{k}:{v:.2f}" for k, v in nodes_of(row).items())
            tw = twist_of(row)
            return f"f {row.get('facing', 0):.3f} b {row.get('body', 0):.3f} tw {tw if tw is None else round(tw, 2)} v {row.get('speed')} [{nodes}] [{dominant_clips(row, 4)}]"

        print(f"{u:4d} | {cell(s)} | {cell(o)}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    h = sub.add_parser("headless")
    h.add_argument("--scenarios", default="armleft_core")
    h.add_argument("--out", required=True, type=Path)
    h.add_argument("--client-arg", action="append", default=[])
    h.add_argument("--binary", default=str(ROOT / "crates" / "target" / "release" / "pz-client"), help="an existing release build (a copy keeps a run from changing under a build)")
    r = sub.add_parser("report")
    r.add_argument("--stock", required=True)
    r.add_argument("--ours", required=True)
    r.add_argument("--scenarios", default="armleft_core")
    r.add_argument("--headless", action="store_true", help="ours is a headless run (its update counter has the settle in it)")
    r.add_argument("--show", type=lambda text: [int(x) for x in text.split(",")], default=None, help="updates to print the numbers of")
    d = sub.add_parser("detail")
    d.add_argument("name")
    d.add_argument("--stock", required=True)
    d.add_argument("--ours", required=True)
    d.add_argument("--range", default="0:60")
    d.add_argument("--headless", action="store_true")
    args = ap.parse_args()
    if args.cmd == "headless":
        run_headless(args)
    elif args.cmd == "report":
        report(args)
    else:
        detail(args)


if __name__ == "__main__":
    main()
