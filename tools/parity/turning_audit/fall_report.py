#!/usr/bin/env python3
"""The fall and get-up part of the turning audit: stock (`tests/oracle/traversal/fall_keychange.lua`) against ours (`turning_audit_probe.rs`, TURNAUDIT_FALLS) per trial.

    python3 tools/parity/turning_audit/fall_report.py --stock .local/motion/<run>/mod_output.jsonl [...] --ours DIR [--detail TAG] [--json OUT]

A trial is read from its tag: the stock's rows (`kind` row with the state `st`, the angles `ang` (the direction the character faces) and `aa` (the body, the animation angle) in
degrees, the place) and `drop` / `vault` events (the zero of the clock), ours from `<ours>/<tag>.jsonl` (state, facing and body in radians, place, `since`). Per trial and side: the
state sequence with the update each state begins (since the fall started), the length of the knock-down, the get-up and the whole time without control, the get-up's travel, the
turn the body made while the character had no control (sum of the absolute steps of the body angle and of the facing in the states of the fall, the knock-down, the get-up, the
vault), whether the first gait state after control back moves along the new keys, and the first update at which the two sides' state differs. Python 3.11+, standard library only."""
import argparse
import json
import math
import sys
from collections import defaultdict
from pathlib import Path

LOCKED = {"falling", "knockeddown", "getup", "onground", "falldown", "climbfence", "collidewithwall", "climbwall"}


def norm(state):
    """One name for a state on both sides: the stock's `PlayerMovementState` and our `walk`, `run`, `sprint`, `strafe` are `movement`; `ClimbOverFenceState` and `climbfence` are `climbfence`."""
    s = (state or "").lower().replace("player", "").replace("state", "")
    if s in ("walk", "run", "sprint", "strafe", "sneak"):
        return "movement"
    return {"climboverfence": "climbfence", "climboverwall": "climbwall", "collidewithwall": "collide"}.get(s, s)


def adiff(a, b):
    return (a - b + 180) % 360 - 180


def read_stock(paths):
    rows, zero, events = defaultdict(dict), {}, defaultdict(list)
    for path in paths:
        for line in open(path):
            d = json.loads(line)
            tag = d.get("tag")
            if d.get("kind") == "row" and tag:
                rows[tag][d["n"]] = d
            elif d.get("ev") in ("drop", "vault") and tag:
                zero[tag] = d if d["ev"] == "drop" or d.get("outcome") == "fall" else zero.get(tag)
            elif d.get("ev") in ("keyev", "control_back", "load") and tag:
                events[tag].append(d)
    trials = {}
    for tag, byn in rows.items():
        z = zero.get(tag)
        if not z or z.get("n_start") is None:
            continue
        seq = []
        for n in sorted(byn):
            if n < z["n_start"] - 1:
                continue
            p = byn[n]["p"]
            seq.append({"since": n - z["n_start"], "state": norm(p.get("st")), "x": p["x"], "y": p["y"], "ang": p.get("ang"), "aa": p.get("aa"),
                        "ms": p.get("ms"), "vars": p.get("vars", {})})
        trials[tag] = {"seq": seq, "events": events[tag]}
    return trials


def read_ours(folder):
    trials = {}
    for f in sorted(Path(folder).glob("*.jsonl")):
        rows = [json.loads(l) for l in open(f) if l.strip()]
        seq = []
        for r in rows:
            if r.get("kind") != "update" or not r.get("started"):
                continue
            seq.append({"since": r["since"], "state": norm(r["state"]), "x": r["pos"][0], "y": r["pos"][1], "ang": math.degrees(r["facing"]),
                        "aa": math.degrees(r["body"]), "ms": None, "vars": r["anim"]["vars"], "hvl": r.get("hvl")})
        trials[f.stem] = {"seq": seq, "events": []}
    return trials


def runs(seq):
    out, last = [], None
    for r in seq:
        if r["state"] != last:
            out.append([r["state"], r["since"], r["since"]])
            last = r["state"]
        out[-1][2] = r["since"]
    return out


