#!/usr/bin/env python3
"""Checks the snow-square rule of spec/render/weather-draw.md WD10 against a solo-client run of probe w3s (.local/motion/w3s-*/mod_output.jsonl):
the game's own answer `gridSquareIsSnow` for a box of squares at each snow target equals "the layered noise at the square is at most target / 100" on the snowable squares.
  python3 tests/oracle/weather/check_snow_ground.py [RUN_DIR]"""
import glob
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_snow_ground as S  # noqa: E402

root = Path(__file__).resolve().parents[3] / ".local" / "motion"
run = Path(sys.argv[1]) if len(sys.argv) > 1 else sorted(glob.glob(str(root / "w3s-*")))[-1]
rows = [json.loads(line) for line in open(Path(run) / "mod_output.jsonl")]
snow = {r["target"]: r for r in rows if r.get("ev") == "snow"}


def squares(r):
    return {(r["x0"] + i, r["y0"] + j) for j, row in enumerate(r["rows"]) for i, ch in enumerate(row) if ch == "1"}


snowable = squares(snow[100])
equal = total = 0
for target in sorted(snow):
    game = squares(snow[target])
    model = {k for k in snowable if S.square_has_snow(k[0], k[1], target)}
    equal += len(snowable) - len(game ^ model)
    total += len(snowable)
    print(f"target {target:3d}: game {len(game):4d} model {len(model):4d} equal {game == model}")
print(f"{equal} of {total} square classifications equal")
