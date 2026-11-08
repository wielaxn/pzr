#!/usr/bin/env python3
"""Compare step of the zombie_senses harness: the Rust zombie rules against the stock client's zombies.

    python3 tools/parity/zombie_senses/compare.py --prepare     writes the scenes for the probe
    python3 tools/parity/zombie_senses/compare.py [--show]      reads the probe's rows and holds them to the oracle and the spec

The scenes are the oracle's own trials: the places of the zombies and the sound of every golden sound trial (`.local/golden/noise/react`),
the rows of the sound manager (`attract`), the cells of the sight tables (`.local/golden/motion/sight*`), and, from the spec's tables, the
speed kinds and the follow scenes. The probe is `crates/plugins/simulation/zombies/examples/zombie_probe`. The comparison reuses the research checkers
(`tests/oracle/sim/check_noise.py`, `check_motion.py`: imported, not copied), so a section here is the checker's own test run on the Rust
zombies instead of on the model, plus a two-sample test of the distributions the checkers only bound.

Exit status 0: every section holds. 1: a section fails. 3: the goldens or the probe's rows are missing (BLOCKED).
Python 3.11+, standard library only. Our own code.
"""
import argparse
import glob
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "sim"))
import check_motion as M  # noqa: E402
import check_noise as N  # noqa: E402
import model_noise  # noqa: E402

ENGINE = engine_out(ROOT) / "zombie_senses"
SCENARIOS = ENGINE / "scenarios.jsonl"
ROWS = ENGINE / "rows.jsonl"
BLOCKED = 3

# Zombies per sight cell in the Rust run: far more than the golden's 10 to 40, so the Rust share is a tight estimate.
SIGHT_ZOMBIES = 2000
SIGHT_CASE_FILES = ("sight", "sight2")
STANCES_BY_SIGHT_CELL = ("stand", "sneak", "walk")
# 5 sigma: the two-sample test statistic of Kolmogorov-Smirnov for p = 5.7e-7, and the z of a binomial difference.
KS_FIVE_SIGMA = 2.75
Z_FIVE_SIGMA = 5.0
# The reaction sample: zombies the sound reaches that left idle within the window and started within 12 squares (noise-hearing N6).
REACTION_WINDOW_S = 1.3
REACTION_MAX_DISTANCE = 12.0
SAMPLE_INTERVAL_S = 0.05

# Cases the Rust zombies are known not to pass, with the reason; they are reported and do not fail the harness. If one passes it is
# reported as such so the entry can be removed.
KNOWN_NOT_MODELLED = {
    "noise.react.control": "N7 idle wandering (half of the idle zombies move within 20 s) is not built; the spec gives six points of a curve and no rule for where "
                           "a wanderer goes (docs/design/zombies.md, not built)",
    "motion.sight.walk_behind": "S8: a walking player is noticed from behind by 16 of 20 zombies within 10 squares; the oracle flagged only 6 of 49 notices as "
                                "responses to the player's sound and the spec has no rule for the rest, so the zombies' sight does not distinguish a walking "
                                "player from a standing one (open)",
}

# Client-rates Z1: the walking speeds in squares per second by kind; a measured speed matches an entry within 1 percent.
SPEC_Z1 = {
    "sprinter": [3.63],
    "fast_shambler": [1.217, 1.269, 1.428, 1.459],
    "shambler": [0.469, 0.639, 0.425],
    "crawler": [0.675],
}
SPEED_TOLERANCE = 0.01
SPEED_SCENES = [  # (option, crawler)
    (1, False), (2, False), (3, False), (4, False), (3, True),
]

# Navigation N16 to N22: what the follow scenes must read, as (rule, description, check on the scene's values).
FOLLOW_CASES = ["straight", "corner", "repath", "window_open", "window_closed", "fence", "door", "no_route", "drop"]


def blocked(message):
    print(f"BLOCKED: {message}")
    sys.exit(BLOCKED)


def goldens(kind):
    try:
        return N.golden(kind)
    except SystemExit as error:
        blocked(str(error))


def what_to_sound(what):
    """The sound of a trial's `what` field (noise-hearing N10): radius and volume, None for none."""
    if what == "none":
        return None
    radius, volume = (30, 30) if what == "shout" else [int(float(x)) for x in what.split("_")[1:]]
    return {"radius": radius, "volume": volume}


