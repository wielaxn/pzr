#!/usr/bin/env python3
"""Client update and frame rate measurement: the stock client (GPU route, silenced, scratch profile) in a world, with the
client mod pzr_rates stamping its update events and render events.

    python3 tools/oracle/client_rates.py --accept-tos --label cap_default --phase idle:120
    python3 tools/oracle/client_rates.py --accept-tos --label caps --phase cap30:90::30 --phase cap60:90::60 --phase cap144:90::144
    python3 tools/oracle/client_rates.py --accept-tos --discover --phase idle:20       # list the API names (Core, Stats, ...)
    python3 tools/oracle/client_rates.py --accept-tos --mode solo --phase idle:90      # the client's own world, no server

`--phase name:seconds[:zombies[:cap[:vsync[:ring[:speed]]]]]` (repeatable) is one stretch of the run: set the frame cap and
vertical sync through the game's options object at its start, ask the server for `zombies` zombies on a ring around the
player (-1 clears them), then measure for `seconds` wall seconds. Options of the profile: `--option KEY=VALUE` lines of
options.ini (written before the client starts), `--sandbox KEY=VALUE` of the scratch server.

Reuses tools/oracle/screens.py for the server and client start, the display routes, the silencing of audio and the client
lock .local/client.lock (exclusive flock; waits --lock-wait seconds, then reports the holder). Results go to
.local/rates/client-<run-id>/ (result.json, mod_output.jsonl, client.log, server.log). Python 3.11+, standard library only.
Never touches ~/Zomboid, the real display or the real audio server.
"""
import argparse
import importlib.util
import json
import os
import shutil
import signal
import sys
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


scr = load("pzr_screens_runner", ROOT / "tools" / "oracle" / "screens.py")
sys.path.insert(0, str(ROOT / "tools" / "bench"))
import rates  # noqa: E402
import benchlib as bl  # noqa: E402

MOD_ID = "pzr_rates"
SERVER_NAME = "pzr_rates"
SERVER_PASSWORD = "pzr-rates"
RESULT_DIR = ROOT / ".local" / "rates"
SERVER_PROBE = ROOT / "tools" / "oracle_mod" / "media" / "lua" / "server" / "PzrRate.lua"
SERVER_INI = scr.SERVER_INI.replace("Mods=pzr_screens", f"Mods={MOD_ID}")
SKIP_FIRST_S = 12         # seconds of each phase left out of the figures (a cap change, spawned zombies arriving)
CLICK_EVERY_S = 3


def parse_phase(text):
    f = text.split(":")
    f += [""] * (7 - len(f))
    name, seconds, zombies, cap, vsync, ring, speed = f[:7]
    return {"name": name, "seconds": float(seconds or 60), "zombies": int(zombies or 0), "cap": cap, "vsync": vsync,
            "ring": int(ring or 12), "speed": speed}


def phase_line(p):
    return "|".join(["phase", p["name"], str(p["seconds"]), str(p["zombies"]), p["cap"], p["vsync"], str(p["ring"]), p["speed"]])


# ---------------------------------------------------------------- scratch profile

def prepare_server(srv, args, port):
    (srv / "Server").mkdir(parents=True, exist_ok=True)
    (srv / "Lua").mkdir(parents=True, exist_ok=True)
    (srv / "Server" / f"{SERVER_NAME}.ini").write_text(SERVER_INI.format(port=port, udp=port + 1) + "".join(f"{kv}\n" for kv in args.ini))
    extra = args.sandbox + ([f"ZombieLore={{ Speed = {args.zombie_speed} }}"] if args.zombie_speed else [])
    (srv / "Server" / f"{SERVER_NAME}_SandboxVars.lua").write_text(scr.sandbox_text(extra))
    scr.install_mod(srv / "mods", MOD_ID)
    shutil.copy(SERVER_PROBE, srv / "mods" / MOD_ID / "42" / "media" / "lua" / "server" / "PzrRate.lua")
    (srv / "Lua" / rates.CFG_NAME).write_text(f"id={args.label}\nflush_every=40\nlog_every=100\n")


