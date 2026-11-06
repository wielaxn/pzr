#!/usr/bin/env python3
"""L0 freeze of the ECS port (docs/plans/l0-freeze.md, docs/design/ecs.md section 12.4): measure the references and compare them
with the frozen values in tools/l0_frozen.json. Exit status 0 when nothing differs, 1 on any difference, 2 on a usage error.

    python3 tools/l0_verify.py verify [AREA ...] [--jobs N]     default areas: traces core static (a few minutes)
    python3 tools/l0_verify.py verify --all                     every area but bench (about 30 minutes)
    python3 tools/l0_verify.py freeze AREA ... [--jobs N]       measure and (re)write the frozen values (the port's L0 step only)

Areas:
    traces      the per-tick state hash traces of the zombie, nav, doors and population scenes (crates/sim/examples/state_trace.rs)
    core        the five harnesses of the freeze scenes (nav_paths nav_map_paths zombie_senses world_doors zombie_population):
                `parity.py run --fresh`, the sha256 of every output file, the pass/fail result
    harnesses   every harness that runs offline (all but mods_load_baseline and net_stub_client), the same measurements
    bench       (freeze only) the `hecs` entity-store spike, three runs, the median of the run medians per row, with the load average
    tests       `cargo test --workspace`: passed, failed and ignored per crate and test target
    gates       the world gate (342 shots) and the data gate (24 dumps): a fresh capture compared with the capture named `l0`
    static      cargo xtask check-deps, check-tree, check-silence, spec_names.py --check, regen_tables.py --check

Do not run it while another agent runs parity.py, data_gate.py or world_gate.py: they write the same files under .local/engine/.
The runs wait up to --wait-minutes for them. Standard library only; cargo runs with -j 3.
"""
import argparse
import hashlib
import json
import os
import re
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))

from parity_runner.hashing import digest_file, expand_input  # noqa: E402
from parity_runner.model import discover  # noqa: E402

FROZEN_FILE = ROOT / "tools" / "l0_frozen.json"
LOCAL = ROOT / ".local" / "baselines" / "ecs" / "l0"
ENGINE = ROOT / ".local" / "engine"
PARITY_STATE = ROOT / ".local" / "parity-runner" / "state.json"
TRACE_DIR = LOCAL / "state_trace"
FORMAT = "pzr-l0/1"
CORE_HARNESSES = ("nav_paths", "nav_map_paths", "zombie_senses", "world_doors", "zombie_population")
NOT_OFFLINE = ("mods_load_baseline", "net_session", "net_stub_client")   # need the stock server or client, or block (l0-freeze.md)
TRACE_BINARY = ROOT / "target" / "release" / "examples" / "state_trace"
CARGO_JOBS = "3"
GATE_NAME = "l0"
DEFAULT_AREAS = ("traces", "core", "static")
VERIFIED_AREAS = ("traces", "core", "static", "harnesses", "tests", "gates")
ALL_AREAS = (*VERIFIED_AREAS, "bench")     # bench is measured by `freeze` only: timings are not reproducible bit for bit
BENCH_DIR = LOCAL / "hecs_bench"
BENCH_PROJECT = ROOT / "spikes" / "entity-store"
BENCH_RUNS = 3
BUSY_PATTERNS = ("[p]arity\\.py (run|list|status)", "[d]ata_gate\\.py (capture|twice)", "[w]orld_gate\\.py (capture|twice)")
STATIC_COMMANDS = {
    "xtask check-deps": ["cargo", "xtask", "check-deps"],
    "xtask check-tree": ["cargo", "xtask", "check-tree"],
    "xtask check-silence": ["cargo", "xtask", "check-silence"],
    "spec_names --check": [sys.executable, "tools/spec_names.py", "--check"],
    "regen_tables --check": [sys.executable, "tools/regen_tables.py", "--check"],
}
EXIT_DIFFERENT, EXIT_USAGE = 1, 2


# ---------------------------------------------------------------------------------------------------------------------------
# small helpers


def say(text):
    print(text, flush=True)


def aggregate(file_hashes):
    """One sha256 over `path<TAB>sha256` lines, sorted by path: a short name for a whole set of files."""
    text = "".join(f"{path}\t{file_hashes[path]}\n" for path in sorted(file_hashes))
    return hashlib.sha256(text.encode()).hexdigest()


def cargo_env():
    return {**os.environ, "CARGO_BUILD_JOBS": CARGO_JOBS}


