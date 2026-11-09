"""Pictures of our client at chosen updates of a key script: for each update the window client plays the script one update a frame, holds the
world after that update and writes the picture of the last frame (`--input-script --step-to N --capture`), once with the character and once
without it (the character setting off), for the exact mask of the character on any scenery. A private hidden display, silent audio, a scratch
home. Python 3.11+, standard library only."""
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
from run_client import Display, client_env     # noqa: E402  (the private display and the silent environment of the window harness)

CLIENT = ROOT / "crates" / "target" / "release" / "pz-client"
EXTRA_FRAMES = 40          # frames after the last update so that the picture is the exact one of the camera
NO_CHARACTER = ["--set", "extra-3d-character=false", "--set", "extra-placeholder-character=false"]


def capture_update(script, settle, update, out_png, env, size, extra, log=None, timeout=180):
    frames = settle + update + 1 + EXTRA_FRAMES
    cmd = [str(CLIENT), "--single-player", "--no-zoom", "--input-script", str(script), "--step-to", str(update), "--frames", str(frames),
           "--capture", str(out_png), "--size", size, "--fixed-size", *extra]
    if log:
        cmd += ["--position-log", str(log)]
    done = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=timeout)
    if done.returncode != 0 or not Path(out_png).exists():
        raise RuntimeError(f"{' '.join(cmd)}\n{done.stderr[-2000:]}")


def capture(script, settle, updates, out_dir, size="1280x720", with_background_pair=True):
    """Writes <out_dir>/<update>.png and <update>_bg.png (the same frame without the character) for each update."""
    out_dir = Path(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix="pm-ours-"))
    display = Display(scratch, tuple(int(v) for v in size.split("x")))
    try:
        env = client_env(display, scratch)
        for update in updates:
            capture_update(script, settle, update, out_dir / f"{update}.png", env, size, [], log=out_dir / f"{update}.log.jsonl")
            if with_background_pair:
                capture_update(script, settle, update, out_dir / f"{update}_bg.png", env, size, NO_CHARACTER)
    finally:
        display.stop()
