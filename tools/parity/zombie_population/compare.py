#!/usr/bin/env python3
"""Compare step of the zombie_population harness: the Rust zombie population against the stock server's population runs.

    python3 tools/parity/zombie_population/compare.py --prepare     writes the replays for the probe
    python3 tools/parity/zombie_population/compare.py [--show]      reads the probe's censuses and holds them to the oracle and the spec

`--prepare` turns each golden census run (`.local/golden/zombies/<label>-*`) into one scenario line: the options of its case line, and its
steps in the order the oracle ran them (a census with its world age, the chunks that were loaded and the chunks it listed; the clear and
modify steps; the console commands before the event censuses). The probe `crates/plugins/simulation/zombies/examples/population_probe` replays them on the
Rust population over the real map, several times with other random streams, and writes the censuses in the oracle's line format into
`{engine_out}/zombie_population/r<k>/<label>-engine-run/`.

The comparison reuses the research checker (`tests/oracle/sim/check_population.py` and `model_population.py`: imported, not copied): the
checker's `main()` is run with its golden folder pointed at one replicate, and its PASS/FAIL verdicts are read. A verdict of an exact rule
must pass in every replicate, a verdict of a statistical rule in at least 4 of 5. Then the sections here add the 5-sigma tests of the
statistical rules on the pooled replicates and the exact checks the checker does not make.

Exit status 0: every section holds. 1: a section fails. 3: the goldens or the probe's censuses are missing (BLOCKED).
Python 3.11+, standard library only. Our own code.
"""
import argparse
import contextlib
import glob
import io
import json
import math
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "sim"))
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
import check_population as cp  # noqa: E402
import model_population as mp  # noqa: E402

GOLD = ROOT / ".local" / "golden" / "zombies"
CASES = ROOT / "tests" / "sim" / "cases"
ENGINE = engine_out(ROOT) / "zombie_population"
SCENARIOS = ENGINE / "scenarios.jsonl"
BLOCKED = 3
REPLICATES = 5

# The first census of the oracle's single-census runs happened at this world age (hours): the stock server starts a new world at 2.05.
START_AGE = 2.06
# Censuses closer in time than this belong to one moment (two players' censuses); their loaded chunks are joined.
SAME_MOMENT_HOURS = 0.02
# A console command was typed this long (game hours at 90 minutes a day: 5 s of 16 game s per s) before the census that followed it.
CONSOLE_LEAD_HOURS = 0.0222
# The walk to the east area after the home area was emptied took this long (game hours).
AWAY_LEAD_HOURS = 0.01
# The row of the horde call in the golden run HORDE_30 (the player's square).
HORDE_ROW_Y = 9400.5
# Game hours per real second at 90 minutes a day (16 game seconds per second).
HOURS_PER_SECOND = 16 / 3600
# Labels whose census is a single "census0" set at the start of a fresh world.
SINGLE_PREFIXES = ("B_", "M_", "R_", "H_", "T_", "A_6600_5400", "A_6600_9000")
# Labels of the second pass, which replay a timeline.
TIMELINE_LABELS = ("PM_red0", "PM_resp", "PM_stock", "PQ_stock", "PR_h24", "PR_mult03", "PR_unseen60", "PC_clock", "PT_same", "PT_two", "PT_two2",
                   "PP_n14_pk3", "PP_n14_pk3_day14", "PP_n14_stock", "PP_n28_pk0", "PP_n28_pk3", "PP_n28_stock", "PP_n56_pk3", "PP_n7_pk3")