def run(argv, log=None, check=False):
    """Runs a command from the repository root; its output goes to `log` (appended) or is dropped. Returns the exit status."""
    sink = open(log, "ab") if log else subprocess.DEVNULL
    try:
        done = subprocess.run(argv, cwd=ROOT, stdout=sink, stderr=subprocess.STDOUT, env=cargo_env(), stdin=subprocess.DEVNULL)
    finally:
        if log:
            sink.close()
    if check and done.returncode != 0:
        raise SystemExit(f"error: {' '.join(argv)} failed (exit {done.returncode}); see {log}")
    return done.returncode


def busy_processes():
    found = []
    for pattern in BUSY_PATTERNS:
        done = subprocess.run(["pgrep", "-f", pattern], capture_output=True, text=True)
        found += done.stdout.split()
    return found


def wait_until_quiet(minutes):
    """Waits while another parity run or gate runs (they write the same files); exits when it does not finish in time."""
    deadline = time.monotonic() + 60 * minutes
    while busy_processes():
        if time.monotonic() > deadline:
            raise SystemExit("error: another parity.py, data_gate.py or world_gate.py run is still going; try again later")
        say("waiting: another parity or gate run is going ...")
        time.sleep(30)


def load_frozen():
    if not FROZEN_FILE.exists():
        return {"format": FORMAT}
    return json.loads(FROZEN_FILE.read_text())


def save_frozen(frozen):
    FROZEN_FILE.write_text(json.dumps(frozen, indent=1, sort_keys=True) + "\n")


def differences(label, frozen, measured):
    """Lines describing how two JSON-like values differ (empty when equal), keyed under `label`."""
    if frozen == measured:
        return []
    if isinstance(frozen, dict) and isinstance(measured, dict):
        found = []
        for key in sorted(set(frozen) | set(measured)):
            if key not in measured:
                found.append(f"{label}.{key}: frozen, but not measured now")
            elif key not in frozen:
                found.append(f"{label}.{key}: measured now, but not frozen")
            else:
                found += differences(f"{label}.{key}", frozen[key], measured[key])
        return found
    return [f"{label}: frozen {json.dumps(frozen)}, now {json.dumps(measured)}"]


# ---------------------------------------------------------------------------------------------------------------------------
# traces: the per-tick state hash


def measure_traces(out_dir):
    run(["cargo", "build", "-p", "pz-sim", "--release", "--example", "state_trace"], LOCAL / "logs" / "traces.log", check=True)
    out_dir.mkdir(parents=True, exist_ok=True)
    run([str(TRACE_BINARY), "--out", str(out_dir)], LOCAL / "logs" / "traces.log", check=True)
    return json.loads((out_dir / "summary.json").read_text())


def first_trace_difference(name, frozen_dir, now_dir):
    old, new = (dir_ / f"{name}.jsonl" for dir_ in (frozen_dir, now_dir))
    if not old.exists():
        return f"traces.{name}: no frozen trace file in {frozen_dir} to show the first differing tick"
    for number, (before, after) in enumerate(zip(old.read_text().splitlines(), new.read_text().splitlines()), 1):
        if before != after:
            return f"traces.{name}: first differing tick is line {number}: frozen {before}, now {after}"
    return f"traces.{name}: the traces have different lengths"


def verify_traces(frozen):
    now_dir = LOCAL / "state_trace_now"
    measured = measure_traces(now_dir)
    found = differences("traces", frozen.get("traces", {}), measured)
    return found + [first_trace_difference(n, TRACE_DIR, now_dir) for n, a in measured.items()
                    if a != frozen.get("traces", {}).get(n)]


def freeze_traces(frozen):
    first = measure_traces(TRACE_DIR)
    second = measure_traces(LOCAL / "state_trace_again")
    if first != second:
        raise SystemExit("error: the state traces differ between two runs; nothing frozen")
    frozen["traces"] = first
    say(f"traces: {', '.join(f'{n} {a['ticks']} ticks' for n, a in first.items())}; second run identical")


# ---------------------------------------------------------------------------------------------------------------------------
# harnesses: output hashes and pass/fail


def offline_harnesses():
    harnesses, _problems = discover(ROOT / "tools" / "parity")
    return sorted(set(harnesses) - set(NOT_OFFLINE))


def output_hashes(harness):
    """{path relative to .local/engine: sha256} of the files the harness declares under `outputs`."""
    found = {}
    for spec in harness.outputs:
        for path in expand_input(ENGINE, spec):
            found[path.relative_to(ENGINE).as_posix()] = digest_file(path)
    return found


