#!/usr/bin/env python3
"""Benchmark runner: runs a fixed scenario on the stock dedicated server (the oracle) and records the tick timeline,
process cpu and memory, and the machine's state, as one JSON result per run.

    python3 tools/bench/bench.py list
    python3 tools/bench/bench.py run idle_empty --runs 5 --condition quiet
    python3 tools/bench/bench.py run idle_empty --runs 5 --condition loaded
    python3 tools/bench/bench.py report [scenario ...] [--include-unclean]

See tools/bench/README.md (result schema, conditions, validity). Python 3.11+, standard library only (psutil is
used for process figures when installed). Results go to .local/bench/<scenario>/<run-id>.json (gitignored).
"""
import argparse
import hashlib
import importlib.util
import json
import os
import platform
import random
import re
import shutil
import socket
import subprocess
import sys
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import benchlib as bl  # noqa: E402
import botfleet  # noqa: E402

SCENARIO_DIR = HERE / "scenarios"
MOD_FILE = ROOT / "tools" / "oracle_mod" / "media" / "lua" / "server" / "PzrBench.lua"
MOD_ID = "pzr_bench"
SERVER_NAME = "pzr_bench"
OUT_NAME = "pzr_bench_out.txt"
CFG_NAME = "pzr_bench_scenario.txt"
MOD_INFO = f"name=PZR Bench Probe\nid={MOD_ID}\ndescription=Tick timeline recorder for the pzr benchmark runner. Test use only.\n"
SAMPLE_EVERY_S = 1.0
FLUSH_GRACE_S = 4.0            # after the window: let the mod flush its last batch before the server is stopped
BOOT_TIMEOUT_S = 300
BOT_SETTLE_TIMEOUT_S = 600          # bots: login, chunks and (players_bots) the walk to their places
BOT_CPUS = "16-19"                  # bot processes run here, away from the server (8-11,24-27) and the stress
QUIET_MAX_BACKGROUND_CPUS = 0.5  # other processes' cpu use on the pinned cpus above which a quiet run is unclean
STRESS_MIN_SHARE = 0.5           # a loaded run is unclean if the stress used less than this share of its cpus
FATAL_LOG = [re.compile(p) for p in (
    r"GameServer\.main> Exception thrown", r"OutOfMemoryError|StackOverflowError|Exception in thread",
    r"required mod .* not found", r"(ERROR|WARN)\b.*(PzrBench|pzr_bench)", r"Lua.*(error in|stack trace)",
)]


