#!/usr/bin/env python3
"""Report of the shove, stomp, knife close-kill and shove-cell runs of WPN-PROBE-SHOVE-1 (tests/oracle/weapons/shove_runs.lua).

    python3 tests/oracle/weapons/wpn4_shove_report.py RUN [--part shove|model|multi|stomp|stompreach|knife|geom|edge|look|all] [--ours]

RUN is a run folder of .local/motion/ (or .local/golden/wpn_probes4/) or a path to a mod_output.jsonl (a partial run: the scratch
`Lua/pzr_motion_out.txt` works too). Standard library only. Every figure is a mean with its standard deviation, a rate with its Wilson 95 percent interval, or a count.
`--ours` adds the column of ours for the shove cells: the rule of `hit_list.rs` (a target is in reach when its centre is nearer than 1.1 + 0.24 tiles and the better of the
cosines of its two body points is at least the bare hands' MinAngle 0.5, no farther than 3 tiles; no lying one), checked against the test `shove_cells.rs`.
An RUN of ours (the probe `ours_shove_probe` of `pz-animation`, `PZR_OURS_PROBE_DIR=DIR cargo test -p pz-animation --test ours_shove_probe`) is read like the stock's.
"""
import json
import math
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path


def rows_of(path):
    p = Path(path)
    if p.is_dir():
        p = p / "mod_output.jsonl"
    out = []
    for line in p.read_text().splitlines():
        if '"s4_' not in line and '"suite_part"' not in line:
            continue
        try:
            out.append(json.loads(line))
        except ValueError:
            pass
    return out


def mean(xs):
    return sum(xs) / len(xs) if xs else float("nan")


def sd(xs):
    if len(xs) < 2:
        return float("nan")
    m = mean(xs)
    return math.sqrt(sum((x - m) ** 2 for x in xs) / (len(xs) - 1))


def wilson(k, n, z=1.96):
    if n == 0:
        return (float("nan"), float("nan"))
    p = k / n
    d = 1 + z * z / n
    c = p + z * z / (2 * n)
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return ((c - h) / d, (c + h) / d)


def rate(k, n):
    lo, hi = wilson(k, n)
    return f"{k}/{n} = {100 * k / n:.1f}% (95% {100 * lo:.1f}-{100 * hi:.1f})" if n else "0/0"


def stat(xs):
    if not xs:
        return "n=0"
    return f"n={len(xs)} mean {mean(xs):.4f} sd {sd(xs):.4f} min {min(xs):.4f} max {max(xs):.4f}"


def events_of(r):
    """The events of a shot as (name, update, [arguments])."""
    out = []
    for token in (r.get("events") or "").split(" "):
        m = re.match(r"([a-z]+)@(-?\d+)(.*)", token)
        if m:
            out.append((m.group(1), int(m.group(2)), m.group(3).lstrip(":").split(":") if m.group(3) else []))
    return out


def damages(r):
    return [float(h) for h in (r.get("hits") or "").split(",") if h]


def parts(r):
    return [e[2][0] for e in events_of(r) if e[0] == "hitzombie" and e[2]]


def weapons(r):
    return [e[2][1] for e in events_of(r) if e[0] == "hitzombie" and len(e[2]) > 1]


def transitions(r):
    out = []
    for token in (r.get("trans") or "").split(" "):
        if not token:
            continue
        u, _, key = token.partition(":")
        out.append((int(u), key))
    return out


def checks(r):
    out = {}
    for token in (r.get("checks") or "").split(";"):
        f = token.split(":")
        if len(f) == 4:
            out[int(f[0])] = (float(f[1]), float(f[2]), int(f[3]))
    return out


def fell(r):
    """The update (counted from the press) the zombie was first on the floor, or None."""
    for u, key in transitions(r):
        if key.split("/")[-1].startswith("F"):
            return u
    return None


def knocked(r):
    """The zombie was knocked down (the K flag or the knocked-down animation) at any time."""
    return any(key.split("/")[-1].endswith("K") or "knockeddown" in key for _, key in transitions(r))


def stagger_end(r):
    """Updates from the collision moment to the first state after the stagger that is neither stagger nor knocked down nor falling; None when it never ended in the watch."""
    hit = r.get("hitRel")
    if hit is None:
        return None
    seen = False
    for u, key in transitions(r):
        if u < hit:
            continue
        st = key.split("/")
        flags = st[-1]
        busy = "S" in flags[1:2] or "K" in flags[2:3] or flags[0] == "F" or "stagger" in st[1] or "Stagger" in st[0]
        if busy:
            seen = True
        elif seen:
            return u - hit
    return None