def prepare_client(cli, args, port):
    for d in ("Lua", "home", "tmp"):
        (cli / d).mkdir(parents=True, exist_ok=True)
    client_mods = ["pzr_autojoin", MOD_ID] if args.mode == "server" else [MOD_ID]
    for m in client_mods:
        scr.install_mod(cli / "mods", m)
    (cli / "mods" / "reset-mods-42_00.txt").write_text("keep default.txt (pzr rate oracle)\n")
    width, height = args.size.split("x")
    opts = ["version=8", "soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0", "jumpScareVolume=0",
            "voiceVolumePlayers=0", "voiceVolumeMic=0", "voiceEnable=false", f"width={width}", f"height={height}",
            "fullScreen=false", "showSurvivalGuide=false", *args.option]
    if args.accept_tos:
        opts.append("termsOfServiceVersion=1")
    (cli / "options.ini").write_text("\n".join(opts) + "\n")
    mod_lines = "".join(f"    mod = {m},\n" for m in client_mods)
    (cli / "mods" / "default.txt").write_text(f"VERSION = 1,\n\nmods\n{{\n{mod_lines}}}\n\nmaps\n{{\n}}\n")
    if args.mode == "server":
        (cli / "Lua" / "pzr_autojoin.txt").write_text(f"ip=127.0.0.1\nport={port}\nuser={scr.CLIENT_USER}\npassword={SERVER_PASSWORD}\n")
    lines = ["discover|1" if args.discover else "discover|0", f"mode|{args.mode}", *([f"zspeed|{args.zombie_speed}"] if args.zombie_speed else []), *[phase_line(p) for p in args.phases]]
    (cli / "Lua" / "pzr_rates.txt").write_text("\n".join(lines) + "\n")


# ---------------------------------------------------------------- drive

def drive(args, cli, srv, out_dir, client_proc, click, event):
    """Follow the mod's output until it says `end`; click through the loading screen; watch for audio."""
    tail = scr.JsonTail(cli / "Lua" / "pzr_rates_out.txt")
    client_log = out_dir / "client.log"
    t_start, last_click, audio_seen, ended = time.time(), 0, set(), False
    total = sum(p["seconds"] for p in args.phases)
    while time.time() - t_start < args.timeout + total and not ended:
        time.sleep(0.5)
        if client_proc.poll() is not None:
            event(f"client exited early ({client_proc.returncode})")
            break
        scr.watch_audio(client_proc, audio_seen)
        in_world = any(r.get("kind") == "world" for r in tail.rows)
        if not in_world and time.time() - last_click > CLICK_EVERY_S and "game loading took" in client_log.read_text(errors="replace"):
            last_click = time.time()
            click()
        for row in tail.poll():
            if row.get("kind") == "world":
                event("client in world")
            elif row.get("kind") == "phase":
                event(f"phase {row['name']} started")
            elif row.get("kind") == "end":
                ended = True
            elif row.get("kind") == "error":
                event(f"mod error: {row}")
                ended = True
    return tail, audio_seen, ended


# ---------------------------------------------------------------- analysis

def stamps_in(rows, ev, phase, t0):
    out = []
    for r in rows:
        if r.get("kind") == "stamps" and r.get("ev") == ev and r.get("ph") == phase:
            out += [t for t in r["t"] if t >= t0]
    return out


def zombie_speeds(secs):
    """Path length per wall second of each tracked zombie, from consecutive one-second samples. Median over zombies that moved."""
    last, speeds = {}, {}
    for s in secs:
        for zid, x, y in s.get("z", []):
            if zid in last:
                (t, px, py) = last[zid]
                dt = (s["ms"] - t) / 1000
                if dt > 0.5:
                    speeds.setdefault(zid, []).append(((x - px) ** 2 + (y - py) ** 2) ** 0.5 / dt)
            last[zid] = (s["ms"], x, y)
    moving = [v for vs in speeds.values() for v in vs if v > 0.05]
    return {"zombies_tracked": len(speeds), "moving_samples": len(moving), "tiles_per_wall_s": rates.stats(moving) if moving else None}


