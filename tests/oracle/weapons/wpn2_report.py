#!/usr/bin/env python3
"""Report of the second round of weapon probes on the stock client (gun_shots.lua, melee_runs.lua, bag_menu_trace.lua, tests/oracle/traversal/drop_probe.lua; spec/sim/weapon-firearms.md,
weapon-melee.md, weapon-equip.md). Reads a run folder's mod_output.jsonl (client_motion.py) and prints the tables of one part.

    python3 tests/oracle/weapons/wpn2_report.py RUN_FOLDER [--part gun|cursor|lateral|line|options|floor|gun1|noise|melee|ring|kind|delays|drops|bag|all]

gun:     hit share per gun, Aiming level and distance (a hit = at least one OnWeaponHitCharacter at the first zombie's place; the sandbox option makes a failed roll no hit),
         with a Wilson 95 percent interval, the mean pellets of a blast, the parts hit, the aim delay at the click and the spread of the placed distance.
lateral: hit share against the lateral offset of the zombie from the aim line.   line: which of two zombies on the line were hit.   options: what a failed roll does.
floor:   a lying zombie against a standing one.
melee:   damage per weapon and skill level (the hit's damage argument), the first, second and third target of a swing, the attack kinds, the critical share.
ring:    swing, shove or nothing, and hit or not, per distance and angle of the placed zombie.   kind: the AttackType shares per weapon.   delays: the melee delay per swing kind.
drops:   falls and stumbles with items in the hands: the hands after, per cause and Nimble level, with the share of stumbles that dropped (Wilson interval).
bag:     the answers and the calls of the bag menu probe.
Standard library only.
"""
import argparse
import collections
import json
import math
import statistics
import sys
from pathlib import Path


def load(folder):
    rows = []
    with open(Path(folder) / "mod_output.jsonl") as f:
        for line in f:
            line = line.strip()
            if line:
                try:
                    rows.append(json.loads(line))
                except ValueError:
                    pass
    return rows


def of(rows, ev):
    return [r for r in rows if r.get("ev") == ev]


def wilson(k, n, z=1.96):
    if n == 0:
        return (0.0, 0.0)
    p = k / n
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return (max(0.0, c - h), min(1.0, c + h))


def share(k, n):
    lo, hi = wilson(k, n)
    return f"{k:>3}/{n:<3} {100 * k / n if n else 0:5.1f}%  [{100 * lo:4.1f}, {100 * hi:5.1f}]"


def first_place(r):
    d, lat, fl = r["zs"].split(";")[0].split(",")
    return float(d), float(lat), int(fl)


def hit_count(r):
    return int(r.get("nHit") or 0)


def ms(values):
    if not values:
        return "-"
    return f"{statistics.mean(values):.3f}" + (f" sd {statistics.pstdev(values):.3f}" if len(values) > 1 else "")


def shots(rows, prefix):
    return [r for r in of(rows, "g2_shot") if r["tag"].startswith(prefix)]


def gun(rows):
    for r in of(rows, "g2_gun"):
        print("GUN", {k: v for k, v in r.items() if k not in ("kind", "ms", "n", "ev")})
    cells = collections.defaultdict(list)
    for r in shots(rows, "share."):
        cells[(r["gun"], r["aiming"], r["dist"])].append(r)
    print("\nHIT SHARE (a hit: at least one hit event on the zombie; failed roll = no hit)")
    print(f"{'gun':<20}{'Aim':>4}{'dist':>5}  {'hits':<30} pellets/blast  aimDelay  placed(d,lat) parts")
    for key in sorted(cells):
        rs = cells[key]
        hits = [r for r in rs if hit_count(r) > 0]
        placed = [first_place(r) for r in rs]
        pellets = [hit_count(r) for r in rs]
        parts = collections.Counter(p for r in hits for p in r["parts"].split(",") if p)
        ad = [r["aimDelay"] for r in rs if isinstance(r.get("aimDelay"), (int, float))]
        print(f"{key[0]:<20}{key[1]:>4}{key[2]:>5}  {share(len(hits), len(rs)):<30} {ms(pellets):<14} {ms(ad):<9} "
              f"({statistics.mean(p[0] for p in placed):.2f}, {statistics.mean(abs(p[1]) for p in placed):.2f}) {dict(parts)}")
    dmg = collections.defaultdict(list)
    for r in shots(rows, "share."):
        for d in (r.get("dmg") or "").split(","):
            if d:
                dmg[(r["gun"], r["aiming"])].append(float(d))
    print("\nDAMAGE ARGUMENT of the hit event")
    for key in sorted(dmg):
        v = dmg[key]
        print(f"{key[0]:<20} Aim {key[1]:>2}  n={len(v):>4} min {min(v):.3f} mean {statistics.mean(v):.3f} max {max(v):.3f}")


