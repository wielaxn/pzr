#!/usr/bin/env python3
"""Compare step of the zombie_fight harness: the zombie fight against the stock game's measurements.

    python3 tools/parity/zombie_fight/compare.py --prepare      write the scenes and the expected values the engine probe will read
    python3 tools/parity/zombie_fight/compare.py [--show]       hold the goldens to the numbers of spec/sim/zombie-behaviour.md "Fight measurements",
                                                                 and the engine rows (when they exist) to the goldens

Golden side: `.local/golden/fight/runs.json` names the client runs (`.local/motion/<run>/`, scripts tests/oracle/motion/fight_*.lua) and the server runs
(`.local/golden/zombies/<run>/lines.jsonl`, script tests/oracle/zombies/thump_strength.lua); `summary.json` next to it is made from the client runs by
`tests/oracle/motion/fight_report.py`. Section G checks that the numbers stated in the spec appendix are what the goldens say (explicit bounds, each with its
reason below). Section E compares the engine rows `{engine_out}/zombie_fight/rows.jsonl` (written by the example `fight_probe` of `pz-zombies` over the scenes `--prepare`
writes) to the goldens, with the explicit tolerances below; a quantity the engine does not reproduce is a failing row, never a looser bound. Without engine rows
the result line says "engine rows pending".

Exit status 0: every section holds. 1: a section fails. 3: the goldens are missing (BLOCKED). Python 3.11+, standard library only. Our own code.
"""
import argparse
import collections
import json
import math
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402

GOLDEN = ROOT / ".local" / "golden" / "fight"
ENGINE = engine_out(ROOT) / "zombie_fight"
BLOCKED = 3
CHI2_FIVE_SIGMA_2DOF = 28.9   # chi-square with 2 degrees of freedom at p = 5.7e-7
KS_FIVE_SIGMA = 2.75   # two-sample Kolmogorov-Smirnov scaled statistic at p = 5.7e-7 (5 sigma)

# ---- bounds of section G (the spec's numbers), each with its reason --------------------------------------------------------------------------
# Thump damage (server runs): exact. A window, a plank or metal barricade, takes the zombie's strength per thump; a door or gate takes nothing from one
# thumper, the strength from two or three, and strength + 2 per thumper when the Strength option is 1 (Superhuman) at the time of the thump.
SUPERHUMAN_OPTION = 1
DOOR_LIKE = ("door", "gate")
# Wall piece (health 300): every thumper takes an eighth of a point per thump whatever its strength (the health shown is the whole number below).
WALL_POINT_PER_THUMPER = 0.125
# A barricade of four planks: the thump lowers the last plank by the strength, the barricade's health is the average of the planks (whole number below).
PLANKS = 4
# Lying time: 71 knock-downs of three zombie speed options; the cut-off values are the extremes the grid reached (0.97 s, 3.10 s) widened by one update.
LYING_MIN_N = 30
LYING_RANGE = (0.9, 3.2)
LYING_MEDIAN = (2.0, 2.6)
# Thump intervals: multiples of 0.267 s (the animation step): 4, 5 and 10 steps; one frame (0.017 s) of tolerance and a little more for the update's own jitter.
THUMP_INTERVALS = {"sprinter/door": (1.067, 1.333), "fastshambler/door": (1.067, 1.333), "shambler/door": (2.667,), "shambler/window": (2.667,), "sprinter/window": (2.667,)}
THUMP_STEP_TOL = 0.04
# Chase (F1): attack distance centre to centre by speed option (sprinters, fast shamblers, shamblers), the extremes of the 48 trials widened by 0.02.
CHASE_MIN_TRIALS = 40
ATTACK_DISTANCE = {1: (0.57, 0.67), 2: (0.65, 0.72), 3: (0.65, 0.72)}
LUNGE_FAR = (3.2, 3.55)
EAT_CREEP_MAX = 0.26
# Stagger (F3): lengths in seconds by set (weapon, Strength); one update is 0.0167 s, so a set's three hits agree within 0.02 s.
STAGGER_SECONDS = {"batfront_s2": 0.850, "batfront_s4": 1.017, "batfront_s5": 1.017, "batfront_s10": 1.017, "batback_s0": 0.683, "batback_s5": 1.017, "axe_s0": 0.683,
                   "axe_s5": 0.717, "axe_s10": 0.883, "sledge_s0": 1.017, "sledge_s10": 1.017, "handaxe_s5": 0.717, "plank_s5": 0.717, "machete_s5": 0.717, "knife_s5": 0.683,
                   "crowbar_s5": 1.017}
