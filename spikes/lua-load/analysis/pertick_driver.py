#!/usr/bin/env python3
"""Roadmap step 2.7 driver: runs the per-tick benchmark for every (workload, variant, repeat) in its own process.

    python3 -I pertick_driver.py run --out results.jsonl --reps 7 --workloads events_tick,ui_inventory ...
    python3 -I pertick_driver.py summary results.jsonl [--md]

Each run: waits until no game server process is running, pins the process to the least busy core, records the
load average before and after, and appends the RESULT line (plus run metadata) to the output file.
Variants are built with the commands in docs/plans/spikes/lua-pertick.md.
"""
import argparse, json, os, statistics, subprocess, sys, time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
T = os.path.join(ROOT, ".local", "spikes", "lua-load")
VARIANTS = {
    # name: (binary, extra args, extra env)
    # A: stock Lua 5.1.5 with the game's stdlib file and the surface shim (the same Lua-level setup as B, C, D).
    "A": (f"{T}/target-stock/release/lua-load-spike", ["--setup", "game"], {}),
    # A0: stock Lua 5.1.5 with nothing added (only workloads that need no shipped-Lua helpers can run).
    "A0": (f"{T}/target-stock/release/lua-load-spike", ["--setup", "raw"], {}),
    "B": (f"{T}/target-all/release/lua-load-spike", ["--setup", "game"], {}),
    "C": (f"{T}/target-luajit/release/lua-load-spike", ["--setup", "game"], {}),
    "D": (f"{T}/target-luajit/release/lua-load-spike", ["--setup", "game"], {"PZR_JIT": "off"}),
}


# Workshop items loaded on top of the shipped Lua for the mod-heavy case: KillCount, ThisIsYourLife, a bath-and-shower mod,
# a horde-events mod, a chaos mod, an equipment UI, Inventory Tetris, Skyblock, a zombie-behaviour mod, a traits overhaul, seasons.
MOD_WORKLOADS = {"events_mods": "2553809727,3773911887,3592172476,3716405632,3397561666,3775513231,3756446993,2749928925,2840805724,3412105017"}


def game_running():
    me = str(os.getpid())
    for pid in os.listdir("/proc"):
        if not pid.isdigit() or pid == me:
            continue
        try:
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                cmd = f.read().replace(b"\0", b" ").decode(errors="replace")
        except OSError:
            continue
        if "zombie.network.GameServer" in cmd or "ProjectZomboid64" in cmd:
            return True
    return False


def cpu_times():
    out = {}
    with open("/proc/stat") as f:
        for line in f:
            if line.startswith("cpu") and line[3].isdigit():
                p = line.split()
                vals = list(map(int, p[1:9]))
                out[int(p[0][3:])] = (vals[3] + vals[4], sum(vals))
    return out


def idlest_core(skip=(0, 1)):
    a = cpu_times()
    time.sleep(0.25)
    b = cpu_times()
    best, best_idle = None, -1.0
    for c in a:
        if c in skip:
            continue
        di, dt = b[c][0] - a[c][0], max(1, b[c][1] - a[c][1])
        if di / dt > best_idle:
            best, best_idle = c, di / dt
    return best, best_idle


def wait_for_quiet(max_wait):
    t0 = time.time()
    while game_running():
        if time.time() - t0 > max_wait:
            return False
        time.sleep(2)
    return True


def run_one(workload, variant, args, extra):
    binary, vargs, venv = VARIANTS[variant]
    wait_for_quiet(args.max_wait)
    core, idle = idlest_core()
    cmd = ["taskset", "-c", str(core), binary, "--pertick", workload, "--ticks", str(args.ticks), "--warmup", str(args.warmup)]
    cmd += vargs + extra
    if workload in MOD_WORKLOADS:
        cmd += ["--mods", MOD_WORKLOADS[workload]]
    env = dict(os.environ, **venv)
    l0 = os.getloadavg()[0]
    p = subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=args.timeout)
    l1 = os.getloadavg()[0]
    for line in p.stdout.splitlines():
        if line.startswith("RESULT "):
            d = json.loads(line[7:])
            d.update(variant_name=variant, core=core, core_idle=round(idle, 2), load_before=l0, load_after=l1, game_running=game_running())
            return d
    return {"variant_name": variant, "workload": workload, "error": (p.stderr or p.stdout)[-300:], "load_before": l0}


def cmd_run(args):
    workloads = args.workloads.split(",")
    variants = args.variants.split(",")
    extra = args.extra.split() if args.extra else []
    with open(args.out, "a") as out:
        for rep in range(args.reps):
            for w in workloads:
                order = variants[rep % len(variants):] + variants[:rep % len(variants)]
                for v in order:
                    d = run_one(w, v, args, extra)
                    d["rep"] = rep
                    d["tag"] = args.tag
                    out.write(json.dumps(d) + "\n")
                    out.flush()
                    print(f"rep {rep} {w:18s} {v:5s} median={d.get('median_us', 'ERR')} p99={d.get('p99_us', '')} load={d.get('load_before', 0):.1f}", flush=True)


def fmt(x):
    return f"{x:,.1f}" if x >= 10 else f"{x:.2f}"


def cmd_summary(args):
    rows = [json.loads(l) for l in open(args.file) if l.strip()]
    rows = [r for r in rows if "median_us" in r and (not args.tag or r.get("tag") == args.tag)]
    by = {}
    for r in rows:
        by.setdefault((r["workload"], r["variant_name"]), []).append(r)
    workloads = sorted({k[0] for k in by})
    variants = [v for v in VARIANTS if any(k[1] == v for k in by)]
    print("workload | " + " | ".join(f"{v} median us (min-max) | {v} p99" for v in variants))
    for w in workloads:
        cells = []
        for v in variants:
            rs = by.get((w, v), [])
            if not rs:
                cells += ["-", "-"]
                continue
            meds = [r["median_us"] for r in rs]
            p99 = statistics.median(r["p99_us"] for r in rs)
            cells += [f"{fmt(statistics.median(meds))} ({fmt(min(meds))}-{fmt(max(meds))}) n={len(rs)}", fmt(p99)]
        print(f"{w} | " + " | ".join(cells))
    print()
    print("ratios (median of per-repeat medians): B/A  A0/A  C/B  D/B  C/D")
    for w in workloads:
        def m(v):
            rs = by.get((w, v), [])
            return statistics.median(r["median_us"] for r in rs) if rs else None

        def ratio(a, b):
            x, y = m(a), m(b)
            return f"{x / y:.2f}" if x and y else "-"

        print(f"{w}: {ratio('B', 'A')}  {ratio('A0', 'A')}  {ratio('C', 'B')}  {ratio('D', 'B')}  {ratio('C', 'D')}")
    loads = [r["load_before"] for r in rows]
    print(f"\nruns={len(rows)} load average before runs: min {min(loads):.1f} median {statistics.median(loads):.1f} max {max(loads):.1f}")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--out", required=True)
    r.add_argument("--reps", type=int, default=7)
    r.add_argument("--workloads", required=True)
    r.add_argument("--variants", default="A,B,C,D")
    r.add_argument("--ticks", type=int, default=2000)
    r.add_argument("--warmup", type=int, default=500)
    r.add_argument("--extra", default="")
    r.add_argument("--tag", default="")
    r.add_argument("--max-wait", type=int, default=600)
    r.add_argument("--timeout", type=int, default=600)
    s = sub.add_parser("summary")
    s.add_argument("file")
    s.add_argument("--tag", default="")
    s.add_argument("--md", action="store_true")
    a = ap.parse_args()
    {"run": cmd_run, "summary": cmd_summary}[a.cmd](a)
