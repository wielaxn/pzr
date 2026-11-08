#!/usr/bin/env python3
"""Reads the output of the fight client scripts (`fight_field.lua`, `fight_doors_wounds.lua`) and writes the summary the harness
`tools/parity/zombie_fight` and the spec appendix use.

    python3 tests/oracle/motion/fight_report.py RUN_DIR [RUN_DIR ...] [--out summary.json] [--show]

RUN_DIR is a folder of `client_motion.py` (`.local/motion/<run>/`, with `mod_output.jsonl`). Our own code, standard library only.
Durations are summed from the update's frame time (the row's thirty-frames multiplier divided by 30), the way spec/sim/client-rates.md does.
"""
import argparse
import collections
import json
import math
import statistics
import sys
from pathlib import Path

LUNGE, ATTACK, STAGGER = "LungeState", "AttackState", "StaggerBackState"
FALL, GROUND, GETUP, EAT = "ZombieFallDownState", "ZombieOnGroundState", "ZombieGetUpState", "ZombieEatBodyState"
THUMP_RADIUS, THUMP_VOLUME = 20, 20
CELL_X = 10628.0          # west edge of the one-square cell of fight_doors_wounds.lua: a zombie east of CELL_X - 0.2 is inside (it came through)


def load(run_dir, skip=()):
    """Stream the output once: rows by tag, event lines, sound lines. Records under a tag that starts with one of `skip` are left out."""
    rows = collections.defaultdict(list)
    events, sounds = [], []
    with open(Path(run_dir) / "mod_output.jsonl", encoding="utf-8", errors="replace") as f:
        for line in f:
            try:
                r = json.loads(line)
            except ValueError:
                continue
            kind = r.get("kind")
            if skip and str(r.get("tag") or "").startswith(tuple(skip)):
                continue
            if kind == "row":
                if r.get("tag"):
                    rows[r["tag"]].append(r)
            elif kind == "ev":
                events.append(r)
            elif kind == "snd":
                sounds.append(r)
    return rows, events, sounds


def seconds(row):
    return (row.get("tf") or 0) / 30.0


def state_runs(rows, zid=None, index=0):
    """Runs of one zombie's state: (state, updates, seconds, first_row_index, last_row_index)."""
    runs, cur = [], None
    for i, r in enumerate(rows):
        zs = r.get("z") or []
        z = None
        if zid is None:
            z = zs[index] if len(zs) > index else None
        else:
            for c in zs:
                if c.get("id") == zid:
                    z = c
        if z is None:
            continue
        st = z.get("st")
        if cur is None or cur[0] != st:
            if cur is not None:
                runs.append(tuple(cur))
            cur = [st, 0, 0.0, i, i]
        cur[1] += 1
        cur[2] += seconds(r)
        cur[4] = i
    if cur is not None:
        runs.append(tuple(cur))
    return runs


def stats(values):
    if not values:
        return {"n": 0}
    v = sorted(values)
    q = lambda f: v[min(len(v) - 1, int(f * (len(v) - 1) + 0.5))]
    return {"n": len(v), "min": v[0], "q1": q(0.25), "median": statistics.median(v), "q3": q(0.75), "max": v[-1], "mean": statistics.fmean(v),
            "sd": statistics.pstdev(v) if len(v) > 1 else 0.0}


def dist(a, b):
    return math.hypot(a[0] - b[0], a[1] - b[1])


# ------------------------------------------------------------------ item 1: distances of a chase
def chase_distances(rows, events=()):
    attacked = {e["tag"]: e.get("attacked") for e in events if e.get("ev") == "appr_end"}
    out = []
    for tag, rs in sorted(rows.items()):
        if not tag.startswith("appr_"):
            continue
        # tag: appr_k<option>_d<distance>_r<rep>
        parts = tag.split("_")
        option, d0 = int(parts[1][1:]), float(parts[2][1:])
        first = {}
        lunge_last = None
        walk_to_lunge_gap = None
        prev = None
        for r in rs:
            z = (r.get("z") or [None])[0]
            if not z:
                continue
            p = (r["p"]["x"], r["p"]["y"])
            dd = dist(p, (z["x"], z["y"]))
            st = z.get("st")
            if st in (LUNGE, ATTACK) and st not in first:
                first[st] = dd
                first[st + "_t"] = r["n"]
            if st == LUNGE:
                lunge_last = dd
            if prev == LUNGE and st != LUNGE and "lunge_end" not in first:
                first["lunge_end"] = dd
                first["lunge_end_into"] = st
            prev = st
        out.append({"tag": tag, "option": option, "start": d0, "attacked": attacked.get(tag), "lunge_start": first.get(LUNGE), "attack_start": first.get(ATTACK),
                    "lunge_end": first.get("lunge_end"), "lunge_end_into": first.get("lunge_end_into"),
                    "lunge_updates": (first.get(ATTACK + "_t", 0) - first.get(LUNGE + "_t", 0)) if LUNGE + "_t" in first and ATTACK + "_t" in first else None})
    return out


