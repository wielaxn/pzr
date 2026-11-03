#!/usr/bin/env python3
"""Protocol capture run: stock no-Steam dedicated server + logging UDP proxy + stock client under Xvfb.

Starts, in order: the stock server (scratch cachedir), tools/protocol/proxy.py (client port -> server port),
a private Xvfb, and the stock client (software GL, -nosteam, scratch cachedir and user.home) with the
client-side mod tools/oracle_mod/client_mods/pzr_autojoin that joins the proxy port. Captures go to
.local/captures/<run-id>/ (datagrams.jsonl, proxy.json, screenshots, logs, meta.json). Everything is stopped at the
end, including on errors. Python 3.11+, standard library only.

  python3 tools/protocol/capture.py                 # full run: server, proxy, client, auto-join, 60 s in game
  python3 tools/protocol/capture.py --no-client     # server + proxy only; use tools/protocol/probe.py against it
  python3 tools/protocol/capture.py --serve-only    # same, but stay up until SIGTERM / Ctrl-C

The client renders on the GPU inside a headless gamescope compositor by default (--gpu); --software uses Mesa
llvmpipe on a private Xvfb, which needs a libLLVM matching the installed Mesa (see
docs/plans/spikes/protocol-capture.md; --llvm-lib is added to LD_LIBRARY_PATH for Xvfb and the client only).
Takes the shared client lock .local/client.lock (flock) before starting a client.
Never touches ~/Zomboid, the real install or Steam. Never uses the real display: DISPLAY and WAYLAND_DISPLAY are
replaced for every child process.
"""
import argparse, fcntl, json, os, re, shutil, signal, socket, subprocess, sys, time, tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MOD_SRC = ROOT / "tools" / "oracle_mod" / "client_mods" / "pzr_autojoin"
SERVER_NAME = "pzr_proto"
INI = """Mods=
Map=Muldraugh, KY
Open=true
UPnP=false
PauseEmpty=false
DefaultPort={port}
UDPPort={udp}
"""
CHILDREN = []


def spawn(argv, log_path, env=None, cwd=None, stdin=False):
    log = open(log_path, "wb")
    p = subprocess.Popen(argv, stdin=subprocess.PIPE if stdin else subprocess.DEVNULL, stdout=log,
                         stderr=subprocess.STDOUT, env=env, cwd=cwd, start_new_session=True)
    CHILDREN.append(p)
    return p


