#!/usr/bin/env python3
"""Reads a run of `trip_keys.lua` (the stock's real-key trips after a fence vault) and prints, for each kept trip, the updates in the climb state, the
updates in the get-up and the tiles the get-up moved the character: the numbers the gate `crates/plugins/simulation/animation/tests/trip_keys.rs` holds.

    python3 tests/oracle/traversal/check_trip.py .local/motion/<run>/mod_output.jsonl

Only the first climb of a trial counts (a trial that goes on to the next fence has more climbs in its log).

A run of `fall_keys.lua` (falls from a height with the keys held or let go) prints, for each trial, the state changes from the drop:
`updates:State` with `kd` when the knocked-down flag is up, `Q` and `W` when the get-up variables for the run and the walk are up.
"""
import json
import math
import sys


def falls(path):
    states, drops = {}, {}
    for line in open(path):
        d = json.loads(line)
        if d.get("ev") == "tv":
            states.setdefault(d.get("tag"), []).append(d)
        elif d.get("ev") == "drop":
            drops[d["tag"]] = d
    for tag in sorted(drops):
        start, previous, out = drops[tag]["n_start"], None, []
        for d in states.get(tag, []):
            if d["n"] < start:
                continue
            key = (d["st"], d.get("kd"), d.get("gq"), d.get("gw"))
            if key != previous:
                flags = (" kd" if d.get("kd") else "") + (" Q" if d.get("gq") else "") + (" W" if d.get("gw") else "")
                out.append("%d:%s%s" % (d["n"] - start, d["st"].replace("Player", "").replace("State", ""), flags))
                previous = key
        print(tag, " ".join(out))


def main(path):
    if any('"ev": "drop"' in line for line in open(path)):
        return falls(path)
    rows, states, vaults = {}, {}, {}
    for line in open(path):
        d = json.loads(line)
        tag = d.get("tag")
        if d.get("kind") == "row" and tag:
            rows.setdefault(tag, {})[d["n"]] = d
        elif d.get("ev") == "tv":
            states.setdefault(tag, []).append(d)
        elif d.get("ev") == "vault":
            vaults.setdefault(tag, []).append(d)
    for tag in sorted(vaults):
        start = vaults[tag][-1]["n_start"]
        seq = [d for d in states[tag] if d["n"] >= start]
        up = [d["n"] for d in seq if d["st"] == "PlayerGetUpState"]
        if not up:
            continue
        climb = [d["n"] for d in seq if d["st"] == "ClimbOverFenceState" and d["n"] < up[0]]
        first = rows[tag][up[0]]["p"]
        last = rows[tag].get(up[-1] + 1, rows[tag][up[-1]])["p"]
        print(tag, "climb", len(climb), "getup", len(up), "getup travel %.2f" % math.hypot(last["x"] - first["x"], last["y"] - first["y"]))


if __name__ == "__main__":
    main(sys.argv[1])