def endu_cost(r):
    """The endurance before the collision moment to the update after, from the rows of `endu` (offsets -1 to 3)."""
    d = {}
    for token in (r.get("endu") or "").split(" "):
        if ":" in token:
            k, v = token.split(":")
            d[int(k)] = float(v)
    return d


def noises(r):
    return [tuple(t.split(":")[1].split("/")) for t in (r.get("snd") or "").split(" ") if ":" in t]


def hit(r):
    return r.get("nhit", 0) > 0


def ours_shove_damage(strength):
    """Ours (D1580): the bare hands' script range 0.2 to 0.4 drawn uniformly, times the hitting modifier 0.75 + 0.05 per Strength level, doubled for the first target
    (`swing_roll.rs`, `roll_damage`; no panic, stress, arm pain or tiredness)."""
    modifier = 0.75 + 0.05 * strength
    return 0.2 * modifier * 2, 0.4 * modifier * 2


def part_shove(shots, ours=False):
    print("== SHOVE: a standing zombie 0.8 tiles ahead, the real shove key, panic, stress, arm pain 0, skill 0 ==")
    cells = defaultdict(list)
    for r in shots:
        if r["tag"].startswith("shove.") and "grip" in r:
            cells[(r["grip"], r.get("strength"), r.get("face"))].append(r)
    for key in sorted(cells, key=lambda k: (k[0], k[1] if k[1] is not None else -1, k[2])):
        rs = cells[key]
        hits = [r for r in rs if hit(r)]
        d = [damages(r)[0] for r in hits]
        kd = [r for r in hits if knocked(r)]
        falls = [fell(r) - r["hitRel"] for r in kd if fell(r) is not None and r.get("hitRel") is not None]
        ends = [stagger_end(r) for r in hits if not knocked(r) and stagger_end(r) is not None]
        h = [r["hf"] - r["h0"] for r in hits if r.get("hf") is not None and r.get("h0") is not None]
        pushes = defaultdict(list)
        for r in hits:
            for k, v in checks(r).items():
                pushes[k].append(v[0])
        w = Counter(w for r in hits for w in weapons(r))
        print(f"grip {key[0]:4} Strength {key[1]:>2} zombie {key[2]:6}: hit {rate(len(hits), len(rs))}; knocked down {rate(len(kd), len(hits))}")
        print(f"     damage {stat(d)}; weapon {dict(w)}; health change {stat(h)}")
        if ours and key[1] is not None:
            lo, hi = ours_shove_damage(key[1])
            print(f"     ours: damage uniform {lo:.3f} to {hi:.3f} (mean {(lo + hi) / 2:.3f}); never knocked down; health change 0")
        if falls:
            print(f"     fall: on the floor {stat([float(x) for x in falls])} updates after the collision moment")
        if ends:
            print(f"     stagger (not knocked down): {stat([float(x) for x in ends])} updates")
        print("     push along the aim line at +1,+5,+10,+20,+40,+80: " + ", ".join(f"{k}:{mean(pushes[k]):.3f}" for k in sorted(pushes) if k in (1, 5, 10, 20, 40, 80)))
        e = [(endu_cost(r)) for r in hits]
        cost = [1.0 - d_[1] for d_ in e if 1 in d_]
        print(f"     endurance 1.0 minus the value one update after the collision moment {stat(cost)}")
        ns = Counter(n for r in hits for n in noises(r))
        print(f"     noises (radius/volume) per shove: " + ", ".join(f"{a}/{b}x{c / len(hits):.2f}" for (a, b), c in sorted(ns.items())) if hits else "     noises: none")
        pc = Counter(p for r in hits for p in parts(r))
        print(f"     part {dict(pc)}")
    # knock-down against the damage number: the model
    print("-- knock-down against the damage argument (all grips, faces and levels) --")
    bins = defaultdict(lambda: [0, 0])
    for r in shots:
        if r["tag"].startswith("shove.") and hit(r):
            b = round(math.floor(damages(r)[0] / 0.1) * 0.1, 1)
            bins[b][1] += 1
            bins[b][0] += 1 if knocked(r) else 0
    for b in sorted(bins):
        print(f"   D {b:.1f} to {b + 0.1:.1f}: knocked down {rate(*bins[b])}")


def part_multi(shots):
    print("== SHOVE AT THREE ZOMBIES (0.8 ahead, 0.9 at +-15 degrees), sandbox option MultiHitZombies on and off ==")
    cells = defaultdict(list)
    for r in shots:
        if r["tag"].startswith("shovemulti"):
            cells[(r["grip"], r.get("multi"))].append(r)
    for (grip, multi), rs in sorted(cells.items(), key=lambda kv: (str(kv[0][1]), kv[0][0])):
        c = Counter(r["nhit"] for r in rs)
        print(f"grip {grip:4} MultiHitZombies {multi}: {len(rs)} shoves; number of hit events {dict(sorted(c.items()))}")
        d = defaultdict(list)
        for r in rs:
            for i, x in enumerate(damages(r)):
                d[i].append(x)
        for i in sorted(d):
            print(f"     damage of hit {i + 1}: {stat(d[i])}")
        print(f"     places of the first shove (distance,angle,floor of each zombie): {rs[0]['places']}")


