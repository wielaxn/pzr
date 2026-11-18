#!/usr/bin/env python3
"""Report of ZC-RUN-1 (tests/oracle/motion/zc_run1.lua): first attack under set conditions.

    python3 tests/oracle/motion/zc_run1_report.py .local/motion/<run>/mod_output.jsonl [--json OUT]

Prints one table per trial group (tag without the "_r<n>" suffix): trials, how many had an attack, the contact distance at the first attack
(median, min, max), bites (wounds), and for the shove group the per-episode table by the zombie's side. Only the standard library.
"""
import argparse
import json
import math
import statistics
from collections import defaultdict

ATTACK = "Attack"


def load(path):
    rows = defaultdict(list)
    evs = defaultdict(list)
    for line in open(path, errors="replace"):
        if not line.startswith("{"):
            continue
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "row":
            rows[r["tag"]].append(r)
        elif r.get("kind") == "ev" and "tag" in r:
            evs[r["tag"]].append(r)
    return rows, evs


def dist(r):
    z = r["z"][0]
    return math.hypot(z["x"] - r["p"]["x"], z["y"] - r["p"]["y"])


def episodes(rs):
    """Attack episodes of the one tracked zombie: (first update, last update, start row)."""
    out, cur = [], None
    for r in rs:
        if not r["z"]:
            continue
        a = ATTACK in (r["z"][0]["st"] or "")
        if a and cur is None:
            cur = [r["n"], r["n"], r]
        elif a:
            cur[1] = r["n"]
        elif cur is not None:
            out.append(tuple(cur))
            cur = None
    if cur is not None:
        out.append(tuple(cur))
    return out


def side_of(r):
    p, z = r["p"], r["z"][0]
    dx, dy = z["x"] - p["x"], z["y"] - p["y"]
    ang = math.degrees(math.atan2(dx * p["fy"] - dy * p["fx"], dx * p["fx"] + dy * p["fy"]))
    a = abs(ang)
    if a <= 45:
        return "front"
    if a <= 135:
        return "side"
    return "behind"


def group_of(tag):
    return tag.rsplit("_r", 1)[0]


def summarize(rows, evs):
    groups = defaultdict(list)
    for tag in evs:
        if "_r" in tag:
            groups[group_of(tag)].append(tag)
    res = {}
    for g, tags in sorted(groups.items()):
        tags.sort()
        n = attacked = wounds = bitten_trials = 0
        contact = []
        thump = 0
        for t in tags:
            end = [e for e in evs[t] if e["ev"] == "trial_end"]
            if not end:
                continue
            n += 1
            e = end[0]
            attacked += 1 if e["attacked"] else 0
            wounds += e["wounds"]
            bitten_trials += 1 if e["wounds"] else 0
            ep = episodes(rows[t])
            if ep:
                contact.append(dist(ep[0][2]))
            if any("Thump" in ((r["z"][0]["st"] or "") if r["z"] else "") for r in rows[t]):
                thump += 1
        res[g] = {"trials": n, "attacked": attacked, "wounded_trials": bitten_trials, "wounds": wounds, "thumped": thump,
                  "contact_median": round(statistics.median(contact), 3) if contact else None,
                  "contact_min": round(min(contact), 3) if contact else None, "contact_max": round(max(contact), 3) if contact else None}
    return res


def slow_table(evs, rows):
    out = {}
    for kind in ("sh", "sp", "cr"):
        factors, timers, trials, slowed = [], [], 0, 0
        slopes, tfs = [], []
        for tag, es in evs.items():
            if not tag.startswith(f"ctrl_{kind}_r"):
                continue
            trials += 1
            aux = [e for e in es if e["ev"] == "aux"]
            if any((e["slow"] or 0) > 0 for e in aux):
                slowed += 1
            if aux:
                factors.append(max((e["slow"] or 0) for e in aux))
                timers.append(max((e["timer"] or 0) for e in aux))
            tfs += [r['tf'] for r in rows[tag] if r.get('tf') and r['p']['st'] is not None]
            ramp = [(e["t"], e["slow"]) for e in aux if 0 < (e["slow"] or 0) < 0.5]
            if len(ramp) >= 4:
                slopes.append((ramp[-1][1] - ramp[0][1]) / (ramp[-1][0] - ramp[0][0]))
        out[kind] = {"trials": trials, "slowed": slowed, "max_factor": max(factors) if factors else None, "max_timer": max(timers) if timers else None,
                     "ramp_per_update": round(statistics.median(slopes), 4) if slopes else None,
                     "step_multiplier_median": round(statistics.median(tfs), 3) if tfs else None}
    return out


BITE_OFFSET = 33          # updates from the start of an attack to the update the wound lands (121 of 144 wounds of run 1; the rest are later attacks of the same episode)


def shove_table(rows, evs):
    """Attack episodes that reach the bite update, by the zombie's side at that update and whether the player is in a shove then."""
    cells = defaultdict(lambda: [0, 0])
    aborted = 0
    for tag, rs in rows.items():
        if not tag.startswith("shove_"):
            continue
        wound_ns = [e["n"] for e in evs[tag] if e["ev"] == "wound"]
        by_n = {r["n"]: r for r in rs if r["z"]}
        for first, last, start in episodes(rs):
            if last - first < BITE_OFFSET:
                aborted += 1
                continue
            at = by_n.get(first + BITE_OFFSET)
            if at is None:
                continue
            shoving = at["p"]["st"] == "SwipeStatePlayer"
            landed = any(first + BITE_OFFSET - 1 <= wn <= first + BITE_OFFSET + 2 for wn in wound_ns)
            c = cells[(side_of(at), "shoving" if shoving else "not shoving")]
            c[0] += 1
            c[1] += 1 if landed else 0
    out = {f"{k[0]} / {k[1]}": {"attacks": v[0], "bites": v[1]} for k, v in sorted(cells.items())}
    out["attacks that ended before the bite update"] = aborted
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("path")
    ap.add_argument("--json")
    a = ap.parse_args()
    rows, evs = load(a.path)
    res = {"groups": summarize(rows, evs), "slow": slow_table(evs, rows), "shove": shove_table(rows, evs)}
    print(f"{'group':14} {'trials':>6} {'attacked':>8} {'bitten':>6} {'wounds':>6} {'thump':>5}  contact median [min, max]")
    for g, r in res["groups"].items():
        print(f"{g:14} {r['trials']:6} {r['attacked']:8} {r['wounded_trials']:6} {r['wounds']:6} {r['thumped']:5}  {r['contact_median']} [{r['contact_min']}, {r['contact_max']}]")
    print("\nslow factor of the target (ctrl trials):")
    for k, r in res["slow"].items():
        print(" ", k, r)
    print("\nshove trials, attack episodes by the zombie's side and whether the player was in a shove during it:")
    for k, r in res["shove"].items():
        print(" ", k, r)
    if a.json:
        json.dump(res, open(a.json, "w"), indent=1)


if __name__ == "__main__":
    main()
