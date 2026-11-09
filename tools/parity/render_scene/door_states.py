#!/usr/bin/env python3
"""Writes the door states of the golden runs for the offscreen renderer (spec/render/objects.md D4 to D8).

    python3 tools/parity/render_scene/door_states.py [--out-dir DIR]

The stock opens some interior doors of a house when it first sees it, differently in every run, and the map holds every door closed. A
render scene that is compared with a golden run has to draw that run's doors, so the renderer's `--door-states-dir DIR` reads
`DIR/<scene>.tsv` (one door per line: x y z placed_sprite listed_sprite open, what `check_door_open.py --states RUN` prints) for every
scene it renders. This script writes those files, one folder per probe of `scenario.toml`:

    DIR/main/<scene>.tsv      the scenes of `[compare.golden_for]`, from their golden run
    DIR/cut/<scene>.tsv       the cut-away scenes of `scenes_cut.txt`, from the run that holds them (CUT_RUNS)
    DIR/<variant>/<scene>.tsv the erosion variants of `[compare.variants.*]`

Scenes whose golden run lists no doors get no file and are drawn with every door closed.
"""
import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "render"))
import check_door_open  # noqa: E402

SCENARIO = ROOT / "tools" / "parity" / "render_scene" / "scenario.toml"
CUT_SCENES = ROOT / "tools" / "parity" / "render_scene" / "scenes_cut.txt"
GOLDEN_SCREENS = ROOT / ".local" / "golden" / "screens"
DEFAULT_OUT_DIR = engine_out(ROOT) / "door_states"
CUT_RUNS = ("cut-g5a", "cut-g5b", "cut-g4")


def scene_runs(scenario):
    """{folder: {scene: golden run}} for every probe folder."""
    compare = scenario["compare"]
    folders = {"main": dict(compare.get("golden_for", {}))}
    for name, variant in compare.get("variants", {}).items():
        folders[name] = {scene: variant["golden"] for scene in variant["scenes"]}
    cut = {}
    for line in CUT_SCENES.read_text().splitlines():
        scene = line.strip()
        if scene and not scene.startswith("#"):
            run = next((r for r in CUT_RUNS if (GOLDEN_SCREENS / r / f"{scene}.json").exists()), None)
            if run:
                cut[scene] = run
    folders["cut"] = cut
    return folders


GATE = re.compile(r"(fixtures_doors_fences_01_\d+):([\d.]+):([\d.]+)")
GATE_PLACED = re.compile(r"fixtures_doors_fences_01_\d+$")


def read_gate_runs(run_ids):
    """{(x, y, z): {run: listed sprite}} for the gates and fence doors (sheet `fixtures_doors_fences_01`) the sidecars of the runs list."""
    out = {}
    for run in run_ids:
        for path in sorted((GOLDEN_SCREENS / run).glob("*.json")):
            if path.name == "meta.json":
                continue
            data = json.loads(path.read_text())
            vis = data.get("visibility") if isinstance(data, dict) else None
            if not vis or "squares" not in vis:
                continue
            for x, y, z, _, _, _, _, objs in vis["squares"]:
                for obj in str(objs).split("|"):
                    match = GATE.match(obj)
                    if match:
                        out.setdefault((x, y, z), {}).setdefault(run, match.group(1))
    return out


def gate_lines(run, gates, mp):
    """The tsv lines of the gates of one run: x y z placed listed open. The map holds a gate closed or open as built, and the stock
    shows some gates in the other state in some runs (the sidecar lists the sprite the run showed), as for the doors above."""
    lines = []
    for (x, y, z), per_run in sorted(gates.items()):
        placed = [t for t in mp.tiles(x, y, z) if GATE_PLACED.match(t)]
        if run in per_run and len(placed) == 1:
            listed = per_run[run]
            lines.append("\t".join(map(str, [x, y, z, placed[0], listed, int(mp.flag(listed, "open"))])))
    return lines


def door_lines(run, states, mp):
    """The tsv lines of one run: x y z placed listed open."""
    lines = []
    for (x, y, z), per_run in sorted(states.items()):
        if run not in per_run:
            continue
        placed = [t for t in mp.tiles(x, y, z) if check_door_open.PLACED.match(t)]
        if len(placed) == 1:
            listed = per_run[run]
            lines.append("\t".join(map(str, [x, y, z, placed[0], listed, int(mp.flag(listed, "open"))])))
    return lines


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR)
    args = ap.parse_args()
    folders = scene_runs(tomllib.loads(SCENARIO.read_text()))
    runs = sorted({run for scenes in folders.values() for run in scenes.values()})
    mp = check_door_open.Map()
    states = check_door_open.read_runs(runs)
    gates = read_gate_runs(runs)
    written = 0
    for folder, scenes in folders.items():
        (args.out_dir / folder).mkdir(parents=True, exist_ok=True)
        for scene, run in scenes.items():
            lines = door_lines(run, states, mp) + gate_lines(run, gates, mp)
            if lines:
                (args.out_dir / folder / f"{scene}.tsv").write_text("\n".join(lines) + "\n")
                written += 1
    print(f"door states: {written} scene files under {args.out_dir}")


if __name__ == "__main__":
    main()
