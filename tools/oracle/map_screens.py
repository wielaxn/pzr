#!/usr/bin/env python3
"""Map oracle: the stock client runs experiments of the pzr_maps mod on the world map and the minimap and the runner takes screenshots.

Built on screens.py (client lock, scratch profile, silenced audio, headless gamescope or Xvfb, validity checks). The scratch server runs
the same empty world as the screenshot oracle; the client loads the mod pzr_maps (tools/oracle_mod/client_mods/pzr_maps), which reads
Lua/pzr_maps_cmds.txt, runs the experiments in order and writes JSON lines to Lua/pzr_maps_out.txt. A line of kind "shot" asks this
runner for a screenshot (name in the line); the runner grabs the game's frame as <name>.png and acknowledges.

  python3 tools/oracle/map_screens.py --accept-tos --run inventory --run proj:zooms=12,14,16
  python3 tools/oracle/map_screens.py --accept-tos --run worldscreens:points=10640,9400,16/10640,9400,18 --run minimap

Output: .local/golden/maps/<run-id>/ with mod_output.jsonl, the screenshots, meta.json, the logs and the map files the game saved
(InGameMap.ini, map_symbols.bin, map_visited_server/*.zip, servermap_symbols.bin). A run that fails a check goes to .local/golden/maps/discarded/.
Never touches ~/Zomboid, the real install or Steam, and never the real display or audio server.
"""
import argparse, importlib.util, json, os, re, shutil, signal, sys, time, tomllib
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import screens as S  # noqa: E402  (the screenshot oracle: lock, launch, checks)

ROOT = S.ROOT
MODS = ("pzr_autojoin", "pzr_maps")
SERVER_NAME = S.SERVER_NAME
SAVED_FILES = ("InGameMap.ini", "map_symbols.bin", "map_visited.bin", "servermap_symbols.bin", "hidden_authors.ini")
SHOT_HOLD_S = 1.0
MOD_ERROR_KINDS = ("error",)


def parse_args():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--run", action="append", required=True, metavar="NAME[:k=v;k=v]", help="an experiment of the mod; repeatable, run in order")
    ap.add_argument("--size", default="1280x720", type=S.size_arg)
    ap.add_argument("--port", type=int, default=18271)
    ap.add_argument("--timeout", type=int, default=1500)
    ap.add_argument("--lock-wait", type=int, default=7200)
    ap.add_argument("--wait-foreign", type=int, default=0, metavar="S")
    ap.add_argument("--run-id")
    ap.add_argument("--sandbox", action="append", default=[], metavar="KEY=VALUE", help="extra sandbox variable, e.g. Map='{AllowMiniMap=true,MapNeedsLight=false}'")
    ap.add_argument("--seed", default="pzr")
    ap.add_argument("--label", default="map")
    route = ap.add_mutually_exclusive_group()
    route.add_argument("--gpu", dest="route", action="store_const", const="gpu")
    route.add_argument("--software", dest="route", action="store_const", const="software")
    ap.set_defaults(route="gpu")
    ap.add_argument("--llvm-lib", default=str(ROOT / ".local" / "protocol" / "llvm22" / "usr" / "lib"))
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--accept-tos", action="store_true")
    ap.add_argument("--debug", action="store_true", help="start the client with -debug (the debug-only map options exist either way)")
    return ap.parse_args()


def commands_text(runs):
    lines = []
    for r in runs:
        name, _, rest = r.partition(":")
        lines.append(f"run|{name}|{rest}")
    return "\n".join(lines) + "\n"


def prepare_server(srv, args):
    (srv / "Server").mkdir(parents=True, exist_ok=True)
    ini = S.SERVER_INI.replace("Mods=pzr_screens", "Mods=pzr_maps").format(port=args.port, udp=args.port + 1)
    (srv / "Server" / f"{SERVER_NAME}.ini").write_text(ini)
    (srv / "Server" / f"{SERVER_NAME}_SandboxVars.lua").write_text(S.sandbox_text(args.sandbox))
    S.install_mod(srv / "mods", "pzr_maps")