def chase_summary(trials):
    by = collections.defaultdict(list)
    for t in trials:
        if t["attacked"]:
            by[t["option"]].append(t)
    summary = {}
    for option, ts in sorted(by.items()):
        summary[str(option)] = {
            "lunge_start": stats([t["lunge_start"] for t in ts if t["lunge_start"] is not None]),
            "attack_start": stats([t["attack_start"] for t in ts if t["attack_start"] is not None]),
            "lunge_end": stats([t["lunge_end"] for t in ts if t["lunge_end"] is not None]),
        }
    return summary


# ------------------------------------------------------------------ item 2: lying time
def lying_times(rows):
    out = collections.defaultdict(list)
    for tag, rs in sorted(rows.items()):
        if not tag.startswith("knock_"):
            continue
        option = int(tag.split("_")[1][1:])
        ids = set()
        for r in rs:
            for z in r.get("z") or []:
                ids.add(z.get("id"))
        for zid in ids:
            runs = state_runs(rs, zid=zid)
            for i in range(len(runs) - 2):
                if runs[i][0] == FALL and runs[i + 1][0] == GROUND and runs[i + 2][0] == GETUP:
                    out[option].append({"tag": tag, "id": zid, "fall": runs[i][2], "ground": runs[i + 1][2], "getup": runs[i + 2][2],
                                        "ground_updates": runs[i + 1][1]})
                    break
    return out


def histogram(values, width):
    h = collections.Counter(int(v / width) for v in values)
    return {f"{k * width:.2f}": h[k] for k in sorted(h)}


# ------------------------------------------------------------------ item 3: stagger length
def stagger_lengths(rows, events):
    hits = {e["tag"]: e for e in events if e.get("ev") == "stagger_hit"}
    sets = {e["tag"]: e for e in events if e.get("ev") == "stagger_set"}
    per_set = collections.defaultdict(list)
    for tag, h in hits.items():
        rs = rows.get(tag)
        if not rs:
            continue
        runs = [r for r in state_runs(rs) if r[0] == STAGGER]
        if not runs:
            per_set[tag.rsplit("_r", 1)[0]].append({"mod": h.get("mod"), "stagger": None})
            continue
        per_set[tag.rsplit("_r", 1)[0]].append({"mod": h.get("mod"), "stagger": runs[0][2], "updates": runs[0][1]})
    out = {}
    for name, items in per_set.items():
        vals = [i["stagger"] for i in items if i["stagger"] is not None]
        s = sets.get(name, {})
        out[name] = {"weapon": s.get("weapon"), "strength": s.get("strength"), "push_back": s.get("push"), "mod": items[0]["mod"] if items else None,
                     "seconds": stats(vals), "hits": len(items), "without_stagger": len(items) - len(vals)}
    return out


def fit_line(xs, ys):
    n = len(xs)
    if n < 2:
        return None
    mx, my = sum(xs) / n, sum(ys) / n
    sxx = sum((x - mx) ** 2 for x in xs)
    if sxx == 0:
        return None
    b = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx
    return {"intercept": my - b * mx, "slope": b}


# ------------------------------------------------------------------ item 7: the hit counter over time
def hit_counter(events):
    return [{k: e.get(k) for k in ("group", "s", "v1", "v3", "v5", "h1", "h3", "h5", "st1")} for e in events if e.get("ev") == "hitcount"]


# ------------------------------------------------------------------ item 8: eating
def eating(rows, events):
    bodies = {e["tag"]: e for e in events if e.get("ev") == "body" and e.get("found")}
    ends = {e["tag"]: e for e in events if e.get("ev") == "eat_end"}
    out = []
    for tag, rs in sorted(rows.items()):
        if not tag.startswith("eat_"):
            continue
        end = ends.get(tag, {})
        body = bodies.get(tag)
        bpos = (body["x"], body["y"]) if body else (end.get("body_x"), end.get("body_y"))
        runs = state_runs(rs)
        eat_runs = [r for r in runs if r[0] == EAT]
        stretches = []
        for st, n, secs, i0, i1 in eat_runs:
            z0, z1 = rs[i0]["z"][0], rs[i1]["z"][0]
            dx, dy = z1["x"] - z0["x"], z1["y"] - z0["y"]
            tobody = (bpos[0] - z0["x"], bpos[1] - z0["y"])
            length = math.hypot(dx, dy)
            cos = None
            if length > 1e-3 and math.hypot(*tobody) > 1e-3:
                cos = (dx * tobody[0] + dy * tobody[1]) / (length * math.hypot(*tobody))
            fwd = (z0.get("fx"), z0.get("fy"))
            cosf = None
            if length > 1e-3 and fwd[0] is not None:
                cosf = (dx * fwd[0] + dy * fwd[1]) / (length * math.hypot(*fwd))
            stretches.append({"seconds": secs, "creep": length, "speed": length / secs if secs > 0 else None, "from_body": dist((z0["x"], z0["y"]), bpos),
                              "to_body": dist((z1["x"], z1["y"]), bpos), "cos_to_body": cos, "cos_to_facing": cosf})
        out.append({"tag": tag, "body": bpos, "states": [(r[0], round(r[2], 2)) for r in runs], "eat_stretches": stretches, "ate_updates": end.get("ate_updates")})
    return out