def clock_figures(secs):
    if len(secs) < 3:
        return {"n": len(secs)}
    a, b = secs[0], secs[-1]
    wall = (b["ms"] - a["ms"]) / 1000
    game_h = b["age"] - a["age"]
    out = {"n": len(secs), "wall_s": round(wall, 1), "game_s_per_wall_s": round(game_h * 3600 / wall, 4)}
    for stat in ("hunger", "thirst", "fatigue"):
        if a.get(stat) is not None and b.get(stat) is not None and game_h > 0:
            out[f"{stat}_per_game_hour"] = round((b[stat] - a[stat]) / game_h, 6)
            out[f"{stat}_per_wall_s"] = round((b[stat] - a[stat]) / wall, 9)
    return out


def analyse_phase(rows, phase):
    start = next(r for r in rows if r.get("kind") == "phase" and r["name"] == phase["name"])
    t0 = start["ms"] + SKIP_FIRST_S * 1000
    secs = [r for r in rows if r.get("kind") == "sec" and r.get("ph") == phase["name"] and r["ms"] >= t0]
    out = {"name": phase["name"], "planned": phase, "cap_now": start.get("cap_now"), "vsync_now": start.get("vsync_now"),
           "seconds_measured": round((secs[-1]["ms"] - secs[0]["ms"]) / 1000, 1) if len(secs) > 1 else 0}
    for ev in ("OnTick", "OnTickEvenPaused", "OnRenderTick", "OnRenderUpdate", "OnPreUIDraw", "OnPostRender"):
        out[ev] = rates.analyse_event(stamps_in(rows, ev, phase["name"], t0), t0)
    tf = [float(x) for r in rows if r.get("kind") == "tf" and r.get("ph") == phase["name"] for x in r["v"] if x is not None]
    out["frame_multiplier_per_update"] = rates.stats(tf) if tf else None
    out["clock"] = clock_figures(secs)
    out["fps_reported"] = rates.stats([s["fps"] for s in secs if s.get("fps") is not None]) if secs else None
    out["server_fps_reported"] = rates.stats([s["serverfps"] for s in secs if s.get("serverfps") is not None]) if secs else None
    out["player_dead_samples"] = sum(1 for s in secs if s.get("dead"))
    out["zombies_in_cell"] = [min((s["zombies"] for s in secs), default=0), max((s["zombies"] for s in secs), default=0)]
    out["zombie_motion"] = zombie_speeds(secs)
    out["player_moved_tiles"] = round(((secs[-1]["px"] - secs[0]["px"]) ** 2 + (secs[-1]["py"] - secs[0]["py"]) ** 2) ** 0.5, 2) if len(secs) > 1 else None
    return out


def analyse(args, rows, server_rows, server_log, t_first):
    res = {"phases": [analyse_phase(rows, p) for p in args.phases if any(r.get("kind") == "phase" and r["name"] == p["name"] for r in rows)]}
    phase_rows = [r for r in rows if r.get("kind") == "phase"]
    sec_rows = [r for r in rows if r.get("kind") == "sec"]
    t0 = phase_rows[0]["ms"] + SKIP_FIRST_S * 1000 if phase_rows else t_first
    t1 = sec_rows[-1]["ms"] if sec_rows else int(time.time() * 1000)
    srv_ptick = rates.event_stamps(server_rows, "OnTickEvenPaused", t0, t1)
    res["server_during_run"] = {"OnTickEvenPaused": rates.analyse_event(srv_ptick, t0),
                                "log_counter": rates.analyse_log(server_log, t0, t1)}
    res["server_replies"] = [r for r in rows if r.get("kind") == "server_reply"]
    return res


# ---------------------------------------------------------------- main