def kill_group(p, sig=signal.SIGTERM, wait=15):
    if p.poll() is None:
        try:
            os.killpg(p.pid, sig)
        except ProcessLookupError:
            pass
        try:
            p.wait(wait)
        except subprocess.TimeoutExpired:
            pass
    try:
        os.killpg(p.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass


def wait_for(path, pattern, timeout, proc=None):
    t0 = time.time()
    rx = re.compile(pattern)
    while time.time() - t0 < timeout:
        if path.exists() and rx.search(path.read_text(errors="replace")):
            return True
        if proc is not None and proc.poll() is not None:
            return False
        time.sleep(0.5)
    return False


def check_udp_free(port):
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
        try:
            s.bind(("0.0.0.0", port))
        except OSError as e:
            raise SystemExit(f"UDP port {port} busy: {e}")


def pactl(*a):
    return subprocess.run(["pactl", *a], capture_output=True, text=True, timeout=15)


def silent_audio_env(d):
    """Environment that leaves the client no route to the real audio server.

    FMOD asks the sound server for its default sink by name, so PULSE_SINK is not enough (measured). Instead the
    client gets a private XDG_RUNTIME_DIR (the real pulse and pipewire sockets are not in it), an unreachable
    PULSE_SERVER, no PulseAudio autospawn, an ALSA configuration whose default devices are the null plugin, and the
    OpenAL null backend. The last one matters: with no working OpenAL device the client was killed (SIGKILL, about
    0.1 s after the intro video started) once past the terms dialog; with the null backend it carries on.
    """
    d.mkdir(parents=True, exist_ok=True)
    os.chmod(d, 0o700)
    (d / "pulse-client.conf").write_text("autospawn = no\n")
    (d / "alsa.conf").write_text(
        "pcm.!default { type null }\nctl.!default { type null }\npcm.default { type null }\nctl.default { type null }\n"
        "pcm.sysdefault { type null }\npcm.pulse { type null }\nctl.pulse { type null }\n")
    return {"ALSOFT_DRIVERS": "null", "XDG_RUNTIME_DIR": str(d), "PULSE_SERVER": "unix:" + str(d / "no-pulse-socket"),
            "PULSE_CLIENTCONFIG": str(d / "pulse-client.conf"), "ALSA_CONFIG_PATH": str(d / "alsa.conf"),
            "ALSA_CONFIG_DIR": str(d), "ALSA_CONFIG_UCM": str(d), "ALSA_CONFIG_UCM2": str(d), "PIPEWIRE_RUNTIME_DIR": str(d),
            "DBUS_SESSION_BUS_ADDRESS": "unix:path=" + str(d / "no-bus")}


def audio_streams_of(pids):
    """Return [(kind, id, target)] for sink-inputs and source-outputs owned by the given process ids."""
    out = []
    for kind, sub in (("sink-input", "sink-inputs"), ("source-output", "source-outputs")):
        text = pactl("list", sub).stdout
        for blk in re.split(r"\n(?=(?:Sink Input|Source Output) #)", text):
            m = re.search(r"#(\d+)", blk)
            pid = re.search(r'application\.process\.id = "(\d+)"', blk)
            if m and pid and int(pid.group(1)) in pids:
                tgt = re.search(r"^\s*(?:Sink|Source): (\d+)", blk, re.M)
                out.append((kind, m.group(1), tgt.group(1) if tgt else None))
    return out


def descendants(pid):
    kids, todo = {pid}, [pid]
    while todo:
        cur = todo.pop()
        r = subprocess.run(["pgrep", "-P", str(cur)], capture_output=True, text=True)
        for x in r.stdout.split():
            if int(x) not in kids:
                kids.add(int(x)); todo.append(int(x))
    return kids


NEXT_BUTTON = (0.958, 0.968)  # bottom-right Next button of the new-character screens, as a fraction of the screen
SCREEN_CENTRE = (0.5, 0.5)    # any click on the "Click to Start" screen starts the game
GUIDE_CLOSE = (0.906, 0.935)  # Close button of the survival guide window shown on a new character
START_CLICK_DELAY = 3.0       # seconds after "game loading took" before the start click
GUIDE_CLICK_DELAY = 10.0
IN_GAME_DELAY = 13.0
CLICK_EVERY = 6.0
MOVE_KEYS = ("w", "d", "s", "a")
MOVE_HOLD = 2.5


def xdo(env, *a):
    subprocess.run(["xdotool", *a], env=env, capture_output=True, timeout=10)


def click_at(env, size, spot):
    """Hover first, then press and release slowly: an instant click is ignored by the game's buttons (measured)."""
    x, y = int(size[0] * spot[0]), int(size[1] * spot[1])
    xdo(env, "mousemove", str(x - 28), str(y - 7))
    time.sleep(0.3)
    xdo(env, "mousemove", str(x), str(y))
    time.sleep(0.5)
    xdo(env, "mousedown", "1")
    time.sleep(0.2)
    xdo(env, "mouseup", "1")


def walk_step(env, n):
    """Hold one movement key for a moment, so the player walks a square."""
    key = MOVE_KEYS[n % len(MOVE_KEYS)]
    xdo(env, "keydown", key)
    time.sleep(MOVE_HOLD)
    xdo(env, "keyup", key)


LOCK_PATH = ROOT / ".local" / "client.lock"


class ClientLock:
    """Exclusive flock on .local/client.lock (shared with tools/oracle/screens.py): one stock client at a time."""

    def __init__(self, wait_s, say):
        LOCK_PATH.parent.mkdir(parents=True, exist_ok=True)
        self.fd = os.open(LOCK_PATH, os.O_RDWR | os.O_CREAT, 0o644)
        deadline, announced = time.time() + wait_s, 0
        while True:
            try:
                fcntl.flock(self.fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                break
            except BlockingIOError:
                if time.time() >= deadline:
                    holder = os.pread(self.fd, 200, 0).decode(errors="replace").strip()
                    raise SystemExit(f"client lock {LOCK_PATH} is held (holder: {holder or 'unknown'}); waited {wait_s} s")
                if time.time() - announced > 30:
                    say(f"waiting for the client lock {LOCK_PATH}")
                    announced = time.time()
                time.sleep(2)
        os.ftruncate(self.fd, 0)
        os.pwrite(self.fd, f"protocol/capture.py pid {os.getpid()} since {datetime.now(timezone.utc).isoformat()}\n".encode(), 0)

    def release(self):
        os.ftruncate(self.fd, 0)
        fcntl.flock(self.fd, fcntl.LOCK_UN)
        os.close(self.fd)


GAMESCOPE_DISPLAY_SCRIPT = 'echo "$DISPLAY" > "$0"; exec "$@"'   # tell the runner which X display gamescope made


def gamescope_argv(size, display_file, inner):
    """Run the client inside a headless gamescope compositor: it renders on the GPU and shows nothing on any desktop."""
    return ["gamescope", "--backend", "headless", "-W", str(size[0]), "-H", str(size[1]), "--", "sh", "-c",
            GAMESCOPE_DISPLAY_SCRIPT, str(display_file), *inner]


def gamescope_window_screenshot(env, dest):
    """gamescope's X root stays black; the game's own window shows the frame."""
    found = subprocess.run(["xdotool", "search", "--name", "Zomboid"], env=env, capture_output=True, text=True).stdout.split()
    if not found:
        return False
    return subprocess.run(["import", "-window", found[-1], "png:" + str(dest)], env=env, capture_output=True,
                          timeout=30).returncode == 0


def start_xvfb(env, screen, log_path):
    rfd, wfd = os.pipe()
    xp = subprocess.Popen(["Xvfb", "-displayfd", str(wfd), "-screen", "0", screen, "+extension", "GLX", "-nolisten", "tcp"],
                          env=env, stdout=open(log_path, "wb"), stderr=subprocess.STDOUT, pass_fds=(wfd,),
                          start_new_session=True)
    CHILDREN.append(xp)
    os.close(wfd)
    display = os.read(rfd, 32).decode().strip()
    os.close(rfd)
    return xp, ":" + display


def screenshot(env, dest):
    r = subprocess.run(["import", "-window", "root", str(dest)], env=env, capture_output=True, timeout=30)
    return r.returncode == 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--server-port", type=int, default=16261, help="real server UDP port (also port+1 in the ini)")
    ap.add_argument("--proxy-port", type=int, default=17261, help="port the client connects to")
    ap.add_argument("--no-proxy", action="store_true", help="client connects straight to the server (no capture)")
    ap.add_argument("--no-client", action="store_true", help="start server and proxy only")
    ap.add_argument("--serve-only", action="store_true", help="like --no-client, but wait for a signal")
    ap.add_argument("--hold", type=int, default=60, help="seconds to keep capturing after the client is in game")
    ap.add_argument("--timeout", type=int, default=420, help="give up on the client after this many seconds")
    ap.add_argument("--screen", default="1280x720x24", help="WxHxDepth (depth only used by the software route)")
    route = ap.add_mutually_exclusive_group()
    route.add_argument("--gpu", dest="route", action="store_const", const="gpu",
                       help="default: the client renders on the GPU inside a headless gamescope (nothing on the desktop)")
    route.add_argument("--software", dest="route", action="store_const", const="software",
                       help="software GL (Mesa llvmpipe) on a private Xvfb; slow")
    ap.set_defaults(route="gpu")
    ap.add_argument("--lock-wait", type=int, default=600, help="seconds to wait for .local/client.lock")
    ap.add_argument("--llvm-lib", default=str(ROOT / ".local" / "protocol" / "llvm22" / "usr" / "lib"),
                    help="directory with a libLLVM matching the system Mesa (added to LD_LIBRARY_PATH)")
    ap.add_argument("--run-id")
    ap.add_argument("--user", default="pzrcapture")
    ap.add_argument("--password", default="pzrcapture1")
    ap.add_argument("--no-walk", dest="walk", action="store_false", help="do not press movement keys once in game")
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--accept-tos", action="store_true",
                    help="owner opt-in: write the client's terms-of-service-accepted flag into the scratch profile. "
                         "Without it a fresh profile stops at the terms dialog and the auto-join never starts. "
                         "Pass it only if you accept TIS's terms and privacy notice for this install.")
    args = ap.parse_args()
    if args.serve_only:
        args.no_client = True

    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    inst = Path(cfg["install"]["oracle"])
    run_id = args.run_id or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    cap = ROOT / ".local" / "captures" / run_id
    scratch = Path(cfg["scratch"]["runs"]) / f"proto-{run_id}"
    srv, cli = scratch / "server", scratch / "client"
    for d in (cap, srv / "Server", cli / "Lua", cli / "home", cli / "tmp"):
        d.mkdir(parents=True, exist_ok=True)
    check_udp_free(args.server_port)
    if not args.no_proxy:
        check_udp_free(args.proxy_port)

    meta = {"run_id": run_id, "args": vars(args), "started_utc": datetime.now(timezone.utc).isoformat(), "events": []}

    def event(msg):
        t = round(time.time(), 3)
        meta["events"].append({"t": t, "msg": msg})
        print(f"[{run_id}] {msg}", flush=True)

    procs, lock = {}, None
    for sg in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sg, lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))
    try:
        # 1. server
        (srv / "Server" / f"{SERVER_NAME}.ini").write_text(INI.format(port=args.server_port, udp=args.server_port + 1))
        procs["server"] = spawn(["bash", str(inst / "start-server.sh"), f"-cachedir={srv}", "-servername", SERVER_NAME,
                                 "-adminpassword", "pzr-proto", "-nosteam"], cap / "server.log", stdin=True)
        if not wait_for(cap / "server.log", r"\*\*\* SERVER STARTED", 120, procs["server"]):
            raise RuntimeError("server did not start; see " + str(cap / "server.log"))
        event("server started")
        ports = subprocess.run(["ss", "-ulnp"], capture_output=True, text=True).stdout
        (cap / "server_ports.txt").write_text(
            "".join(l + "\n" for l in ports.splitlines() if "java" in l or l.startswith("State")))
        # 2. proxy
        target = args.server_port if args.no_proxy else args.proxy_port
        if not args.no_proxy:
            procs["proxy"] = spawn([sys.executable, str(ROOT / "tools" / "protocol" / "proxy.py"), "--listen",
                                    str(args.proxy_port), "--server", f"127.0.0.1:{args.server_port}", "--out", str(cap)],
                                   cap / "proxy.log")
            if not wait_for(cap / "proxy.log", r"listening", 10, procs["proxy"]):
                raise RuntimeError("proxy did not start")
            event(f"proxy listening on {args.proxy_port}")
        if args.serve_only:
            event("serving; send SIGTERM to stop")
            while True:
                time.sleep(1)
        if args.no_client:
            return 0
        # 3. client lock, then the display route
        lock = ClientLock(args.lock_wait, event)
        size = tuple(int(x) for x in args.screen.split("x")[:2])
        env = {k: v for k, v in os.environ.items()
               if k not in ("DISPLAY", "WAYLAND_DISPLAY", "XDG_SESSION_TYPE", "LIBGL_ALWAYS_SOFTWARE")}
        display_file = cli / "display.txt"
        if args.route == "software":
            env["LD_LIBRARY_PATH"] = args.llvm_lib + (":" + env["LD_LIBRARY_PATH"] if env.get("LD_LIBRARY_PATH") else "")
            env["LIBGL_ALWAYS_SOFTWARE"] = "1"
            procs["xvfb"], env["DISPLAY"] = start_xvfb(env, args.screen, cap / "xvfb.log")
            event(f"route software: Xvfb on {env['DISPLAY']}, Mesa llvmpipe")
        # 4. client mod, config, activation
        for d in ("common/media", "42/media"):
            for sub in ("AnimSets", "actiongroups"):
                (cli / "mods" / "pzr_autojoin" / d / sub).mkdir(parents=True, exist_ok=True)
        shutil.copytree(MOD_SRC, cli / "mods" / "pzr_autojoin" / "42", dirs_exist_ok=True)
        (cli / "mods" / "reset-mods-42_00.txt").write_text("keep default.txt (pzr protocol capture)\n")
        opts = ["version=8", "soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0",
                "jumpScareVolume=0", "voiceVolumePlayers=0", "voiceVolumeMic=0", "voiceEnable=false"]
        if args.accept_tos:
            opts.append("termsOfServiceVersion=1")
        (cli / "options.ini").write_text("\n".join(opts) + "\n")
        (cli / "mods" / "default.txt").write_text("VERSION = 1,\n\nmods\n{\n    mod = pzr_autojoin,\n}\n\nmaps\n{\n}\n")
        (cli / "Lua" / "pzr_autojoin.txt").write_text(
            f"ip=127.0.0.1\nport={target}\nuser={args.user}\npassword={args.password}\n")
        # 5. client
        env["HOME"] = str(cli / "home")
        env["LD_LIBRARY_PATH"] = f"{inst}/natives:{inst}/jre64/lib/amd64" + (
            ":" + env["LD_LIBRARY_PATH"] if env.get("LD_LIBRARY_PATH") else "")
        argv = [str(inst / "jre64/bin/java"), "-cp", "./:./projectzomboid.jar", "-Djava.awt.headless=true",
                "--enable-native-access=ALL-UNNAMED", "--add-exports=java.base/jdk.internal.misc=ALL-UNNAMED",
                "-Xmx3072m", "-XX:+UseZGC", "-Dzomboid.steam=0", "-Dzomboid.znetlog=1", "-Djava.library.path=natives/",
                f"-Duser.home={cli / 'home'}", f"-Djava.io.tmpdir={cli / 'tmp'}", "-Djava.security.egd=file:/dev/urandom",
                "-XX:-OmitStackTraceInFastThrow", "zombie/gameStates/MainScreenState", "-nosteam", f"-cachedir={cli}"]
        env.update(silent_audio_env(cli / "silent-runtime"))
        event("client audio: private runtime dir, no pulse/pipewire route, OpenAL null backend, ALSA null; "
              "volumes 0; voice chat off")
        if args.route == "gpu":
            argv = gamescope_argv(size, display_file, argv)
            event(f"route gpu: headless gamescope at {args.screen}, NVIDIA GL, no window on any desktop")
        procs["client"] = spawn(argv, cap / "client.log", env=env, cwd=inst)
        event("client started")

        def x_env():
            """Environment for xdotool and screenshots on the client's display, or None until it exists."""
            if args.route == "software":
                return env
            return dict(env, DISPLAY=display_file.read_text().strip()) if display_file.exists() else None

        def grab(dest):
            xe = x_env()
            if xe is None:
                return False
            return screenshot(xe, dest) if args.route == "software" else gamescope_window_screenshot(xe, dest)
        audio_seen = set()
        t0 = time.time()
        shots, last_shot, in_game_at, connected_at, last_click, walks = 0, 0, None, None, 0, 0
        loaded_at, started, guide_closed = None, False, False
        log = cap / "client.log"
        while time.time() - t0 < args.timeout:
            time.sleep(0.25)
            if procs["client"].poll() is not None:
                event(f"client exited early ({procs['client'].returncode})")
                break
            for kind, sid, tgt in audio_streams_of(descendants(procs["client"].pid)):
                audio_seen.add((kind, sid))
                kill_group(procs["client"], signal.SIGKILL, 5)
                raise RuntimeError(f"client opened an audio {kind} #{sid} (target {tgt}) on the real sound server; client killed")
            txt = log.read_text(errors="replace") if log.exists() else ""
            if loaded_at is None and re.search(r"game loading took", txt):
                loaded_at = time.time()
                event("client finished loading the world (Click to Start screen)")
            if loaded_at and not started and time.time() - loaded_at > START_CLICK_DELAY and x_env():
                click_at(x_env(), size, SCREEN_CENTRE)
                started = True
                event("clicked to start")
            if started and not guide_closed and time.time() - loaded_at > GUIDE_CLICK_DELAY:
                click_at(x_env(), size, GUIDE_CLOSE)
                guide_closed = True
            if loaded_at and in_game_at is None and time.time() - loaded_at > IN_GAME_DELAY:
                in_game_at = time.time()
                event("in game; holding and walking")
            if connected_at is None and re.search(r"OnConnectionStateChanged Connected", txt):
                connected_at = time.time()
                event("client reports Connected; clicking Next on the new-character screens")
            xe = x_env()
            if xe and connected_at and loaded_at is None and time.time() - last_click > CLICK_EVERY:
                click_at(xe, size, NEXT_BUTTON)
                last_click = time.time()
            if xe and in_game_at and args.walk:
                walk_step(xe, walks)
                walks += 1
            if time.time() - last_shot > 20:
                if grab(cap / f"shot_{shots:02d}.png"):
                    shots += 1
                last_shot = time.time()
            if in_game_at and time.time() - in_game_at > args.hold:
                break
        else:
            event("client timeout")
        if grab(cap / f"shot_{shots:02d}.png"):
            event("final screenshot taken")
        meta["in_game"] = in_game_at is not None
        meta["audio_streams_seen"] = sorted(audio_seen)
        return 0
    except KeyboardInterrupt:
        event("interrupted")
        return 0
    finally:
        for name in ("client", "xvfb"):
            if name in procs:
                kill_group(procs[name])
        if "proxy" in procs:
            kill_group(procs["proxy"], signal.SIGTERM, 10)
        if "server" in procs:
            p = procs["server"]
            try:
                p.stdin.write(b"quit\n"); p.stdin.flush()
                p.wait(60)
            except Exception:
                pass
            kill_group(p)
        for p in CHILDREN:
            kill_group(p, signal.SIGKILL, 2)

        meta["ended_utc"] = datetime.now(timezone.utc).isoformat()
        (cap / "meta.json").write_text(json.dumps(meta, indent=2) + "\n")
        for src, name in ((cli / "Logs", "client_Logs"), (srv / "Logs", "server_Logs")):
            if src.exists():
                shutil.copytree(src, cap / name, dirs_exist_ok=True)
        if not args.keep_scratch:
            shutil.rmtree(scratch, ignore_errors=True)
        if lock is not None:
            lock.release()
        print(f"captures: {cap}")


if __name__ == "__main__":
    sys.exit(main())