def eating_player(rows):
    """Zombies that eat the downed player: the creep of each eat stretch against the player's place (the body) and the zombie's facing."""
    rs = rows.get("eatplayer")
    if not rs:
        return None
    ids = sorted({z.get("id") for r in rs for z in r.get("z") or []})
    out = []
    for zid in ids:
        for st, n, secs, i0, i1 in state_runs(rs, zid=zid):
            if st != EAT:
                continue
            def zrow(i):
                for z in rs[i]["z"]:
                    if z.get("id") == zid:
                        return z
            z0, z1 = zrow(i0), zrow(i1)
            body = (rs[i0]["p"]["x"], rs[i0]["p"]["y"])
            dx, dy = z1["x"] - z0["x"], z1["y"] - z0["y"]
            length = math.hypot(dx, dy)
            tb = (body[0] - z0["x"], body[1] - z0["y"])
            cos_body = (dx * tb[0] + dy * tb[1]) / (length * math.hypot(*tb)) if length > 1e-3 and math.hypot(*tb) > 1e-3 else None
            fx, fy = z0.get("fx"), z0.get("fy")
            cos_face = (dx * fx + dy * fy) / (length * math.hypot(fx, fy)) if length > 1e-3 and fx is not None and math.hypot(fx, fy) > 0 else None
            path = 0.0
            prev = (z0["x"], z0["y"])
            for i in range(i0 + 1, i1 + 1):
                z = zrow(i)
                if z:
                    path += math.hypot(z["x"] - prev[0], z["y"] - prev[1])
                    prev = (z["x"], z["y"])
            out.append({"id": zid, "seconds": secs, "updates": n, "creep": length, "path": path, "speed": length / secs if secs > 0 else None, "path_speed": path / secs if secs > 0 else None,
                        "from_body": dist((z0["x"], z0["y"]), body), "to_body": dist((z1["x"], z1["y"]), body), "cos_to_body": cos_body, "cos_to_facing": cos_face})
    return out


# ------------------------------------------------------------------ item 5: thump rate
def thump_rates(rows, events, sounds):
    out = collections.defaultdict(lambda: {"intervals": [], "first_after_shut": [], "trials": 0, "thumps": 0, "seconds": 0.0, "inside_sounds": 0})
    shut = {e["tag"]: e for e in events if e.get("ev") == "door_shut"}
    for tag, rs in sorted(rows.items()):
        if not tag.startswith("thump_"):
            continue
        _, kind, obj, _rep = tag.split("_")
        clock = {}
        t = 0.0
        for r in rs:
            t += seconds(r)
            clock[r["n"]] = t
        zx = {r["n"]: (r["z"][0]["x"] - CELL_X) for r in rs if r.get("z")}
        inside = [s["n"] for s in sounds if s.get("tag") == tag and s.get("a") and s["a"][3] == THUMP_RADIUS and s["a"][4] == THUMP_VOLUME and zx.get(s["n"], -9) > -0.2]
        times = [clock[s["n"]] for s in sounds if s.get("tag") == tag and s.get("a") and s["a"][3] == THUMP_RADIUS and s["a"][4] == THUMP_VOLUME and s["n"] in clock
                 and zx.get(s["n"], -9) <= -0.2]
        key = f"{kind}/{obj}"
        o = out[key]
        o["inside_sounds"] = o.get("inside_sounds", 0) + len(inside)
        o["trials"] += 1
        o["thumps"] += len(times)
        o["seconds"] += t
        o["intervals"] += [b - a for a, b in zip(times, times[1:])]
        if times:
            s0 = shut.get(tag)
            o["first_after_shut"].append(times[0] - clock.get(s0["n"], 0) if s0 and s0["n"] in clock else times[0])
    return {k: {"trials": v["trials"], "thumps": v["thumps"], "sounds_from_inside_the_cell": v.get("inside_sounds", 0), "watched_seconds": v["seconds"], "interval": stats(v["intervals"]),
                "intervals": [round(x, 3) for x in v["intervals"]], "first_after_shut": [round(x, 3) for x in v["first_after_shut"]]} for k, v in sorted(out.items())}


