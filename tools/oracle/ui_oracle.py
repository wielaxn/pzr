#!/usr/bin/env python3
"""User-interface oracle: the stock client (GPU route on hidden gamescope, silenced, scratch profile) at its main menu and in its own solo
world, running Lua scripts (probes and the call census) through the client mod pzr_ui.

    python3 tools/oracle/ui_oracle.py --accept-tos --label menu --script tests/oracle/ui/probes/X.lua      # a probe (header says menu or world)
    python3 tools/oracle/ui_oracle.py --accept-tos --label census --census --script tests/oracle/ui/census_run.lua
    python3 tools/oracle/ui_oracle.py --accept-tos --label explore --repl --seconds 1800                    # waits for Lua snippets

The mod (tools/oracle_mod/client_mods/pzr_ui/media/lua/client/PzrUi.lua) runs every script as a coroutine and gives it the helper table `P`
(P.emit, P.wait, P.mouse, P.click, P.key, P.shot, P.phase, P.done; documented at the top of the Lua file). Scripts whose first line is
`-- context: menu` run at the main menu, those with `-- context: world` after the solo world has started (the mod presses Play and Next).
This runner presses the keys and mouse buttons the mod asks for (xdotool on the hidden display), takes the screenshots it asks for, clicks away
the loading screen, and checks the run: no audio stream, no Lua error of our own, scripts reached their end.

Reuses tools/oracle/screens.py (display route, silencing, `.local/client.lock` flock, log checks). Solo world: about 4 to 5 GB; start it behind the
guard: `python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py ...`.
Results: `.local/ui/<label>-<run-id>/` (result.json, mod_output.jsonl, shots/*.png, client.log; gitignored). Never touches ~/Zomboid, the real
display or the real audio server. Python 3.11+, standard library only.
"""
import argparse
import importlib.util
import json
import os
import shutil
import signal
import subprocess
import sys
import threading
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
MOD_ID = "pzr_ui"
RESULT_DIR = ROOT / ".local" / "ui"
CLICK_EVERY_S = 3
POLL_S = 0.02
XDO_KEYS = {"shift": "Shift_L", "ctrl": "Control_L", "alt": "Alt_L", "esc": "Escape", "tab": "Tab", "enter": "Return", "space": "space",
            "up": "Up", "down": "Down", "left": "Left", "right": "Right", "backspace": "BackSpace", "delete": "Delete", "home": "Home",
            "end": "End", "pageup": "Prior", "pagedown": "Next"}


def prepare_client(cli, args):
    for d in ("Lua", "home", "tmp"):
        (cli / d).mkdir(parents=True, exist_ok=True)
    scr.install_mod(cli / "mods", MOD_ID)
    (cli / "mods" / "reset-mods-42_00.txt").write_text("keep default.txt (pzr ui oracle)\n")
    width, height = args.size.split("x")
    volumes = [] if args.audio_trace else ["soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0", "jumpScareVolume=0"]
    opts = ["version=8", *volumes, "voiceVolumePlayers=0", "voiceVolumeMic=0", "voiceEnable=false", f"width={width}", f"height={height}",
            "fullScreen=false", "showSurvivalGuide=false", *args.option]
    if args.accept_tos:
        opts.append("termsOfServiceVersion=1")
    (cli / "options.ini").write_text("\n".join(opts) + "\n")
    (cli / "mods" / "default.txt").write_text(f"VERSION = 1,\n\nmods\n{{\n    mod = {MOD_ID},\n}}\n\nmaps\n{{\n}}\n")
    cfg = []
    names = []
    for script in args.script:
        p = Path(script).resolve()
        for lua in p.parent.glob("*.lua"):
            if lua.name not in ("census_run.lua",) or lua == p:
                shutil.copy(lua, cli / "Lua" / lua.name)
        names.append(p.name)
        cfg.append(f"script|{p.name}")
    for extra in args.extra_lua:
        shutil.copy(Path(extra), cli / "Lua" / Path(extra).name)
    if args.repl:
        cfg.append("repl|1")
    if args.census:
        cfg.append("census|1")
    if args.census_only:
        cfg.append("census_only|" + args.census_only)
    if args.solo:
        cfg.append("solo|1")
    (cli / "Lua" / "pzr_ui.txt").write_text("\n".join(cfg) + "\n")
    if args.seed_save:
        seed_save(cli, Path(args.seed_save))


