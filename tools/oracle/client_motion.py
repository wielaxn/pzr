#!/usr/bin/env python3
"""Client motion oracle: the stock client (GPU route on hidden gamescope, silenced, scratch profile) in its own solo world, running a
scenario script through the client mod pzr_motion, which logs the player and chosen zombies at every client update.

    python3 tools/oracle/client_motion.py --accept-tos --label walk --script tests/oracle/motion/gait.lua
    python3 tools/oracle/client_motion.py --accept-tos --label explore --repl --seconds 1800      # a client that waits for Lua snippets

A run of a script ends when the script calls Pz.done() (then the client is stopped by its exact pid). `--repl` keeps the client until
`<scratch>/client/Lua/pzr_motion_stop` appears or --seconds pass; snippets go to `<scratch>/client/Lua/pzr_motion_cmd.txt` (first line `#id`,
then Lua code; the answer is in pzr_motion_repl_out.txt). The runner also presses the keys the script asks for (Pz.key) on the hidden
display with xdotool and acknowledges them.

Reuses tools/oracle/screens.py (display routes, silencing of audio, `.local/client.lock` flock, log checks). Takes no server (solo world) so
a run is about 4 GB: start it behind the guard: `python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py ...`.
Results: `.local/motion/<label>-<run-id>/` (result.json, mod_output.jsonl, client.log; gitignored). Never touches ~/Zomboid, the real display or
the real audio server. Python 3.11+, standard library only.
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
MOD_ID = "pzr_motion"
RESULT_DIR = ROOT / ".local" / "motion"
CLICK_EVERY_S = 3
KEY_POLL_S = 0.02
SHOT_SETTLE_S = 0.25      # frames drawn after the world paused, before the grab (the picture of a paused world does not change)
XDO_KEYS = {"w": "w", "a": "a", "s": "s", "d": "d", "shift": "Shift_L", "ctrl": "Control_L", "space": "space", "c": "c", "x": "x", "q": "q", "e": "e",
            "z": "z", "f": "f", "v": "v", "r": "r", "tab": "Tab", "esc": "Escape", "up": "Up", "down": "Down", "left": "Left", "right": "Right"}


def prepare_client(cli, args):
    for d in ("Lua", "home", "tmp"):
        (cli / d).mkdir(parents=True, exist_ok=True)
    scr.install_mod(cli / "mods", MOD_ID)
    (cli / "mods" / "reset-mods-42_00.txt").write_text("keep default.txt (pzr motion oracle)\n")
    width, height = args.size.split("x")
    opts = ["version=8", "soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0", "jumpScareVolume=0",
            "voiceVolumePlayers=0", "voiceVolumeMic=0", "voiceEnable=false", f"width={width}", f"height={height}",
            "fullScreen=false", "showSurvivalGuide=false", *args.option]
    if args.accept_tos:
        opts.append("termsOfServiceVersion=1")
    (cli / "options.ini").write_text("\n".join(opts) + "\n")
    (cli / "mods" / "default.txt").write_text(f"VERSION = 1,\n\nmods\n{{\n    mod = {MOD_ID},\n}}\n\nmaps\n{{\n}}\n")
    cfg = ["mode|solo"]
    if args.zspeed:
        cfg.append(f"zspeed|{args.zspeed}")
    if args.script:
        for lua in Path(args.script).resolve().parent.glob("*.lua"):      # the script and its helper library
            shutil.copy(lua, cli / "Lua" / lua.name)
        if not (cli / "Lua" / "lib.lua").exists():                       # a script in another folder shares the motion helpers
            shutil.copy(ROOT / "tests" / "oracle" / "motion" / "lib.lua", cli / "Lua" / "lib.lua")
        for extra in args.extra_lua:                                       # shared probe libraries kept in other folders (tests/oracle/zombies/navlib.lua)
            shutil.copy(Path(extra), cli / "Lua" / Path(extra).name)
        cfg.append(f"script|{Path(args.script).name}")
    if args.repl:
        cfg.append("repl|1")
    (cli / "Lua" / "pzr_motion.txt").write_text("\n".join(cfg) + "\n")


class KeyPresser(threading.Thread):
    """Presses the keys the mod asks for on the hidden display and writes the sequence number it has done to the ack file."""

    def __init__(self, cli, display_file, event):
        super().__init__(daemon=True)
        self.req, self.ack, self.display_file, self.event = cli / "Lua" / "pzr_motion_keys.txt", cli / "Lua" / "pzr_motion_keys_ack.txt", display_file, event
        self.stop_flag, self.done, self.log = threading.Event(), 0, []
        self.grab, self.shot_dir = None, Path("/nonexistent")      # set by main() once the client runs

    def env(self):
        if not self.display_file.exists():
            return None
        return dict(os.environ, DISPLAY=self.display_file.read_text().strip())

    def run(self):
        while not self.stop_flag.is_set():
            time.sleep(KEY_POLL_S)
            if not self.req.exists():
                continue
            lines = self.req.read_text(errors="replace").splitlines()
            for line in lines:
                parts = line.split("|")
                if len(parts) != 3 or not parts[0].isdigit() or int(parts[0]) <= self.done:
                    continue
                env = self.env()
                if env is None:
                    break
                key = XDO_KEYS.get(parts[2], parts[2])
                t0 = time.time()
                if parts[1] == "shot":      # a screenshot of the paused frame (the player-motion replay asks for one per chosen update)
                    time.sleep(SHOT_SETTLE_S)
                    self.shot_dir.mkdir(parents=True, exist_ok=True)
                    ok = self.grab(self.shot_dir / (parts[2] + ".png"))
                    self.log.append({"seq": int(parts[0]), "act": "shot", "key": key, "rc": 0 if ok else 1, "ms": int((time.time() - t0) * 1000)})
                    self.done = int(parts[0])
                    tmp = self.ack.with_suffix(".tmp")
                    tmp.write_text(f"{self.done}\n")
                    os.replace(tmp, self.ack)
                    continue
                if parts[1] == "move":
                    command = ["xdotool", "mousemove", *key.split(",")]
                elif parts[1] in ("mousedown", "mouseup", "click"):
                    command = ["xdotool", parts[1], key]
                else:
                    command = ["xdotool", "key" + parts[1], key]
                r = subprocess.run(command, env=env, capture_output=True, timeout=10)
                self.log.append({"seq": int(parts[0]), "act": parts[1], "key": key, "rc": r.returncode, "ms": int((time.time() - t0) * 1000)})
                self.done = int(parts[0])
                tmp = self.ack.with_suffix(".tmp")
                tmp.write_text(f"{self.done}\n")
                os.replace(tmp, self.ack)

    def stop(self):
        self.stop_flag.set()


def drive(args, cli, out_dir, client_proc, click, event):
    tail = scr.JsonTail(cli / "Lua" / "pzr_motion_out.txt")
    client_log = out_dir / "client.log"
    t_start, last_click, audio_seen, ended, t_world = time.time(), 0, set(), False, None
    while not ended:
        time.sleep(0.4)
        if client_proc.poll() is not None:
            event(f"client exited early ({client_proc.returncode})")
            break
        scr.watch_audio(client_proc, audio_seen)
        in_world = t_world is not None
        if not in_world and time.time() - t_start > args.timeout:
            event("start-up timeout")
            break
        if in_world and time.time() - t_world > args.seconds:
            event("script time limit")
            break
        if (cli / "Lua" / "pzr_motion_stop").exists():
            event("stop file")
            break
        if not in_world and time.time() - last_click > CLICK_EVERY_S and "game loading took" in client_log.read_text(errors="replace"):
            last_click = time.time()
            click()
        for row in tail.poll():
            kind = row.get("kind")
            if kind == "world":
                t_world = time.time()
                event(f"client in world at {row['x']:.1f},{row['y']:.1f},{row['z']}")
            elif kind == "end":
                ended = True
            elif kind == "error":
                event(f"mod error: {row}")
                if row.get("where") == "script":      # the script thread is dead: nothing more will come
                    ended = True
    return tail, audio_seen, ended


def parse_args():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--label", default="motion")
    ap.add_argument("--script", help="scenario script (Lua) the mod runs in the world")
    ap.add_argument("--extra-lua", action="append", default=[], metavar="FILE", help="a Lua library to copy next to the script (repeatable)")
    ap.add_argument("--repl", action="store_true")
    ap.add_argument("--seconds", type=int, default=900, help="seconds the script may run after the world is up")
    ap.add_argument("--zspeed", type=int, default=0, help="zombie speed option 1..4 set before the script")
    ap.add_argument("--option", action="append", default=[], metavar="KEY=VALUE", help="line of the profile's options.ini")
    ap.add_argument("--size", default="1280x720", type=scr.size_arg)
    ap.add_argument("--refresh", type=int, default=0, help="refresh rate (Hz) of the hidden compositor's display: it paces the client (0: the compositor's default, 60)")
    ap.add_argument("--timeout", type=int, default=420, help="seconds allowed for start-up")
    ap.add_argument("--lock-wait", type=int, default=1800)
    ap.add_argument("--wait-foreign", type=int, default=0)
    ap.add_argument("--run-id")
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--accept-tos", action="store_true")
    ap.add_argument("--debug", action="store_true", help="start the client with -debug (the Lua reflection helpers need it)")
    ap.add_argument("--llvm-lib", default=str(ROOT / ".local" / "protocol" / "llvm22" / "usr" / "lib"))
    args = ap.parse_args()
    args.route, args.use_debug = "gpu", args.debug
    return args


def main():
    args = parse_args()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    inst = Path(cfg["install"]["oracle"])
    run_id = args.run_id or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    scratch = Path(cfg["scratch"]["runs"]) / f"motion-{run_id}"
    cli = scratch / "client"
    out_dir = RESULT_DIR / f"{args.label}-{run_id}"
    out_dir.mkdir(parents=True, exist_ok=True)
    meta = {"run_id": run_id, "label": args.label, "args": vars(args), "events": [], "started_utc": datetime.now(timezone.utc).isoformat()}

    def event(msg):
        meta["events"].append({"t": round(time.time(), 3), "msg": msg})
        print(f"[{run_id}] {msg}", flush=True)

    lock = scr.Lock(args.lock_wait, event)
    procs, audio_dir, status, keys = {}, Path("/nonexistent"), 1, None
    for sg in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sg, lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))
    try:
        scr.wait_for_foreign_clients(args.wait_foreign, event)
        prepare_client(cli, args)
        event(f"scratch profile {cli}")
        audio_dir, grab, click = scr.launch_client(args, inst, cli, out_dir, procs, event)
        keys = KeyPresser(cli, cli / "display.txt", event)
        keys.grab, keys.shot_dir = grab, out_dir / "shots"
        keys.start()
        tail, audio_seen, ended = drive(args, cli, out_dir, procs["client"], click, event)
        meta["finished"] = ended
        meta["audio_streams"] = sorted(audio_seen)
        meta["key_presses"] = keys.log
        (out_dir / "mod_output.jsonl").write_text("".join(json.dumps(r) + "\n" for r in tail.rows))
        for name in ("pzr_motion_repl_out.txt",):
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
        meta["player_dead_rows"] = sum(1 for r in tail.rows if r.get("kind") == "row" and r.get("p", {}).get("dead"))
        meta["valid"] = bool((ended or args.repl) and not audio_seen and ours == 0 and not script_errors and not meta["player_dead_rows"])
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
        (out_dir / "result.json").write_text(json.dumps(meta, indent=1, default=str) + "\n")
        if not args.keep_scratch:
            shutil.rmtree(scratch, ignore_errors=True)
        shutil.rmtree(audio_dir, ignore_errors=True)
        lock.release()
        print(f"{'VALID' if meta['valid'] else 'INVALID'}: {out_dir}  (our Lua errors {meta.get('lua_errors_ours')})")
    return status


if __name__ == "__main__":
    sys.exit(main())