def load_oracle_module():
    """tools/oracle/run.py as a module: its launcher helpers (stop, sha256, server ini) are reused as they are."""
    spec = importlib.util.spec_from_file_location("pzr_oracle_run", ROOT / "tools" / "oracle" / "run.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


# ---------------------------------------------------------------- scenarios

def scenario_path(name):
    return SCENARIO_DIR / f"{name}.toml"


def load_scenario(name):
    path = scenario_path(name)
    if not path.exists():
        raise SystemExit(f"no scenario {name!r}; known: {', '.join(p.stem for p in sorted(SCENARIO_DIR.glob('*.toml')))}")
    raw = path.read_bytes()
    scn = tomllib.loads(raw.decode())
    scn["_sha256"] = hashlib.sha256(raw).hexdigest()
    scn.setdefault("status", "runnable")
    return scn


def cmd_list(_args):
    for path in sorted(SCENARIO_DIR.glob("*.toml")):
        scn = load_scenario(path.stem)
        needs = ",".join(scn.get("needs", [])) or "-"
        print(f"{scn['id']:22} {scn['status']:9} needs={needs:14} {scn.get('title', '')}")
    return 0


# ---------------------------------------------------------------- stress

class Stress:
    """Busy-loop processes pinned one per cpu at a low priority: the 'loaded' condition's background work."""

    def __init__(self, cpus, nice):
        self.cpus, self.nice, self.procs = cpus, nice, []

    def start(self):
        for cpu in self.cpus:
            code = f"import os\nos.sched_setaffinity(0,{{{cpu}}})\nos.nice({self.nice})\nwhile True:\n    pass\n"
            self.procs.append(subprocess.Popen([sys.executable, "-c", code], stdin=subprocess.DEVNULL))

    def pids(self):
        return [p.pid for p in self.procs]

    def alive(self):
        return sum(1 for p in self.procs if p.poll() is None)

    def stop(self):
        for p in self.procs:
            if p.poll() is None:
                p.kill()
        for p in self.procs:
            try:
                p.wait(10)
            except subprocess.TimeoutExpired:
                pass


# ---------------------------------------------------------------- one run

def free_udp_port_pair():
    for _ in range(200):
        base = random.randrange(20000, 40000, 2)
        socks = []
        try:
            for port in (base, base + 1):
                s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
                socks.append(s)
                s.bind(("0.0.0.0", port))
            return base
        except OSError:
            continue
        finally:
            for s in socks:
                s.close()
    raise SystemExit("no free UDP port pair")


def server_ini(oracle, scn, port):
    text = oracle.INI.format(mods=MOD_ID, map=scn.get("server", {}).get("map", "Muldraugh, KY"), port=port, udp=port + 1)
    for key, value in scn.get("server", {}).get("ini", {}).items():
        text += f"{key}={value}\n"
    return text


def sandbox_file(sandbox):
    return "SandboxVars = {\n" + "".join(f"    {k} = {v},\n" for k, v in sandbox.items()) + "}\n"


def write_scratch(oracle, scn, cfg, run_id, port, flush_every):
    """The run's private cache directory: server settings, the bench mod, the scenario config. Never ~/Zomboid."""
    cache = Path(cfg["scratch"]["runs"]) / f"bench-{run_id}"
    mod_root = cache / "mods" / MOD_ID
    for d in ("Server", "Lua", "common/media", "42/media/lua/server"):
        (cache / d if d in ("Server", "Lua") else mod_root / d).mkdir(parents=True, exist_ok=True)
    for d in ("AnimSets", "actiongroups"):  # the game probes these in every mod folder
        (mod_root / "common/media" / d).mkdir(exist_ok=True)
        (mod_root / "42/media" / d).mkdir(exist_ok=True)
    (mod_root / "42" / "mod.info").write_text(MOD_INFO)
    shutil.copy(MOD_FILE, mod_root / "42/media/lua/server/PzrBench.lua")
    setup = {"id": scn["id"], "flush_every": flush_every, **{k: v for k, v in scn.get("setup", {}).items()}}
    (cache / "Lua" / CFG_NAME).write_text("".join(f"{k}={v}\n" for k, v in setup.items()))
    (cache / "Server" / f"{SERVER_NAME}.ini").write_text(server_ini(oracle, scn, port))
    if scn.get("server", {}).get("sandbox"):
        (cache / "Server" / f"{SERVER_NAME}_SandboxVars.lua").write_text(sandbox_file(scn["server"]["sandbox"]))
    if scn.get("server", {}).get("pathfind", "native") == "java":
        (cache / "debug-options.ini").write_text(oracle.PATHFIND_JAVA["debug-options.ini"])
    return cache


def pin_and_renice(cpus, nice):
    """preexec function for the server: restrict it to the cpus and set its priority (inherited by the java process)."""
    def apply():
        os.sched_setaffinity(0, set(cpus))
        if nice:
            os.nice(nice)
    return apply


def read_mod_lines(path):
    rows, bad = [], 0
    if path.exists():
        for line in path.read_text(errors="replace").splitlines():
            try:
                rows.append(json.loads(line))
            except ValueError:
                bad += 1
    return rows, bad


def java_pid_of(root_pid):
    for pid in bl.descendants(root_pid):
        if bl.process_comm(pid) == "java":
            return pid
    return None


def wait_for_idle_oracle(max_wait_s, own):
    """Wait until no other game process runs. Returns (seconds waited, game processes still seen)."""
    t0 = time.time()
    while True:
        seen = bl.foreign_game_processes(own)
        if not seen or time.time() - t0 >= max_wait_s:
            return round(time.time() - t0, 1), seen
        time.sleep(5)


class Window:
    """Everything measured while the scenario runs: periodic samples and before/after snapshots."""

    def __init__(self, pinned, tree_root, java_pid, stress, own_extra):
        self.pinned, self.tree_root, self.java_pid = pinned, tree_root, java_pid
        self.stress, self.own_extra = stress, set(own_extra)
        self.stress_pids = stress.pids() if stress else []
        self.samples, self.foreign_seen = [], {}

    def tree(self):
        return bl.descendants(self.tree_root)

    def snapshot(self):
        pids = self.tree()
        cpu, rss, threads = bl.tree_figures(pids)
        per_cpu, _ = bl.read_cpu_jiffies()
        stress_j = ({cpu: bl.process_jiffies(p.pid) or 0 for cpu, p in zip(self.stress.cpus, self.stress.procs)}
                    if self.stress else {})
        return {"t": time.time(), "stress_j": stress_j, "cpu_s": cpu, "rss_kb": rss, "threads": threads, "per_cpu": per_cpu,
                "threads_cpu": bl.thread_cpu_s(self.java_pid), "load": bl.read_loadavg(),
                "procs": bl.process_snapshot(set(pids) | set(self.stress_pids) | self.own_extra)}

    def sample(self, start):
        snap = self.snapshot()
        for g in bl.foreign_game_processes(set(self.tree()) | self.own_extra):
            self.foreign_seen[g["pid"]] = g
        prev = self.samples[-1]["_snap"] if self.samples else start
        self.samples.append({
            "t_s": round(snap["t"] - start["t"], 2), "cpu_s": round(snap["cpu_s"] - start["cpu_s"], 3),
            "rss_kb": snap["rss_kb"], "threads": snap["threads"], "load1": snap["load"][0],
            "idle_pct_all": bl.idle_percent(prev["per_cpu"], snap["per_cpu"]),
            "idle_pct_pinned": bl.idle_percent(prev["per_cpu"], snap["per_cpu"], self.pinned),
            "_snap": snap})


def tick_series(rows, t0_ms, t1_ms):
    """Per-tick wall times (ms) inside [t0_ms, t1_ms] from the mod's batches, and the number of ticks missing
    from the mod's numbering inside that span."""
    ts, missing, last_n = [], 0, None
    for row in rows:
        if row.get("kind") != "ticks":
            continue
        for i, t in enumerate(row["t"]):
            n = row["first"] + i
            if t0_ms <= t <= t1_ms:
                if last_n is not None and n != last_n + 1:
                    missing += n - last_n - 1
                last_n = n
                ts.append(t)
    return ts, missing


def workload_rate(rows, t0_ms, t1_ms):
    """Workload units done per tick between the first and the last batch inside the window (None if < 2 batches)."""
    batches = [(r["first"] + len(r["t"]) - 1, r["units"], r["checksum"]) for r in rows
               if r.get("kind") == "ticks" and r["t"] and t0_ms <= r["t"][-1] <= t1_ms]
    if len(batches) < 2 or batches[-1][0] == batches[0][0]:
        return None, None
    return (batches[-1][1] - batches[0][1]) / (batches[-1][0] - batches[0][0]), batches[-1][2]


def per_window_cost(samples, start, game_tid, tick_times_ms):
    """Game-thread cpu per tick (ms) in each sample window of about one second: the thread's cpu time in the
    window divided by the ticks that ran in it. The coarse stand-in for a per-tick cost the stock server cannot give."""
    out, prev_cpu, prev_ms = [], start["threads_cpu"].get(game_tid, ("", 0.0))[1], start["t"] * 1000
    for s in samples:
        cpu = s["_snap"]["threads_cpu"].get(game_tid, ("", None))[1]
        now_ms = s["_snap"]["t"] * 1000
        ticks = sum(1 for t in tick_times_ms if prev_ms < t <= now_ms)
        if cpu is not None and ticks:
            out.append(round(1000 * (cpu - prev_cpu) / ticks, 4))
        prev_cpu, prev_ms = cpu if cpu is not None else prev_cpu, now_ms
    return out


def check(results, name, ok, detail):
    results.append({"check": name, "ok": bool(ok), "detail": detail})


def census_in_window(rows, t0_ms, t1_ms):
    return [r for r in rows if r.get("kind") == "census" and t0_ms <= r["ms"] <= t1_ms]


def bots_result(ctx, rows, checks, seconds):
    """The `bots` block of a result and the validity checks for scenarios with bots: every bot connected and loaded to
    the end of the window, the server loaded at least the wanted chunks around them, the zombie count is as the scenario says."""
    fleet, scn = ctx["fleet"], ctx["scn"]
    want = scn.get("validity", {})
    finals = [s for s in ctx.get("bot_status_end", [])]
    census = census_in_window(rows, ctx["t0_ms"], ctx["t1_ms"])
    per_bot = []
    for i, pid in enumerate(fleet.pids()):
        j0, j1 = ctx.get("bot_cpu_start", {}).get(pid), ctx.get("bot_cpu_end", {}).get(pid)
        st = finals[i] if i < len(finals) and finals[i] else {}
        per_bot.append({"user": st.get("user"), "pid": pid, "phase": st.get("phase"), "player": st.get("player"),
                        "spawn": st.get("spawn"), "chunks_loaded": st.get("chunks_loaded"),
                        "chunk_bytes": st.get("chunk_bytes"), "packets_in": st.get("packets_in"),
                        "zombie_lists": st.get("zombie_lists"), "link": st.get("link"),
                        "cpu_s": round((j1 - j0) / bl.CLK_TCK, 3) if j0 is not None and j1 is not None else None})
    check(checks, "bots_connected_to_the_end", ctx.get("bots_alive_end") == fleet.count and
          all(b["phase"] == "in_world" for b in per_bot), f"{ctx.get('bots_alive_end')} of {fleet.count} bot processes alive, "
          f"phases {sorted({str(b['phase']) for b in per_bot})}")
    min_chunks = want.get("min_loaded_chunks")
    if min_chunks is not None:
        low = census[-1]["chunks"] if census else None
        need = int(min_chunks) * fleet.count
        check(checks, "server_loaded_chunks_around_bots", low is not None and low >= need,
              f"census chunks {low} (last in window), need {need} ({min_chunks} per bot)")
    zombies = want.get("zombies")
    if zombies is not None and census:
        got = [r["zombies"] for r in census]
        ok = (max(got) == 0) if zombies == "none" else (min(got) >= int(zombies))
        check(checks, "zombie_count_as_scenario_says", ok, f"zombies in the cell over the window: min {min(got)}, max {max(got)}, want {zombies}")
    cpu = [b["cpu_s"] for b in per_bot if b["cpu_s"] is not None]
    return {"count": fleet.count, "cpus": ctx["args"].bot_cpus, "stand_at": fleet.stand_at, "per_bot": per_bot,
            "cpu_s_total": round(sum(cpu), 3) if cpu else None, "cpu_per_bot_cpus_used": round(sum(cpu) / seconds, 3) if cpu else None,
            "census": [{k: r[k] for k in ("tick", "ms", "players", "zombies", "chunks")} for r in census]}


def build_result(ctx):
    """Assemble the result dict (schema pzr-bench-result/1) and its validity checks from a finished run."""
    scn, args, start, end, win = ctx["scn"], ctx["args"], ctx["start"], ctx["end"], ctx["window"]
    rows, bad_rows = read_mod_lines(ctx["cache"] / "Lua" / OUT_NAME)
    log_text = (ctx["cache"] / "server.log").read_text(errors="replace")
    ts, missing = tick_series(rows, ctx["t0_ms"], ctx["t1_ms"])
    intervals = [b - a for a, b in zip(ts, ts[1:])]
    seconds = max(end["t"] - start["t"], 0.001)
    ready = next((r for r in rows if r.get("kind") == "ready"), None)
    errors = [r for r in rows if r.get("kind") == "error"]
    nominal = scn.get("run", {}).get("nominal_tick_hz", 10)
    # thread cpu in the window; the busiest thread named like the launcher's main thread is the game thread
    thr = {}
    for tid, (name, s1) in end["threads_cpu"].items():
        thr[tid] = (name, s1 - start["threads_cpu"].get(tid, (name, 0.0))[1])
    top = sorted(thr.items(), key=lambda kv: -kv[1][1])[:6]
    game_tid = max((t for t, v in thr.items() if v[0] == "java"), key=lambda t: thr[t][1], default=None)
    game = thr[game_tid] if game_tid is not None else None
    window_cost = per_window_cost(win.samples, start, game_tid, ts)
    cpu_s = end["cpu_s"] - start["cpu_s"]
    n_ticks = len(ts)
    checks = []
    fatal = [ln[:160] for ln in log_text.splitlines() if any(p.search(ln) for p in FATAL_LOG)]
    check(checks, "server_started_no_fatal_log", "*** SERVER STARTED ****" in log_text and not fatal,
          f"fatal_lines={len(fatal)} {fatal[:2]}")
    check(checks, "mod_ready", ready is not None and not errors and not bad_rows,
          f"ready={ready is not None} mod_errors={[e.get('message') for e in errors][:1]} unparseable={bad_rows}")
    check(checks, "process_alive_through_window", ctx["alive_at_end"], f"server alive at window end: {ctx['alive_at_end']}")
    check(checks, "pinned_to_cpus", ctx["allowed"] == bl.format_cpus(ctx["pinned"]),
          f"asked {bl.format_cpus(ctx['pinned'])}, process has {ctx['allowed']}")
    min_ticks = int(0.5 * nominal * args.measure_s)
    check(checks, "enough_ticks_in_window", n_ticks >= min_ticks, f"{n_ticks} ticks, need at least {min_ticks}")
    check(checks, "tick_series_contiguous", missing == 0, f"{missing} ticks missing from the mod's numbering")
    units_per_tick, checksum = workload_rate(rows, ctx["t0_ms"], ctx["t1_ms"])
    want_units = scn.get("validity", {}).get("units_per_tick")
    if want_units is not None:
        check(checks, "workload_ran_every_tick", units_per_tick is not None and abs(units_per_tick - want_units) < 1e-6,
              f"{units_per_tick} units per tick, scenario says {want_units}")
    bots_block = bots_result(ctx, rows, checks, seconds) if ctx.get("fleet") else None
    lock_ok = ctx["jar_hash"] == ctx["lock"]["jar"]["sha256"]
    ver = re.search(r"version=(\S+)", log_text)
    check(checks, "build_matches_lock", lock_ok and bool(ver) and ver.group(1).startswith(ctx["lock"]["game_version_constant"]),
          f"jar_sha256_equal={lock_ok} log_version={ver and ver.group(1)}")
    # cleanliness: is the run what its condition label says (not a validity matter)
    unclean = []
    if win.foreign_seen:
        unclean.append("other game processes ran during the window: " + ", ".join(
            f"{g['kind']} pid {g['pid']} nice {g['nice']}" for g in win.foreign_seen.values()))
    background = bl.background_load(start["procs"], end["procs"], seconds)
    busy_pinned = bl.busy_cpus_equivalent(start["per_cpu"], end["per_cpu"], ctx["pinned"], seconds)
    stress_used, stress_on_pinned = None, 0.0
    if args.condition == "loaded":
        used = {c: (end["stress_j"][c] - start["stress_j"][c]) / bl.CLK_TCK / seconds for c in end["stress_j"]}
        stress_used = sum(used.values())
        stress_on_pinned = sum(v for c, v in used.items() if c in ctx["pinned"])
        if ctx["stress"].alive() < len(ctx["stress_pids"]):
            unclean.append("a stress process died")
        if stress_used < STRESS_MIN_SHARE * len(used):
            unclean.append(f"the stress used only {stress_used:.1f} of {len(used)} cpus")
    other_on_pinned = max(busy_pinned - cpu_s / seconds - stress_on_pinned, 0.0)
    if args.condition == "quiet" and other_on_pinned > args.quiet_max_background:
        unclean.append(f"other processes used {other_on_pinned:.2f} cpus of the pinned set (limit {args.quiet_max_background})")
    ok_all = all(c["ok"] for c in checks)
    return {
        "schema": bl.SCHEMA, "scenario": scn["id"], "scenario_sha256": scn["_sha256"],
        "scenario_title": scn.get("title", ""), "run_id": ctx["run_id"], "label": args.label,
        "implementation": {"name": "stock-oracle", "game_version": ctx["lock"]["game_version_constant"],
                           "build_id": ctx["lock"]["steam_build_id"], "jar_sha256": ctx["jar_hash"],
                           "launcher": "start-server.sh, -cachedir scratch, -nosteam", "java_cmd": ctx["java_cmd"][:400]},
        "condition": args.condition, "valid": ok_all, "clean": ok_all and not unclean, "unclean_reasons": unclean,
        "checks": checks, "started_utc": ctx["started_utc"],
        "window": {"warmup_s": args.warmup_s, "measure_s": args.measure_s, "seconds": round(seconds, 2),
                   "wall_start_ms": ctx["t0_ms"], "wall_end_ms": ctx["t1_ms"], "nominal_tick_hz": nominal},
        "setup": ready or {}, "bots": bots_block,
        "ticks": {"count": n_ticks, "per_second": round(n_ticks / seconds, 3) if seconds else None,
                  "interval_ms": intervals, "work_ms": None, "window_cost_ms": window_cost, "workload_units_per_tick": units_per_tick, "workload_checksum": checksum},
        "process": {"cpu_s": round(cpu_s, 3), "cpu_ms_per_tick": round(1000 * cpu_s / n_ticks, 4) if n_ticks else None,
                    "game_thread_ms_per_tick": round(1000 * game[1] / n_ticks, 4) if game and n_ticks else None,
                    "game_thread_tid": game_tid,
                    "rss_kb_start": start["rss_kb"], "rss_kb_end": end["rss_kb"], "rss_kb_peak": ctx["rss_peak_kb"],
                    "threads_end": end["threads"],
                    "top_threads": [{"tid": tid, "name": name, "cpu_s": round(s, 3)} for tid, (name, s) in top],
                    "samples": [{k: v for k, v in s.items() if k != "_snap"} for s in win.samples]},
        "environment": {
            "host": platform.node(), "kernel": platform.release(), "python": platform.python_version(),
            "psutil": bl.psutil.__version__ if bl.psutil else None, "logical_cpus": os.cpu_count(),
            "cpu_model": next((l.split(":", 1)[1].strip() for l in Path("/proc/cpuinfo").read_text().splitlines()
                               if l.startswith("model name")), "?"),
            "pinned_cpus": bl.format_cpus(ctx["pinned"]), "server_nice": args.nice,
            "load_avg_start": start["load"], "load_avg_end": end["load"],
            "load1_max_in_window": max((s["load1"] for s in win.samples), default=None),
            "cpu_idle_pct_all": bl.idle_percent(start["per_cpu"], end["per_cpu"]),
            "cpu_idle_pct_pinned": bl.idle_percent(start["per_cpu"], end["per_cpu"], ctx["pinned"]),
            "pinned_cpus_busy": round(busy_pinned, 3), "other_cpus_busy_on_pinned": round(other_on_pinned, 3),
            "background_top": background,
            "game_processes_before_start": ctx["foreign_at_start"], "waited_for_idle_s": ctx["waited_s"],
            "game_processes_seen_during_window": list(win.foreign_seen.values()),
            "stress": ({"cpus": bl.format_cpus(args.stress_cpu_list), "nice": args.stress_nice,
                        "processes": len(ctx["stress_pids"]), "alive_at_end": ctx["stress"].alive(),
                        "cpus_used_in_window": round(stress_used, 2),
                        "cpus_used_on_server_cpus": round(stress_on_pinned, 2)}
                       if args.condition == "loaded" else None),
        },
    }


def run_once(args, scn, oracle, cfg, lock, jar_hash):
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    pinned = args.cpu_list
    own = {os.getpid(), os.getppid()}
    waited, foreign = wait_for_idle_oracle(args.wait_idle_now, own)
    if foreign and not args.allow_busy:
        raise SystemExit(f"other game processes still running after {waited}s: {foreign}; use --allow-busy to run anyway")
    port = free_udp_port_pair()
    cache = write_scratch(oracle, scn, cfg, run_id, port, args.flush_every)
    stress = Stress(args.stress_cpu_list, args.stress_nice) if args.condition == "loaded" else None
    if stress:
        stress.start()
        time.sleep(2)
    inst = Path(cfg["install"]["oracle"])
    argv = ["bash", str(inst / "start-server.sh"), f"-cachedir={cache}", "-servername", SERVER_NAME,
            "-adminpassword", "pzr-bench", "-nosteam", *scn.get("server", {}).get("args", [])]
    log = open(cache / "server.log", "wb")
    started_utc = datetime.now(timezone.utc).isoformat()
    proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=log, stderr=subprocess.STDOUT, start_new_session=True,
                            preexec_fn=pin_and_renice(pinned, args.nice))
    fleet = (botfleet.BotFleet(scn["bots"], port, cache / "bots", bl.parse_cpus(args.bot_cpus))
             if scn.get("bots") else None)
    ctx = {"scn": scn, "args": args, "cache": cache, "run_id": run_id, "lock": lock, "jar_hash": jar_hash,
           "pinned": pinned, "started_utc": started_utc, "waited_s": waited, "foreign_at_start": foreign,
           "stress": stress, "stress_pids": stress.pids() if stress else [], "alive_at_end": False,
           "allowed": None, "java_cmd": "", "rss_peak_kb": None, "fleet": fleet}
    try:
        t0 = time.time()
        out = cache / "Lua" / OUT_NAME
        phase = "boot"
        while time.time() - t0 < args.boot_timeout:
            time.sleep(0.5)
            rows, _ = read_mod_lines(out)
            if any(r.get("kind") == "ready" for r in rows):
                phase = "ready"
                break
            if any(r.get("kind") == "error" for r in rows) or proc.poll() is not None:
                phase = "failed"
                break
        java = java_pid_of(proc.pid)
        if phase != "ready" or java is None:
            ctx.update(alive_at_end=proc.poll() is None, window=Window(pinned, proc.pid, java or proc.pid, stress, own))
            start = end = ctx["window"].snapshot()
            ctx.update(start=start, end=end, t0_ms=bl.now_ms(), t1_ms=bl.now_ms())
            return finish(ctx, proc, log, f"did not reach ready ({phase}) after {round(time.time() - t0, 1)} s")
        ctx["allowed"] = bl.allowed_cpus(java)
        ctx["java_cmd"] = bl.process_cmdline(java)
        print(f"  ready after {time.time() - t0:.0f} s; warmup {args.warmup_s} s, measure {args.measure_s} s", flush=True)
        if fleet:
            fleet.start()
            own = own | set(fleet.pids())
            settled, why = fleet.wait_settled(scn["bots"].get("settle_timeout_s", BOT_SETTLE_TIMEOUT_S))
            print(f"  {fleet.count} bot(s) {'settled' if settled else 'NOT settled: ' + why}", flush=True)
            if not settled:
                ctx.update(alive_at_end=proc.poll() is None, window=Window(pinned, proc.pid, java, stress, own))
                start = end = ctx["window"].snapshot()
                ctx.update(start=start, end=end, t0_ms=bl.now_ms(), t1_ms=bl.now_ms())
                return finish(ctx, proc, log, "bots did not settle: " + why)
        time.sleep(args.warmup_s)
        win = Window(pinned, proc.pid, java, stress, own)
        start = win.snapshot()
        if fleet:
            ctx["bot_cpu_start"] = {p: bl.process_jiffies(p) or 0 for p in fleet.pids()}
        ctx["t0_ms"] = bl.now_ms()
        deadline = start["t"] + args.measure_s
        while time.time() < deadline:
            time.sleep(max(0.0, min(SAMPLE_EVERY_S, deadline - time.time())))
            win.sample(start)
            if proc.poll() is not None:
                break
        end = win.snapshot()
        ctx["t1_ms"] = bl.now_ms()
        if fleet:
            ctx["bot_cpu_end"] = {p: bl.process_jiffies(p) or 0 for p in fleet.pids()}
            ctx["bot_status_end"] = fleet.statuses()
            ctx["bots_alive_end"] = fleet.alive()
        ctx["alive_at_end"] = proc.poll() is None
        ctx["rss_peak_kb"] = bl.peak_rss_kb(win.tree())
        time.sleep(FLUSH_GRACE_S)
        ctx.update(start=start, end=end, window=win)
        return finish(ctx, proc, log, None)
    finally:
        if fleet:
            fleet.stop()
        if stress:
            stress.stop()
        if proc.poll() is None:
            oracle.stop(proc)
        log.close()


