#!/usr/bin/env python3
"""Checks spec/sim/player-collision.md PK2 and PK5 against the oracle's collision-matrix listing (probe probes/collide_matrix.lua, run id player_collide_matrix):
for every square of two 22 x 22 areas and its 8 neighbours, the square's collision query (the one the player's step test reads).
 side neighbours: the query equals (blocked edge or solid neighbour); diagonal neighbours: it equals the OR of the four queries around the 2 x 2 block.
Usage: check_collide_matrix.py [run-dir-or-out.jsonl]"""
import collections, json, pathlib, sys

ROOT = pathlib.Path(__file__).resolve().parents[3]


def latest():
    runs = sorted((ROOT / ".local" / "golden" / "sim" / "player_collide_matrix").glob("2026*"))
    if not runs:
        raise SystemExit("no player_collide_matrix run found")
    return runs[-1] / "out.jsonl"


def main():
    path = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else latest()
    if path.is_dir():
        path = path / "out.jsonl"
    rows = [json.loads(l) for l in path.read_text().splitlines() if l.strip()]
    es = [r for r in rows if r.get("t") in ("A", "B") and "coll" in r]
    bad = collections.Counter()
    n_side = n_diag = 0
    for r in es:
        if r["dx"] == 0 or r["dy"] == 0:
            n_side += 1
            pred = 1 if (r["blocked"] or r["solidC"]) else 0
            if r["coll"] != pred:
                bad["side: query != blocked or solid"] += 1
                if bad["side: query != blocked or solid"] <= 5:
                    print("  side differs:", r)
        else:
            n_diag += 1
            vals = [r[k] for k in ("aA", "aB", "cA", "cB")]
            pred = 1 if any(v == 1 for v in vals) else 0
            if r["coll"] != pred:
                bad["diag: query != OR of the four edges"] += 1
                if bad["diag: query != OR of the four edges"] <= 8:
                    print("  diag differs:", r)
    both = sum(1 for r in es if (r["dx"] and r["dy"]) and r["coll"] == 1)
    print(f"{path}: {len(es)} (square, neighbour) pairs: {n_side} side, {n_diag} diagonal ({both} diagonal blocked); {sum(bad.values())} differ")
    for k, v in bad.items():
        print("  ", k, v)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
