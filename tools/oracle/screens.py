#!/usr/bin/env python3
"""Screenshot oracle: the stock client in a controlled scene, under Xvfb, silenced, in a scratch profile.

Starts the stock no-Steam dedicated server (scratch cachedir, the scene mod, no procedural world content, no zombies or
cars of its own) and the stock client (scratch cachedir and user.home) with two client-side mods: pzr_autojoin (joins the
server) and pzr_screens (presses Next on the character screens, then puts the player, clock and weather in a known state,
asks its server half to place the scene's zombies and floor items, draws the scene's tiles, hides or shows the UI, sets
the zoom, and writes the on-screen position of known squares for every frame it holds). When a scene is ready this runner
grabs the game's frame as a PNG, then tells the mod to go on. Two display routes: --gpu (default) renders on the GPU
inside a headless gamescope compositor (nothing appears on any desktop); --software renders with Mesa llvmpipe on a
private Xvfb. Output, for each scene:

  .local/golden/screens/<run-id>/<scene>.png          screenshot
  .local/golden/screens/<run-id>/<scene>.json         sidecar: scene, resolution, zoom, game time, projection, checks
  .local/golden/screens/<run-id>/meta.json            run: checks, jar hash, events;  also client.log, server.log

A run that fails a check is stored under .local/golden/screens/discarded/<run-id>/ and exits non-zero.
The client lock .local/client.lock (flock) is taken before any client starts; another agent holding it is waited for
(--lock-wait seconds) and then reported. Python 3.11+, standard library only. See tools/oracle/README.md.

  python3 tools/oracle/screens.py --accept-tos                       # the scenes in tools/oracle/screen_scenes/
  python3 tools/oracle/screens.py --accept-tos --scene grass --size 1920x1080
  python3 tools/oracle/screens.py --accept-tos --mode discover       # list the API names the mod can see
  python3 tools/oracle/screens.py --accept-tos --mode scout --scout 10640,9400,0,6

Never touches ~/Zomboid, the real install or Steam, and never the real display or audio server.
"""
import argparse, fcntl, hashlib, importlib.util, json, os, re, shutil, signal, subprocess, sys, tempfile, time, tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MOD_DIR = ROOT / "tools" / "oracle_mod" / "client_mods"
SCENE_DIR = ROOT / "tools" / "oracle" / "screen_scenes"
LOCK_PATH = ROOT / ".local" / "client.lock"
sys.path.insert(0, str(Path(__file__).resolve().parent))
import resource_guard as guard  # noqa: E402  (server slots, memory guard, bounded readers; see its docstring)
SERVER_NAME = "pzr_screens"
SERVER_PASSWORD = "pzr-screens"      # the admin account: the stock server creates it from -adminpassword
CLIENT_USER = "admin"
MODS = ("pzr_autojoin", "pzr_screens")
DEFAULT_SCENES = ("grass", "building", "street")
SERVER_INI = """Mods=pzr_screens
Map=Muldraugh, KY
Open=true
UPnP=false
PauseEmpty=false
DoLuaChecksum=false
SafetySystem=false
PVP=false
SleepAllowed=false
SleepNeeded=false
AnnounceDeath=false
DefaultPort={port}
UDPPort={udp}
"""
# No procedural world content (stories, cars, foraging, attachments), a fixed seed: the squares hold what the map files place.
SERVER_ARGS = ["-no-worldgen", "-no-foraging", "-no-attachment", "-seed=pzr"]
# Sandbox values that keep the world empty (no cars; the population multipliers are 0 so no zombie of the game's own
# stands in a scene) while the zombie limit stays normal, so the scene can still place its own.
SANDBOX = """SandboxVars = {
    CarSpawnRate = 1,
    ZombieConfig = {
        PopulationMultiplier = 0.0,
        PopulationStartMultiplier = 0.0,
        PopulationPeakMultiplier = 0.0,
        RespawnMultiplier = 0.0,
    },
}
"""
CLICK_EVERY_S = 3              # the loading screen waits for a click ("Click to Start"); sent until the mod sees the world
PROGRESS_SHOT_S = 40           # until the client is in the world, a diagnostic screenshot this often
POSITION_TOLERANCE = 1.5       # squares: player must be this close to the scene position
HOUR_TOLERANCE = 0.05          # game hours
FREE_CLOCK_MAX_HOURS = 12.0    # a free-running scene may end this many game hours after its start
ALPHA_HIDDEN = 0.02            # a hidden player must be at least this transparent
ZOOM_TOLERANCE = 0.011
DARK_MIN_STDDEV = 0.0005     # scenes with `dark: true` (night, unlit rooms)
MIN_STDDEV = 0.02              # a screenshot flatter than this is blank
# --dwell: the warm-up that gives every scene a frame without never-seen black squares (README, "Dwell warm-up")
DWELL_ZOOM = 2.5               # the dwell is at the largest zoom factor of the zoom list: the whole window lights up and stays lit after the zoom returns
DWELL_MAX_FRAMES = 1800        # time limit of one dwell (30 s of frames at 60 per second)
DWELL_PLATEAU_FRAMES = 180     # the dwell ends when the black share of the frame has not fallen by 0.002 for this many frames
DWELL_MIN_SETTLE_FRAMES = 420  # the zoom comes back from 2.5 to the scene's zoom in steps while the scene settles
ERROR_LOG = [re.compile(p) for p in (r"attempt to (index|call|perform|compare|concatenate)", r"LuaException",
                                     r"Exception in thread", r"OutOfMemoryError", r"required mod .* not found")]