def finish(ctx, proc, log, failure):
    oracle_stop = None
    if proc.poll() is None:
        oracle_stop = "stopped by the runner"
    result = build_result(ctx)
    if failure:
        result["valid"], result["clean"] = False, False
        result["checks"].append({"check": "reached_measurement", "ok": False, "detail": failure})
    result["server_stop"] = oracle_stop
    return result


def store(result, cfg, keep_scratch, cache):
    base = ROOT / ".local" / "bench" / result["scenario"]
    dest = base / (f"{result['run_id']}.json" if result["valid"] else f"discarded/{result['run_id']}.json")
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(json.dumps(result, separators=(",", ":")) + "\n")
    if not keep_scratch:
        shutil.rmtree(cache, ignore_errors=True)
    return dest


def describe(result):
    p, t, e = result["process"], result["ticks"], result["environment"]
    iv = bl.summarize(t["interval_ms"])
    print(f"  {'VALID' if result['valid'] else 'DISCARDED'}{'' if result['clean'] or not result['valid'] else ' (unclean)'}: "
          f"ticks={t['count']} ({t['per_second']}/s) interval p50={iv.get('median')} p99={iv.get('p99')} max={iv.get('max')} ms; "
          f"cpu/tick={p['cpu_ms_per_tick']} ms game-thread/tick={p['game_thread_ms_per_tick']} ms rss peak="
          f"{(p['rss_kb_peak'] or 0) // 1024} MB; load {e['load_avg_start'][0]}->{e['load_avg_end'][0]}, "
          f"pinned idle {e['cpu_idle_pct_pinned'] and round(e['cpu_idle_pct_pinned'], 1)}%")
    for c in result["checks"]:
        if not c["ok"]:
            print(f"    FAIL {c['check']}: {c['detail']}")
    for why in result["unclean_reasons"]:
        print(f"    unclean: {why}")