# ----------------------------------------------------------------------------------------------------------------- scenes

def react_scenes():
    scenes = []
    for kind_runs in [N.GOLDEN / "react" / "*"]:
        for run_dir in sorted(glob.glob(str(kind_runs))):
            summary = json.loads((Path(run_dir) / "summary.json").read_text())["summary"]
            for tag, trial in summary.items():
                if tag.startswith("busy"):
                    continue
                ev = trial["event"]
                zombies = [{"x0": z["x0"] - ev["sx"], "y0": z["y0"] - ev["sy"]} for z in trial["zombies"]]
                scenes.append({"kind": "react", "run": Path(run_dir).name, "tag": tag, "opt": ev["opt"], "event": ev,
                               "sound": what_to_sound(ev["what"]), "zombies": zombies, "seed": len(scenes) + 1})
    return scenes


def attract_scenes():
    scenes = []
    for run, rows in goldens("attract"):
        scenes.append({"kind": "attract", "run": run, "tag": "attract", "rows": rows})
    return scenes


def sight_cases():
    cases = []
    for name in SIGHT_CASE_FILES:
        path = M.CASES / f"{name}.jsonl"
        if path.exists():
            cases += [json.loads(line) for line in path.read_text().splitlines() if line.strip()]
    return [c for c in cases if c.get("model") == "sight_share"]


def sight_scenes():
    cells = {}
    for case in sight_cases():
        for offset in case["offsets"]:
            for distance in case["distances"]:
                cells[(case["sight"], case["stance"], offset, distance)] = None
    return [{"kind": "sight", "sight": s, "stance": st, "offset": o, "distance": d, "n": SIGHT_ZOMBIES, "seed": 1000 + i}
            for i, (s, st, o, d) in enumerate(sorted(cells))]


def prepare():
    scenes = react_scenes() + attract_scenes() + sight_scenes()
    scenes.append({"kind": "busy"})
    scenes += [{"kind": "speed", "option": o, "crawler": c, "seed": 40 + i} for i, (o, c) in enumerate(SPEED_SCENES)]
    scenes += [{"kind": "follow", "case": c} for c in FOLLOW_CASES]
    ENGINE.mkdir(parents=True, exist_ok=True)
    SCENARIOS.write_text("".join(json.dumps(s) + "\n" for s in scenes))
    print(f"zombie_senses: {len(scenes)} scenes written to {SCENARIOS}")


# ----------------------------------------------------------------------------------------------------------------- statistics

def ks_statistic(a, b):
    """Two-sample Kolmogorov-Smirnov statistic of two samples."""
    a, b = sorted(a), sorted(b)
    i = j = 0
    worst = 0.0
    while i < len(a) and j < len(b):
        x = min(a[i], b[j])
        while i < len(a) and a[i] <= x:
            i += 1
        while j < len(b) and b[j] <= x:
            j += 1
        worst = max(worst, abs(i / len(a) - j / len(b)))
    return worst


def ks_holds(a, b):
    """(holds at 5 sigma, statistic, critical value)."""
    critical = KS_FIVE_SIGMA * math.sqrt((len(a) + len(b)) / (len(a) * len(b)))
    d = ks_statistic(a, b)
    return d <= critical, d, critical


def shares_agree(h1, n1, h2, n2):
    """Two binomial shares agree at 5 sigma (pooled; a half-count margin keeps cells at 0 and 1 from being exact tests)."""
    pooled = (h1 + h2) / (n1 + n2)
    sigma = math.sqrt(pooled * (1 - pooled) * (1 / n1 + 1 / n2))
    return abs(h1 / n1 - h2 / n2) <= Z_FIVE_SIGMA * sigma + 0.5 / min(n1, n2)


# ----------------------------------------------------------------------------------------------------------------- sections

