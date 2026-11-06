#!/usr/bin/env python3
"""The debug build and the release build of the window client show the same picture, pixel for pixel (roadmap step 8.4, performance).

Runs `pz-client` of both profiles on a private hidden display (the helpers of run_client.py: private Xvfb, silent audio, scratch home),
for each scene with `--frames 3 --capture`, and compares the hash of the captured picture each report carries. The debug build is built
with `cargo build -p pz-client` when it is missing. Exit status 0 when every scene agrees, 1 otherwise, 3 when Xvfb or the install is
missing.

    python3 tools/parity/client_window/profiles_agree.py [--scenes r_cam,r_ero_c] [--size 1280x720]
"""
import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run_client  # noqa: E402  (the display and environment helpers of the harness)

DEFAULT_SCENES = "r_cam,r_ero_c"
FRAMES = "3"


def run_once(binary, scene, size, env, scratch):
    case_dir = scratch / f"{binary.parent.name}-{scene}"
    case_dir.mkdir()
    run_client.require_silent_audio(env, "profiles_agree")
    argv = [str(binary), "--profile", "faithful", "--scene", scene, "--size", size, "--frames", FRAMES,
            "--capture", str(case_dir / "presented.png"), "--report", str(case_dir / "report.json")]
    done = subprocess.run(argv, cwd=run_client.ROOT, env=env, capture_output=True, text=True, timeout=600)
    if done.returncode != 0:
        raise RuntimeError(f"{binary} exited with {done.returncode}: {done.stderr[-400:]}")
    return json.loads((case_dir / "report.json").read_text())["captured_rgba_sha256"]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--scenes", default=DEFAULT_SCENES)
    parser.add_argument("--size", default="1280x720")
    args = parser.parse_args()
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    target = run_client.target_dir()
    debug, release = target / "debug" / "pz-client", target / "release" / "pz-client"
    for profile, binary in (("dev", debug), ("release", release)):
        flags = ["--release"] if profile == "release" else []
        subprocess.run(["cargo", "build", "-p", "pz-client", *flags], cwd=run_client.ROOT, check=True,
                       capture_output=True)
        if not binary.exists():
            print(f"blocked: {binary} was not built")
            return 3
    scratch = Path(tempfile.mkdtemp(prefix="pzr-profiles-agree-"))
    display = run_client.Display(scratch)
    env = run_client.client_env(display, scratch)
    failures = 0
    try:
        for scene in args.scenes.split(","):
            hashes = {binary.parent.name: run_once(binary, scene, args.size, env, scratch) for binary in (debug, release)}
            same = len(set(hashes.values())) == 1
            failures += not same
            print(f"{'ok  ' if same else 'FAIL'} {scene}: {hashes}")
    finally:
        display.stop()
        shutil.rmtree(scratch, ignore_errors=True)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
