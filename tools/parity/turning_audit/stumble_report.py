#!/usr/bin/env python3
"""The fence stumble and its get-up, stock against ours, per trial (tests/oracle/traversal/stumble_keys.lua; ours: crates/plugins/simulation/animation/tests/stumble_get_up_keys.rs).

    python3 tools/parity/turning_audit/stumble_report.py --stock .local/motion/<run>/mod_output.jsonl [...] --ours DIR [--detail TAG] [--md]

A trial's tag is `<fence>_<gait>_<keys>[_<A|D><at>]` on the stock (a `_k<n>` suffix: the kept trial) and `<edge>_<gait>_<keys>[_<A|D><at>]` on ours. The zero is the first update in the vault
state. Per side: updates in the climb, the knock-down and the get-up, the update control returns (the first update after the get-up that is none of the down states), the
travel of the get-up, the turn the facing and the body made in the states without control (degrees, sum of the absolute steps), the facing and body at the end of the get-up.
Python 3.11+, standard library only."""
import argparse
import json
import math
import sys
from collections import defaultdict
from pathlib import Path

DOWN = {"climbfence", "knockeddown", "getup", "falling", "onground", "falldown", "collide", "climbwall"}


def norm(state):
    s = (state or "").lower().replace("player", "").replace("state", "")
    return {"climboverfence": "climbfence", "climboverwall": "climbwall", "collidewithwall": "collide"}.get(s, s)


def adiff(a, b):
    return (a - b + 180) % 360 - 180


def read_stock(paths):
    rows, vaults, tvs, keyevs = defaultdict(dict), defaultdict(list), defaultdict(dict), defaultdict(list)
    for path in paths:
        for line in open(path):
            d = json.loads(line)
            tag = d.get("tag")
            if not tag:
                continue
            if d.get("kind") == "row":
                rows[tag][d["n"]] = d
            elif d.get("ev") == "vault":
                vaults[tag].append(d)
            elif d.get("ev") == "tv":
                tvs[tag][d["n"]] = d
            elif d.get("ev") == "keyev":
                keyevs[tag].append(d)
    trials = {}
    for tag, vs in vaults.items():
        falls = [v for v in vs if v.get("outcome") == "fall"]
        if not falls:
            continue
        zero = falls[-1]["n_start"]
        seq = []
        for n in sorted(rows[tag]):
            if n < zero:
                continue
            p = rows[tag][n]["p"]
            tv = tvs[tag].get(n, {})
            seq.append({"since": n - zero, "state": norm(p.get("st")), "x": p["x"], "y": p["y"], "ang": p.get("ang"), "aa": p.get("aa"),
                        "node": p.get("an"), "gq": tv.get("gq"), "gw": tv.get("gw"), "pm": tv.get("pm"), "turning": tv.get("turning"), "tar": tv.get("tar"),
                        "keys": None})
        trials[tag] = {"seq": seq, "keyevs": keyevs[tag], "fence": falls[-1].get("fence"), "attempts": len(vs)}
    return trials


def read_ours(folder):
    trials = {}
    for path in sorted(Path(folder).glob("*.jsonl")):
        lines = [json.loads(line) for line in open(path) if line.strip()]
        seq = []
        for d in lines[1:]:
            seq.append({"since": d["since"], "state": norm(d["state"]), "x": d["pos"][0], "y": d["pos"][1], "ang": math.degrees(d["facing"]) + 90 if False else math.degrees(d["facing"]),
                        "aa": math.degrees(d["body"]), "node": d.get("nodes"), "gq": d.get("gq"), "gw": d.get("gw"), "pm": d.get("pm"), "turning": d.get("turning"),
                        "tar": d.get("tar"), "keys": d.get("keys")})
        trials[path.stem] = {"seq": seq, "keyevs": [], "fence": None}
    return trials


