#!/usr/bin/env python3
"""Exact comparison of the engine's erosion output with the oracle dumps (harness data_erosion; spec/data/erosion.md).

    python3 tools/parity/data_erosion/compare.py --write-inputs            writes the file the engine probe reads
    python3 tools/parity/data_erosion/compare.py [--engine FILE] [--checks 0,A,B,C,D,E,F] [--show N] [--json OUT]
    python3 tools/parity/data_erosion/compare.py --write-ideal FILE        the lines a perfect engine would write (debugging)
    python3 tools/parity/data_erosion/compare.py --self-test

Checks (spec "Harness"): 0 prepare step and committed tables, A position numbers, B soil classes covered, C the square step,
D calendar, E clock, F the unexplained miss. The goldens are the research dumps under `.local/golden/erosion/` (class B, not
committed); the engine's file format is in README.md. Exit status 0 only when every selected check has no difference and no
harness problem. Python 3.11+, standard library only.
"""
import argparse
import collections
import json
import re
import sys
import tempfile
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import erosion_checks as checks  # noqa: E402
import erosion_golden as gold  # noqa: E402

ALL_CHECKS = ("0", "A", "B", "C", "D", "E", "F")
CASE_PATTERN = re.compile(r'"case"\s*:\s*"([^"]*)"')
KIND_PATTERN = re.compile(r'"kind"\s*:\s*"(\w+)"')
SOIL_SAMPLE_GROUP = "soil_samples_position"


def scenario():
    return tomllib.loads((HERE / "scenario.toml").read_text())


def engine_paths():
    section = scenario()["engine"]
    return gold.ROOT / section["input"], gold.ROOT / section["output"]


def working_table(cache=gold.CACHE_FILE, golden=gold.GOLDEN_DIR):
    """The draw table the inputs are made with: the prepare step's file when it is right, else the oracle's own dump."""
    data = cache.read_bytes() if cache.is_file() else b""
    if len(data) == checks.EXPECTED_TABLE_SIZE:
        return data
    return gold.golden_table_bytes(golden)


def all_cases(groups, table, golden):
    """CaseExpect objects of every dump the groups name, and the two synthetic cases of check F."""
    cases = [gold.CaseExpect(name, flags, table, golden) for name, flags in sorted(gold.case_checks(groups, golden).items())]
    return cases + gold.miss_cases(table, golden)


# ---- the engine's file -----------------------------------------------------------------------------------------------

class EngineOutput:
    """Lines of the engine's file: square and chunk lines kept as text by case, calendar and clock lines parsed."""

    def __init__(self, lines):
        self.by_case = collections.defaultdict(list)
        self.calendar, self.clock = {}, {}
        for text in lines:
            if not text.strip():
                continue
            kind = KIND_PATTERN.search(text)
            kind = kind.group(1) if kind else None
            if kind in ("square", "chunk"):
                case = CASE_PATTERN.search(text)
                if case:
                    self.by_case[case.group(1)].append(text)
            elif kind == "calendar":
                line = json.loads(text)
                self.calendar[(line["temperature"], line["year"])] = line
            elif kind == "clock":
                line = json.loads(text)
                self.clock[line["combo"]] = line

    @classmethod
    def read(cls, path):
        with open(path) as handle:
            return cls(handle)


# ---- running the checks ----------------------------------------------------------------------------------------------

def group_problems(groups, cases, tallies):
    """The harness's own scope and count rules against the spec's counts in cases.tsv."""
    by_name = {c.name: c for c in cases}
    for group in groups:
        members = [by_name[n] for n in group.dumps(gold.GOLDEN_DIR)] if gold.GOLDEN_DIR.is_dir() else []
        if not members:
            tallies[group.checks[0]].problem(f"group {group.name}: no dump matches {group.patterns}")
            continue
        if group.checks == "A":
            squares, chunks = sum(len(c.squares) for c in members), sum(len(c.chunks) for c in members)
            found = (squares, chunks)
            wanted = (group.squares, group.chunks)
        else:
            found = (sum(c.compared_steps() for c in members), sum(c.out_of_scope() for c in members))
            wanted = (group.squares, group.out_of_scope)
        if found != wanted:
            tallies[group.checks[0]].problem(f"group {group.name}: the dumps give {found}, the spec says {wanted}")