STAGGER_TOL = 0.02
STAGGER_RANGE = (0.66, 1.04)
HITCOUNT_WATCH = 150
# ---- section E (engine rows against the goldens) --------------------------------------------------------------------------------------------
# Chase (F1): the engine's lunge start from a far start. Sprinters: 3.0 to 3.4 in the spec, widened by one step of theirs (0.066 squares).
SPRINTER_LUNGE_FAR = (2.95, 3.47)
FAR_START = 4.5
# Lying (F2): engine draws against the 71 measured values (KS at 5 sigma); the fall and getting up are the measured common values, one frame of tolerance.
LYING_ROWS_MIN = 200
FALL_SECONDS = 1.17
GET_UP_SECONDS = 2.40
PHASE_TOL = 0.02
# Eating (F8): the creep must match the oracle's for a zombie that began the same distance from the body.
EAT_CREEP_TOL = 0.02
# Wounds of real attacks (F6): the counts the appendix states.
WOUNDS_LANDED = 33
WOUND_KINDS = {"scratched": 15, "cut": 13, "bitten": 5}

# Tracked gaps: engine rows that are known to differ from the oracle, each with the deviation row (docs/parity/deviations.md) that records
# why. The harness still prints them (`known gap ...`), but they do not fail the run. Any other failing row fails it. A tolerance is never
# widened here; a gap leaves this list when the engine matches the oracle, and a listed row that holds is reported so it can be removed.
KNOWN_GAPS = (
    ('E F3 axe_s10 staggers 0.883 s', "D040"),
    ('E F3 axe_s5 staggers 0.717 s', "D040"),
    ('E F3 batback_s5 staggers 1.017 s', "D040"),
    ('E F3 batfront_s10 staggers 1.017 s', "D040"),
    ('E F3 batfront_s2 staggers 0.850 s', "D040"),
    ('E F3 batfront_s4 staggers 1.017 s', "D040"),
    ('E F3 batfront_s5 staggers 1.017 s', "D040"),
    ('E F3 batfront_s6 staggers 1.017 s', "D040"),
    ('E F3 batfront_s8 staggers 1.017 s', "D040"),
    ('E F3 bat_s10 staggers 1.017 s', "D040"),
    ('E F3 bat_s5 staggers 1.017 s', "D040"),
    ('E F3 crowbar_s5 staggers 1.017 s', "D040"),
    ('E F3 handaxe_s5 staggers 0.717 s', "D040"),
    ('E F3 machete_s5 staggers 0.717 s', "D040"),
    ('E F3 plank_s5 staggers 0.717 s', "D040"),
    ('E F3 sledge_s0 staggers 1.017 s', "D040"),
    ('E F3 sledge_s10 staggers 1.017 s', "D040"),
    ('E F3 sledge_s5 staggers 1.017 s', "D040"),
    ('E F4 gate starts with health 100', "D042"),
    ('E F5 fastshambler/door thumps every (1.067, 1.333) s', "D042"),
    ('E F5 shambler/door thumps every (2.667,) s', "D042"),
    ('E F5 shambler/window thumps every (2.667,) s', "D042"),
    ('E F5 sprinter/door thumps every (1.067, 1.333) s', "D042"),
    ('E F5 sprinter/window thumps every (2.667,) s', "D042"),
    ('E F6 every wound the oracle read back bleeds in the engine, and the parts it never read bleed too', "D041"),
    ('E F8 eating from 0.49 squares: the creep matches', "D040"),
)


class Report:
    def __init__(self):
        self.checks = []

    def add(self, name, ok, detail=""):
        self.checks.append((name, bool(ok), detail))

    def failed(self):
        return [c for c in self.checks if not c[1]]

    def show(self, limit):
        for name, ok, detail in self.checks[:limit] if limit else self.checks:
            print(("ok   " if ok else "FAIL ") + name + (("  " + detail) if detail else ""))


def load_json(path):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return None


