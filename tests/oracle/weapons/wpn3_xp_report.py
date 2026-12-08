#!/usr/bin/env python3
"""Report of WPN-PROBE-XP-1 and WPN-PROBE-MELEE-2b (tests/oracle/weapons/wpn3_xp_suite.lua through melee_runs.lua; spec/sim/weapon-melee.md WM16, WM18, WM19, WM1).
Reads a run folder's mod_output.jsonl (client_motion.py) and prints the tables of one part.

    python3 tests/oracle/weapons/wpn3_xp_report.py RUN_FOLDER [--part xp|shove|stomp|multi|end|level|kill|kind2b|all]

xp:     per weapon: swings, hits, the experience gained per skill (the sum of the before/after reads and the sum of the AddXP events), the sum of min(0.9 D, 3) over the
        experience events and the ratio of the category perk's gain to it (the boost), the mean D, the Fitness awards against the endurance read in the event, the Strength per hit.
shove / stomp: the same for the shove key at a standing and at a lying zombie.   multi: two and three zombies in reach, option MultiHitZombies on and off.
end:    the Fitness award against the endurance read in the event.   level: LevelPerk and AddXP for a hit that crosses a level.
kill:   the order and the update of the events of a killing hit, the zombie's inventory at its death.   kind2b: the AttackType shares of 300 knife swings.
Standard library only.
"""
import argparse
import collections
import json
import math
import statistics
import sys
from pathlib import Path

PERKS = ["Blunt", "Axe", "LongBlade", "SmallBlade", "SmallBlunt", "Spear", "Strength", "Fitness"]
CATEGORY = {"bat": "Blunt", "axe": "Axe", "machete": "LongBlade", "knife": "SmallBlade", "hammer": "SmallBlunt", "spear": "Spear", "plank": "Blunt"}
MOST_RAW = 3.0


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


def swings(rows, prefix):
    return [r for r in rows if r.get("ev") == "m1_swing" and r.get("tag", "").startswith(prefix)]


def parse_events(text):
    """'name@update:arg:arg ...' -> list of (name, update, [args])."""
    out = []
    for tok in (text or "").split():
        head, _, rest = tok.partition("@")
        upd, _, args = rest.partition(":")
        try:
            u = int(upd)
        except ValueError:
            u = -1
        out.append((head, u, args.split(":") if args else []))
    return out


def parse_xp(text):
    out = {}
    for part in (text or "").split(","):
        name, _, v = part.partition("=")
        lv, _, xp = v.partition(":")
        try:
            out[name] = (int(lv), float(xp))
        except ValueError:
            pass
    return out


def kv(args):
    d = {}
    for a in args:
        k, _, v = a.partition("=")
        if _:
            d[k] = v
    return d


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return None


def gained(r, perk):
    a, b = parse_xp(r.get("xp0")), parse_xp(r.get("xp1"))
    if perk in a and perk in b:
        return b[perk][1] - a[perk][1]
    return None


def hit_events(r):
    out = []
    for name, u, args in parse_events(r.get("events")):
        if name == "hitxp":
            d = kv(args)
            out.append({"weapon": args[0] if args else "?", "D": num(d.get("D")), "n": num(d.get("n")), "last": num(d.get("last")), "end": num(d.get("end")), "floor": d.get("floor"), "u": u})
    return out


def addxp(r):
    out = collections.defaultdict(list)
    for name, u, args in parse_events(r.get("events")):
        if name == "addxp" and len(args) >= 2:
            out[args[0]].append(num(args[1]))
    return out


def mean(v):
    return sum(v) / len(v) if v else float("nan")


def sd(v):
    return statistics.pstdev(v) if len(v) > 1 else 0.0


def wilson(k, n, z=1.96):
    if n == 0:
        return (0.0, 0.0)
    p = k / n
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return (max(0.0, c - h), min(1.0, c + h))