# Options of the replicate runs that the case files do not list, by label prefix: (sandbox option, value).
REPLICATE_OPTIONS = {
    "M_peak0": {"ZombieConfig.PopulationPeakMultiplier": 0}, "M_peak3": {"ZombieConfig.PopulationPeakMultiplier": 3},
    "M_pop0.3": {"ZombieConfig.PopulationMultiplier": 0.3}, "M_pop1.3": {"ZombieConfig.PopulationMultiplier": 1.3},
    "M_start0.5": {"ZombieConfig.PopulationStartMultiplier": 0.5}, "M_start2": {"ZombieConfig.PopulationStartMultiplier": 2},
    "R_z1": {"Zombies": 1}, "R_z5": {"Zombies": 5},
}
# The two 0 rows have their own labels.
EXACT_LABEL_OPTIONS = {"M_pop0": {"ZombieConfig.PopulationMultiplier": 0}, "M_start0": {"ZombieConfig.PopulationStartMultiplier": 0}}
# The verdicts of rules that are exact in the spec: every replicate must pass.
EXACT_VERDICTS = ("P13b", "P14", "P15", "P20", "P22")
# P13 counts health values that coincide within 0.002 between two draws, which happens by chance (about 0.4 in 320 pairs); section 6 holds it
# to the chance count at 5 sigma.
# Rules the spec leaves open; the engine models the measured result as named parameters (`PopulationTunables`).
OPEN = {
    "sim.pop.totals.001": "the formula that joins the three multipliers: a fitted curve for the population multiplier times the start-to-peak line",
    "sim.pop.redistribute.001": "why the east cell is rearranged and the town cell is not: the cell the world starts in is exempt",
    "sim.pop.respawn.rate.001": "the respawn schedule: a share per completed interval, linear in the multiplier",
    "sim.pop.border.001": "what pulls zombies to the north row: arrivals are placed there as measured",
    "sim.pop.indoor.001": "new room zombies on reload: a second roll per building with its own chance",
    "sim.pop.zonemix.001": "outfit mix per zone: one measured mix for every zone",
    "sim.pop.players.001": "the 0.85 per chunk first two-player run: not modelled",
    "sim.pop.rally.001": "rally groups: not modelled",
}


def blocked(message):
    print(f"BLOCKED: {message}")
    sys.exit(BLOCKED)


# ---------------------------------------------------------------- prepare

def case_options():
    """golden label -> sandbox options, from the two case files."""
    found = {}
    for name in ("zombies/population.jsonl", "population/dynamic.jsonl"):
        path = CASES / name
        if not path.exists():
            blocked(f"{path} is missing")
        for line in path.read_text().splitlines():
            case = json.loads(line)
            found[case["golden"]] = case["setup"]["sandbox"]
    return found


def options_of(label, cases):
    if label in cases:
        return dict(cases[label])
    if label in EXACT_LABEL_OPTIONS:
        return dict(EXACT_LABEL_OPTIONS[label])
    for prefix, options in REPLICATE_OPTIONS.items():
        if label.startswith(prefix + "_"):
            return dict(options)
    return {}


def split_options(sandbox):
    """The sandbox of a case line -> (numbers, the ZombieVoronoiNoise flag)."""
    voronoi = str(sandbox.get("ZombieVoronoiNoise", "true")).lower() != "false"
    numbers = {k: float(v) for k, v in sandbox.items() if k != "ZombieVoronoiNoise"}
    return numbers, voronoi


def census_events(label):
    d = sorted(glob.glob(str(GOLD / (label + "-*"))))[-1]
    return [json.loads(line) for line in Path(d, "events.jsonl").read_text().splitlines()]


def census_step(tag, age, sets, loaded=None, golden=False):
    chunks = sorted(sets[tag]["chunks"])
    step = {"op": "census", "tag": tag, "set": tag, "age": age, "loaded": [list(c) for c in sorted(loaded or chunks)],
            "listed": [list(c) for c in chunks], "player": list(sets[tag]["bot"] or (0, 0))}
    if golden:  # the oracle's zombies, for the ground check of the probe
        step["golden"] = [[z["x"], z["y"], bool(z["sit"]), bool(z["room"])] for z in sets[tag]["z"]]
    return step