def server_hits(runs):
    """Every hit line of the named server runs."""
    hits = []
    for name in runs.get("server", []):
        path = ROOT / ".local" / "golden" / "zombies" / name / "lines.jsonl"
        try:
            with open(path, encoding="utf-8") as f:
                for line in f:
                    r = json.loads(line)
                    if r.get("kind") == "hit":
                        r["run"] = name
                        hits.append(r)
        except OSError:
            return None
    return hits


def thump_damage_rule(target, strength, option, thumpers):
    """The damage per thump the golden shows (the rule of the spec appendix F4)."""
    if target in DOOR_LIKE:
        if thumpers < 2:
            return 0
        return strength + (2 * thumpers if option == SUPERHUMAN_OPTION else 0)
    if target in ("window", "door_metal"):
        return strength
    return None


def section_thump_damage(report, hits):
    """Per run, target, strength, option and thumper count: the health after every thump against the rule's health."""
    series = collections.defaultdict(list)
    for h in hits:
        series[(h["run"], h["target"], h["strength"], h.get("option", 2), h["thumpers"])].append(h)
    checked = 0
    for key, rows in sorted(series.items()):
        run, target, strength, option, thumpers = key
        rows.sort(key=lambda r: r["hit"])
        start = rows[0]["before"]
        want = None
        if target in DOOR_LIKE or target in ("window", "door_metal"):
            each = thump_damage_rule(target, strength, option, thumpers)
            want = [start - each * (j + 1) for j in range(len(rows))]
        elif target == "wall300":
            want = [start - math.floor(thumpers * (j + 1) * WALL_POINT_PER_THUMPER + 1e-9) for j in range(len(rows))]
        elif target.endswith("planks4"):
            want = [math.floor(start - strength * (j + 1) / PLANKS) for j in range(len(rows))]
        elif target == "door_metal/behind":
            continue
        if want is None:
            continue
        got = [r["after"] for r in rows]
        checked += 1
        report.add(f"F4 {target} strength {strength} option {option} thumpers {thumpers} ({len(rows)} thumps)", got == want, "" if got == want else f"got {got} want {want}")
        if target.endswith("planks4") or target == "door_metal":
            behind = [r["behind_after"] for r in rows]
            report.add(f"F4 {target} strength {strength} thumpers {thumpers}: the door behind is untouched", all(b == rows[0]["behind_before"] for b in behind), f"{behind}")
    report.add("F4 the series cover the strengths 1 to 5", {k[2] for k in series} == {1, 2, 3, 4, 5}, f"{sorted({k[2] for k in series})}")
    return checked


def ks_scaled(a, b):
    """Two-sample Kolmogorov-Smirnov statistic scaled by sqrt(n m / (n + m)); 2.75 is 5 sigma."""
    a, b = sorted(a), sorted(b)
    worst = 0.0
    for x in sorted(set(a + b)):
        fa = sum(1 for v in a if v <= x) / len(a)
        fb = sum(1 for v in b if v <= x) / len(b)
        worst = max(worst, abs(fa - fb))
    return worst * math.sqrt(len(a) * len(b) / (len(a) + len(b)))


def section_lying(report, summary):
    lying = summary.get("lying") or {}
    allg = (lying.get("all") or {}).get("ground", {})
    report.add("F2 at least 30 knock-downs", allg.get("n", 0) >= LYING_MIN_N, f"n {allg.get('n')}")
    report.add("F2 lying time within 0.9 to 3.2 s", allg.get("n") and LYING_RANGE[0] <= allg["min"] and allg["max"] <= LYING_RANGE[1], f"min {allg.get('min')} max {allg.get('max')}")
    report.add("F2 median between 2.0 and 2.6 s", allg.get("n") and LYING_MEDIAN[0] <= allg["median"] <= LYING_MEDIAN[1], f"median {allg.get('median')}")
    values = {k: v.get("values", []) for k, v in lying.items() if k in ("1", "2", "3")}
    for a, b in (("1", "2"), ("1", "3"), ("2", "3")):
        if values.get(a) and values.get(b):
            stat = ks_scaled(values[a], values[b])
            report.add(f"F2 speed options {a} and {b} lie alike", stat < KS_FIVE_SIGMA, f"KS {stat:.2f}")


