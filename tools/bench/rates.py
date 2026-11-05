#!/usr/bin/env python3
"""Update-rate measurement of the stock dedicated server (the oracle): how many world updates per wall second, how steady,
and how fast the game clock moves, under different loads.

    python3 tools/bench/rates.py run --label empty_pause_false --pause-empty false
    python3 tools/bench/rates.py run --label bots4 --bots 4 --warmup-s 60 --measure-s 180
    python3 tools/bench/rates.py run --label zombies --bots 1 --zombies 40 --stress-cpus 4-7 --stress-nice 19
    python3 tools/bench/rates.py report .local/rates/*/result.json

One `run` starts one server in a scratch cache directory (never ~/Zomboid) with the probe mod `PzrRate.lua`
(tools/oracle_mod), optionally bots (tools/protocol/bot.py), optional busy-loop processes, waits for the warm-up, measures,
stops everything by exact pid and writes `.local/rates/<run-id>/{result.json,rate_out.jsonl,server.log}`.

Measured per run (see docs/design/time-and-determinism.md): the wall-clock stamp (1 ms resolution) of every call of the
always-firing tick event (OnTickEvenPaused), of the normal tick event (OnTick) and of the game-time events (EveryOneMinute,
EveryTenMinutes, EveryHours); intervals (median, p99, max); calls per wall second; the game clock (world age hours) per wall
second; the game's own frame-time multiplier per update; the server log's frame counter (the `f:` field of log lines) against
the mod's counter. Python 3.11+, standard library only.
"""
import argparse
import importlib.util
import json
import os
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

MOD_FILE = ROOT / "tools" / "oracle_mod" / "media" / "lua" / "server" / "PzrRate.lua"
MOD_ID = "pzr_rate"
SERVER_NAME = "pzr_rate"
OUT_NAME, CFG_NAME = "pzr_rate_out.txt", "pzr_rate_scenario.txt"
RESULT_DIR = ROOT / ".local" / "rates"
DEFAULT_SERVER_CPUS = "4-7,20-23"
DEFAULT_BOT_CPUS = "0-3"
BOOT_TIMEOUT_S = 240
BOT_SETTLE_TIMEOUT_S = 720
FLUSH_GRACE_S = 6.0
INI = """Mods={mods}
Map=Muldraugh, KY
Open=true
UPnP=false
PauseEmpty={pause}
DefaultPort={port}
UDPPort={udp}
SpawnPoint=10640,9400,0
SleepAllowed=true
SleepNeeded=false
"""
SANDBOX_NO_ZOMBIES = "ZombieConfig = { PopulationMultiplier = 0.0, PopulationStartMultiplier = 0.0, PopulationPeakMultiplier = 0.0, RespawnMultiplier = 0.0 }"
SANDBOX_POPULATION = "ZombieConfig = { PopulationMultiplier = 2.0, PopulationStartMultiplier = 2.0, PopulationPeakMultiplier = 2.0 }"
LOG_MARK = re.compile(r"f:(\d+) st:[\d,]+> \[pzr_rate\] n=(\d+) ms=(\d+)")