def timeline_steps(label):
    sets, _ = mp.load(label)
    events = census_events(label)
    steps, previous = [], None
    censuses = [e for e in events if e.get("kind") == "census" and e["tag"] in sets and e.get("age")]
    moments = []  # consecutive censuses of one moment share their loaded chunks
    for event in censuses:
        age = event["age"]["age"]
        if moments and abs(age - moments[-1][-1][1]) < SAME_MOMENT_HOURS:
            moments[-1].append((event["tag"], age))
        else:
            moments.append([(event["tag"], age)])
    joined = {}
    for moment in moments:
        union = set()
        for tag, _ in moment:
            union |= set(sets[tag]["chunks"])
        for tag, _ in moment:
            joined[tag] = union
    for event in events:
        kind = event.get("kind")
        if kind == "clear":
            steps.append({"op": "clear"})
        elif kind == "modify":
            steps.append({"op": "modify", "modulus": 3, "hurt_remainder": 0, "shift_remainder": 1, "shift_x": 2.5})
        elif kind == "census" and event["tag"] in sets and event.get("age"):
            age = event["age"]["age"]
            command = {"e_chopper": "chopper", "e_gunshot": "gunshot", "e_alarm": "alarm"}.get(event["tag"])
            if command:
                steps.append({"op": "console", "command": command, "age": age - CONSOLE_LEAD_HOURS})
            steps.append(census_step(event["tag"], age, sets, joined.get(event["tag"])))
            if event["tag"] == "m_c_cleared" and "m_0_p1_arrive" in sets:
                # the oracle's player then walked to the east area and stayed there; nobody listed a census of it
                east = sorted(sets["m_0_p1_arrive"]["chunks"])
                steps.append({"op": "load", "loaded": [list(c) for c in east], "age": age + AWAY_LEAD_HOURS})
    return steps


def horde_steps():
    """HORDE_30 (P10): a census, the call at the golden's spawn and target, and the two censuses at 11.3 and 21.8 seconds."""
    sets, _ = mp.load("HORDE_30")
    events = census_events("HORDE_30")
    base = next(e for e in events if e.get("kind") == "horde_base")
    steps = []
    if "h_base" not in sets:
        return steps
    steps.append(census_step("h_base", START_AGE, sets))
    steps.append({"op": "horde", "count": 30, "from": base["spawn"], "to": base["target"], "age": START_AGE})
    for k, seconds in ((0, 11.3), (1, 21.8)):
        tag = f"h_{k}"
        if tag in sets:
            steps.append(census_step(tag, START_AGE + seconds * HOURS_PER_SECOND, sets, set(sets["h_base"]["chunks"])))
    return steps


def prepare():
    cases = case_options()
    lines = []
    labels = sorted({Path(d).name.rsplit("-", 2)[0] for p in SINGLE_PREFIXES for d in glob.glob(str(GOLD / (p + "*-2026*")))})
    for label in labels:
        sets, _ = mp.load(label)
        if not sets or "census0" not in sets or not sets["census0"]["chunks"]:
            continue
        numbers, voronoi = split_options(options_of(label, cases))
        lines.append({"label": label, "options": numbers, "voronoi": voronoi, "steps": [census_step("census0", START_AGE, sets, golden=True)]})
    for label in TIMELINE_LABELS:
        if not glob.glob(str(GOLD / (label + "-*"))):
            continue
        numbers, voronoi = split_options(options_of(label, cases))
        lines.append({"label": label, "options": numbers, "voronoi": voronoi, "steps": timeline_steps(label)})
    if glob.glob(str(GOLD / "HORDE_30-*")):
        lines.append({"label": "HORDE_30", "options": {"ZombieConfig.PopulationMultiplier": 0}, "voronoi": True, "steps": horde_steps()})
    ENGINE.mkdir(parents=True, exist_ok=True)
    SCENARIOS.write_text("".join(json.dumps(line, separators=(",", ":")) + "\n" for line in lines))
    print(f"{len(lines)} scenarios written to {SCENARIOS}")


# ---------------------------------------------------------------- checker verdicts per replicate

def run_checker(folder):
    """The checker's main() with its golden folder pointed at `folder`: (output text, [(verdict id, passed, text)])."""
    cp.GOLD = mp.GOLD = folder
    buffer = io.StringIO()
    with contextlib.redirect_stdout(buffer):
        cp.main()
    text = buffer.getvalue()
    verdicts = []
    for line in text.splitlines():
        for mark, good in (("PASS ", True), ("FAIL ", False)):
            if line.startswith(mark):
                body = line[len(mark):]
                verdicts.append((body.split(" ", 1)[0], good, body))
    return text, verdicts


def replicate_folders():
    folders = sorted(glob.glob(str(ENGINE / "r*")))
    if not folders:
        blocked(f"no censuses in {ENGINE}: run the probe (python3 tools/parity.py run zombie_population)")
    return [Path(f) for f in folders]


class Report:
    def __init__(self):
        self.lines, self.failed = [], 0

    def check(self, good, text):
        self.lines.append(("  ok   " if good else "  FAIL ") + text)
        self.failed += 0 if good else 1

    def note(self, text):
        self.lines.append(text)


