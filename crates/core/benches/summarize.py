#!/usr/bin/env python3
"""Summarises repeated runs of the scheduler benchmarks (docs/performance/ecs-benchmarks.md).

Usage: summarize.py RUN1.txt RUN2.txt RUN3.txt

Every table row of the runs has a label and one or two p50 columns (pz-entities and bevy_ecs in the comparison tables). The output is one
table per input table title: the median of the p50 over the runs with the spread (smallest to largest p50) in brackets, and `~` when the
spread is more than a fifth of the median. A comparison table gives both schedulers and the ratio of their medians. Rows are matched by the
table title and the label, so the runs must come from the same build.
"""

import re
import statistics
import sys

UNITS = {"ns": 1.0, "us": 1e3, "ms": 1e6}


def to_ns(text):
    match = re.fullmatch(r"([0-9.]+) (ns|us|ms)", text.strip())
    return float(match.group(1)) * UNITS[match.group(2)] if match else None


def show(ns):
    if ns < 1e3:
        return f"{ns:.0f} ns"
    if ns < 1e6:
        return f"{ns / 1e3:.2f} us"
    return f"{ns / 1e6:.2f} ms"


def parse(path):
    """Returns {(title, label, column): ns} for the p50 columns of every table in the file."""
    rows = {}
    title, columns = "", []
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("### ") or line.startswith("## "):
            title = line.lstrip("# ")
            columns = []
        elif line.startswith("Bare `hecs`"):
            title = "Bare hecs for reference (no scheduler)"
            columns = []
        elif not line.strip():
            columns = []
        elif line.startswith("| ") and "p50" in line and not columns:
            columns = [c.strip() for c in line.strip("|").split("|")]
        elif line.startswith("| ") and columns and not line.startswith("|---"):
            cells = [c.strip() for c in line.strip("|").split("|")]
            for index, name in enumerate(columns):
                if "p50" in name and index < len(cells):
                    value = to_ns(cells[index])
                    if value is not None:
                        rows[(title, cells[0], name)] = value
    return rows


def cell(values):
    """Median with the spread; `~` marks a spread of more than a fifth of the median."""
    median = statistics.median(values)
    mark = " ~" if (max(values) - min(values)) > 0.2 * median else ""
    return f"{show(median)} ({show(min(values))} to {show(max(values))}){mark}"


def main(paths):
    runs = [parse(p) for p in paths]
    keys = [k for k in runs[0] if all(k in r for r in runs)]
    tables = {}
    for title, label, column in keys:
        tables.setdefault(title, {}).setdefault(label, {})[column] = [r[(title, label, column)] for r in runs]
    for title, rows in tables.items():
        columns = sorted({c for cells in rows.values() for c in cells})
        paired = len(columns) == 2 and all(len(cells) == 2 for cells in rows.values())
        print(f"\n### {title}\n")
        if paired:
            ours, bevy = columns[1], columns[0]  # "pz-entities p50" sorts after "bevy_ecs p50"
            print("| case | pz-entities p50 | bevy_ecs p50 | bevy / pz |\n|---|---:|---:|---:|")
            for label, cells in rows.items():
                ratio = statistics.median(cells[bevy]) / statistics.median(cells[ours])
                print(f"| {label} | {cell(cells[ours])} | {cell(cells[bevy])} | {ratio:.2f} |")
        else:
            print("| case | " + " | ".join(columns) + " |\n|---|" + "---:|" * len(columns))
            for label, cells in rows.items():
                print(f"| {label} | " + " | ".join(cell(cells[c]) if c in cells else "-" for c in columns) + " |")


if __name__ == "__main__":
    main(sys.argv[1:])
