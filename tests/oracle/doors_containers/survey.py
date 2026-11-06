#!/usr/bin/env python3
"""survey.py: counts over the tile survey (.local/scratch/dc/sprites_slim.jsonl from make_lists.py) that spec/sim/containers-moveables.md and doors-windows.md quote.
  python3 tests/oracle/doors_containers/survey.py [containers|moveables|doors|windows]"""
import collections, json, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
SLIM = ROOT / ".local" / "scratch" / "dc" / "sprites_slim.jsonl"


def sprites():
    return [json.loads(l) for l in SLIM.read_text().splitlines()]


def containers(rows):
    cont = [r for r in rows if "container" in r["props"]]
    by_type = collections.defaultdict(list)
    for r in cont:
        by_type[r["props"]["container"]].append(r)
    print(f"container sprites {len(cont)}, types {len(by_type)}")
    for t, l in sorted(by_type.items(), key=lambda kv: -len(kv[1])):
        caps = collections.Counter(r["props"].get("ContainerCapacity", "-") for r in l)
        print(f"  {t:22s} {len(l):4d}  ContainerCapacity {dict(caps)}")
    print("sprites with ContainerCapacity but no container:", sum(1 for r in rows if "ContainerCapacity" in r["props"] and "container" not in r["props"]))


def moveables(rows):
    mv = [r for r in rows if "IsMoveAble" in r["props"]]
    print(f"moveable sprites {len(mv)}; with PickUpWeight {sum(1 for r in mv if 'PickUpWeight' in r['props'])}; with a container {sum(1 for r in mv if 'container' in r['props'])}")
    for k in ("MoveType", "PickUpTool", "PlaceTool", "PickUpLevel", "ScrapSize", "CanScrap", "ScrapUseSkill", "ScrapUseTool", "ForceSingleItem", "CanBreak", "IsLow", "IsHigh"):
        print(f"  {k}:", dict(collections.Counter(r["props"].get(k, "-") for r in mv).most_common(12)))
    w = collections.Counter(r["props"].get("PickUpWeight", "-") for r in mv)
    print("  PickUpWeight:", dict(sorted(w.items(), key=lambda kv: (kv[0] == "-", int(kv[0]) if kv[0] != "-" else 0))))
    print("  not IsMoveAble but with PickUpWeight:", sum(1 for r in rows if "PickUpWeight" in r["props"] and "IsMoveAble" not in r["props"]))
    print("  CustomItem:", dict(collections.Counter(r["props"].get("CustomItem", "-") for r in mv).most_common(5)))


def doors(rows):
    ds = [r for r in rows if r["type"] in ("o:doorN", "o:doorW")]
    print(f"door sprites {len(ds)}; DoubleDoor {sum(1 for r in ds if 'DoubleDoor' in r['props'])}; GarageDoor {sum(1 for r in ds if 'GarageDoor' in r['props'])}; forceLocked {sum(1 for r in ds if 'forceLocked' in r['props'])}")
    print("  DoorSound:", dict(collections.Counter(r["props"].get("DoorSound", "-") for r in ds).most_common(20)))


def windows(rows):
    ws = [r for r in rows if ("WindowN" in (r["flags"] or []) or "WindowW" in (r["flags"] or []))]
    print(f"sprites flagged WindowN or WindowW {len(ws)}; of them object type wall {sum(1 for r in ws if r['type'] == 'o:wall')}")


if __name__ == "__main__":
    rows = sprites()
    which = sys.argv[1:] or ["containers", "moveables", "doors", "windows"]
    for w in which:
        globals()[w](rows)