def seed_save(cli, folder):
    """Puts a world folder under Saves/Apocalypse of the profile, and names it in latestSave.ini, so that the menu starts with one saved game (a stock folder, or
    one of ours to see whether the stock loads it)."""
    target = cli / "Saves" / "Apocalypse" / folder.name
    shutil.copytree(folder, target)
    (cli / "latestSave.ini").write_text(f"{folder.name}\nApocalypse\n")


class InputPresser(threading.Thread):
    """Presses the keys and buttons the mod asks for and takes the screenshots it asks for; writes the sequence number done to the ack file."""

    def __init__(self, cli, display_file, grab, shots_dir):
        super().__init__(daemon=True)
        self.req, self.ack = cli / "Lua" / "pzr_ui_keys.txt", cli / "Lua" / "pzr_ui_keys_ack.txt"
        self.display_file, self.grab, self.shots_dir = display_file, grab, shots_dir
        self.stop_flag, self.done, self.log = threading.Event(), 0, []

    def env(self):
        if not self.display_file.exists():
            return None
        return dict(os.environ, DISPLAY=self.display_file.read_text().strip())

    def command(self, act, arg):
        key = XDO_KEYS.get(arg, arg)
        if act == "move":
            return ["xdotool", "mousemove", *key.split(",")]
        if act in ("mousedown", "mouseup"):
            return ["xdotool", act, key]
        if act == "click":
            return ["xdotool", "click", arg]
        if act == "type":
            return ["xdotool", "type", "--delay", "40", arg]
        return ["xdotool", "key" + act, key]

    def run(self):
        while not self.stop_flag.is_set():
            time.sleep(POLL_S)
            if not self.req.exists():
                continue
            for line in self.req.read_text(errors="replace").splitlines():
                parts = line.split("|", 2)
                if len(parts) != 3 or not parts[0].isdigit() or int(parts[0]) <= self.done:
                    continue
                env = self.env()
                if env is None:
                    break
                t0 = time.time()
                if parts[1] == "shot":
                    self.shots_dir.mkdir(parents=True, exist_ok=True)
                    ok = self.grab(self.shots_dir / f"{parts[2]}.png")
                    rc = 0 if ok else 1
                else:
                    rc = subprocess.run(self.command(parts[1], parts[2]), env=env, capture_output=True, timeout=20).returncode
                self.log.append({"seq": int(parts[0]), "act": parts[1], "arg": parts[2], "rc": rc, "ms": int((time.time() - t0) * 1000)})
                self.done = int(parts[0])
                tmp = self.ack.with_suffix(".tmp")
                tmp.write_text(f"{self.done}\n")
                os.replace(tmp, self.ack)

    def stop(self):
        self.stop_flag.set()


def take_loading_shots(grab, out_dir, tail, state, offsets):
    """Pictures of the loading screen at fixed times after the mod said `loading`: the mod's own Lua cannot run while the loader thread is alive,
    so the runner takes them from outside (`--loading-shots`)."""
    if not offsets:
        return
    if state.get("t_loading") is None:
        if tail_state(tail) == "loading":
            state["t_loading"] = time.time()
        return
    elapsed = time.time() - state["t_loading"]
    while offsets and elapsed >= offsets[0]:
        offset = offsets.pop(0)
        (out_dir / "shots").mkdir(parents=True, exist_ok=True)
        grab(out_dir / "shots" / f"loading_{offset:03d}.png")