def load_oracle_module():
    spec = importlib.util.spec_from_file_location("pzr_oracle_run", ROOT / "tools" / "oracle" / "run.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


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


class Fleet(botfleet.BotFleet):
    """Bots count as settled when they stand at their place with their chunks; a few chunks the server never sends (the map edge)
    stay pending in the stock fleet's rule, so this one does not wait for them."""

    def settled(self, st, i):
        if not st or st.get("phase") != "in_world" or st.get("chunks_loaded", 0) < self.min_chunks or st.get("moving") or st.get("target"):
            return False
        if self.stand_at:
            return abs(st["player"][0] - self.stand_at[i][0] - 0.5) < 1 and abs(st["player"][1] - self.stand_at[i][1] - 0.5) < 1
        return True


class Stress:
    """Busy-loop processes pinned one per cpu at a given priority (nice 19 = the bench README's loaded condition)."""

    def __init__(self, cpus, nice):
        self.cpus, self.nice, self.procs = cpus, nice, []

    def start(self):
        for cpu in self.cpus:
            code = f"import os\nos.sched_setaffinity(0,{{{cpu}}})\nos.nice({self.nice})\nwhile True:\n    pass\n"
            self.procs.append(subprocess.Popen([sys.executable, "-c", code], stdin=subprocess.DEVNULL))

    def stop(self):
        for p in self.procs:
            if p.poll() is None:
                p.kill()
        for p in self.procs:
            try:
                p.wait(10)
            except subprocess.TimeoutExpired:
                pass


def read_rows(path):
    rows = []
    if path.exists():
        for line in path.read_text(errors="replace").splitlines():
            try:
                rows.append(json.loads(line))
            except ValueError:
                pass
    return rows


def pinned(cpus, nice):
    def apply():
        os.sched_setaffinity(0, set(cpus))
        if nice:
            os.nice(nice)
    return apply


def write_scratch(args, run_id, port):
    cache = Path(args.scratch_root) / f"rate-{run_id}"
    mod_root = cache / "mods" / MOD_ID
    (cache / "Server").mkdir(parents=True, exist_ok=True)
    (cache / "Lua").mkdir(parents=True, exist_ok=True)
    for d in ("common/media", "42/media/lua/server"):
        (mod_root / d).mkdir(parents=True, exist_ok=True)
    for d in ("AnimSets", "actiongroups"):
        (mod_root / "common/media" / d).mkdir(exist_ok=True)
        (mod_root / "42/media" / d).mkdir(exist_ok=True)
    (mod_root / "42" / "mod.info").write_text(f"name=PZR Rate Probe\nid={MOD_ID}\ndescription=Update-rate probe. Test use only.\n")
    shutil.copy(MOD_FILE, mod_root / "42/media/lua/server/PzrRate.lua")
    ini = INI.format(mods=MOD_ID, pause=args.pause_empty, port=port, udp=port + 1)
    for kv in args.ini:
        ini += kv + "\n"
    (cache / "Server" / f"{SERVER_NAME}.ini").write_text(ini)
    sandbox = {"ZombieConfig": (SANDBOX_POPULATION if args.population else SANDBOX_NO_ZOMBIES).split("= ", 1)[1]}
    lines = "".join(f"    {k} = {v},\n" for k, v in sandbox.items())
    for kv in args.sandbox:
        k, v = kv.split("=", 1)
        lines += f"    {k.strip()} = {v.strip()},\n"
    (cache / "Server" / f"{SERVER_NAME}_SandboxVars.lua").write_text("SandboxVars = {\n" + lines + "}\n")
    cfg = {"id": args.label, "zombies": args.zombies, "sleep": args.sleep, "flush_every": 40, "log_every": 100,
           "burn_ms": args.burn_ms, "stall_ms": args.stall_ms, "stall_every": args.stall_every}
    (cache / "Lua" / CFG_NAME).write_text("".join(f"{k}={v}\n" for k, v in cfg.items()))
    return cache


# ---------------------------------------------------------------- analysis

def stats(values):
    s = bl.summarize(values)
    return {k: (round(v, 3) if isinstance(v, float) else v) for k, v in s.items()}


def intervals_ms(stamps):
    return [b - a for a, b in zip(stamps, stamps[1:])]


def event_stamps(rows, name, t0, t1):
    out = []
    for r in rows:
        if r.get("kind") == "stamps" and r.get("ev") == name:
            out += [t for t in r["t"] if t0 <= t <= t1]
    return out


def analyse_event(stamps, t0):
    if len(stamps) < 3:
        return {"n": len(stamps)}
    iv = intervals_ms(stamps)
    span_s = (stamps[-1] - stamps[0]) / 1000
    per_second = {}
    for t in stamps:
        per_second[int((t - t0) // 1000)] = per_second.get(int((t - t0) // 1000), 0) + 1
    counts = [per_second.get(i, 0) for i in range(min(per_second), max(per_second) + 1)][1:-1]
    return {"n": len(stamps), "span_s": round(span_s, 3), "rate_per_s": round((len(stamps) - 1) / span_s, 4),
            "interval_ms": stats(iv), "per_wall_second": stats(counts),
            "seconds_not_equal_modal": sum(1 for c in counts if counts and c != max(set(counts), key=counts.count)) if counts else None,
            "intervals_over_150ms": sum(1 for v in iv if v > 150), "intervals_over_1000ms": sum(1 for v in iv if v > 1000)}


def analyse_clock(rows, t0, t1):
    secs = [r for r in rows if r.get("kind") == "sec" and t0 <= r["ms"] <= t1 and r.get("age") is not None]
    if len(secs) < 3:
        return {"n": len(secs)}
    first, last = secs[0], secs[-1]
    wall = (last["ms"] - first["ms"]) / 1000
    rate = [(b["age"] - a["age"]) * 3600 / ((b["ms"] - a["ms"]) / 1000) for a, b in zip(secs, secs[1:]) if b["ms"] > a["ms"]]
    return {"n": len(secs), "wall_s": round(wall, 2), "game_hours_per_wall_s": round((last["age"] - first["age"]) / wall, 6),
            "game_s_per_wall_s": round((last["age"] - first["age"]) * 3600 / wall, 4),
            "game_s_per_wall_s_each_second": stats(rate),
            "mult": stats([r["mult"] for r in secs if r.get("mult") is not None]),
            "tmult": stats([r["tmult"] for r in secs if r.get("tmult") is not None]),
            "players_max": max(r.get("players", 0) for r in secs), "zombies_max": max(r.get("zombies", 0) for r in secs),
            "zombies_min": min(r.get("zombies", 0) for r in secs)}


def analyse_tf(rows):
    v = [float(x) for r in rows if r.get("kind") == "tf" for x in r["v"] if x is not None]
    return stats(v) if v else {"n": 0}


def analyse_log(log_text, t0, t1):
    pts = [(int(f), int(n), int(ms)) for f, n, ms in LOG_MARK.findall(log_text) if t0 <= int(ms) <= t1]
    if len(pts) < 2:
        return {"marks": len(pts)}
    (f0, n0, m0), (f1, n1, m1) = pts[0], pts[-1]
    return {"marks": len(pts), "log_frames_per_mod_update": round((f1 - f0) / (n1 - n0), 4) if n1 > n0 else None,
            "log_frames_per_wall_s": round((f1 - f0) / ((m1 - m0) / 1000), 4), "mod_updates": n1 - n0, "log_frames": f1 - f0}


def zombie_motion(rows, t0, t1):
    """Do the server's zombies move? Largest change of the first zombie's position over the window."""
    pos = []
    for r in rows:
        if r.get("kind") == "sec" and t0 <= r["ms"] <= t1 and r.get("zpos"):
            pos.append((r["ms"], r["zpos"][0]))
    if len(pos) < 2:
        return None
    dx = max(abs(p[1][0] - pos[0][1][0]) for p in pos)
    dy = max(abs(p[1][1] - pos[0][1][1]) for p in pos)
    return {"samples": len(pos), "max_dx": round(dx, 3), "max_dy": round(dy, 3)}


def build_result(args, run_id, rows, log_text, t0, t1, extra):
    ptick = event_stamps(rows, "OnTickEvenPaused", t0, t1)
    tick = event_stamps(rows, "OnTick", t0, t1)
    res = {"schema": "pzr-rates/1", "run_id": run_id, "label": args.label, "args": {k: v for k, v in vars(args).items() if k != "func"},
           "window_ms": [t0, t1], "OnTickEvenPaused": analyse_event(ptick, t0), "OnTick": analyse_event(tick, t0),
           "game_clock": analyse_clock(rows, t0, t1), "frame_multiplier": analyse_tf(rows),
           "log_counter": analyse_log(log_text, t0, t1), "zombie_motion": zombie_motion(rows, t0, t1)}
    for name in ("EveryOneMinute", "EveryTenMinutes", "EveryHours"):
        st = event_stamps(rows, name, 0, 1 << 60)
        res[name] = {"n": len(st), "interval_wall_s": stats([v / 1000 for v in intervals_ms(st)])} if len(st) >= 3 else {"n": len(st)}
    res["notes"] = [r for r in rows if r.get("kind") == "note"]
    res["errors"] = [r for r in rows if r.get("kind") == "error"]
    res["start"] = next((r for r in rows if r.get("kind") == "start"), None)
    res.update(extra)
    return res


# ---------------------------------------------------------------- one run

def run_once(args):
    oracle = load_oracle_module()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    args.scratch_root = cfg["scratch"]["runs"]
    inst = Path(cfg["install"]["oracle"])
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    out_dir = RESULT_DIR / run_id
    out_dir.mkdir(parents=True, exist_ok=True)
    port = free_udp_port_pair()
    cache = write_scratch(args, run_id, port)
    server_cpus, bot_cpus = bl.parse_cpus(args.cpus), bl.parse_cpus(args.bot_cpus)
    stress = Stress(bl.parse_cpus(args.stress_cpus), args.stress_nice) if args.stress_cpus else None
    if stress:
        stress.start()
    argv = ["bash", str(inst / "start-server.sh"), f"-cachedir={cache}", "-servername", SERVER_NAME,
            "-adminpassword", "pzr-rate", "-nosteam", "-seed=pzr"]
    log = open(cache / "server.log", "wb")
    proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=log, stderr=subprocess.STDOUT, start_new_session=True,
                            preexec_fn=pinned(server_cpus, args.nice))
    fleet = None
    result = {"valid": False}
    try:
        out = cache / "Lua" / OUT_NAME
        t_boot = time.time()
        while time.time() - t_boot < BOOT_TIMEOUT_S:
            time.sleep(0.5)
            if any(r.get("kind") == "start" for r in read_rows(out)):
                break
            if proc.poll() is not None:
                break
        if not any(r.get("kind") == "start" for r in read_rows(out)):
            raise RuntimeError("probe mod did not start; see the server log")
        print(f"[{run_id}] {args.label}: server up after {time.time() - t_boot:.0f} s", flush=True)
        if args.bots:
            fleet = Fleet({"count": args.bots, "min_chunks": args.min_chunks, "spread": args.spread,
                                       "spacing": args.spacing}, port, cache / "bots", bot_cpus)
            fleet.start()
            ok, why = fleet.wait_settled(BOT_SETTLE_TIMEOUT_S)
            print(f"[{run_id}] {args.bots} bot(s) {'settled' if ok else 'NOT settled: ' + why}", flush=True)
            if not ok:
                raise RuntimeError("bots did not settle: " + why)
        time.sleep(args.warmup_s)
        before_cpu = bl.read_cpu_jiffies()[0]
        load_before = bl.read_loadavg()
        t0 = bl.now_ms()
        time.sleep(args.measure_s)
        t1 = bl.now_ms()
        after_cpu = bl.read_cpu_jiffies()[0]
        extra = {"alive_at_end": proc.poll() is None,
                 "bots_alive_end": fleet.alive() if fleet else None,
                 "server_cpus": args.cpus, "cpu_busy_server_cpus": round(bl.busy_cpus_equivalent(before_cpu, after_cpu, server_cpus, args.measure_s), 2),
                 "cpu_idle_pct_all": round(bl.idle_percent(before_cpu, after_cpu) or 0, 1),
                 "loadavg_start": load_before, "loadavg_end": bl.read_loadavg(),
                 "other_game_processes": bl.foreign_game_processes({proc.pid, os.getpid()} | set(bl.descendants(proc.pid)) | set(fleet.pids() if fleet else [])),
                 "bot_status_end": [{k: s.get(k) for k in ("phase", "player", "chunks_loaded", "zombie_lists")} if s else None for s in fleet.statuses()] if fleet else None}
        time.sleep(FLUSH_GRACE_S)
        rows = read_rows(out)
        log_text = (cache / "server.log").read_text(errors="replace")
        result = build_result(args, run_id, rows, log_text, t0, t1, extra)
        result["valid"] = bool(result["alive_at_end"] and not result["errors"] and result["OnTickEvenPaused"].get("n", 0) > 100)
        shutil.copy(out, out_dir / "rate_out.jsonl")
    except Exception as e:
        result["error"] = str(e)
        print(f"[{run_id}] error: {e}", flush=True)
    finally:
        if fleet:
            fleet.stop()
        if stress:
            stress.stop()
        if proc.poll() is None:
            oracle.stop(proc)
        log.close()
        try:
            shutil.copy(cache / "server.log", out_dir / "server.log")
        except OSError:
            pass
    result.setdefault("run_id", run_id)
    result.setdefault("label", args.label)
    (out_dir / "result.json").write_text(json.dumps(result, indent=1) + "\n")
    if not args.keep_scratch:
        shutil.rmtree(cache, ignore_errors=True)
    print(brief(result), flush=True)
    return result


def brief(r):
    p, n, g = r.get("OnTickEvenPaused", {}), r.get("OnTick", {}), r.get("game_clock", {})
    iv = p.get("interval_ms", {})
    return (f"[{r.get('run_id')}] {r.get('label')} valid={r.get('valid')} ptick {p.get('rate_per_s')}/s "
            f"iv med {iv.get('median')} p99 {iv.get('p99')} max {iv.get('max')} | tick n={n.get('n')} {n.get('rate_per_s')}/s | "
            f"game {g.get('game_s_per_wall_s')} s/s | tf med {r.get('frame_multiplier', {}).get('median')} | log {r.get('log_counter', {}).get('log_frames_per_wall_s')} f/s")


def cmd_run(args):
    results = []
    for i in range(args.repeat):
        if args.repeat > 1:
            print(f"--- repeat {i + 1}/{args.repeat}", flush=True)
        results.append(run_once(args))
    return 0 if all(r.get("valid") for r in results) else 1


# Named cases of the measurement matrix (docs/design/time-and-determinism.md): arguments of `run`.
CASES = {
    "empty_pause_false": ["--pause-empty", "false"],
    "empty_pause_true": ["--pause-empty", "true"],
    "bot1": ["--bots", "1"],
    "bots4": ["--bots", "4"],
    "bots10": ["--bots", "10", "--spacing", "24"],
    "bot1_zombies": ["--bots", "1", "--zombies", "60", "--population"],
    "bot1_stress19": ["--bots", "1", "--stress-cpus", "4-7,20-23", "--stress-nice", "19"],
    "bot1_starved": ["--bots", "1", "--cpus", "4", "--stress-cpus", "4", "--stress-nice", "0"],
    "burn60": ["--pause-empty", "false", "--burn-ms", "60"],
    "burn90": ["--pause-empty", "false", "--burn-ms", "90"],
    "burn150": ["--pause-empty", "false", "--burn-ms", "150"],
    "burn300": ["--pause-empty", "false", "--burn-ms", "300"],
    "stall1000": ["--pause-empty", "false", "--stall-ms", "1000", "--stall-every", "300"],
    "bot1_sleep": ["--bots", "1", "--sleep", "hold", "--measure-s", "90"],
}


def cmd_matrix(args, parser):
    status = 0
    for repeat in range(args.repeat):
        for name in args.cases:
            if name not in CASES:
                raise SystemExit(f"no case {name!r}; known: {', '.join(CASES)}")
            argv = ["run", "--label", f"{args.prefix}{name}", *CASES[name], *args.extra]
            print(f"=== {name} (repeat {repeat + 1}/{args.repeat})", flush=True)
            status |= run_once(parser.parse_args(argv))["valid"] is not True
    return status


def cmd_report(args):
    for path in args.files:
        for p in sorted(Path().glob(path)) if "*" in path else [Path(path)]:
            try:
                print(brief(json.loads(p.read_text())))
            except (OSError, ValueError) as e:
                print(f"{p}: {e}")
    return 0


def cmd_table(args):
    """One line per label: values of every valid run of the label (repeats), as a markdown table."""
    groups = {}
    for p in sorted(RESULT_DIR.glob("*/result.json")):
        try:
            r = json.loads(p.read_text())
        except ValueError:
            continue
        if r.get("schema") == "pzr-rates/1" and r.get("valid") and (not args.labels or r["label"] in args.labels):
            groups.setdefault(r["label"], []).append(r)

    def vals(rs, getter):
        out = []
        for r in rs:
            try:
                v = getter(r)
            except (KeyError, TypeError):
                v = None
            out.append("-" if v is None else f"{v:g}")
        return " / ".join(out)
    print("| case | runs | OnTickEvenPaused per s | interval median ms | interval p99 ms | interval max ms | OnTick per s | game s per wall s | frame mult median | log frames per s | loadavg start |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for label, rs in groups.items():
        print(f"| {label} | {len(rs)} | " + " | ".join([
            vals(rs, lambda r: r["OnTickEvenPaused"]["rate_per_s"]),
            vals(rs, lambda r: r["OnTickEvenPaused"]["interval_ms"]["median"]),
            vals(rs, lambda r: r["OnTickEvenPaused"]["interval_ms"]["p99"]),
            vals(rs, lambda r: r["OnTickEvenPaused"]["interval_ms"]["max"]),
            vals(rs, lambda r: r["OnTick"].get("rate_per_s", 0)),
            vals(rs, lambda r: r["game_clock"]["game_s_per_wall_s"]),
            vals(rs, lambda r: r["frame_multiplier"]["median"]),
            vals(rs, lambda r: r["log_counter"]["log_frames_per_wall_s"]),
            vals(rs, lambda r: r["loadavg_start"][0])]) + " |")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--label", required=True)
    r.add_argument("--pause-empty", default="false", choices=("true", "false"))
    r.add_argument("--bots", type=int, default=0)
    r.add_argument("--spread", action=argparse.BooleanOptionalAction, default=True, help="bots stand --spacing tiles apart (default) or all at the spawn")
    r.add_argument("--spacing", type=int, default=150)
    r.add_argument("--min-chunks", type=int, default=81)
    r.add_argument("--zombies", type=int, default=0, help="zombies the mod places around each player (ring of 8 tiles)")
    r.add_argument("--population", action="store_true", help="the server's own zombie population on (multipliers 2)")
    r.add_argument("--sleep", default="0", choices=("0", "1", "hold"), help="ask the server's player objects to sleep once (1) or on every update (hold); experiment")
    r.add_argument("--burn-ms", type=int, default=0, help="busy wait of this many ms in every update (artificial load)")
    r.add_argument("--stall-ms", type=int, default=0, help="busy wait of this many ms once every --stall-every updates")
    r.add_argument("--stall-every", type=int, default=0)
    r.add_argument("--stress-cpus", default="", help="busy-loop processes on these cpus, e.g. 4-7,20-23")
    r.add_argument("--stress-nice", type=int, default=19)
    r.add_argument("--cpus", default=DEFAULT_SERVER_CPUS, help="server pinned here")
    r.add_argument("--bot-cpus", default=DEFAULT_BOT_CPUS)
    r.add_argument("--nice", type=int, default=0)
    r.add_argument("--warmup-s", type=float, default=60)
    r.add_argument("--measure-s", type=float, default=180)
    r.add_argument("--repeat", type=int, default=1)
    r.add_argument("--ini", action="append", default=[], metavar="KEY=VALUE", help="extra server ini line")
    r.add_argument("--sandbox", action="append", default=[], metavar="KEY=VALUE")
    r.add_argument("--keep-scratch", action="store_true")
    r.set_defaults(func=cmd_run)
    m = sub.add_parser("matrix", help="run named cases (see CASES) one after the other")
    m.add_argument("cases", nargs="+")
    m.add_argument("--repeat", type=int, default=1)
    m.add_argument("--prefix", default="", help="label prefix, e.g. busy_")
    m.add_argument("--extra", nargs=argparse.REMAINDER, default=[], help="more `run` arguments for every case")
    m.set_defaults(func=lambda a: cmd_matrix(a, ap))
    t = sub.add_parser("table", help="markdown table of the valid runs, one row per label")
    t.add_argument("labels", nargs="*")
    t.set_defaults(func=cmd_table)
    rp = sub.add_parser("report")
    rp.add_argument("files", nargs="+")
    rp.set_defaults(func=cmd_report)
    args = ap.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
