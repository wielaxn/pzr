#!/usr/bin/env python3
"""Engine side of the client_window harness: runs the window client on a private hidden display and writes what it showed.

For each case it starts `pz-client` on a private Xvfb (nothing appears on any desktop), sends real X input with
`xdotool`, lets the client write the picture it presented (`--capture`) and a report, then renders the same view with the
offscreen example, so compare.py can set the two pictures side by side.

Cases:
  start    the default scene at zoom 1.0, five frames, no input
  keys     keys (d, w, an arrow) and the wheel, then Escape: the frame before the exit is captured
  drag     a left-button drag of (+100, +60) pixels, then Escape
  resize   the window is made 960 by 540, then Escape
  term     the process is sent SIGTERM and must exit with status 0
  idle     nothing is touched for 3 s: the window must keep presenting (the default)
  idle_rest  the same with --idle-rest: the idle window presents nothing and a pass costs almost nothing

Silence: the environment sets PZR_AUDIO=nosound, so the client's sound backend is FMOD with no output device (or silent
when FMOD is not found), and it gives the client no sound server (a private empty runtime folder, an unreachable
PULSE_SERVER) and the dummy audio driver. The home folder is a scratch folder.
It writes `manifest.json` in --out. When something it needs is missing it writes `{"blocked": reason}` and exits 0
(compare.py then reports BLOCKED); a probe cannot block.
"""
import argparse
import json
import math
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "audio"))
from silence import require_silent_audio, silent_client_env  # noqa: E402  (the silence guard, task A12)
WINDOW_NAME = "^pzr"
SCREEN = (1280, 720)
WINDOW_WAIT_S = 60
EXIT_WAIT_S = 30
INPUT_SETTLE_S = 1.5
SCENE = "r_cam"
SHOT = "r_cam__base"


MANIFEST = ["--manifest-path", "crates/Cargo.toml"]
# The client is the package `pz-client` (crates/apps/client); the offscreen reference is the example of the renderer crate that the client presents.
CLIENT_PACKAGE, CLIENT_BINARY = ("pz-client", "pz-client")
OFFSCREEN_PACKAGE, OFFSCREEN_EXAMPLE = ("pz-render-vanilla", "vanilla_offscreen")


def engine_out():
    """The folder the runner chose for the outputs (PZR_ENGINE_OUT), else `.local/engine/new`."""
    return Path(os.environ.get("PZR_ENGINE_OUT") or ROOT / ".local/engine/new")


def target_dir():
    out = subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps", *MANIFEST], cwd=ROOT,
                         capture_output=True, text=True, check=True)
    return Path(json.loads(out.stdout)["target_directory"])


def build_client(profile="release"):
    """Builds the client in `profile` ("release" or "dev") and returns its binary's path."""
    flags = ["--release"] if profile == "release" else []
    subprocess.run(["cargo", "build", *flags, *MANIFEST, "-p", CLIENT_PACKAGE, "-j", "4"], cwd=ROOT, check=True, capture_output=True)
    return target_dir() / ("release" if profile == "release" else "debug") / CLIENT_BINARY


def build(log):
    """Builds the client and the offscreen reference, the renderer example that draws the same view without a window."""
    for argv in (["cargo", "build", "--release", *MANIFEST, "-p", CLIENT_PACKAGE],
                 ["cargo", "build", "--release", *MANIFEST, "-p", OFFSCREEN_PACKAGE, "--example", OFFSCREEN_EXAMPLE]):
        done = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
        log.write(f"$ {' '.join(argv)}\n{done.stdout}{done.stderr}\n")
        if done.returncode != 0:
            raise RuntimeError(f"{' '.join(argv)} failed; see run.log")


class Display:
    """A private Xvfb the client's window goes to."""

    def __init__(self, scratch, screen=SCREEN):
        self.read_end, write_end = os.pipe()
        self.proc = subprocess.Popen(
            ["Xvfb", "-displayfd", str(write_end), "-screen", "0", f"{screen[0]}x{screen[1]}x24", "-nolisten", "tcp"],
            pass_fds=[write_end], stdout=open(scratch / "xvfb.log", "w"), stderr=subprocess.STDOUT)
        os.close(write_end)
        number = os.read(self.read_end, 32).decode().strip()
        if not number:
            raise RuntimeError("Xvfb did not report a display number")
        self.name = f":{number}"

    def stop(self):
        self.proc.terminate()
        self.proc.wait(timeout=10)
        os.close(self.read_end)


