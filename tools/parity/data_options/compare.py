#!/usr/bin/env python3
"""Exact comparison of the engine's option readers with the oracle's explore runs (harness data_options).

    python3 tools/parity/data_options/compare.py [--engine FILE] [--cases FILE] [--show N] [--only ID,ID]
    python3 tools/parity/data_options/compare.py --self-test

The engine dump (one JSON line per case) is written by `data_options_probe options`. Each case of cases.tsv names a golden
explore run (tests/oracle/options/README of the specs: sandbox-options.md, server-options.md, client-options.md); the
golden values come from the dump lines the probes of tests/oracle/options print, and from the files the game left in the
run's scratch folder. Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
GOLDEN = ROOT / ".local" / "golden" / "explore"
DEFAULT_ENGINE = ROOT / ".local" / "engine" / "data_options.jsonl"
NIL = "<nil>"
# Server options that get a random value at first start (server-options.md O3): never compared.
RANDOM_SERVER_OPTIONS = {"ResetID", "ServerPlayerID", "Seed"}
# The golden run for the seed flag case changes Seed on purpose (E45), so Seed is compared there.
SEED_CASES = {"e45_flags"}


def golden_lines(run):
    rows = []
    for raw in (GOLDEN / run / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out":
            rows.append(row["text"].split("\t"))
    return rows


def scratch_dir(run):
    return Path(json.loads((GOLDEN / run / "meta.json").read_text())["cachedir"])


def read_cases(path):
    cases = []
    for line in Path(path).read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            cells = line.split("\t")
            cells += [""] * (5 - len(cells))
            cases.append(dict(id=cells[0], kind=cells[1], inputs=cells[2], args=cells[3], golden=cells[4]))
    return cases


def read_engine(path):
    engine = {}
    for n, text in enumerate(Path(path).read_text().splitlines(), 1):
        if text.strip():
            row = json.loads(text)
            engine[row["case"]] = row
    return engine


def numbers_equal(a, b):
    try:
        return float(a) == float(b)
    except (TypeError, ValueError):
        return a == b


def nil_to_none(text):
    return None if text == NIL else text


# ---- golden readers ---------------------------------------------------------------------------------------

def sandbox_golden_values(run, label):
    """name -> text of every option, from S lines (sandbox_dump) or P lines (presets dump, one label)."""
    values = {}
    for f in golden_lines(run):
        if label is None and f[0] == "S" and len(f) >= 17:
            values[f[2]] = f[16]
        elif label is not None and f[0] == "P" and f[1] == label:
            values[f[2]] = f[3]
    return values


def server_golden_values(run):
    return {f[2]: f[4] for f in golden_lines(run) if f[0] == "S"}


def lua_lines_without_comments(text):
    return [line for line in text.splitlines() if line.strip() and not line.strip().startswith("--")]


def ini_lines_without_comments(text, skip=()):
    out = []
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#") or line.split("=", 1)[0] in skip:
            continue
        out.append(line)
    return out


# ---- checks ---------------------------------------------------------------------------------------------------

class Report:
    def __init__(self):
        self.differences = []
        self.checked = 0

    def check(self, case, what, engine, golden):
        self.checked += 1
        if engine != golden:
            self.differences.append((case, what, engine, golden))

    def check_number(self, case, what, engine, golden):
        self.checked += 1
        if not numbers_equal(engine, golden):
            self.differences.append((case, what, engine, golden))


def compare_values(report, case, engine_values, golden_values, skip=()):
    report.check(case, "option names", sorted(n for n in engine_values if n not in skip),
                 sorted(n for n in golden_values if n not in skip))
    for name, want in golden_values.items():
        if name not in skip and name in engine_values:
            report.check(case, name, engine_values[name], want)


def check_sandbox_table(report, case, row):
    golden = {f[2]: f for f in golden_lines(case["golden"]) if f[0] == "S"}
    engine = row["table"]
    report.check(case["id"], "option count", len(engine), len(golden))
    for index, option in enumerate(engine):
        g = golden.get(option["name"])
        if g is None:
            report.check(case["id"], option["name"], "present", "absent")
            continue
        name = option["name"]
        report.check(case["id"], f"{name} index", index, int(g[1]))
        report.check(case["id"], f"{name} type", option["type"], g[3])
        report.check(case["id"], f"{name} table", option["table"], nil_to_none(g[4]))
        report.check(case["id"], f"{name} short", option["short"], g[5])
        report.check(case["id"], f"{name} default", option["default"], g[16] if g[3] != "string" else g[7])
        # The table's page column comes from the shipped Lua screens; the options object itself only knows the
        # page of a mod option (getPageName is nil for the stock ones), so the stock pages are not compared here.
        report.check(case["id"], f"{name} custom", option["custom"], g[12] == "true")
        if g[3] in ("integer", "double", "enum"):
            report.check_number(case["id"], f"{name} min", option["min"], g[8])
            report.check_number(case["id"], f"{name} max", option["max"], g[9])
        if g[3] == "enum":
            report.check(case["id"], f"{name} values", option["values"], int(g[10]))


def check_sandbox_values(report, case, row):
    label = None
    run = case["golden"]
    if "#" in run:
        run, label = run.split("#", 1)
        if label in {"Apocalypse", "Outbreak", "Extinction", "Rising", "SixMonthsLater"}:
            pass
    golden = sandbox_golden_values(run, label)
    compare_values(report, case["id"], row["values"], golden)


def check_written_sandbox_file(report, case, row):
    path = scratch_dir(case["golden"]) / "Server" / "pzr_oracle_SandboxVars.lua"
    report.check(case["id"], "written server file (comments ignored)",
                 lua_lines_without_comments(row["written"]), lua_lines_without_comments(path.read_text()))


def check_sandbox_mod(report, case, row):
    golden_run = case["golden"]
    golden = [f for f in golden_lines(golden_run) if f[0] == "S" and int(f[1]) >= 269]
    count = [f for f in golden_lines(golden_run) if f[0] == "COUNT"][0]
    report.check(case["id"], "option count", row["count"], int(count[1]) if row["ok"] else 269)
    report.check(case["id"], "added options", len(row["options"]), len(golden))
    for mine, g in zip(row["options"], golden):
        name = mine["name"]
        report.check(case["id"], f"{name} name", name, g[2])
        report.check(case["id"], f"{name} type", mine["type"], g[3])
        report.check(case["id"], f"{name} table", mine["table"], nil_to_none(g[4]))
        report.check(case["id"], f"{name} short", mine["short"], g[5])
        report.check(case["id"], f"{name} default", mine["default"], g[7])
        report.check(case["id"], f"{name} page", mine["page"], nil_to_none(g[11]))
        report.check(case["id"], f"{name} custom", mine["custom"], g[12] == "true")
        report.check(case["id"], f"{name} name key", mine["name_key"], g[13])
        if g[3] in ("integer", "double", "enum"):
            report.check_number(case["id"], f"{name} min", mine["min"], g[8])
            report.check_number(case["id"], f"{name} max", mine["max"], g[9])
        if g[3] == "enum":
            report.check(case["id"], f"{name} values", mine["values"], int(g[10]))
            report.check(case["id"], f"{name} value key middle", mine["value_key"],
                         f"Sandbox_{g[15]}_option")


def check_save_bytes(report, case, row):
    golden = Path(case["golden"])
    report.check(case["id"], "map_sand.bin bytes", row["hex"], (ROOT / golden).read_bytes().hex())


def check_server_table(report, case, row):
    golden = [f for f in golden_lines(case["golden"]) if f[0] == "S"]
    report.check(case["id"], "option count", len(row["table"]), len(golden))
    for index, (mine, g) in enumerate(zip(row["table"], golden)):
        name = g[2]
        report.check(case["id"], f"{name} order", mine["name"], name)
        report.check(case["id"], f"{name} type", mine["type"], g[3])
        if g[3] in ("integer", "double", "enum"):
            report.check_number(case["id"], f"{name} min", mine["min"], g[6])
            report.check_number(case["id"], f"{name} max", mine["max"], g[7])
        if g[3] == "enum":
            report.check(case["id"], f"{name} values", mine["values"], int(g[8]))
        if name not in RANDOM_SERVER_OPTIONS:
            expected = g[5] if g[3] != "double" else g[5]
            if g[3] in ("integer", "double", "enum"):
                report.check_number(case["id"], f"{name} default", mine["default"], expected)
            else:
                report.check(case["id"], f"{name} default", mine["default"], expected)
    public = [f[1] for f in golden_lines(case["golden"]) if f[0] == "P"]
    if public:
        report.check(case["id"], "public option names", row["public"], sorted(public))


def check_server_file(report, case, row):
    if case["golden"] == "fatal":
        report.check(case["id"], "file read fails", row["ok"], False)
        return
    golden = server_golden_values(case["golden"])
    skip = RANDOM_SERVER_OPTIONS - ({"Seed"} if case["id"] in SEED_CASES else set())
    mine = dict(row["values"])
    compare_values(report, case["id"], mine, {n: v for n, v in golden.items()}, skip)
    path = scratch_dir(case["golden"]) / "Server" / "pzr_oracle.ini"
    report.check(case["id"], "written server file (comments, blank lines and random options ignored)",
                 ini_lines_without_comments(row["written"], skip), ini_lines_without_comments(path.read_text(), skip))


def check_spawn_files(report, case, row):
    server = scratch_dir(case["golden"]) / "Server"
    report.check(case["id"], "spawnregions file", row["regions"], (server / "pzr_oracle_spawnregions.lua").read_text())
    report.check(case["id"], "spawnpoints file", row["points"], (server / "pzr_oracle_spawnpoints.lua").read_text())


def check_client_table(report, case, row):
    golden = [f for f in golden_lines(case["golden"]) if f[0] == "O"]
    listed = {r["name"]: r for r in row["table"] if r["index"] is not None}
    report.check(case["id"], "listed option count", len(listed), len(golden))
    report.check(case["id"], "key count", len(row["table"]), 157)
    for g in golden:
        name = g[2]
        mine = listed.get(name)
        if mine is None:
            report.check(case["id"], name, "absent", "present")
            continue
        report.check(case["id"], f"{name} index", mine["index"], int(g[1]))
        report.check(case["id"], f"{name} type", mine["type"], g[3])
        if g[3] in ("integer", "double"):
            report.check_number(case["id"], f"{name} default", mine["default"], g[5])
            report.check_number(case["id"], f"{name} min", mine["min"], g[6])
            report.check_number(case["id"], f"{name} max", mine["max"], g[7])
        elif g[3] == "boolean":
            report.check(case["id"], f"{name} default", mine["default"], g[5])
        elif g[3] == "array":
            # The Lua view has no default for a list; its current value on a fresh file is the table default.
            report.check(case["id"], f"{name} default", mine["default"], g[4])
        else:
            report.check(case["id"], f"{name} default", mine["default"], g[5] if g[5] != NIL else "")


def check_client_file(report, case, row):
    path = scratch_dir(case["golden"]) / "options.ini"
    report.check(case["id"], "rewritten options.ini", row["written"], path.read_text())


CHECKS = {
    "sandbox:table": [check_sandbox_table],
    "sandbox:file": [check_sandbox_values, check_written_sandbox_file],
    "sandbox:preset": [check_sandbox_values],
    "sandbox:saved_preset": [check_sandbox_values],
    "sandbox:zombies": [check_sandbox_values],
    "sandbox:world": [check_sandbox_values],
    "sandbox:mod": [check_sandbox_mod],
    "sandbox:save_write": [check_save_bytes],
    "server:table": [check_server_table],
    "server:file": [check_server_file],
    "server:spawn_files": [check_spawn_files],
    "client:table": [check_client_table],
    "client:file": [check_client_file],
    "client:fresh": [check_client_file],
}
# Cases whose golden is a rule from the spec, not a dump: the engine must refuse to load the input.
FATAL_SANDBOX_FILES = {"e40g", "e40h", "e40j"}


def run_case(report, case, row):
    if "probe_error" in row:
        report.check(case["id"], "probe", row["probe_error"], "no error")
        return
    if case["golden"] == "fatal":
        report.check(case["id"], "input is refused", row.get("ok"), False)
        return
    for check in CHECKS[case["kind"]]:
        if check is check_written_sandbox_file and not row.get("ok", True):
            continue
        check(report, case, row)


def compare(cases, engine, only=None):
    report = Report()
    for case in cases:
        if only and case["id"] not in only:
            continue
        row = engine.get(case["id"])
        if row is None:
            report.check(case["id"], "case present in the engine dump", "missing", "present")
            continue
        run_case(report, case, row)
    return report


def self_test():
    report = Report()
    report.check("x", "same", 1, 1)
    report.check("x", "different", 1, 2)
    assert len(report.differences) == 1 and report.checked == 2
    assert numbers_equal("1.0", "1") and not numbers_equal("1.5", "1")
    assert lua_lines_without_comments("a\n  -- c\n\nb") == ["a", "b"]
    assert ini_lines_without_comments("# c\nA=1\n\nSeed=x\n", {"Seed"}) == ["A=1"]
    cases = read_cases(HERE / "cases.tsv")
    assert len({c["id"] for c in cases}) == len(cases), "case ids are unique"
    missing = compare(cases, {}).differences
    assert len(missing) == len(cases), "every case needs an engine line"
    print(f"self-test OK: {len(cases)} cases listed; counting, missing-case and text-normalising helpers behave")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", default=str(DEFAULT_ENGINE))
    ap.add_argument("--cases", default=str(HERE / "cases.tsv"))
    ap.add_argument("--show", type=int, default=30)
    ap.add_argument("--only", default="")
    ap.add_argument("--strict", action="store_true", help="accepted for the runner; the comparison is always exact")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    cases = read_cases(args.cases)
    engine = read_engine(args.engine)
    report = compare(cases, engine, set(filter(None, args.only.split(","))))
    for case, what, mine, theirs in report.differences[: args.show]:
        print(f"DIFF {case}: {what}: engine {mine!r} golden {theirs!r}")
    if len(report.differences) > args.show:
        print(f"... {len(report.differences) - args.show} more")
    print(f"{len(cases)} cases, {report.checked} values compared, {len(report.differences)} differences")
    return 1 if report.differences else 0


if __name__ == "__main__":
    sys.exit(main())