def part_model(shots):
    print("== SHOVE MODEL: the damage number and the knock-down, fitted on the odd repetitions and held out on the even ones ==")
    hits = [r for r in shots if r["tag"].startswith("shove.") and hit(r) and r.get("rep") is not None]
    if not hits:
        print("   no rows")
        return
    # the damage number: means by Strength, facing and grip
    print("-- the damage number: mean by Strength (all grips and faces), by face (Strength 5), by grip (Strength 5) --")
    for st in sorted({r["strength"] for r in hits}):
        xs = [damages(r)[0] for r in hits if r["strength"] == st]
        print(f"   Strength {st:2}: {stat(xs)}")
    for face in ("toward", "side", "away"):
        xs = [damages(r)[0] for r in hits if r["strength"] == 5 and r["face"] == face]
        print(f"   face {face:6} (Strength 5): {stat(xs)}")
    for grip in ("bare", "bat"):
        xs = [damages(r)[0] for r in hits if r["strength"] == 5 and r["grip"] == grip]
        print(f"   grip {grip:4} (Strength 5): {stat(xs)}")
    # knock-down by Strength, part, face, grip
    def kd(r):
        return 1 if knocked(r) else 0
    for name, key in (("Strength", lambda r: r["strength"]), ("part", lambda r: parts(r)[0]), ("face", lambda r: r["face"]), ("grip", lambda r: r["grip"])):
        print(f"-- knocked down by {name} --")
        groups = defaultdict(list)
        for r in hits:
            groups[key(r)].append(kd(r))
        for k in sorted(groups):
            print(f"   {k!s:12}: {rate(sum(groups[k]), len(groups[k]))}")
    print("-- knocked down by Strength and part --")
    groups = defaultdict(list)
    for r in hits:
        groups[(r["strength"], parts(r)[0])].append(kd(r))
    for k in sorted(groups):
        print(f"   Strength {k[0]:2} {k[1]:12}: {rate(sum(groups[k]), len(groups[k]))}")
    # hold-out: the rate of each (Strength, part) cell from the odd repetitions against the even ones
    train = defaultdict(lambda: [0, 0])
    test = defaultdict(lambda: [0, 0])
    for r in hits:
        cell = (r["strength"], parts(r)[0])
        (train if r["rep"] % 2 == 1 else test)[cell][0] += kd(r)
        (train if r["rep"] % 2 == 1 else test)[cell][1] += 1
    chi, df = 0.0, 0
    for cell, (k, n) in test.items():
        if cell in train and train[cell][1] > 0 and n > 0:
            pr = (train[cell][0] + 0.5) / (train[cell][1] + 1.0)
            e = n * pr
            chi += (k - e) ** 2 / (n * pr * (1 - pr))
            df += 1
    print(f"-- hold-out: the rate of each (Strength, part) cell from the odd repetitions, tested on the even ones: chi-square {chi:.1f} over {df} cells (5 percent point about {df + 1.645 * math.sqrt(2 * df):.1f}) --")
    # the combat speed variable at the swing against the knock-down
    kdcs = [r["atSwing"]["CombatSpeed"] for r in hits if kd(r) and r.get("atSwing")]
    nkcs = [r["atSwing"]["CombatSpeed"] for r in hits if not kd(r) and r.get("atSwing")]
    if kdcs and nkcs:
        print(f"-- the variable CombatSpeed at the swing event: knocked down min {min(kdcs):.4f} max {max(kdcs):.4f}; not knocked down min {min(nkcs):.4f} max {max(nkcs):.4f} --")
    print("-- the critical roll of a shove: knocked down equals the flag CriticalHit at the swing; chance of movement-combat C3's source-only line --")
    both = Counter()
    chi2, cells_n = 0.0, 0
    cells = defaultdict(list)
    for r in hits:
        flag = "CriticalHit" in ((r.get("atSwing") or {}).get("flags") or "")
        both[(flag, bool(kd(r)))] += 1
        cells[(r["strength"], r["grip"], r["face"])].append(1 if flag else 0)
    print(f"   flag CriticalHit at the swing and knocked down: {dict(both)}")
    for k in sorted(cells):
        n, c = len(cells[k]), sum(cells[k])
        behind = k[2] == "away" and k[1] == "bare"
        pb = (35 + 2 * k[0] + (30 if behind else 0)) / 100
        pa = (35 + 2 * k[0] + (30 if behind else 5)) / 100
        lo, hi = wilson(c, n)
        zb = (c - n * pb) / math.sqrt(n * pb * (1 - pb))
        print(f"   Strength {k[0]:2} grip {k[1]:4} zombie {k[2]:6}: critical {c}/{n} = {100 * c / n:.1f}% (95% {100 * lo:.1f}-{100 * hi:.1f}); model B {100 * pb:.0f}% z {zb:+.2f}; model A {100 * pa:.0f}%")
    for name, extra in (("A: 35 + 2 Strength + 5, +30 instead of the 5 behind a zombie with no target with the hands empty", 5), ("B: 35 + 2 Strength, +30 behind a zombie with no target with the hands empty, nothing else", 0)):
        chi = 0.0
        for k in sorted(cells):
            n, c = len(cells[k]), sum(cells[k])
            pr = (35 + 2 * k[0] + (30 if (k[2] == "away" and k[1] == "bare") else extra)) / 100
            chi += (c - n * pr) ** 2 / (n * pr * (1 - pr))
        print(f"   model {name}: chi-square {chi:.1f} over {len(cells)} cells (5 percent point {len(cells) + 1.645 * math.sqrt(2 * len(cells)):.1f})")
    print("-- the damage number of a critical and a plain shove (does the critical change it?) --")
    for flag in (True, False):
        xs = [damages(r)[0] for r in hits if ("CriticalHit" in ((r.get("atSwing") or {}).get("flags") or "")) == flag]
        print(f"   critical {flag!s:5}: {stat(xs)}")
    print("-- the damage number by Strength: ratio of the mean to the Strength 5 mean (ours: 0.75, 1.00, 1.25) --")
    m5 = mean([damages(r)[0] for r in hits if r["strength"] == 5]) if any(r["strength"] == 5 for r in hits) else float("nan")
    for st in sorted({r["strength"] for r in hits}):
        print(f"   Strength {st:2}: {mean([damages(r)[0] for r in hits if r['strength'] == st]) / m5:.3f}")
    xs = sorted(damages(r)[0] for r in hits if r["strength"] == 5)
    if xs:
        print("   Strength 5 quantiles 0, 5, 25, 50, 75, 95, 100 percent: " + ", ".join(f"{xs[min(len(xs) - 1, int(q * len(xs)))]:.3f}" for q in (0, 0.05, 0.25, 0.5, 0.75, 0.95, 1.0)))
    print("-- the damage number divided by the Strength modifier 0.75 + 0.05 per level (X): the share below 0.4 and the two ranges --")
    for st in sorted({r["strength"] for r in hits}):
        xs = [damages(r)[0] / (0.75 + 0.05 * st) for r in hits if r["strength"] == st]
        low = [x for x in xs if x < 0.4]
        high = [x for x in xs if x >= 0.4]
        print(f"   Strength {st:2}: below 0.4 {rate(len(low), len(xs))} range {min(low):.3f} to {max(low):.3f}; from 0.4 range {min(high):.3f} to {max(high):.3f} mean {mean(high):.3f}")
    low_by = {}
    for name, key in (("face", lambda r: r["face"]), ("grip", lambda r: r["grip"]), ("critical", lambda r: "CriticalHit" in ((r.get("atSwing") or {}).get("flags") or "")), ("part", lambda r: parts(r)[0])):
        g = defaultdict(list)
        for r in hits:
            g[key(r)].append(1 if damages(r)[0] / (0.75 + 0.05 * r["strength"]) < 0.4 else 0)
        low_by[name] = {k: f"{sum(v)}/{len(v)}" for k, v in sorted(g.items(), key=lambda kv: str(kv[0]))}
    print(f"   share of X below 0.4 by {low_by}")
    print("-- the endurance one update after the collision moment against the damage number: 1.0 minus the value = a + b x min(D / 0.4, 1) --")
    pts = [(min(damages(r)[0] / 0.4, 1.0), 1.0 - endu_cost(r)[1]) for r in hits if 1 in endu_cost(r)]
    if pts:
        mx, my = mean([p[0] for p in pts]), mean([p[1] for p in pts])
        b = sum((x - mx) * (y - my) for x, y in pts) / sum((x - mx) ** 2 for x, _ in pts)
        a = my - b * mx
        resid = math.sqrt(sum((y - a - b * x) ** 2 for x, y in pts) / len(pts))
        print(f"   a {a:.5f} b {b:.5f} residual sd {resid:.5f} over {len(pts)} shoves; a plain shove at the top of the range pays {a + b:.5f}")
    # stagger length
    ends = [stagger_end(r) for r in hits if not kd(r) and stagger_end(r) is not None]
    print(f"-- stagger length of a shove that does not knock down (updates from the collision moment to the first idle state): {stat([float(x) for x in ends])} --")
    falls = [fell(r) - r["hitRel"] for r in hits if kd(r) and fell(r) is not None and r.get("hitRel") is not None]
    print(f"-- a knocked-down zombie is on the floor {stat([float(x) for x in falls])} updates after the collision moment --")
    print("-- the noises of a shove (radius/volume lists, per shove) --")
    ns = Counter(tuple(n) for r in hits for n in [sorted(noises(r))])
    for k, v in ns.most_common(8):
        print(f"   {list(k)}: {v}")
    print("-- first-noise 8/8 then a second 10/10 or 16/16 by Strength --")
    for st in sorted({r["strength"] for r in hits}):
        sub = [r for r in hits if r["strength"] == st]
        c10 = sum(1 for r in sub if ("10.00", "10.00") in noises(r))
        c16 = sum(1 for r in sub if ("16.00", "16.00") in noises(r))
        print(f"   Strength {st:2}: 10/10 {rate(c10, len(sub))}; 16/16 {rate(c16, len(sub))}")


