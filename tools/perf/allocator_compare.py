#!/usr/bin/env python3
"""Allocator comparison for the client (queue task MEM9, results in docs/performance/allocators.md).

    python3 tools/perf/allocator_compare.py build [--only NAME ...]        # one client, one solo_flow test binary and one micro-benchmark per allocator
    python3 tools/perf/allocator_compare.py micro [--rounds 3]             # allocation micro benchmarks, allocators interleaved round by round
    python3 tools/perf/allocator_compare.py solo  [--rounds 3] [--worlds 5]  # the window-less solo flow: N worlds played and dropped, load times, frame times, Lua churn, memory
    python3 tools/perf/allocator_compare.py menu  [--rounds 3]             # mem_probe.py run --stop-after menu_idle with each client binary
    python3 tools/perf/allocator_compare.py report                         # tables from .local/alloc/results/*.jsonl

Variants: glibc (the default), glibc-trim (feature: malloc_trim when a world is dropped), glibc-tuned (feature: mallopt at start, 2 arenas and a
128 KiB trim threshold), glibc-env (the plain glibc binary with MALLOC_ARENA_MAX=2 and MALLOC_TRIM_THRESHOLD_=131072 in the environment), glibc-arena2 and
glibc-trimthr (each of those two alone), jemalloc, mimalloc, rpmalloc. Every build and every run is inside a systemd scope with a memory cap and no swap
(builds 8 GB, the solo flow 6 GB, the menu probe keeps its own caps and its 2.5 GB watchdog); one run at a time; a run waits while the machine
has under 6 GB available. Each result line carries the machine's load average before and after, so the spread can be read with the noise.
Output under .local/alloc/ (binaries, results/*.jsonl); nothing of it is committed. No window opens: the solo flow is window-less and the menu
probe uses its private Xvfb; every client passes -nosound.
"""
import argparse
import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / ".local" / "alloc"
RESULTS = WORK / "results"
TARGET = Path(os.environ.get("ALLOC_TARGET", ROOT / ".local" / "alloc-target"))
SCRATCH = ROOT / ".local" / "mem" / "scratch"
GLIBC_TUNING = {"MALLOC_ARENA_MAX": "2", "MALLOC_TRIM_THRESHOLD_": "131072"}
ENV_VARIANTS = {"glibc-env": "glibc", "glibc-arena2": "glibc", "glibc-trimthr": "glibc", "jemalloc-d1000": "jemalloc", "jemalloc-d3000": "jemalloc",
                "jemalloc-d5000": "jemalloc", "jemalloc-d3000bg": "jemalloc",
                "jemalloc-purge2": "jemalloc-purge2", "jemalloc-purge-nd": "jemalloc-purge", "jemalloc-purge-nd0": "jemalloc-purge",
                "glibc-env-trim": "glibc-trim",
                "glibc4": "glibc4", "jemalloc-purge4-nd": "jemalloc-purge4"}  # glibc4 and jemalloc-purge4: binaries of a later snapshot (MEM9d check), copied by hand  # purge2: the purge at the drop and at the loading handover only (a build of a tree without the call after the first picture, copied by hand)  # variant: the built binary it runs