def aimcal(rows):
    print("AIM CALIBRATION: hits per lateral offset from the body's forward line (left positive), per gun and distance")
    cells = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, 0]))
    for r in shots(rows, "aimcal."):
        c = cells[(r["gun"], r["dist"])][r["lat"]]
        c[1] += 1
        c[0] += hit_count(r) > 0
    for key in sorted(cells):
        lats = sorted(cells[key])
        row = " ".join(f"{l:+.2f}:{cells[key][l][0]}/{cells[key][l][1]}" for l in lats if cells[key][l][0])
        print(f"{key[0]:<20} d={key[1]:<3} hit offsets: {row or 'none'}")
    for r in of(rows, "g2_aimcal"):
        if r.get("hits") != "none":
            print("  band", r["gun"], r["dist"], "lo", r["lo"], "hi", r["hi"], "centre", r["centre"])
    for r in of(rows, "g2_line"):
        print("  line", r.get("points"), "mouseX", r.get("mouseX"))


def weather(rows):
    print("WEATHER: pistol at Aiming 0, natural weather against wind, rain and fog set to 0")
    for r in of(rows, "g2_weather"):
        print("  ", {k: v for k, v in r.items() if k not in ("kind", "ms", "n", "ev")})
    cells = collections.defaultdict(list)
    for r in shots(rows, "weather."):
        cells[(r["calm"], r["dist"])].append(r)
    for key in sorted(cells, key=lambda k: (not k[0], k[1])):
        rs = cells[key]
        wind = statistics.mean(r["wind"] for r in rs if isinstance(r.get("wind"), (int, float))) if any(isinstance(r.get("wind"), (int, float)) for r in rs) else None
        print(f"calm={str(key[0]):<5} d={key[1]:<4} {share(sum(hit_count(r) > 0 for r in rs), len(rs))}  wind at the shot {wind}")


def cursor(rows):
    print("POINTER DISTANCE: hit share of a pistol (Aiming 5) by the pointer's x and the zombie's distance")
    cells = collections.defaultdict(list)
    for r in shots(rows, "cursor"):
        cells[(r["tag"].split(".")[0], r["mouseX"], r["dist"])].append(r)
    for r in of(rows, "g2_cursor2"):
        print("  pointer (world line)", {k: v for k, v in r.items() if k in ("mouseX", "pointerTiles", "line", "body", "err")})
    for r in of(rows, "g2_cursor"):
        print("  pointer", {k: v for k, v in r.items() if k in ("mouseX", "fx", "fy", "aimPoint")})
    for key in sorted(cells):
        rs = cells[key]
        print(f"{key[0]:<8} mouseX {key[1]:<5} d={key[2]:<3} {share(sum(hit_count(r) > 0 for r in rs), len(rs))}")


def firstat(series, limit=0.0):
    vals = [float(x) for x in series.split(",")]
    for i, v in enumerate(vals):
        if v <= limit:
            return i
    return None