def drive(args, cli, out_dir, client_proc, click, event, grab=None):
    tail = scr.JsonTail(cli / "Lua" / "pzr_ui_out.txt")
    client_log = out_dir / "client.log"
    loading_offsets = sorted(int(x) for x in args.loading_shots.split(",") if x) if args.loading_shots else []
    loading_state = {}
    t_start, last_click, audio_seen, ended, t_ready = time.time(), 0, set(), False, None
    while not ended:
        time.sleep(0.4)
        if client_proc.poll() is not None:
            event(f"client exited early ({client_proc.returncode})")
            break
        scr.watch_audio(client_proc, audio_seen)
        take_loading_shots(grab, out_dir, tail, loading_state, loading_offsets)
        if t_ready is None and time.time() - t_start > args.timeout:
            event("start-up timeout")
            break
        if t_ready is not None and time.time() - t_ready > args.seconds:
            event("script time limit")
            break
        if (cli / "Lua" / "pzr_ui_stop").exists():
            event("stop file")
            break
        if time.time() - last_click > CLICK_EVERY_S and "game loading took" in client_log.read_text(errors="replace") and tail_state(tail) == "loading":
            last_click = time.time()
            click()
        for row in tail.poll():
            kind = row.get("kind")
            if kind == "ready":
                t_ready = time.time()
                event(f"menu reached: {row.get('where')}")
            elif kind == "end":
                ended = True
            elif kind == "error":
                event(f"mod error: {str(row)[:300]}")
    return tail, audio_seen, ended


def tail_state(tail):
    """The mod's last state line: the loading screen waits for a click only while the mod says it is loading."""
    for row in reversed(tail.rows):
        if row.get("kind") == "state":
            return row.get("state")
    return None


def parse_args():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--label", default="ui")
    ap.add_argument("--script", action="append", default=[], help="Lua script (probe) the mod runs; repeatable, run in the order given")
    ap.add_argument("--extra-lua", action="append", default=[], metavar="FILE")
    ap.add_argument("--repl", action="store_true")
    ap.add_argument("--census", action="store_true", help="wrap the engine API and count calls (the call census)")
    ap.add_argument("--census-only", default="", help="comma list of groups to wrap: methods,statics,globals,lua,events (default all)")
    ap.add_argument("--solo", action="store_true", help="start the solo world even when no script asks for it")
    ap.add_argument("--loading-shots", default="", metavar="S,S,...", help="seconds after the solo start at which a picture of the loading screen is taken (shots/loading_SSS.png)")
    ap.add_argument("--debug", action="store_true", help="start the client in debug mode (reflection helpers)")
    ap.add_argument("--seconds", type=int, default=900, help="seconds the scripts may run after the menu is reached")
    ap.add_argument("--option", action="append", default=[], metavar="KEY=VALUE", help="line of the profile's options.ini")
    ap.add_argument("--size", default="1280x720", type=scr.size_arg)
    ap.add_argument("--timeout", type=int, default=420, help="seconds allowed for start-up")
    ap.add_argument("--lock-wait", type=int, default=1800)
    ap.add_argument("--lock-held", action="store_true", help="the caller already holds .local/client.lock (flock) for a series of runs")
    ap.add_argument("--wait-foreign", type=int, default=0)
    ap.add_argument("--run-id")
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--seed-save", metavar="DIR", help="a world folder copied to Saves/Apocalypse/<its name> of the profile before the start, and named in latestSave.ini")
    ap.add_argument("--accept-tos", action="store_true")
    ap.add_argument("--audio-trace", metavar="FILE", help="record the client's FMOD calls to FILE (tools/audio/trace_shim, `pzr-audio-trace/1`): the shim is preloaded "
                    "into the client's JVM, forces FMOD's no-sound output, and the game keeps its default volumes so it plays what it would; "
                    "tools/audio/trace_stock.py is the usual entry point")
    ap.add_argument("--llvm-lib", default=str(ROOT / ".local" / "protocol" / "llvm22" / "usr" / "lib"))
    args = ap.parse_args()
    args.route, args.use_debug = "gpu", args.debug
    args.client_prefix = audio_trace_prefix(args.audio_trace) if args.audio_trace else []
    return args


def audio_trace_prefix(trace_file):
    """`env` words that preload the trace shim into the client's JVM only (not gamescope or the shell around it)."""
    shim = ROOT / ".local" / "audio" / "trace_shim" / "libpzr_audio_trace.so"
    if not shim.exists():
        raise SystemExit(f"missing {shim}: python3 tools/audio/trace_shim/build.py")
    return ["env", f"LD_PRELOAD={shim}", f"PZR_AUDIO_TRACE_FILE={Path(trace_file).resolve()}"]