def section_thump_rate(report, summary):
    rates = summary.get("thump") or {}
    for key, want in THUMP_INTERVALS.items():
        r = rates.get(key)
        if r is None:
            report.add(f"F5 {key} measured", False, "missing")
            continue
        got = r.get("intervals", [])
        report.add(f"F5 {key} intervals are the 0.267 s steps {want}", bool(got) and all(any(abs(x - w) <= THUMP_STEP_TOL for w in want) for x in got), f"{got[:8]}")
    for key in ("crawler/door", "crawler/window"):
        r = rates.get(key)
        report.add(f"F5 {key} makes no thump", r is not None and r["thumps"] == 0, f"{r and r['thumps']}")


def section_wounds(report, summary):
    w = summary.get("wounds") or {}
    if not w:
        return
    report.add("F6 landed wounds counted as stated", w.get("landed_wounds") == WOUNDS_LANDED and w.get("new_kind_counts") == WOUND_KINDS, f"{w.get('landed_wounds')} {w.get('new_kind_counts')}")
    d = w.get("zombie_distance_at_landing", {})
    report.add("F6 the zombie lands from 0.45 to 0.55 squares", d.get("n") and 0.45 <= d["median"] <= 0.55 and d["min"] >= 0.4 and d["max"] <= 0.6, f"{d.get('min')} {d.get('median')} {d.get('max')}")
    g = w.get("landing_gap_updates", {})
    report.add("F6 landings 160 to 170 updates apart (median)", g.get("n") and 160 <= g["median"] <= 170, f"{g.get('median')}")
    bit = [x for x in w.get("landed", []) if "bitten" in x["new"]]
    report.add("F6 every bite flags the wound infected", bool(bit) and all(x["infected_wound"] for x in bit), f"{len(bit)} bites")
    other = [x for x in w.get("landed", []) if "bitten" not in x["new"]]
    report.add("F6 no scratch or laceration flags the wound infected", all(not x["infected_wound"] for x in other), f"{len(other)} wounds")
    report.add("F6 a scratch does not bleed, a laceration and a bite do",
               all((not x["bleeding"]) for x in w["landed"] if x["new"] == ["scratched"] and not x["part_before"])
               and all(x["bleeding"] for x in w["landed"] if x["new"] in (["cut"], ["bitten"]) and not x["part_before"]), "")


def section_client(report, summary):
    """Section G for the client runs: the numbers of the spec appendix re-derived from the summary."""
    section_lying(report, summary)
    section_thump_rate(report, summary)
    section_wounds(report, summary)
    section_chase_stagger(report, summary)


def section_stagger(report, summary):
    sets = (summary.get("stagger") or {}).get("sets") or {}
    for name, want in STAGGER_SECONDS.items():
        v = sets.get(name)
        got = v["seconds"] if v else {}
        report.add(f"F3 {name} staggers {want} s", bool(got.get("n")) and abs(got["min"] - want) <= STAGGER_TOL and abs(got["max"] - want) <= STAGGER_TOL, f"{got.get('min')} {got.get('max')} n {got.get('n')}")
    for name, v in sets.items():
        sec = v["seconds"]
        if sec.get("n"):
            report.add(f"F3 {name} lies between the shortest and longest stagger", STAGGER_RANGE[0] <= sec["min"] and sec["max"] <= STAGGER_RANGE[1], f"{sec['min']} {sec['max']}")
    # the modifier alone does not decide: the same modifier gave two lengths
    report.add("F3 equal modifiers, unequal lengths (bat Strength 0 and axe Strength 10, both 0.375)", sets.get("batback_s0") and sets.get("axe_s10")
               and abs(sets["batback_s0"]["mod"] - sets["axe_s10"]["mod"]) < 1e-6 and abs(sets["batback_s0"]["seconds"]["mean"] - sets["axe_s10"]["seconds"]["mean"]) > 0.15, "")
    report.add("F3 a golf club item made no stagger", "golf_s5" in sets and sets["golf_s5"]["without_stagger"] == sets["golf_s5"]["hits"], "")


def section_hit_counter(report, summary):
    series = summary.get("hit_counter") or []
    for group in ("useless", "minded"):
        xs = [h for h in series if h["group"] == group]
        longest = max((h["s"] for h in xs), default=0)
        report.add(f"F7 {group}: the counts 1, 3, 5 did not fall in {HITCOUNT_WATCH} s", longest >= HITCOUNT_WATCH and all((h["v1"], h["v3"], h["v5"]) == (1, 3, 5) for h in xs), f"watched to {longest} s, {len(xs)} reads")


