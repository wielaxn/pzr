#!/usr/bin/env python3
"""Comparison of the engine's spawn draw with the oracle's experiment E56 (harness spawn_draw; spec map-extras S4, Q067).

    python3 tools/parity/spawn_draw/compare.py [--engine FILE]
    python3 tools/parity/spawn_draw/compare.py --self-test

Checks (golden files in .local/golden/spawn_draw):
  draw     602 draws from the stock "Muldraugh, KY" list of 10 points: the set of points drawn is the same in the oracle and
           the engine (the first 9 of the list, the 10th never), the oracle's shares and the engine's 602 shares are even
           (chi-square at p = 0.001), the two agree with each other (same test), and the engine's 20,000 draws are within 5
           sigma of even shares on each of the 9 points.
  clean    the same 20,000 draws with the switch quirk-spawn-last-point off reach all 10 points, each within 5 sigma.
  option A the SpawnPoint option " 10701 , 9401 , 2": the four squares are equal, exactly.
  option C an unreadable option "10700,9400": the logged line equals the server's and the squares are points of the list of all
           points of the engine (so are the oracle's); 20,000 fallback draws are within 5 sigma of even shares over all
           points but the last.
  option D the default option "0,0,0": squares are points of the region's list (oracle and engine alike), no log line.
Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import math
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
GOLDEN = ROOT / ".local" / "golden" / "spawn_draw"
ENGINE = engine_out(ROOT) / "spawn_draw.jsonl"
# Chi-square critical values at p = 0.001 by degrees of freedom (standard table).
CHI_SQUARE_P001 = {8: 26.124, 9: 27.877}
SIGMAS = 5.0
LOG_MARKER = "SpawnPoint must be x,y,z"


def read_jsonl(path):
    return [json.loads(t) for t in Path(path).read_text().splitlines() if t.strip()]


def spawn_of(row):
    return tuple(row["spawn"])


def centre(square):
    return (square[0] + 0.5, square[1] + 0.5, float(square[2]))


def chi_square_even(counts, cells):
    """Chi-square of counts (a Counter over `cells`) against equal shares."""
    total = sum(counts[c] for c in cells)
    expected = total / len(cells)
    return sum((counts[c] - expected) ** 2 / expected for c in cells)


def chi_square_two_samples(a, b, cells):
    """Chi-square of two samples over the same cells having one distribution."""
    na, nb = sum(a[c] for c in cells), sum(b[c] for c in cells)
    total = 0.0
    for c in cells:
        pooled = (a[c] + b[c]) / (na + nb)
        for count, n in ((a[c], na), (b[c], nb)):
            expected = pooled * n
            total += (count - expected) ** 2 / expected if expected else 0.0
    return total


def shares_problems(label, counts, cells, draws):
    """Each cell within SIGMAS standard deviations of an even share of `draws`; nothing outside the cells."""
    problems = []
    outside = {k: n for k, n in counts.items() if k not in cells}
    if outside:
        problems.append(f"{label}: drawn outside the expected points: {outside}")
    p = 1 / len(cells)
    sigma = math.sqrt(draws * p * (1 - p))
    for c in cells:
        n = counts.get(c, 0)
        if abs(n - draws * p) > SIGMAS * sigma:
            problems.append(f"{label}: {c} drawn {n} times of {draws}, expected {draws * p:.0f} +/- {SIGMAS * sigma:.0f}")
    return problems


def squares_of(points):
    return [tuple(p) for p in points]


def shares_of(row):
    return Counter({tuple(e["square"]): e["n"] for e in row["counts"]}), row["draws"]


def draw_problems(engine, golden):
    problems = []
    lists = [r for r in engine if r["kind"] == "list"]
    if len(lists) != 1:
        return ["the engine wrote no list of the region's points"]
    points = [centre(p) for p in squares_of(lists[0]["points"])]
    drawable = points[:-1]
    g = Counter(spawn_of(r) for r in golden)
    e = Counter(spawn_of(r) for r in engine if r["kind"] == "draw" and r["case"] == "draw")
    print(f"draw: list of {len(points)} points; oracle {sum(g.values())} draws on {len(g)} points, engine {sum(e.values())} draws on {len(e)}")
    if set(g) != set(drawable):
        problems.append(f"the oracle drew {sorted(set(g))}, the first {len(drawable)} points of the list are {drawable}")
    if set(e) != set(drawable):
        problems.append(f"the engine drew {sorted(set(e))}, the first {len(drawable)} points of the list are {drawable}")
    if sum(g.values()) != 602 or sum(e.values()) != 602:
        problems.append(f"draw counts: oracle {sum(g.values())}, engine {sum(e.values())}, expected 602 each")
    limit = CHI_SQUARE_P001[len(drawable) - 1]
    for label, counts in (("oracle", g), ("engine", e)):
        x = chi_square_even(counts, drawable)
        print(f"draw: {label} chi-square against even shares {x:.1f} (limit {limit})")
        if x > limit:
            problems.append(f"draw: the {label} shares are not even, chi-square {x:.1f} > {limit}")
    x = chi_square_two_samples(g, e, drawable)
    print(f"draw: oracle against engine, chi-square {x:.1f} (limit {limit})")
    if x > limit:
        problems.append(f"draw: the oracle and engine shares differ, chi-square {x:.1f} > {limit}")
    for case, cells in (("faithful", drawable), ("clean", points)):
        rows = [r for r in engine if r["kind"] == "shares" and r["case"] == case]
        if len(rows) != 1:
            problems.append(f"no shares line for {case}")
            continue
        counts, draws = shares_of(rows[0])
        counts = Counter({centre(k): n for k, n in counts.items()})
        problems += shares_problems(case, counts, cells, draws)
        print(f"{case}: {draws} draws over {len(cells)} points, {len(counts)} reached")
    return problems


def option_a_problems(engine, golden):
    got = [spawn_of(r) for r in engine if r["kind"] == "draw" and r["case"] == "option_A"]
    want = [spawn_of(r) for r in golden]
    print(f"option A: oracle {want}, engine {got}")
    problems = [] if got == want and len(want) == 4 else [f"option A: oracle {want}, engine {got}"]
    bad = [r for r in engine if r["kind"] == "draw" and r["case"] == "option_A" and r["problems"]]
    return problems + ([f"option A logged {bad[0]['problems']}"] if bad else [])


def option_c_problems(engine, golden, log_lines):
    problems = []
    all_points = [r for r in engine if r["kind"] == "all_points"]
    if len(all_points) != 1:
        return ["the engine wrote no list of all points"]
    points = [centre(p) for p in squares_of(all_points[0]["points"])]
    want_messages = {line[line.index(LOG_MARKER):] for line in log_lines if LOG_MARKER in line}
    rows = [r for r in engine if r["kind"] == "draw" and r["case"] == "option_C"]
    got_messages = {m for r in rows for m in r["problems"]}
    print(f"option C: log {sorted(want_messages)}, engine {sorted(got_messages)}")
    if len(want_messages) != 1 or got_messages != want_messages or any(len(r["problems"]) != 1 for r in rows):
        problems.append(f"option C: the server logged {sorted(want_messages)}, the engine {sorted(got_messages)}")
    for label, spawns in (("oracle", [spawn_of(r) for r in golden]), ("engine", [spawn_of(r) for r in rows])):
        outside = [s for s in spawns if s not in points]
        if outside or len(spawns) != 4:
            problems.append(f"option C: the {label} squares {outside} are not points of the list of all points ({len(spawns)} draws)")
    fallback = [r for r in engine if r["kind"] == "shares" and r["case"] == "fallback_faithful"]
    if len(fallback) != 1:
        return problems + ["no fallback shares line"]
    counts, draws = shares_of(fallback[0])
    counts = Counter({centre(k): n for k, n in counts.items()})
    problems += shares_problems("fallback", counts, points[:-1], draws)
    print(f"option C: {len(points)} points in all, fallback {draws} draws reached {len(counts)}")
    return problems


def option_d_problems(engine, golden, listed):
    points = [centre(p) for p in squares_of(listed)]
    rows = [r for r in engine if r["kind"] == "draw" and r["case"] == "option_D"]
    problems = []
    for label, spawns in (("oracle", [spawn_of(r) for r in golden]), ("engine", [spawn_of(r) for r in rows])):
        outside = [s for s in spawns if s not in points[:-1]]
        if outside or len(spawns) != 4:
            problems.append(f"option D: the {label} squares {outside} are not among the drawable points of the region ({len(spawns)} draws)")
    if any(r["problems"] for r in rows):
        problems.append("option D: the engine logged a problem for the default option")
    print(f"option D: oracle {len(golden)} and engine {len(rows)} draws within the region's list")
    return problems


def run(engine, golden_dir):
    golden = {name: read_jsonl(golden_dir / f"{name}.jsonl") for name in ("draw", "option_A", "option_C", "option_D")}
    log_lines = (golden_dir / "option_C_server_log.txt").read_text().splitlines()
    lists = [r for r in engine if r["kind"] == "list"]
    if not lists:
        return ["the engine wrote no list of the region's points"]
    problems = draw_problems(engine, golden["draw"])
    problems += option_a_problems(engine, golden["option_A"])
    problems += option_c_problems(engine, golden["option_C"], log_lines)
    problems += option_d_problems(engine, golden["option_D"], lists[0]["points"])
    return problems


def self_test():
    cells = [(float(i), 0.0, 0.0) for i in range(9)]
    even = Counter({c: 67 for c in cells})
    assert chi_square_even(even, cells) == 0
    assert chi_square_even(Counter({**even, cells[0]: 0, cells[1]: 134}), cells) > CHI_SQUARE_P001[8]
    assert chi_square_two_samples(even, even, cells) == 0
    skewed = Counter({c: 20 for c in cells[:8]})
    skewed[cells[8]] = 440
    assert chi_square_two_samples(even, skewed, cells) > CHI_SQUARE_P001[8]
    assert shares_problems("t", Counter({c: 2000 for c in cells}), cells, 18000) == []
    assert shares_problems("t", Counter({**{c: 2000 for c in cells[:8]}, cells[8]: 1500}), cells, 18000)
    assert shares_problems("t", Counter({**{c: 2000 for c in cells}, (9.0, 9.0, 9.0): 5}), cells, 18000)
    assert centre((1, 2, 3)) == (1.5, 2.5, 3.0)
    print("self-test OK: even shares pass; a missing point, a skew, a point outside the set and differing samples are found")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine", type=Path, default=ENGINE)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    problems = run(read_jsonl(args.engine), GOLDEN)
    for p in problems:
        print("PROBLEM", p)
    print("PASS" if not problems else "FAIL")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