JEMALLOC_ENV = "_RJEM_MALLOC_CONF"  # the prefixed name under which the crate's jemalloc reads its configuration from the environment
# variant name: (cargo feature(s) of pz-allocator or None, environment of the run)
VARIANTS = {
    "glibc": (None, {}),
    "glibc-trim": ("glibc-trim", {}),
    "glibc-tuned": ("glibc-tuned", {}),
    "glibc-env": (None, GLIBC_TUNING),
    "glibc-arena2": (None, {"MALLOC_ARENA_MAX": "2"}),
    "glibc-trimthr": (None, {"MALLOC_TRIM_THRESHOLD_": "131072"}),
    "jemalloc": ("jemalloc", {}),
    "jemalloc-decay": ("jemalloc-decay", {}),
    "jemalloc-purge": ("jemalloc-purge", {}),
    "jemalloc-decay-purge": ("jemalloc-decay,jemalloc-purge", {}),
    "glibc-tuned-trim": ("glibc-tuned,glibc-trim", {}),
    "glibc-env-trim": ("glibc-trim", GLIBC_TUNING),
    "glibc4": (None, {}),
    "jemalloc-purge4-nd": ("jemalloc-purge", {JEMALLOC_ENV: "dirty_decay_ms:-1,muzzy_decay_ms:-1"}),
    "jemalloc-nodecay-purge": ("jemalloc-nodecay,jemalloc-purge", {}),
    "jemalloc-purge-nd": ("jemalloc-purge", {JEMALLOC_ENV: "dirty_decay_ms:-1,muzzy_decay_ms:-1"}),
    "jemalloc-purge-nd0": ("jemalloc-purge", {JEMALLOC_ENV: "dirty_decay_ms:-1,muzzy_decay_ms:0"}),
    "jemalloc-purge2": ("jemalloc-purge", {}),
    "jemalloc-d1000": ("jemalloc", {JEMALLOC_ENV: "dirty_decay_ms:1000,muzzy_decay_ms:0"}),
    "jemalloc-d3000": ("jemalloc", {JEMALLOC_ENV: "dirty_decay_ms:3000,muzzy_decay_ms:0"}),
    "jemalloc-d5000": ("jemalloc", {JEMALLOC_ENV: "dirty_decay_ms:5000,muzzy_decay_ms:0"}),
    "jemalloc-d3000bg": ("jemalloc", {JEMALLOC_ENV: "dirty_decay_ms:3000,muzzy_decay_ms:0,background_thread:true"}),
    "mimalloc": ("mimalloc", {}),
    "rpmalloc": ("rpmalloc", {}),
}
MIN_AVAILABLE_MB = 6144


def available_mb():
    for line in open("/proc/meminfo"):
        if line.startswith("MemAvailable:"):
            return int(line.split()[1]) // 1024
    return 0


def wait_for_memory():
    while available_mb() < MIN_AVAILABLE_MB:
        print(f"waiting: {available_mb()} MB available, need {MIN_AVAILABLE_MB}", file=sys.stderr)
        time.sleep(30)


def scope(limit_gb, command, **kw):
    """Runs `command` inside a memory-capped systemd scope with no swap."""
    wrapped = ["systemd-run", "--user", "--scope", "-q", "-p", f"MemoryMax={limit_gb}G", "-p", "MemorySwapMax=0"] + command
    return subprocess.run(wrapped, **kw)


def binary_name(name):
    """The built binary a variant runs: the environment variants run the plain glibc one."""
    return ENV_VARIANTS.get(name, name)


def features_of(name):
    feature = VARIANTS[name][0]
    chosen = ["--features", ",".join(f"pz-client/alloc-{f}" for f in feature.split(","))] if feature else []
    return ["--no-default-features", *chosen]  # the client's default is jemalloc with the purge; a variant names its allocator itself


def package_features(name):
    feature = VARIANTS[name][0]
    return ["--features", ",".join(feature.split(","))] if feature else []


def cargo_env():
    return {**os.environ, "CARGO_TARGET_DIR": str(TARGET)}


def built_variants(only):
    names = [n for n in VARIANTS if n not in ENV_VARIANTS]
    return [n for n in names if not only or n in only]


