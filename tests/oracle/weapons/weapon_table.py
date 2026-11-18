#!/usr/bin/env python3
"""The weapon data tables of spec/sim/weapon-items.md (WI-D1 to WI-D8), computed from the install's item scripts:

  census   every key used by the weapon items (type `base:weapon`), with its count, the numeric range and the commonest value; also by kind
           (melee, firearm, thrown) so a key that only guns use is visible
  kinds    the weapon items by kind (melee one-handed, melee two-handed, firearm, thrown, other), the counts of categories and sub-categories,
           the swing animations and the ammunition types
  guns     one row per firearm: ammo type, magazine type, clip size, max ammo, damage, ranges, sight range, aiming time, recoil delay,
           sound radius and volume, jam chance, hit chance, critical chance, reload type, fire mode, projectile count
  melee    one row per melee weapon: damage, range, angles, swing time, endurance, condition, durability chance, push-back, categories
  parts    the weapon parts (type `base:weaponpart`): part type, mount-on list, and the changes each makes (the numeric keys)
  ammo     the items of category Ammo (rounds, boxes, cartons, magazines) and the ammunition straps and cases
  thrown   the 33 thrown items: physics object and the explosion, fire, smoke, noise and sensor keys

    python3 tests/oracle/weapons/weapon_table.py [census|kinds|guns|melee|parts|ammo|thrown|all]

Own code, standard library only; reads the install through .local/config.toml (the helpers of tests/oracle/anim/held_stance_table.py).
Nothing printed here is game material to commit.
"""
import collections
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "anim"))
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import held_stance_table as H  # noqa: E402


def items():
    for full, e in H.item_entries():
        yield full, {k.lower(): v.strip() for k, v in e.items()}


def is_true(entries, key):
    return entries.get(key, "false").lower() == "true"


def kind_of(entries):
    if "weapon" not in entries.get("itemtype", entries.get("type", "")).lower() or "weaponpart" in entries.get("itemtype", "").lower():
        return None
    swing = entries.get("swinganim", "").lower()
    if swing == "throw":
        return "thrown"
    if is_true(entries, "ranged") or "ammotype" in entries or is_true(entries, "isaimedfirearm"):
        return "firearm"
    return "melee two-handed" if is_true(entries, "twohandweapon") else "melee one-handed"


def numeric(text):
    try:
        return float(text)
    except ValueError:
        return None


def census():
    by_key = collections.defaultdict(lambda: collections.defaultdict(list))
    totals = collections.Counter()
    for full, e in items():
        kind = kind_of(e)
        if kind is None:
            continue
        totals[kind] += 1
        for key, value in e.items():
            by_key[key][kind].append(value)
    print("weapon items:", dict(totals))
    for key in sorted(by_key):
        row = by_key[key]
        every = [v for vals in row.values() for v in vals]
        nums = [numeric(v) for v in every]
        nums = [n for n in nums if n is not None]
        rng = f" range {min(nums):g}..{max(nums):g}" if nums and len(nums) == len(every) else ""
        common = collections.Counter(every).most_common(1)[0]
        per_kind = ", ".join(f"{k} {len(v)}" for k, v in sorted(row.items()))
        print(f"{key}: {len(every)} ({per_kind}){rng}; commonest {common[0]!r} x{common[1]}")


def kinds():
    counts = collections.Counter()
    cats = collections.Counter()
    subs = collections.Counter()
    swings = collections.Counter()
    ammo = collections.Counter()
    for full, e in items():
        kind = kind_of(e)
        if kind is None:
            continue
        counts[kind] += 1
        for c in e.get("categories", "").replace(";", ",").split(","):
            if c.strip():
                cats[c.strip()] += 1
        if "subcategory" in e:
            subs[e["subcategory"]] += 1
        if "swinganim" in e:
            swings[(kind, e["swinganim"])] += 1
        if "ammotype" in e:
            ammo[e["ammotype"]] += 1
    print("kinds:", dict(counts))
    print("categories:", dict(cats.most_common()))
    print("subcategories:", dict(subs.most_common()))
    print("swing animations by kind:", dict(sorted(swings.items())))
    print("ammunition types:", dict(ammo.most_common()))


GUN_KEYS = ["ammotype", "magazinetype", "ammobox", "clipsize", "maxammo", "mindamage", "maxdamage", "minrange", "maxrange", "minsightrange", "maxsightrange",
            "aimingtime", "recoildelay", "soundradius", "soundvolume", "jamgunchance", "hitchance", "criticalchance", "critdmgmultiplier", "projectilecount",
            "weaponreloadtype", "firemode", "rackaftershoot", "havechamber", "insertallbulletsreload", "piercingbullets", "rangefalloff", "projectilespread", "stoppower", "weight", "twohandweapon", "conditionmax", "conditionlowerchanceonein", "knockdownmod", "pushbackmod",
            "aimingperkcritmodifier", "aimingperkhitchancemodifier", "aimingperkrangemodifier", "aimingperkminanglemodifier", "manuallyremovespentrounds",
            "swinganim", "doordamage", "treedamage"]


