#!/usr/bin/env python3
"""DANGER-PROBE-3 report: the runs of run_d3.sh (.local/motion/danger_d3_*/mod_output.jsonl or the goldens in .local/golden/danger_probes/d3_*).

    python3 tests/oracle/danger/d3_report.py [RUN_DIR ...] [--part tl|dd|slow|all]

Per run: the death timeline (first update with overall health 0, dead, the body), the drag-down cell rows, the slow-factor rows.
"""
import argparse, json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def load(d):
    p = Path(d)
    if p.is_dir():
        p = p / "mod_output.jsonl"
    return [json.loads(l) for l in p.read_text().splitlines() if l.strip()]


def first(rows, pred):
    for r in rows:
        if pred(r):
            return r
    return None


def timeline(name, rows):
    tl = [r for r in rows if r.get("ev") == "tl"]
    if not tl:
        return
    h0 = first(tl, lambda r: r.get("ov") is not None and r["ov"] <= 0)
    dead = first(tl, lambda r: r["dead"])
    body = first(tl, lambda r: r["bodies"] > 0)
    states = []
    last = None
    for r in tl:
        sig = (r["st"], r.get("an"))
        if sig != last:
            states.append(f"{r['t']}:{r['st'].replace('Player', '').replace('State', '')}/{r.get('an')}")
            last = sig
    ev = [(r["name"], r["t"]) for r in rows if r.get("ev") == "death_event"]
    kill = [t for n, t in ev if n == "OnCharacterDeath"]
    spawn = [t for n, t in ev if n == "OnDeadBodySpawn"]
    if kill and spawn:
        print(f"    kill events at {kill[-1]}, the player's body at {spawn[-1]}: {spawn[-1] - kill[-1]} updates from the kill to the body (rows are missing while a screenshot is taken, so the row-based times above can lag the events)")
    print(f"{name}: health 0 at {h0 and h0['t']}, dead at {dead and dead['t']}, body at {body and body['t']}  (updates since the script's start; body - health0 = {None if not (h0 and body) else body['t'] - h0['t']}, body - dead = {None if not (dead and body) else body['t'] - dead['t']})")
    print(f"    events {ev}")
    print(f"    states {' '.join(states[:30])}")


def dd(name, rows):
    d = first(rows, lambda r: r.get("ev") == "dd")
    e = first(rows, lambda r: r.get("ev") == "trial_end2")
    dead = first(rows, lambda r: r.get("ev") == "dead")
    z = first(rows, lambda r: r.get("ev") == "zinfo")
    first_att = first(rows, lambda r: r.get("ev") == "zt" and r["to"] == "A")
    first_pt = first(rows, lambda r: r.get("ev") == "pt" and "HitReaction" in r["sig"])
    wounds = [r for r in rows if r.get("ev") == "wound"]
    print(f"{name}: flag at {d and d['t']} (attackers {d and d['att']}, surround {d and d.get('surround')}), first attack {first_att and first_att['t']}, first reaction {first_pt and first_pt['t']}, dead at {dead and dead['t']}, "
          f"cell {e and {k: e[k] for k in ('k', 'crawlers', 'opt', 'dragdown', 'sit')}}")
    if d:
        print(f"    zombies at the flag {d['z']}")
    ar = [r for r in rows if r.get("ev") == "after_remove"]
    if ar:
        print(f"    after the zombies were removed at the flag: flag values {sorted(set(r['dd'] for r in ar))}, states {sorted(set(r['st'] for r in ar))}, dead {sorted(set(r['dead'] for r in ar))[-1]}")
    ptl = [r for r in rows if r.get("ev") == "pt"]
    print("    player states: " + " ".join(f"{r['t']}:{r['sig']}{'*' if r['dd'] else ''}{'!' if r['dead'] else ''}" for r in ptl[:14]))


def slow(name, rows):
    a = [r for r in rows if r.get("ev") == "slow_attack"]
    w = [r for r in rows if r.get("ev") == "slow"]
    rem = first(rows, lambda r: r.get("ev") == "slow_zombie_removed")
    if not a:
        return
    sf = [(r["t"], round(r["sf"], 3), round(r["stm"], 2)) for r in a if r["sf"] and r["sf"] > 0]
    print(f"{name}: attack start {rem and rem['attack_start']}, end {rem and rem['attack_end']}; slow factor during the attack (update, factor, timer): first {sf[:2]} ... max {max([x[1] for x in sf] or [0])}; at removal {rem and (rem['sf'], rem['stm'])}")
    steps = [r["step"] for r in w]
    if steps:
        mx = max(steps)
        print(f"    walking steps after the attack (tiles per update): first 10 {[round(s, 4) for s in steps[:10]]}, update 100 {steps[99] if len(steps) > 99 else None}, update 300 {steps[-1]:.4f}, max {mx:.4f}")
        print(f"    slow factor at walking update 1/50/150/300: {[round(w[i]['sf'], 3) for i in (0, 49, 149, 299) if i < len(w)]}, timer {[round(w[i]['stm'], 2) for i in (0, 49, 149, 299) if i < len(w)]}, WalkSpeed {[w[i]['ws'] for i in (0, 149, 299) if i < len(w)]}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="*")
    ap.add_argument("--part", default="all")
    a = ap.parse_args()
    runs = a.runs or sorted(str(p) for p in (ROOT / ".local/golden/danger_probes").glob("d3_*"))
    for r in runs:
        rows = load(r)
        name = Path(r).name
        if a.part in ("all", "tl"):
            timeline(name, rows)
        if a.part in ("all", "dd"):
            if any(x.get("ev") == "zinfo" for x in rows):
                dd(name, rows)
        if a.part in ("all", "slow"):
            slow(name, rows)


if __name__ == "__main__":
    main()