def prepare_client(cli, args):
    for d in ("Lua", "home", "tmp"):
        (cli / d).mkdir(parents=True, exist_ok=True)
    for m in MODS:
        S.install_mod(cli / "mods", m)
    (cli / "mods" / "reset-mods-42_00.txt").write_text("keep default.txt (pzr map oracle)\n")
    width, height = args.size.split("x")
    opts = ["version=8", "soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0", "jumpScareVolume=0",
            "voiceVolumePlayers=0", "voiceVolumeMic=0", "voiceEnable=false", f"width={width}", f"height={height}",
            "fullScreen=false", "showSurvivalGuide=false"]
    if args.accept_tos:
        opts.append("termsOfServiceVersion=1")
    (cli / "options.ini").write_text("\n".join(opts) + "\n")
    mods = "".join(f"    mod = {m},\n" for m in MODS)
    (cli / "mods" / "default.txt").write_text("VERSION = 1,\n\nmods\n{\n" + mods + "}\n\nmaps\n{\n}\n")
    (cli / "Lua" / "pzr_autojoin.txt").write_text(f"ip=127.0.0.1\nport={args.port}\nuser={S.CLIENT_USER}\npassword={S.SERVER_PASSWORD}\n")
    (cli / "Lua" / "pzr_maps_cmds.txt").write_text(commands_text(args.run))


def drive(args, grab_click, cli, out_dir, event, client_proc):
    grab, click = grab_click
    log = out_dir / "client.log"
    tail = S.JsonTail(cli / "Lua" / "pzr_maps_out.txt")
    ack = cli / "Lua" / "pzr_maps_ack.txt"
    audio_seen, shots, errors = set(), {}, []
    pending = {}
    t_start, last_click, ended = time.time(), 0, False
    last_progress, progress = time.time(), 0
    while time.time() - t_start < args.timeout and not ended:
        time.sleep(0.2)
        if client_proc.poll() is not None:
            event(f"client exited early ({client_proc.returncode})")
            break
        S.watch_audio(client_proc, audio_seen)
        in_world = any(r.get("kind") == "world" for r in tail.rows)
        if not in_world and time.time() - last_click > S.CLICK_EVERY_S and "game loading took" in log.read_text(errors="replace"):
            last_click = time.time()
            click()
        if not in_world and time.time() - last_progress > S.PROGRESS_SHOT_S:
            last_progress = time.time()
            progress += 1
            grab(out_dir / f"progress_{progress:02d}.png")
        for row in tail.poll():
            kind = row.get("kind")
            if kind == "world":
                event(f"client in world, player at {row['player']}, screen {row['screen']}, minimap {row.get('mini')}")
            elif kind == "shot":
                pending[row["name"]] = (row, time.time())
            elif kind == "begin":
                event(f"experiment {row['experiment']} begins")
            elif kind == "error":
                errors.append(row)
                event(f"mod error: {row}")
            elif kind == "end":
                ended = True
        for name, (row, t_ready) in list(pending.items()):
            if time.time() - t_ready < SHOT_HOLD_S:
                continue
            dest = out_dir / f"{name}.png"
            ok, t0, t1 = S.take_screenshot(grab, dest)
            time.sleep(0.3)
            shots[name] = {"ok": ok, "path": str(dest), "span": (t0, t1)}
            with open(ack, "a") as f:
                f.write(f"shot|{name}\n")
            del pending[name]
            event(f"screenshot {name} taken={ok}")
    return tail, shots, errors, audio_seen


def collect_saved_files(scratch, out_dir):
    """Files the game saved for the map: copied beside the screenshots (names kept, with the side they came from)."""
    found = []
    dest = out_dir / "files"
    dest.mkdir(exist_ok=True)
    for side in ("server", "client"):
        base = scratch / side
        for name in SAVED_FILES:
            for p in base.rglob(name):
                target = dest / f"{side}__{name}"
                shutil.copy(p, target)
                found.append(str(target.relative_to(out_dir)))
        for p in base.rglob("map_visited_server"):
            for z in p.glob("*"):
                target = dest / f"{side}__map_visited_server__{z.name}"
                shutil.copy(z, target)
                found.append(str(target.relative_to(out_dir)))
    return found


def checks_of(args, lock_json, jar_hash, shots, errors, audio_seen, tail, log_texts, procs_left):
    r = []
    S.check(r, "build_matches_lock", jar_hash == lock_json["jar"]["sha256"], f"jar sha256 {jar_hash[:12]}")
    ver = re.search(r"version=(\S+)", log_texts["server"])
    S.check(r, "server_version_matches", bool(ver) and ver.group(1).startswith(lock_json["game_version_constant"]), f"{ver and ver.group(1)}")
    S.check(r, "server_started", "*** SERVER STARTED" in log_texts["server"], "marker in server log")
    S.check(r, "client_reached_world", any(x.get("kind") == "world" for x in tail.rows), "world line")
    S.check(r, "mod_reached_end", any(x.get("kind") == "end" for x in tail.rows), "end line")
    S.check(r, "no_mod_errors", not errors, f"{errors[:2]}")
    bad = [ln[:160] for t in log_texts.values() for ln in t.splitlines() if any(p.search(ln) for p in S.ERROR_LOG)]
    S.check(r, "no_fatal_log_lines", not bad, f"{len(bad)} {bad[:2]}")
    per_log, our_errors = S.lua_errors.count_in_logs(log_texts)
    S.check(r, "no_lua_errors_from_our_mods", our_errors == 0, S.lua_errors.describe(per_log))
    S.check(r, "no_audio_stream", not audio_seen, f"{sorted(audio_seen)}")
    asked = [x["name"] for x in tail.rows if x.get("kind") == "shot"]
    S.check(r, "all_shots_taken", all(n in shots and shots[n]["ok"] for n in asked), f"asked {asked} taken {sorted(shots)}")
    S.check(r, "no_leftover_process", not procs_left, f"pids {procs_left}")
    return r