def run_parity(names, jobs, log):
    log.unlink(missing_ok=True)
    return run([sys.executable, "tools/parity.py", "run", *names, "--fresh", "-j", str(jobs)], log)


def parity_results(names):
    state = json.loads(PARITY_STATE.read_text())["harnesses"]
    return {n: {"result": state.get(n, {}).get("last", {}).get("result", "never"),
                "detail": state.get(n, {}).get("last", {}).get("detail", "")} for n in names}


def measure_harnesses(names, jobs, tag):
    """Runs the harnesses fresh and returns {name: {result, detail, files: {path: sha256}}}."""
    harnesses, _ = discover(ROOT / "tools" / "parity")
    run_parity(names, jobs, LOCAL / "logs" / f"parity-{tag}.log")
    results = parity_results(names)
    for name in names:
        results[name]["files"] = output_hashes(harnesses[name])
    return results


def summarise(measured, unstable, volatile_detail=()):
    """The committed form: result, detail, file count and one hash over the stable files.

    A harness whose detail line holds a timing (`volatile_detail`) keeps no detail: only its result is compared."""
    summary = {}
    for name, entry in measured.items():
        skip = set(unstable.get(name, []))
        stable = {p: h for p, h in entry["files"].items() if p not in skip}
        detail = "" if name in volatile_detail else entry["detail"]
        summary[name] = {"result": entry["result"], "detail": detail, "files": len(stable), "sha256": aggregate(stable)}
        if name in volatile_detail:
            summary[name]["detail_is_volatile"] = True
        if skip:
            summary[name]["unstable_files"] = sorted(skip)
    return summary


def unstable_files(first, second):
    """Per harness, the output files whose hash differs between two runs of the same code (or exist in one run only)."""
    found = {}
    for name in first:
        a, b = first[name]["files"], second[name]["files"]
        bad = sorted(p for p in set(a) | set(b) if a.get(p) != b.get(p))
        if bad:
            found[name] = bad
    return found


def verify_harnesses(frozen, names, jobs):
    wait_until_quiet(WAIT_MINUTES)
    measured = measure_harnesses(names, jobs, "verify")
    old = frozen.get("harnesses", {})
    unstable = {n: old.get(n, {}).get("unstable_files", []) for n in names}
    volatile = {n for n in names if old.get(n, {}).get("detail_is_volatile")}
    now = summarise(measured, unstable, volatile)
    found = []
    for name in names:
        found += differences(f"harnesses.{name}", old.get(name, {}), now[name])
        if now[name] != old.get(name):
            found += changed_files(name, measured[name]["files"], unstable[name])
    LOCAL.joinpath("harness_files_now.json").write_text(json.dumps({n: m["files"] for n, m in measured.items()}, indent=1, sort_keys=True))
    return found


def changed_files(name, now_files, skip):
    path = LOCAL / "harness_files.json"
    if not path.exists():
        return []
    before = json.loads(path.read_text()).get(name, {})
    bad = sorted(p for p in set(before) | set(now_files) if p not in skip and before.get(p) != now_files.get(p))
    shown = [f"harnesses.{name}: {p} {'changed' if p in before and p in now_files else 'appeared or vanished'}" for p in bad[:5]]
    return shown + ([f"harnesses.{name}: ... and {len(bad) - 5} more files"] if len(bad) > 5 else [])


def freeze_harnesses(frozen, names, jobs):
    wait_until_quiet(WAIT_MINUTES)
    first = measure_harnesses(names, jobs, "freeze-1")
    second = measure_harnesses(names, jobs, "freeze-2")
    unstable = unstable_files(first, second)
    volatile = {n for n in names if first[n]["detail"] != second[n]["detail"]}
    for name in names:
        if first[name]["result"] != second[name]["result"]:
            say(f"warning: {name}: the result differs between the two runs ({first[name]['result']} / {second[name]['result']})")
    summary = summarise(first, unstable, volatile)
    frozen.setdefault("harnesses", {}).update(summary)
    merged = json.loads((LOCAL / "harness_files.json").read_text()) if (LOCAL / "harness_files.json").exists() else {}
    merged.update({n: m["files"] for n, m in first.items()})
    (LOCAL / "harness_files.json").write_text(json.dumps(merged, indent=1, sort_keys=True))
    for name in names:
        say(f"{name}: {summary[name]['result']}, {summary[name]['files']} files, {len(unstable.get(name, []))} unstable")


