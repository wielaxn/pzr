#!/usr/bin/env python3
"""The held-item tables of spec/sim/held-items.md (HI-D1 to HI-D6), computed from the install's data:

  stance   for each value of the `Weapon` animation variable, the player nodes that answer it per state folder (idle, movement, run, sprint, strafe, aim,
           aim-strafe, melee, ranged, ...), with the primary clip of each node
  kinds    the number of stock item scripts per weapon type (the `Weapon` value an item gives when held), from the item script fields (SwingAnim, TwoHandWeapon,
           Ranged, Type): see the rule in spec/sim/held-items.md HI1
  replace  the items that carry ReplaceInPrimaryHand / ReplaceInSecondHand (a clothing-item name and a mask value) or PrimaryAnimMask / SecondaryAnimMask,
           grouped by mask value; the nodes of the `maskingright` and `maskingleft` sets that answer each mask value (the clip names)
  attach   the item scripts' AttachmentType values with counts, and the Lua hotbar slot types that accept each (media/lua/client/Hotbar/ISHotbarAttachDefinition.lua)

    python3 tests/oracle/anim/held_stance_table.py [stance|kinds|replace|attach|all]

Own code, standard library only; reads the install through .local/config.toml. Nothing printed here is game material to commit.
"""
import collections
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import anim_nodes as A  # noqa: E402
import pzscript  # noqa: E402


def media():
    return A.pzmodel_read.install_media()


def stance():
    states = A.nodes_by_state("player")
    table = collections.defaultdict(lambda: collections.defaultdict(list))
    for state, nodes in states.items():
        for n in nodes:
            for c in n.conditions:
                if c.name == "weapon":
                    table[c.value.lower()][state].append(f"{n.name}[{n.clip or ','.join(sorted(n.clips))[:40]}]")
    for value in sorted(table):
        print(f"Weapon = {value!r}")
        for state in ("idle", "movement", "run", "sprint", "strafe", "aim", "aim-strafe", "melee", "ranged", "shove", "stomp", "bumped", "climbfence",
                      "smashwindow", "falling", "getup", "hitreactionpvp", "maskingleft"):
            if state in table[value]:
                print(f"   {state}: " + "; ".join(sorted(set(table[value][state]))[:6]) + (" ..." if len(set(table[value][state])) > 6 else ""))


def item_entries():
    for full, blocks in pzscript.item_definitions(str(media() / "scripts")).items():
        yield full, pzscript.merged_entries(blocks)


def weapon_type(entries):
    swing = entries.get("swinganim", "").strip().lower()
    two = entries.get("twohandweapon", "false").strip().lower() == "true"
    ranged = entries.get("ranged", "false").strip().lower() == "true"
    typ = entries.get("type", "").strip().lower()
    if swing == "stab":
        return "knife"
    if swing == "heavy":
        return "heavy"
    if swing == "throw":
        return "throwing"
    if ranged:
        return "firearm (both hands)" if two else "handgun"
    if two:
        if swing == "spear":
            return "spear (both hands)"
        return "chainsaw (both hands)" if "chainsaw" in full_name_hint(entries) else "2handed (both hands)"
    return "1handed"


def full_name_hint(entries):
    return entries.get("__name", "")


def kinds():
    counts = collections.Counter()
    non_weapon = collections.Counter()
    for full, e in item_entries():
        e["__name"] = full.split(".")[-1].lower()
        typ = e.get("itemtype", e.get("type", "")).lower()
        if "weapon" in typ:
            counts[weapon_type(e)] += 1
        else:
            non_weapon[typ or "?"] += 1
    print("weapon items by the `Weapon` value they give when held:")
    for k, v in counts.most_common():
        print(f"   {k}: {v}")
    print("items that are not weapons (nothing but a hand-model override or a mask draws them in the hand):")
    for k, v in non_weapon.most_common(12):
        print(f"   {k}: {v}")


def replace():
    groups = collections.defaultdict(list)
    for full, e in item_entries():
        for key, hand in (("replaceinprimaryhand", "primary"), ("replaceinsecondhand", "second"), ("primaryanimmask", "primary-mask"), ("secondaryanimmask", "second-mask")):
            if key in e:
                groups[(hand, e[key].strip())].append(full.split(".")[-1])
    by_hand = collections.defaultdict(collections.Counter)
    for (hand, value), items in groups.items():
        mask = value.split()[-1] if " " in value else value
        by_hand[hand][mask] += len(items)
    for hand, c in by_hand.items():
        print(f"{hand}: " + ", ".join(f"{m} {n}" for m, n in c.most_common()))
    for state in ("maskingright", "maskingleft"):
        print(state + ":")
        for n in A.nodes_by_state("player").get(state, []):
            conds = ", ".join(f"{c.name}={c.value}" for c in n.conditions)
            print(f"   {n.name}: {n.clip}  ({conds})")


def attach():
    types = collections.Counter()
    for full, e in item_entries():
        if "attachmenttype" in e:
            types[e["attachmenttype"].strip()] += 1
    print("AttachmentType values:", dict(types.most_common()))
    text = (media() / "lua" / "client" / "Hotbar" / "ISHotbarAttachDefinition.lua").read_text(encoding="latin-1")
    for m in re.finditer(r'local (\w+) = \{\s*type = "(\w+)",\s*name = "([^"]*)".*?animset = "([^"]*)".*?attachments = \{(.*?)\n\t\},', text, re.S):
        pairs = re.findall(r'(\w+)\s*=\s*"([^"]+)"', m.group(5))
        print(f"slot {m.group(2)} (name {m.group(3)!r}, animset {m.group(4)!r}): " + ", ".join(f"{a}->{b}" for a, b in pairs))


def main():
    what = sys.argv[1] if len(sys.argv) > 1 else "all"
    for name, fn in (("stance", stance), ("kinds", kinds), ("replace", replace), ("attach", attach)):
        if what in (name, "all"):
            print(f"## {name}")
            fn()
    return 0


if __name__ == "__main__":
    sys.exit(main())