def gun1(rows):
    print("AIM DELAY AND RECOIL DELAY PER UPDATE (aim key held from rest; then one shot at 3 tiles)")
    for r in of(rows, "g1_aim"):
        a = [float(x) for x in r["aim"].split(",")]
        print(f"{r['gun']:<20} Aiming {r['level']:<3} rep {r['rep']}  aim delay: u0 {a[0]:.2f} u10 {a[10]:.2f} u30 {a[30]:.2f} u60 {a[60]:.2f}  reaches 0 at update {firstat(r['aim'])}  slope per update {(a[0] - a[20]) / 20:.3f}")
    for r in of(rows, "g1_shot"):
        a = [float(x) for x in r["aim"].split(",")]
        rc = [float(x) for x in r["recoil"].split(",")]
        print(f"{r['gun']:<20} Aiming {r['level']:<3} rep {r['rep']}  after the shot: aim delay u3 {a[3]:.2f} peak {max(a):.2f} back to 0 at {firstat(r['aim'])}; recoil u3 {rc[3]:.2f} peak {max(rc):.2f} back to 0 at {firstat(r['recoil'])}; "
              f"singleShootSpeed {r.get('singleShootSpeed')} hit {r['hit']}")


def noise(rows):
    print("WORLD SOUND OF A SHOT (radius/volume), per place, FirearmNoiseMultiplier and gun")
    for r in of(rows, "g3_indoor"):
        print("  indoor square", r["square"])
    by = collections.defaultdict(list)
    for r in of(rows, "g3_noise"):
        by[(r["place"], r["mult"], r["gun"])].append(r)
    for key in sorted(by, key=str):
        rs = by[key]
        print(f"{key[0]:<9} x{key[1]:<4} {key[2]:<20} outside {collections.Counter(r['outside'] for r in rs)}  sounds {collections.Counter(r['sounds'] for r in rs)}")



def lateral(rows):
    cells = collections.defaultdict(list)
    for r in shots(rows, "lateral."):
        cells[(r["dist"], r["lat"])].append(r)
    print("LATERAL OFFSET (pistol, Aiming 5)")
    for key in sorted(cells):
        rs = cells[key]
        placed = [first_place(r) for r in rs]
        hits = [r for r in rs if hit_count(r) > 0]
        print(f"d={key[0]:<3} lat={key[1]:<4} {share(len(hits), len(rs))}  placed lateral {statistics.mean(p[1] for p in placed):+.3f}")


def line(rows):
    print("TWO ZOMBIES ON THE LINE (near 2.5, far 5), hits per zombie")
    by = collections.defaultdict(list)
    for r in shots(rows, "line."):
        by[r["gun"]].append(r)
    for g, rs in by.items():
        near = far = both = none = 0
        for r in rs:
            lost = [float(x) for x in r["lost"].split(",")]
            ev = r["events"]
            n_hit = hit_count(r)
            hn, hf = lost[0] > 0, lost[1] > 0
            near += hn
            far += hf
            both += hn and hf
            none += not hn and not hf
        print(f"{g:<14} shots {len(rs)}  near hit {near}  far hit {far}  both {both}  none {none}  hit events {collections.Counter(hit_count(r) for r in rs)}")


def options(rows):
    print("WHAT A FAILED ROLL DOES (pistol at 6)")
    by = collections.defaultdict(list)
    for r in shots(rows, "options."):
        by[r["option"]].append(r)
    for o, rs in sorted(by.items()):
        evs = collections.Counter(("hitzombie" in r["events"], hit_count(r) > 0, float(r["lost"].split(",")[0]) > 0) for r in rs)
        print(f"option {o}: shots {len(rs)}  (hitzombie event, hit event, health lost) -> {dict(evs)}")


def floor(rows):
    print("LYING AGAINST STANDING (pistol at 3)")
    by = collections.defaultdict(list)
    for r in shots(rows, "floor."):
        by[r["tag"]].append(r)
    for t, rs in sorted(by.items()):
        hits = [r for r in rs if hit_count(r) > 0]
        print(f"{t:<18} {share(len(hits), len(rs))}  onFloor flags {collections.Counter(first_place(r)[2] for r in rs)}")


