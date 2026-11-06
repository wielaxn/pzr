#!/usr/bin/env python3
"""Sim oracle runner: runs a Lua script step by step inside the stock dedicated server, optionally with one protocol bot
connected (so the server loads the map around it), and stores the script's JSON lines.

  python3 tools/oracle/sim.py --script tests/oracle/sim/probes/c3.lua --id c3 [--bot] [--data NAME=PATH ...]
  python3 tools/oracle/sim.py --cases tests/sim/cases/items/capacity.jsonl --id items_capacity --bot
  python3 tools/oracle/sim.py --cases tests/sim/cases/tunables/start.jsonl --id tun_early --bot \
      --mod-file media/lua/shared/PzrTune.lua=tests/oracle/sim/tune_mods/early_shared.lua

--mod-file PATH=SRC (repeatable) copies SRC into the oracle mod at PATH (relative to the mod's version folder), so a test can load an
extra Lua file the way a real mod does (shared, client or server folder; the server loads shared then server files of the mods).

--script may be repeated: the files are joined in order into one script. --cases FILE.jsonl (one scenario per line,
spec/sim/scenario-format.md) joins the standard runner (tests/oracle/sim/runner/) and hands the cases to it; the result
file has one pzr-sim-result/1 line per case.

The driver mod is tools/oracle_mod/media/lua/server/PzrSim.lua (see spec/sim/oracle-capabilities.md). Results go to
.local/golden/sim/<id>/<run-id>/{out.jsonl,meta.json,server.log}; a run that fails a check goes to .../discarded/.
Standard library only. Private ports, scratch cache directory, no client, no audio; the bot is stopped by exact pid.
"""
import argparse, json, os, re, resource, shutil, signal, subprocess, sys, time, tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import run as oracle  # noqa: E402  (launcher helpers: sha256, stop, INI)
sys.path.insert(0, str(ROOT / "tools"))
import regen_tables  # noqa: E402  (makes the generated case files that are not committed)
guard = oracle.guard  # resource_guard: server slots, memory guard, bounded readers, kill-by-pid

BOT = ROOT / "tools" / "protocol" / "bot.py"
RUNNER_DIR = ROOT / "tests" / "oracle" / "sim" / "runner"
RUNNER_CORE = "sim_core.lua"
RUNNER_END = "run_main.lua"
SERVER_NAME = "pzr_oracle"
OUT_NAME = "pzr_sim_out.txt"
SPAWN = "10640,9400,0"
NO_ZOMBIES = "{ PopulationMultiplier = 0.0, PopulationStartMultiplier = 0.0, PopulationPeakMultiplier = 0.0 }"
BAD_LOG = [re.compile(p) for p in (r"LuaException|Exception in thread|OutOfMemoryError|StackOverflowError",
                                   r"required mod .* not found")]


def lua_string(text):
    out = []
    for ch in text:
        code = ord(ch)
        if ch in '"\\':
            out.append("\\" + ch)
        elif code < 32 or code > 126:
            out.extend("\\%03d" % b for b in ch.encode("utf-8"))
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def lua_literal(value):
    """A JSON value as Lua source: objects become tables with string keys, arrays sequences, null a table {null=true}."""
    if value is None:
        return "{null=true}"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        return repr(value)
    if isinstance(value, str):
        return lua_string(value)
    if isinstance(value, list):
        return "{" + ",".join(lua_literal(v) for v in value) + "}"
    return "{" + ",".join("[%s]=%s" % (lua_string(k), lua_literal(v)) for k, v in value.items()) + "}"


def cases_to_lua(path):
    regen_tables.require(path, ROOT)       # a generated case file that is missing is made first
    cases = [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip() and not line.startswith("#")]
    return "return {" + ",\n".join(lua_literal(c) for c in cases) + "}\n", len(cases)


def build_script(args):
    """The Lua text the driver mod runs: the given scripts, or the standard runner (core, reset modules, main) for --cases."""
    parts = [Path(p) for p in args.script]
    if args.cases:
        parts = [RUNNER_DIR / RUNNER_CORE] + sorted(p for p in RUNNER_DIR.glob("reset_*.lua")) + parts + [RUNNER_DIR / RUNNER_END]
    return "\n".join(p.read_text() for p in parts)