def load_capture():
    """The protocol capture launcher owns the audio silencing; reuse it so there is one copy."""
    spec = importlib.util.spec_from_file_location("pzr_capture", ROOT / "tools" / "protocol" / "capture.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


cap = load_capture()


def load_lua_errors():
    """The log and screenshot checks for Lua errors of our own mods (lua_errors.py beside this file)."""
    spec = importlib.util.spec_from_file_location("pzr_lua_errors", Path(__file__).resolve().parent / "lua_errors.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


lua_errors = load_lua_errors()


class Lock:
    """Exclusive flock on .local/client.lock: one stock client at a time on this machine."""

    def __init__(self, wait_s, say):
        LOCK_PATH.parent.mkdir(parents=True, exist_ok=True)
        self.fd = os.open(LOCK_PATH, os.O_RDWR | os.O_CREAT, 0o644)
        deadline = time.time() + wait_s
        announced = 0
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
                time.sleep(float(os.environ.get("PZR_CLIENT_LOCK_POLL_S", "2")))
        os.ftruncate(self.fd, 0)
        os.pwrite(self.fd, f"screens.py pid {os.getpid()} since {datetime.now(timezone.utc).isoformat()}\n".encode(), 0)

    def release(self):
        os.ftruncate(self.fd, 0)
        fcntl.flock(self.fd, fcntl.LOCK_UN)
        os.close(self.fd)


def foreign_clients():
    """Process ids of stock game clients that are not ours (a client holds the main class on its command line)."""
    found = []
    for p in Path("/proc").iterdir():
        if not p.name.isdigit() or int(p.name) == os.getpid():
            continue
        try:
            cmd = (p / "cmdline").read_bytes().replace(b"\0", b" ").decode(errors="replace")
        except OSError:
            continue
        if "zombie/gameStates/MainScreenState" in cmd and "java" in cmd:
            found.append(int(p.name))
    return found


def wait_for_foreign_clients(wait_s, say):
    """Clients started by someone who does not use the lock are noted; only --wait-foreign waits for them."""
    foreign = foreign_clients()
    if not foreign:
        return
    say(f"note: other game clients are running without the lock (pids {foreign}); separate ports, displays and scratch dirs")
    if wait_s <= 0:
        return
    deadline = time.time() + wait_s
    while foreign_clients():
        if time.time() >= deadline:
            raise RuntimeError(f"another game client is running without the lock (pids {foreign_clients()}); waited {wait_s} s")
        time.sleep(3)


def processes_using(*paths):
    """Process ids whose command line or environment mentions one of the run's private directories."""
    found = []
    needles = [str(p).encode() for p in paths]
    for p in Path("/proc").iterdir():
        if not p.name.isdigit() or int(p.name) == os.getpid():
            continue
        try:
            blob = (p / "cmdline").read_bytes() + (p / "environ").read_bytes()
        except OSError:
            continue
        if any(n in blob for n in needles):
            found.append(int(p.name))
    return found


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def load_scenes(names, size):
    scenes = []
    for n in names:
        path = SCENE_DIR / f"{n}.json"
        if not path.exists():
            raise SystemExit(f"no scene {n}: {path}")
        s = json.loads(path.read_text())
        s.setdefault("name", n)
        s.setdefault("z", 0)
        s.setdefault("zoom", 1.0)
        s.setdefault("hour", 12.0)
        s.setdefault("weather", "clear")
        s.setdefault("ui", False)
        s.setdefault("player", "hidden")
        s.setdefault("objects", [])
        s.setdefault("probes", [])
        s.setdefault("settle_frames", 300)
        s.setdefault("facing", "S")
        s.setdefault("ox", 0.5)
        s.setdefault("oy", 0.5)
        s.setdefault("phases", [])
        s.setdefault("debug_options", {})
        s["resolution"] = size
        scenes.append(s)
    return scenes


def apply_dwell(scenes):
    """--dwell: every scene that has no warm key gets the default dwell, and its look_around turn is dropped (the dwell turns the player itself)."""
    for s in scenes:
        s.setdefault("warm", {"zoom": DWELL_ZOOM, "max_frames": DWELL_MAX_FRAMES, "loop": 0, "plateau_frames": DWELL_PLATEAU_FRAMES})
        s.pop("look_around", None)
        s["settle_frames"] = max(s["settle_frames"], DWELL_MIN_SETTLE_FRAMES)


def scout_scenes(specs, size):
    """Scenes that only visit a place and list its tiles (no screenshot): used to choose where to shoot."""
    out = []
    for i, spec in enumerate(specs):
        x, y, z, r = (int(v) for v in spec.split(","))
        out.append({"name": f"scout{i}", "x": x, "y": y, "z": z, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False,
                    "player": "hidden", "facing": "S", "objects": [], "probes": [], "settle_frames": 240, "radius": r, "resolution": size})
    return out


def scenes_file(scenes, mode, discover):
    lines = [f"mode|{mode}", f"discover|{1 if discover else 0}"]
    for s in scenes:
        lines.append("|".join(["scene", s["name"], str(s["x"]), str(s["y"]), str(s["z"]), str(s["zoom"]), str(s["hour"]),
                               "1" if s["ui"] else "0", s["weather"], s["player"], str(s["settle_frames"]), "6000", s["facing"]]))
        for o in s["objects"]:
            lines.append("|".join(["obj", o["kind"], str(o["x"]), str(o["y"]), str(o.get("z", s["z"])), o.get("arg", "")]))
        for pr in s["probes"]:
            lines.append("|".join(["probe", pr["label"], str(pr["x"]), str(pr["y"]), str(pr.get("z", s["z"]))]))
        lines.append(f"opt|ox|{s.get('ox', 0.5)}")
        lines.append(f"opt|oy|{s.get('oy', 0.5)}")
        if s.get("season_table"):
            lines.append(f"opt|seasons|{s['season_table']}")
        if s.get("look_around"):
            lines.append(f"opt|look|{s['look_around']}")
        if s.get("warm"):
            w = s["warm"]
            lines.append(f"opt|warm|{w.get('zoom', '')}|{w.get('max_frames', 3600)}|{w.get('loop', 0)}|{w.get('plateau_frames', 600)}")
        if s.get("objinfo"):
            lines.append("opt|objinfo|1")
        for name, value in s.get("stats", {}).items():
            lines.append(f"opt|stat|{name}|{value}")
        for name in s.get("traits", []):
            lines.append(f"opt|trait|{name}")
        for name, value in s.get("dress", {}).items():       # the description of the character (female, hair, haircolor, beard, skin, bodyhair), set once per scene
            lines.append(f"opt|dress|{name}|{value}")
        for item_type in s.get("worn", []):                  # the starting worn list, in order
            lines.append(f"opt|worn|{item_type}")
        if s.get("phase_settle"):
            lines.append(f"opt|psettle|{s['phase_settle']}")
        if s.get("trace"):
            lines.append(f"opt|trace|{s['trace']}")
            if s.get("trace_box"):
                lines.append(f"opt|tbox|{s['trace_box']['radius']}|{s['trace_box'].get('z', s['z'])}")
            for q in s.get("trace_squares", []):
                lines.append(f"opt|tsq|{q[0]}|{q[1]}|{q[2]}")
        if s.get("clock"):
            lines.append(f"opt|clock|{s['clock']}")
        if s.get("server_sight"):
            lines.append("opt|srvsight|1")
        if s.get("wiggle"):
            lines.append(f"opt|wiggle|{s['wiggle'].get('dx', -1)}|{s['wiggle'].get('dy', 0)}")
        if "vis" in s:
            v = s["vis"]
            lines.append(f"opt|vis|{v['radius']}|{v.get('zmin', s['z'])}|{v.get('zmax', s['z'])}|{1 if v.get('verts') else 0}")
        for name, value in s.get("debug_options", {}).items():
            lines.append(f"opt|dbg|{name}|{1 if value else 0}")
        for name, value in s.get("climate", {}).items():
            lines.append(f"opt|clim|{name}|{value}")
        for name, cols in s.get("climate_colours", {}).items():
            if cols == "off":
                lines.append(f"opt|climcol|{name}|off")
            else:
                ext, inn = list(cols["ext"]), list(cols["int"])
                if "alpha" in cols:      # (exterior alpha, interior alpha)
                    ext, inn = ext[:3] + [cols["alpha"][0]], inn[:3] + [cols["alpha"][1]]
                lines.append("|".join(["opt", "climcol", name] + [str(v) for v in ext + inn]))
        for ph in s.get("phases", []):
            lines.append("|".join(["phase", ph["name"]] + [str(ph.get(k, "")) for k in ("zoom", "ox", "oy", "player", "px", "py")]))
            for w in ph.get("watch", []):
                lines.append("|".join(["pwatch", str(w["x"]), str(w["y"]), str(w.get("z", s["z"]))]))
            for name, value in ph.get("climate", {}).items():
                lines.append(f"pclim|{name}|{value}")
            for name, value in ph.get("bool", {}).items():             # a climate boolean for this phase and the ones after it (BOOL_IS_SNOW)
                lines.append(f"pbool|{name}|{1 if value else 0}")
            if "snow" in ph:                                          # the snow cover target of the ground, 0 to 100 (-1 gives it back)
                lines.append(f"psnow|{ph['snow']}")
            for name, value in ph.get("puddles", {}).items():         # puddle values (FLOAT_WETGROUND, FLOAT_PUDDLESSIZE, FLOAT_MUDDYPUDDLES), "off" gives one back
                lines.append(f"ppud|{name}|{value}")
            for name, cols in ph.get("climate_colours", {}).items():     # a colour for this phase and the ones after it: ext, int, alpha (exterior, interior)
                ea, ia = cols.get("alpha", (1.0, 1.0))
                lines.append("|".join(["pcolour", name] + [str(v) for v in list(cols["ext"]) + [ea] + list(cols["int"]) + [ia]]))
            for arg in ph.get("takeoff", []):                         # take off the worn item of this type, full type or body location through the shipped action
                lines.append(f"pact|takeoff|0|0|0|{arg}")
            for arg in ph.get("wear", []):                            # wear a new item of this type through the shipped action
                lines.append(f"pact|wear|0|0|0|{arg}")
            for a in ph.get("acts", []):
                lines.append("|".join(["pact", a["kind"], str(a.get("x", 0)), str(a.get("y", 0)), str(a.get("z", s["z"])), str(a.get("arg", ""))]))
            for l in ph.get("lamps", []):
                lines.append("|".join(["plamp", str(l["x"]), str(l["y"]), str(l.get("z", s["z"])), str(l["r"]), str(l["g"]), str(l["b"]), str(l["radius"])]))
            for t in ph.get("tiles", []):
                lines.append("|".join(["ptile", str(t["x"]), str(t["y"]), str(t.get("z", s["z"])), t["sprite"]]))
        if "radius" in s:
            lines.append(f"scout|{s['radius']}")
    return "\n".join(lines) + "\n"


def png_size(path):
    r = subprocess.run(["identify", "-format", "%w %h", str(path)], capture_output=True, text=True)
    w, h = r.stdout.split()
    return int(w), int(h)


def png_stddev(path):
    r = subprocess.run(["identify", "-format", "%[fx:standard_deviation]", str(path)], capture_output=True, text=True)
    return float(r.stdout)


class JsonTail:
    """Reads new complete lines of the mod's output file."""

    def __init__(self, path):
        self.path, self.pos, self.rows = path, 0, []

    def poll(self):
        if not self.path.exists():
            return []
        with open(self.path, "rb") as f:
            f.seek(self.pos)
            data = f.read()
        end = data.rfind(b"\n")
        if end < 0:
            return []
        self.pos += end + 1
        new = []
        for line in data[:end].decode(errors="replace").splitlines():
            try:
                new.append(json.loads(line))
            except json.JSONDecodeError:
                new.append({"kind": "garbled", "text": line[:200]})
        self.rows += new
        return new


def size_arg(text):
    m = re.fullmatch(r"(\d{3,4})x(\d{3,4})", text)
    if not m:
        raise argparse.ArgumentTypeError("size must look like 1280x720")
    return text


def parse_args():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scene", action="append", help=f"scene name (file in {SCENE_DIR.relative_to(ROOT)}); repeatable")
    ap.add_argument("--size", default="1280x720", type=size_arg, help="game window size WxH (default 1280x720)")
    ap.add_argument("--debug", action="store_true",
                    help="start the client with the game's -debug switch (needed for debug options such as FBORenderChunk.NoLighting; "
                         "scenes that list debug options switch it on by themselves)")
    ap.add_argument("--mode", default="run", choices=("run", "scout"))
    ap.add_argument("--discover", action="store_true", help="also list the API names the mod can see (pzr_screens_api.txt)")
    ap.add_argument("--scout", action="append", help="x,y,z,radius: list the tiles there (implies --mode scout)")
    ap.add_argument("--texture-names", help="file of texture names, one per line: the client mod calls the game's texture lookup for each and writes the answers "
                    "(mod_output.jsonl lines of kind textures)")
    ap.add_argument("--dwell", action="store_true",
                    help="warm up every scene first: the hidden player dwells at the scene position with the camera zoomed out to 2.5 until the black "
                         "share of the frame stops falling (so no square is black from never having been in view); a scene's own `warm` key wins")
    ap.add_argument("--hold-s", type=float, default=2.0, help="seconds the scene stays still before the screenshot")
    ap.add_argument("--port", type=int, default=18261, help="server UDP port (the capture runner uses 16261)")
    ap.add_argument("--timeout", type=int, default=1500, help="whole-run limit in seconds")
    ap.add_argument("--lock-wait", type=int, default=1800)
    ap.add_argument("--wait-foreign", type=int, default=0, metavar="S",
                    help="also wait up to S seconds for game clients that do not use the lock (default: only note them)")
    ap.add_argument("--run-id")
    ap.add_argument("--sandbox", action="append", default=[], metavar="KEY=VALUE",
                    help="extra sandbox variable of the scratch server (for example StartMonth=1, ErosionDays=-1); repeatable")
    ap.add_argument("--seed", default="pzr", help="world seed of the scratch server (default pzr)")
    route = ap.add_mutually_exclusive_group()
    route.add_argument("--gpu", dest="route", action="store_const", const="gpu",
                       help="default: the client renders on the GPU inside a headless gamescope compositor (nothing on the desktop)")
    route.add_argument("--software", dest="route", action="store_const", const="software",
                       help="the client renders in software GL (Mesa llvmpipe) on a private Xvfb; slow")
    ap.set_defaults(route="gpu")
    ap.add_argument("--llvm-lib", default=str(ROOT / ".local" / "protocol" / "llvm22" / "usr" / "lib"))
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--accept-tos", action="store_true",
                    help="owner-approved opt-in: write the terms-of-service-accepted flag into the scratch profile")
    return ap.parse_args()


def sandbox_text(extra):
    """The scratch server's sandbox file: the empty-world defaults plus the KEY=VALUE pairs of --sandbox."""
    lines = "".join(f"    {k.strip()} = {v.strip()},\n" for k, v in (e.split("=", 1) for e in extra))
    return SANDBOX.replace("SandboxVars = {\n", "SandboxVars = {\n" + lines, 1)


def prepare_server(srv, args, port):
    (srv / "Server").mkdir(parents=True, exist_ok=True)
    (srv / "Server" / f"{SERVER_NAME}.ini").write_text(SERVER_INI.format(port=port, udp=port + 1))
    (srv / "Server" / f"{SERVER_NAME}_SandboxVars.lua").write_text(sandbox_text(args.sandbox))
    install_mod(srv / "mods", "pzr_screens")


def install_mod(mods_dir, mod_id):
    for d in ("common/media", "42/media"):
        for sub in ("AnimSets", "actiongroups"):
            (mods_dir / mod_id / d / sub).mkdir(parents=True, exist_ok=True)
    shutil.copytree(MOD_DIR / mod_id, mods_dir / mod_id / "42", dirs_exist_ok=True)


def prepare_client(cli, args, port, scenes):
    for d in ("Lua", "home", "tmp"):
        (cli / d).mkdir(parents=True, exist_ok=True)
    for m in MODS:
        install_mod(cli / "mods", m)
    (cli / "mods" / "reset-mods-42_00.txt").write_text("keep default.txt (pzr screenshot oracle)\n")
    width, height = args.size.split("x")
    opts = ["version=8", "soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0", "jumpScareVolume=0",
            "voiceVolumePlayers=0", "voiceVolumeMic=0", "voiceEnable=false", "zoomLevels2x=25;50;75;125;150;175;200;250", f"width={width}", f"height={height}",
            "fullScreen=false", "showSurvivalGuide=false"]
    if args.accept_tos:
        opts.append("termsOfServiceVersion=1")
    (cli / "options.ini").write_text("\n".join(opts) + "\n")
    mods = "".join(f"    mod = {m},\n" for m in MODS)
    (cli / "mods" / "default.txt").write_text("VERSION = 1,\n\nmods\n{\n" + mods + "}\n\nmaps\n{\n}\n")
    (cli / "Lua" / "pzr_autojoin.txt").write_text(f"ip=127.0.0.1\nport={port}\nuser={CLIENT_USER}\npassword={SERVER_PASSWORD}\n")
    (cli / "Lua" / "pzr_screens_scenes.txt").write_text(scenes_file(scenes, args.mode, args.discover))
    if getattr(args, "texture_names", None):
        (cli / "Lua" / "pzr_screens_textures.txt").write_text(Path(args.texture_names).read_text())


def client_argv(inst, cli, debug=False):
    return [str(inst / "jre64/bin/java"), "-cp", "./:./projectzomboid.jar", "-Djava.awt.headless=true",
            "--enable-native-access=ALL-UNNAMED", "--add-exports=java.base/jdk.internal.misc=ALL-UNNAMED",
            "-Xmx3072m", "-XX:+UseZGC", "-Dzomboid.steam=0", "-Dzomboid.znetlog=1", "-Djava.library.path=natives/",
            f"-Duser.home={cli / 'home'}", f"-Djava.io.tmpdir={cli / 'tmp'}", "-Djava.security.egd=file:/dev/urandom",
            "-XX:-OmitStackTraceInFastThrow", "zombie/gameStates/MainScreenState", "-nosteam", f"-cachedir={cli}"] + (["-debug"] if debug else [])


def start_xvfb(env, size, log_path):
    rfd, wfd = os.pipe()
    xlog = open(log_path, "wb")
    xp = subprocess.Popen(["Xvfb", "-displayfd", str(wfd), "-screen", "0", size + "x24", "+extension", "GLX", "-nolisten", "tcp"],
                          env=env, stdout=xlog, stderr=subprocess.STDOUT, pass_fds=(wfd,), start_new_session=True)
    cap.CHILDREN.append(xp)
    os.close(wfd)
    display = os.read(rfd, 32).decode().strip()
    os.close(rfd)
    return xp, ":" + display


GAMESCOPE_DISPLAY_SCRIPT = 'echo "$DISPLAY" > "$0"; exec "$@"'   # tell the runner which X display gamescope made


def gamescope_argv(size, display_file, inner, refresh=0):
    """`refresh` (Hz) sets the compositor's vblank timer, which paces the client's swap; 0 leaves the compositor's default (60)."""
    width, height = size.split("x")
    rate = ["-r", str(refresh)] if refresh else []
    return ["gamescope", "--backend", "headless", "-W", width, "-H", height, *rate, "--", "sh", "-c", GAMESCOPE_DISPLAY_SCRIPT,
            str(display_file), *inner]


def launch_client(args, inst, cli, out_dir, procs, event):
    """Starts the client on the chosen route and returns (private audio directory, function grabbing a screenshot to a path)."""
    env = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY", "XDG_SESSION_TYPE", "LIBGL_ALWAYS_SOFTWARE")}
    env["HOME"] = str(cli / "home")
    env["LD_LIBRARY_PATH"] = f"{inst}/natives:{inst}/jre64/lib/amd64" + (":" + env["LD_LIBRARY_PATH"] if env.get("LD_LIBRARY_PATH") else "")
    audio_dir = Path(tempfile.mkdtemp(prefix="pzr-au-", dir="/tmp"))
    env.update(cap.silent_audio_env(audio_dir))
    event("client audio: private runtime dir, no pulse/pipewire route, OpenAL null backend, ALSA null; voice chat off")
    argv = client_argv(inst, cli, args.use_debug)
    argv = list(getattr(args, "client_prefix", [])) + argv       # `env LD_PRELOAD=...` of the audio trace (ui_oracle.py --audio-trace)
    if args.route == "software":
        env["LD_LIBRARY_PATH"] = args.llvm_lib + ":" + env["LD_LIBRARY_PATH"]
        env["LIBGL_ALWAYS_SOFTWARE"] = "1"
        procs["xvfb"], display = start_xvfb(env, args.size, out_dir / "xvfb.log")
        env["DISPLAY"] = display
        event(f"route software: Xvfb on {display} at {args.size}, Mesa llvmpipe")
        grab = lambda dest: cap.screenshot(env, dest)
        click = lambda: press_mouse(env)
    else:
        display_file = cli / "display.txt"
        argv = gamescope_argv(args.size, display_file, argv, getattr(args, "refresh", 0))
        event(f"route gpu: headless gamescope at {args.size}, NVIDIA GL, no window on any desktop")

        def display_env():
            return dict(env, DISPLAY=display_file.read_text().strip()) if display_file.exists() else None

        def grab(dest):
            """gamescope's X root stays black; the game's own window shows the frame."""
            genv = display_env()
            found = genv and subprocess.run(["xdotool", "search", "--name", "Zomboid"], env=genv, capture_output=True, text=True).stdout.split()
            if not found:
                return False
            r = subprocess.run(["import", "-window", found[-1], "png:" + str(dest)], env=genv, capture_output=True, timeout=30)
            return r.returncode == 0

        def click():
            genv = display_env()
            if genv:
                press_mouse(genv)
    procs["client"] = cap.spawn(argv, out_dir / "client.log", env=env, cwd=inst)
    event("client started")
    return audio_dir, grab, click


def press_mouse(env):
    """A click the game accepts: it ignores a click whose press and release arrive together."""
    for step in (["mousemove", "600", "300"], ["mousedown", "1"], ["mouseup", "1"]):
        subprocess.run(["xdotool", *step], env=env, capture_output=True, timeout=15)
        time.sleep(0.3)


def take_screenshot(grab, dest):
    """Screenshot of the game's frame, with the wall-clock span of the grab (ms)."""
    t0 = int(time.time() * 1000)
    ok = grab(dest)
    return ok, t0, int(time.time() * 1000)


def shot_name(scene, ready):
    """A scene with phases gives one screenshot per phase, named scene__phase; a plain scene is just its name."""
    if ready.get("phase_count", 1) > 1:
        return f"{scene}__{ready.get('phase_name') or ready.get('phase', 1)}"
    return scene


def ack_token(scene, ready):
    """What the runner writes to tell the mod it is done with this phase (the scene name itself ends the scene)."""
    if ready.get("phase", 1) < ready.get("phase_count", 1):
        return f"{scene}@{ready['phase']}"
    return scene


def frames_between(rows, scene, t0, t1, phase=1):
    """Per-frame projection lines the mod wrote while the screenshot was taken."""
    return [r for r in rows if r.get("kind") == "frame" and r.get("scene") == scene and r.get("phase", 1) == phase
            and t0 - 200 <= int(r["ms"]) <= t1 + 200]


def projection_fit(points):
    """Screen position of a square as a linear function of its coordinates: pixel = a * x + b * y + c, for both axes.

    Solved from three squares next to each other, then checked on every probed square; the residual is the largest
    error in pixels. exact_x and exact_y are the numbers a renderer has to reproduce."""
    at = {(p[1], p[2]): p for p in points if p[0].startswith("grid:") and p[6] != -1}
    if not at:
        return None
    x0, y0 = min(at)
    origin, right, down = at.get((x0, y0)), at.get((x0 + 1, y0)), at.get((x0, y0 + 1))
    if not (origin and right and down):
        return None
    fit = {}
    for axis, col in (("x", 6), ("y", 7)):
        a, b = right[col] - origin[col], down[col] - origin[col]
        c = origin[col] - a * x0 - b * y0
        fit[axis] = {"per_square_x": a, "per_square_y": b, "offset": c}
    resid = max(abs(p[col] - (fit[axis]["per_square_x"] * p[1] + fit[axis]["per_square_y"] * p[2] + fit[axis]["offset"]))
                for p in at.values() for axis, col in (("x", 6), ("y", 7)))
    fit["max_residual_px"] = resid
    return fit


FREE_CLOCK_FIELDS = ("erosion", "hour", "daylight", "night", "globalLight", "ambient", "desaturation", "temperature", "fog", "cloud", "precipitation", "wind")


def projection_summary(frames, free_clock=False):
    """The projection is one table when every frame in the window agrees; otherwise the run is invalid.

    With a free-running clock (scene key `clock: free`) the time and climate numbers of the camera line move by themselves, so they are left
    out of the comparison; the geometry (offsets, zoom, window, player place, every projected point) must still be identical."""
    if not frames:
        return None, False
    def cam_key(cam):
        return {k: v for k, v in cam.items() if not (free_clock and k in FREE_CLOCK_FIELDS)}
    keyed = {json.dumps([cam_key(f["cam"]), f["pts"]], sort_keys=True) for f in frames}
    last = frames[-1]
    zoom = last["cam"]["zoom"] or 1
    points = [p + [round(p[6] / zoom, 2), round(p[7] / zoom, 2)] for p in last["pts"]]
    return {"frames_in_window": len(frames), "stable": len(keyed) == 1, "camera": last["cam"], "points": points,
            "fit": projection_fit(last["pts"]),
            "point_fields": ["label", "x", "y", "z", "iso_x", "iso_y", "exact_x", "exact_y", "pixel_x", "pixel_y"],
            "pixel_note": "pixel = exact / zoom: the north corner of the square's floor diamond in screenshot pixels; "
                          "the square's centre is 32 / zoom pixels lower"}, len(keyed) == 1


def check(results, name, ok, detail):
    results.append({"check": name, "ok": bool(ok), "detail": detail})
    return ok


def sidecar_checks(scene, ready, proj, stable, shot, size, frames):
    r = []
    w, h = map(int, size.split("x"))
    iw, ih = png_size(shot)
    check(r, "png_size", (iw, ih) == (w, h), f"{iw}x{ih} wanted {w}x{h}")
    sd = png_stddev(shot)
    floor = DARK_MIN_STDDEV if scene.get("dark") else MIN_STDDEV     # a night scene is dark on purpose; the floor is still above a blank frame's 0
    if scene.get("black_ok"):      # a scene about the darkness itself (the cone, not the picture): a black frame is the expected picture
        floor = -1.0
    check(r, "png_not_blank", sd > floor, f"stddev {sd:.4f} (floor {floor})")
    check(r, "no_error_box", not lua_errors.error_box_in_png(shot, (iw, ih)), "the red ERROR box of the game's error counter is not in the bottom-right corner")
    cam = proj["camera"] if proj else {}
    fit = proj and proj.get("fit")
    check(r, "projection_is_linear", fit and fit["max_residual_px"] < 0.5, f"fit {fit}")
    check(r, "frames_logged_during_grab", bool(frames), f"{len(frames)} frames")
    check(r, "camera_still", stable, "all logged frames in the grab window have the same camera and projection")
    check(r, "player_at_scene", cam and abs(cam["px"] - scene["x"] - 0.5) <= POSITION_TOLERANCE
          and abs(cam["py"] - scene["y"] - 0.5) <= POSITION_TOLERANCE and int(cam["pz"]) == scene["z"],
          f"player {cam.get('px')},{cam.get('py')},{cam.get('pz')} scene {scene['x']},{scene['y']},{scene['z']}")
    if scene["player"] == "hidden":
        check(r, "player_hidden", cam and cam.get("playerAlpha", 1) <= ALPHA_HIDDEN, f"player alpha {cam.get('playerAlpha')}")
    if scene.get("clock") in ("free", "sync"):
        # the clock runs by itself from the scene's hour: it must not be before it, and a scene that settles for N frames at the longest game day of the run moves it
        # forward by at most half a day
        ahead = (cam["hour"] - scene["hour"]) % 24 if cam else -1
        check(r, "hour_runs_forward_from_start", cam and (ahead <= FREE_CLOCK_MAX_HOURS or ahead >= 24 - HOUR_TOLERANCE), f"{cam.get('hour')} from {scene['hour']}")
    else:
        check(r, "hour_matches", cam and abs(cam["hour"] - scene["hour"]) <= HOUR_TOLERANCE, f"{cam.get('hour')} vs {scene['hour']}")
    check(r, "zoom_matches", cam and abs(cam["zoom"] - scene["zoom"]) <= ZOOM_TOLERANCE, f"{cam.get('zoom')} vs {scene['zoom']}")
    check(r, "resolution_matches", cam and (cam["screenW"], cam["screenH"]) == (w, h), f"{cam.get('screenW')}x{cam.get('screenH')}")
    wanted = len(scene["objects"])
    server_wanted = len([o for o in scene["objects"] if o["kind"] != "tile"])
    check(r, "objects_placed", ready and ready.get("server", {}).get("placed") == server_wanted,
          f"server {ready and ready.get('server')} wanted {server_wanted} (tiles are drawn by the client)")
    last = frames[-1] if frames else {}
    check(r, "objects_seen_by_client", last.get("objs_found") == wanted, f"client found {last.get('objs_found')} of {wanted}: {last.get('objs_present')}")
    phases = scene.get("phases") or []
    if ready and phases and 0 < ready.get("phase", 1) <= len(phases):
        asked = len(phases[ready.get("phase", 1) - 1].get("tiles", []))
        check(r, "phase_tiles_placed", ready.get("phase_tiles") == asked, f"client placed {ready.get('phase_tiles')} of {asked} tiles of the phase")
    zombies = len([o for o in scene["objects"] if o["kind"] == "zombie"])
    check(r, "no_other_zombies", last.get("zombies") == zombies, f"client sees {last.get('zombies')} zombies, scene has {zombies}")
    return r


def visibility_rows(rows, scene, phase):
    return [r for r in rows if r.get("kind") == "vis" and r.get("scene") == scene and r.get("phase", 1) == phase]


def finish_scene(scene, rows, ready, shot, span, out_dir, args, meta):
    t0, t1 = span
    phase = ready.get("phase", 1) if ready else 1
    if scene.get("phases"):
        own = {k: v for k, v in scene["phases"][phase - 1].items() if k in ("zoom", "player")}
        ph = scene["phases"][phase - 1]
        if "px" in ph:
            own["x"] = ph["px"]
        if "py" in ph:
            own["y"] = ph["py"]
        scene = dict(scene, **own)
    frames = frames_between(rows, scene["name"], t0, t1, phase)
    proj, stable = projection_summary(frames, scene.get('clock') in ('free', 'sync'))
    checks = sidecar_checks(scene, ready, proj, stable, shot, args.size, frames)
    vis = visibility_rows(rows, scene["name"], phase)
    warm = [r for r in rows if r.get("kind") == "warm" and r.get("scene") == scene["name"]]
    sidecar = {"warm": warm[-1] if warm else None, "scene": scene, "phase": ready and {k: ready.get(k) for k in ("phase", "phase_name", "phase_count", "phase_tiles", "worn")},
               "visibility": vis[-1] if vis else None, "resolution": args.size, "screenshot": shot.name, "debug_options_active": bool(args.use_debug), "screenshot_sha256": sha256(shot),
               "game_time": {"hour": proj["camera"]["hour"], "start_month": 7, "start_day": 9} if proj else None,
               "zoom": proj["camera"]["zoom"] if proj else None, "zombies_in_world": frames[-1]["zombies"] if frames else None, "strays_removed": frames[-1].get("strays_removed") if frames else None,
               "grab_ms": [t0, t1], "projection": proj, "server_report": ready.get("server") if ready else None,
               "checks": checks, "run_id": meta["run_id"], "jar_sha256": meta["jar_sha256"]}
    (out_dir / f"{shot.stem}.json").write_text(json.dumps(sidecar, indent=1) + "\n")
    return checks


def watch_audio(client_proc, audio_seen):
    for kind, sid, tgt in cap.audio_streams_of(cap.descendants(client_proc.pid)):
        audio_seen.add((kind, sid))
        cap.kill_group(client_proc, signal.SIGKILL, 5)
        raise RuntimeError(f"client opened an audio {kind} #{sid} (target {tgt}) on the real sound server; client killed")


def black_share(png):
    """Share of pixels of the frame whose three channels are all at most 2 of 255 (what the stock draws for a never-seen square)."""
    r = subprocess.run(["convert", str(png), "-channel", "RGB", "-separate", "-evaluate-sequence", "max", "-threshold", "1%",
                        "-negate", "-format", "%[fx:mean]", "info:"], capture_output=True, text=True)
    return float(r.stdout.strip())


def answer_warm_probe(row, grab, out_dir, ack, event):
    """The warm-up of a scene asks how black the frame is (scene key warm); the answer decides when the dwell ends."""
    probe = out_dir / f"warm_probe_{row['scene']}.png"
    ok = grab(probe)
    share = black_share(probe) if ok and probe.exists() else -1.0
    with open(ack, "a") as f:
        f.write(f"warm|{row['scene']}|{row['n']}|{share:.5f}\n")
    event(f"warm probe {row['scene']} #{row['n']}: black {share:.4f}")


def drive_client(args, scenes, grab_and_click, cli, out_dir, event, client_proc, run_meta):
    """Follows the mod's output, screenshots each ready scene, acknowledges it, until the mod says it is done."""
    grab, click = grab_and_click
    client_log = out_dir / "client.log"
    last_click = 0
    tail = JsonTail(cli / "Lua" / "pzr_screens_out.txt")
    ack = cli / "Lua" / "pzr_screens_ack.txt"
    audio_seen = set()
    shots, pending_ready, errors = {}, {}, []
    t_start, ended, last_progress, progress = time.time(), False, time.time(), 0
    while time.time() - t_start < args.timeout and not ended:
        time.sleep(0.2)
        if client_proc.poll() is not None:
            event(f"client exited early ({client_proc.returncode})")
            break
        watch_audio(client_proc, audio_seen)
        in_world = any(r.get("kind") == "world" for r in tail.rows)
        if not in_world and time.time() - last_click > CLICK_EVERY_S and "game loading took" in client_log.read_text(errors="replace"):
            last_click = time.time()
            click()
        if time.time() - last_progress > PROGRESS_SHOT_S and not any(r.get("kind") == "world" for r in tail.rows):
            last_progress = time.time()
            progress += 1
            grab(out_dir / f"progress_{progress:02d}.png")
        for row in tail.poll():
            kind = row.get("kind")
            if kind == "world":
                event(f"client in world, player at {row['player']}")
            elif kind == "ready":
                pending_ready[shot_name(row["scene"], row)] = (row, time.time())
                event(f"scene {shot_name(row['scene'], row)} ready")
            elif kind == "warm_probe":
                answer_warm_probe(row, grab, out_dir, ack, event)
            elif kind == "error":
                errors.append(row)
                event(f"mod error: {row}")
                ended = True
            elif kind == "end":
                ended = True
        for name, (row, t_ready) in list(pending_ready.items()):
            if time.time() - t_ready < args.hold_s:
                continue
            dest = out_dir / f"{name}.png"
            ok, t0, t1 = take_screenshot(grab, dest)
            time.sleep(0.5)
            tail.poll()
            shots[name] = {"ready": row, "path": dest, "ok": ok, "span": (t0, t1)}
            with open(ack, "a") as f:
                f.write(ack_token(row["scene"], row) + "\n")
            del pending_ready[name]
            event(f"screenshot {name} taken={ok}")
    return tail, shots, errors, audio_seen


def expected_shot_names(scene):
    phases = scene.get("phases") or []
    if len(phases) > 1:
        return [f"{scene['name']}__{p['name'] or i + 1}" for i, p in enumerate(phases)]
    return [scene["name"]]


def run_checks(args, lock, jar_hash, scenes, shots, errors, audio_seen, tail, log_texts, scratch, procs_left):
    r = []
    check(r, "build_matches_lock", jar_hash == lock["jar"]["sha256"], f"jar sha256 {jar_hash[:12]}")
    ver = re.search(r"version=(\S+)", log_texts["server"])
    check(r, "server_version_matches", bool(ver) and ver.group(1).startswith(lock["game_version_constant"]), f"{ver and ver.group(1)}")
    check(r, "server_started", "*** SERVER STARTED" in log_texts["server"], "marker in server log")
    world = [x for x in tail.rows if x.get("kind") == "world"]
    check(r, "client_reached_world", bool(world), f"{len(world)} world line(s)")
    check(r, "no_mod_errors", not errors, f"{errors[:2]}")
    bad = [ln[:160] for t in log_texts.values() for ln in t.splitlines() if any(p.search(ln) for p in ERROR_LOG)]
    check(r, "no_fatal_log_lines", not bad, f"{len(bad)} {bad[:2]}")
    per_log, our_errors = lua_errors.count_in_logs(log_texts)
    check(r, "no_lua_errors_from_our_mods", our_errors == 0, lua_errors.describe(per_log))
    check(r, "no_audio_stream", not audio_seen, f"{sorted(audio_seen)}")
    wanted = [expected_shot_names(s) for s in scenes]
    wanted = [n for names in wanted for n in names]
    check(r, "all_scenes_shot", all(n in shots and shots[n]["ok"] for n in wanted) if args.mode == "run" else True,
          f"shot {sorted(shots)} wanted {wanted}")
    check(r, "no_leftover_process", not procs_left, f"pids {procs_left}")
    return r


def stop_everything(procs):
    for name in ("client", "xvfb"):
        if name in procs:
            cap.kill_group(procs[name])
    if "server" in procs:
        p = procs["server"]
        try:
            p.stdin.write(b"quit\n")
            p.stdin.flush()
            p.wait(60)
        except Exception:
            pass
        cap.kill_group(p)
    for p in cap.CHILDREN:
        cap.kill_group(p, signal.SIGKILL, 2)


def start_server(inst, srv, args, run_log):
    argv = ["bash", str(inst / "start-server.sh"), f"-cachedir={srv}", "-servername", SERVER_NAME,
            "-adminpassword", SERVER_PASSWORD, "-nosteam"] + [a if not a.startswith("-seed=") else f"-seed={args.seed}" for a in SERVER_ARGS]
    proc = cap.spawn(argv, run_log, stdin=True)
    if not cap.wait_for(run_log, r"\*\*\* SERVER STARTED", 180, proc):
        raise RuntimeError("server did not start; see " + str(run_log))
    return proc


def main():
    args = parse_args()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    inst = Path(cfg["install"]["oracle"])
    golden = Path(cfg["scratch"]["golden"]) / "screens"
    lock_json = json.loads((ROOT / "research-lock.json").read_text())
    jar_hash = sha256(inst / "projectzomboid.jar")
    if args.scout:
        args.mode = "scout"
        scenes = scout_scenes(args.scout, args.size)
    elif args.mode == "scout":
        raise SystemExit("--mode scout needs --scout x,y,z,radius")
    else:
        scenes = load_scenes(args.scene or list(DEFAULT_SCENES), args.size)
        if args.dwell:
            apply_dwell(scenes)
    run_id = args.run_id or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    scratch = Path(cfg["scratch"]["runs"]) / f"screens-{run_id}"
    srv, cli, out_dir = scratch / "server", scratch / "client", golden / run_id
    out_dir.mkdir(parents=True, exist_ok=True)
    meta = {"run_id": run_id, "args": vars(args), "started_utc": datetime.now(timezone.utc).isoformat(), "events": [],
            "jar_sha256": jar_hash}

    def event(msg):
        meta["events"].append({"t": round(time.time(), 3), "msg": msg})
        print(f"[{run_id}] {msg}", flush=True)

    lock = Lock(args.lock_wait, event)
    # the machine-wide server slot and memory guard (resource_guard); taken after the client lock, so no two runs wait on each other
    slot = guard.ServerSlot(role="screens.py", label=run_id, expected_gb=6.0)
    slot.__enter__()
    meta["guard"] = slot.info
    procs, status, audio_dir = {}, 1, Path("/nonexistent")
    for sg in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sg, lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))
    try:
        args.use_debug = args.debug or any(s.get("debug_options") for s in scenes)
        wait_for_foreign_clients(args.wait_foreign, event)
        cap.check_udp_free(args.port)
        cap.check_udp_free(args.port + 1)
        prepare_server(srv, args, args.port)
        prepare_client(cli, args, args.port, scenes)
        procs["server"] = start_server(inst, srv, args, out_dir / "server.log")
        event("server started")
        audio_dir, grab, click = launch_client(args, inst, cli, out_dir, procs, event)
        tail, shots, errors, audio_seen = drive_client(args, scenes, (grab, click), cli, out_dir, event, procs["client"], meta)
        meta["in_game"] = any(r.get("kind") == "world" for r in tail.rows)
        meta["route"] = args.route
        meta["timing"] = timing_of(meta["events"], tail.rows)
        event(f"timing {meta['timing']}")
        shutil.copy(cli / "options.ini", out_dir / "client_options.ini")
        for name in ("pzr_screens_api.txt",):
            if (cli / "Lua" / name).exists():
                shutil.copy(cli / "Lua" / name, out_dir / name)
        (out_dir / "mod_output.jsonl").write_text("".join(json.dumps(r) + "\n" for r in tail.rows))
        stop_everything(procs)
        time.sleep(1)
        log_texts, log_cut = {}, {}
        for name in ("server", "client"):  # read with a cap; a log over the cap fails the run (errors in the cut part would be missed)
            log_texts[name], log_cut[name] = guard.read_text_capped(out_dir / f"{name}.log")
        left = processes_using(scratch, audio_dir)
        meta["checks"] = run_checks(args, lock_json, jar_hash, scenes, shots, errors, audio_seen, tail, log_texts, scratch, left)
        meta["checks"].append({"check": "logs_read_completely", "ok": not any(log_cut.values()), "detail": f"bytes left out {log_cut}"})
        if args.mode == "run":
            for s in scenes:
                for n in expected_shot_names(s):
                    if n in shots and shots[n]["ok"]:
                        shot = shots[n]
                        meta["checks"] += [dict(c, check=f"{n}:{c['check']}") for c in
                                           finish_scene(dict(s, name=s["name"], shot_name=n), tail.rows, shot["ready"], shot["path"], shot["span"], out_dir, args, meta)]
        meta["valid"] = all(c["ok"] for c in meta["checks"])
        status = 0 if meta["valid"] else 2
        return status
    except KeyboardInterrupt:
        event("interrupted")
        return 130
    except Exception as e:
        event(f"error: {e}")
        meta["error"] = str(e)
        return 1
    finally:
        stop_everything(procs)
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
            conclude(meta, args, scratch, audio_dir, lock, golden, out_dir, run_id)