# ------------------------------------------------------------------ item 6: wounds
def wounds(events):
    """Every change of a part's wound state, classified: a new kind of wound on the part, a renewal (a time went up), or only the decay of a time (left out)."""
    ch = [e for e in events if e.get("ev") == "wound_change"]
    later = [e for e in events if e.get("ev") == "wound_later"]
    ends = [e for e in events if e.get("ev") == "wound_end"]
    last = {}
    landed = []
    for e in ch:
        key = (e["tag"], e["part"])
        before = last.get(key)
        flags = {k for k in ("bitten", "scratched", "cut", "deep") if e.get(k)}
        times = {"bitten": e.get("bite_time") or 0, "scratched": e.get("scratch_time") or 0, "cut": e.get("cut_time") or 0, "deep": e.get("deep_time") or 0}
        if before is None:
            new = sorted(flags)
            renewed = []
        else:
            new = sorted(flags - before["flags"])
            renewed = sorted(k for k in flags & before["flags"] if times[k] > before["times"][k] + 0.25)
        last[key] = {"flags": flags, "times": times}
        if new or renewed:
            landed.append({"tag": e["tag"], "t": e["t"], "part": e["part"], "new": new, "renewed": renewed, "bleeding": e.get("bleeding"), "bleed_time": e.get("bleed_time"),
                           "bite_time": e.get("bite_time"), "scratch_time": e.get("scratch_time"), "cut_time": e.get("cut_time"), "deep_time": e.get("deep_time"),
                           "infected_wound": e.get("infected_wound"), "body_infected": (e.get("body") or {}).get("infected"), "zdist": e.get("zdist"),
                           "part_before": sorted(before["flags"]) if before else []})
    kinds = collections.Counter(k for w in landed for k in w["new"])
    gaps = collections.defaultdict(list)
    for w in landed:
        gaps[w["tag"]].append(w["t"])
    intervals = [b - a for ts in gaps.values() for a, b in zip(ts, ts[1:])]
    return {"changes": len(ch), "landed_wounds": len(landed), "new_kind_counts": dict(kinds), "trials": len(ends), "landed": landed, "later": later, "ends": ends,
            "landing_gap_updates": stats(intervals), "zombie_distance_at_landing": stats([w["zdist"] for w in landed if w["zdist"] is not None]),
            "on_a_part_already_wounded": [w for w in landed if w["part_before"]]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run_dirs", nargs="+", help="RUN_DIR or RUN_DIR@skip=PREFIX,PREFIX (records under those tags are left out)")
    ap.add_argument("--out")
    ap.add_argument("--show", action="store_true")
    args = ap.parse_args()
    rows, events, sounds = {}, [], []
    for spec in args.run_dirs:
        d, _, skip = spec.partition("@skip=")
        r, e, s = load(d, tuple(x for x in skip.split(",") if x))
        rows.update(r)
        events += e
        sounds += s
    summary = {"runs": [Path(d.partition("@skip=")[0]).name for d in args.run_dirs]}
    trials = chase_distances(rows, events)
    summary["chase"] = {"trials": trials, "by_option": chase_summary(trials)}
    lying = lying_times(rows)
    summary["lying"] = {str(k): {"ground": stats([x["ground"] for x in v]), "fall": stats([x["fall"] for x in v]), "getup": stats([x["getup"] for x in v]),
                                 "histogram_0.25": histogram([x["ground"] for x in v], 0.25), "values": [round(x["ground"], 3) for x in v]} for k, v in sorted(lying.items())}
    allg = [x["ground"] for v in lying.values() for x in v]
    summary["lying"]["all"] = {"ground": stats(allg), "histogram_0.25": histogram(allg, 0.25)}
    stag = stagger_lengths(rows, events)
    xs = [v["mod"] for v in stag.values() if v["mod"] is not None and v["seconds"]["n"]]
    ys = [v["seconds"]["mean"] for v in stag.values() if v["mod"] is not None and v["seconds"]["n"]]
    summary["stagger"] = {"sets": stag, "fit_seconds_on_mod": fit_line(xs, ys)}
    summary["hit_counter"] = hit_counter(events)
    summary["eating"] = eating(rows, events)
    summary["eating_player"] = eating_player(rows)
    summary["thump"] = thump_rates(rows, events, sounds)
    summary["wounds"] = wounds(events)
    text = json.dumps(summary, indent=1, default=str)
    if args.out:
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(text)
    if args.show:
        print(text[:20000])
    return 0


if __name__ == "__main__":
    sys.exit(main())