def swings(rows):
    return of(rows, "m1_swing")


def hit_dmgs(r):
    return [float(x) for x in (r.get("hits") or "").split(",") if x]


def melee(rows):
    print("DAMAGE ARGUMENT PER WEAPON AND LEVEL (first target; only swings that were not a shove)")
    cells = collections.defaultdict(list)
    crit = collections.defaultdict(lambda: [0, 0])
    plain = collections.defaultdict(list)
    for r in swings(rows):
        if not r["tag"].startswith("dmg."):
            continue
        key = (r["weapon"], r["level"])
        h = hit_dmgs(r)
        flags = (r.get("atHit") or {}).get("flags") or ""
        if h and "ShoveAnim" not in flags:
            cells[key].append(h[0])
            crit[key][1] += 1
            if "CriticalHit" in flags:
                crit[key][0] += 1
            else:
                plain[key].append(h[0])
    for key in sorted(cells):
        v = cells[key]
        c = crit[key]
        pl = plain[key]
        print(f"{key[0]:<12} L{key[1]:<3} n={len(v):>3} min {min(v):.3f} mean {statistics.mean(v):.3f} max {max(v):.3f}   critical flag {c[0]}/{c[1]}   not critical: n={len(pl)} "
              + (f"min {min(pl):.3f} mean {statistics.mean(pl):.3f} max {max(pl):.3f}" if pl else ""))
    print("\nHIT ORDER (three zombies in a row at 0.8, 1.1, 1.4)")
    order = collections.defaultdict(lambda: [[], [], []])
    for r in swings(rows):
        if r["tag"].startswith("hitidx."):
            h = hit_dmgs(r)
            for i, d in enumerate(h[:3]):
                order[r["weapon"]][i].append(d)
    for w, lists in order.items():
        print(w, "  ".join(f"hit {i + 1}: n={len(v)} mean {ms(v)}" for i, v in enumerate(lists)))
    print("\nARM PAIN (bat, level 5)")
    pain = collections.defaultdict(list)
    for r in swings(rows):
        if r["tag"].startswith("pain."):
            h = hit_dmgs(r)
            shove = "ShoveAnim" in ((r.get("atHit") or {}).get("flags") or "")
            if h and not shove:
                pain[r["pain"]].append(h[0])
    for k in sorted(pain):
        print(f"additional pain {k:<3} n={len(pain[k]):>3} mean damage {ms(pain[k])}")
    for r in of(rows, "m1_pain"):
        print("  pain asked", r["asked"], "read", r["read"])


def ring(rows):
    print("RING: per distance and angle: S swing with a hit, s swing with no hit, V shove with a hit, v shove with no hit, . nothing started (placed distance/angle read back)")
    for tag in ("ring.bat", "ring.shove"):
        print(tag)
        cells = collections.defaultdict(list)
        for r in swings(rows):
            if r["tag"] == tag:
                cells[(r["dist"], r["ang"])].append(r)
        dists = sorted({k[0] for k in cells})
        angs = sorted({k[1] for k in cells})
        print("dist\\ang " + " ".join(f"{a:>6}" for a in angs))
        for d in dists:
            out = []
            for a in angs:
                code = ""
                for r in cells.get((d, a), []):
                    flags = (r.get("atHit") or {}).get("flags") or ""
                    started = "swing@" in (r.get("events") or "")
                    hit = bool(hit_dmgs(r)) or "hitzombie" in (r.get("events") or "")
                    if not started:
                        code += "."
                    elif "ShoveAnim" in flags or "StompAnim" in flags:
                        code += "V" if hit else "v"
                    else:
                        code += "S" if hit else "s"
                out.append(f"{code:>6}")
            print(f"{d:<8} " + " ".join(out))
    placed = [r["places"].split(";")[0].split(",") for r in swings(rows) if r["tag"].startswith("ring.")]
    if placed:
        print("placement check: mean real distance minus asked: ",
              ms([float(p[0]) - r["dist"] for p, r in zip(placed, [r for r in swings(rows) if r["tag"].startswith("ring.")])]))


