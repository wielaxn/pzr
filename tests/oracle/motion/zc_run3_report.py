#!/usr/bin/env python3
"""Report of ZC-RUN-3 (tests/oracle/motion/zc_run3.lua): fake-dead ambush, bodies beside idle zombies, idle wander, sight by option and weather.

    python3 tests/oracle/motion/zc_run3_report.py .local/motion/<run>/mod_output.jsonl [--json OUT]

Only the standard library.
"""
import argparse
import json
import math
import statistics
from collections import defaultdict


def load(path):
    evs, rows = defaultdict(list), defaultdict(list)
    for line in open(path, errors="replace"):
        if not line.startswith("{"):
            continue
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "ev":
            evs[r["ev"]].append(r)
        elif r.get("kind") == "row":
            rows[r["tag"]].append(r)
    return evs, rows


def med(xs):
    return round(statistics.median(xs), 2) if xs else None


def group(tag):
    return tag.rsplit("_r", 1)[0]


def fake_dead(evs):
    starts = {e["tag"]: e for e in evs["fk_start"]}
    wakes = {e["tag"]: e for e in evs["fk_wake"]}
    panics = defaultdict(list)
    for e in evs["fk_panic"]:
        panics[e["tag"]].append(e)
    ends = {e["tag"]: e for e in evs["fk_end"]}
    out = defaultdict(lambda: {"trials": 0, "woke": 0, "wake_t": [], "wake_dist": [], "panic_jump": [], "crawler_after": 0})
    for tag, st in starts.items():
        g = group(tag)
        o = out[g]
        o["trials"] += 1
        w = wakes.get(tag)
        e = ends.get(tag, {})
        base = st.get("panic") or 0
        jump = max([x["panic"] for x in panics[tag]] + [base]) - base
        if w or (g == "fk_ctrl" and e.get("attack") is not None):
            o["woke"] += 1
            o["wake_t"].append(w["t"] if w else e["attack"])
            if w and w.get("dist") is not None:
                o["wake_dist"].append(w["dist"])
        o["panic_jump"].append(jump)
        if e.get("crawl"):
            o["crawler_after"] += 1
    res = {}
    for g, o in sorted(out.items()):
        res[g] = {"trials": o["trials"], "woke": o["woke"], "wake_update_median": med(o["wake_t"]), "wake_distance_median": med(o["wake_dist"]),
                  "panic_jump_median": med(o["panic_jump"]), "panic_jump_max": round(max(o["panic_jump"]), 2) if o["panic_jump"] else None, "crawler_at_end": o["crawler_after"]}
    return res


def eating(evs):
    out = defaultdict(lambda: {"trials": 0, "ate": 0, "first": [], "dur": []})
    for e in evs["eat_end"]:
        g = group(e["tag"])
        o = out[g]
        o["trials"] += 1
        if e.get("first_eat") is not None:
            o["ate"] += 1
            o["first"].append(e["first_eat"])
            if e.get("left_eat") is not None:
                o["dur"].append(e["left_eat"] - e["first_eat"])
    res = {g: {"trials": o["trials"], "ate": o["ate"], "first_eat_updates_median": med(o["first"]), "first_eat_min_max": [min(o["first"]), max(o["first"])] if o["first"] else None,
               "eat_duration_updates": o["dur"]} for g, o in sorted(out.items())}
    share = [e["max_eaters"] for e in evs["eat_share_end"]]
    res["share_max_eaters_per_trial"] = share
    return res


WINDOW = 6          # samples (5 updates each): a zombie is moving when it has gone more than MOVE_SQUARES over the last window
MOVE_SQUARES = 0.4
MERGE_GAP = 60      # updates: two moving stretches closer than this are one wander


def wander(evs, rows):
    res = {}
    for tag in ("wander_dry", "wander_rain"):
        rs = [r for r in rows.get(tag, []) if r["z"]]
        if not rs:
            continue
        n0 = rs[0]["n"]
        zn = len(rs[0]["z"])
        per = []
        for i in range(zn):
            pts = [(r["n"] - n0, r["z"][i]["x"], r["z"][i]["y"]) for r in rs if len(r["z"]) > i]
            moving = [False] * len(pts)
            for k in range(WINDOW, len(pts)):
                moving[k] = math.hypot(pts[k][1] - pts[k - WINDOW][1], pts[k][2] - pts[k - WINDOW][2]) > MOVE_SQUARES
            eps, cur = [], None
            for k, m in enumerate(moving):
                if m and cur is None:
                    cur = [max(k - WINDOW, 0), k]
                elif m:
                    cur[1] = k
                elif cur is not None and pts[k][0] - pts[cur[1]][0] > MERGE_GAP:
                    eps.append(cur)
                    cur = None
            if cur is not None:
                eps.append(cur)
            moves = []
            for s0, s1 in eps:
                moves.append({"start": pts[s0][0], "end": pts[s1][0], "dx": pts[s1][1] - pts[s0][1], "dy": pts[s1][2] - pts[s0][2]})
            per.append(moves)
        starts = [m["start"] for mv in per for m in mv]
        gaps = [b["start"] - a["end"] for mv in per for a, b in zip(mv, mv[1:])]
        first = [mv[0]["start"] for mv in per if mv]
        lens = [math.hypot(m["dx"], m["dy"]) for mv in per for m in mv]
        dur = [m["end"] - m["start"] for mv in per for m in mv]
        span = (rs[-1]["n"] - n0)
        res[tag] = {"zombies": zn, "updates_observed": span, "episodes": len(starts), "episodes_per_zombie": round(len(starts) / zn, 2) if zn else None,
                    "first_move_update_median": med(first), "start_to_start_updates_median": med([b["start"] - a["start"] for mv in per for a, b in zip(mv, mv[1:])]),
                    "rest_between_updates_median": med(gaps), "rest_between_min_max": [min(gaps), max(gaps)] if gaps else None,
                    "episode_updates_median": med(dur), "net_move_squares_median": med(lens), "net_move_max": round(max(lens), 2) if lens else None,
                    "dx_range": [round(min(m["dx"] for mv in per for m in mv), 1), round(max(m["dx"] for mv in per for m in mv), 1)] if starts else None,
                    "dy_range": [round(min(m["dy"] for mv in per for m in mv), 1), round(max(m["dy"] for mv in per for m in mv), 1)] if starts else None,
                    "zombies_that_moved": sum(1 for mv in per if mv)}
    return res


def sight(evs):
    cells = defaultdict(lambda: [0, 0])
    for e in evs["sight_end"]:
        for d, n in zip(e["ds"], e["noticed"]):
            c = cells[(e["option"], (e.get("mode", "") + " " + e["weather"]).strip(), d)]
            c[0] += n
            c[1] += 1
    res = defaultdict(dict)
    for (opt, w, d), (k, n) in sorted(cells.items()):
        res[f"option {opt} {w}"][d] = f"{k}/{n}"
    radius = {}
    for key, ds in res.items():
        best = None
        for d, v in sorted(ds.items()):
            k, n = map(int, v.split("/"))
            if n and k / n >= 0.5:
                best = d
        radius[key] = best
    return {"noticed": dict(res), "largest_distance_noticed_half_or_more": radius}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("path")
    ap.add_argument("--json")
    a = ap.parse_args()
    evs, rows = load(a.path)
    res = {"fake_dead": fake_dead(evs), "eat": eating(evs), "wander": wander(evs, rows), "sight": sight(evs)}
    for part, data in res.items():
        print(f"== {part}")
        for k, v in data.items():
            print(" ", k, v)
    if a.json:
        json.dump(res, open(a.json, "w"), indent=1)


if __name__ == "__main__":
    main()
