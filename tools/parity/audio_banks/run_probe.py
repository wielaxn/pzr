#!/usr/bin/env python3
"""Engine side of the audio_banks harness: runs the `banks_probe` example of pz-audio on the install, silently.

It lists the install's sound script event names (the `event = ` entries of the sound scripts), then runs the example, which
loads the five banks through the Fmod backend with the no-sound output and writes JSON lines to audio_banks.jsonl under the
engine output folder (.local/engine/new; PZR_ENGINE_OUT, set by the runner).

Silence (docs/design/audio.md, section 6; docs/parity/oracle.md, "Audio must be silenced"): the example asks for the no-sound
output itself; this script also sets PZR_AUDIO=nosound, a private empty runtime folder, an unreachable sound server, the null
sink and the dummy SDL audio driver, and a scratch home folder. It never lists or touches any other program's audio streams.

When the install or its FMOD libraries are missing the output holds one line {"kind": "blocked", "reason": ...} and the script
exits 0 (compare.py then exits 3, BLOCKED); a probe cannot block.
"""
import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out, with_manifest_path  # noqa: E402
DEFAULT_OUT = engine_out(ROOT) / "audio_banks.jsonl"
SCRIPTS_DIR = Path("media/scripts")
NATIVES = ("natives/libfmod.so", "natives/libfmodstudio.so")
BANKS_DIR = Path("media/sound/banks")
EVENT_ENTRY = re.compile(r"^\s*event\s*=\s*([^,}\n]+)", re.M)


def configured_install():
    config = ROOT / ".local" / "config.toml"
    if not config.exists():
        return None
    return Path(tomllib.loads(config.read_text())["install"]["oracle"])


def script_event_names(install):
    """The distinct event names of the sound scripts; an entry is cut at its first '=' (spec data.sounds.parse.001, S2)."""
    names = set()
    for path in (install / SCRIPTS_DIR).rglob("*.txt"):
        for match in EVENT_ENTRY.finditer(path.read_text(errors="replace")):
            name = match.group(1).strip().split("=")[0].strip()
            if name:
                names.add(name)
    return sorted(names)


def build_probe():
    """Builds the example with the normal environment (the silent one has a scratch home, which cargo cannot use)."""
    subprocess.run(with_manifest_path(["cargo", "build", "--release", "-q", "-p", "pz-audio", "--example", "banks_probe"]),
                   cwd=ROOT, check=True)
    metadata = subprocess.run(with_manifest_path(["cargo", "metadata", "--format-version", "1", "--no-deps"]), cwd=ROOT,
                              capture_output=True, text=True, check=True)
    return Path(json.loads(metadata.stdout)["target_directory"]) / "release" / "examples" / "banks_probe"


def silent_environment(scratch):
    runtime = scratch / "xdg-runtime"
    runtime.mkdir(parents=True, exist_ok=True)
    (scratch / "home").mkdir(exist_ok=True)
    env = dict(os.environ)
    env.update({
        "PZR_AUDIO": "nosound",
        "XDG_RUNTIME_DIR": str(runtime),
        "PULSE_SERVER": "unix:" + str(runtime / "no-such-socket"),
        "PULSE_SINK": "null",
        "SDL_AUDIODRIVER": "dummy",
        "HOME": str(scratch / "home"),
    })
    return env


def missing_input(install):
    if install is None:
        return ".local/config.toml (the install paths) is missing"
    for relative in (*NATIVES, BANKS_DIR / "ZomboidSound.strings.bank"):
        if not (install / relative).exists():
            return f"{install / relative} is missing"
    return None


def write_blocked(out, reason):
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"kind": "blocked", "reason": reason}) + "\n")
    print(f"blocked: {reason}")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--install", default="", help="game install (default: [install] oracle of .local/config.toml)")
    parser.add_argument("--out", default=str(DEFAULT_OUT))
    args = parser.parse_args()
    out = Path(args.out)
    install = Path(args.install) if args.install else configured_install()
    reason = missing_input(install)
    if reason:
        write_blocked(out, reason)
        return 0
    scratch_root = ROOT / ".local" / "scratch"
    scratch_root.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="audio_banks_", dir=scratch_root) as scratch_name:
        scratch = Path(scratch_name)
        events_file = scratch / "script_events.txt"
        events_file.write_text("\n".join(script_event_names(install)) + "\n")
        command = [str(build_probe()), "--install", str(install), "--out", str(out), "--script-events", str(events_file)]
        return subprocess.run(command, cwd=ROOT, env=silent_environment(scratch)).returncode


if __name__ == "__main__":
    sys.exit(main())