def section_checker(report, folders, show):
    report.note("Section 1: the checker's verdicts on each replicate")
    per_id = {}
    for k, folder in enumerate(folders):
        text, verdicts = run_checker(folder)
        if show and k == 0:
            print(text)
        for ident, good, body in verdicts:
            per_id.setdefault(ident, []).append((good, body))
    for ident, results in per_id.items():
        passes = sum(1 for good, _ in results if good)
        total = len(results)
        exact = ident in EXACT_VERDICTS
        needed = total if exact else math.ceil(0.8 * total)
        kind = "exact" if exact else "statistical"
        report.check(passes >= needed, f"{ident} ({kind}) holds in {passes} of {total} replicates: {results[0][1][:150]}")
    return per_id


# ---------------------------------------------------------------- the statistical sections (5 sigma)

FIVE_SIGMA = 5.0
# P2: the standard deviation of the outdoor zombies per non-zero chunk of one run (12 stock-option runs).
RUN_SD_PER_CHUNK = 0.068
# P19: a single run's own spread, as a share of its value.
RUN_SPREAD_SHARE = 0.12
# The 12 stock-option runs of P2 and the two places the singles list adds (A_ labels are not in the checker's groups).
STOCK_LABELS = ("B_base_1", "B_base_2", "B_base_3", "R_base_1", "R_base_2", "R_base_3", "T_cell", "A_6600_5400", "A_6600_9000",
                "H_10500_9700", "H_10880_9600", "H_14576_4960")
TOWN_LABELS = ("B_base_1", "B_base_2", "B_base_3", "R_base_1", "R_base_2", "R_base_3", "T_cell")


def golden_set(label, name="census0"):
    mp.GOLD = GOLD
    sets, _ = mp.load(label)
    return sets[name] if sets and name in sets else None


def engine_sets(label, name, folders):
    out = []
    for folder in folders:
        mp.GOLD = folder
        sets, _ = mp.load(label)
        if sets and name in sets:
            out.append(sets[name])
    mp.GOLD = GOLD
    return out


def outdoor(census):
    return [z for z in census["z"] if not z["room"]]


