#!/usr/bin/env python3
"""Comparison of the vision crate's squares with the game's could-see and can-see flags (harness vision).

    python3 tools/parity/vision/compare.py [--engine DIR] [--show]
    python3 tools/parity/vision/compare.py --self-test

The engine side is `vision_probe` (crates/plugins/simulation/vision/examples/vision_probe), which writes `<scene>.sight.json` files under
`{engine_out}/vision/<family folder>`. Each family of scenes is compared with `tests/oracle/vision/check_vision.py --ours DIR` and
the totals are gated at the reference model's numbers (spec/render/vision.md V12, V23 to V26, V29). The old 36 scenes are also run
with `--strict` (could-see 98.0, can-see 97.5). The server family compares the probe's server rule (could-see only, the diagonal step
tested from one side) with the server's own flags (rows `server_sight` of run vis-g4; spec/sim/vision.md S3a).

Exit status 0: every gate holds; 1: a gate fails; 3: a golden run or the tile dump is missing (BLOCKED). Python 3.11+, standard library only.
"""
import argparse
import glob
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
GOLDEN = ROOT / ".local" / "golden" / "screens"
CHECKER = ROOT / "tests" / "oracle" / "vision" / "check_vision.py"
SCENE_FILES = ROOT / "tools" / "oracle" / "screen_scenes"
ENGINE = engine_out(ROOT) / "vision"

RUNS_NEEDED = ["cut-g4", "cut-g5a", "cut-g5b", "rend-g3", "vis-g1", "vis-g4", "vis-g8"]


def scene_names(*patterns):
    return sorted(Path(f).stem for pattern in patterns for f in glob.glob(str(SCENE_FILES / pattern)))


# (label, engine folder, runs for the checker (None: its default four), scenes (None: all), could-see gate, can-see gate)
# Gates are the reference model's numbers rounded down: old 36 scenes 98.19 / 97.58 (targets 98.0 / 97.5 of the spec), doors 97.89 / 97.87,
# fences 99.26 / 99.87, state and night scenes 99.41 / 94.70 with the default cone (the cone law with the scene's state lifts the can-see
# share, so its gate is ours: 99.8), levels 98.99 / 99.33 (ours the same since the world decides an edge from the joined flags of the square, spec V31), isolated obstacles 96.45 / 98.41.
FAMILIES = [
    ("old36", "old", None, None, 98.0, 97.5),
    ("doors", "vis-g4", ["vis-g4"], ["r_vis_doors_near", "r_vis_doors_far"], 97.8, 97.8),
    ("fences", "vis-g4", ["vis-g4"], ["r_vis_fence"], 99.2, 99.8),
    ("state", "vis-g4", ["vis-g4"], scene_names("r_vis_state_*.json", "r_vis_night_*.json"), 99.4, 99.8),
    ("levels", "vis-g8", ["vis-g8"], ["r_vis_levels_0", "r_vis_levels_2"], 98.9, 99.3),
    ("diag", "vis-g1", ["vis-g1"], ["r_vis_diag_s", "r_vis_diag_n", "r_vis_diag_w", "r_vis_diag_c"], 96.4, 98.4),
]
# The server's scenes and the differing squares the one-sided diagonal model leaves (S3a: 0, 26 and 1 of 841; the gate is the sum).
SERVER_SCENES = ["r_vis_srv_a", "r_vis_srv_b", "r_vis_srv_c"]
SERVER_RUN = "vis-g4"
SERVER_MAX_DIFFERENCES = 27

TOTAL_COULD = re.compile(r"TOTAL could-see: .*agreement ([0-9.]+) percent of (\d+) squares")
TOTAL_CAN = re.compile(r"TOTAL can-see .*agreement ([0-9.]+) percent of (\d+) squares")


def parse_totals(text):
    """(could-see percent, can-see percent) from the TOTAL lines of check_vision.py, or None."""
    could, can = TOTAL_COULD.search(text), TOTAL_CAN.search(text)
    if not could or not can:
        return None
    return float(could.group(1)), float(can.group(1))


