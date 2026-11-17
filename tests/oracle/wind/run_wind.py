#!/usr/bin/env python3
"""Runs the screens oracle (tools/oracle/screens.py) with the wind probe mod (tests/oracle/wind/mod/pzr_windprobe) and this directory's scenes.

    python3 tests/oracle/wind/run_wind.py --run-id wo-1 --scene r_wind_trees --scene r_wind_plants [--windfx 0] [screens.py options]

Nothing in tools/ is changed: this wrapper patches the screens module in memory (scene directory, mod list, the probe's config file) and calls its main.
The probe's time series is copied to .local/golden/screens/<run-id>/windprobe.txt. The screens runner owns the lock, the guard, the silence and the private
display; the same rules apply (docs/parity/oracle.md): only when `free -g` shows over 8 GB available, never Steam, a scratch profile.
`--windfx 0|1` (default 1) sets the client option `doWindSpriteEffects` through the probe once the game has started.
"""
import importlib.util
import json
import shutil
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
spec = importlib.util.spec_from_file_location("pzr_screens_runner", ROOT / "tools" / "oracle" / "screens.py")
screens = importlib.util.module_from_spec(spec)
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
spec.loader.exec_module(screens)

MOD = "pzr_windprobe"
PROBE_EVERY = 2


def take_own_option(argv):
    windfx, rest, i = "1", [], 0
    while i < len(argv):
        if argv[i] == "--windfx":
            windfx = argv[i + 1]
            i += 2
        else:
            rest.append(argv[i])
            i += 1
    return windfx, rest


def probe_config(scenes, windfx):
    lines = [f"windfx|{windfx}", f"every|{PROBE_EVERY}"]
    seen = set()
    for s in scenes:
        for p in s.get("probe_labels", []):
            key = (p["label"], p["x"], p["y"], p["z"])
            if key not in seen:
                seen.add(key)
                lines.append(f"sq|{p['label']}|{p['x']}|{p['y']}|{p['z']}")
    return "\n".join(lines) + "\n"


def main():
    windfx, rest = take_own_option(sys.argv[1:])
    sys.argv = [sys.argv[0], "--keep-scratch"] + rest
    screens.SCENE_DIR = HERE / "scenes"
    screens.MODS = tuple(screens.MODS) + (MOD,)
    original_install, original_prepare = screens.install_mod, screens.prepare_client

    def install_mod(mods_dir, mod_id):
        if mod_id == MOD:
            saved = screens.MOD_DIR
            screens.MOD_DIR = HERE / "mod"
            try:
                original_install(mods_dir, mod_id)
            finally:
                screens.MOD_DIR = saved
        else:
            original_install(mods_dir, mod_id)

    def prepare_client(cli, args, port, scenes):
        original_prepare(cli, args, port, scenes)
        (cli / "Lua" / "pzr_windprobe_cfg.txt").write_text(probe_config(scenes, windfx))

    screens.install_mod, screens.prepare_client = install_mod, prepare_client
    run_id = None
    for i, a in enumerate(sys.argv):
        if a == "--run-id":
            run_id = sys.argv[i + 1]
    status = screens.main()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    if run_id:
        scratch = Path(cfg["scratch"]["runs"]) / f"screens-{run_id}"
        probe = scratch / "client" / "Lua" / "pzr_windprobe_out.txt"
        for base in (Path(cfg["scratch"]["golden"]) / "screens" / run_id, Path(cfg["scratch"]["golden"]) / "screens" / "discarded" / run_id):
            if probe.exists() and base.exists():
                shutil.copy(probe, base / "windprobe.txt")
        shutil.rmtree(scratch, ignore_errors=True)
    return status


if __name__ == "__main__":
    sys.exit(main())
