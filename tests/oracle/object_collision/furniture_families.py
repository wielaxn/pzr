#!/usr/bin/env python3
"""Survey of the furniture tiles of the install's tile definitions (the `tiles_dump` golden) by what the walking rule of
spec/sim/object-collision.md (OB1 to OB4) says about each: which of the pieces of one item, and which of the four facings of one item, stop a
walking character.

    python3 tests/oracle/object_collision/furniture_families.py                      # the summary tables
    python3 tests/oracle/object_collision/furniture_families.py --items              # one line per item (all pieces and facings)
    python3 tests/oracle/object_collision/furniture_families.py --json OUT.json      # the items, for the scenario finder and the table

A piece is a tile with `IsMoveAble`, `container` or a `CustomName`, or that carries `solid`, `solidtrans`, `collideN` or `collideW` and is a plain object
(type MAX) of a furniture or shop tile sheet. An item is the pieces that share the sheet, `GroupName`, `CustomName` and `Facing`. The "rule says" of a piece is
OB1 and OB2 from its own flags (`block` for `solid`/`solidtrans`, `edge` for a collide flag only, `free` otherwise); the OB2 exception needs the neighbours
and is a matter of the map square, not of the tile.
Python 3.11+, standard library only; the tile database reader is tools/oracle/pzmap_dump.py.
"""
import argparse
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap_dump                 # noqa: E402

FURNITURE_SHEET = re.compile(r"^(appliances_|furniture_|fixtures_(bathroom|sinks|counters)|location_(shop|restaurant|entertainment|trailer|medical|"
                             r"hospital|school|office|pizza|bank|church|police|fire|gym|bar|armystorage|military|community|farm|survivor|tent)|"
                             r"crafted_|carpentry_|camping_|industry_|rooftop_|walls_decoration|trashcontainers_|tables_|counters_|shelving|storage_|"
                             r"seating_|lighting_indoor|business_|recreational_|constructedobjects_|decorative|equipment_)")
EDGE_FLAGS = ("collideN", "collideW")
FACINGS = ("N", "E", "S", "W")


def collision_flags(sprite):
    found = [f for f in ("solid", "solidtrans") if f in sprite.flags] + [f for f in EDGE_FLAGS if f in sprite.flags]
    return found


def rule_says(sprite):
    if "solid" in sprite.flags or "solidtrans" in sprite.flags:
        return "block"
    if any(f in sprite.flags for f in EDGE_FLAGS):
        return "edge"
    return "free"


def is_piece(name, sprite):
    if sprite.type not in ("MAX", "isMoveAbleObject") and "IsMoveAble" not in sprite.props:
        return False
    if sprite.flags & {"windowN", "windowW", "WindowN", "WindowW", "doorN", "doorW", "solidfloor", "WallOverlay", "attachedN", "attachedW", "FloorOverlay"}:
        return False
    if "IsMoveAble" in sprite.props or "container" in sprite.props or "CustomName" in sprite.props:
        return bool(FURNITURE_SHEET.match(name))
    return False


def sheet_of(name):
    return re.sub(r"_\d+$", "", name)


def number_of(name):
    return int(re.search(r"(\d+)$", name).group(1))


def piece_record(name, sprite):
    p = sprite.props
    return {"name": name, "n": number_of(name), "grid": p.get("SpriteGridPos", ""), "facing": p.get("Facing", ""), "rule": rule_says(sprite),
            "flags": collision_flags(sprite), "container": p.get("container", ""), "movable": "IsMoveAble" in p, "high": "IsHigh" in p, "low": "IsLow" in p,
            "blocks_placement": "BlocksPlacement" in p, "surface": p.get("Surface", ""), "custom": p.get("CustomName", ""), "group": p.get("GroupName", ""),
            "other_flags": sorted(sprite.flags - set(collision_flags(sprite)) - {"container"}), "type": sprite.type}


def load_items(sprites):
    items = collections.OrderedDict()
    for name, sprite in sorted(sprites.by_name.items(), key=lambda kv: (sheet_of(kv[0]), number_of(kv[0]) if re.search(r"\d+$", kv[0]) else 0)):
        if not re.search(r"\d+$", name) or not is_piece(name, sprite):
            continue
        rec = piece_record(name, sprite)
        key = (sheet_of(name), rec["group"], rec["custom"], rec["facing"])
        items.setdefault(key, []).append(rec)
    return items


def item_inconsistencies(items):
    """Items whose pieces differ in the rule's verdict; sets of facings of one thing that differ."""
    pieces = []
    for key, recs in items.items():
        verdicts = {r["rule"] for r in recs}
        if len(recs) > 1 and len(verdicts) > 1:
            pieces.append((key, recs))
    facings = []
    by_thing = collections.defaultdict(dict)
    for (sheet, group, custom, facing), recs in items.items():
        verdict = "/".join(sorted({r["rule"] for r in recs}))
        by_thing[(sheet, group, custom)][facing] = verdict
    for thing, per in by_thing.items():
        if len(per) > 1 and len(set(per.values())) > 1:
            facings.append((thing, per))
    return pieces, facings


def signature(recs):
    r = recs[0]
    return (r["custom"] or "-", r["container"] or "-", "/".join(sorted({f for x in recs for f in x["flags"]})) or "none", "high" if r["high"] else "low" if r["low"] else "")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--items", action="store_true")
    ap.add_argument("--json", type=Path)
    ap.add_argument("--sheet", default="")
    args = ap.parse_args()
    sprites = pzmap_dump.Sprites(pzmap_dump.latest_golden("tiles_dump"))
    items = load_items(sprites)
    if args.sheet:
        items = collections.OrderedDict((k, v) for k, v in items.items() if re.search(args.sheet, k[0]))
    n_pieces = sum(len(v) for v in items.values())
    count = collections.Counter(r["rule"] for v in items.values() for r in v)
    print(f"{len(items)} items, {n_pieces} pieces; rule says: " + ", ".join(f"{k} {v}" for k, v in sorted(count.items())))
    pieces, facings = item_inconsistencies(items)
    print(f"\nitems whose pieces differ ({len(pieces)}):")
    for (sheet, group, custom, facing), recs in pieces:
        print(f"  {sheet} [{custom} / {group} / {facing}]: " + ", ".join(f"{r['n']}({r['grid'] or '-'}):{r['rule']}" for r in recs))
    print(f"\nthings whose facings differ ({len(facings)}):")
    for (sheet, group, custom), per in facings:
        print(f"  {sheet} [{custom} / {group}]: " + ", ".join(f"{f}:{per[f]}" for f in FACINGS if f in per))
    if args.items:
        print()
        for (sheet, group, custom, facing), recs in items.items():
            print(f"{sheet} [{custom} / {group} / {facing or '-'}]: " + ", ".join(f"{r['n']}({r['grid'] or '-'}):{r['rule']}" for r in recs)
                  + f"  {recs[0]['container'] or '-'}{' high' if recs[0]['high'] else ''}")
    sig = collections.defaultdict(list)
    for key, recs in items.items():
        sig[signature(recs)].append(key)
    print(f"\nkinds by (name, container, collision flags, height): {len(sig)}")
    if args.json:
        args.json.write_text(json.dumps([{"sheet": k[0], "group": k[1], "custom": k[2], "facing": k[3], "pieces": v} for k, v in items.items()], indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