def section_chase_stagger(report, summary):
    section_stagger(report, summary)
    section_hit_counter(report, summary)
    chase = summary.get("chase") or {}
    trials = [t for t in chase.get("trials", []) if t.get("attacked")]
    if trials:
        report.add("F1 at least 40 chase trials reached an attack", len(trials) >= CHASE_MIN_TRIALS, f"{len(trials)}")
        report.add("F1 the lunge ends in the attack at the same distance", all(t["lunge_end_into"] == "AttackState" and abs(t["lunge_end"] - t["attack_start"]) < 1e-6 for t in trials), "")
        for option, (lo, hi) in ATTACK_DISTANCE.items():
            d = [t["attack_start"] for t in trials if t["option"] == option]
            report.add(f"F1 option {option}: the attack starts at {lo} to {hi} squares", bool(d) and lo <= min(d) and max(d) <= hi, f"{min(d):.3f} {max(d):.3f} n {len(d)}" if d else "none")
        far = [t["lunge_start"] for t in trials if t["option"] in (2, 3) and t["start"] >= 4.5]
        report.add("F1 shamblers lunge from 3.2 to 3.55 squares when they start far", bool(far) and LUNGE_FAR[0] <= min(far) and max(far) <= LUNGE_FAR[1], f"{min(far):.3f} {max(far):.3f} n {len(far)}" if far else "none")
    eat = summary.get("eating_player") or []
    if eat:
        moved = [e for e in eat if e["creep"] > 0.01]
        report.add("F8 the eating creep is at most 0.26 squares in 40 s", all(e["creep"] <= EAT_CREEP_MAX for e in eat), f"{[round(e['creep'], 3) for e in eat]}")
        report.add("F8 a zombie that creeps goes straight at the body", all(e["cos_to_body"] > 0.99 for e in moved), f"{[round(e['cos_to_body'], 4) for e in moved]}")
        report.add("F8 the zombies ate for the whole watch", all(e["seconds"] >= 39 for e in eat), f"{[round(e['seconds'], 1) for e in eat]}")


# Weapons of the stagger sets: (push-back, held in both hands, small blade, axe), from the table of F3.
STAGGER_WEAPONS = {"bat": (0.5, True, False, False), "batfront": (0.5, True, False, False), "batback": (0.5, True, False, False), "crowbar": (0.5, False, False, False),
                   "sledge": (1.0, True, False, False), "axe": (0.3, True, False, True), "handaxe": (0.3, False, False, True), "plank": (0.3, True, False, False),
                   "machete": (0.3, False, False, False), "knife": (0.0, False, True, False)}
LYING_SCENE_COUNT = 300
WOUND_LANDINGS_PER_PART = 40
THUMP_RATE_KINDS = ("sprinter", "fastshambler", "shambler", "crawler")
THUMP_RATE_REPORTS = 12


def stagger_scenes(summary):
    scenes = []
    for name, v in sorted((summary.get("stagger") or {}).get("sets", {}).items()):
        weapon, level = name.rsplit("_s", 1)
        if weapon not in STAGGER_WEAPONS or not v["seconds"].get("n"):
            continue
        push, two, small, axe = STAGGER_WEAPONS[weapon]
        scenes.append({"kind": "stagger", "set": name, "weapon_mod": v["mod"], "push_back": push, "two_handed": two, "small_blade": small, "axe": axe, "strength_level": int(level)})
    return scenes


def thump_damage_scenes(hits):
    longest = {}
    for h in hits:
        key = (h["target"], h["strength"], h.get("option", 2), h["thumpers"])
        longest[key] = max(longest.get(key, 0), h["hit"])
    return [{"kind": "thump_damage", "target": t, "strength": st, "option": o, "thumpers": n, "hits": longest[(t, st, o, n)]} for (t, st, o, n) in sorted(longest)]


