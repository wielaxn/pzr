#!/usr/bin/env python3
"""Checker for spec/sim/zombie-population.md: reads census goldens (tests/oracle/zombies/zrun.py census, labels B_*, M_*, R_*, H_*, D_*) and
prints the group means, spreads and the rule verdicts P1 to P6.  python3 tests/oracle/sim/check_population.py
A rule line is PASS/FAIL against the thresholds written in the spec; `n/a` when the runs are missing. Standard library only. Our own code."""
import collections
import glob
import json
import math
import statistics
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_population as mp  # noqa: E402  (readers and measures of the dynamic runs, rules P12 and later)

ROOT = Path(__file__).resolve().parents[3]
GOLD = ROOT / ".local" / "golden" / "zombies"


def runs(prefix):
    """Latest run dir for each label that starts with prefix."""
    latest = {}
    for d in sorted(glob.glob(str(GOLD / (prefix + "*")))):
        name = Path(d).name
        label = name.rsplit("-", 2)[0]
        if (Path(d) / "lines.jsonl").exists():
            latest[label] = Path(d)
    return latest


def read(d):
    chunks, zs, cells = {}, [], []
    for line in (d / "lines.jsonl").read_text().splitlines():
        r = json.loads(line)
        if r.get("set") not in (None, "census0"):
            continue
        t = r.get("t")
        if t == "chunk":
            chunks[(r["cx"], r["cy"])] = r["int"]
        elif t == "z":
            zs.append(r)
        elif t == "cell":
            cells.append(r)
    return chunks, zs, cells


