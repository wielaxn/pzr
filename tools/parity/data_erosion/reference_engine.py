#!/usr/bin/env python3
"""The spec writer's reference model, run as if it were the engine probe (the "reference as engine" dry run of data_erosion).

    python3 tools/parity/data_erosion/compare.py --write-inputs
    python3 tools/parity/data_erosion/reference_engine.py [--input FILE] [--out FILE] [--draw-table FILE]
    python3 tools/parity/data_erosion/compare.py --engine <that out file>

It reads the engine's input file and writes the engine's output file (README.md) using `tests/oracle/erosion/erosion_model.py`
and `noise_model.py` (numpy, 32-bit float arithmetic). It shows that the harness accepts a correct implementation of the
spec; it is not engine code and the real probe never uses it. The model reads the wall sprites from the oracle install's tile
definitions and the layer settings from the oracle's table dump, as the spec writer's own checks do.
"""
import argparse
import datetime
import functools
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "erosion"))
import check_model  # noqa: E402
import erosion_model as em  # noqa: E402
import noise_model as nm  # noqa: E402

DEFAULT_INPUT = ROOT / ".local/engine/data_erosion/input.jsonl"
DEFAULT_OUTPUT = ROOT / ".local/engine/data_erosion/reference_output.jsonl"
DEFAULT_TABLE = ROOT / ".local/cache/erosion/draw-table.bin"
TEMPERATURE_RANGE = {1: (-10, 15), 2: (-5, 20), 3: (0, 25), 4: (7, 29), 5: (15, 33)}
CLOCK_UNIT = {1: 28, 2: 72, 3: 144, 4: 288, 5: 720}
STEPS_PER_DAY = 144
DAYS_PER_YEAR_OF_APOCALYPSE_MONTH = 30


def dumps(value):
    return json.dumps(value, separators=(",", ":"))


class Reference:
    def __init__(self, table):
        seeds, layers, soil_table, _ = nm.load_tables()
        self.noises = nm.build(seeds, layers)
        self.soil_table = soil_table
        self.table = table
        self.walls = check_model.wall_sprites()
        self.state = None
        self.cycle = None
        nm.year_boundaries = functools.lru_cache(maxsize=None)(nm.year_boundaries)

    def start_case(self, line):
        self.state = {"etick": line["etick"], "season": line["season"], "day": line["day"], "days": line["days"]}
        self.cycle = em.PlantCycle()
        self.name = line["case"]

    def chunk(self, line):
        soil, moisture, minerals = nm.chunk_soil(self.noises, self.soil_table, line["cx"], line["cy"])
        yield {"kind": "chunk", "case": self.name, "cx": line["cx"], "cy": line["cy"], "soil": soil, "moisture": float(moisture),
               "minerals": float(minerals)}
        for square in line["squares"]:
            yield self.square(square, soil)

    def square(self, square, chunk_soil):
        x, y = square["x"], square["y"]
        draw = self.table[gold_index(x, y)]
        noise, whole = nm.square_noise(self.noises, x, y)
        out = {"kind": "square", "case": self.name, "x": x, "y": y, "e": whole, "noise": float(noise), "soil": chunk_soil,
               "magic": float(em.magic_number(draw)), "r": draw}
        if "pre" in square:
            out.update(self.step(square))
        return out

    def step(self, square):
        before = square["pre"]
        has_wall = any(name in self.walls for name in before)
        result = em.process_square(before, square["ext"] == 1, square["e"], square["soil"], square["r"], self.state, self.cycle, has_wall)
        if result is None:
            return {"records": [], "objects": before, "attached": [[] for _ in before]}
        records, objects, attached = result
        return {"records": [[q.cat, q.kind, q.max_stage, q.spawn] for q in records], "objects": objects,
                "attached": [[p for p in text.split("+") if p] for text in attached]}


def gold_index(x, y):
    return 90 * (abs(y) % 90) + abs(x) % 90


def calendar_lines(line):
    noise = nm.season_noise()
    low, high = TEMPERATURE_RANGE[line["temperature"]]
    for year in range(line["first"], line["last"] + 1):
        seasons, days, lengths = [], [], []
        first = datetime.date(year, 1, 1)
        for i in range((datetime.date(year + 1, 1, 1) - first).days):
            date = first + datetime.timedelta(days=i)
            season, start, following = nm.season_of(noise, date, low, high)
            seasons.append(season)
            days.append((date - start).days)
            lengths.append((following - start).days)
        yield {"kind": "calendar", "temperature": line["temperature"], "year": year, "season": seasons, "day": days, "length": lengths}


def clock_value(settings, steps):
    """The erosion clock after `steps` ten-minute steps (spec R52, R53)."""
    unit, days_setting = CLOCK_UNIT[settings["ErosionSpeed"]], settings["ErosionDays"]
    days = (settings["TimeSinceApo"] - 1) * DAYS_PER_YEAR_OF_APOCALYPSE_MONTH
    if days_setting > 0:
        return min(100, days * 100 // days_setting) if steps == 0 else steps * 100 // (STEPS_PER_DAY * days_setting)
    if days_setting < 0:
        return 0
    return min(100, days * STEPS_PER_DAY // unit) + steps // unit


def clock_line(line):
    return {"kind": "clock", "combo": line["combo"], "start": clock_value(line, 0), "after1": clock_value(line, 1),
            "after288": clock_value(line, 288)}


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--input", type=Path, default=DEFAULT_INPUT)
    ap.add_argument("--out", type=Path, default=DEFAULT_OUTPUT)
    ap.add_argument("--draw-table", type=Path, default=DEFAULT_TABLE)
    args = ap.parse_args(argv)
    if not args.draw_table.is_file():
        raise SystemExit(f"{args.draw_table} is missing: run tools/erosion_prepare.py")
    reference = Reference(args.draw_table.read_bytes())
    args.out.parent.mkdir(parents=True, exist_ok=True)
    count = 0
    with open(args.out, "w") as out, open(args.input) as source:
        for text in source:
            line = json.loads(text)
            if line["kind"] == "case":
                reference.start_case(line)
                produced = ()
            elif line["kind"] == "chunk":
                produced = reference.chunk(line)
            elif line["kind"] == "calendar":
                produced = calendar_lines(line)
            elif line["kind"] == "clock":
                produced = (clock_line(line),)
            else:
                raise SystemExit(f"unknown input line kind {line['kind']}")
            for item in produced:
                out.write(dumps(item) + "\n")
                count += 1
    print(f"reference engine: {count} lines -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