def part_xp(rows, prefix="xp.", title="XP PER WEAPON"):
    print(title)
    by = collections.defaultdict(list)
    for r in swings(rows, prefix):
        by[r.get("weapon", r["tag"])].append(r)
    print(f"{'weapon':<9}{'swings':>6}{'hits':>5}{'broke':>6}  {'meanD':>6}{'sd':>6}  {'sum min(.9D,3)':>14}  {'cat perk gain':>13}{'ratio':>7}  {'AddXP cat sum':>13}  {'Str/hit':>8}{'Fit hits':>9}{'Fit gain':>9}  others moved")
    for w, rs in by.items():
        hits = [h for r in rs for h in hit_events(r)]
        ds = [h["D"] for h in hits if h["D"] is not None]
        raw = sum(min(0.9 * d, MOST_RAW) for d in ds)
        cat = CATEGORY.get(w)
        g = {p: sum(gained(r, p) or 0 for r in rs) for p in PERKS}
        a = collections.defaultdict(float)
        for r in rs:
            for p, vs in addxp(r).items():
                a[p] += sum(v for v in vs if v is not None)
        fit_hits = sum(1 for h in hits if h["end"] is not None and h["end"] > 0.5)
        broke = sum(1 for r in rs if (r.get("held") in ("nil", "", None)) and w not in ("bare",))
        ratio = (g[cat] / raw) if cat and raw else float("nan")
        str_hit = g["Strength"] / len(hits) if hits else float("nan")
        others = [p for p in PERKS if p not in (cat, "Strength", "Fitness") and abs(g[p]) > 1e-9]
        print(f"{w:<9}{len(rs):>6}{len(hits):>5}{broke:>6}  {mean(ds):6.3f}{sd(ds):6.3f}  {raw:14.4f}  {g.get(cat, float('nan')):13.4f}{ratio:7.3f}  {a.get(cat, float('nan')):13.4f}  {str_hit:8.3f}{fit_hits:9}{g['Fitness']:9.3f}  {others}")
    print()
    print("EVENT SEQUENCE PER SWING (names in order, AddXP and LevelPerk counted)")
    seq = collections.Counter()
    for r in swings(rows, prefix):
        names = [n for n, u, a in parse_events(r.get("events")) if n not in ("swing", "hitpoint", "finished") and not (n == "getdamage" and a[-1:] == ["player"])]
        seq[(r.get("weapon"), " ".join(names))] += 1
    for (w, s), c in sorted(seq.items(), key=lambda x: (str(x[0][0]), -x[1])):
        print(f"{str(w):<9}{c:>4}  {s}")
    print()
    print("WEAPON OF THE EXPERIENCE EVENT, DAMAGE D, ENDURANCE READ")
    wt = collections.defaultdict(list)
    for r in swings(rows, prefix):
        for h in hit_events(r):
            wt[(r.get("weapon"), h["weapon"])].append(h)
    for (w, t), hs in wt.items():
        ds = [h["D"] for h in hs if h["D"] is not None]
        es = [h["end"] for h in hs if h["end"] is not None]
        print(f"{str(w):<9} event weapon {t:<12} n {len(hs):<3} D {min(ds):.3f} to {max(ds):.3f}  endurance {min(es):.3f} to {max(es):.3f}  count {sorted(set(h['n'] for h in hs))} last {sorted(set(h['last'] for h in hs))} floor {sorted(set(h['floor'] for h in hs))}")
    print()
    print("AddXP EVENTS (perk: count, mean amount) PER WEAPON")
    for w, rs in by.items():
        agg = collections.defaultdict(list)
        for r in rs:
            for p, vs in addxp(r).items():
                agg[p].extend(v for v in vs if v is not None)
        print(f"{w:<9}" + "  ".join(f"{p} {len(v)}x{mean(v):.4f}" for p, v in agg.items()))


def part_end(rows):
    print("FITNESS AWARD AGAINST THE ENDURANCE READ IN THE EVENT (bat; each row one swing)")
    pts = []
    for r in swings(rows, "xpend."):
        for h in hit_events(r):
            fit = addxp(r).get("Fitness", [])
            pts.append((r.get("end0"), h["end"], len(fit), sum(v for v in fit if v)))
    for s, e, n, a in sorted(pts, key=lambda x: (x[1] if x[1] is not None else -1)):
        print(f"set {s}  event read {e}  Fitness AddXP events {n}  amount {a:.4f}")
    awarded = [e for s, e, n, a in pts if n and e is not None]
    refused = [e for s, e, n, a in pts if not n and e is not None]
    if awarded and refused:
        print(f"lowest read with an award {min(awarded):.4f}; highest read with no award {max(refused):.4f}")


def part_level(rows):
    print("LEVEL CROSSING (Blunt set 0.1 raw below the first level, one bat hit)")
    for r in swings(rows, "xplevel."):
        print(f"rep {r.get('rep')} threshold {r.get('threshold')}  before {r.get('xp0')}")
        print(f"   after {r.get('xp1')}")
        print("   events " + " ".join(f"{n}@{u}:{':'.join(a)}" for n, u, a in parse_events(r.get('events')) if n in ("hitxp", "addxp", "levelperk")))


