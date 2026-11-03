#!/usr/bin/env python3
"""Check the numeric ranges of the client options (spec/data/client-options.md rule C6) against the options.ini the
game rewrote after reading inputs/e46_bounds_*.ini.
usage: check_core_bounds.py --max RUN --maxplus RUN --min RUN --minminus RUN  (explore runs kept with --keep-scratch)"""
import argparse, json, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import lib


def written(run):
    meta = json.loads((lib.GOLDEN / run / "meta.json").read_text())
    values = {}
    for line in (Path(meta["cachedir"]) / "options.ini").read_text().splitlines():
        if "=" in line:
            k, v = line.split("=", 1)
            values[k] = v
    return values


def num(text):
    return float(text)


def main():
    ap = argparse.ArgumentParser()
    for t in ("max", "maxplus", "min", "minminus"):
        ap.add_argument("--" + t, required=True)
    a = vars(ap.parse_args())
    runs = {t: written(r) for t, r in a.items()}
    rows = [l.split("\t") for l in (Path(__file__).parent / "inputs" / "core_bounds.tsv").read_text().splitlines()[1:]]
    bad = checked = 0
    for name, typ, lo, hi, file_only in rows:
        lo, hi = float(lo), float(hi)
        got = {t: runs[t].get(name) for t in runs}
        want = {"max": hi, "min": lo}
        for t in ("max", "min"):
            checked += 1
            if got[t] is None or num(got[t]) != want[t]:
                bad += 1
                print(f"DIFF {name} {t}: wrote {want[t]} file has {got[t]} (file_only={file_only})")
        for t, edge in (("maxplus", hi + 1), ("minminus", lo - 1)):
            checked += 1
            if got[t] is not None and num(got[t]) == edge:
                bad += 1
                print(f"DIFF {name} {t}: {edge} was accepted (file_only={file_only})")
    print(f"{checked} expectations over {len(rows)} numeric options, {bad} differences")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