def read_lines(path):
    """(rows, unparseable lines), read as a stream with caps; `rows.truncation` says when a line or the file was cut."""
    return guard.read_snapshots_bounded(path)


def start_bot(port, cache, user="simbot", profession=None, traits=()):
    status = cache / "bot.jsonl"
    argv = [sys.executable, str(BOT), "--port", str(port), "--user", user, "--forename", "Sim", "--surname", "Bot",
            "--status-file", str(status), "--status-every", "2", "--stay", "--quiet"]
    if profession:
        argv += ["--profession", profession]
    for trait in traits:
        argv += ["--trait", trait]
    return subprocess.Popen(argv, stdin=subprocess.DEVNULL, stdout=open(cache / "bot.log", "wb"), stderr=subprocess.STDOUT)


def stop_bot(p):
    if p and p.poll() is None:
        p.send_signal(signal.SIGTERM)
        try:
            p.wait(8)
        except subprocess.TimeoutExpired:
            p.kill()


def one_run(args, cfg, lock, jar_hash):
    """One sim run behind the machine-wide server slot and memory guard (resource_guard)."""
    with guard.ServerSlot(role="sim.py", label=args.id) as slot:
        if DOG:
            DOG.set_deadline(args.hard_timeout or args.timeout + oracle.HARD_TIMEOUT_EXTRA_S)
        meta, rows, cache = _one_run(args, cfg, lock, jar_hash)
    meta["resources"]["guard"] = slot.info
    return meta, rows, cache


DOG = None