def command_build(args):
    WORK.mkdir(parents=True, exist_ok=True)
    cwd = Path(os.environ.get("ALLOC_SRC", ROOT)) / "crates"  # ALLOC_SRC: a snapshot of the tree (rsync of crates/ with the repository's folders linked beside it), so that other agents' edits cannot change a build in the middle of a comparison
    for name in built_variants(args.only):
        flags = features_of(name)
        scope(8, ["cargo", "build", "-j", "3", "--release", "-p", "pz-client", "--bin", "pz-client", *flags], cwd=cwd, env=cargo_env(), check=True)
        subprocess.run(["cp", str(TARGET / "release" / "pz-client"), str(WORK / f"pz-client-{name}")], check=True)
        test = scope(8, ["cargo", "test", "-j", "3", "--release", "-p", "pz-client", "--test", "solo_flow", "--no-run", "--message-format=json", *flags],
                     cwd=cwd, env=cargo_env(), stdout=subprocess.PIPE, text=True, check=True)
        executable = [json.loads(l).get("executable") for l in test.stdout.splitlines() if l.startswith("{") and '"executable"' in l]
        executable = [e for e in executable if e and "solo_flow" in e][-1]
        subprocess.run(["cp", executable, str(WORK / f"solo_flow-{name}")], check=True)
        scope(8, ["cargo", "build", "-j", "3", "--release", "-p", "pz-allocator", "--example", "alloc_bench", *package_features(name)], cwd=cwd, env=cargo_env(), check=True)
        subprocess.run(["cp", str(TARGET / "release" / "examples" / "alloc_bench"), str(WORK / f"alloc_bench-{name}")], check=True)
    return 0


def append(name, row):
    RESULTS.mkdir(parents=True, exist_ok=True)
    with open(RESULTS / f"{name}.jsonl", "a") as out:
        out.write(json.dumps(row) + "\n")