def part_stompreach(shots):
    print("== STOMP REACH: a crawler at 0.3 to 1.4 tiles lying toward, away from and across the player, Strength 5, shod (the bone is told by the size of D: the number is 3.57 to 4.2, times 3 for the head, 0.05 for the legs; clothes lower it) ==")
    cells = defaultdict(list)
    for r in shots:
        if r.get("ev") == "s4_shot" and r["tag"] == "stompreach":
            cells[(r["face"], r["dist"])].append(r)
    for key in sorted(cells):
        rs = cells[key]
        hits = [r for r in rs if hit(r)]
        flags = Counter(("stomp" if "StompAnim" in ((r.get("atHit") or {}).get("flags") or "") else "shove" if "ShoveAnim" in ((r.get("atHit") or {}).get("flags") or "") else "none") for r in rs)
        d = [damages(r)[0] for r in hits]
        ratio = [(r["h0"] - r["hf"]) / damages(r)[0] for r in hits if damages(r)[0] > 0]
        pc = Counter(p for r in hits for p in parts(r))
        places = mean([float(r["places"].split(",")[0]) for r in rs])
        bone = Counter("head x3" if x > 6.0 else "legs x0.05" if x < 0.6 else "spine x1" for x in d)
        print(f"crawler {key[0]:6} asked {key[1]:.2f} (read {places:.3f}): hit {len(hits)}/{len(rs)}; kind {dict(flags)}; damage {stat(d)}; bone by the size of D {dict(bone)}; health lost over damage {stat(ratio)}; part {dict(pc)}")