# The client takes the seed of its Lua host's random generator from the clock at each launch (world seed, start point, outfit); a harness
# that compares a run with another run pins it through the setting below, with the same number for every launch.
PINNED_RANDOM_SEED = "number.extra-random-seed=1"


def pin_random_seed(env):
    """A copy of the environment whose `PZR_SET` (one pair a line) also pins the host's random seed, unless a pair of the same name is there."""
    pairs = [line for line in env.get("PZR_SET", "").split("\n") if line]
    if not any(line.startswith("number.extra-random-seed=") for line in pairs):
        pairs.append(PINNED_RANDOM_SEED)
    copy = dict(env)
    copy["PZR_SET"] = "\n".join(pairs)
    return copy


# A started game has the zombie count of its sandbox preset (4, a population 15 or more squares from the character). The pictures and measurements of these tools
# want a calm world, so `client_env` also sets the sandbox option `Zombies` to 6 (none) unless the caller asks for the population.
EMPTY_FIELD = "option.sandbox.Zombies=6"


def with_empty_field(env):
    """A copy of the environment whose `PZR_SET` also sets the sandbox option `Zombies` to none, unless a pair of that name is there."""
    pairs = [line for line in env.get("PZR_SET", "").split("\n") if line]
    if not any(line.lower().startswith("option.sandbox.zombies=") for line in pairs):
        pairs.append(EMPTY_FIELD)
    copy = dict(env)
    copy["PZR_SET"] = "\n".join(pairs)
    return copy


def client_env(display, scratch, population=False):
    runtime = scratch / "runtime"
    runtime.mkdir(exist_ok=True)
    runtime.chmod(0o700)
    env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "PULSE_SINK", "PULSE_SERVER")}
    env.update(DISPLAY=display.name, SDL_VIDEODRIVER="x11", SDL_AUDIODRIVER="dummy", XDG_RUNTIME_DIR=str(runtime),
               PULSE_SERVER="unix:/nonexistent/pulse", HOME=str(scratch / "home"))
    env.update(getattr(display, "extra_env", {}))  # a paced display (paced_display.py) adds its own switches
    env = pin_random_seed(silent_client_env(env))
    if not population:
        env = with_empty_field(env)
    (scratch / "home").mkdir(exist_ok=True)
    return env


def xdo(env, *args, check=True, timeout=20):
    return subprocess.run(["xdotool", *map(str, args)], env=env, capture_output=True, text=True, check=check,
                          timeout=timeout)


ESCAPE_HOLD_S = 0.15  # a tap shorter than one pass of the loop (about 25 ms on the hidden display) can fall between two passes


def press_escape(env):
    """Escape held for longer than a pass of the loop, which presents on every pass by default."""
    xdo(env, "keydown", "Escape")
    time.sleep(ESCAPE_HOLD_S)
    xdo(env, "keyup", "Escape")


def wait_for_window(env, client):
    deadline = time.time() + WINDOW_WAIT_S
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode} before it opened a window")
        found = xdo(env, "search", "--name", WINDOW_NAME, check=False)
        if found.stdout.split():
            time.sleep(INPUT_SETTLE_S)
            return found.stdout.split()[0]
        time.sleep(0.2)
    raise RuntimeError("no window appeared")


def finish(client, how, case_dir):
    try:
        code = client.wait(timeout=EXIT_WAIT_S)
    except subprocess.TimeoutExpired:
        client.kill()
        code = client.wait()
        (case_dir / "killed").write_text(f"did not exit after {how}\n")
    return code


FORCE_FAITHFUL = ["--profile", "faithful"]
# The offscreen reference of a scene is lit as the scene says (the stock's controlled scenes switch the lighting off); the player's window lights the
# world whatever the scene says, so the harness asks the client to follow the scene.
CLIENT_FOLLOWS_SCENE = ["--set", "extra-honour-scene-lighting-option=true"]


def start_client(bin_path, env, case_dir, extra, scene=None):
    """Starts the scene viewer (`pzr view [SCENE]`) with the harness's options; `extra` are options of the window."""
    require_silent_audio(env, "client_window")
    log = open(case_dir / "client.log", "w")
    argv = [str(bin_path), "-nosound", "pzr", "view", *([scene] if scene else []), "--capture", str(case_dir / "presented.png"), "--report", str(case_dir / "report.json"),
            "--timing", str(case_dir / "timing.jsonl"), *extra]
    return subprocess.Popen(argv, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)