class Report:
    def __init__(self):
        self.lines, self.failed, self.known = [], 0, 0

    def add(self, ok, text):
        self.lines.append(("  ok   " if ok else "  FAIL ") + text)
        self.failed += 0 if ok else 1

    def note(self, text):
        self.lines.append("  note " + text)

    def known_case(self, case_id, problem):
        reason = KNOWN_NOT_MODELLED[case_id]
        if problem:
            self.known += 1
            self.lines.append(f"  known {case_id}: {problem} ({reason})")
        else:
            self.lines.append(f"  note {case_id} passes now; remove it from KNOWN_NOT_MODELLED")


def by_kind(rows):
    out = {}
    for row in rows:
        out.setdefault(row["kind"], []).append(row)
    return out


def section_spread(report, rows):
    """N3, N4: the worth of every row of the sound manager (exact within the case tolerance)."""
    rust = [(row["run"], None) for row in []]
    runs = []
    for scene in rows["attract"]:
        gold = dict(N.golden("attract"))[scene["run"]]
        mine = [dict(g, att=v) for g, v in zip(gold, scene["att"])]
        runs.append((scene["run"], mine, gold))
    total = sum(len(g) for _, _, g in runs)
    worst = max(abs(m["att"] - g["att"]) for _, mine, gold in runs for m, g in zip(mine, gold))
    cases = [json.loads(l) for l in (N.CASES / "attract.jsonl").read_text().splitlines() if l.strip()]
    bad = [c["id"] for c in cases if N.check_attract(c, [(run, mine) for run, mine, _ in runs])]
    atol = max(c["atol"] for c in cases)
    report.add(worst <= atol and not bad, f"N3/N4 worth of {total} sound-manager rows: largest difference {worst:.5f} (limit {atol}); "
                                          f"{len(cases) - len(bad)} of {len(cases)} attract cases hold")


def reaction_summaries(rows):
    """The Rust trials in the shape of the golden summaries: [(run, {tag: {"event", "zombies"}})]."""
    runs = {}
    for row in rows["react"]:
        ev = row["event"]
        zombies = []
        for z in row["zombies"]:
            d0 = math.hypot(z["x0"], z["y0"])
            zombies.append({"x0": z["x0"] + ev["sx"], "y0": z["y0"] + ev["sy"], "d0": d0, "left": z["left"], "walk": z["walk"],
                            "turn": z["turn"], "d1": z["d1"]})
        runs.setdefault(row["run"], {})[row["tag"]] = {"event": ev, "zombies": zombies}
    return sorted(runs.items())


def heard_sample(summaries, prefixes):
    """left, turn duration and walk start of the zombies the worth rule says hear and that left idle in the window (N6)."""
    left, turn, walk = [], [], []
    for _, summary in summaries:
        for tag, trial in summary.items():
            if not tag.startswith(prefixes):
                continue
            ev = trial["event"]
            sound = what_to_sound(ev["what"])
            if sound is None:
                continue
            for z in trial["zombies"]:
                d = math.hypot(math.floor(z["x0"]) - ev["sx"], math.floor(z["y0"]) - ev["sy"])
                heard = model_noise.hears({"radius": sound["radius"], "volume": sound["volume"], "hearing": ev["opt"], "d": d})
                if not (heard and z["left"] is not None and z["left"] < REACTION_WINDOW_S and d < REACTION_MAX_DISTANCE):
                    continue
                left.append(z["left"])
                if z["turn"]:
                    turn.append(z["turn"][1] - z["turn"][0] + SAMPLE_INTERVAL_S)
                if z["walk"] is not None:
                    walk.append(z["walk"])
    return left, turn, walk