def main():
    args = parse_args()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    inst = Path(cfg["install"]["oracle"])
    run_id = args.run_id or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    scratch = Path(cfg["scratch"]["runs"]) / f"ui-{run_id}"
    cli = scratch / "client"
    out_dir = RESULT_DIR / f"{args.label}-{run_id}"
    out_dir.mkdir(parents=True, exist_ok=True)
    meta = {"run_id": run_id, "label": args.label, "args": vars(args), "events": [], "started_utc": datetime.now(timezone.utc).isoformat()}

    def event(msg):
        meta["events"].append({"t": round(time.time(), 3), "msg": msg})
        print(f"[{run_id}] {msg}", flush=True)

    lock = scr.Lock(args.lock_wait, event) if not args.lock_held else type("Held", (), {"release": lambda self: None})()
    procs, audio_dir, status, keys = {}, Path("/nonexistent"), 1, None
    for sg in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sg, lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))
    try:
        scr.wait_for_foreign_clients(args.wait_foreign, event)
        prepare_client(cli, args)
        event(f"scratch profile {cli}")
        audio_dir, grab, click = scr.launch_client(args, inst, cli, out_dir, procs, event)
        keys = InputPresser(cli, cli / "display.txt", grab, out_dir / "shots")
        keys.start()
        tail, audio_seen, ended = drive(args, cli, out_dir, procs["client"], click, event, grab)
        meta["finished"] = ended
        meta["audio_streams"] = sorted(audio_seen)
        meta["inputs"] = keys.log
        (out_dir / "mod_output.jsonl").write_text("".join(json.dumps(r) + "\n" for r in tail.rows))
        for name in ("pzr_ui_repl_out.txt",):
            if (cli / "Lua" / name).exists():
                shutil.copy(cli / "Lua" / name, out_dir / name)
        scr.stop_everything(procs)
        time.sleep(1)
        log_text = (out_dir / "client.log").read_text(errors="replace")
        per, ours = scr.lua_errors.count_in_logs({"client": log_text})
        meta["lua_errors_ours"] = ours
        meta["lua_errors_detail"] = scr.lua_errors.describe(per)
        script_errors = [r for r in tail.rows if r.get("kind") == "error"]
        meta["script_errors"] = script_errors[:5]
        game = scr.lua_errors.count_game_errors(log_text)
        meta["lua_errors_game"] = game["errors"]
        meta["lua_errors_game_samples"] = game["samples"]
        # An audio call trace is only meaningful when the game's own Lua ran without errors: a broken sound call leaves a silent run.
        game_ok = game["errors"] == 0 or not args.audio_trace
        meta["valid"] = bool((ended or args.repl) and not audio_seen and ours == 0 and not script_errors and game_ok)
        status = 0 if meta["valid"] else 2
    except KeyboardInterrupt:
        event("interrupted")
        status = 130
    except Exception as e:
        event(f"error: {e}")
        meta["error"] = str(e)
        status = 1
    finally:
        if keys:
            keys.stop()
        scr.stop_everything(procs)
        meta["ended_utc"] = datetime.now(timezone.utc).isoformat()
        meta.setdefault("valid", False)
        if (cli / "Logs").exists():
            shutil.copytree(cli / "Logs", out_dir / "client_Logs", dirs_exist_ok=True)
        if (cli / "options.ini").exists():
            shutil.copy(cli / "options.ini", out_dir / "client_options.ini")
        if (cli / "Saves").exists() or (cli / "latestSave.ini").exists():
            listing = sorted(str(p.relative_to(cli)) for p in cli.rglob("*") if p.relative_to(cli).parts[0] in ("Saves", "mods", "latestSave.ini"))
            (out_dir / "cache_files.txt").write_text("\n".join(listing) + "\n")
            if (cli / "latestSave.ini").exists():
                shutil.copy(cli / "latestSave.ini", out_dir / "latestSave.ini")
        (out_dir / "result.json").write_text(json.dumps(meta, indent=1, default=str) + "\n")
        if not args.keep_scratch:
            shutil.rmtree(scratch, ignore_errors=True)
        shutil.rmtree(audio_dir, ignore_errors=True)
        lock.release()
        print(f"{'VALID' if meta['valid'] else 'INVALID'}: {out_dir}  (our Lua errors {meta.get('lua_errors_ours')})")
    return status


if __name__ == "__main__":
    sys.exit(main())
