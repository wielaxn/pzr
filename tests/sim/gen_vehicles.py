#!/usr/bin/env python3
"""Chooses the vehicles of the vehicle sample from the scripts dump of the install (class B golden, never committed) and writes the selection
files under tests/sim/cases/vehicles. Deterministic: sorted by name, evenly spaced picks.
  vehicle_all.tsv      every vehicle with parts (name, script numbers the Lua view shows)
  sample_vehicles.tsv  20 plain vehicles (names without the special-variant words), evenly spaced over the names sorted by (seats, name): the heavy probes run these
  part_ids.tsv         every part id used by any vehicle with the number of vehicles that have it
  python3 tests/sim/gen_vehicles.py [SCRIPTS_DUMP_RUN_DIR]"""
import glob, json, sys
from collections import Counter
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sim" / "cases" / "vehicles"
SAMPLE = 20
SPECIAL = ("Smashed", "Burnt", "Lights", "_", "Police", "Fire", "Ranger", "Ambulance")


def num(s):
    return float(s[2:]) if isinstance(s, str) and s.startswith("n:") else None


def load(run=None):
    run = run or sorted(glob.glob(str(ROOT / ".local/golden/scripts_dump/2026*")))[-1]
    rows = []
    for line in open(Path(run) / "snapshots.jsonl"):
        d = json.loads(line)
        if d.get("kind") == "vehicle":
            rows.append(d)
    return rows


def spaced(items, k):
    n = len(items)
    return list(items) if n <= k else [items[i * (n - 1) // (k - 1)] for i in range(k)]


def main():
    rows = load(sys.argv[1] if len(sys.argv) > 1 else None)
    OUT.mkdir(parents=True, exist_ok=True)
    keys = ["getMass", "getEngineForce", "getEngineQuality", "getEngineLoudness", "getStorageCapacity", "getSeats", "getPartCount", "getWheelCount",
            "getPassengerCount", "getFrontEndHealth", "getRearEndHealth", "getEngineRepairLevel", "getMechanicType", "getPlayerDamageProtection", "getSpecialLootChance"]
    full = []
    for d in sorted(rows, key=lambda d: d["name"]):
        p = d["props"]
        if num(p["getPartCount"]) == 0:
            continue
        full.append((d["name"], [num(p.get(k)) for k in keys], [x["id"] for x in d["extra"]["parts"]]))
    with open(OUT / "vehicle_all.tsv", "w") as f:
        f.write("name\t" + "\t".join(k[3:] for k in keys) + "\n")
        for name, vals, _ in full:
            f.write(name + "\t" + "\t".join(("%g" % v) for v in vals) + "\n")
    plain = [t for t in full if not any(w in t[0] for w in SPECIAL)]
    order = sorted(plain, key=lambda t: (t[1][keys.index("getSeats")], t[0]))
    picked = sorted(spaced(order, SAMPLE), key=lambda t: t[0])
    (OUT / "sample_vehicles.tsv").write_text("".join(n + "\n" for n, _, _ in picked))
    ids = Counter()
    for _, _, parts in full:
        ids.update(set(parts))
    (OUT / "part_ids.tsv").write_text("".join(f"{k}\t{v}\n" for k, v in sorted(ids.items())))
    print(len(rows), "vehicle scripts;", len(full), "with parts;", len(picked), "in the sample;", len(ids), "part ids")


if __name__ == "__main__":
    main()
