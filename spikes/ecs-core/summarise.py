#!/usr/bin/env python3
"""Summarises the three runs of run-bench.sh: per row the three medians, their median and spread, and for the store
benchmark the port against hecs. Usage: summarise.py results/<label> store|sched"""
import re
import statistics
import sys
from pathlib import Path


def parse(path):
    tables, title = {}, None
    for line in Path(path).read_text().splitlines():
        if line.startswith("### "):
            title = line[4:]
            tables[title] = {}
        elif line.startswith("| ") and title and not line.startswith("| case") and not line.startswith("|---"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            try:
                nums = [float(c) for c in cells[1:-1]]
            except ValueError:
                continue
            tables[title][cells[0]] = (nums, cells[-1])
    return tables


def main():
    folder, kind = Path(sys.argv[1]), sys.argv[2]
    prefix = "bench_store" if kind == "store" else "bench_sched"
    runs = [parse(folder / f"{prefix}_run{i}.txt") for i in (1, 2, 3)]
    for title in runs[0]:
        print(f"\n#### {title}\n")
        print("| case | run 1 | run 2 | run 3 | median | spread | note |")
        print("|---|---:|---:|---:|---:|---:|---|")
        for label, (nums, note) in runs[0][title].items():
            meds = [r.get(title, {}).get(label, ([float("nan")], ""))[0][0] for r in runs]
            m = statistics.median(meds)
            spread = (max(meds) - min(meds)) / m * 100 if m else 0
            print(f"| {label} | {meds[0]:.2f} | {meds[1]:.2f} | {meds[2]:.2f} | **{m:.2f}** | {spread:.0f}% | {note} |")
        if kind == "store":
            pairs = {}
            for label, (nums, note) in runs[0][title].items():
                mm = re.match(r"(hecs|port)\s+(.*)", label)
                if not mm:
                    continue
                meds = [r[title][label][0][0] for r in runs]
                pairs.setdefault(mm.group(2), {})[mm.group(1)] = statistics.median(meds)
            rows = [(k, v["port"] / v["hecs"]) for k, v in pairs.items() if "hecs" in v and "port" in v]
            if rows:
                print("\nport / hecs (below 1 means the port is faster):\n")
                print("| case | port / hecs |\n|---|---:|")
                for k, r in rows:
                    print(f"| {k} | {r:.2f} |")


main()