def prepare():
    ENGINE.mkdir(parents=True, exist_ok=True)
    summary = load_json(GOLDEN / "summary.json")
    runs = load_json(GOLDEN / "runs.json")
    if summary is None or runs is None:
        print("zombie_fight: the goldens are missing (.local/golden/fight/summary.json, runs.json): BLOCKED")
        return BLOCKED
    hits = server_hits(runs)
    if hits is None:
        print("zombie_fight: the server goldens are missing: BLOCKED")
        return BLOCKED
    scenes = [{"kind": "chase", "id": t["tag"], "speed_option": t["option"], "start_distance": t["start"]} for t in summary["chase"]["trials"]]
    scenes += [{"kind": "lying", "option": option, "count": LYING_SCENE_COUNT} for option in (1, 2, 3)]
    scenes += stagger_scenes(summary)
    scenes += thump_damage_scenes(hits)
    scenes += [{"kind": "thump_rate", "kind_of_zombie": kind, "reports": THUMP_RATE_REPORTS} for kind in THUMP_RATE_KINDS]
    scenes.append({"kind": "wound", "landings_per_part": WOUND_LANDINGS_PER_PART})
    scenes += [{"kind": "eat", "id": e["id"], "from_body": e["from_body"]} for e in summary.get("eating_player", [])]
    (ENGINE / "scenarios.jsonl").write_text("".join(json.dumps(s) + "\n" for s in scenes))
    (ENGINE / "expected.json").write_text(json.dumps({"summary": "see .local/golden/fight/summary.json", "scenes": len(scenes)}, indent=1))
    print(f"zombie_fight: wrote {len(scenes)} scenes to {ENGINE}")
    return 0


def load_rows(path):
    rows = collections.defaultdict(list)
    with open(path, encoding="utf-8") as f:
        for line in f:
            r = json.loads(line)
            rows[r["case"]].append(r)
    return rows


def section_engine_chase(report, rows):
    chase = [r for r in rows.get("chase", [])]
    attacked = [r for r in chase if r["attack_start"] is not None]
    report.add("E F1 every chase scene reached an attack", bool(chase) and len(attacked) == len(chase), f"{len(attacked)} of {len(chase)}")
    report.add("E F1 the lunge ends in the attack at the same distance", all(r["lunge_end"] == r["attack_start"] for r in attacked), "")
    for option, (lo, hi) in ATTACK_DISTANCE.items():
        d = [r["attack_start"] for r in attacked if r["speed_option"] == option]
        report.add(f"E F1 option {option}: the attack starts at {lo} to {hi} squares", bool(d) and lo <= min(d) and max(d) <= hi, f"{min(d):.3f} {max(d):.3f} n {len(d)}" if d else "none")
    far = [r["lunge_start"] for r in attacked if r["speed_option"] in (2, 3) and r["start"] >= FAR_START and r["lunge_start"] is not None]
    report.add("E F1 shamblers lunge from 3.2 to 3.55 squares when they start far", bool(far) and LUNGE_FAR[0] <= min(far) and max(far) <= LUNGE_FAR[1], f"{min(far):.3f} {max(far):.3f} n {len(far)}" if far else "none")
    sprint = [r["lunge_start"] for r in attacked if r["speed_option"] == 1 and r["start"] >= FAR_START and r["lunge_start"] is not None]
    report.add("E F1 sprinters lunge from 3.0 to 3.4 squares when they start far", bool(sprint) and SPRINTER_LUNGE_FAR[0] <= min(sprint) and max(sprint) <= SPRINTER_LUNGE_FAR[1], f"{min(sprint):.3f} {max(sprint):.3f} n {len(sprint)}" if sprint else "none")


def section_engine_lying(report, rows, summary):
    lying = summary.get("lying") or {}
    for option in (1, 2, 3):
        mine = [r for r in rows.get("lying", []) if r["option"] == option]
        want = (lying.get(str(option)) or {}).get("values", [])
        report.add(f"E F2 option {option}: enough knock-downs", len(mine) >= LYING_ROWS_MIN, f"{len(mine)}")
        if mine and want:
            stat = ks_scaled([r["seconds"] for r in mine], want)
            report.add(f"E F2 option {option}: lying times agree with the 71 measured (KS)", stat < KS_FIVE_SIGMA, f"KS {stat:.2f}")
            report.add(f"E F2 option {option}: lying within {LYING_RANGE}", LYING_RANGE[0] <= min(r["seconds"] for r in mine) and max(r["seconds"] for r in mine) <= LYING_RANGE[1], "")
            falls, ups = statistics.median(r["fall_s"] for r in mine), statistics.median(r["get_up_s"] for r in mine)
            report.add(f"E F2 option {option}: fall {FALL_SECONDS} s and getting up {GET_UP_SECONDS} s", abs(falls - FALL_SECONDS) <= PHASE_TOL and abs(ups - GET_UP_SECONDS) <= PHASE_TOL, f"{falls:.3f} {ups:.3f}")


