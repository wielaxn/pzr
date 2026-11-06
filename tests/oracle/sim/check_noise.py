#!/usr/bin/env python3
"""Checks spec/sim/noise-hearing.md against the client noise oracle: tests/oracle/sim/model_noise.py against the golden summaries
(.local/golden/noise/<kind>/<run>/summary.json, made by tests/oracle/noise/golden.py from client runs of tests/oracle/noise/*.lua) for the cases of
tests/sim/cases/noise/ (made by tests/oracle/noise/make_cases.py).  Usage: check_noise.py [case-file-name ...]"""
import glob
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import model_noise

ROOT = Path(__file__).resolve().parents[3]
CASES = ROOT / "tests" / "sim" / "cases" / "noise"
GOLDEN = ROOT / ".local" / "golden" / "noise"


def golden(kind):
    """Every golden run of a kind, oldest first: [(run id, summary)]."""
    runs = sorted(glob.glob(str(GOLDEN / kind / "*")))
    if not runs:
        raise SystemExit(f"no golden run for {kind}: run the scripts in tests/oracle/noise and tests/oracle/noise/golden.py {kind} RUN_DIR")
    return [(Path(r).name, json.loads((Path(r) / "summary.json").read_text())["summary"]) for r in runs]


def check_steps(c, summaries):
    g = next((s[c["tag"]] for _, s in summaries if c["tag"] in s), None)
    if g is None:
        return f"no golden for {c['tag']}"
    if c["model"] == "footstep_silent":
        return None if g["sounds"] == 0 else f"{g['sounds']} sounds while standing"
    radius = (model_noise.footstep_variant_radius if c["model"] == "footstep_variant" else model_noise.footstep_radius)(c["input"])
    share = sum(n for r, v, n in g["pairs"] if r == radius and v == radius) / max(1, g["sounds"])
    rate = g["sounds"] / g["seconds_moving"]
    lo, hi = c["per_second"]
    if share < c["min_share"]:
        return f"model radius {radius} is {share:.2f} of the sounds ({g['pairs']})"
    if not lo <= rate <= hi:
        return f"rate {rate:.2f} per second outside {lo} to {hi}"
    return None


def check_attract(c, summaries):
    rows = [r for _, s in summaries for r in s if all(r[k] == v for k, v in c["select"].items())]
    if not rows:
        return None if c.get("skip_when_empty") else "no golden rows"
    worst = 0.0
    for r in rows:
        if c["space"] and c["space"] != r["space"]:
            return f"row at {r['place']} has the places factor {r['space']}, the case says {c['space']}"
        space = r["space"]
        model = model_noise.attract({"radius": r["R"], "volume": r["V"], "multiplier": r["mult"], "space": space, "sx": r["sx"], "sy": r["sy"], "sz": r["sz"],
                                     "zx": r["zx"], "zy": r["zy"], "zz": r["zz"]})
        worst = max(worst, abs(model - r["att"]))
    return None if worst <= c["atol"] else f"largest difference {worst:.4f} over {len(rows)} rows"


def trial_zombies(c, summaries):
    for _, s in summaries:
        for tag, t in s.items():
            if tag.startswith(c["prefix"]):
                yield t["event"], t["zombies"]


def check_reaction(c, summaries):
    total = bad = 0
    lat, turns = [], []
    for ev, zs in trial_zombies(c, summaries):
        radius, volume = (30, 30) if ev["what"] == "shout" else [int(float(x)) for x in ev["what"].split("_")[1:]]
        for z in zs:
            dx, dy = math.floor(z["x0"]) - ev["sx"], math.floor(z["y0"]) - ev["sy"]
            heard = model_noise.hears({"radius": radius, "volume": volume, "hearing": ev["opt"], "d": math.hypot(dx, dy)})
            reacted = z["left"] is not None and z["left"] < c["within_s"]
            total += 1
            bad += heard != reacted
            if heard and reacted:
                lat.append(z["left"])
                if z["turn"]:
                    turns.append(z["turn"][1] - z["turn"][0] + 0.05)
    if not total:
        return "no golden trials"
    lat.sort()
    p95 = lat[int(0.95 * (len(lat) - 1))] if lat else 0
    if bad / total > c["max_mismatch"]:
        return f"{bad} of {total} zombies differ from the model"
    if p95 > c["latency_max_s"]:
        return f"latency p95 {p95:.2f} s above {c['latency_max_s']}"
    turns.sort()
    lo, hi = c["turn_s"]
    if turns and not (lo <= turns[int(0.05 * len(turns))] and turns[int(0.95 * (len(turns) - 1))] <= hi):
        return f"turn spans {turns[0]:.2f} to {turns[-1]:.2f} s outside {lo} to {hi}"
    return None


def check_baseline(c, summaries):
    zs = [z for _, zl in trial_zombies(c, summaries) for z in zl]
    if not zs:
        return "no golden trials"
    share = sum(1 for z in zs if z["left"] is not None and z["left"] < c["within_s"]) / len(zs)
    lo, hi = c["share"]
    return None if lo <= share <= hi else f"{share:.2f} of silent zombies left idle, outside {lo} to {hi}"


def check_makers(c, summaries):
    want = model_noise.maker_noise(c["input"])
    seen = set()
    for _, s in summaries:
        for tag, rows in s.items():
            if tag == "events" or not tag.startswith(c["prefix"]):
                continue
            for r in rows:
                src = r["src"] or ""
                if c["source"] is None and src or c["source"] and c["source"] not in src:
                    continue
                if c["source"] is None and (r["dist_to_player"] is None or r["dist_to_player"] > c["near_player"]):
                    continue
                seen.add((r["radius"], r["volume"]))
    if not seen:
        return "no golden sounds"
    return None if seen == {want} else f"sounds {sorted(seen)}, model {want}"


def check_busy(c, summaries):
    ends = [e for _, s in summaries for e in s.get("events", {}).get("busy_end", [])]
    if not ends:
        return "no golden"
    share = sum(1 for e in ends if e["tgt"]) / len(ends)
    return None if share >= c["min_share"] else f"only {share:.2f} of the busy zombies kept their target"


CHECKS = {"footstep_variant": check_steps, "maker": check_makers, "busy": check_busy, "footstep_radius": check_steps, "footstep_silent": check_steps, "attract_rows": check_attract, "reaction": check_reaction, "baseline": check_baseline}


def main(names):
    names = names or sorted(p.stem for p in CASES.glob("*.jsonl"))
    bad = total = 0
    for name in names:
        cases = [json.loads(l) for l in (CASES / f"{name}.jsonl").read_text().splitlines() if l.strip()]
        diffs = 0
        cache = {}
        for c in cases:
            summaries = cache.setdefault(c["golden"], golden(c["golden"]))
            problem = CHECKS[c["model"]](c, summaries)
            total += 1
            if problem:
                bad += 1
                diffs += 1
                print(f"  {c['id']}: {problem}")
        print(f"{name}: {len(cases)} cases, {diffs} differ")
    print(f"{total} cases, {bad} differ")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