def section_reaction(report, rows):
    """N5, N6: who hears and the reaction timing, by the checker, and the distributions by a two-sample test."""
    mine = reaction_summaries(rows)
    gold = goldens("react")
    cases = [json.loads(l) for l in (N.CASES / "reaction.jsonl").read_text().splitlines() if l.strip()]
    for case in cases:
        if case["model"] not in ("reaction", "baseline"):
            continue
        problem = N.CHECKS[case["model"]](case, mine)
        if case["id"] in KNOWN_NOT_MODELLED:
            report.known_case(case["id"], problem)
        else:
            report.add(problem is None, f"{case['id']} ({case['rule']}): {problem or 'the checker holds on the Rust zombies'}")
    total = bad = 0
    for _, summary in mine:
        for tag, trial in summary.items():
            sound = what_to_sound(trial["event"]["what"])
            if sound is None:
                continue
            for z in trial["zombies"]:
                d = math.hypot(math.floor(z["x0"]) - trial["event"]["sx"], math.floor(z["y0"]) - trial["event"]["sy"])
                heard = model_noise.hears({"radius": sound["radius"], "volume": sound["volume"], "hearing": trial["event"]["opt"], "d": d})
                reacted = z["left"] is not None and z["left"] < REACTION_WINDOW_S
                total += 1
                bad += heard != reacted
    report.add(bad == 0, f"N5 who hears: {total - bad} of {total} Rust zombies left idle within {REACTION_WINDOW_S} s exactly when the worth rule says the sound reaches them")
    prefixes = ("react_o", "lowvol_o", "shout_r")
    for name, g, r in zip(("leave-idle delay", "turn duration", "walk start"), heard_sample(gold, prefixes), heard_sample(mine, prefixes)):
        holds, d, critical = ks_holds(g, r)
        report.add(holds, f"N6 {name}: oracle {len(g)} against Rust {len(r)} zombies, KS {d:.3f} (5 sigma limit {critical:.3f})")


def section_busy(report, rows):
    """N9: a zombie with a target ignores a sound on the far side."""
    ends = rows["busy"][0]["busy_end"]
    case = next(json.loads(l) for l in (N.CASES / "reaction.jsonl").read_text().splitlines() if '"model": "busy"' in l)
    problem = N.check_busy(case, [("rust", {"events": {"busy_end": ends}})])
    kept = sum(1 for e in ends if e["tgt"])
    report.add(problem is None, f"N9 busy zombies: {kept} of {len(ends)} still had their target after a loud sound on the far side"
                                f"{'' if problem is None else ' - ' + problem}")


def section_sight(report, rows):
    """S1 to S8: the checker's intervals on the Rust cells, and each cell against the oracle's cell."""
    cells = {f"{r['sight']}|{r['stance']}|{r['offset']}|{r['distance']}": (r["hit"], r["n"]) for r in rows["sight"]}
    gold_cells = {name: M.latest_summary(name)[4] for name in SIGHT_CASE_FILES}
    cases = sight_cases()
    held = 0
    for case in cases:
        problem = M.check_sight(dict(case, min_zombies=1), cells)
        if case["id"] in KNOWN_NOT_MODELLED:
            report.known_case(case["id"], problem)
            continue
        report.add(problem is None, f"{case['id']} ({case['rule']}): {problem or 'inside the checker interval'}")
        held += problem is None
    agree = total = 0
    for case in cases:
        if case["id"] in KNOWN_NOT_MODELLED:
            continue
        for offset in case["offsets"]:
            for distance in case["distances"]:
                key = f"{case['sight']}|{case['stance']}|{offset}|{distance}"
                gold = gold_cells[case["golden"]].get(key)
                mine = cells.get(key)
                if gold is None or mine is None or gold[1] == 0:
                    continue
                total += 1
                ok = shares_agree(gold[0], gold[1], mine[0], mine[1])
                agree += ok
                if not ok:
                    report.add(False, f"S2 cell {key}: oracle {gold[0]} of {gold[1]}, Rust {mine[0]} of {mine[1]}")
    report.add(agree == total, f"S1 to S8 cells: {agree} of {total} cells have the oracle's share at 5 sigma (Rust: {SIGHT_ZOMBIES} zombies per cell)")


def section_speed(report, rows):
    """Z1: every walking speed is one of the spec's table for its kind, every entry occurs, and the random option draws no sprinter."""
    seen = {}
    for scene in rows["speed"]:
        for z in scene["speeds"]:
            seen.setdefault(z["kind"], []).append(z["speed"])
    off = [(kind, s) for kind, speeds in seen.items() for s in speeds if not any(abs(s - v) <= SPEED_TOLERANCE * v for v in SPEC_Z1[kind])]
    missing = [(kind, v) for kind, values in SPEC_Z1.items() for v in values
               if not any(abs(s - v) <= SPEED_TOLERANCE * v for s in seen.get(kind, []))]
    count = sum(len(v) for v in seen.values())
    report.add(not off and not missing, f"Z1 walking speeds: {count - len(off)} of {count} zombies walk at their kind's table speed (within {SPEED_TOLERANCE:.0%}); "
                                        f"{len(missing)} table entries never drawn")
    random_option = next(s for s in rows["speed"] if s["option"] == 4)
    sprinters = sum(1 for z in random_option["speeds"] if z["kind"] == "sprinter")
    report.add(sprinters == 0, f"B1 random speed option with no sprinter percentage: {sprinters} sprinters of {len(random_option['speeds'])}")