def ringw(rows):
    print("REACH PER WEAPON (straight ahead): S swing with a hit, s swing with no hit, V shove with a hit, v shove with no hit, . nothing started")
    by = collections.defaultdict(lambda: collections.defaultdict(str))
    for r in swings(rows):
        if not r["tag"].startswith("ringw."):
            continue
        flags = (r.get("atHit") or {}).get("flags") or ""
        started = "swing@" in (r.get("events") or "")
        hit = bool(hit_dmgs(r)) or "hitzombie" in (r.get("events") or "")
        if not started:
            c = "."
        elif "ShoveAnim" in flags or "StompAnim" in flags:
            c = "V" if hit else "v"
        else:
            c = "S" if hit else "s"
        by[r["weapon"]][r["dist"]] += c
    dists = sorted({d for w in by.values() for d in w})
    print(f"{'weapon':<14}" + "".join(f"{d:>6}" for d in dists))
    for w, cells in by.items():
        print(f"{w:<14}" + "".join(f"{cells.get(d, ''):>6}" for d in dists))


def kind(rows):
    print("ATTACK KIND (the variable AttackType at the swing's collision moment; swings after the weapon broke and left the hands (variable Weapon empty) are counted apart)")
    by = collections.defaultdict(list)
    gone = collections.Counter()
    for r in swings(rows):
        if r["tag"].startswith("kind."):
            if ((r.get("atSwing") or {}).get("Weapon") or "") == "":
                gone[r["weapon"]] += 1
            else:
                by[r["weapon"]].append(r)
    for w, rs in by.items():
        c = collections.Counter(((r.get("atHit") or {}).get("AttackType") or "(empty)") for r in rs)
        crit = sum("CriticalHit" in ((r.get("atHit") or {}).get("flags") or "") for r in rs)
        n = len(rs)
        print(f"{w:<16} n={n:<4} " + "  ".join(f"{k} {v} ({100 * v / n:.1f}%)" for k, v in c.most_common()) + f"   critical {crit}   swings after the weapon left the hands: {gone[w]}")


def delays(rows):
    print("MELEE DELAY: per swing kind: the largest value read after the press, the update it fell to zero (counted from the click), the attack-end update")
    by = collections.defaultdict(list)
    for r in swings(rows):
        if r["tag"].startswith("delay.") or r["tag"].startswith("floor.") or r["tag"].startswith("dmg.") or r["tag"].startswith("kind."):
            flags = (r.get("atHit") or {}).get("flags") or (r.get("atSwing") or {}).get("flags") or ""
            k = r["tag"].split(".")[0] + "." + r["tag"].split(".")[1] + "/" + r.get("weapon", "?")
            by[(k, "crit" if "CriticalHit" in flags else "plain", "shove" if "ShoveAnim" in flags else ("stomp" if "StompAnim" in flags else ("floor" if "AimFloorAnim" in flags else "swing")))].append(r)
    print(f"{'tag':<34}{'crit':<6}{'node':<7}{'n':>4}  {'mdMax':<22} {'mdMaxAt':<14} {'mdZeroAt':<18} {'endedAt':<14}")
    for key in sorted(by):
        rs = by[key]
        f = lambda name: [r[name] for r in rs if isinstance(r.get(name), (int, float)) and r.get(name) is not None and r.get(name) >= 0]
        mx = collections.Counter(round(r["mdMax"], 2) for r in rs if isinstance(r.get("mdMax"), (int, float)))
        print(f"{key[0]:<34}{key[1]:<6}{key[2]:<7}{len(rs):>4}  {str(dict(mx)):<22} {ms(f('mdMaxAt')):<14} {ms(f('mdZeroAt')):<18} {ms(f('endedAt')):<14}")