def run_cases(cases, engine, selected, tallies):
    soil_seen = collections.Counter()
    for case in cases:
        if not set(case.checks) & {"A", "C", "F"}:
            continue
        if case.checks != "F" or "F" in selected:
            checks.compare_case(case, engine.by_case.get(case.name, []), tallies["A"], tallies["C"], tallies["F"])
        for numbers in case.chunks.values() if case.name.startswith("u_b") else ():
            soil_seen[numbers["soil"]] += 1
    checks.soil_class_problems(tallies["B"], soil_seen)
    wall_vines = tallies["C"].counts["wall vine records dropped"]
    if "C" in selected and wall_vines != checks.EXPECTED_WALL_VINES:
        tallies["C"].problem(f"{wall_vines} wall vine records dropped, the spec says {checks.EXPECTED_WALL_VINES}")


def run_checks(selected, engine_path, golden, cache, groups):
    tallies = {name: checks.Tally(name) for name in ALL_CHECKS}
    table = working_table(cache, golden)
    if "0" in selected:
        tallies["0"], table = checks.check_zero(golden, cache)
    needs_cases = selected & {"A", "B", "C", "F"}
    cases = all_cases(groups, table, golden) if needs_cases else []
    engine = None
    if selected - {"0", "B"}:
        if not engine_path.is_file():
            raise SystemExit(f"engine output {engine_path} is missing: run the probe first (README.md); or select --checks 0,B")
        engine = EngineOutput.read(engine_path)
    if needs_cases:
        run_cases(cases, engine or EngineOutput([]), selected, tallies)
        group_problems(groups, cases, tallies)
        checks.miss_problems(cases[-2:], tallies["F"])
    if "D" in selected:
        checks.compare_calendar(checks.expected_calendar(golden), engine.calendar, tallies["D"])
        tallies["D"].counts["calendar dumps"] = len(checks.TEMPERATURES)
    if "E" in selected:
        checks.compare_clock(checks.read_clock_cases(golden), engine.clock, tallies["E"])
    return {name: tallies[name] for name in ALL_CHECKS if name in selected}


TITLES = {"0": "prepare step and tables", "A": "position numbers", "B": "soil classes covered", "C": "square step",
          "D": "calendar", "E": "clock", "F": "the unexplained miss"}


def report(tallies, show):
    failed = False
    for name, tally in tallies.items():
        status = "FAIL" if tally.failed() else "ok"
        counts = ", ".join(f"{k} {v}" for k, v in sorted(tally.counts.items()) if k != "differences" and not k.startswith("differences in"))
        print(f"check {name} ({TITLES[name]}): {status}; differences {tally.counts['differences']}; {counts}")
        for kind, number in sorted((k, v) for k, v in tally.counts.items() if k.startswith("differences in")):
            print(f"    {kind}: {number}")
        for text in tally.differences[:show]:
            print(f"    DIFF {text}")
        for text in tally.problems:
            print(f"    PROBLEM {text}")
        failed = failed or tally.failed()
    print("data_erosion:", "FAIL" if failed else "PASS")
    return 1 if failed else 0


# ---- the inputs and the ideal engine ------------------------------------------------------------------------------------