def summarise(trial):
    seq = trial["seq"]
    sr = runs(seq)
    lengths = defaultdict(int)
    for st, a, b in sr:
        lengths[st] += b - a + 1
    locked_turn_body = locked_turn_face = 0.0
    prev = None
    for r in seq:
        if prev and r["state"] in LOCKED and prev["state"] in LOCKED and r["aa"] is not None and prev["aa"] is not None:
            locked_turn_body += abs(adiff(r["aa"], prev["aa"]))
            locked_turn_face += abs(adiff(r["ang"], prev["ang"]))
        prev = r
    gu = [r for r in seq if r["state"] == "getup"]
    travel = math.hypot(gu[-1]["x"] - gu[0]["x"], gu[-1]["y"] - gu[0]["y"]) if len(gu) > 1 else 0.0
    # control back: the first update after the last locked state
    last_locked = max((r["since"] for r in seq if r["state"] in LOCKED), default=-1)
    free = [r for r in seq if r["since"] > last_locked]
    speed_after = 0.0
    if len(free) > 12:
        a, b = free[2], free[12]
        speed_after = math.hypot(b["x"] - a["x"], b["y"] - a["y"]) * 60 / (b["since"] - a["since"])
    # facing of the body at the update control returns, and the last facing before
    body_back = free[0]["aa"] if free else None
    return {"states": [(s, a, b - a + 1) for s, a, b in sr if s not in ("idle", "movement") or a > 0], "len": dict(lengths), "getup_travel": round(travel, 3),
            "locked_turn_body_deg": round(locked_turn_body, 1), "locked_turn_facing_deg": round(locked_turn_face, 1), "control_back": last_locked + 1,
            "speed_after_back": round(speed_after, 2), "body_at_back": None if body_back is None else round(body_back, 1)}


def first_state_difference(a, b):
    n = min(len(a), len(b))
    sa = {r["since"]: r["state"] for r in a}
    sb = {r["since"]: r["state"] for r in b}
    for since in sorted(set(sa) & set(sb)):
        if sa[since] != sb[since]:
            return since, sa[since], sb[since]
    return None


def short(summary):
    return " ".join(f"{s}@{a}+{n}" for s, a, n in summary["states"])


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", nargs="+", required=True)
    ap.add_argument("--ours", required=True)
    ap.add_argument("--detail")
    ap.add_argument("--json", type=Path)
    ap.add_argument("--filter", default="")
    ap.add_argument("--md", action="store_true", help="print a markdown table of the trials both sides have: state lengths and the turn made while down, as the excess over the same side's `hold` trial")
    args = ap.parse_args()
    stock, ours = read_stock(args.stock), read_ours(args.ours)
    result = {}
    print(f"stock trials {len(stock)}, ours {len(ours)}, both {len(set(stock) & set(ours))}")
    print("tag | stock: states(since+len) lockedturn(body/face deg) travel speed_after | ours | first state difference")
    for tag in sorted(set(stock) | set(ours)):
        if args.filter not in tag:
            continue
        s = summarise(stock[tag]) if tag in stock and stock[tag]["seq"] else None
        o = summarise(ours[tag]) if tag in ours and ours[tag]["seq"] else None
        diff = first_state_difference(stock[tag]["seq"], ours[tag]["seq"]) if s and o else None
        result[tag] = {"stock": s, "ours": o, "first_state_diff": diff}
        def cell(x):
            return "-" if not x else f"{short(x)} | turn {x['locked_turn_body_deg']}/{x['locked_turn_facing_deg']} travel {x['getup_travel']} v {x['speed_after_back']}"
        print(f"{tag} | {cell(s)} || {cell(o)} || {diff}")
    if args.md:
        def lens(x):
            return "/".join(str(x["len"].get(k, 0)) for k in ("falling", "knockeddown", "climbfence", "getup", "collide"))
        print("| trial | stock falling/knocked/climb/getup/collide | ours | stock turn while down body/facing (excess over hold) | ours | first state difference |")
        print("|---|---|---|---|---|---|")
        for tag, r in sorted(result.items()):
            if not (r["stock"] and r["ours"]):
                continue
            hold_tag = tag.rsplit("_", 2)[0] + "_hold_t005"
            def excess(side, x):
                h = result.get(hold_tag, {}).get(side)
                if not h or tag == hold_tag:
                    return f"{x['locked_turn_body_deg']:.0f}/{x['locked_turn_facing_deg']:.0f}"
                return f"{x['locked_turn_body_deg'] - h['locked_turn_body_deg']:+.0f}/{x['locked_turn_facing_deg'] - h['locked_turn_facing_deg']:+.0f}"
            print(f"| {tag} | {lens(r['stock'])} | {lens(r['ours'])} | {excess('stock', r['stock'])} | {excess('ours', r['ours'])} | {r['first_state_diff']} |")
    if args.detail:
        for side, t in (("stock", stock), ("ours", ours)):
            if args.detail in t:
                print("--", side)
                for r in t[args.detail]["seq"][:300]:
                    print(f"{r['since']:4d} {r['state']:12s} aa {r['aa'] if r['aa'] is None else round(r['aa'],1)} ang {r['ang'] if r['ang'] is None else round(r['ang'],1)} x {r['x']:.3f} y {r['y']:.3f}")
    if args.json:
        args.json.write_text(json.dumps(result, indent=1))


if __name__ == "__main__":
    main()