def _one_run(args, cfg, lock, jar_hash):
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    cache = Path(cfg["scratch"]["runs"]) / ("sim-" + run_id)
    inst = Path(cfg["install"]["oracle"])
    mod_id = oracle.MOD_ID
    for d in ("Server", "Lua", f"mods/{mod_id}/common/media", f"mods/{mod_id}/42/media"):
        (cache / d).mkdir(parents=True)
    for d in ("AnimSets", "actiongroups"):
        (cache / f"mods/{mod_id}/common/media/{d}").mkdir()
        (cache / f"mods/{mod_id}/42/media/{d}").mkdir()
    shutil.copytree(oracle.MOD_SRC, cache / f"mods/{mod_id}/42", dirs_exist_ok=True, ignore=shutil.ignore_patterns("client_mods"))
    (cache / "Lua" / "pzr_sim_script.lua").write_text(build_script(args))
    if args.cases:
        text, count = cases_to_lua(args.cases)
        (cache / "Lua" / "pzr_sim_cases.lua").write_text(text)
    for item in args.mod_file:
        dest, _, src = item.partition("=")
        target = cache / f"mods/{mod_id}/42" / dest
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(src, target)
    for item in args.data:
        name, _, path = item.partition("=")
        shutil.copy(path, cache / "Lua" / name)
    (cache / "Lua" / "pzr_sim_cfg.txt").write_text(
        f"id={args.id}\nneed_player={1 if args.bot else 0}\ntimeout_ticks={args.timeout_ticks}\n")
    # no zombies, no random meta events (ambient sounds, gunfire and the helicopter would add stress and noise to a character at random)
    sandbox = {"Zombies": "6", "ZombieConfig": NO_ZOMBIES, "MetaEvent": "1", "Helicopter": "1"} if args.bot else {}
    for a in args.sandbox:
        k, _, v = a.partition("=")
        sandbox[k] = v
    if sandbox:
        (cache / "Server" / f"{SERVER_NAME}_SandboxVars.lua").write_text(
            "SandboxVars = {\n" + "".join(f"    {k} = {v},\n" for k, v in sandbox.items()) + "}\n")
    ini = oracle.INI.format(mods=mod_id, map="Muldraugh, KY", port=args.port, udp=args.port + 1)
    ini += f"SpawnPoint = \"{SPAWN}\"\n" + "".join(f"{line}\n" for line in args.server_ini)
    (cache / "Server" / f"{SERVER_NAME}.ini").write_text(ini)
    argv = ["bash", str(inst / "start-server.sh"), f"-cachedir={cache}", "-servername", SERVER_NAME,
            "-adminpassword", "pzr-sim", "-nosteam", "-seed=pzr"] + args.server_arg
    log = open(cache / "server.log", "wb")
    t0 = time.time()
    proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    guard.register_server(proc)
    bot, bot_started = None, False
    out = cache / "Lua" / OUT_NAME
    reason = "timeout"
    tail = guard.SnapshotTail(out)            # reads only the bytes that are new since the last look
    started_marker = guard.LogWatch(cache / "server.log", ["*** SERVER STARTED ****"])
    java_pid, java_peak_mb = None, None
    while time.time() - t0 < args.timeout:
        time.sleep(1)
        if args.bot and not bot_started and started_marker.seen("*** SERVER STARTED ****"):
            bot, bot_started = start_bot(args.port, cache, profession=args.bot_profession, traits=args.bot_trait), True
        tail.poll()
        if java_pid is None and proc.poll() is None:
            java_pid = oracle.server_java_pid(proc)
        if tail.last_row is not None and tail.last_row.get("kind") in ("end", "error"):
            reason = "end-marker" if tail.last_row["kind"] == "end" else "script-error"
            break
        if proc.poll() is not None:
            reason = f"server-exited({proc.returncode})"
            break
        if (cache / "server.log").stat().st_size > oracle.LOG_CAP_BYTES:
            reason = "log-cap"
            break
    t_end = time.time()
    if java_pid:
        java_peak_mb, _ = oracle.server_memory_mb(java_pid)
    stop_bot(bot)
    method = (oracle.fast_stop(proc, cache / "server.log") if args.fast_stop and reason == "end-marker" else None) or oracle.stop(proc)
    log.close()
    rows, bad = read_lines(out)
    digest = guard.digest_log(cache / "server.log", [*BAD_LOG, re.compile(r"\*\*\* SERVER STARTED \*\*\*\*"), re.compile(r"version=(\S+)")])
    log_text = digest.text
    checks = []
    kinds = [r.get("kind") for r in rows]
    checks.append(("script_started_and_ended", "start" in kinds and kinds[-1:] == ["end"] and "error" not in kinds and not bad,
                   f"kinds_first={kinds[:2]} last={kinds[-1:]} unparseable={bad} reason={reason}"))
    checks.append(("server_started_no_fatal_log", "*** SERVER STARTED ****" in log_text and not any(p.search(log_text) for p in BAD_LOG), ""))
    ver = re.search(r"version=(\d+\.\d+)", log_text)
    if rows.truncation:  # a cut file must not pass: the part that was not read may hold what a check needs
        checks.append(("snapshots_complete", False, f"output file was cut while reading: {rows.truncation}"))
    checks.append(("build_matches_lock", jar_hash == lock["jar"]["sha256"], f"jar_sha256_equal={jar_hash == lock['jar']['sha256']}"))
    if args.cases:
        text, count = cases_to_lua(args.cases)
        answered = [r for r in rows if r.get("format") == "pzr-sim-result/1"]
        ids = [r["id"] for r in answered]
        checks.append(("every_case_answered_once", len(answered) == count and len(set(ids)) == count,
                       f"cases={count} results={len(answered)} unique={len(set(ids))} case_errors={sum(1 for r in answered if not r.get('ok'))}"))
    if args.bot:
        checks.append(("bot_world_ready", "ready" in kinds, "the mod saw a player with a loaded square"))
    meta = {"run_id": run_id, "id": args.id, "script": [str(p) for p in args.script], "cases": str(args.cases) if args.cases else None, "bot": args.bot, "build_id": lock["steam_build_id"],
            "game_version": lock["game_version_constant"], "jar_sha256": jar_hash, "port": args.port,
            "wall_s": round(t_end - t0, 1), "wait_result": reason, "stop_method": method,
            "checks": [{"check": n, "ok": bool(ok), "detail": d} for n, ok, d in checks],
            "resources": {"server_peak_rss_mb": java_peak_mb, "runner_peak_rss_mb": round(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024),
                          "server_phases_s": guard.log_phases(digest.text), "snapshots_truncated": rows.truncation, "log": digest.info()},
            "valid": all(ok for _, ok, _ in checks), "started_utc": datetime.fromtimestamp(t0, timezone.utc).isoformat()}
    return meta, rows, cache


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--script", type=Path, action="append", default=[], help="Lua script (repeatable, joined in order)")
    ap.add_argument("--cases", type=Path, default=None, help="scenario file, one pzr-sim-scenario/1 object per line")
    ap.add_argument("--id", required=True, help="name of the golden folder")
    ap.add_argument("--bot", action="store_true", help="connect one protocol bot and start the script when its square is loaded")
    ap.add_argument("--bot-profession", default=None, help="profession type of the bot's character (default: the bot's own, unemployed)")
    ap.add_argument("--bot-trait", action="append", default=[], help="trait type of the bot's character (repeatable)")
    ap.add_argument("--data", action="append", default=[], metavar="NAME=PATH", help="copy PATH to the scratch Lua folder as NAME")
    ap.add_argument("--mod-file", action="append", default=[], metavar="PATH=SRC", help="copy SRC into the oracle mod at PATH (an extra mod Lua file)")
    ap.add_argument("--port", type=int, default=27620)
    ap.add_argument("--timeout", type=int, default=300, help="wall seconds")
    ap.add_argument("--timeout-ticks", type=int, default=6000, help="server updates the script may take")
    ap.add_argument("--sandbox", action="append", default=[], metavar="Name=value")
    ap.add_argument("--server-ini", action="append", default=[], metavar="Key=value")
    ap.add_argument("--server-arg", action="append", default=[])
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--fast-stop", action="store_true", help="after the end line, end the server as soon as it has saved (saves about 5 s)")
    ap.add_argument("--max-runner-mb", type=int, default=None, metavar="MB", help="end the run (server killed by pid) when this runner passes this resident size (default 4096; 0 = off)")
    ap.add_argument("--hard-timeout", type=int, default=None, metavar="S", help="end the run (server killed by pid) after S seconds in all, default --timeout + 240")
    ap.add_argument("--no-guard", action="store_true", help="skip the server slot, the memory wait and the watchdog (PZR_ORACLE_GUARD=off)")
    args = ap.parse_args()
    if args.no_guard:
        os.environ["PZR_ORACLE_GUARD"] = "off"
    global DOG
    DOG = guard.start_watchdog(runner_mb=args.max_runner_mb)
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    lock = json.loads((ROOT / "research-lock.json").read_text())
    jar_hash = oracle.sha256(Path(cfg["install"]["oracle"]) / "projectzomboid.jar")
    meta, rows, cache = one_run(args, cfg, lock, jar_hash)
    golden = Path(cfg["scratch"]["golden"]) / "sim" / args.id
    dest = golden / meta["run_id"] if meta["valid"] else golden / "discarded" / meta["run_id"]
    dest.mkdir(parents=True)
    guard.write_rows(dest / "out.jsonl", rows)
    (dest / "meta.json").write_text(json.dumps(meta, indent=2) + "\n")
    if (cache / "server.log").stat().st_size > 2 * oracle.LOG_READ_BYTES:  # a runaway log is kept as head, tail and the lines the checks match
        (dest / "server.log").write_text(guard.digest_log(cache / "server.log", [*BAD_LOG]).text)
    else:
        shutil.copy(cache / "server.log", dest / "server.log")
    if (cache / "bot.log").exists():
        shutil.copy(cache / "bot.log", dest / "bot.log")
    if not args.keep_scratch:
        shutil.rmtree(cache, ignore_errors=True)
    print(f"run {meta['run_id']}: {'VALID' if meta['valid'] else 'DISCARDED'} -> {dest}")
    for c in meta["checks"]:
        print(f"  [{'ok' if c['ok'] else 'FAIL'}] {c['check']}: {c['detail']}")
    print(f"  wall_s={meta['wall_s']} stop={meta['stop_method']}")
    return 0 if meta["valid"] else 1


if __name__ == "__main__":
    sys.exit(main())