def cmd_run(args):
    scn = load_scenario(args.scenario)
    if scn["status"] != "runnable":
        raise SystemExit(f"scenario {scn['id']} is a stub (needs {scn.get('needs')}); it cannot run on the headless server")
    run_cfg = scn.get("run", {})
    args.warmup_s = args.warmup_s if args.warmup_s is not None else run_cfg.get("warmup_s", 20)
    args.measure_s = args.measure_s if args.measure_s is not None else run_cfg.get("measure_s", 60)
    args.cpu_list = bl.quietest_cores(4) if args.cpus == "auto" else bl.parse_cpus(args.cpus)
    print(f"server pinned to cpus {bl.format_cpus(args.cpu_list)}", flush=True)
    args.stress_cpu_list = bl.parse_cpus(args.stress_cpus)
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    lock = json.loads((ROOT / "research-lock.json").read_text())
    oracle = load_oracle_module()
    jar_hash = oracle.sha256(Path(cfg["install"]["oracle"]) / "projectzomboid.jar")
    stored = []
    for i in range(args.runs):
        print(f"[{scn['id']} {args.condition} run {i + 1}/{args.runs}] load {bl.read_loadavg()}", flush=True)
        args.wait_idle_now = args.wait_idle if i == 0 else 0  # the long wait only before the first run of a command
        result = run_once(args, scn, oracle, cfg, lock, jar_hash)
        describe(result)
        cache = Path(cfg["scratch"]["runs"]) / f"bench-{result['run_id']}"
        stored.append(store(result, cfg, args.keep_scratch, cache))
        print(f"  -> {stored[-1]}", flush=True)
    return 0


