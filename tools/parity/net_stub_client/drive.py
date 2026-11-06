#!/usr/bin/env python3
"""Probe of harness net_stub_client: the stock game client against the replay stub server (no world behind it).

    python3 tools/parity/net_stub_client/drive.py --out .local/engine/net_stub_client

Starts, in order: the stub (`net_stub_server`, private port), then the stock client with the autojoin mod pointed at the
stub, hidden in a headless gamescope (GPU) and silenced (private runtime directory, null audio, volumes 0: the same
routine as tools/protocol/capture.py, whose helpers this imports). The scratch profile lives under .local/scratch and never
touches ~/Zomboid. `--accept-tos` of the other client drivers is applied to the scratch profile only (owner decision
2026-11-03, tools/oracle/README.md). One client at a time (.local/client.lock, flock) and only while 8 GB of memory is free.

Measures and writes `client.json`: connected, login passed, in game, seconds connected in the game, disconnect and error
lines of the client log, Lua errors of our mods (tools/oracle/lua_errors.py), screenshots. The stub's `server.json` lists the
packets it could not answer. Standard library only (xdotool, ImageMagick `import` and gamescope are used like capture.py).
"""
import argparse
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import capture as C  # noqa: E402
import lua_errors  # noqa: E402
import replay_content  # noqa: E402

CONTENT_DIR = ROOT / ".local" / "golden" / "net_replay"
MOD_SRC = ROOT / "tools" / "oracle_mod" / "client_mods" / "pzr_autojoin"
AUTOJOIN_DONE = "[pzr_autojoin]"
ERROR_LINE = re.compile(r"\bERROR\b|Exception|WARN.*(?:Lua|connect)", re.I)
DISCONNECT_LINE = re.compile(r"OnDisconnect|OnConnectFailed|connection (?:lost|closed)|Disconnect", re.I)
EX_BLOCKED = 3


def scenario():
    return tomllib.loads((HERE / "scenario.toml").read_text())["session"]


def blocked(out: Path, reason: str):
    out.mkdir(parents=True, exist_ok=True)
    (out / "blocked.json").write_text(json.dumps({"reason": reason}) + "\n")
    print(f"blocked: {reason}")
    return 0


def available_gb():
    for line in Path("/proc/meminfo").read_text().splitlines():
        if line.startswith("MemAvailable:"):
            return int(line.split()[1]) / (1024 * 1024)
    return 0.0


def wait_for_memory(need_gb, wait_s, say):
    """Wait until `need_gb` of memory is available; False when the time runs out."""
    deadline, announced = time.time() + wait_s, 0
    while available_gb() < need_gb:
        if time.time() >= deadline:
            return False
        if time.time() - announced > 60:
            say(f"waiting for memory: {available_gb():.1f} GB available, need {need_gb:g}")
            announced = time.time()
        time.sleep(5)
    return True


def target_dir():
    try:
        text = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT, capture_output=True,
                              text=True, check=True).stdout
        return Path(json.loads(text)["target_directory"])
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError):
        return ROOT / "target"


def prepare_content(captures):
    if (CONTENT_DIR / "manifest.tsv").exists():
        return None
    paths = [ROOT / ".local" / "captures" / name for name in captures]
    present = [p for p in paths if (p / "datagrams.jsonl").exists()]
    if not present or present[0] != paths[0]:
        return f"no replay content under {CONTENT_DIR} and the stock-client capture {paths[0]} is missing"
    replay_content.prepare(present, CONTENT_DIR)
    return None


def start_stub(binary, port, out):
    log = open(out / "stub.log", "wb")
    process = subprocess.Popen(
        [str(binary), "--port", str(port), "--report", str(out / "server.json"), "--events", str(out / "events.jsonl")],
        cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True)
    C.CHILDREN.append(process)
    if not C.wait_for(out / "stub.log", r"listening", 20, process):
        raise RuntimeError("the stub server did not start; see " + str(out / "stub.log"))
    return process