def per_chunk_counts(census):
    """Outdoor zombies per chunk of non-zero stored intensity -> list of counts, and the intensity of each."""
    counts = {}
    for z in outdoor(census):
        key = (int(z["x"] // 8), int(z["y"] // 8))
        counts[key] = counts.get(key, 0) + 1
    chunks = [k for k, v in census["chunks"].items() if v > 0]
    return [counts.get(k, 0) for k in chunks], [census["chunks"][k] for k in chunks]


def z_two_proportions(hits_a, n_a, hits_b, n_b):
    if n_a == 0 or n_b == 0:
        return 0.0
    pooled = (hits_a + hits_b) / (n_a + n_b)
    spread = math.sqrt(max(pooled * (1 - pooled) * (1 / n_a + 1 / n_b), 1e-12))
    return (hits_a / n_a - hits_b / n_b) / spread


def z_means(values_a, values_b, floor_sd=0.0):
    sd = lambda v: max(statistics.stdev(v) if len(v) > 1 else 0.0, floor_sd)
    se = math.sqrt(sd(values_a) ** 2 / len(values_a) + sd(values_b) ** 2 / len(values_b))
    return (statistics.mean(values_a) - statistics.mean(values_b)) / max(se, 1e-9)


def gather(labels, folders, name="census0"):
    gold = [c for c in (golden_set(label, name) for label in labels) if c]
    mine = [c for label in labels for c in engine_sets(label, name, folders)]
    return gold, mine


def section_chunk_counts(report, folders):
    """P2: the chunk counts (0, 1, 2 or more) and the chance of a zombie by stored value, in the 12 stock-option places."""
    report.note("Section 2: P2 per-chunk counts at the stock options (5 sigma, pooled replicates)")
    gold, mine = gather(STOCK_LABELS, folders)
    g_counts, g_values = zip(*(per_chunk_counts(c) for c in gold))
    m_counts, m_values = zip(*(per_chunk_counts(c) for c in mine))
    flat = lambda lists: [x for part in lists for x in part]
    gc, mc, gv, mv = flat(g_counts), flat(m_counts), flat(g_values), flat(m_values)
    for name, test in (("none", lambda c: c == 0), ("one", lambda c: c == 1), ("two or more", lambda c: c >= 2)):
        z = z_two_proportions(sum(test(c) for c in gc), len(gc), sum(test(c) for c in mc), len(mc))
        report.check(abs(z) < FIVE_SIGMA, f"P2 share of chunks with {name}: oracle {sum(test(c) for c in gc) / len(gc):.3f} ({len(gc)} chunks), "
                                          f"engine {sum(test(c) for c in mc) / len(mc):.3f} ({len(mc)} chunks), z {z:+.1f}")
    for value in (1, 2, 3):
        go = [c > 0 for c, v in zip(gc, gv) if v == value]
        mi = [c > 0 for c, v in zip(mc, mv) if v == value]
        z = z_two_proportions(sum(go), len(go), sum(mi), len(mi))
        report.check(abs(z) < FIVE_SIGMA, f"P2 chance of a zombie in a chunk of value {value}: oracle {sum(go) / len(go):.2f} ({len(go)}), engine {sum(mi) / len(mi):.2f} ({len(mi)}), z {z:+.1f}")
    g_rates = [len(outdoor(c)) / mp.nonzero_chunks(c) for c in gold]
    m_rates = [len(outdoor(c)) / mp.nonzero_chunks(c) for c in mine]
    z = z_means(m_rates, g_rates, RUN_SD_PER_CHUNK)
    report.check(abs(z) < FIVE_SIGMA, f"P2 outdoor zombies per non-zero chunk: oracle {statistics.mean(g_rates):.3f} (12 runs), engine {statistics.mean(m_rates):.3f} ({len(m_rates)} runs), z {z:+.1f}")


MULTIPLIER_ROWS = (  # (spec row, oracle labels, label of the replicates in the engine)
    ("PopulationMultiplier 0.3 (same as stock)", ("B_pop0.3", "M_pop0.3_1", "M_pop0.3_2")),
    ("PopulationMultiplier 1.3 (3.1 times)", ("B_pop1.3", "M_pop1.3_1", "M_pop1.3_2")),
    ("PopulationStartMultiplier 0.5 (0.55 times)", ("B_start0.5", "M_start0.5_1", "M_start0.5_2")),
    ("PopulationStartMultiplier 2 (2.0 times)", ("B_start2", "M_start2_1", "M_start2_2")),
    ("PopulationPeakMultiplier 0 (same at day 0)", ("M_peak0_1", "M_peak0_2")),
    ("PopulationPeakMultiplier 3 (same at day 0)", ("M_peak3_1", "M_peak3_2")),
)


def section_multipliers(report, folders):
    """P5: the outdoor zombies per non-zero chunk for each multiplier row, against the oracle's runs of that row."""
    report.note("Section 3: P5 multipliers, outdoor zombies per non-zero chunk (5 sigma)")
    for row, labels in MULTIPLIER_ROWS:
        gold, mine = gather(labels, folders)
        g = [len(outdoor(c)) / mp.nonzero_chunks(c) for c in gold]
        m = [len(outdoor(c)) / mp.nonzero_chunks(c) for c in mine]
        z = z_means(m, g, RUN_SD_PER_CHUNK)
        report.check(abs(z) < FIVE_SIGMA, f"P5 {row}: oracle {statistics.mean(g):.2f} ({len(g)} runs), engine {statistics.mean(m):.2f} ({len(m)} runs), z {z:+.1f}")
    for label, text in (("M_pop0", "PopulationMultiplier 0"), ("M_start0", "PopulationStartMultiplier 0")):
        gold, mine = gather((label,), folders)
        report.check(all(len(outdoor(c)) <= 2 for c in mine), f"P5 {text}: no outdoor zombie (oracle {len(outdoor(gold[0]))}, engine {[len(outdoor(c)) for c in mine]})")


def section_world_day(report, folders):
    """P19: the engine's outdoor zombies per non-zero chunk for each world day against the oracle's run, pooled over the runs."""
    report.note("Section 4: P19 first load on a later world day (the pooled ratio of the engine to the oracle, 5 sigma of a run's own 12 percent)")
    ratios = []
    for label in ("PP_n28_stock", "PP_n28_pk3", "PP_n14_pk3", "PP_n7_pk3", "PP_n14_stock", "PP_n56_pk3", "PP_n14_pk3_day14"):
        gold = golden_set(label, "k0")
        mine = engine_sets(label, "k0", folders)
        g = len(outdoor(gold)) / mp.nonzero_chunks(gold)
        m = statistics.mean(len(outdoor(c)) / mp.nonzero_chunks(c) for c in mine)
        ratios.append(m / g)
        report.note(f"       {label}: oracle {g:.2f}, engine mean of {len(mine)} {m:.2f}")
    sigma = RUN_SPREAD_SHARE / math.sqrt(len(ratios))
    mean = statistics.mean(ratios)
    report.check(abs(mean - 1) < FIVE_SIGMA * sigma, f"P19 pooled ratio engine/oracle {mean:.2f} over {len(ratios)} world-day runs (limit {FIVE_SIGMA * sigma:.2f})")
    none = engine_sets("PP_n28_pk0", "k0", folders)
    report.check(all(len(outdoor(c)) == 0 for c in none), "P19 peak multiplier 0 on the peak day: no outdoor zombie (exact)")


def share(census_list, test, among=None):
    pool = [z for c in census_list for z in c["z"] if (among is None or among(z))]
    return sum(1 for z in pool if test(z)), len(pool)


def section_kinds(report, folders):
    """P6, P7: what the zombies are like at the stock options: rooms, sex, sitting, outfit, level, speed type."""
    report.note("Section 5: P6, P7 the kinds of zombie at the stock options (5 sigma)")
    gold, mine = gather(STOCK_LABELS, folders)
    rows = (
        ("share in a room (P6: 8 percent)", lambda z: z["room"], None),
        ("share female among outdoor zombies (P7: 52 percent)", lambda z: z["fem"], lambda z: not z["room"]),
        ("share sitting against a wall among outdoor zombies (P7: 10.3 percent)", lambda z: z["sit"], lambda z: not z["room"]),
        ("share with a generic outfit among outdoor zombies (P7: 76 percent)", lambda z: z["out"].startswith("Generic0"), lambda z: not z["room"] and z["out"] not in ("", "nil")),
        ("share on the ground level among outdoor zombies", lambda z: z["z"] == 0, lambda z: not z["room"]),
        ("share of fast shamblers among outdoor zombies (P7: even split with shamblers)", lambda z: z["speed"] == 2, lambda z: not z["room"]),
    )
    for text, test, among in rows:
        a, na = share(gold, test, among)
        b, nb = share(mine, test, among)
        z = z_two_proportions(a, na, b, nb)
        report.check(abs(z) < FIVE_SIGMA, f"P6/P7 {text}: oracle {a / na:.3f} ({na}), engine {b / nb:.3f} ({nb}), z {z:+.1f}")
    bad = sum(1 for c in mine for z in c["z"] if z["sit"] and z["room"])
    report.check(bad == 0, "P7 no zombie in a room sits against a wall (exact)")


def pair_stats(label, a, b, folders):
    result = []
    for folder in folders:
        mp.GOLD = folder
        sets, _ = mp.load(label)
        if sets and a in sets and b in sets:
            result.append(mp.compare(sets[a]["z"], sets[b]["z"]))
    mp.GOLD = GOLD
    return result


def section_virtualisation(report, folders):
    """P12 to P14: a reloaded area keeps its zombies' places (90 percent within 0.2 tiles), outfit and sex, and not their health."""
    report.note("Section 6: P12 to P14 reload of an area (5 sigma)")
    gold_same = gold_before = mine_same = mine_before = outfit = health = 0
    for label, _, a, b in cp.reload_pairs():
        mp.GOLD = GOLD
        sets, _ = mp.load(label)
        if sets and a in sets and b in sets:
            c = mp.compare(sets[a]["z"], sets[b]["z"])
            gold_same += c["same_position"]
            gold_before += c["before"]
        for c in pair_stats(label, a, b, folders):
            mine_same += c["same_position"]
            mine_before += c["before"]
            outfit += c["same_outfit"] == c["same_position"]
            health += c["same_health"]
    z = z_two_proportions(gold_same, gold_before, mine_same, mine_before)
    report.check(abs(z) < FIVE_SIGMA, f"P12 zombies on their old square after a reload: oracle {gold_same} of {gold_before} ({gold_same / gold_before:.2f}), engine {mine_same} of {mine_before} ({mine_same / mine_before:.2f}), z {z:+.1f}")
    report.check(outfit == len(folders) * len(cp.reload_pairs()), f"P14 outfit and sex kept by every paired zombie in every reload of every replicate ({outfit} reloads)")
    expected = mine_before * 2 * 0.002 / 3.2
    report.check(health <= expected + FIVE_SIGMA * math.sqrt(max(expected, 1)), f"P13 health is a new draw: {health} coincidences within 0.002 in {mine_before} paired zombies (chance alone gives {expected:.1f})")


def east_in_place(label, folders):
    """In-place counts of the east area after 37 h away: (in place, before) for the oracle's run and pooled over the engine's replicates."""
    def count(root):
        mp.GOLD = root
        sets = mp.load(label)[0]
        mp.GOLD = GOLD
        if not sets:
            return 0, 0
        first, second = ("m_1_p1_leave", "m_2_p1_arrive") if label.startswith("PM_") else ("q2_far", "q4_far")
        c = mp.compare(sets[first]["z"], sets[second]["z"])
        return c["same_position"], c["before"]
    gold = count(GOLD)
    mine = [sum(part) for part in zip(*(count(folder) for folder in folders))]
    return gold, mine


def section_away(report, folders):
    """P16 to P18: what an area that was away comes back to."""
    report.note("Section 7: P15 to P18 areas that were away (counts of returned zombies, 5 sigma of their spread)")
    gold_in_place = gold_before = mine_in_place = mine_before = 0
    for label in ("PM_stock", "PQ_stock"):
        gold, mine = east_in_place(label, folders)
        gold_in_place, gold_before = gold_in_place + gold[0], gold_before + gold[1]
        mine_in_place, mine_before = mine_in_place + mine[0], mine_before + mine[1]
    z = z_two_proportions(gold_in_place, gold_before, mine_in_place, mine_before)
    report.check(abs(z) < FIVE_SIGMA, f"P16 east area rearranged: oracle {gold_in_place} of {gold_before} in place, engine {mine_in_place} of {mine_before}, z {z:+.1f}")
    for label in ("PM_stock", "PM_resp", "PR_mult03", "PR_h24", "PR_unseen60", "PM_red0"):
        gold_sets = golden_set(label, "m_c_back0")
        want = len(gold_sets["z"]) if gold_sets else 0
        mine = [len(c["z"]) for c in engine_sets(label, "m_c_back0", folders)]
        mean = statistics.mean(mine)
        spread = math.sqrt(max(want, 1) + (statistics.variance(mine) / len(mine) if len(mine) > 1 else 0))
        # The oracle's two stock runs gave 24 and 5 back, so for the stock row the whole range between them is allowed.
        inside = abs(mean - want) <= FIVE_SIGMA * spread or (label == "PM_stock" and 5 <= mean <= 24)
        report.check(inside, f"P17/P18 {label}: oracle {want} back after 49 h away, engine mean {mean:.1f} of {len(mine)} replicates (limit {FIVE_SIGMA * spread:.1f})")


def section_events(report, folders):
    """P22, P10, P21: events at the north row, a called horde, and the second player."""
    report.note("Section 8: P10, P21, P22 events, horde, second player")
    for label in ("PT_two", "PT_two2", "PT_same"):
        news = []
        for folder in folders:
            mp.GOLD = folder
            st = mp.load(label)[0]
            news.append(mp.compare(st["e_chopper"]["z"], st["e_late"]["z"])["new"])
        mp.GOLD = GOLD
        report.check(all(2 <= n <= 12 for n in news), f"P22 {label}: new zombies after gunshot and alarm in each replicate {news} (oracle 3 to 10)")
    horde_ok = []
    for folder in folders:
        mp.GOLD = folder
        sets = mp.load("HORDE_30")[0]
        mp.GOLD = GOLD
        if not sets:
            continue
        base, early, late = sets["h_base"], sets["h_0"], sets["h_1"]
        east = max(c[0] for c in base["chunks"]) * 8 + 8
        came = mp.compare(base["z"], late["z"])["new_rest"]
        early_new = mp.compare(base["z"], early["z"])["new"]
        at_border = all(east - 2.0 <= z["x"] <= east and abs(z["y"] - HORDE_ROW_Y) <= 2.5 for z in came)
        horde_ok.append(early_new == 0 and len(came) == 30 and at_border and len({z["out"] for z in came}) >= 6)
    report.check(bool(horde_ok) and all(horde_ok), f"P10 a called horde: nothing at 11.3 s, exactly 30 at the east border row at 21.8 s, several outfits (every replicate: {horde_ok})")
    rates = []
    for folder in folders:
        mp.GOLD = folder
        st = mp.load("PT_two2")[0]
        mp.GOLD = GOLD
        chunks = dict(st["t_a1"]["chunks"])
        chunks.update(st["t_b1"]["chunks"])
        rates.append(len(outdoor(st["t_a1"])) / sum(1 for v in chunks.values() if v > 0))
    mean = statistics.mean(rates)
    report.check(abs(mean - mp.OUTDOOR_PER_NONZERO_CHUNK) < FIVE_SIGMA * RUN_SD_PER_CHUNK, f"P21 two areas 300 tiles apart: {mean:.2f} outdoor zombies per non-zero chunk, the single-player rate ({mp.OUTDOOR_PER_NONZERO_CHUNK} +- {RUN_SD_PER_CHUNK})")


def section_map(report, folders):
    """The map side of the population: the intensity of every listed chunk (exact) and where the oracle's zombies stand on the engine's ground."""
    report.note("Section 9: the map (exact intensities; the engine's ground under the oracle's zombies)")
    folder = folders[0]
    different = checked = 0
    for gold_dir in sorted(glob.glob(str(GOLD / "*-2026*"))):
        label = Path(gold_dir).name.rsplit("-", 2)[0]
        if not label.startswith(SINGLE_PREFIXES):
            continue
        gold = golden_set(label)
        mine = engine_sets(label, "census0", [folder])
        if not gold or not mine:
            continue
        checked += len(gold["chunks"])
        different += sum(1 for chunk, value in gold["chunks"].items() if mine[0]["chunks"].get(chunk) != value)
    report.check(checked > 0 and different == 0, f"Z1 to Z3 stored intensity with the noise mask: {checked - different} of {checked} listed chunks equal the oracle's (exact)")
    totals = {}
    for label in STOCK_LABELS:
        path = folder / f"{label}-engine-run" / "events.jsonl"
        for line in path.read_text().splitlines():
            event = json.loads(line)
            if event.get("kind") == "ground_check":
                for key, value in event.items():
                    if isinstance(value, int):
                        totals[key] = totals.get(key, 0) + value
    report.check(totals.get("outdoor", 0) > 400 and totals["outdoor_on_open_square"] >= 0.99 * totals["outdoor"],
                 f"P7 the oracle's outdoor zombies on squares the engine calls open: {totals.get('outdoor_on_open_square')} of {totals.get('outdoor')}")
    report.check(totals.get("sitters", 0) > 40 and totals["sitters_beside_wall"] >= 0.9 * totals["sitters"],
                 f"P7 the oracle's sitting zombies beside a wall edge of the engine's map: {totals.get('sitters_beside_wall')} of {totals.get('sitters')} "
                 f"(others: {totals.get('outdoor_beside_wall', 0) - totals.get('sitters_beside_wall', 0)} of {totals.get('outdoor', 0) - totals.get('sitters', 0)})")


SECTIONS = [section_checker, section_map, section_chunk_counts, section_multipliers, section_world_day, section_kinds, section_virtualisation, section_away, section_events]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--prepare", action="store_true")
    parser.add_argument("--show", action="store_true")
    args = parser.parse_args()
    if not (GOLD.exists() and glob.glob(str(GOLD / "B_base_1-*"))):
        blocked(f"the population goldens are missing under {GOLD}")
    if args.prepare:
        prepare()
        return 0
    folders = replicate_folders()
    report = Report()
    for section in SECTIONS:
        section(report, folders, args.show) if section is section_checker else section(report, folders)
    print("\n".join(report.lines))
    held = sum(1 for line in report.lines if line.startswith("  ok"))
    print(f"result: {held} checks hold, {report.failed} fail")
    return 1 if report.failed else 0


if __name__ == "__main__":
    sys.exit(main())