def foot_state(text, name):
    """Parse a foot read: `Foot_R=pain0.21,add0.00,hp100.00,flags;Foot_L=...`."""
    out = {"pain": float("nan"), "add": 0.0, "hp": 100.0, "flags": "", "wound": False}
    for part in (text or "").split(";"):
        if part.startswith(name + "="):
            f = part.split("=", 1)[1].split(",")
            out["pain"] = float(f[0].replace("pain", ""))
            out["add"] = float(f[1].replace("add", ""))
            out["hp"] = float(f[2].replace("hp", ""))
            out["flags"] = f[3] if len(f) > 3 else ""
            out["wound"] = out["add"] > 0 or out["hp"] < 100.0 or bool(out["flags"])
    return out


def part_stomp(shots):
    print("== STOMP: a crawler 0.5 tiles ahead, the real shove key ==")
    cells = defaultdict(list)
    for r in shots:
        if r.get("ev") == "s4_shot" and r["tag"].startswith("stomp."):
            cells[(r["shoes"], r.get("strength"))].append(r)
    for key in sorted(cells, key=lambda k: (k[0], k[1])):
        rs = cells[key]
        hits = [r for r in rs if hit(r)]
        d = [damages(r)[0] for r in hits]
        lost = [r["h0"] - r["hf"] for r in hits]
        print(f"shoes {key[0]:4} Strength {key[1]:>2}: hit {rate(len(hits), len(rs))}; damage argument {stat(d)}; health lost {stat(lost)}")
        pc = Counter(p for r in hits for p in parts(r))
        print(f"     part {dict(pc)}; weapon {dict(Counter(w for r in hits for w in weapons(r)))}")
        cost = [endu_cost(r) for r in hits]
        print(f"     endurance 1.0 minus the value one update after the collision moment {stat([1.0 - c[1] for c in cost if 1 in c])}")
        ns = Counter(n for r in hits for n in noises(r))
        print("     noises per stomp: " + ", ".join(f"{a}/{b}x{c / len(hits):.2f}" for (a, b), c in sorted(ns.items())) if hits else "")
        wounded = [r for r in hits if foot_state(r.get("foot1"), "Foot_R")["wound"]]
        pains = [foot_state(r.get("foot1"), "Foot_R")["pain"] for r in hits]
        lefts = [r for r in hits if foot_state(r.get("foot1"), "Foot_L")["wound"]]
        print(f"     right foot wounded (added pain above 0, health below 100 or a wound flag): {rate(len(wounded), len(hits))}; left foot (control) {rate(len(lefts), len(hits))}; right foot pain read after, plain stomps {stat([p for p, r in zip(pains, hits) if not foot_state(r.get('foot1'), 'Foot_R')['wound']])}")
        if wounded:
            adds = [foot_state(r["foot1"], "Foot_R")["add"] for r in wounded]
            hps = [100.0 - foot_state(r["foot1"], "Foot_R")["hp"] for r in wounded]
            flags = Counter(foot_state(r["foot1"], "Foot_R")["flags"] for r in wounded)
            print(f"     the wounded foot: added pain {stat(adds)}; health lost {stat(hps)}; wound flags {dict(flags)}; integer added pain {Counter(int(round(a)) for a in adds)}")
    print("-- the stomp's critical roll (the flag CriticalHit at the swing) and what it does to the health lost --")
    st = [r for r in shots if r.get("ev") == "s4_shot" and r["tag"].startswith("stomp.") and hit(r)]
    crit_by = defaultdict(list)
    for r in st:
        crit_by[(r["shoes"], r["strength"])].append(1 if "CriticalHit" in ((r.get("atSwing") or {}).get("flags") or "") else 0)
    tot_a = tot_b = 0.0
    for k in sorted(crit_by):
        n, c = len(crit_by[k]), sum(crit_by[k])
        za = (c - n * (40 + 2 * k[1]) / 100) / math.sqrt(n * (40 + 2 * k[1]) / 100 * (1 - (40 + 2 * k[1]) / 100))
        zb = (c - n * (35 + 2 * k[1]) / 100) / math.sqrt(n * (35 + 2 * k[1]) / 100 * (1 - (35 + 2 * k[1]) / 100))
        tot_a += za * za
        tot_b += zb * zb
        print(f"   shoes {k[0]:4} Strength {k[1]:2}: critical {rate(c, n)}; model 35 + 2 Strength {35 + 2 * k[1]}% z {zb:+.2f}; with the 5 added {40 + 2 * k[1]}% z {za:+.2f}")
    print(f"   chi-square over the 6 cells: 35 + 2 Strength {tot_b:.1f}; with the 5 added {tot_a:.1f} (5 percent point 12.6)")
    for flag in (False, True):
        xs = [(r["h0"] - r["hf"]) / damages(r)[0] for r in st if ("CriticalHit" in ((r.get("atSwing") or {}).get("flags") or "")) == flag and damages(r)[0] > 0]
        print(f"   critical {flag!s:5}: health lost over the damage argument {stat(xs)}")
    print("-- the endurance of a stomp: 1.0 minus the value one update after the collision moment, by the damage argument --")
    bins = defaultdict(list)
    for r in st:
        if 1 in endu_cost(r):
            bins[min(damages(r)[0], 0.8) // 0.1 * 0.1].append(1.0 - endu_cost(r)[1])
    for k in sorted(bins):
        print(f"   D from {k:.1f}{' up' if k >= 0.8 else ''}: {mean(bins[k]):.5f} (n={len(bins[k])})")
    print("-- health lost over the damage argument, by part (all cells; the stomp's body part multipliers) --")
    by = defaultdict(list)
    for r in shots:
        if r.get("ev") == "s4_shot" and r["tag"].startswith("stomp.") and hit(r):
            for p in parts(r)[:1]:
                if damages(r)[0] > 0:
                    by[p].append((r["h0"] - r["hf"]) / damages(r)[0])
    for p, xs in sorted(by.items()):
        print(f"   {p:12}: ratio {stat(xs)}")
    print("-- damage argument by part (does the part change the number?) --")
    byd = defaultdict(list)
    for r in shots:
        if r.get("ev") == "s4_shot" and r["tag"].startswith("stomp.") and hit(r):
            for p in parts(r)[:1]:
                byd[p].append(damages(r)[0])
    for p, xs in sorted(byd.items()):
        print(f"   {p:12}: {stat(xs)}")
    print("-- the shoes' condition after each stomp --")
    ev = [r for r in shots if r.get("ev") == "s4_shoecond"]
    if ev:
        print("   " + stat([float(r["cond"]) for r in ev if r["cond"].replace('.', '', 1).isdigit()]))


def part_knife(shots):
    print("== KNIFE CLICK AT A ZOMBIE 0.4 TILES AHEAD (inside the minimum range), skill 0, no target ==")
    cells = defaultdict(list)
    for r in shots:
        if r["tag"] == "knife.close":
            cells[(r.get("nchasers"), r.get("face"))].append(r)
    for key in sorted(cells):
        rs = cells[key]
        crit = [r for r in rs if "CriticalHit" in ((r.get("atHit") or {}).get("flags") or "") or "KnifeCritStarted" in ((r.get("atHit") or {}).get("flags") or "")]
        shove = [r for r in rs if "ShoveAnim" in ((r.get("atHit") or {}).get("flags") or "") or "ShoveAnim" in ((r.get("atSwing") or {}).get("flags") or "")]
        dead = [r for r in rs if r.get("dead") == 1]
        gone = [r for r in rs if r.get("held") != "KitchenKnife"]
        carried = [r for r in rs if r.get("held") == "KitchenKnife" and ("KitchenKnife" in (r.get("zattached") or "") or "KitchenKnife" in (r.get("zinv") or ""))]
        stayed = [r for r in rs if r.get("held") != "KitchenKnife" and ("KitchenKnife" in (r.get("zattached") or "") or "KitchenKnife" in (r.get("zinv") or ""))]
        print(f"chasers {key[0]} zombie {key[1]:6}: {len(rs)} swings; critical {rate(len(crit), len(rs))}; shove {rate(len(shove), len(rs))}; zombie dead {rate(len(dead), len(rs))}; hands no longer hold the knife {rate(len(gone), len(rs))}; the knife it left in the body {rate(len(stayed), len(rs))}; a knife on the body of a zombie that was carrying one already {len(carried)}")
        print(f"     chasers read at the press {Counter(r.get('chasePress') for r in rs).most_common(3)}; at the start {Counter(r.get('chase0') for r in rs).most_common(3)}")
        ns = Counter(tuple(n) for r in rs for n in [noises(r)])
        print("     noise sets (radius/volume list): " + "; ".join(f"{list(k)} x{v}" for k, v in ns.most_common(4)))
        print(f"     attack kind {dict(Counter((r.get('atHit') or {}).get('AttackType') for r in rs))}; weapons of the events {dict(Counter(w for r in rs for w in weapons(r)))}")
        cost = [endu_cost(r) for r in rs]
        cs = [1.0 - c[1] for c in cost if 1 in c]
        print(f"     endurance 1.0 minus the value one update after the collision moment {stat(cs)}; damage argument {stat([damages(r)[0] for r in rs if damages(r)])}")
        print(f"     zombie after: state {dict(Counter((r.get('trans') or '').split(' ')[-1].split(':')[-1] for r in rs).most_common(3))}")


BODY_SIDE_POINT = 0.09
BODY_POINT_ALLOWANCE = 0.24


def ours_hits(dist, ang):
    """The rule of `hit_list.rs` for the bare hands' shove at a zombie that looks at the player: the zombie's centre nearer than 1.1 + 0.24 tiles, and the better of the
    cosines of its centre and of a second body point 0.09 tiles to the side of it (a quarter turn from the way it faces) at least the bare hands' MinAngle 0.5, no
    farther than 3 tiles, standing. `ang` is the signed angle in degrees, positive toward +y of the aim."""
    if dist > 3.0:
        return False
    zx, zy = dist * math.cos(math.radians(ang)), dist * math.sin(math.radians(ang))
    facing = math.atan2(-zy, -zx)
    side = (zx + BODY_SIDE_POINT * math.sin(facing), zy - BODY_SIDE_POINT * math.cos(facing))
    dots = []
    for x, y in ((zx, zy), side):
        n = math.hypot(x, y)
        dots.append(x / n if n else 1.0)
    return max(dots) >= 0.5 - 1e-12 and max(dist - BODY_POINT_ALLOWANCE, 0.0) < 1.1


def true_cell(r):
    """The zombie's distance and signed angle (positive toward +y) from the player's facing at the collision moment, or None."""
    g = r.get("geom")
    if not g:
        return None
    px, py, fx, fy, zx, zy = [float(x) for x in g.split(",")[:6]]
    dx, dy = zx - px, zy - py
    dist = math.hypot(dx, dy)
    n = math.hypot(fx, fy) or 1.0
    fx, fy = fx / n, fy / n
    return dist, math.degrees(math.atan2(fx * dy - fy * dx, fx * dx + fy * dy))


def look_angle(r):
    """The zombie's signed angle (positive toward +y) from the player's look vector at the collision moment, the animation angle and the direction angle as read."""
    f = (r.get("geom") or "").split(",")
    if len(f) < 10:
        return None
    px, py, _, _, zx, zy, lx, ly = [float(x) for x in f[:8]]
    dx, dy = zx - px, zy - py
    n = math.hypot(lx, ly) or 1.0
    lx, ly = lx / n, ly / n
    return math.degrees(math.atan2(lx * dy - ly * dx, lx * dx + ly * dy)), f[8], f[9]


def part_geom(shots, tag, ours):
    title = {"geom.grid": "the 9 x 9 cells of combat_geometry.lua (hands empty)", "geom.edge": "the fine cone edge", "geom.reach": "the fine reach edge",
             "geom.look": "the cone's two edges with the look vector, the animation angle and the direction angle"}[tag]
    print(f"== SHOVE CELLS: {title} ==")
    cells = defaultdict(list)
    for r in shots:
        if r["tag"] == tag:
            cells[(r.get("grip"), r["dist"], r["ang"])].append(r)
    if not cells:
        print("   no rows")
        return
    agree = ours_only = stock_only = 0
    asked_agree = asked_ours_only = asked_stock_only = 0
    lines = []
    for key in sorted(cells):
        rs = cells[key]
        n_hit = sum(1 for r in rs if hit(r))
        real = [true_cell(r) or (float(r["places"].split(";")[0].split(",")[0]), float(r["places"].split(";")[0].split(",")[1])) for r in rs]
        d, a = mean([x[0] for x in real]), mean([x[1] for x in real])
        stock = n_hit * 2 >= len(rs) and n_hit > 0
        mixed = 0 < n_hit < len(rs)
        o = ours_hits(d, a)
        o_asked = ours_hits(key[1], key[2])
        if ours:
            if stock == o_asked:
                asked_agree += 1
            elif o_asked:
                asked_ours_only += 1
            else:
                asked_stock_only += 1
            if stock == o:
                agree += 1
            elif o:
                ours_only += 1
            else:
                stock_only += 1
        if tag == "geom.look":
            la = [look_angle(r) for r in rs if look_angle(r)]
            extra = f"; by the look vector {mean([x[0] for x in la]):7.2f}, animation angle {la[0][1]}, direction angle {la[0][2]}" if la else ""
            lines.append(f"   asked {key[1]:.2f} tiles {key[2]:7.1f} deg  by the forward direction {d:.3f} {a:7.2f}{extra}: stock hit {n_hit}/{len(rs)}")
            continue
        lines.append(f"   grip {key[0]:4} asked {key[1]:.2f} tiles {key[2]:7.1f} deg  at the collision moment {d:.3f} {a:7.1f}: stock hit {n_hit}/{len(rs)}{' (MIXED)' if mixed else ''}" + (f"; ours at that place {'hit' if o else 'none'}{'' if stock == o else '   <-- differs'}; ours at the asked cell {'hit' if o_asked else 'none'}{'' if stock == o_asked else ' (differs)'}" if ours else ""))
    print("\n".join(lines))
    if ours:
        print(f"   cells at the place the zombie had at the collision moment: {agree} agree, ours only {ours_only}, stock only {stock_only} of {len(cells)}")
        print(f"   cells as asked (the golden's way): {asked_agree} agree, ours only {asked_ours_only}, stock only {asked_stock_only} of {len(cells)}")


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return 2
    run = args[0]
    part = args[args.index("--part") + 1] if "--part" in args else "all"
    ours = "--ours" in args
    rows = rows_of(run)
    shots = [r for r in rows if r.get("ev") == "s4_shot"]
    others = [r for r in rows if r.get("ev") in ("s4_shoecond",)]
    print(f"{run}: {len(shots)} swings; blocks {[r.get('name') for r in rows if r.get('ev') == 's4_block']}; block errors {[r for r in rows if r.get('ev') == 's4_block_error']}")
    for r in rows:
        if r.get("ev") in ("s4_shoes", "s4_worn"):
            print("  ", {k: v for k, v in r.items() if k not in ("kind", "ms", "n")})
    if part in ("shove", "all"):
        part_shove(shots, ours)
    if part in ("model", "all"):
        part_model(shots)
    if part in ("multi", "all"):
        part_multi(shots)
    if part in ("stomp", "all"):
        part_stomp(shots + others)
    if part in ("stompreach", "all"):
        part_stompreach(shots)
    if part in ("knife", "all"):
        part_knife(shots)
    if part in ("geom", "all"):
        part_geom(shots, "geom.grid", ours)
    if part in ("edge", "all"):
        part_geom(shots, "geom.edge", ours)
        part_geom(shots, "geom.reach", ours)
    if part in ("look", "all"):
        part_geom(shots, "geom.look", ours)
    return 0


if __name__ == "__main__":
    sys.exit(main())
