#!/usr/bin/env python3
"""The turning audit's script corpus (docs/parity/turning-audit.md): random key presses and spam patterns, as key scripts both sides play.

    python3 tools/parity/turning_audit/gen.py --out .local/turnaudit/corpus [--seed 20261115]

Writes `<out>/<class>/<name>.jsonl` in the format of tools/parity/player_motion/scripts.py (settle 60, from the open ground of ADSPAM_START unless the
class says the fence start). Classes (name prefix): rnd (random direction presses with human timing, one gait per script, occasional gait changes),
ad (A and D alternating at 1 to 12 presses a second, variants plain, g1 = one update with no key between presses, o1 = one update with both down),
ws (the same on W and S), dg (the diagonal axes), qt (quarter turns: A to S, S to D, ...), hold (hold, release, press another, with a gap), fence
(a run or sprint at the fence north-east of the start place, then spam), and loaded copies `ldN_` of some of them with `"load": N` (the stock puts the
character at heavy-load level N; ours has no such header yet, so loaded scripts are stock only).
Python 3.11+, standard library only."""
import argparse
import json
import random
from pathlib import Path

START = [10670.5, 9385.5, 0]
FENCE_START = [10690.5, 9377.5, 0]
FACING = [0.70710678, 0.70710678]
SETTLE = 60
UPDATES = 240
GAIT_KEY = {"walk": "", "run": "R", "sprint": "P", "sneak": "C"}
CARDINALS = ["W", "A", "S", "D"]
DIAGONALS = ["WA", "WD", "SA", "SD"]
OPPOSITE = {"W": "S", "S": "W", "A": "D", "D": "A", "WA": "SD", "SD": "WA", "WD": "SA", "SA": "WD"}
LOAD_LEVELS = (1, 2, 4)
DEFAULT_SEED = 20261115
# obstacles of the object-collision targets (the stock's map): the start places of objcol_fence_tall_wood_n_1, objcol_fence_low_wood_n_1, objcol_fence_tall_metal_w_2, objcol_control_fridge_1
OBSTACLES = (("tallwood", [10705.5, 9386.5, 0], "SA"), ("lowwood", [10690.5, 9386.5, 0], "SA"), ("tallmetal", [10631.5, 9343.5, 0], "SD"), ("fridge", [10659.5, 10465.5, 0], "SA"))
DIR_OF = {"st": "ws", "ob": "fence"}      # the steady holds are played in the session of the W and S spam (the stock session script reads class folders)


def head(name, start=START, updates=UPDATES, load=None, note=""):
    h = {"kind": "scenario", "name": name, "actor": "player", "start": start, "facing": FACING, "settle": SETTLE, "updates": updates, "note": note}
    if load:
        h["load"] = load
    return h


def script(name, events, **kw):
    """events: [(u, keys)] sorted; consecutive equal sets are merged."""
    lines, last = [head(name, **kw)], None
    for u, keys in sorted(events):
        if keys != last:
            lines.append({"u": u, "keys": keys})
            last = keys
    return lines


def alternate(gait, a, b, period, variant, start=10, count=None, total=UPDATES):
    """a, b alternating every `period` updates from `start`; variant g1: one update of no direction key between presses, o1: one of both down."""
    g = GAIT_KEY[gait]
    ev, u, i = [(0, g)], start, 0
    while u < total - 30:
        cur = a if i % 2 == 0 else b
        if variant == "g1" and i > 0:
            ev.append((u, g))
            u += 1
        elif variant == "o1" and i > 0:
            ev.append((u, g + a + b))
            u += 1
        ev.append((u, g + cur))
        u += period
        i += 1
        if count and i >= count:
            break
    ev.append((u, ""))
    return ev


def rate_period(rate):
    return max(2, round(60 / rate))


def rnd_script(rng, index):
    gait = rng.choices(list(GAIT_KEY), weights=[3, 3, 2, 2])[0]
    ev, u, held, g = [], 0, "", gait
    while u < UPDATES - 40:
        if rng.random() < 0.18:
            g = rng.choice([x for x in GAIT_KEY if x != g])
        kind = rng.random()
        target = "" if kind < 0.12 else rng.choice(CARDINALS if kind < 0.6 else DIAGONALS)
        offsets = [rng.choice([0, 0, 1, 2, 3]) for _ in target]
        order = list(target)
        rng.shuffle(order)
        gk = GAIT_KEY[g]
        if len(order) == 2 and offsets[0] != offsets[1]:
            ev.append((u, gk + order[0]))
            ev.append((u + max(1, abs(offsets[0] - offsets[1])), gk + target))
        else:
            ev.append((u, gk + target))
        u += rng.choice([5, 8, 10, 14, 20, 30, 45, 70, 100]) if rng.random() < 0.8 else rng.randint(2, 6)
    ev.append((u, ""))
    return script(f"rnd_{gait}_{index:03d}", ev, note=f"random presses, gait {gait} with changes")