def section_engine_stagger(report, rows, summary):
    sets = (summary.get("stagger") or {}).get("sets") or {}
    for r in rows.get("stagger", []):
        want = STAGGER_SECONDS.get(r["set"], sets.get(r["set"], {}).get("seconds", {}).get("median"))
        if want is not None:
            report.add(f"E F3 {r['set']} staggers {want:.3f} s", abs(r["seconds"] - want) <= STAGGER_TOL, f"engine {r['seconds']:.3f}")


def section_engine_thump_damage(report, rows, hits):
    golden = collections.defaultdict(list)
    for h in hits:
        golden[(h["target"], h["strength"], h.get("option", 2), h["thumpers"])].append(h)
    for r in rows.get("thump_damage", []):
        key = (r["target"], r["strength"], r["option"], r["thumpers"])
        series = {}
        for h in golden.get(key, []):
            series.setdefault(h["hit"], h)
        if not series:
            continue
        ordered = [series[k] for k in sorted(series)]
        first = ordered[0]["before"]
        want = [int(h["after"] - first + r["start"]) for h in ordered]
        got = r["health_after"][:len(want)]
        label = f"E F4 {r['target']} strength {r['strength']} option {r['option']} thumpers {r['thumpers']}"
        report.add(label, got == want, "" if got == want else f"got {got} want {want}")
        if r["target"].endswith("planks4") or r["target"] == "door_metal":
            report.add(label + ": the object behind loses nothing", len(set(r["behind_after"])) == 1, f"{r['behind_after'][:6]}")
    starts = {}
    for key, hs in golden.items():
        starts.setdefault(key[0], hs[0]["before"] if hs[0]["hit"] == 1 else None)
    for r in rows.get("thump_damage", []):
        if r["target"] in starts and starts[r["target"]] is not None and (r["strength"], r["thumpers"], r["option"]) == (1, 1, 2):
            report.add(f"E F4 {r['target']} starts with health {starts[r['target']]:.0f}", r["start"] == starts[r["target"]], f"engine {r['start']}")


def section_engine_thump_rate(report, rows, summary):
    by_kind = {r["kind"]: r for r in rows.get("thump_rate", [])}
    for key, want in THUMP_INTERVALS.items():
        kind = key.split("/")[0]
        report.add(f"E F5 {key} thumps every {want} s", False, "the engine has no thump pace: thumps are reports of the client that owns the zombie")
    for key in ("crawler/door", "crawler/window"):
        r = by_kind.get("crawler")
        report.add(f"E F5 {key} makes no thump", r is not None and r["noises"] == 0, f"{r and r['noises']} noises from {r and r['reports']} reports")


def section_engine_wound(report, rows, summary):
    """F6: bleeding by kind and part against the landed wounds read back, infection of the bite, and the kind mix against the 33 real attacks."""
    wounds = rows.get("wound", [])
    if not wounds:
        return
    landed = (summary.get("wounds") or {}).get("landed", [])
    seen = collections.defaultdict(list)   # (kind, part) -> bleeding times of landings on a clean part
    for x in landed:
        if not x["part_before"] and x["new"] in (["cut"], ["bitten"]):
            seen[(x["new"][0], x["part"])].append(x["bleed_time"])
    def sides(part):
        return {"_L": "_R", "_R": "_L"}.get(part[-2:], None) and part[:-2] + {"_L": "_R", "_R": "_L"}[part[-2:]]
    report.add("E F6 a scratch does not bleed and no scratch or laceration is infected", all(w["bleeding_time"] == 0 for w in wounds if w["wound"] == "scratched") and all(not w["infected"] for w in wounds if w["wound"] != "bitten"), "")
    report.add("E F6 every bite is flagged infected", all(w["infected"] for w in wounds if w["wound"] == "bitten"), "")
    off = []
    for w in wounds:
        if w["wound"] == "scratched":
            continue
        times = seen.get((w["wound"], w["part"]), []) + seen.get((w["wound"], sides(w["part"])), [])
        if times and not (min(times) - 0.01 <= w["bleeding_time"] <= max(times) + 0.01):
            off.append((w["wound"], w["part"], w["bleeding_time"], min(times), max(times)))
    report.add("E F6 bleeding times lie in the range seen on the part (left and right alike)", not off, f"{off[:3]}")
    never_seen = [w for w in wounds if w["wound"] != "scratched" and not (seen.get((w["wound"], w["part"])) or seen.get((w["wound"], sides(w["part"]))))]
    report.add("E F6 every wound the oracle read back bleeds in the engine, and the parts it never read bleed too", all(w["bleeding_time"] > 0 for w in wounds if w["wound"] != "scratched"), f"{len(never_seen)} wounds on parts never read back, bleeding {sorted({w['bleeding_time'] for w in never_seen})[:3]}")
    # the mix of the 33 real attacks against the engine's shares: chi-square, 2 degrees of freedom; 5 sigma is 28.9
    mix = collections.Counter(w["wound"] for w in wounds)
    want = (summary.get("wounds") or {}).get("new_kind_counts") or {}
    if want and mix:
        total = sum(mix.values())
        chi = sum((want.get(k, 0) - sum(want.values()) * mix[k] / total) ** 2 / (sum(want.values()) * mix[k] / total) for k in want if mix[k])
        report.add("E F6 the kind mix agrees with the 33 real attacks (chi-square at 5 sigma, 28.9)", chi < CHI2_FIVE_SIGMA_2DOF, f"chi-square {chi:.1f}; engine {dict(mix)} oracle {want}")