def conclude(meta, args, scratch, audio_dir, lock, golden, out_dir, run_id):
    """Write meta.json, print the checks and file the run under golden or golden/discarded."""
    for c in meta.get("checks", []):
        print(f"  {'ok  ' if c['ok'] else 'FAIL'} {c['check']}: {c['detail']}")
    (out_dir / "meta.json").write_text(json.dumps(meta, indent=1, default=str) + "\n")
    if not args.keep_scratch:
        shutil.rmtree(scratch, ignore_errors=True)
    shutil.rmtree(audio_dir, ignore_errors=True)
    lock.release()
    final = out_dir
    if not meta["valid"] and args.mode == "run":
        final = golden / "discarded" / run_id
        final.parent.mkdir(parents=True, exist_ok=True)
        shutil.move(str(out_dir), str(final))
    print(f"{'VALID' if meta['valid'] else 'DISCARDED'}: {final}")


def timing_of(events, rows):
    """Seconds from the client start to the world, and to each scene being ready."""
    started = next((e["t"] for e in events if e["msg"] == "client started"), None)
    world = next((int(r["ms"]) / 1000 for r in rows if r.get("kind") == "world"), None)
    out = {"client_to_world_s": round(world - started, 1) if started and world else None}
    for r in rows:
        if r.get("kind") == "ready" and started:
            out[f"{r['scene']}_ready_s"] = round(int(r["ms"]) / 1000 - started, 1)
    return out


def tail_ready(rows, name):
    for r in rows:
        if r.get("kind") == "ready" and r.get("scene") == name:
            return r
    return None


if __name__ == "__main__":
    sys.exit(main())