# ---------------------------------------------------------------------------------------------------------------------------
# tests


TARGET_LINE = re.compile(r"^\s+Running (?:unittests )?(\S+) \(.*?/build/([^/]+)/")
DOC_LINE = re.compile(r"^\s+Doc-tests (\S+)")
RESULT_LINE = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored")


def test_target_label(path):
    """`src/lib.rs` is `lib`, `src/main.rs` is `bin`, `tests/x.rs` and `tests/x/main.rs` are `tests/x`."""
    if path == "src/lib.rs":
        return "lib"
    if path == "src/main.rs":
        return "bin"
    parts = Path(path).with_suffix("").parts
    return "/".join(parts[:-1] if parts[-1] == "main" else parts)


def parse_test_log(text):
    """{package: {target label: [passed, failed, ignored]}} from `cargo test --workspace` output."""
    counts, current = {}, None
    for line in text.splitlines():
        target, doc = TARGET_LINE.match(line), DOC_LINE.match(line)
        if target:
            current = (target.group(2), test_target_label(target.group(1)))
        elif doc:
            current = (doc.group(1).replace("_", "-"), "doc")
        elif (result := RESULT_LINE.match(line)) and current:
            package, label = current
            counts.setdefault(package, {})[label] = [int(result.group(i)) for i in (1, 2, 3)]
            current = None
    return counts


def totals(counts):
    sums = [0, 0, 0]
    for targets in counts.values():
        for numbers in targets.values():
            sums = [a + b for a, b in zip(sums, numbers)]
    return {"passed": sums[0], "failed": sums[1], "ignored": sums[2]}


def measure_tests():
    log = LOCAL / "cargo_test.log"
    log.unlink(missing_ok=True)
    run(["cargo", "test", "--workspace", "--no-fail-fast", "-j", CARGO_JOBS], log)
    counts = parse_test_log(log.read_text(errors="replace"))
    return {"crates": counts, "totals": totals(counts)}


def verify_tests(frozen):
    counts = {key: value for key, value in frozen.get("tests", {}).items() if key != "changes_since_l0"}   # that key is a note
    return differences("tests", counts, measure_tests())


def freeze_tests(frozen, from_log=None):
    """Freezes the counts of a fresh `cargo test --workspace`, or of an earlier run's output file (`--test-log`)."""
    if from_log:
        counts = parse_test_log(Path(from_log).read_text(errors="replace"))
        measured = {"crates": counts, "totals": totals(counts)}
    else:
        measured = measure_tests()
    frozen["tests"] = measured
    say(f"tests: {len(measured['crates'])} crates, {measured['totals']}")


# ---------------------------------------------------------------------------------------------------------------------------
# gates


WORLD_GATE = ["python3", "tools/parity/render_scene/world_gate.py"]
DATA_GATE = ["python3", "tools/parity/data_gate.py"]


def world_gate_summary(capture):
    """{shots, sha256}: the hash of every picture and of its squares file in a world gate capture (one shot per picture)."""
    found = {}
    for picture in sorted(capture.glob("*/*.png")):
        shot = f"{picture.parent.name}/{picture.stem}"
        found[shot] = digest_file(picture)
        squares = picture.with_name(f"{picture.stem}.squares.json")
        if squares.exists():
            found[shot + ".squares"] = digest_file(squares)
    return {"shots": sum(1 for key in found if not key.endswith(".squares")), "sha256": aggregate(found)}


def data_gate_summary(capture):
    gate = json.loads((capture / "gate.json").read_text())
    dumps = {f"{h}:{path}": d["sha256"] for h, entry in gate["harnesses"].items() for path, d in entry.get("dumps", {}).items()}
    return {"dumps": len(dumps), "sha256": aggregate(dumps)}


def capture_gates(world_name, data_name, log):
    """Captures both gates under the given names; returns the exit statuses (world, data)."""
    world = run(WORLD_GATE + ["capture", world_name], log)
    data = run(DATA_GATE + ["capture", data_name, "--no-tests", "--keep", "--jobs", CARGO_JOBS], log)
    return world, data


def summaries_of(world_name, data_name):
    return {"world": world_gate_summary(ENGINE / "world_gate" / world_name),
            "data": data_gate_summary(ENGINE / "data_gate" / data_name)}


