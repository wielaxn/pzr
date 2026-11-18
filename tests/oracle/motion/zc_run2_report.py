#!/usr/bin/env python3
"""Report of ZC-RUN-2 (tests/oracle/motion/zc_run2.lua): crawler and knock-down shares per weapon hit and per vehicle hit.

    python3 tests/oracle/motion/zc_run2_report.py .local/motion/<run>/mod_output.jsonl [--json OUT]

Shares carry a 95 percent Wilson interval. Only the standard library.
"""
import argparse
import json
import math
from collections import defaultdict


def wilson(k, n, z=1.96):
    if n == 0:
        return (None, None)
    p = k / n
    d = 1 + z * z / n
    c = p + z * z / (2 * n)
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return (round((c - h) / d, 3), round((c + h) / d, 3))


def share(k, n):
    lo, hi = wilson(k, n)
    return {"k": k, "n": n, "share": round(k / n, 3) if n else None, "ci95": [lo, hi]}


def load(path):
    evs = defaultdict(list)
    for line in open(path, errors="replace"):
        if not line.startswith("{"):
            continue
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "ev":
            evs[r["ev"]].append(r)
    return evs


def weapon_hits(evs):
    by = defaultdict(dict)
    for r in evs["whit"]:
        by[r["i"]][r["phase"]] = r
    hit = [v for v in by.values() if "p30" in v and v["p30"].get("call_ok")]
    n = len(hit)
    out = {"hits": n}
    out["knocked_down_or_on_floor"] = share(sum(1 for v in hit if v["p30"].get("kd") or v["p30"].get("floor")), n)
    out["staggering"] = share(sum(1 for v in hit if v["p30"].get("stag")), n)
    out["crawler_flag"] = share(sum(1 for v in hit if v["p30"].get("bc")), n)
    out["dead"] = share(sum(1 for v in hit if v["p30"].get("dead")), n)
    flagged = [v for v in hit if v["p30"].get("bc") and "p300" in v]
    out["flagged_crawling_at_p300"] = {"flagged": len(flagged), "crawling": sum(1 for v in flagged if v["p300"].get("crawl"))}
    others = [v for v in hit if not v["p30"].get("bc") and "p300" in v]
    out["unflagged_crawling_at_p300"] = {"read": len(others), "crawling": sum(1 for v in others if v["p300"].get("crawl"))}
    parts = defaultdict(int)
    for v in hit:
        parts[v["p30"].get("part")] += 1
    out["hit_parts"] = dict(parts)
    return out


def vehicle(evs):
    out = {}
    groups = defaultdict(list)
    for r in evs["vhit"]:
        groups[(r["speed"], r.get("invulnerable", False))].append(r)
    for (speed, inv), rs in sorted(groups.items()):
        n = len(rs)
        out[f"{speed} km/h {'invulnerable' if inv else 'own health'}"] = {
            "n": n,
            "stagger": share(sum(1 for r in rs if r["stag"]), n),
            "knocked_down": share(sum(1 for r in rs if r["down"]), n),
            "crawler_flag": share(sum(1 for r in rs if r["bc"]), n),
            "crawling_at_end": share(sum(1 for r in rs if r["crawl"]), n),
            "dead": share(sum(1 for r in rs if r["dead"]), n),
            "damage_mean": round(sum(r["dh"] for r in rs) / n, 3),
        }
    return out


def driven(evs):
    ends = defaultdict(dict)
    for r in evs["dhit_end"]:
        ends[(r["tag"], r["i"])] = r
    hits = defaultdict(list)
    for r in evs["dhit"]:
        hits[r["target"]].append(r)
    passes = defaultdict(lambda: [0, 0])
    for r in evs["drive_end"]:
        passes[r["target"]][0] += 1
        passes[r["target"]][1] += 1 if r["hits"] else 0
    out = {}
    for target, rs in sorted(hits.items()):
        outcomes = [ends.get((r["tag"], r["i"]), {}) for r in rs]
        out[f"target {target} km/h"] = {
            "passes": passes[target][0], "passes_with_a_hit": passes[target][1], "zombie_hits": len(rs),
            "impact_speed_min": round(min(r["speed"] for r in rs), 1), "impact_speed_max": round(max(r["speed"] for r in rs), 1),
            "down": sum(1 for o in outcomes if o.get("kd") or o.get("floor")), "crawler_flag": sum(1 for o in outcomes if o.get("bc")),
            "dead": sum(1 for o in outcomes if o.get("dead")),
        }
    for target, (n, k) in passes.items():
        out.setdefault(f"target {target} km/h", {"passes": n, "passes_with_a_hit": k, "zombie_hits": 0})
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("path")
    ap.add_argument("--json")
    a = ap.parse_args()
    evs = load(a.path)
    res = {"weapon_hits": weapon_hits(evs), "vehicle_direct": vehicle(evs), "vehicle_driven": driven(evs)}
    print("== A weapon hits (the game's hit call, bat)")
    for k, v in res["weapon_hits"].items():
        print(" ", k, v)
    print("== B vehicle hits by the game's call")
    for k, v in res["vehicle_direct"].items():
        print(" ", k, "n", v["n"], "| stagger", v["stagger"]["share"], "| down", v["knocked_down"]["share"], v["knocked_down"]["ci95"], "| crawler flag", v["crawler_flag"]["share"], v["crawler_flag"]["ci95"],
              "| dead", v["dead"]["share"], "| damage", v["damage_mean"])
    print("== C driven hits")
    for k, v in res["vehicle_driven"].items():
        print(" ", k, v)
    if a.json:
        json.dump(res, open(a.json, "w"), indent=1)


if __name__ == "__main__":
    main()