def client_profile(cli: Path, cfg):
    """The scratch client profile: the autojoin mod, silent options, the join configuration for the stub."""
    for d in ("common/media", "42/media"):
        for sub in ("AnimSets", "actiongroups"):
            (cli / "mods" / "pzr_autojoin" / d / sub).mkdir(parents=True, exist_ok=True)
    shutil.copytree(MOD_SRC, cli / "mods" / "pzr_autojoin" / "42", dirs_exist_ok=True)
    (cli / "mods" / "reset-mods-42_00.txt").write_text("keep default.txt (pzr net_stub_client)\n")
    opts = ["version=8", "soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0", "jumpScareVolume=0",
            "voiceVolumePlayers=0", "voiceVolumeMic=0", "voiceEnable=false", "termsOfServiceVersion=1"]
    (cli / "options.ini").write_text("\n".join(opts) + "\n")
    (cli / "mods" / "default.txt").write_text("VERSION = 1,\n\nmods\n{\n    mod = pzr_autojoin,\n}\n\nmaps\n{\n}\n")
    (cli / "Lua" / "pzr_autojoin.txt").write_text(
        f"ip=127.0.0.1\nport={cfg['port']}\nuser={cfg['user']}\npassword={cfg['password']}\n")


def client_argv(inst: Path, cli: Path):
    return [str(inst / "jre64/bin/java"), "-cp", "./:./projectzomboid.jar", "-Djava.awt.headless=true",
            "--enable-native-access=ALL-UNNAMED", "--add-exports=java.base/jdk.internal.misc=ALL-UNNAMED", "-Xmx3072m",
            "-XX:+UseZGC", "-Dzomboid.steam=0", "-Dzomboid.znetlog=1", "-Djava.library.path=natives/",
            f"-Duser.home={cli / 'home'}", f"-Djava.io.tmpdir={cli / 'tmp'}", "-Djava.security.egd=file:/dev/urandom",
            "-XX:-OmitStackTraceInFastThrow", "zombie/gameStates/MainScreenState", "-nosteam", f"-cachedir={cli}"]


def log_text(path: Path):
    return path.read_text(errors="replace") if path.exists() else ""


