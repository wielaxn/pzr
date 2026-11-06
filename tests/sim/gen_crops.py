#!/usr/bin/env python3
"""Writes the measured crop tables spec/data/crop-stage-hours.tsv and spec/data/crop-yields.tsv from the local golden of the probe an23_crop_stages.lua (class B, never committed).
Measured on the stock server by making the growth call of each crop directly with the system's hour counter moved to the due hour (8 plantings per crop and month);
nothing is read from a script file.
  python3 tests/sim/gen_crops.py [RUN_DIR]"""
import glob, json, statistics, sys, collections
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
MONTHS = (0, 3, 6, 9)


def load(run=None):
    run = run or sorted(glob.glob(str(ROOT / ".local/golden/sim/farm2/2026*")))[-1]
    return [json.loads(l) for l in open(Path(run) / "out.jsonl")]


def stage_hours(run):
    return [x[1] for x in run["seq"] if x[1] >= 0]


def main():
    rows = load(sys.argv[1] if len(sys.argv) > 1 else None)
    stages = {(r["label"], r["month"], r["crop"]): r for r in rows if r.get("tag") == "stages"}
    crops = sorted({k[2] for k in stages})
    lines = ["crop\ttimed_stages\tstage_hours\ttotal_hours\ttotal_sd\tcursed_m0\tcursed_m3\tcursed_m6\tcursed_m9\tbonus_m0\tbonus_m3\tbonus_m6\tbonus_m9\tregrows_after_harvest\tsow_health_plain_min\tsow_health_plain_max"]
    yields = {r["crop"]: r for r in rows if r.get("tag") == "yield"}
    for c in crops:
        runs = stages[("default", 6, c)]["runs"]
        per = [stage_hours(r) for r in runs]
        n = len(per[0])
        totals = [sum(p) for p in per]
        stage_mean = statistics.mean(h for p in per for h in p)
        cur = [sum(1 for r in stages[("default", m, c)]["runs"] if r["first"]["cursed"]) / len(stages[("default", m, c)]["runs"]) for m in MONTHS]
        bon = [sum(1 for r in stages[("default", m, c)]["runs"] if r["first"]["bonus"]) / len(stages[("default", m, c)]["runs"]) for m in MONTHS]
        plain = [r["first"]["health"] for m in MONTHS for r in stages[("default", m, c)]["runs"] if not r["first"]["cursed"] and not r["first"]["bonus"]]
        regrow = any(cc["state"] == "seeded" for hr in yields[c]["runs"] for cc in hr["counts"])
        lines.append("\t".join([c, str(n), f"{stage_mean:.0f}", f"{statistics.mean(totals):.0f}", f"{statistics.pstdev(totals):.1f}"] + [f"{x:.2f}" for x in cur + bon]
                               + ["yes" if regrow else "no", str(min(plain)) if plain else "", str(max(plain)) if plain else ""]))
    (ROOT / "spec" / "data" / "crop-stage-hours.tsv").write_text("\n".join(lines) + "\n")
    out = ["crop\titem\tyield_h30_min\tyield_h30_max\tyield_h60_min\tyield_h60_max\tyield_h100_min\tyield_h100_max"]
    for c in crops:
        r = yields[c]
        items = sorted({k for hr in r["runs"] for cc in hr["counts"] for k in cc["got"]})
        cells = []
        for hr in r["runs"]:
            tot = [sum(cc["got"].values()) for cc in hr["counts"]]
            cells += [str(min(tot)), str(max(tot))]
        out.append("\t".join([c, ",".join(items)] + cells))
    (ROOT / "spec" / "data" / "crop-yields.tsv").write_text("\n".join(out) + "\n")
    print(len(crops), "crops")


if __name__ == "__main__":
    main()
