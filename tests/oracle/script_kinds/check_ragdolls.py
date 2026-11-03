#!/usr/bin/env python3
"""Ragdoll and hit reaction checks against the stock install and the newest golden scripts_dump.

    python3 tests/oracle/script_kinds/check_ragdolls.py

1. Counts, key sets and index tables of the stock files (spec/data/ragdolls.md F1, F2, C1).
2. The 10 enabled anchors are exactly the anchors found in the golden (G4), plus 32 other table entries.
3. List order (G10, P3): hash order of the names (craft-recipes O1); prints the first entry of each list and any ties.
"""
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
cfg = tomllib.loads((ROOT / ".local/config.toml").read_text())
SCRIPTS = Path(cfg["install"]["oracle"]) / "media" / "scripts"
BODY_PARTS = ["pelvis", "spine", "head", "left_upper_leg", "left_lower_leg", "right_upper_leg", "right_lower_leg",
              "left_upper_arm", "left_lower_arm", "right_upper_arm", "right_lower_arm"]
BONES = ["Dummy01", "Bip01", "Bip01_Pelvis", "Bip01_Spine", "Bip01_Spine1", "Bip01_Neck", "Bip01_Head",
         "Bip01_L_Clavicle", "Bip01_L_UpperArm", "Bip01_L_Forearm", "Bip01_L_Hand", "Bip01_L_Finger0", "Bip01_L_Finger1",
         "Bip01_R_Clavicle", "Bip01_R_UpperArm", "Bip01_R_Forearm", "Bip01_R_Hand", "Bip01_R_Finger0", "Bip01_R_Finger1",
         "Bip01_BackPack", "Bip01_L_Thigh", "Bip01_L_Calf", "Bip01_L_Foot", "Bip01_L_Toe0", "Bip01_R_Thigh", "Bip01_R_Calf",
         "Bip01_R_Foot", "Bip01_R_Toe0", "Bip01_DressFront", "Bip01_DressFront02", "Bip01_DressBack", "Bip01_DressBack02",
         "Bip01_Prop1", "Bip01_Prop2", "Translation_Data"]
failed = 0


def expect(label, got, want):
    global failed
    if got != want:
        failed += 1
        print(f"FAIL {label}: got {got!r}, want {want!r}")


def java_hash(text):
    h = 0
    for ch in text:
        h = (31 * h + ord(ch)) & 0xFFFFFFFF
    return h


def hash_order(names):
    n = len(names)
    t = 16
    while n > 0.75 * t:
        t *= 2
    bucket = {}
    for name in names:
        h = java_hash(name)
        bucket.setdefault((h ^ (h >> 16)) & (t - 1), []).append(name)
    ties = [b for b in bucket.values() if len(b) > 1]
    return [n for k in sorted(bucket) for n in bucket[k]], t, ties


def blocks(path, kind):
    text = path.read_text()
    return [(n, dict((k, v.strip()) for k, v in re.findall(r"(\w+)\s*=\s*([^,\n]+)", body)))
            for n, body in re.findall(rf"{kind}\s+(\S+)\s*\{{([^}}]*)\}}", text)]


rag = {}
for f in ("bodydynamics", "bodypartinfo", "constraints", "anchors"):
    rag[f] = blocks(SCRIPTS / "ragdolls" / f"ragdoll_{f}.txt", "ragdoll")
expect("counts", [len(rag[f]) for f in ("bodydynamics", "bodypartinfo", "constraints", "anchors")], [11, 11, 10, 34])
for n, kv in rag["anchors"]:
    expect(f"bone name {n}", n, BONES[int(kv["bone"])] + "_anchor")
for f, key in (("bodydynamics", "part"), ("bodypartinfo", "part")):
    for n, kv in rag[f]:
        expect(f"part name {n}", n.split("_bod")[0], "BODYPART_" + BODY_PARTS[int(kv[key])].upper())
hits = blocks(SCRIPTS / "generated/physics/physics_hit_reactions.txt", "physicsHitReaction")
expect("hit count", len(hits), 10)
for n, kv in hits:
    keys = list(kv)
    expect(f"hit keys {n}", keys, [f"impulse_{p}" for p in BODY_PARTS] + [f"upwardImpulse_{p}" for p in BODY_PARTS])

names = [n for f in ("bodydynamics", "bodypartinfo", "constraints", "anchors") for n, _ in rag[f]]
order, t, ties = hash_order(names)
print("ragdoll names", len(names), "table size", t, "bucket ties", len(ties))
for group in ties:
    print("  tie (order depends on file load order):", group)
for route in ("_bodydynamics", "_bodypartinfo", "_constraint", "_anchor"):
    print(" first", route, [n for n in order if route in n][:3])
horder, ht, hties = hash_order([n for n, _ in hits])
print("hit reaction order", horder, "table", ht, "ties", len(hties))

golden_dir = sorted((ROOT / ".local/golden/scripts_dump").glob("2*"))[-1]
found = set()
for line in (golden_dir / "snapshots.jsonl").read_text().splitlines():
    row = json.loads(line)
    if row.get("kind") == "ragdoll":
        found.add(row["name"])
enabled = {n for n, kv in rag["anchors"] if kv["enabled"] == "true"}
expect("enabled anchors are the found anchors", {n for n in found if n.endswith("_anchor")}, enabled)
expect("found total", len(found), 42)
print("failures", failed)
sys.exit(1 if failed else 0)