def drops(rows):
    print("FALLS WITH ITEMS IN THE HANDS")
    for r in of(rows, "dp_fall"):
        print(f"h={r['h']:<4} kind {r['kind']} rep {r['rep']}  severity {r.get('severity')} impact {r.get('impact')} dhealth {r.get('dhealth')}  {r['handsBefore']} -> {r['handsAfter']}  changedAt {r.get('changedAt')}  events {r.get('events')}")
    print("\nVAULTS (outcome fall = a stumble)")
    trials = of(rows, "dp_trial")
    by = collections.defaultdict(list)
    for r in trials:
        by[(r["gait"], r["nimble"], r["outcome"])].append(r)
    for key in sorted(by, key=str):
        rs = by[key]
        dropped = [r for r in rs if r["handsBefore"] != r["handsAfter"]]
        print(f"gait {key[0]:<7} Nimble {key[1]}  outcome {str(key[2]):<8} trials {len(rs):>4}  hands changed {share(len(dropped), len(rs))}")
        kinds = collections.Counter((r["kind"], r["handsBefore"] != r["handsAfter"]) for r in rs)
        print("    per hands kind (kind, changed):", dict(sorted(kinds.items())))
        nodes = collections.Counter((r.get("changedState"), r.get("changedNode")) for r in dropped)
        if nodes:
            print("    where the hands changed (state, node):", dict(nodes))
        holes = collections.Counter(((r.get("holes1") or 0) - (r.get("holes0") or 0)) for r in rs)
        print("    holes gained in the worn clothing:", dict(sorted(holes.items())))
        hd = [r for r in rs if (r.get("holes1") or 0) > (r.get("holes0") or 0)]
        print("    stumbles with a hole that also dropped:", share(sum(r["handsBefore"] != r["handsAfter"] for r in hd), len(hd)))
    for r in of(rows, "dp_block_done"):
        print(r["label"], "trials", r["trials"], "stumbles", r["stumbles"])


def bag(rows):
    for ev in ("bag_trace_info", "bag_wear", "bag_menu"):
        for r in of(rows, ev):
            print(ev, {k: v for k, v in r.items() if k not in ("kind", "ms", "n", "ev")})
    getters = {r["tag"]: r for r in of(rows, "bag_getters")}
    keys = sorted({k for r in getters.values() for k in r if k not in ("kind", "ms", "n", "ev", "tag")})
    print("\nGETTERS (columns: case)")
    tags = list(getters)
    print(f"{'getter':<32}" + "".join(f"{t:<22}" for t in tags))
    for k in keys:
        print(f"{k:<32}" + "".join(f"{str(getters[t].get(k, '')):<22}" for t in tags))
    calls = {r["tag"]: r for r in of(rows, "bag_calls")}
    print("\nCALLS MADE BY THE MENU BUILDER (distinct, first-call order)")
    for t, r in calls.items():
        print(f"{t}: n={r['n']} distinct={r['distinct']}\n  {r['list']}")


PARTS = {"weather": weather, "ringw": ringw, "aimcal": aimcal, "gun": gun, "cursor": cursor, "gun1": gun1, "noise": noise, "lateral": lateral, "line": line, "options": options, "floor": floor, "melee": melee, "ring": ring, "kind": kind, "delays": delays, "drops": drops, "bag": bag}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("folder")
    ap.add_argument("--part", default="all")
    args = ap.parse_args()
    rows = load(args.folder)
    names = list(PARTS) if args.part == "all" else [args.part]
    for n in names:
        print(f"\n===== {n} =====")
        PARTS[n](rows)
    for r in of(rows, "suite_part"):
        print("suite_part", r["name"], r["state"], "update", r["n"])


if __name__ == "__main__":
    sys.exit(main())