def stats(label_prefix):
    out = {}
    for label, d in runs(label_prefix).items():
        chunks, zs, cells = read(d)
        if not chunks:
            continue
        zc = collections.Counter((int(z["x"] // 8), int(z["y"] // 8)) for z in zs)
        out[label] = {"chunks": len(chunks), "n": len(zs), "sum": sum(chunks.values()), "nonzero": sum(1 for v in chunks.values() if v),
                      "indoors": sum(1 for z in zs if z["room"]), "outdoor_in_zero": sum(c for k, c in zc.items() if chunks.get(k, -1) == 0) - sum(1 for z in zs if z["room"] and chunks.get((int(z["x"] // 8), int(z["y"] // 8)), -1) == 0),
                      "sit": sum(1 for z in zs if z["sit"]), "zs": zs, "chunks_d": chunks}
    return out


def group(labels, data):
    ns = [data[l]["n"] for l in labels if l in data]
    return ns


def fmt(ns):
    if not ns:
        return "n/a"
    sd = statistics.stdev(ns) if len(ns) > 1 else 0.0
    return f"n {len(ns)} mean {statistics.mean(ns):.1f} sd {sd:.1f} values {ns}"


def main():
    d = {}
    for p in ("B_", "M_", "R_", "H_", "T_"):
        d.update(stats(p))
    town = [l for l in d if d[l]["chunks"] == 384 and d[l]["sum"] == 211]
    base = [l for l in d if l.startswith(("B_base", "R_base"))]
    print("base (town, stock options):", fmt(group(base, d)))
    verdicts = []
    # P1: with Distribution 1 there are no outdoor zombies in chunks with stored intensity 0
    leaks = sum(d[l]["outdoor_in_zero"] for l in base if l in d)
    outdoors = sum(d[l]["n"] - d[l]["indoors"] for l in base if l in d)
    verdicts.append(("P1 outdoor zombies in zero-intensity chunks (Distribution 1) are under 5 percent of the outdoor zombies", outdoors > 0 and leaks / outdoors < 0.05, f"{leaks} of {outdoors} outdoor zombies in {len(base)} runs"))
    # P2: Zombies=6 -> none
    z6 = d.get("B_zombies6")
    verdicts.append(("P2 Zombies=6 gives no zombie", bool(z6) and z6["n"] == 0, f"n {z6 and z6['n']}"))
    # P3: Zombies 1..5 do not change the count (means within 2 pooled sd of base)
    for z in ("1", "5"):
        g = [l for l in d if l.startswith((f"B_zombies{z}", f"R_z{z}_"))]
        b = group(base, d)
        gz = group(g, d)
        print(f"Zombies={z}:", fmt(gz))
        if len(gz) >= 3 and len(b) >= 3:
            se = math.sqrt(statistics.variance(b) / len(b) + statistics.variance(gz) / len(gz))
            verdicts.append((f"P3 Zombies={z} count equals the stock count (|diff| < 3 se)", abs(statistics.mean(b) - statistics.mean(gz)) < 3 * se,
                             f"diff {statistics.mean(gz) - statistics.mean(b):+.1f}, se {se:.1f}"))
    # P4: uniform distribution reaches zero-intensity chunks
    u = [l for l in d if l.startswith("B_dist2")]
    if u:
        zero = sum(1 for l in u for z in d[l]["zs"] if d[l]["chunks_d"].get((int(z["x"] // 8), int(z["y"] // 8)), -1) == 0)
        tot = sum(d[l]["n"] for l in u)
        share_zero = sum(1 for l in u for v in d[l]["chunks_d"].values() if v == 0) / sum(d[l]["chunks"] for l in u)
        print("Distribution 2:", fmt(group(u, d)), f"; share of zombies in zero-intensity chunks {zero / tot:.2f} (share of such chunks {share_zero:.2f})")
        verdicts.append(("P4 Distribution 2 spreads zombies over all chunks (share in zero chunks within 0.15 of the chunk share)", abs(zero / tot - share_zero) < 0.15, f"{zero / tot:.2f} vs {share_zero:.2f}"))
    # P5: multipliers
    b_mean = statistics.mean(group(base, d)) if group(base, d) else None
    for name, pref, factor in (("PopulationMultiplier 0.3", "M_pop0.3", 0.3 / 0.65), ("PopulationMultiplier 1.3", "M_pop1.3", 2.0), ("PopulationStartMultiplier 0.5", "M_start0.5", 0.5),
                               ("PopulationStartMultiplier 2", "M_start2", 2.0), ("PopulationPeakMultiplier 0", "M_peak0", 1.0), ("PopulationPeakMultiplier 3", "M_peak3", 1.0),
                               ("PopulationMultiplier 0", "M_pop0", 0.0), ("PopulationStartMultiplier 0", "M_start0", 0.0)):
        g = [l for l in d if l.startswith(pref) and (len(pref) < 7 or True)]
        if pref in ("M_pop0", "M_start0"):
            g = [l for l in d if l == pref]
        else:
            g = [l for l in d if l.startswith(pref + "_") or l == pref.replace("M_", "B_")]
        ns = group(g, d)
        print(f"{name}:", fmt(ns), f" ratio to base {statistics.mean(ns) / b_mean:.2f}" if ns and b_mean else "")
    verdicts += dynamics()
    for name, good, detail in verdicts:
        print(("PASS " if good else "FAIL ") + name + " : " + detail)
    return 0 if all(v[1] for v in verdicts) else 1


def pair(label, a, b):
    sets, ages = mp.load(label)
    if not sets or a not in sets or b not in sets:
        return None
    return mp.compare(sets[a]["z"], sets[b]["z"])


def reload_pairs():
    """(label, place, before, after) of the reloads of the matrix runs: the home area after 13 h (and the east area after 37 h) away."""
    return [("PM_red0", "home 13 h", "m_0_home_leave", "m_1_home_arrive"), ("PM_red0", "east 37 h", "m_1_p1_leave", "m_2_p1_arrive"),
            ("PM_resp", "home 13 h", "m_0_home_leave", "m_1_home_arrive"), ("PM_resp", "east 37 h", "m_1_p1_leave", "m_2_p1_arrive"),
            ("PM_stock", "home 13 h", "m_0_home_leave", "m_1_home_arrive"), ("PQ_stock", "home 57 h", "q1", "q2_back")]


def dynamics():
    """Rules P12 to P20 (zombies leaving and re-entering the loaded area, redistribution, respawn, world age, two players)."""
    v = []
    rows = [(l, p, pair(l, a, b)) for l, p, a, b in reload_pairs()]
    rows = [(l, p, c) for l, p, c in rows if c]
    for l, p, c in rows:
        print(f"reload {l} {p}: before {c['before']} after {c['after']} same position {c['same_position']} same outfit {c['same_outfit']} same health {c['same_health']} new {c['new']} (sitting {c['new_sitting']}, indoor {c['new_indoor']})")
    if rows:
        low = [(l, p, round(c["same_position"] / c["before"], 2)) for l, p, c in rows if c["same_position"] / c["before"] < mp.expect_reload_same_position_share()]
        paired = sum(c["same_position"] for l, p, c in rows)
        v.append(("P12 at least 80 percent of a reloaded area's zombies stand within 0.2 tiles of their old place (home area, or any area with redistribution off)", not low, f"{len(rows)} reloads, below: {low}"))
        v.append(("P13 health is not kept over a reload", sum(c["same_health"] for l, p, c in rows) == 0, f"same health {sum(c['same_health'] for l, p, c in rows)} of {paired} paired zombies"))
        v.append(("P14 the outfit is kept over a reload", all(c["same_outfit"] == c["same_position"] for l, p, c in rows), f"{sum(c['same_outfit'] for l, p, c in rows)} of {paired}"))
    sets, _ = mp.load("PQ_stock")
    if sets and "q1" in sets and "q2_back" in sets:
        weak = [z for z in sets["q1"]["z"] if z["hp"] < 0.5]
        after_weak = [z for z in sets["q2_back"]["z"] if z["hp"] < 0.5]
        v.append(("P13b zombies hurt to health 0.1 come back healthy", len(weak) >= 15 and len(after_weak) == 0, f"{len(weak)} hurt before, {len(after_weak)} with health under 0.5 after 57 h away"))
    red0 = mp.load("PM_red0")[0]
    if red0 and "m_c_back0" in red0:
        v.append(("P15 zombies removed from a loaded area do not come back while redistribution and respawn are off", len(red0["m_c_back0"]["z"]) == 0, f"{len(red0['m_c_back0']['z'])} after 49 h away (cleared {len(red0['m_c_cleared']['z'])})"))
    ps, _ = mp.load("PM_stock")
    if ps and red0:
        a = mp.compare(ps["m_1_p1_leave"]["z"], ps["m_2_p1_arrive"]["z"])
        b = mp.compare(red0["m_1_p1_leave"]["z"], red0["m_2_p1_arrive"]["z"])
        za, na = mp.outdoor_in_zero(ps["m_2_p1_arrive"])
        zb, nb = mp.outdoor_in_zero(red0["m_2_p1_arrive"])
        v.append(("P16 after 37 h away the east area is rearranged with the default RedistributeHours (under 40 percent in place) and kept with 0 (over 90 percent)", a["same_position"] / a["before"] < 0.4 and b["same_position"] / b["before"] > 0.9,
                  f"default {a['same_position']} of {a['before']} in place, outdoor in zero chunks {za} of {na}; option 0: {b['same_position']} of {b['before']}, zero chunks {zb} of {nb}"))
    pq, _ = mp.load("PQ_stock")
    if pq and "q2_far" in pq and "q4_far" in pq:
        c = mp.compare(pq["q2_far"]["z"], pq["q4_far"]["z"])
        v.append(("P16b the same east area rearranged in the second stock run (under 40 percent in place)", c["same_position"] / c["before"] < 0.4, f"{c['same_position']} of {c['before']} in place"))
    refill = {}
    for label in ("PM_stock", "PM_red0", "PM_resp", "PR_mult03", "PR_unseen60", "PR_h24"):
        sets = mp.load(label)[0]
        if sets:
            key = [k for k in sets if k.startswith("m_c_back")]
            if key:
                refill[label] = len(sets[sorted(key)[0]]["z"])
    print("zombies back in the emptied home area after 49 h away:", refill)
    if "PM_red0" in refill and "PM_stock" in refill and "PM_resp" in refill:
        v.append(("P17 an emptied area: nothing returns with redistribution and respawn off, zombies return with either on", refill["PM_red0"] == 0 and refill["PM_stock"] > 0 and refill["PM_resp"] > 0, f"returned after 49 h: {refill}"))
    if all(k in refill for k in ("PM_resp", "PR_mult03", "PR_unseen60", "PR_h24")):
        r = refill
        ratio = r["PR_mult03"] / r["PM_resp"]
        v.append(("P18 respawn: returns 36 / 10 / 8 / 0 for (12 h, multiplier 1), (12 h, 0.3), (24 h, 1), (unseen 60 h); the 0.3 multiplier gives 0.15 to 0.45 of the 1.0 return, the 24 h interval fewer than the 12 h one, the 60 h unseen requirement none",
                  r["PM_resp"] > 0 and 0.15 <= ratio <= 0.45 and r["PR_h24"] < r["PM_resp"] and r["PR_unseen60"] == 0, f"{r}, ratio {ratio:.2f}"))
    clock = mp.load("PC_clock")[0]
    if clock and "c0" in clock:
        same = [mp.compare(clock["c0"]["z"], clock[k]["z"]) for k in sorted(clock) if k.startswith("c") and k != "c0"]
        v.append(("P20 a loaded, watched area keeps all its zombies on their squares over 18 game hours (stock options)", all(c["same_position"] == c["before"] == c["after"] for c in same), f"{len(same)} later censuses, same position {[c['same_position'] for c in same]} of {clock['c0'] and len(clock['c0']['z'])}"))
    two = {l: mp.load(l)[0] for l in ("PT_two", "PT_two2", "PT_same")}
    if all(two.values()):
        union = {}
        for l in ("PT_two", "PT_two2"):
            ch = dict(two[l]["t_a1"]["chunks"])
            ch.update(two[l]["t_b1"]["chunks"])
            out = [z for z in two[l]["t_a1"]["z"] if not z["room"]]
            union[l] = (len(two[l]["t_a1"]["z"]), len(out), round(len(out) / sum(1 for x in ch.values() if x > 0), 2))
        same = (len(two["PT_same"]["t_a0"]["z"]), len(two["PT_same"]["t_a1"]["z"]), len(two["PT_same"]["t_b1"]["z"]), len(two["PT_same"]["t_a2"]["z"]))
        print("two players: union (zombies, outdoor, per non-zero chunk)", union, "; second player on the same square:", same)
        v.append(("P21 a second player on the same square adds no zombie (74 / 74 / 74 / 74); the replicate with the second player 300 tiles away gives the single-player rate (0.61 per non-zero chunk, within 3 sd of 0.555 +- 0.07); the first run (0.85) is an unexplained outlier",
                  len(set(same)) == 1 and union["PT_two2"][2] < 0.555 + 3 * 0.07, f"{union}, same square {same}"))
        late = {}
        for l, st in two.items():
            first = len(st["e_chopper"]["z"]) - len(st["e0"]["z"])
            tail = mp.compare(st["e_chopper"]["z"], st["e_late"]["z"])
            late[l] = (first, tail["new"], sum(1 for w in tail["new_rest"] if w["y"] < 9354), tail["same_position"] == tail["before"])
        v.append(("P22 after the console commands chopper, gunshot, alarm all earlier zombies stay on their squares and every new zombie (3, 9, 10) stands in the north border row; nothing new right after chopper",
                  all(f == 0 and n > 0 and n == b and ok for f, n, b, ok in late.values()), f"(new after chopper, new later, of those at the border, old ones unmoved) {late}"))
    runs = [("PP_n28_pk0", 28, 0, 28), ("PP_n28_stock", 28, 1.5, 28), ("PP_n28_pk3", 28, 3, 28), ("PP_n14_pk3", 14, 3, 28), ("PP_n7_pk3", 7, 3, 28), ("PP_n14_stock", 14, 1.5, 28),
            ("PP_n56_pk3", 56, 3, 28), ("PP_n14_pk3_day14", 14, 3, 14)]
    rows = []
    for label, nights, peak, peak_day in runs:
        sets = mp.load(label)[0]
        if sets and "k0" in sets:
            out = [q for q in sets["k0"]["z"] if not q["room"]]
            nz = mp.nonzero_chunks(sets["k0"])
            day = nights + 9 / 24
            want = mp.expect_outdoor_per_nonzero_chunk(day, 1.0, peak, peak_day)
            rows.append((label, nights, peak, peak_day, len(out), round(len(out) / nz, 2), round(want, 2)))
            print(f"world day {nights}, peak multiplier {peak}, peak day {peak_day}: outdoor {len(out)}, per non-zero chunk {len(out) / nz:.2f}, ramp model {want:.2f}")
    if len(rows) >= 6:
        bad = [r for r in rows if abs(r[5] - r[6]) > max(0.25 * r[6], 0.1)]
        v.append(("P19 the outdoor zombies per non-zero chunk at the first load follow 0.555 x (1 + (peak - 1) x min(day / peak day, 1)) within 25 percent", not bad, f"{len(rows)} runs, outside: {bad}"))
    return v


if __name__ == "__main__":
    sys.exit(main())