# ---------------------------------------------------------------- report

def fmt(v, digits=2):
    return "-" if v is None else f"{v:.{digits}f}"


def cmd_report(args):
    base = ROOT / ".local" / "bench"
    paths = [base / s for s in args.scenarios] if args.scenarios else [base]
    results = bl.load_results(paths)
    everything = bl.group_results(results, include_unclean=True)
    groups = bl.group_results(results, include_unclean=args.include_unclean)
    if not everything:
        print("no valid results")
        return 1
    for (scenario, condition), all_runs in sorted(everything.items()):
        runs = groups.get((scenario, condition), [])
        discarded = sum(1 for r in results if r["scenario"] == scenario and r["condition"] == condition and not r["valid"])
        print(f"\n== {scenario} / {condition}: {len(runs)} runs used ({len(all_runs)} valid, {len(all_runs) - len(runs)} "
              f"unclean left out, {discarded} invalid)")
        if not runs:
            continue
        agg = bl.aggregate(runs)
        env = runs[0]["environment"]
        print(f"   pinned {env['pinned_cpus']}, load avg at start {[r['environment']['load_avg_start'][0] for r in runs]}")
        print(f"   {'metric':34} {'median':>10} {'min':>10} {'max':>10} {'p95':>10}   (over {len(runs)} runs)")
        for path, label in bl.METRIC_PATHS:
            s = agg["metrics"].get(path)
            if s:
                print(f"   {label:34} {fmt(s['median'], 3):>10} {fmt(s['min'], 3):>10} {fmt(s['max'], 3):>10} {fmt(s['p95'], 3):>10}")
        for name, s in agg["pooled"].items():
            print(f"   pooled {name}: n={s['n']} p50={fmt(s['median'])} p95={fmt(s['p95'])} p99={fmt(s['p99'])} "
                  f"p99.9={fmt(s['p999'])} max={fmt(s['max'])}")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("list", help="list scenarios").set_defaults(fn=cmd_list)
    r = sub.add_parser("run", help="run a scenario")
    r.add_argument("scenario")
    r.add_argument("--runs", type=int, default=5)
    r.add_argument("--condition", choices=("quiet", "loaded"), default="quiet")
    r.add_argument("--cpus", default="8-11,24-27", help="cpus the server is pinned to: a list, or 'auto' for the 4 least busy physical cores "
                                                     "(chosen once per command; default 8-11,24-27 = 4 cores, both threads)")
    r.add_argument("--nice", type=int, default=0, help="server priority (default 0)")
    r.add_argument("--stress-cpus", default="8-15,24-31", help="loaded condition: cpus that get a busy loop (default: half of the 32)")
    r.add_argument("--stress-nice", type=int, default=19)
    r.add_argument("--bot-cpus", default=BOT_CPUS, help="cpus the bot processes are pinned to (scenarios with [bots])")
    r.add_argument("--warmup-s", type=float, default=None)
    r.add_argument("--measure-s", type=float, default=None)
    r.add_argument("--flush-every", type=int, default=20, help="ticks per output batch of the mod")
    r.add_argument("--boot-timeout", type=int, default=BOOT_TIMEOUT_S)
    r.add_argument("--wait-idle", type=float, default=600, help="wait up to this many seconds for other game processes to end")
    r.add_argument("--allow-busy", action="store_true", help="run even if other game processes are still running (recorded)")
    r.add_argument("--quiet-max-background", type=float, default=QUIET_MAX_BACKGROUND_CPUS)
    r.add_argument("--label", default="", help="free text stored with each result")
    r.add_argument("--keep-scratch", action="store_true")
    r.set_defaults(fn=cmd_run)
    rep = sub.add_parser("report", help="aggregate stored results")
    rep.add_argument("scenarios", nargs="*")
    rep.add_argument("--include-unclean", action="store_true")
    rep.set_defaults(fn=cmd_report)
    args = ap.parse_args()
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