def guns():
    print("\t".join(["item"] + GUN_KEYS))
    for full, e in items():
        if kind_of(e) == "firearm":
            print("\t".join([full.split(".")[-1]] + [e.get(k, "") for k in GUN_KEYS]))


MELEE_KEYS = ["categories", "subcategory", "swinganim", "twohandweapon", "weight", "mindamage", "maxdamage", "minrange", "maxrange", "minangle", "maxangle",
              "basespeed", "minimumswingtime", "swingtime", "useendurance", "enduranceMod".lower(), "conditionmax", "conditionlowerchanceonein", "criticalchance",
              "critdmgmultiplier", "pushbackmod", "knockdownmod", "maxhitcount", "treedamage", "doordamage", "alwaysknockdown", "cantbebarricadepierced",
              "splatnumber", "splatsize", "splatbloodoffset", "hitsound", "swingsound", "impactsound", "ismelee", "othercharacteranim"]


def melee():
    print("\t".join(["item"] + MELEE_KEYS))
    for full, e in items():
        if kind_of(e) in ("melee one-handed", "melee two-handed", "thrown"):
            print("\t".join([full.split(".")[-1]] + [e.get(k, "") for k in MELEE_KEYS]))


THROWN_KEYS = ["physicsobject", "explosiontimer", "triggerexplosiontimer", "explosionrange", "explosionpower", "explosionsound", "explosionduration", "firerange",
               "firestartingenergy", "firestartingchance", "smokerange", "noiserange", "noiseduration", "sensorrange", "maxrange", "canbeplaced", "canberemote",
               "canbereused", "otherhandrequire", "otherhanduse", "usself", "mindamage", "maxdamage", "weight"]


def thrown():
    """The 33 thrown items: the physics object and every key of the explosion, fire, smoke, noise and sensor (WT table of spec/sim/weapon-thrown.md)."""
    print("\t".join(["item"] + THROWN_KEYS))
    for full, e in items():
        if kind_of(e) == "thrown":
            print("\t".join([full.split(".")[-1]] + [e.get(k, "") for k in THROWN_KEYS]))


def parts():
    keys = collections.Counter()
    rows = []
    for full, e in items():
        if "weaponpart" in e.get("itemtype", e.get("type", "")).lower():
            rows.append((full, e))
            keys.update(e.keys())
    print("weapon parts:", len(rows))
    print("keys:", dict(keys.most_common()))
    for full, e in rows:
        extra = {k: v for k, v in e.items() if k not in ("displaycategory", "itemtype", "icon", "weight", "displayname", "type", "metalvalue", "worldstaticmodel", "staticmodel",
                                                        "attachmenttype", "tags", "equipsound", "unequipsound", "cantbeconsolided", "attachmentsprite")}
        print(full.split(".")[-1], extra)


def ammo():
    """The items of display category Ammo: bullets and shells (with the number made at once), boxes and cartons (with the recipe a double click
    runs), magazines (AmmoType, MaxAmmo, GunType), and the ammunition straps and cases (containers with a reload or ammo-case tag)."""
    rows = []
    for full, e in items():
        tags = e.get("tags", "")
        if e.get("displaycategory", "").lower() == "ammo" or "ammocase" in tags or "reloadfast" in tags:
            keep = {k: v for k, v in e.items() if k in ("weight", "count", "ammotype", "maxammo", "guntype", "tags", "doubleclickrecipe", "capacity",
                                                         "displaycategory", "cansstack", "canstack")}
            rows.append((full, keep))
    print("ammunition, magazine, box and strap items:", len(rows))
    for full, keep in rows:
        print(full, keep)
    used = collections.Counter()
    for full, e in items():
        if kind_of(e) == "firearm":
            used[(e.get("ammotype", ""), e.get("magazinetype", ""), e.get("ammobox", ""))] += 1
    print("ammunition used by the firearms (ammo type, magazine, box):", dict(used))


def main():
    what = sys.argv[1] if len(sys.argv) > 1 else "all"
    for name, fn in (("census", census), ("kinds", kinds), ("guns", guns), ("melee", melee), ("parts", parts), ("ammo", ammo), ("thrown", thrown)):
        if what in (name, "all"):
            print(f"## {name}")
            fn()
    return 0


if __name__ == "__main__":
    sys.exit(main())