def parse_args():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--label", default="client")
    ap.add_argument("--mode", default="server", choices=("server", "solo"))
    ap.add_argument("--phase", action="append", default=[], metavar="NAME:SECONDS[:ZOMBIES[:CAP[:VSYNC[:RING[:SPEED]]]]]")
    ap.add_argument("--option", action="append", default=[], metavar="KEY=VALUE", help="line of the profile's options.ini")
    ap.add_argument("--sandbox", action="append", default=[], metavar="KEY=VALUE")
    ap.add_argument("--ini", action="append", default=[], metavar="KEY=VALUE", help="line of the scratch server's ini")
    ap.add_argument("--size", default="1280x720", type=scr.size_arg)
    ap.add_argument("--discover", action="store_true")
    ap.add_argument("--zombie-speed", type=int, default=0, help="zombie speed setting (1 sprinters .. 3 shamblers, 4 random); 0 leaves the default")
    ap.add_argument("--port", type=int, default=18361)
    ap.add_argument("--timeout", type=int, default=420, help="seconds allowed for start-up, on top of the phases")
    ap.add_argument("--lock-wait", type=int, default=600)
    ap.add_argument("--wait-foreign", type=int, default=0)
    ap.add_argument("--run-id")
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--accept-tos", action="store_true")
    route = ap.add_mutually_exclusive_group()
    route.add_argument("--gpu", dest="route", action="store_const", const="gpu")
    route.add_argument("--software", dest="route", action="store_const", const="software")
    ap.set_defaults(route="gpu")
    ap.add_argument("--llvm-lib", default=str(ROOT / ".local" / "protocol" / "llvm22" / "usr" / "lib"))
    args = ap.parse_args()
    args.phases = [parse_phase(p) for p in args.phase] or [parse_phase("idle:60")]
    args.use_debug = False
    return args