def part_kill(rows):
    print("KILLING HIT (zombie health 0.05)")
    for r in swings(rows, "xpkill."):
        evs = parse_events(r.get("events"))
        print(f"rep {r.get('rep')} lost {r.get('lost')}  hits {r.get('hits')}")
        print("   " + " ".join(f"{n}@{u}" + (":" + ":".join(a) if a else "") for n, u, a in evs))
        print(f"   gained Strength {gained(r, 'Strength')} Blunt {gained(r, 'Blunt')} Fitness {gained(r, 'Fitness')}")


def part_multi(rows):
    print("TWO AND THREE ZOMBIES IN REACH")
    by = collections.defaultdict(list)
    for r in swings(rows, "xpmulti."):
        by[r["tag"]].append(r)
    for t, rs in by.items():
        evn = collections.Counter(len(hit_events(r)) for r in rs)
        lasts = collections.Counter(tuple(h["last"] for h in hit_events(r)) for r in rs)
        st = [gained(r, "Strength") for r in rs]
        print(f"{t:<22} swings {len(rs)}  events per swing {dict(evn)}  last hit counts {dict(lasts)}  Strength per swing {sorted(set(round(x, 3) for x in st if x is not None))}")
        seq = collections.Counter(" ".join(n for n, u, a in parse_events(r.get("events")) if n not in ("swing", "hitpoint", "finished", "addxp", "levelperk") and not (n == "getdamage" and a[-1:] == ["player"])) for r in rs)
        for s, c in seq.most_common(3):
            print(f"   {c:>3}  {s}")


def part_kind2b(rows):
    rs = swings(rows, "kind2b.")
    print(f"ATTACK KIND OF THE KNIFE ({len(rs)} swings; the variable AttackType at the collision moment; swings after the weapon left the hands are counted apart)")
    gone = [r for r in rs if ((r.get("atSwing") or {}).get("Weapon") or "") == ""]
    ok = [r for r in rs if r not in gone]
    c = collections.Counter(((r.get("atHit") or {}).get("AttackType") or "(empty)") for r in ok)
    n = len(ok)
    for k, v in c.most_common():
        lo, hi = wilson(v, n)
        print(f"{k:<12}{v:>5}  {100 * v / n:5.1f}%  [{100 * lo:4.1f}, {100 * hi:5.1f}]")
    crit = sum("CriticalHit" in ((r.get("atHit") or {}).get("flags") or "") for r in ok)
    hit = sum(1 for r in ok if r.get("hits"))
    print(f"n {n}  after the weapon left the hands {len(gone)}  critical {crit}  hit {hit}")
    if n:
        exp = {"default": 0.5, "overhead": 0.25, "uppercut": 0.25}
        chi = sum((c.get(k, 0) - n * p) ** 2 / (n * p) for k, p in exp.items())
        print(f"chi-square against 50/25/25 (2 df, 5.99 at p 0.05, 9.21 at 0.01): {chi:.2f}")
        for k, p in exp.items():
            print(f"   {k}: {100 * p:.0f} +- {1.96 * 100 * math.sqrt(p * (1 - p) / n):.1f} percent (95 percent at n {n}), got {100 * c.get(k, 0) / n:.1f}")
        thirds = [ok[i * n // 3:(i + 1) * n // 3] for i in range(3)]
        for i, t in enumerate(thirds):
            cc = collections.Counter(((r.get("atHit") or {}).get("AttackType") or "(empty)") for r in t)
            print(f"   third {i + 1} ({len(t)}): " + " ".join(f"{k} {v}" for k, v in cc.most_common()))
    conds = [r.get("cond") for r in rs if isinstance(r.get("cond"), (int, float))]
    if conds:
        print(f"condition read after the swing: min {min(conds)} max {max(conds)}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--part", default="all")
    a = ap.parse_args()
    rows = load(a.run)
    for r in rows:
        if r.get("ev") in ("m1_perk", "m1_option", "m1_skills") and a.part in ("all", "info"):
            print({k: v for k, v in r.items() if k not in ("ev",)})
    parts = {
        "xp": lambda: part_xp(rows),
        "shove": lambda: part_xp(rows, "xpshove.", "SHOVE AT A STANDING ZOMBIE"),
        "stomp": lambda: part_xp(rows, "xpstomp.", "STOMP AT A CRAWLER"),
        "multi": lambda: part_multi(rows),
        "end": lambda: part_end(rows),
        "level": lambda: part_level(rows),
        "kill": lambda: part_kill(rows),
        "kind2b": lambda: part_kind2b(rows),
    }
    for name, f in parts.items():
        if a.part in ("all", name):
            print(f"===== {name} =====")
            f()
            print()


if __name__ == "__main__":
    main()