def summarize(trial):
    """Counts per state from the vault's first update; `back` is the first update after the last down state."""
    seq = trial["seq"]
    out = {"climb": 0, "ko": 0, "getup": 0, "fall": 0, "back": None, "travel": None, "turn_face": 0.0, "turn_body": 0.0, "up_start": None, "up_end": None}
    last_down = None
    first_up = last_up = None
    for row in seq:
        state = row["state"]
        if state in DOWN:
            last_down = row["since"]
        if state == "climbfence":
            out["climb"] += 1
        elif state == "knockeddown":
            out["ko"] += 1
        elif state == "getup":
            out["getup"] += 1
            first_up = first_up or row
            last_up = row
        elif state == "falling":
            out["fall"] += 1
    if last_down is not None:
        out["back"] = last_down + 1
    previous = None
    for row in seq:
        if previous and row["since"] <= (last_down or 0) and previous["state"] in DOWN:
            if row["ang"] is not None and previous["ang"] is not None:
                out["turn_face"] += abs(adiff(row["ang"], previous["ang"]))
            if row["aa"] is not None and previous["aa"] is not None:
                out["turn_body"] += abs(adiff(row["aa"], previous["aa"]))
        previous = row
    if first_up and last_up:
        out["travel"] = math.hypot(last_up["x"] - first_up["x"], last_up["y"] - first_up["y"])
        out["up_start"], out["up_end"] = first_up["since"], last_up["since"]
        out["face_end"] = last_up["ang"]
        out["body_end"] = last_up["aa"]
    return out


def compress(seq, key, lo=0, hi=10 ** 9):
    out, last = [], object()
    for row in seq:
        if lo <= row["since"] <= hi and row.get(key) != last:
            out.append("%d:%s" % (row["since"], row.get(key)))
            last = row.get(key)
    return " ".join(out)


def stock_name(tag):
    """`lowmetal_run_W_A030_k1` to (`lowmetal`, `run_W_A030`)."""
    parts = tag.split("_")
    if parts and parts[-1].startswith("k"):
        parts = parts[:-1]
    return parts[0], "_".join(parts[1:])


def ours_name(tag):
    parts = tag.split("_")
    return parts[0], "_".join(parts[1:])


def row_text(name, s):
    if s is None:
        return "-"
    return "climb %s ko %s up %s back %s travel %s turn f/b %.0f/%.0f" % (s["climb"], s["ko"], s["getup"], s["back"],
                                                                         "%.2f" % s["travel"] if s["travel"] is not None else "-", s["turn_face"], s["turn_body"])


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--stock", nargs="*", default=[])
    ap.add_argument("--ours")
    ap.add_argument("--detail")
    ap.add_argument("--only")
    a = ap.parse_args()
    stock = read_stock(a.stock) if a.stock else {}
    ours = read_ours(a.ours) if a.ours else {}
    if a.detail:
        for side, table in (("stock", stock), ("ours", ours)):
            for tag, trial in table.items():
                if a.detail in tag:
                    print(side, tag)
                    print("  state", compress(trial["seq"], "state"))
                    print("  node ", compress(trial["seq"], "node"))
                    print("  gq/gw", compress(trial["seq"], "gq"), "|", compress(trial["seq"], "gw"))
                    print("  turning", compress(trial["seq"], "turning"))
                    print("  keyevs", trial.get("keyevs"))
        return
    rows = []
    for tag, trial in sorted(stock.items()):
        fence, name = stock_name(tag)
        if a.only and a.only not in tag:
            continue
        rows.append((fence, name, "stock", tag, summarize(trial)))
    for tag, trial in sorted(ours.items()):
        edge, name = ours_name(tag)
        if a.only and a.only not in tag:
            continue
        rows.append((edge, name, "ours", tag, summarize(trial)))
    for fence, name, side, tag, s in sorted(rows, key=lambda r: (r[1], r[0], r[2])):
        print("%-10s %-22s %-5s %s" % (fence, name, side, row_text(name, s)))


if __name__ == "__main__":
    main()