def run_checker(folder, runs, scenes, strict=False):
    command = [sys.executable, str(CHECKER), "--ours", str(folder)]
    if runs:
        command += ["--runs", *runs]
    if scenes:
        command += ["--scenes", *scenes]
    if strict:
        command.append("--strict")
    done = subprocess.run(command, capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


def missing_inputs():
    missing = [run for run in RUNS_NEEDED if not (GOLDEN / run / "mod_output.jsonl").exists()]
    if not glob.glob(str(ROOT / ".local" / "golden" / "tiles_dump" / "*" / "snapshots.jsonl")):
        missing.append("tile dump")
    return missing


def server_differences(folder):
    """Per scene: (server could-see squares, ours-only, server-only) over the squares of the server's box."""
    server_rows = {}
    for line in open(GOLDEN / SERVER_RUN / "mod_output.jsonl"):
        if '"server_sight"' in line:
            row = json.loads(line)
            if row.get("kind") == "server_sight":
                server_rows[row["scene"]] = row
    out = {}
    for scene in SERVER_SCENES:
        row = server_rows.get(scene)
        ours_file = Path(folder) / f"{scene}.sight.json"
        if row is None or not ours_file.exists():
            out[scene] = None
            continue
        server = {}
        for entry in row["rows"].split(";"):
            x, y, flags = (int(v) for v in entry.split(","))
            server[(x, y)] = flags
        game = {k for k, flags in server.items() if flags & 4}
        ours = {(x, y) for x, y, z in json.loads(ours_file.read_text())["could_see"]} & set(server)
        out[scene] = (len(game), len(ours - game), len(game - ours))
    return out


def self_test():
    sample = ("TOTAL could-see: true positives 9843, ours only 308, game only 260, agreement 98.20 percent of 31478 squares (target 98.0)\n"
              "TOTAL can-see (over game could-see squares): ours only 122, game only 98, agreement 97.82 percent of 10103 squares (target 97.5)\n")
    assert parse_totals(sample) == (98.20, 97.82)
    assert parse_totals("nothing") is None
    names = scene_names("r_vis_state_*.json", "r_vis_night_*.json")
    assert "r_vis_state_base" in names or not SCENE_FILES.exists()
    print("self-test OK: totals parsed, scene lists read")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine", type=Path, default=ENGINE)
    ap.add_argument("--show", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    missing = missing_inputs()
    if missing:
        print("BLOCKED: golden inputs missing: " + ", ".join(missing))
        return 3
    failures, summary = [], []
    for label, folder, runs, scenes, could_gate, can_gate in FAMILIES:
        path = args.engine / folder
        if not path.exists():
            failures.append(f"{label}: no engine output in {path} (run the probe first)")
            continue
        code, text = run_checker(path, runs, scenes, strict=(label == "old36"))
        totals = parse_totals(text)
        if totals is None:
            failures.append(f"{label}: checker printed no totals: {text[-300:]}")
            continue
        could, can = totals
        summary.append(f"{label} {could:.2f}/{can:.2f}")
        print(f"{label:<8} could-see {could:6.2f} (gate {could_gate})  can-see {can:6.2f} (gate {can_gate})")
        if could < could_gate or can < can_gate or (label == "old36" and code != 0):
            failures.append(f"{label}: could-see {could} (gate {could_gate}), can-see {can} (gate {can_gate})")
    server_path = args.engine / "server-vis-g4"
    if server_path.exists():
        differences = server_differences(server_path)
        total = 0
        for scene, entry in differences.items():
            if entry is None:
                failures.append(f"server {scene}: no rows or no engine file")
                continue
            game, ours_only, game_only = entry
            total += ours_only + game_only
            print(f"server   {scene}: server could-see {game}, ours only {ours_only}, server only {game_only}")
        summary.append(f"server differing squares {total}")
        if total > SERVER_MAX_DIFFERENCES:
            failures.append(f"server: {total} differing squares (gate {SERVER_MAX_DIFFERENCES})")
    else:
        failures.append(f"server: no engine output in {server_path}")
    for failure in failures:
        print("  " + failure)
    print("result: " + "; ".join(summary))
    print("FAIL" if failures else "PASS")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
