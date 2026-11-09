#!/usr/bin/env python3
"""Harness render_char_depth: the rows of the body that an object placed round the standing player covers, the stock's frames against ours.

    python3 tools/parity/render_char_depth/compare.py [--engine DIR] [--golden-root DIR] [--show]

For every class of object (`limits.tsv`) and every place of it in the golden run, both profiles (`body_profile.py`: the share of each band of ten
rows of the body that the frame still shows) are read; a band differs when the two shares are more than half apart. The limit of a class is the
number of bands that differed in the run that fixed it (the stock's body is clothed and ours is the bare one, so a few edge bands differ
whatever the depth). Exit status 0 when no class is over its limit, 1 when one is, 3 when the golden run or ours is missing.
"""
import argparse
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(HERE))
from parity_runner.workspace import engine_out  # noqa: E402
import body_profile as P  # noqa: E402

GOLDEN_ROOT = ROOT / ".local" / "golden" / "screens"


def read_limits():
    limits = {}
    for line in (HERE / "limits.tsv").read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            name, bands, mean, *_ = line.split("\t")
            limits[name] = (int(bands), float(mean))
    return limits


def golden_runs():
    config = tomllib.loads((HERE / "scenario.toml").read_text())
    return [GOLDEN_ROOT / run for run in config["compare"]["runs"]]


def class_report(stock_dir, ours_dir, name, rest_dir):
    rows = P.compare(stock_dir, ours_dir, f"r_char_{name}", rest_dir)
    bad = [(label, P.disagreeing_bands(s, o)) for label, s, o in rows]
    return len(rows), sum(b for _, b in bad), [(label, b) for label, b in bad if b], P.mean_difference(rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", default=str(engine_out(ROOT) / "render_char_depth"))
    ap.add_argument("--show", action="store_true", help="list the places that differ")
    args = ap.parse_args()
    runs = [run for run in golden_runs() if run.exists()]
    if not runs or not Path(args.engine).exists():
        print("result: blocked: no golden run or no engine output")
        return 3
    limits = read_limits()
    rest_dir = P.rest_folder(runs)
    ours_rest = P.at_rest(args.engine, P.REST_SCENE)
    if ours_rest is None or sum(ours_rest[2]) < P.MIN_REST_PIXELS:
        print("result: FAIL: our frames show no body at rest (the character is not drawn)")
        return 1
    over, total_places, total_bands = [], 0, 0
    for name, (limit, mean_limit) in limits.items():
        stock_dir = next((run for run in runs if any(run.glob(f"r_char_{name}__*_vis.png"))), None)
        if stock_dir is None:
            print(f"{name}: no golden frames")
            continue
        places, bands, where, mean = class_report(stock_dir, args.engine, name, rest_dir)
        total_places += places
        total_bands += bands
        flag = "" if bands <= limit and mean <= mean_limit else "  OVER"
        print(f"{name}: {places} places, {bands} bands differ (limit {limit}), mean difference {mean:.4f} (limit {mean_limit}){flag}")
        if args.show or flag:
            for label, b in where:
                print(f"    {label}: {b} bands")
        if flag:
            over.append(name)
    print(f"result: {total_places} places, {total_bands} bands differ; " + ("over the limit: " + ", ".join(over) if over else "within the limits"))
    return 1 if over else 0


if __name__ == "__main__":
    sys.exit(main())
