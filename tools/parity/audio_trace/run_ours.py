#!/usr/bin/env python3
"""Runs our side of the audio_trace harness: the scenario's script on the client role of the Lua host with the real FMOD behind it, output
no-sound at real-time pace, and the FMOD call trace written to the scenario's `engine_output`.

    python3 tools/parity/audio_trace/run_ours.py --scenario ui_menu_click [--no-build]

The script is the one the stock client runs (tests/oracle/audio/scenarios/NAME.lua); the example `ui_input_probe` of `pz-lua-api` runs it frame by
frame with `--audio --realtime`: the interface Lua plays on the backend, its `mark` rows go into the trace, and `PZR_AUDIO_TRACE_FILE` names the trace.
Nothing is heard: `PZR_AUDIO=nosound-realtime` opens no device (and the probe refuses to start in any other mode), and the run gets no route to a sound
server. A scenario of a world (`context = "world"`) cannot run here yet (exit 3). Python 3.11+, standard library only.
"""
import argparse
import os
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SCENARIO_FILE = ROOT / "tools" / "parity" / "audio_trace" / "scenario.toml"
BLOCKED = 3
OUTPUT_MODE = "nosound-realtime"


def silent_environment(trace_file):
    """The run's environment: a no-sound output, no route to a sound server, no display, and the trace file."""
    env = dict(os.environ)
    env.update({"PZR_AUDIO": OUTPUT_MODE, "PZR_AUDIO_TRACE_FILE": str(trace_file), "PULSE_SERVER": "unix:/nonexistent", "XDG_RUNTIME_DIR": "/nonexistent"})
    for name in ("DISPLAY", "WAYLAND_DISPLAY"):
        env.pop(name, None)
    return env


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scenario", default="ui_menu_click")
    ap.add_argument("--no-build", action="store_true")
    args = ap.parse_args()
    scenario = tomllib.loads(SCENARIO_FILE.read_text())["scenarios"][args.scenario]
    if scenario.get("context") != "menu":
        print(f"{args.scenario}: the scenario needs a world, which ours cannot start yet")
        return BLOCKED
    script = ROOT / scenario["script"]
    trace_file = ROOT / scenario["engine_output"]
    trace_file.parent.mkdir(parents=True, exist_ok=True)
    crates = ROOT / "crates"
    if not args.no_build:
        subprocess.run(["cargo", "build", "--release", "-p", "pz-lua-api", "--example", "ui_input_probe"], cwd=crates, check=True)
    probe = crates / "target" / "release" / "examples" / "ui_input_probe"
    out = ROOT / ".local" / "engine" / f"audio_trace_{args.scenario}"
    cmd = [str(probe), "--audio", "--realtime", "--probes", str(script.parent), "--scripts", script.name, "--out", str(out)]
    print("+", " ".join(cmd), flush=True)
    status = subprocess.run(cmd, cwd=crates, env=silent_environment(trace_file), timeout=int(scenario.get("seconds", 300)) + 120).returncode
    print(f"trace: {trace_file}" if status == 0 else f"the probe failed with status {status}")
    return status


if __name__ == "__main__":
    sys.exit(main())