def write_lines(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    count = 0
    with open(path, "w") as handle:
        for line in lines:
            handle.write(line + "\n")
            count += 1
    return count


def all_input_lines(cases, golden):
    for case in cases:
        yield from gold.input_lines(case)
    yield from checks.calendar_input_lines()
    yield from checks.clock_input_lines(golden)


def all_ideal_lines(cases, golden):
    for case in cases:
        yield from gold.ideal_lines(case)
    yield from checks.ideal_calendar_lines(golden)
    yield from checks.ideal_clock_lines(golden)


# ---- self-test ---------------------------------------------------------------------------------------------------------

def self_test():
    golden, groups = gold.GOLDEN_DIR, gold.read_groups()
    table = gold.golden_table_bytes(golden)
    mixed = {"a_default": "A", "inject1": "AC", "k1_8_4": "C"}
    cases = [gold.CaseExpect(name, flags, table, golden) for name, flags in mixed.items()] + gold.miss_cases(table, golden)
    lines = {case.name: list(gold.ideal_lines(case)) for case in cases}
    assert all(lines.values()), "every case must have lines"
    assert clean(cases, lines).failed() is False, "an engine equal to the golden must pass"
    self_test_mutations(cases, lines)
    self_test_engine_file(cases, golden, groups)
    self_test_parsing()
    self_test_calendar_and_clock(golden)
    self_test_prepare(table, golden)
    print("self-test OK: identical passes; a changed record, object, attached picture, float (one ulp), chunk number, missing and "
          "unrequested square, season id, season day, clock value, damaged cache file and a draw table of the wrong hash are found; "
          "a float written with more digits, a changed picture on a map object and wall vine records are not differences")
    return 0


def clean(cases, lines):
    tallies = [checks.Tally(n) for n in "ACF"]
    for case in cases:
        checks.compare_case(case, lines[case.name], *tallies)
    merged = checks.Tally("all")
    for tally in tallies:
        merged.merge(tally)
    return merged


def changed(lines, case_name, index, edit):
    copy = {name: list(texts) for name, texts in lines.items()}
    entry = json.loads(copy[case_name][index])
    edit(entry)
    copy[case_name][index] = json.dumps(entry)
    return copy


def line_index(lines, case_name, test):
    return next(i for i, text in enumerate(lines[case_name]) if test(json.loads(text)))


def expect_difference(cases, lines, label):
    tally = clean(cases, lines)
    assert tally.counts[f"differences in {label}"] >= 1, (label, dict(tally.counts))
    return tally


def self_test_mutations(cases, lines):
    case = "inject1"
    grown = line_index(lines, case, lambda d: d["kind"] == "square" and d.get("records") and any(d["attached"]))
    expect_difference(cases, changed(lines, case, grown, lambda d: d["records"][0].__setitem__(1, d["records"][0][1] + 1)), "C square records")
    expect_difference(cases, changed(lines, case, grown, lambda d: d["objects"].append("x")), "C square objects")
    victim = next(i for i, p in enumerate(json.loads(lines[case][grown])["attached"]) if p)
    expect_difference(cases, changed(lines, case, grown, lambda d: d["attached"][victim].append("e_zz")), "C square attached pictures")
    map_object = line_index(lines, case, lambda d: d["kind"] == "square" and d.get("objects") and not d["records"])
    tally = clean(cases, changed(lines, case, map_object, lambda d: d["attached"].__setitem__(0, ["map_blend"])))
    assert not tally.failed(), "an attached picture on a map object is not compared"
    square = line_index(lines, "a_default", lambda d: d["kind"] == "square")
    one_ulp = lambda d: d.__setitem__("noise", gold.f32(d["noise"] * (1 + 2 ** -22)))
    expect_difference(cases, changed(lines, "a_default", square, one_ulp), "A square noise")
    widened = lambda d: d.__setitem__("noise", gold.f32(d["noise"]))
    assert not clean(cases, changed(lines, "a_default", square, widened)).failed(), "the same 32-bit float with more digits must pass"
    expect_difference(cases, changed(lines, "a_default", square, lambda d: d.__setitem__("r", (d["r"] + 1) % 100)), "A square r")
    chunk = line_index(lines, "a_default", lambda d: d["kind"] == "chunk")
    expect_difference(cases, changed(lines, "a_default", chunk, lambda d: d.__setitem__("soil", (d["soil"] + 1) % 12)), "A chunk soil")
    without = {name: list(texts) for name, texts in lines.items()}
    del without["a_default"][square]
    expect_difference(cases, without, "A square e")
    extra = {name: list(texts) for name, texts in lines.items()}
    extra["a_default"].append(json.dumps({"kind": "square", "case": "a_default", "x": -1, "y": -1}))
    expect_difference(cases, extra, "unrequested square")
    ext1 = lines["miss_exterior1"]
    no_tree = changed(lines, "miss_exterior1", 0, lambda d: d.__setitem__("records", []))
    expect_difference(cases, no_tree, "F square records")
    assert json.loads(ext1[0])["records"][0][0] == "tree" and json.loads(lines["miss_exterior0"][0])["records"] == []


def self_test_engine_file(cases, golden, groups):
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "engine.jsonl"
        write_lines(path, all_ideal_lines(cases, golden))
        engine = EngineOutput.read(path)
        assert set(engine.by_case) == {c.name for c in cases}, engine.by_case.keys()
        assert len(engine.calendar) == len(checks.TEMPERATURES) * 91 and len(engine.clock) == 8
        tallies = checks.Tally("D"), checks.Tally("E")
        checks.compare_calendar(checks.expected_calendar(golden), engine.calendar, tallies[0])
        checks.compare_clock(checks.read_clock_cases(golden), engine.clock, tallies[1])
        assert not any(t.failed() for t in tallies), [t.differences for t in tallies]
        inputs = Path(folder) / "input.jsonl"
        write_lines(inputs, all_input_lines(cases, golden))
        records = [json.loads(t) for t in inputs.read_text().splitlines()]
        assert {r["kind"] for r in records} == {"case", "chunk", "calendar", "clock"}
        only_position = next(r for r in records if r["kind"] == "chunk" and r["case"] == "a_default")
        assert all(set(s) == {"x", "y"} for s in only_position["squares"]), "a position-only case sends only coordinates"
        stepped = next(r for r in records if r["kind"] == "chunk" and r["case"] == "inject1")
        full = {"x", "y", "pre", "ext", "e", "soil", "r"}
        assert any(set(s) == full for s in stepped["squares"]) and all(set(s) in (full, {"x", "y"}) for s in stepped["squares"])


def self_test_parsing():
    records, dropped = gold.parse_records("NatureTrees|gameObj=5;maxStage=3;spawnTime=0/WallVines|gameObj=1;spawnTime=0/"
                                          "NaturePlants|gameObj=2;spawnTime=40/NatureGeneric|gameObj=4;maxStage=2;notGrass=false;spawnTime=0")
    assert dropped == 1 and records == [["tree", 5, 3, 0], ["plant", 2, 0, 40], ["grass", 4, 2, 0]], (records, dropped)
    assert gold.in_scope("blends_natural_01_37|blends_grassoverlays_01_44")
    assert not gold.in_scope("blends_natural_01_37|e_dogwood_1_3~Dogwood")
    assert not gold.in_scope("blends_natural_01_37|f_flowerbed_1_0") and not gold.in_scope("blends_street_01_55")
    assert gold.pick(10, 101) == 10 and gold.pick(99, 11) == 10 and gold.pick(0, 5) == 0
    assert gold.eroded_attached(["blends_natural_01_1", "e_x_1~X"], "|a+b") == {1: ["a", "b"]}


def self_test_calendar_and_clock(golden):
    expected = checks.expected_calendar(golden)
    ideal = {(t, y): json.loads(next(iter([l for l in checks.ideal_calendar_lines(golden)
                                          if f'"temperature":{t},"year":{y},' in l]))) for t in (3,) for y in (1970, 1971)}
    engine = {(t, y): dict(v) for (t, y), v in ideal.items()}
    tally = checks.Tally("D")
    checks.compare_calendar({3: {y: expected[3][y] for y in (1970, 1971)}}, engine, tally)
    assert tally.counts["differences in D season"] == 0 and tally.counts["dates at Temperature 3"] == 730
    engine[(3, 1970)]["season"] = list(engine[(3, 1970)]["season"])
    engine[(3, 1970)]["season"][100] ^= 1
    engine[(3, 1971)]["day"] = list(engine[(3, 1971)]["day"])
    engine[(3, 1971)]["day"][5] += 1
    tally = checks.Tally("D")
    checks.compare_calendar({3: {y: expected[3][y] for y in (1970, 1971)}}, engine, tally)
    assert tally.counts["differences in D season"] == 1 and tally.counts["differences in D day"] == 1, dict(tally.counts)
    rows = checks.calendar_tsv_rows({1970: expected[3][1970]})
    assert rows[1970] == ["02-04", "04-08", "09-02", "10-29"], rows
    cases = checks.read_clock_cases(golden)
    engine = {c: {"start": r["etick"], "after1": r["after1"], "after288": r["after288"]} for c, _, r in cases}
    engine[cases[3][0]]["after1"] += 1
    tally = checks.Tally("E")
    checks.compare_clock(cases, engine, tally)
    assert tally.counts["differences"] == 1 and cases[3][1] == {"TimeSinceApo": 2, "ErosionSpeed": 4, "ErosionDays": 50}, cases[3]


def self_test_prepare(table, golden):
    with tempfile.TemporaryDirectory() as folder:
        cache = Path(folder) / "draw-table.bin"
        cache.write_bytes(table)
        tally, _ = checks.check_zero(golden, cache)
        assert not tally.failed(), tally.problems
        cache.write_bytes(table[:-1] + bytes([table[-1] ^ 1]))
        tally, _ = checks.check_zero(golden, cache)
        assert any("SHA-256" in p for p in tally.problems), tally.problems
        cache.write_bytes(table[:100])
        tally, _ = checks.check_zero(golden, cache)
        assert any("bytes, expected" in p for p in tally.problems)
        tally, _ = checks.check_zero(golden, Path(folder) / "missing.bin")
        assert any("tools/erosion_prepare.py" in p for p in tally.problems)


# ---- command line -------------------------------------------------------------------------------------------------------

def main(argv):
    default_input, default_output = engine_paths()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--write-inputs", action="store_true", help="write the engine probe's input file and stop")
    ap.add_argument("--write-ideal", type=Path, metavar="FILE", help="write the lines a perfect engine would write and stop")
    ap.add_argument("--input", type=Path, default=default_input, help="engine input file (default from scenario.toml)")
    ap.add_argument("--engine", type=Path, default=default_output, help="engine output file (default from scenario.toml)")
    ap.add_argument("--golden", type=Path, default=gold.GOLDEN_DIR, help="folder of the oracle dumps")
    ap.add_argument("--cache", type=Path, default=gold.CACHE_FILE, help="the prepare step's draw table file")
    ap.add_argument("--checks", default=",".join(ALL_CHECKS), help="checks to run, comma separated (default all)")
    ap.add_argument("--show", type=int, default=checks.SHOWN_DIFFERENCES, help="differences printed per check")
    ap.add_argument("--json", type=Path, help="write the counts of every check to this file")
    args = ap.parse_args(argv)
    if args.self_test:
        return self_test()
    selected = set(args.checks.split(","))
    if not selected <= set(ALL_CHECKS):
        raise SystemExit(f"unknown check in --checks {args.checks}; known: {','.join(ALL_CHECKS)}")
    groups = gold.read_groups()
    if args.write_inputs or args.write_ideal:
        cases = all_cases(groups, working_table(args.cache, args.golden), args.golden)
        if args.write_inputs:
            print(f"wrote {write_lines(args.input, all_input_lines(cases, args.golden))} lines to {args.input}")
        if args.write_ideal:
            print(f"wrote {write_lines(args.write_ideal, all_ideal_lines(cases, args.golden))} lines to {args.write_ideal}")
        return 0
    tallies = run_checks(selected, args.engine, args.golden, args.cache, groups)
    if args.json:
        args.json.write_text(json.dumps({n: {"counts": dict(t.counts), "problems": t.problems} for n, t in tallies.items()}, indent=1))
    return report(tallies, args.show)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