def main():
    args = parse_args()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    inst = Path(cfg["install"]["oracle"])
    golden = Path(cfg["scratch"]["golden"]) / "maps"
    lock_json = json.loads((ROOT / "research-lock.json").read_text())
    jar_hash = S.sha256(inst / "projectzomboid.jar")
    run_id = args.run_id or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    scratch = Path(cfg["scratch"]["runs"]) / f"maps-{run_id}"
    srv, cli, out_dir = scratch / "server", scratch / "client", golden / run_id
    out_dir.mkdir(parents=True, exist_ok=True)
    meta = {"run_id": run_id, "args": vars(args), "started_utc": datetime.now(timezone.utc).isoformat(), "events": [], "jar_sha256": jar_hash}

    def event(msg):
        meta["events"].append({"t": round(time.time(), 3), "msg": msg})
        print(f"[{run_id}] {msg}", flush=True)

    lock = S.Lock(args.lock_wait, event)
    slot = S.guard.ServerSlot(role="map_screens.py", label=run_id, expected_gb=6.0)
    slot.__enter__()
    meta["guard"] = slot.info
    procs, status, audio_dir = {}, 1, Path("/nonexistent")
    for sg in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sg, lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))
    try:
        args.use_debug = args.debug
        S.wait_for_foreign_clients(args.wait_foreign, event)
        S.cap.check_udp_free(args.port)
        S.cap.check_udp_free(args.port + 1)
        prepare_server(srv, args)
        prepare_client(cli, args)
        procs["server"] = S.start_server(inst, srv, args, out_dir / "server.log")
        event("server started")
        audio_dir, grab, click = S.launch_client(args, inst, cli, out_dir, procs, event)
        tail, shots, errors, audio_seen = drive(args, (grab, click), cli, out_dir, event, procs["client"])
        shutil.copy(cli / "options.ini", out_dir / "client_options.ini")
        (out_dir / "mod_output.jsonl").write_text("".join(json.dumps(r) + "\n" for r in tail.rows))
        # the server saves the per-user knowledge when the player leaves and at shutdown: stop the client first, then the server
        S.cap.kill_group(procs["client"])
        time.sleep(3)
        S.stop_everything(procs)
        time.sleep(1)
        meta["saved_files"] = collect_saved_files(scratch, out_dir)
        log_texts, log_cut = {}, {}
        for name in ("server", "client"):
            log_texts[name], log_cut[name] = S.guard.read_text_capped(out_dir / f"{name}.log")
        left = S.processes_using(scratch, audio_dir)
        meta["checks"] = checks_of(args, lock_json, jar_hash, shots, errors, audio_seen, tail, log_texts, left)
        meta["checks"].append({"check": "logs_read_completely", "ok": not any(log_cut.values()), "detail": f"bytes left out {log_cut}"})
        meta["valid"] = all(c["ok"] for c in meta["checks"])
        status = 0 if meta["valid"] else 2
        return status
    except KeyboardInterrupt:
        event("interrupted")
        return 130
    except Exception as e:  # noqa: BLE001
        event(f"error: {e}")
        meta["error"] = str(e)
        return 1
    finally:
        S.stop_everything(procs)
        slot.__exit__(None, None, None)
        meta["ended_utc"] = datetime.now(timezone.utc).isoformat()
        meta.setdefault("valid", False)
        for src, name in ((cli / "Logs", "client_Logs"), (srv / "Logs", "server_Logs")):
            if src.exists():
                shutil.copytree(src, out_dir / name, dirs_exist_ok=True)
        if not meta.get("checks") and not any("client started" == e["msg"] for e in meta["events"]):
            shutil.rmtree(out_dir, ignore_errors=True)
            shutil.rmtree(audio_dir, ignore_errors=True)
            lock.release()
            print("aborted before the client started")
        else:
            S.conclude(meta, argparse.Namespace(mode="run", keep_scratch=args.keep_scratch), scratch, audio_dir, lock, golden, out_dir, run_id)


if __name__ == "__main__":
    sys.exit(main())