def table(labels):
    """Markdown table of the valid client runs: one row per (label, phase name), one value per run."""
    groups = {}
    for p in sorted(RESULT_DIR.glob("client-*/result.json")):
        try:
            r = json.loads(p.read_text())
        except ValueError:
            continue
        if r.get("valid") and (not labels or r["label"] in labels):
            for ph in r["result"]["phases"]:
                groups.setdefault((r["label"], ph["name"]), []).append(ph)

    def vals(phs, getter, digits=4):
        out = []
        for ph in phs:
            try:
                v = getter(ph)
            except (KeyError, TypeError):
                v = None
            out.append("-" if v is None else f"{v:.{digits}g}")
        return " / ".join(out)
    print("| run label | phase | runs | updates per s | renders per s | frame mult median | game s per wall s | thirst per game h | hunger per game h | zombie tiles per s (median) | server updates per s |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for (label, name), phs in groups.items():
        print(f"| {label} | {name} | {len(phs)} | " + " | ".join([
            vals(phs, lambda p: p["OnTick"]["rate_per_s"], 5), vals(phs, lambda p: p["OnRenderTick"]["rate_per_s"], 5),
            vals(phs, lambda p: p["frame_multiplier_per_update"]["median"]), vals(phs, lambda p: p["clock"]["game_s_per_wall_s"]),
            vals(phs, lambda p: p["clock"]["thirst_per_game_hour"]), vals(phs, lambda p: p["clock"]["hunger_per_game_hour"]),
            vals(phs, lambda p: p["zombie_motion"]["tiles_per_wall_s"]["median"]), "-"]) + " |")
    return 0


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "table":
        return table(sys.argv[2:])
    args = parse_args()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    inst = Path(cfg["install"]["oracle"])
    run_id = args.run_id or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    scratch = Path(cfg["scratch"]["runs"]) / f"rates-client-{run_id}"
    srv, cli = scratch / "server", scratch / "client"
    out_dir = RESULT_DIR / f"client-{run_id}"
    out_dir.mkdir(parents=True, exist_ok=True)
    meta = {"run_id": run_id, "label": args.label, "args": {k: v for k, v in vars(args).items()}, "events": [],
            "started_utc": datetime.now(timezone.utc).isoformat()}

    def event(msg):
        meta["events"].append({"t": round(time.time(), 3), "msg": msg})
        print(f"[{run_id}] {msg}", flush=True)

    lock = scr.Lock(args.lock_wait, event)
    procs, audio_dir, status = {}, Path("/nonexistent"), 1
    for sg in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sg, lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))
    try:
        scr.wait_for_foreign_clients(args.wait_foreign, event)
        prepare_client(cli, args, args.port)
        if args.mode == "server":
            scr.cap.check_udp_free(args.port)
            scr.cap.check_udp_free(args.port + 1)
            prepare_server(srv, args, args.port)
            srv_args = type("A", (), {"seed": "pzr"})()
            scr.SERVER_NAME = SERVER_NAME
            scr.SERVER_PASSWORD = SERVER_PASSWORD
            procs["server"] = scr.start_server(inst, srv, srv_args, out_dir / "server.log")
            event("server started")
        meta["server_cpu_note"] = {"loadavg": bl.read_loadavg(), "other_game_processes": bl.foreign_game_processes({os.getpid()})}
        audio_dir, grab, click = scr.launch_client(args, inst, cli, out_dir, procs, event)
        t_client = int(time.time() * 1000)
        tail, audio_seen, ended = drive(args, cli, srv, out_dir, procs["client"], click, event)
        meta["finished"] = ended
        meta["audio_streams"] = sorted(audio_seen)
        for name in ("pzr_rates_api.txt",):
            if (cli / "Lua" / name).exists():
                shutil.copy(cli / "Lua" / name, out_dir / name)
        shutil.copy(cli / "options.ini", out_dir / "client_options_after.ini")
        (out_dir / "mod_output.jsonl").write_text("".join(json.dumps(r) + "\n" for r in tail.rows))
        server_rows = rates.read_rows(srv / "Lua" / rates.OUT_NAME) if args.mode == "server" else []
        (out_dir / "server_rate_out.jsonl").write_text("".join(json.dumps(r) + "\n" for r in server_rows))
        scr.stop_everything(procs)
        time.sleep(1)
        server_log = (out_dir / "server.log").read_text(errors="replace") if args.mode == "server" else ""
        if ended and not args.discover or tail.rows:
            meta["result"] = analyse(args, tail.rows, server_rows, server_log, t_client)
        meta["loadavg_end"] = bl.read_loadavg()
        meta["valid"] = bool(ended and not audio_seen and meta.get("result", {}).get("phases"))
        status = 0 if meta["valid"] else 2
    except KeyboardInterrupt:
        event("interrupted")
        status = 130
    except Exception as e:
        event(f"error: {e}")
        meta["error"] = str(e)
        status = 1
    finally:
        scr.stop_everything(procs)
        meta["ended_utc"] = datetime.now(timezone.utc).isoformat()
        meta.setdefault("valid", False)
        for src, name in ((cli / "Logs", "client_Logs"), (srv / "Logs", "server_Logs")):
            if src.exists():
                shutil.copytree(src, out_dir / name, dirs_exist_ok=True)
        (out_dir / "result.json").write_text(json.dumps(meta, indent=1, default=str) + "\n")
        if not args.keep_scratch:
            shutil.rmtree(scratch, ignore_errors=True)
        shutil.rmtree(audio_dir, ignore_errors=True)
        lock.release()
        print(f"{'VALID' if meta['valid'] else 'INVALID'}: {out_dir}")
        for p in meta.get("result", {}).get("phases", []):
            print(brief(p))
    return status


def brief(p):
    def rate(ev):
        return p.get(ev, {}).get("rate_per_s")
    return (f"  {p['name']}: update {rate('OnTick')}/s render {rate('OnRenderTick')}/s tf med {(p.get('frame_multiplier_per_update') or {}).get('median')} "
            f"game {p['clock'].get('game_s_per_wall_s')} s/s hunger/h {p['clock'].get('hunger_per_game_hour')} "
            f"zombie speed {((p['zombie_motion'].get('tiles_per_wall_s') or {}).get('median'))}")


if __name__ == "__main__":
    sys.exit(main())
