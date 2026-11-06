#!/usr/bin/env python3
"""Checks spec/sim/movement-combat.md W1 to W3 and W5 per edge against the oracle's edge listing (probe tests/oracle/combat_wave/probes/m7_edges_list.lua, run id
combatw_b2: every edge of two 22 x 22 squares areas, east and south neighbours, with the queries of the square and the property names of squares that are not free).
Rules checked on every listed edge: blocked is exactly wall or window or closed door; blocked is symmetric; reachability is the inverse of blocked; every window edge is
hoppable and a closed door alone is not; a square is not free exactly when it is solid or holds an object with the BlocksPlacement property."""
import collections, json, sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck


def edges():
    run = simcheck.latest_run("combatw_b2")
    rows = [json.loads(l) for l in (run / "out.jsonl").read_text().splitlines()]
    return run.name, [r for r in rows if r.get("t") in ("A", "B")]


def main():
    run_id, es = edges()
    bad = collections.Counter()
    for r in es:
        wall, win, door_blocked = r["wallTo"], r["windowTo"], r["doorBlockedTo"]
        if bool(r["blocked"]) != bool(wall or win or door_blocked):
            bad["blocked != wall or window or closed door"] += 1
        if r["blocked"] != r["blockedBack"]:
            bad["blocked not symmetric"] += 1
        if r["canReach"] != 1 - r["blocked"]:
            bad["reachable != not blocked"] += 1
        if win and not r["hopTo"]:
            bad["window edge not hoppable"] += 1
        if door_blocked and not wall and r["hopTo"]:
            bad["closed door alone hoppable"] += 1
        props = set(r["pb"].split(",")) if r["pb"] else set()
        if bool(r["freeB"]) == (bool(r["solidB"]) or "BlocksPlacement" in props):
            if not (r["freeB"] == 1 and r["solidB"] == 0):
                bad["free != not (solid or BlocksPlacement)"] += 1
        if r["freeB"] == 0 and r["solidB"] == 0 and "BlocksPlacement" not in props:
            bad["not free for another reason"] += 1
        if r["freeB"] == 1 and (r["solidB"] or "BlocksPlacement" in props):
            bad["free but solid or blocks placement"] += 1
    walls = [r for r in es if r["wallTo"] and not r["windowTo"]]
    hop = sum(r["hopTo"] for r in walls)
    print(f"edges: {len(es)} listed, golden {run_id}, {sum(bad.values())} differ; wall edges {len(walls)} of which hoppable {hop}; "
          f"window edges {sum(r['windowTo'] for r in es)}; closed doors {sum(r['doorBlockedTo'] for r in es)}; open doors {sum(1 for r in es if r['doorTo'] and not r['doorBlockedTo'])}; "
          f"not free squares {sum(1 for r in es if not r['freeB'])}")
    for k, v in bad.items():
        print("  ", k, v)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