def case_start(ctx, case_dir):
    client = start_client(ctx.client, ctx.env, case_dir, ["--frames", "5", *ctx.client_args])
    return {"exit": finish(client, "five frames", case_dir), "scene": SCENE, "shot": SHOT}


def case_keys(ctx, case_dir):
    client = start_client(ctx.client, ctx.env, case_dir, ctx.client_args)
    wait_for_window(ctx.env, client)
    xdo(ctx.env, "mousemove", 640, 360)
    time.sleep(0.3)
    for key, seconds in (("d", 0.8), ("w", 0.4), ("Down", 0.3)):
        xdo(ctx.env, "keydown", key)
        time.sleep(seconds)
        xdo(ctx.env, "keyup", key)
    for button in (4, 4, 5):
        xdo(ctx.env, "click", button)
        time.sleep(0.2)
    time.sleep(1.0)
    press_escape(ctx.env)
    return {"exit": finish(client, "Escape", case_dir), "scene": "from-report"}


def case_drag(ctx, case_dir):
    client = start_client(ctx.client, ctx.env, case_dir, ctx.client_args)
    wait_for_window(ctx.env, client)
    xdo(ctx.env, "mousemove", 400, 300)
    time.sleep(0.3)
    xdo(ctx.env, "mousedown", 1)
    for step in range(1, 11):
        xdo(ctx.env, "mousemove", 400 + 10 * step, 300 + 6 * step)
        time.sleep(0.05)
    xdo(ctx.env, "mouseup", 1)
    time.sleep(1.0)
    press_escape(ctx.env)
    return {"exit": finish(client, "Escape", case_dir), "scene": "from-report", "drag_pixels": [100, 60]}


def case_resize(ctx, case_dir):
    client = start_client(ctx.client, ctx.env, case_dir, ctx.client_args)
    window = wait_for_window(ctx.env, client)
    xdo(ctx.env, "windowsize", window, 960, 540)
    time.sleep(2.0)
    xdo(ctx.env, "mousemove", 100, 100)
    press_escape(ctx.env)
    return {"exit": finish(client, "Escape", case_dir), "scene": SCENE, "shot": SHOT}


IDLE_SECONDS = 3.0


def case_idle(ctx, case_dir):
    """Nothing is touched for a few seconds: by default the window keeps presenting, paced by the display."""
    client = start_client(ctx.client, ctx.env, case_dir, ctx.client_args)
    wait_for_window(ctx.env, client)
    time.sleep(IDLE_SECONDS)
    press_escape(ctx.env)
    return {"exit": finish(client, "Escape", case_dir), "scene": None, "idle_seconds": IDLE_SECONDS}


def case_idle_rest(ctx, case_dir):
    """The same with `--idle-rest`: the idle window waits for events and presents nothing."""
    client = start_client(ctx.client, ctx.env, case_dir, [*ctx.client_args, "--idle-rest"])
    wait_for_window(ctx.env, client)
    time.sleep(IDLE_SECONDS)
    press_escape(ctx.env)
    return {"exit": finish(client, "Escape", case_dir), "scene": None, "idle_seconds": IDLE_SECONDS}


ZOOM_FILTER_LEVELS = (0.75, 1.5)   # a zoomed-in level with a ratio that is not whole, and a zoomed-out one
ZOOM_FILTER_STEPS = 4


def case_zoom_filter(ctx, case_dir):
    """The client's walking pictures at levels where nearest neighbour would crawl: the player's default profile against the same profile
    with the stock zoom filter (the change per step, as `shimmer.py --all-levels` measures it)."""
    import shimmer
    levels = {}
    for zoom in ZOOM_FILTER_LEVELS:
        means = {}
        for label, extra in (("ours", ()), ("stock", ("--set", "fix-zoom-filter=false"))):
            out = case_dir / f"{zoom}-{label}"
            out.mkdir()
            scene = shimmer.scene_with_walk(zoom, ZOOM_FILTER_STEPS, 2.4)
            means[label] = shimmer.measure(shimmer.client_pictures(ctx.client, scene, "960x540", "faithful-cosmetic", out, extra))["mean_change"]
        levels[str(zoom)] = means
    return {"exit": 0, "scene": None, "zoom_filter": levels}


def case_term(ctx, case_dir):
    client = start_client(ctx.client, ctx.env, case_dir, ctx.client_args)
    wait_for_window(ctx.env, client)
    client.send_signal(signal.SIGTERM)
    return {"exit": finish(client, "SIGTERM", case_dir), "scene": None}


