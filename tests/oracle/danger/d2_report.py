#!/usr/bin/env python3
"""DANGER-PROBE-2 report: the defence trials of d2_defend.lua (rows `d2`).

    python3 tests/oracle/danger/d2_report.py [RUN_DIR_OR_JSONL]

Per cell: trials, defended share (a reaction text containing "Defended") with its Wilson 95 percent interval against the model
`3 L + 2 F + 2 S - 5 n - 2 endurance level - 3 tired level` percent (L the weapon level the engine reads in the same row), wounds among defended and undefended attacks, the
reaction texts and animation states seen, the zombie's states after the attack (a stagger-back among them), the attackers read.
"""
import json, math, sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def wilson(k, n, z=1.96):
    if n == 0:
        return (float("nan"), float("nan"))
    p = k / n
    d = 1 + z * z / n
    c = p + z * z / (2 * n)
    r = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return ((c - r) / d, (c + r) / d)


def load(path):
    p = Path(path)
    if p.is_dir():
        p = p / "mod_output.jsonl"
    return [json.loads(l) for l in p.read_text().splitlines() if l.strip()]


def texts(r):
    return [x.split("@")[0] for x in r["react"].split(",") if x and not x.startswith("-")]


def main():
    run = sys.argv[1] if len(sys.argv) > 1 else str(ROOT / ".local/golden/danger_probes/d2_full")
    rows = [r for r in load(run) if r.get("ev") == "d2"]
    cells = defaultdict(list)
    for r in rows:
        cells[r["tag"]].append(r)
    print(f"{'cell':14s} {'n':>4s} {'defended':>9s} {'95% interval':>14s} {'model %':>8s}  wounded|def  wounded|undef  stagger|def  stagger|undef  hand/L/F/S/att  texts")
    for tag, v in cells.items():
        n = len(v)
        de = [r for r in v if any("Defended" in t for t in texts(r))]
        un = [r for r in v if r not in de]
        lo, hi = wilson(len(de), n)
        r0 = v[0]
        endu = int(r0["mood"].split("end=")[1].split()[0]) if r0.get("mood") and "end=" in r0["mood"] else 0
        tired = int(r0["mood"].split("tired=")[1]) if r0.get("mood") and "tired=" in r0["mood"] else 0
        L = r0.get("wl") or 0
        model = 3 * L + 2 * (r0.get("fit") or 0) + 2 * (r0.get("str") or 0) - 5 * 1 - 2 * endu - 3 * tired
        stag = lambda grp: sum(1 for r in grp if ",S@" in "," + r["zs"] or "S@" in r["zs"].replace("A@", "").replace("L@", ""))
        wd = sum(1 for r in de if r.get("wk"))
        wu = sum(1 for r in un if r.get("wk"))
        tx = Counter(t for r in v for t in texts(r))
        print(f"{tag:14s} {n:4d} {len(de) / n:9.3f} {lo:6.3f}..{hi:6.3f} {max(0, model):8d}  {wd:3d}/{len(de):<4d}    {wu:3d}/{len(un):<4d}      {stag(de):3d}/{len(de):<4d}   {stag(un):3d}/{len(un):<4d}   "
              f"{r0.get('hand')}/{L}/{r0.get('fit')}/{r0.get('str')}/{Counter(r.get('att') for r in v).most_common(1)[0][0]}  {dict(tx)}  mood {r0.get('mood')}")
    # clips: the animation state at the first reaction by cell and text
    print("\nanimation state at the first reaction (cell: text -> animation state counts):")
    for tag, v in cells.items():
        c = Counter((texts(r)[0] if texts(r) else "-", r.get("an")) for r in v)
        print(f"  {tag:14s} {dict(c)}")
    # the zombie's state sequence for a defended and an undefended attack (the first of each)
    for tag, v in list(cells.items())[:1]:
        for r in v:
            if any("Defended" in t for t in texts(r)):
                print("\nexample defended:", r["react"], "| zombie", r["zs"], "| wound", r.get("wk"), r.get("wpart"), "at", r.get("wAt"))
                break
        for r in v:
            if not any("Defended" in t for t in texts(r)):
                print("example undefended:", r["react"], "| zombie", r["zs"], "| wound", r.get("wk"), r.get("wpart"), "at", r.get("wAt"))
                break


if __name__ == "__main__":
    main()