def run_client(out: Path, cfg, inst: Path, say):
    """Starts the client, plays the front end like capture.py, holds in game, and returns the measured facts."""
    runs = Path(tomllib.loads((ROOT / ".local" / "config.toml").read_text())["scratch"]["runs"])
    scratch = runs / ("stubclient-" + datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ"))
    cli = scratch / "client"
    for d in (cli / "Lua", cli / "home", cli / "tmp"):
        d.mkdir(parents=True, exist_ok=True)
    client_profile(cli, cfg)
    size = tuple(int(x) for x in cfg["screen"].split("x"))
    env = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY", "XDG_SESSION_TYPE", "LIBGL_ALWAYS_SOFTWARE")}
    env["HOME"] = str(cli / "home")
    env["LD_LIBRARY_PATH"] = f"{inst}/natives:{inst}/jre64/lib/amd64" + (":" + env["LD_LIBRARY_PATH"] if env.get("LD_LIBRARY_PATH") else "")
    env.update(C.silent_audio_env(cli / "silent-runtime"))
    display_file = cli / "display.txt"
    argv = C.gamescope_argv(size, display_file, client_argv(inst, cli))
    log = out / "client.log"
    client = C.spawn(argv, log, env=env, cwd=inst)
    say("client started (headless gamescope, silent)")
    facts = {"connected": False, "login_passed": False, "in_game": False, "connected_in_game_s": 0.0, "client_exited": None,
             "audio_streams_seen": [], "shots": [], "events": []}

    def x_env():
        return dict(env, DISPLAY=display_file.read_text().strip()) if display_file.exists() else None

    def grab(name):
        xe = x_env()
        if xe is not None and C.gamescope_window_screenshot(xe, out / name):
            facts["shots"].append(name)
            return True
        return False

    def mark(msg):
        facts["events"].append({"t": round(time.time() - t0, 1), "msg": msg})
        say(msg)

    t0 = time.time()
    loaded_at = connected_at = in_game_at = last_click = last_shot = None
    started = guide_closed = False
    seen_shots = 0
    try:
        while time.time() - t0 < cfg["timeout_s"]:
            time.sleep(0.25)
            if client.poll() is not None:
                facts["client_exited"] = client.returncode
                mark(f"client exited ({client.returncode})")
                break
            for kind, sid, tgt in C.audio_streams_of(C.descendants(client.pid)):
                facts["audio_streams_seen"].append([kind, sid])
                C.kill_group(client, signal.SIGKILL, 5)
                raise RuntimeError(f"client opened an audio {kind} #{sid} on the real sound server; client killed")
            txt = log_text(log)
            if connected_at is None and re.search(r"OnConnectionStateChanged Connected|event OnConnected", txt):
                connected_at = time.time()
                facts["connected"] = True
                mark("client reports Connected")
            if re.search(r"event OnConnectFailed|event OnDisconnect", txt) and in_game_at is None:
                mark("client reports a failed connection or a disconnect before the game")
                break
            if loaded_at is None and re.search(r"game loading took", txt):
                loaded_at = time.time()
                facts["login_passed"] = True
                mark("client finished loading the world")
            if loaded_at and not started and time.time() - loaded_at > C.START_CLICK_DELAY and x_env():
                C.click_at(x_env(), size, C.SCREEN_CENTRE)
                started = True
                mark("clicked to start")
            if started and not guide_closed and time.time() - loaded_at > C.GUIDE_CLICK_DELAY:
                C.click_at(x_env(), size, C.GUIDE_CLOSE)
                guide_closed = True
            if in_game_at is None and (re.search(r"event OnGameStart", txt) or (loaded_at and time.time() - loaded_at > C.IN_GAME_DELAY)):
                in_game_at = time.time()
                facts["in_game"] = True
                mark("in game; holding")
            xe = x_env()
            if xe and connected_at and loaded_at is None and (last_click is None or time.time() - last_click > C.CLICK_EVERY):
                C.click_at(xe, size, C.NEXT_BUTTON)
                last_click = time.time()
            if last_shot is None or time.time() - last_shot > 20:
                if grab(f"shot_{seen_shots:02d}.png"):
                    seen_shots += 1
                last_shot = time.time()
            if in_game_at and re.search(r"event OnDisconnect", txt[txt.find("event OnGameStart"):] if "event OnGameStart" in txt else ""):
                mark("client reports a disconnect in the game")
                break
            if in_game_at:
                facts["connected_in_game_s"] = round(time.time() - in_game_at, 1)
                if facts["connected_in_game_s"] >= cfg["hold_s"]:
                    break
        else:
            mark("client timeout")
        grab("shot_final.png")
    finally:
        C.kill_group(client)
        shutil.rmtree(scratch, ignore_errors=True)
    return facts


def summarise_log(out: Path, facts):
    text = log_text(out / "client.log")
    lines = text.splitlines()
    facts["error_lines"] = [l[:240] for l in lines if ERROR_LINE.search(l)][:40]
    facts["error_line_count"] = sum(1 for l in lines if ERROR_LINE.search(l))
    facts["disconnect_lines"] = [l[:240] for l in lines if DISCONNECT_LINE.search(l)][:20]
    facts["autojoin_lines"] = [l[:200] for l in lines if AUTOJOIN_DONE in l][:60]
    counted = lua_errors.count_errors(text)
    facts["lua_errors"] = counted["errors"]
    facts["lua_error_samples"] = counted["samples"]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    for p in list(out.glob("shot_*.png")) + [out / n for n in ("blocked.json", "client.json", "server.json", "events.jsonl")]:
        p.unlink(missing_ok=True)
    cfg = scenario()
    say = lambda m: print(f"[net_stub_client] {m}", flush=True)  # noqa: E731
    try:
        inst = Path(tomllib.loads((ROOT / ".local" / "config.toml").read_text())["install"]["oracle"])
    except (OSError, KeyError, ValueError) as e:
        return blocked(out, f"no oracle install configured in .local/config.toml ({e})")
    if not (inst / "projectzomboid.jar").exists() or not (inst / "jre64/bin/java").exists() or not MOD_SRC.exists():
        return blocked(out, f"the stock client cannot be started from {inst}")
    reason = prepare_content(cfg["captures"])
    if reason:
        return blocked(out, reason)
    binary = target_dir() / "release" / "examples" / "net_stub_server"
    if not binary.exists():
        return blocked(out, f"build the stub first: cargo build -p pz-net --release --example net_stub_server ({binary})")
    C.check_udp_free(cfg["port"])
    if not wait_for_memory(cfg["min_free_gb"], cfg["memory_wait_s"], say):
        return blocked(out, f"less than {cfg['min_free_gb']} GB of memory available after {cfg['memory_wait_s']} s")
    lock = None
    stub = None
    try:
        lock = C.ClientLock(cfg["lock_wait_s"], say)
        stub = start_stub(binary, cfg["port"], out)
        facts = run_client(out, cfg, inst, say)
        time.sleep(1.5)
    except SystemExit as e:
        return blocked(out, str(e))
    finally:
        if stub is not None:
            C.kill_group(stub, signal.SIGTERM, 10)
        if lock is not None:
            lock.release()
    summarise_log(out, facts)
    facts["format"] = "pzr-net-stub-client/1"
    (out / "client.json").write_text(json.dumps(facts, indent=2) + "\n")
    print(json.dumps({k: facts[k] for k in ("connected", "login_passed", "in_game", "connected_in_game_s", "client_exited")}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