def scene_from_report(report, path):
    """A scene file that puts the camera where the client's report says it ended, with its zoom."""
    scene = json.loads((ROOT / "tools/oracle/screen_scenes" / f"{SCENE}.json").read_text())
    scene.pop("phases", None)
    x, y, _level = report["camera"]
    scene.update(name="client_probe", x=math.floor(x), y=math.floor(y), ox=x - math.floor(x), oy=y - math.floor(y),
                 zoom=report["zoom"])
    path.write_text(json.dumps(scene))
    return path


def render_offscreen(ctx, case_dir, case):
    report_path = case_dir / "report.json"
    if not report_path.exists() or case.get("scene") is None:
        return
    report = json.loads(report_path.read_text())
    size = f"{report['window_size'][0]}x{report['window_size'][1]}"
    if case["scene"] == "from-report":
        scene_arg = str(scene_from_report(report, case_dir / "client_probe.json"))
        only = []
        png = case_dir / "offscreen" / "client_probe.png"
    else:
        scene_arg = case["scene"]
        only = ["--only", "base"]
        png = case_dir / "offscreen" / f"{case['shot']}.png"
    argv = [str(ctx.offscreen), "--scene", scene_arg, "--size", size, "--out", str(case_dir / "offscreen"),
            "--run-id", "client_window", *only, *ctx.install_args]
    done = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
    (case_dir / "offscreen.log").write_text(done.stdout + done.stderr)
    case["offscreen_exit"] = done.returncode
    case["offscreen_png"] = str(png.relative_to(case_dir)) if png.exists() else None


class Context:
    pass


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(engine_out() / "client_window"))
    parser.add_argument("--adapter-name", default=os.environ.get("PZR_CLIENT_ADAPTER", ""),
                        help="pin the GPU: its name contains this text (default: the best hardware adapter)")
    parser.add_argument("--software", action="store_true",
                        help="draw the client and the offscreen reference on a software Vulkan driver (compare with --allow-software)")
    parser.add_argument("--install", default="", help="game install (default: [install] oracle of .local/config.toml)")
    parser.add_argument("--cases", default="start,keys,drag,resize,term,idle,idle_rest,zoom_filter")
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    manifest = {"cases": {}}

    def blocked(reason):
        manifest["blocked"] = reason
        (out / "manifest.json").write_text(json.dumps(manifest, indent=1))
        print(f"blocked: {reason}")

    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            return blocked(f"{tool} is not installed")
    if not args.install and not (ROOT / ".local/config.toml").exists():
        return blocked(".local/config.toml (the install paths) is missing")

    ctx = Context()
    with open(out / "run.log", "w") as log:
        try:
            build(log)
        except RuntimeError as error:
            manifest["error"] = str(error)
            (out / "manifest.json").write_text(json.dumps(manifest, indent=1))
            print(f"error: {error}")
            return
        target = target_dir() / "release"
        ctx.client, ctx.offscreen = target / CLIENT_BINARY, target / "examples" / OFFSCREEN_EXAMPLE
        # The client's player default is the cleaner look; this harness compares it with the stock-like offscreen picture, so both are forced to `faithful`.
        ctx.client_args = [*FORCE_FAITHFUL, *CLIENT_FOLLOWS_SCENE, *(["--adapter-name", args.adapter_name] if args.adapter_name else [])]
        ctx.install_args = [*FORCE_FAITHFUL, *(["--install", args.install] if args.install else [])]
        if args.software:
            ctx.client_args += ["--software"]
            ctx.install_args += ["--software"]
        if args.install:
            ctx.client_args += ["--install", args.install]
        scratch = Path(tempfile.mkdtemp(prefix="pzr-client-window-"))
        display = Display(scratch)
        ctx.env = client_env(display, scratch)
        try:
            for name in args.cases.split(","):
                case_dir = out / name
                case_dir.mkdir()
                print(f"case {name} ...", flush=True)
                try:
                    case = globals()[f"case_{name}"](ctx, case_dir)
                except Exception as error:  # a case that breaks is recorded, the others still run
                    case = {"error": str(error)}
                render_offscreen(ctx, case_dir, case)
                manifest["cases"][name] = case
                log.write(f"{name}: {case}\n")
        finally:
            display.stop()
            shutil.rmtree(scratch, ignore_errors=True)
    manifest["screen"] = list(SCREEN)
    (out / "manifest.json").write_text(json.dumps(manifest, indent=1))
    print(f"wrote {out / 'manifest.json'}")


if __name__ == "__main__":
    sys.exit(main())