def hold_script(rng, index):
    gait = rng.choice(["walk", "run", "sprint"])
    g = GAIT_KEY[gait]
    ev, u = [], 0
    k = rng.choice(CARDINALS + DIAGONALS)
    while u < UPDATES - 60:
        ev.append((u, g + k))
        u += rng.randint(10, 120)
        ev.append((u, ""))
        u += rng.choice([1, 2, 3, 6, 12, 30, 60])
        k = rng.choice(CARDINALS + DIAGONALS)
    return script(f"hold_{gait}_{index:03d}", ev, note="hold, release with a gap, press another")


def fence_script(rng, index):
    gait = rng.choice(["run", "sprint"])
    g = GAIT_KEY[gait]
    lead = rng.randint(30, 70)
    ev = [(0, g + rng.choice(["D", "WD", "W"]))]
    u = lead
    rate = rng.choice([4, 6, 8, 10])
    pair = rng.choice([("A", "D"), ("W", "S"), ("D", "S")])
    ev += alternate(gait, pair[0], pair[1], rate_period(rate), rng.choice(["", "g1", "o1"]), start=lead)[1:]
    return script(f"fence_{gait}_{index:03d}", ev, start=FENCE_START, note=f"{gait} at the fence {lead} updates, then {pair} at {rate}/s")


def build(seed):
    rng = random.Random(seed)
    out = {}
    def add(lines):
        out[lines[0]["name"]] = lines
    for i in range(100):
        add(rnd_script(rng, i))
    for gait in GAIT_KEY:
        for rate in range(1, 13):
            for variant in ("", "g1", "o1"):
                add(script(f"ad_{gait}_r{rate:02d}{'_' + variant if variant else ''}", alternate(gait, "A", "D", rate_period(rate), variant), note=f"A and D, {rate} presses a second, {variant or 'plain'}"))
    for gait in ("walk", "run", "sprint"):
        for rate in range(1, 13):
            add(script(f"ws_{gait}_r{rate:02d}", alternate(gait, "W", "S", rate_period(rate), ""), note=f"W and S, {rate} presses a second"))
        for rate in (2, 4, 6, 8, 12):
            for a, b in (("WD", "SA"), ("WA", "SD")):
                add(script(f"dg_{gait}_{a.lower()}{b.lower()}_r{rate:02d}", alternate(gait, a, b, rate_period(rate), ""), note=f"{a} and {b}, {rate} a second"))
    for gait in ("walk", "run"):
        for rate in (2, 5, 10):
            for a, b in (("A", "S"), ("S", "D"), ("D", "W"), ("W", "A")):
                add(script(f"qt_{gait}_{a.lower()}{b.lower()}_r{rate:02d}", alternate(gait, a, b, rate_period(rate), ""), note=f"quarter turns {a} and {b}, {rate} a second"))
    for gait in ("walk", "run", "sprint"):
        for keys in ("SA", "D", "W"):
            add(script(f"st_{gait}_{keys.lower()}", [(0, GAIT_KEY[gait] + keys), (200, "")], note=f"steady {gait} {keys}"))
    for tname, start, keys in OBSTACLES:
        for gait in ("walk", "run", "sprint", "sneak"):
            g = GAIT_KEY[gait]
            for after in ("hold", "rev", "quarter", "relpress"):
                ev = [(0, g + keys)]
                if after == "rev":
                    ev.append((140, g + OPPOSITE[keys]))
                elif after == "quarter":
                    ev.append((140, g + {"SA": "SD", "SD": "SA"}[keys][0] + ("D" if keys == "SA" else "A")[0]))
                elif after == "relpress":
                    ev += [(140, ""), (200, g + keys)]
                add(script(f"ob_{tname}_{gait}_{after}", ev, start=start, updates=300, note=f"{gait} {keys} into {tname}, then {after} at update 140"))
    for i in range(40):
        add(hold_script(rng, i))
    for i in range(30):
        add(fence_script(rng, i))
    loaded = {}
    for name, lines in out.items():
        if name.startswith("ad_") and name.split("_")[1] in ("walk", "run", "sprint") and "_g1" not in name and "_o1" not in name and int(name.split("_")[2][1:3]) in (2, 4, 6, 8, 10, 12):
            for level in LOAD_LEVELS:
                h = dict(lines[0]); h["name"] = f"ld{level}_{name}"; h["load"] = level
                loaded[h["name"]] = [h] + lines[1:]
        if name.startswith("st_"):
            for level in LOAD_LEVELS:
                h = dict(lines[0]); h["name"] = f"ld{level}_{name}"; h["load"] = level
                loaded[h["name"]] = [h] + lines[1:]
        if name.startswith("rnd_") and int(name[-3:]) < 20:
            h = dict(lines[0]); h["name"] = f"ld3_{name}"; h["load"] = 3
            loaded[h["name"]] = [h] + lines[1:]
    out.update(loaded)
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--seed", type=int, default=DEFAULT_SEED)
    args = ap.parse_args()
    corpus = build(args.seed)
    for name, lines in corpus.items():
        cls = name.split("_")[0]
        d = args.out / DIR_OF.get(cls, cls)
        d.mkdir(parents=True, exist_ok=True)
        (d / f"{name}.jsonl").write_text("\n".join(json.dumps(l) for l in lines) + "\n")
    counts = {}
    for name in corpus:
        counts[name.split("_")[0]] = counts.get(name.split("_")[0], 0) + 1
    print(len(corpus), "scripts", counts)


if __name__ == "__main__":
    main()