def freeze_gates(frozen):
    wait_until_quiet(WAIT_MINUTES)
    log = LOCAL / "logs" / "gates-freeze.log"
    for kind in ("world_gate", "data_gate"):
        if (ENGINE / kind / GATE_NAME).exists():
            raise SystemExit(f"error: {ENGINE / kind / GATE_NAME} exists already; a finished capture is never overwritten")
    world, data = capture_gates(GATE_NAME, GATE_NAME, log)
    if world or data:
        raise SystemExit(f"error: a gate capture failed (world exit {world}, data exit {data}); see {log}")
    frozen["gates"] = summaries_of(GATE_NAME, GATE_NAME)
    say(f"gates: {frozen['gates']['world']['shots']} shots, {frozen['gates']['data']['dumps']} dumps")


def verify_gates(frozen):
    wait_until_quiet(WAIT_MINUTES)
    log = LOCAL / "logs" / "gates-verify.log"
    name = f"{GATE_NAME}-check"
    for kind in ("world_gate", "data_gate"):
        check = ENGINE / kind / name
        if check.exists():
            subprocess.run(["rm", "-rf", str(check)], check=True)
    world, data = capture_gates(name, name, log)
    found = [f"gates: a capture failed (world exit {world}, data exit {data}); see {log}"] if world or data else []
    if not found:
        found += differences("gates", frozen.get("gates", {}), summaries_of(name, name))
        found += [f"gates.world: world_gate compare {GATE_NAME} {name} exited non-zero"] * bool(
            run(WORLD_GATE + ["compare", GATE_NAME, name], LOCAL / "logs" / "gates-compare.log"))
        found += [f"gates.data: data_gate compare {GATE_NAME} {name} exited non-zero"] * bool(
            run(DATA_GATE + ["compare", GATE_NAME, name, "--no-tests"], LOCAL / "logs" / "gates-compare.log"))
    return found


# ---------------------------------------------------------------------------------------------------------------------------
# bench: the hecs baseline (spikes/entity-store, docs/design/ecs.md section 11)


def load_average():
    return float(Path("/proc/loadavg").read_text().split()[0])


def count_processes(pattern):
    done = subprocess.run(["pgrep", "-fc", pattern], capture_output=True, text=True)
    return int(done.stdout.strip() or 0)


def run_bench_once(number):
    """One `entity-store-spike bench` run, with the load average and the stock game processes sampled each second."""
    BENCH_DIR.mkdir(parents=True, exist_ok=True)
    samples, started = [], time.monotonic()
    with open(BENCH_DIR / f"run{number}.txt", "wb") as out:
        process = subprocess.Popen([str(BENCH_PROJECT / "target" / "release" / "entity-store-spike"), "bench"], cwd=BENCH_PROJECT,
                                   stdout=out, stderr=subprocess.STDOUT)
        while process.poll() is None:
            samples.append({"load": load_average(), "servers": count_processes("zombie/network/Game[S]erver"),
                            "clients": count_processes("[P]rojectZomboid64")})
            time.sleep(1)
    meta = {"seconds": round(time.monotonic() - started), "samples": len(samples),
            "load_min": min(s["load"] for s in samples), "load_max": max(s["load"] for s in samples),
            "servers_max": max(s["servers"] for s in samples), "clients_max": max(s["clients"] for s in samples)}
    (BENCH_DIR / f"run{number}.json").write_text(json.dumps(meta, indent=1))
    return meta


def run_bench():
    subprocess.run(["cargo", "build", "--release", "--offline"], cwd=BENCH_PROJECT, check=True, env=cargo_env())
    for number in range(1, BENCH_RUNS + 1):
        say(f"bench run {number}: {run_bench_once(number)}")


def bench_rows(text):
    """{`group | case`: first number of the row} for every table row of one run's output."""
    rows, group = {}, ""
    for line in text.splitlines():
        if line.startswith("### "):
            group = line[4:].split(")")[0].strip("( ")
        elif line.startswith("| ") and not line.startswith("| case") and not line.startswith("|---"):
            cells = [c.strip() for c in line.strip("|\n ").split("|")]
            try:
                rows[f"{group} | {cells[0]}"] = float(cells[1])
            except (ValueError, IndexError):
                continue
    return rows