def run_lines(variant, binary, command_tail, limit_gb, extra_env, cwd):
    env = {**os.environ, **VARIANTS[variant][1], **extra_env, "PZR_AUDIO": "nosound", "TMPDIR": str(SCRATCH)}
    SCRATCH.mkdir(parents=True, exist_ok=True)
    load_before = os.getloadavg()[0]
    done = scope(limit_gb, [str(binary), *command_tail], cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    lines = [json.loads(l) for l in (done.stdout + done.stderr).splitlines() if l.startswith("{") and '"allocator"' in l]
    return lines, {"load_before": load_before, "load_after": os.getloadavg()[0], "status": done.returncode}


def command_micro(args):
    for round_number in range(args.first_round, args.first_round + args.rounds):
        for name in args.variants:
            lines, noise = run_lines(name, WORK / f"alloc_bench-{binary_name(name)}", [], 3, {}, ROOT)
            for line in lines:
                append("micro", {"variant": name, "round": round_number, **line, **noise})
            print(f"micro round {round_number} {name}: {len(lines)} patterns, load {noise['load_before']:.1f}", flush=True)
    return 0


def command_solo(args):
    for round_number in range(args.first_round, args.first_round + args.rounds):
        for name in args.variants:
            wait_for_memory()
            binary = WORK / f"solo_flow-{binary_name(name)}"
            lines, noise = run_lines(name, binary, ["allocator_probe", "--exact", "--nocapture", "--test-threads=1"], 6,
                                     {"PZR_ALLOCATOR_PROBE": "1", "PZR_ALLOCATOR_WORLDS": str(args.worlds)}, ROOT / "crates" / "apps" / "client")
            for line in lines:
                append("solo", {"variant": name, "round": round_number, **line, **noise})
            print(f"solo round {round_number} {name}: {len(lines)} worlds, status {noise['status']}, load {noise['load_before']:.1f} -> {noise['load_after']:.1f}", flush=True)
    return 0


def command_menu(args):
    for round_number in range(args.first_round, args.first_round + args.rounds):
        for name in args.variants:
            wait_for_memory()
            out = WORK / "menu" / f"{name}-{round_number}"
            env_args = [a for k, v in VARIANTS[name][1].items() for a in ("--env", f"{k}={v}")]
            if args.timing:
                env_args += ["--client-arg=--timing", "--client-arg", str(out / "timing.json")]
            load_before = os.getloadavg()[0]
            done = subprocess.run([sys.executable, str(ROOT / "tools" / "perf" / "mem_probe.py"), "run", "--stop-after", args.stop_after, "--out", str(out),
                                   "--binary", str(WORK / f"pz-client-{binary_name(name)}"), *env_args],
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            row = {"variant": name, "round": round_number, "status": done.returncode, "load_before": load_before, "load_after": os.getloadavg()[0]}
            try:
                result = json.loads((out / "result.json").read_text())
                row.update({"peak_footprint_mb": result.get("peak_footprint_mb"), "peak_rss_mb": result["peak_rss_mb"], "phases": result["phases"]})
            except (OSError, KeyError, ValueError):
                row["tail"] = done.stdout[-400:]
            row.update(read_answer_times(out / "timing.json"))
            row.update(read_phase_faults(out / "samples.csv"))
            row.update(read_purge_step(out / "timing.json"))
            append("menu", row)
            print(f"menu round {round_number} {name}: status {done.returncode}", flush=True)
    return 0


def read_answer_times(path):
    """The scene thread's answer times (ms per redrawn picture) from a `--timing` file's summary line, or nothing."""
    try:
        summary = [json.loads(l) for l in path.read_text().splitlines()][-1]
        answers = summary["answers_ms"]
        return {"answers": {key: answers[key] for key in ("calls", "mean", "p50", "p90", "p95", "max")}}
    except (OSError, KeyError, ValueError, IndexError):
        return {}


def read_phase_faults(path):
    """Per phase of a mem_probe run: the minor page faults and the system and user cpu time (ms) spent in it, from the extra columns of samples.csv."""
    import csv
    try:
        rows = list(csv.DictReader(open(path)))
        phases = {}
        for r in rows:
            if r.get("minflt"):
                phases.setdefault(r["phase"], []).append((int(r["minflt"]), int(r["stime"]) * 10, int(r["utime"]) * 10))
        return {"phase_faults": {p: {"minflt": v[-1][0] - v[0][0], "stime_ms": v[-1][1] - v[0][1], "utime_ms": v[-1][2] - v[0][2]} for p, v in phases.items()}}
    except (OSError, KeyError, ValueError):
        return {}


def read_purge_step(path):
    """The release of free memory after the first picture, in ms, from the loading steps of a `--timing` file's header."""
    try:
        header = json.loads(path.read_text().splitlines()[0])
        steps = [s for s in header.get("scene_loading", []) if s.get("name", "").startswith("release free memory")]
        return {"purge_first_picture_ms": steps[0]["dur_ns"] / 1e6} if steps else {}
    except (OSError, ValueError, IndexError, KeyError):
        return {}


def median(values):
    ordered = sorted(values)
    return ordered[len(ordered) // 2]


def read_rows(name):
    path = RESULTS / f"{name}.jsonl"
    return [json.loads(l) for l in path.read_text().splitlines()] if path.exists() else []


def cell_of(values):
    """`median (min to max)` of the values, or a dash when none was recorded."""
    return f"{median(values):.1f} ({min(values):.1f} to {max(values):.1f})" if values else "-"


def command_report(_args):
    micro = read_rows("micro")
    patterns = sorted({r["pattern"] for r in micro})
    variants = [v for v in VARIANTS if any(r["variant"] == v for r in micro)]
    print("## Micro benchmarks: median over rounds of each round's median ms (min to max of the rounds in brackets)\n")
    print("| pattern | " + " | ".join(variants) + " |\n|---|" + "---|" * len(variants))
    for pattern in patterns:
        cells = []
        for v in variants:
            times = [r["median_ms"] for r in micro if r["variant"] == v and r["pattern"] == pattern]
            cells.append(f"{median(times):.1f} ({min(times):.1f} to {max(times):.1f})" if times else "-")
        print(f"| {pattern} | " + " | ".join(cells) + " |")
    solo = read_rows("solo")
    variants = [v for v in VARIANTS if any(r["variant"] == v for r in solo)]
    print("\n## Solo flow: per variant, medians over rounds (min to max)\n")
    keys = ["screens_and_build_ms", "loading_frames_ms", "click_ms", "frame_mean_ms", "frame_p99_ms", "frame_worst_ms", "lua_churn_ms", "release_ms", "minor_faults", "user_ms", "system_ms", "in_world_mb", "peak_mb", "after_drop_mb"]
    print("| variant | worlds | " + " | ".join(keys) + " |\n|---|---|" + "---|" * len(keys))
    for v in variants:
        rows = [r for r in solo if r["variant"] == v and r["world"] >= 2]
        cells = [cell_of([r[k] for r in rows if k in r]) for k in keys]
        print(f"| {v} | {len(rows)} | " + " | ".join(cells) + " |")
    print("\n## mem_probe phases: median over runs of the resident peak, the resident end and the footprint end (resident plus swap), in MB (min to max of the footprint end)\n")
    print("| variant | runs | phase | resident peak | resident end | footprint end |\n|---|---|---|---|---|---|")
    for v in VARIANTS:
        rows = [r for r in read_rows("menu") if r["variant"] == v and "phases" in r]
        for phase in sorted({p["phase"] for r in rows for p in r["phases"]}, key=lambda n: [p["phase"] for p in rows[0]["phases"]].index(n) if n in [p["phase"] for p in rows[0]["phases"]] else 99):
            cells = [p for r in rows for p in r["phases"] if p["phase"] == phase]
            feet = [p["end_mb"] for p in cells]
            print(f"| {v} | {len(cells)} | {phase} | {median([p['rss_peak_mb'] for p in cells]):.0f} | {median([p['rss_end_mb'] for p in cells]):.0f} | {median(feet):.0f} ({min(feet):.0f} to {max(feet):.0f}) |")
    faulted = [r for r in read_rows("menu") if "phase_faults" in r]
    if faulted:
        print("\n## Window client: minor page faults and system cpu (ms) inside a phase, median over runs\n")
        print("| variant | runs | phase | minor faults | system ms | user ms | purge after first picture ms |\n|---|---|---|---|---|---|---|")
        for v in VARIANTS:
            rs = [r for r in faulted if r["variant"] == v]
            for phase in ("menu_idle", "loading", "world_settle", "still", "walk"):
                cells = [r["phase_faults"][phase] for r in rs if phase in r["phase_faults"]]
                if cells:
                    purge = [r["purge_first_picture_ms"] for r in rs if "purge_first_picture_ms" in r] if phase == "world_settle" else []
                    print(f"| {v} | {len(cells)} | {phase} | {median([c['minflt'] for c in cells])} | {median([c['stime_ms'] for c in cells])} | {median([c['utime_ms'] for c in cells])} | {cell_of(purge)} |")
    timed = [r for r in read_rows("menu") if "answers" in r]
    if timed:
        print("\n## Window client: the scene thread's answer time per redrawn picture over the run (ms, median over runs; min to max of the run means)\n")
        print("| variant | runs | pictures | mean | p50 | p90 | p95 | worst |\n|---|---|---|---|---|---|---|---|")
        for v in VARIANTS:
            rows = [r["answers"] for r in timed if r["variant"] == v]
            if rows:
                means = [r["mean"] for r in rows]
                print(f"| {v} | {len(rows)} | {median([r['calls'] for r in rows])} | {median(means):.2f} ({min(means):.2f} to {max(means):.2f}) | " + " | ".join(f"{median([r[k] for r in rows]):.2f}" for k in ("p50", "p90", "p95", "max")) + " |")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    build = sub.add_parser("build")
    build.add_argument("--only", nargs="*", default=[])
    for name in ("micro", "solo", "menu"):
        p = sub.add_parser(name)
        p.add_argument("--rounds", type=int, default=3)
        p.add_argument("--first-round", type=int, default=1, help="the number of the first round (to add rounds to results already written)")
        p.add_argument("--variants", nargs="*", default=list(VARIANTS))
        if name == "solo":
            p.add_argument("--worlds", type=int, default=5)
        if name == "menu":
            p.add_argument("--timing", action="store_true", help="also write the client's own timing log (--timing FILE, the pass times of the window loop) into the run folder")
            p.add_argument("--stop-after", default="menu_idle", help="the last phase of mem_probe.py to run (menu_idle, world_settle, still, ...)")
    sub.add_parser("report")
    args = parser.parse_args()
    return {"build": command_build, "micro": command_micro, "solo": command_solo, "menu": command_menu, "report": command_report}[args.command](args)


if __name__ == "__main__":
    sys.exit(main())