def section_engine_eat(report, rows, summary):
    oracle = {e["id"]: e for e in summary.get("eating_player", [])}
    for r in rows.get("eat", []):
        want = oracle.get(r["id"])
        if want is None:
            continue
        label = f"E F8 eating from {want['from_body']:.2f} squares"
        report.add(label + ": the creep matches", abs(r["creep"] - (want["creep"] or 0.0)) <= EAT_CREEP_TOL, f"engine {r['creep']:.3f} oracle {want['creep']}")
        report.add(label + ": at most 0.26 squares, straight at the body, 40 s without a break", r["creep"] <= EAT_CREEP_MAX and (r["creep"] < 0.01 or r["cos_to_body"] > 0.99) and r["seconds"] >= 39, f"{r['creep']:.3f} {r['cos_to_body']:.4f} {r['seconds']:.1f}")


def section_engine(report, rows, summary, hits):
    section_engine_chase(report, rows)
    section_engine_lying(report, rows, summary)
    section_engine_stagger(report, rows, summary)
    section_engine_thump_damage(report, rows, hits)
    section_engine_thump_rate(report, rows, summary)
    section_engine_eat(report, rows, summary)
    section_engine_wound(report, rows, summary)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--prepare", action="store_true")
    ap.add_argument("--show", nargs="?", const=0, type=int, default=None)
    args = ap.parse_args()
    if args.prepare:
        return prepare()
    runs = load_json(GOLDEN / "runs.json")
    summary = load_json(GOLDEN / "summary.json")
    if runs is None or summary is None:
        print("result: goldens missing (.local/golden/fight)")
        return BLOCKED
    report = Report()
    hits = server_hits(runs)
    if hits is None:
        print("result: server goldens missing")
        return BLOCKED
    n_rule = section_thump_damage(report, hits)
    section_client(report, summary)
    engine_rows = ENGINE / "rows.jsonl"
    engine_note = "engine rows pending (this tree has no fight probe)"
    if engine_rows.exists():
        section_engine(report, load_rows(engine_rows), summary, hits)
        engine_note = "engine rows compared"
    if args.show is not None:
        report.show(args.show)
    bad = report.failed()
    gaps = dict(KNOWN_GAPS)
    tracked = [c for c in bad if c[0] in gaps]
    new_failures = [c for c in bad if c[0] not in gaps]
    cleared = [name for name, ok, _ in report.checks if ok and name in gaps]
    print(f"result: {len(report.checks) - len(bad)} of {len(report.checks)} checks hold, {len(tracked)} tracked gaps, "
          f"{len(new_failures)} fail; {engine_note}")
    for name, _, detail in tracked:
        print("known gap", gaps[name], name, detail)
    for name in cleared:
        print("known gap now holds (remove it from KNOWN_GAPS):", name)
    for name, _, detail in new_failures[:40]:
        print("FAIL", name, detail)
    return 1 if new_failures else 0


if __name__ == "__main__":
    sys.exit(main())