def summarise_bench():
    runs = [bench_rows((BENCH_DIR / f"run{n}.txt").read_text()) for n in range(1, BENCH_RUNS + 1)]
    metas = [json.loads((BENCH_DIR / f"run{n}.json").read_text()) for n in range(1, BENCH_RUNS + 1)]
    rows = {key: {"median": round(statistics.median(r[key] for r in runs), 3), "runs": [r[key] for r in runs]}
            for key in runs[0] if all(key in r for r in runs)}
    return {"project": "spikes/entity-store (hecs 0.11.2, rayon 1.12), release, bench (groups a to i)", "runs": metas,
            "load_average_max": max(m["load_max"] for m in metas), "stock_servers_seen_max": max(m["servers_max"] for m in metas),
            "unit_note": "first number column of each table: us per tick, ns per lookup or us per item as the group's table says",
            "rows": rows}


def freeze_bench(frozen):
    if not all((BENCH_DIR / f"run{n}.json").exists() for n in range(1, BENCH_RUNS + 1)):
        run_bench()
    frozen["bench"] = summarise_bench()
    say(f"bench: {len(frozen['bench']['rows'])} rows, load up to {frozen['bench']['load_average_max']}, "
        f"stock servers seen {frozen['bench']['stock_servers_seen_max']}")


# ---------------------------------------------------------------------------------------------------------------------------
# static gates


def verify_static():
    found = []
    for label, argv in STATIC_COMMANDS.items():
        if run(argv, LOCAL / "logs" / "static.log"):
            found.append(f"static: {label} failed; see {LOCAL / 'logs' / 'static.log'}")
    return found


# ---------------------------------------------------------------------------------------------------------------------------
# commands


WAIT_MINUTES = 30


def verify(areas, jobs):
    frozen = load_frozen()
    if frozen.get("format") != FORMAT:
        raise SystemExit(f"error: {FROZEN_FILE} has no frozen values yet; run `freeze` first")
    found = []
    steps = {"traces": lambda: verify_traces(frozen), "static": verify_static,
             "core": lambda: verify_harnesses(frozen, list(CORE_HARNESSES), jobs),
             "harnesses": lambda: verify_harnesses(frozen, offline_harnesses(), jobs),
             "tests": lambda: verify_tests(frozen), "gates": lambda: verify_gates(frozen)}
    for area in areas:
        say(f"== {area}")
        started = time.monotonic()
        area_found = steps[area]()
        say(f"{area}: {'DIFFERENT' if area_found else 'same'} ({time.monotonic() - started:.0f}s)")
        found += area_found
    for line in found:
        say(f"difference: {line}")
    say(f"l0_verify: {'FAIL, ' + str(len(found)) + ' difference(s)' if found else 'ok, nothing differs from the freeze'}")
    return EXIT_DIFFERENT if found else 0


def freeze(areas, jobs, test_log=None):
    frozen = load_frozen()
    frozen.update({"format": FORMAT, "created": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "head": head_commit()})
    steps = {"traces": lambda: freeze_traces(frozen), "core": lambda: freeze_harnesses(frozen, list(CORE_HARNESSES), jobs),
             "harnesses": lambda: freeze_harnesses(frozen, offline_harnesses(), jobs), "tests": lambda: freeze_tests(frozen, test_log),
             "gates": lambda: freeze_gates(frozen), "bench": lambda: freeze_bench(frozen)}
    for area in areas:
        if area == "static":
            continue
        say(f"== freeze {area}")
        steps[area]()
        save_frozen(frozen)
    return 0


def head_commit():
    done = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True)
    return done.stdout.strip()


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("verify", "freeze"))
    parser.add_argument("areas", nargs="*", metavar="AREA", help=f"one or more of: {' '.join(ALL_AREAS)}")
    parser.add_argument("--all", action="store_true", help="every area")
    parser.add_argument("--jobs", type=int, default=2, help="harnesses run at once (default 2)")
    parser.add_argument("--wait-minutes", type=int, default=WAIT_MINUTES)
    parser.add_argument("--test-log", help="freeze tests: read the counts from this saved `cargo test --workspace` output")
    args = parser.parse_args(argv)
    allowed = VERIFIED_AREAS if args.command == "verify" else ALL_AREAS
    unknown = [a for a in args.areas if a not in allowed]
    if unknown:
        parser.error(f"unknown area {', '.join(unknown)}; known for {args.command}: {', '.join(allowed)}")
    globals()["WAIT_MINUTES"] = args.wait_minutes
    areas = list((VERIFIED_AREAS if args.command == "verify" else ALL_AREAS) if args.all else args.areas or DEFAULT_AREAS)
    (LOCAL / "logs").mkdir(parents=True, exist_ok=True)
    if args.command == "verify":
        return verify(areas, args.jobs)
    return freeze(areas, args.jobs, args.test_log)


if __name__ == "__main__":
    sys.exit(main())