def follow_value(rows, case):
    return next(r["values"] for r in rows["follow"] if r["case"] == case)


def shown(value):
    return "none" if value is None else f"{value:.2f}"


def between(value, low, high):
    return value is not None and low <= value <= high


def section_follow(report, rows):
    """N16 to N22 from the spec's measured numbers (no oracle trial is stored as a golden for these)."""
    v = follow_value(rows, "straight")
    report.add(abs(v["speed"] - v["own_speed"]) < 0.005, f"N16 straight walk: {v['speed']:.3f} against the zombie's own {v['own_speed']:.3f} squares per second")
    v = follow_value(rows, "corner")
    expected = v["own_speed"] * v["seconds"]
    report.add(abs(v["walked"] - expected) < 0.01, f"N16 route with a corner: walked {v['walked']:.2f} against {expected:.2f} at the walking speed (no slowing)")
    v = follow_value(rows, "repath")
    report.add(v["dy"] < -0.3, f"N22 target moves, zombie keeps walking to the corner: moved ({v['dx']:.2f}, {v['dy']:.2f}) toward the wall's end")
    v = follow_value(rows, "window_open")
    report.add(v["through"] and between(v["climb_window_s"], 3.9, 4.1) and v["hit_s"] is None, f"N18 open window: climb {shown(v['climb_window_s'])} s (spec 4.0), no hitting")
    v = follow_value(rows, "window_closed")
    report.add(between(v["hit_s"], 40.1, 42.0) and between(v["climb_window_s"], 3.9, 4.1),
               f"N18 closed window: hit {shown(v['hit_s'])} s (spec 40.1 to 42.0), climb {shown(v['climb_window_s'])} s (spec 3.9 to 4.0)")
    v = follow_value(rows, "fence")
    report.add(between(v["climb_fence_s"], 4.33, 4.37), f"N19 low fence: hop {shown(v['climb_fence_s'])} s (spec 4.33 and 4.37)")
    v = follow_value(rows, "door")
    report.add(v["idle"] and not v["sounds"] and 39.0 < v["y"] < 40.0, f"N17 closed door: stands idle at y {v['y']:.2f} after 60 s, {v['sounds']} thumps")
    v = follow_value(rows, "no_route")
    period = v["seconds"] / max(v["requests"], 1)
    report.add(v["moved"] < 1e-9 and between(period, 1.4, 1.5), f"N20 no route: {v['requests']} requests in {v['seconds']:.0f} s, one per {period:.2f} s (spec 1.45), moved {v['moved']:.3f}")
    v = follow_value(rows, "drop")
    report.add(between(v["distance"], 16.9, 17.8), f"N21 moving target dropped at {shown(v['distance'])} squares (spec: kept to 16.9, gone at 17.8)")


SECTIONS = [section_spread, section_reaction, section_busy, section_sight, section_speed, section_follow]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--prepare", action="store_true")
    parser.add_argument("--show", action="store_true")
    args = parser.parse_args()
    if args.prepare:
        goldens("react")
        prepare()
        return 0
    if not ROWS.exists():
        blocked(f"{ROWS} is missing: run the probe (python3 tools/parity.py run zombie_senses)")
    for kind in ("react", "attract"):
        goldens(kind)
    rows = by_kind([json.loads(line) for line in ROWS.read_text().splitlines() if line.strip()])
    report = Report()
    for section in SECTIONS:
        section(report, rows)
    print("\n".join(report.lines))
    held = sum(1 for line in report.lines if line.startswith("  ok"))
    summary = f"{held} checks hold, {report.failed} fail, {report.known} known cases not modelled"
    print(f"result: {summary}")
    return 1 if report.failed else 0


if __name__ == "__main__":
    sys.exit(main())
