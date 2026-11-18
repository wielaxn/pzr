#!/usr/bin/env python3
"""Report of the weapon probes run on the stock client (wpn_equip.lua, weapon_leave.lua, gun_reload.lua, melee_timing.lua; spec/sim/weapon-equip.md,
weapon-melee.md, weapon-firearms.md). Reads a run folder's mod_output.jsonl (client_motion.py) and prints one table per part.

    python3 tests/oracle/weapons/wpn_probes_report.py RUN_FOLDER [--part menu|queue|live|leave|gun|melee3|held] [--runs RUN_FOLDER2 ...]

Menu: the entry texts per case. Queue: the actions of each chosen entry with the update each started at, the events, the update count. Live: the update
count of a bare equip action at the real frame rate. Leave: the hands after a break, a press at condition 0, two cocktails, an attacked player. Gun: the
update count and the item state of every reload step. Melee3: per weapon and skill level, the updates from the swing event to the collision-check event
(hitpoint) and to the end, the press to the swing event, the block of movement. Held: the punch flags and the hand masks of the held states.
Standard library only.
"""
import argparse
import collections
import json
import statistics
import sys
from pathlib import Path


def load(folder):
    rows = []
    with open(Path(folder) / "mod_output.jsonl") as f:
        for line in f:
            line = line.strip()
            if line:
                rows.append(json.loads(line))
    return rows


def of(rows, ev):
    return [r for r in rows if r.get("ev") == ev]


def menu(rows):
    for r in of(rows, "wpn_menu"):
        flags = "".join(r.get(k, "?") for k in ("primary", "secondary", "two")) if "primary" in r else "--"
        print(f"{r['tag']:<52} {flags}  {r.get('entries', r.get('err', ''))}")


def queue(rows):
    for r in of(rows, "wpn_queue"):
        print(f"{r['tag']:<48} updates={r.get('updates')} seq={r.get('seq')} events={r.get('events')} hands={r.get('hands')}")


def live(rows):
    for r in of(rows, "wpn_live_end"):
        print(f"{r['tag']:<22} rep={r['rep']} updates={r['updates']} mult={r['mult']:.4f}")
    for r in of(rows, "wpn_live_set"):
        print("set", r)


def leave(rows):
    for ev in ("leave_swing", "leave_end", "leave_broken_press", "leave_broken_press2", "leave_cocktail", "leave_attacked"):
        for r in of(rows, ev):
            r = {k: v for k, v in r.items() if k not in ("kind", "ms", "n")}
            print(json.dumps(r))


def gun(rows):
    for r in of(rows, "gun_equipped") + of(rows, "gun_kind"):
        print({k: v for k, v in r.items() if k not in ("kind", "ms", "n")})
    for r in of(rows, "gun_step"):
        print(f"{r['gun']:<14} L{r['level']:<2} {r['tag']:<42} updates={r.get('updates')} speed={r.get('reloadSpeed')} seq={r.get('seq')}")
        if "err" in r:
            print("   ERR", r["err"])
        else:
            print(f"      {r['before']}  ->  {r['after']}")


def melee3(rows):
    """Per swing: the update of OnWeaponSwing after the script's press, the collision-check event (hitpoint), the end of the attack animation flag, the melee
    delay set at that end and its fall per update, and the combat speed; then per weapon type the product hitpoint x speed (the node's own constant)."""
    per_update = collections.defaultdict(list)
    for r in of(rows, "m3_u"):
        per_update[r["tag"]].append(r)
    table = collections.defaultdict(list)
    for r in of(rows, "m3_swing"):
        if "err" in r or not r.get("events"):
            continue
        ev = {}
        for e in r["events"].split():
            name, _, rest = e.partition("@")
            ev.setdefault(name, int(rest.split(":")[0]))
        if "swing" not in ev or "hitpoint" not in ev:
            continue
        at = r.get("atSwing") or {}
        u = per_update.get(r["tag"], [])
        swing_i = r["swingAt"] - r["pressAt"]
        seen_anim = False
        anim_end = None
        for x in u:
            if "AttackAnim" in x["fl"]:
                seen_anim = True
            elif seen_anim:
                anim_end = x["i"]
                break
        delay0 = next((x.get("getMeleeDelay") for x in u if anim_end is not None and x["i"] >= anim_end and x.get("getMeleeDelay")), None)
        key = (r["tag"].split(".")[0], at.get("AttackType") or "(none)", "crit" if "CriticalHit" in (at.get("flags") or "") else "")
        speed = at.get("CombatSpeed")
        row = dict(tag=r["tag"], press_to_swing=r["pressToSwing"], hitpoint_after_swing=ev["hitpoint"] - ev["swing"],
                   anim_end_after_swing=(anim_end - swing_i) if anim_end else None, melee_delay=delay0, speed=speed,
                   product=round((ev["hitpoint"] - ev["swing"]) * speed, 2) if speed else None)
        table[key].append(row)
    print("weapon, attack type, crit: n, hitpoint after swing (updates), x combat speed, attack animation end after swing, melee delay at its end")
    for key, items in sorted(table.items(), key=str):
        hp = [i["hitpoint_after_swing"] for i in items]
        pr = [i["product"] for i in items if i["product"]]
        en = [i["anim_end_after_swing"] for i in items if i["anim_end_after_swing"]]
        dl = sorted(set(round(i["melee_delay"], 1) for i in items if i["melee_delay"]))
        print(f"{key[0]:<12} {key[1]:<9} {key[2]:<5} n={len(items):<2} hit={hp} x speed={sorted(pr)} end={en} delay={dl}")
    print("-- press to the swing event (updates):", collections.Counter(i["press_to_swing"] for v in table.values() for i in v))
    for r in of(rows, "m3_gap"):
        print({k: v for k, v in r.items() if k not in ("kind", "ms", "n")})


def held(rows):
    for r in rows:
        if r.get("ev") == "held_u" and r.get("i") == 999:
            print(r["tag"], r["vs"].get("Weapon"), r["vs"].get("RightHandMask"), r["vs"].get("LeftHandMask"), r.get("vb"))


PARTS = dict(menu=menu, queue=queue, live=live, leave=leave, gun=gun, melee3=melee3, held=held)

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("folder")
    ap.add_argument("--part", choices=list(PARTS))
    a = ap.parse_args()
    rows = load(a.folder)
    for name, fn in PARTS.items():
        if a.part in (None, name):
            print(f"=== {name}")
            fn(rows)
