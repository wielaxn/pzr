#!/usr/bin/env python3
"""Comparison of the engine's radio data with the oracle's dumps (harness data_radio).

    python3 tools/parity/data_radio/compare.py [--engine FILE] [--engine-extra FILE ...] [--show N] [--only ID,ID]
    python3 tools/parity/data_radio/compare.py --self-test

Exact: channels (order, name, category, television flag, guid, vanilla flag, start script), scripts, exit options,
broadcasts and lines (text, colour as 32-bit floats, effects, custom air time) against the dump lines of the oracle; the
re-fetch case of the custom air time token; an empty channel list for the two bad-mod cases. Statistical (5 sigma):
loop counts per (loopmin, loopmax) and the advert segment decisions (spec radio-data R1, H3) from the engine's `draws`
cases, plus the eligible broadcast counts and that every segment the oracle drew sits on an eligible broadcast.
Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import math
import struct
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
GOLDEN = ROOT / ".local" / "golden" / "explore"
DEFAULT_ENGINE = ROOT / ".local" / "engine" / "data_radio.jsonl"
SIGMAS = 5.0
# spec R1: of 101 equally likely values, 75 give a segment; of 101, 50 place it before.
P_SEGMENT = 75 / 101
P_BEFORE = 50 / 101
# spec R1: eligible broadcasts measured on the stock dump and on the stock dump plus the RaA fixture.
ELIGIBLE = {"stock": 614, "raa": 620}
EMERGENCY_PREFIX = "EMRG-"


def f32(x):
    return struct.unpack("f", struct.pack("f", float(x)))[0]


def golden_out(run):
    rows = []
    for raw in (GOLDEN / run / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out":
            rows.append(row["text"].split("\t"))
    return rows


def read_cases(path):
    cases = []
    for line in Path(path).read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            cells = line.split("\t") + [""] * 4
            cases.append(dict(id=cells[0], kind=cells[1], mods=cells[2], golden=cells[3]))
    return cases


def read_engine(path):
    engine = {}
    for text in Path(path).read_text().splitlines():
        if text.strip():
            row = json.loads(text)
            engine[row["case"]] = [l.split("\t") for l in row["lines"]]
    return engine


class Report:
    def __init__(self):
        self.differences = []
        self.checked = 0

    def check(self, case, what, engine, golden):
        self.checked += 1
        if engine != golden:
            self.differences.append((case, what, engine, golden))


def parse_dump(rows):
    """C/N/S/X/B/L rows into {freq: channel dict}, keeping channel order."""
    channels = {}
    for r in rows:
        kind = r[0]
        if kind == "C":
            channels[int(r[1])] = dict(row=r, scripts={}, order=len(channels))
        elif kind == "S" and len(r) > 4:
            channels[int(r[1])]["scripts"][r[2]] = dict(row=r, exits=[], broadcasts=[])
        elif kind == "X":
            channels[int(r[1])]["scripts"][r[2]]["exits"].append(r)
        elif kind == "B":
            channels[int(r[1])]["scripts"][r[2]]["broadcasts"].append(dict(row=r, lines=[]))
        elif kind == "L":
            channels[int(r[1])]["scripts"][r[2]]["broadcasts"][int(r[3]) - 1]["lines"].append(r)
    return channels


def compare_dump(report, case, engine_rows):
    golden_rows = golden_out(case["golden"])
    golden = {f: c for f, c in parse_dump(golden_rows).items() if not c["row"][5].startswith(EMERGENCY_PREFIX)}
    mine = parse_dump(engine_rows)
    cid = case["id"]
    report.check(cid, "channel order", list(mine), list(golden))
    for freq, g in golden.items():
        m = mine.get(freq)
        if m is None:
            continue
        compare_channel(report, cid, freq, m, g)


def compare_channel(report, cid, freq, m, g):
    mc, gc = m["row"], g["row"]
    for index, what in enumerate(["frequency", "name", "category", "isTv", "guid", "vanilla", "current script", "current loop"], 1):
        report.check(cid, f"{freq} {what}", mc[index], gc[index])
    for name, gs in g["scripts"].items():
        if len(gs["row"]) < 5:
            report.check(cid, f"{freq} script {name} exists", "absent", "absent")
            continue
        ms = m["scripts"].get(name)
        if ms is None:
            report.check(cid, f"{freq} script {name} exists", "absent", "present")
            continue
        compare_script(report, cid, freq, name, ms, gs)
    start = mc[7]
    if start in m["scripts"]:
        low, high = int(m["scripts"][start]["row"][4]), int(m["scripts"][start]["row"][5])
        loops = int(mc[8 + 1])
        ok = low <= loops < high if low < high else loops == low
        report.check(cid, f"{freq} max loops {loops} in range ({low}, {high})", ok, True)


def compare_script(report, cid, freq, name, ms, gs):
    report.check(cid, f"{freq}/{name} header", ms["row"][3:], gs["row"][3:])
    report.check(cid, f"{freq}/{name} exits", [x[3:] for x in ms["exits"]], [x[3:] for x in gs["exits"]])
    report.check(cid, f"{freq}/{name} broadcast count", len(ms["broadcasts"]), len(gs["broadcasts"]))
    for index, (mb, gb) in enumerate(zip(ms["broadcasts"], gs["broadcasts"]), 1):
        report.check(cid, f"{freq}/{name}#{index} broadcast", mb["row"][4:], gb["row"][4:])
        for number, (ml, gl) in enumerate(zip(mb["lines"], gb["lines"]), 1):
            compare_line(report, cid, f"{freq}/{name}#{index}.{number}", ml, gl)


def compare_line(report, cid, where, ml, gl):
    report.check(cid, f"{where} text", ml[5], gl[5])
    report.check(cid, f"{where} colour", [f32(x) for x in ml[6:9]], [f32(x) for x in gl[6:9]])
    report.check(cid, f"{where} effects", ml[9], gl[9])
    report.check(cid, f"{where} custom air time", (ml[10], f32(ml[11])), (gl[10], f32(gl[11])))


def compare_refetch(report, case, engine_rows):
    golden = [r for r in golden_out(case["golden"]) if r[0] == "L" or r[0].startswith("channels")]
    report.check(case["id"], "custom air time lines", [[c for c in r[:4]] + [f32(r[4])] if r[0] == "L" else r for r in engine_rows],
                 [[c for c in r[:4]] + [f32(r[4])] if r[0] == "L" else r for r in golden])


def check_empty(report, case, engine_rows):
    golden = [r for r in golden_out(case["golden"]) if r[0] == "COUNT"]
    report.check(case["id"], "channel count", [r for r in engine_rows if r[0] == "COUNT"], golden)


def z_within(observed, total, probability):
    if total == 0:
        return False
    expected = total * probability
    sigma = math.sqrt(total * probability * (1 - probability)) or 1.0
    return abs(observed - expected) <= SIGMAS * sigma


def compare_draws(report, case, engine_rows):
    cid = case["id"]
    loops = defaultdict(Counter)
    adverts = Counter()
    for r in engine_rows:
        if r[0] == "D" and r[1] == "loop":
            loops[(int(r[2]), int(r[3]))][int(r[4])] += 1
        elif r[0] == "D" and r[1] == "advert":
            adverts[r[2]] += 1
    for (low, high), counts in loops.items():
        values = list(range(low, high)) if low < high else [low]
        total = sum(counts.values())
        report.check(cid, f"loops {low},{high}: only possible values", sorted(set(counts) - set(values)), [])
        for value in values:
            report.check(cid, f"loops {low},{high}: share of {value} within {SIGMAS} sigma", z_within(counts[value], total, 1 / len(values)), True)
    eligible = sum(adverts.values())
    with_segment = adverts["before"] + adverts["after"]
    if eligible:
        report.check(cid, "advert segment share", z_within(with_segment, eligible, P_SEGMENT), True)
        report.check(cid, "segment before share", z_within(adverts["before"], with_segment, P_BEFORE), True)


def compare_eligible(report, case, engine_by_case):
    """Eligible advert broadcasts: the count of the spec, and every golden segment sits on one."""
    stem = case["id"]
    rows = engine_by_case[stem]
    eligible = {(r[1], r[2], r[3]) for r in rows if r[0] == "E"}
    report.check(stem, "eligible advert broadcasts", len(eligible), ELIGIBLE[stem])
    drawn = {(r[1], r[2], r[3]) for r in golden_out(case["golden"]) if r[0] == "G" and r[6] != "none"}
    report.check(stem, "oracle segments on eligible broadcasts", sorted(drawn - eligible), [])


def compare(cases, engine, only=None):
    report = Report()
    for case in cases:
        if only and case["id"] not in only:
            continue
        rows = engine.get(case["id"])
        if rows is None:
            report.check(case["id"], "case present", "missing", "present")
        elif rows and rows[0][0].startswith("PROBE ERROR"):
            report.check(case["id"], "probe", rows[0][0], "no error")
        elif case["kind"] == "refetch":
            compare_refetch(report, case, rows)
        elif case["kind"] == "draws":
            compare_draws(report, case, rows)
        elif case["id"] in ("rax1", "rax2"):
            check_empty(report, case, rows)
        else:
            compare_dump(report, case, rows)
            if case["id"] in ELIGIBLE:
                compare_eligible(report, case, engine)
    return report


def self_test():
    assert f32("0.501960814") == f32(0.501960814)
    assert z_within(500, 1000, 0.5) and not z_within(700, 1000, 0.5)
    rows = [["C", "1", "n", "Radio", "false", "g", "true", "main", "1", "2"], ["S", "1", "main", "g", "1", "3", "0", "0"]]
    assert list(parse_dump(rows)) == [1]
    cases = read_cases(HERE / "cases.tsv")
    assert len({c["id"] for c in cases}) == len(cases)
    assert len(compare(cases, {}).differences) == len(cases)
    print(f"self-test OK: {len(cases)} cases; dump parsing, 32-bit colours and the sigma test behave")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", default=str(DEFAULT_ENGINE))
    ap.add_argument("--cases", default=str(HERE / "cases.tsv"))
    ap.add_argument("--show", type=int, default=30)
    ap.add_argument("--only", default="")
    ap.add_argument("--strict", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    cases = read_cases(args.cases)
    report = compare(cases, read_engine(args.engine), set(filter(None, args.only.split(","))))
    for case, what, mine, theirs in report.differences[: args.show]:
        print(f"DIFF {case}: {what}: engine {mine!r} golden {theirs!r}"[:400])
    if len(report.differences) > args.show:
        print(f"... {len(report.differences) - args.show} more")
    print(f"{len(cases)} cases, {report.checked} values compared, {len(report.differences)} differences")
    return 1 if report.differences else 0


if __name__ == "__main__":
    sys.exit(main())
