#!/usr/bin/env python3
"""Writes tests/sim/cases/combat/{hit,hitpart,weaponlevel}.jsonl for spec/sim/combat-hit.md (combat wave: what a hit does to a zombie).
The weapon data (class A, the install's item scripts) comes from the newest item dump under .local/golden/items_dump; each case carries a
`desc` object that the checker reads (the runner ignores it). Run: python3 tests/sim/gen_combat_wave.py (or tools/regen_tables.py)."""
import glob
import json
import re
from pathlib import Path
from gen_items import call, ref, n, FMT

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(__file__).resolve().parent / "cases" / "combat"
PERK_OF_CATEGORY = {"base:axe": "Axe", "base:blunt": "Blunt", "base:smallblunt": "SmallBlunt", "base:longblade": "LongBlade",
                    "base:smallblade": "SmallBlade", "base:spear": "Spear"}
MELEE_PERKS = ("Axe", "Blunt", "SmallBlunt", "LongBlade", "SmallBlade", "Spear")
HIT_WEAPONS = ("Base.BaseballBat", "Base.Axe", "Base.Machete", "Base.KitchenKnife", "Base.Sledgehammer", "Base.Crowbar", "Base.SpearCrafted",
               "Base.HuntingKnife", "Base.Pistol", "Base.Shotgun", "Base.AssaultRifle", "Base.PipeBomb")


def num(text):
    return float(str(text).split(":", 1)[1])


def weapon_table():
    """{full: record} of every item whose script says ItemType = base:weapon, from the newest item dump."""
    dump = sorted(glob.glob(str(ROOT / ".local" / "golden" / "items_dump" / "2*" / "snapshots.jsonl")))[-1]
    out = {}
    for line in open(dump):
        x = json.loads(line)
        if "full" not in x:
            continue
        t = {}
        for ln in x.get("script", []):
            m = re.match(r"\s*(\w+)\s*=\s*([^,]+),?", ln)
            if m:
                t[m.group(1).lower()] = m.group(2).strip()
        if t.get("itemtype") != "base:weapon" or x["full"] == "Base.BareHands":
            continue
        p = x["props"]
        cats = [c for c in re.split(r"[;,]", t.get("categories", "")) if c]
        perks = [PERK_OF_CATEGORY[c] for c in cats if c in PERK_OF_CATEGORY]
        out[x["full"]] = {"ranged": p.get("isRanged") == "b:true", "two_handed": t.get("twohandweapon", "false") == "true",
                          "categories": cats, "perk": perks[0] if perks else None,
                          "push_back": num(p.get("getPushBackMod", "n:0")), "always_knockdown": p.get("isAlwaysKnockdown") == "b:true",
                          "thrown": "physicsobject" in t,
                          "crit_chance": float(t.get("criticalchance", 0)), "aim_crit_mod": float(t.get("aimingperkcritmodifier", 0)),
                          "min_sight": float(t.get("minsightrange", 0)), "max_sight": float(t.get("maxsightrange", 0)),
                          "manual_eject": t.get("manuallyremovespentrounds", "false") == "true"}
    return out


def write(name, cases):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / name).write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


def number_text(x):
    return n(x)


# ------------------------------------------------------------------ the damage a hit does to a zombie (exact)
def hit_case(cid, weapon, rec, skill=0, strength=0, hands="auto", face=180.0, damage=1.0, delta=1.0, hit_time=None, remote=False, ignore=False,
             health=100.0, aiming=None, bearing=0.0, note=""):
    """One hit on a fresh zombie. The attacker stands at the scenario player's square; the zombie is one tile away on the side `bearing` (degrees from +x
    toward +y) and faces `face` degrees (same convention). `hands`: "both" holds the weapon in both hands, "one" in the primary hand only, "auto" both for a
    two-handed weapon."""
    import math
    both = hands == "both" or (hands == "auto" and rec["two_handed"])
    dx, dy = math.cos(math.radians(bearing)), math.sin(math.radians(bearing))
    steps = [call("@", "instanceItem", [weapon], as_="w"), call("player", "setPrimaryHandItem", [ref("w")])]
    if both:
        steps.append(call("player", "setSecondaryHandItem", [ref("w")]))
    for perk in MELEE_PERKS:      # the weapon's own skill at `skill`, the others at 10 - skill (they must not matter)
        level = skill if perk == rec["perk"] else 10 - skill
        steps.append(call("player", "setPerkLevelDebug", [{"enum": f"Perks.{perk}"}, level]))
    steps.append(call("player", "setPerkLevelDebug", [{"enum": "Perks.Strength"}, strength]))
    if aiming is not None:
        steps.append(call("player", "setPerkLevelDebug", [{"enum": "Perks.Aiming"}, aiming]))
    steps.append({"op": "zombie_at", "as": "z", "dx": round(dx, 6), "dy": round(dy, 6), "face": face, "health": health})
    if hit_time is not None:
        steps.append(call("z", "setHitTime", [hit_time]))
    steps += [call("z", "Hit", [ref("w"), ref("player"), damage, ignore, delta, remote], read=True),     # 0: the damage returned
              call("z", "getHealth", read=True),                                                         # 1
              call("z", "getHitForce", read=True),                                                       # 2
              call("z", "getStaggerTimeMod", read=True),                                                 # 3
              call("z", "getHitTime", read=True),                                                        # 4
              call("z", "isStaggerBack", read=True),                                                     # 5
              call("z", "isDead", read=True),                                                            # 6
              call("player", "getHittingMod", read=True),                                                # 7
              call("player", "getWeaponLevel", read=True)]                                               # 8
    desc = {"weapon": weapon, "rec": rec, "skill": skill, "strength": strength, "both": both, "face": face, "bearing": bearing, "damage": damage,
            "delta": delta, "hit_time": hit_time, "remote": remote, "ignore": ignore, "health": health, "aiming": aiming}
    return {"format": FMT, "id": cid, "area": "combat", "rule": "H1", "tier": "exact", "note": note,
            "setup": {"multiplier": 4.5, "place": "indoors"}, "desc": desc, "steps": steps}


def hit_cases(table):
    out = []
    mk = lambda w: table[w]
    # weapon x hands x skill (facing the attacker, damage 1, delta 1)
    for w in HIT_WEAPONS:
        for skill in (0, 1, 2, 3, 5, 8, 10):
            for hands in (("both", "one") if table[w]["two_handed"] else ("auto",)):
                out.append(hit_case(f"combat.hit.{w.split('.')[1]}.skill{skill}.{hands}", w, mk(w), skill=skill, hands=hands))
    # strength changes the stagger and the hit force, not the damage
    for s in range(11):
        out.append(hit_case(f"combat.hit.bat.strength{s}", "Base.BaseballBat", mk("Base.BaseballBat"), strength=s, skill=2))
        out.append(hit_case(f"combat.hit.axe.strength{s}", "Base.Axe", mk("Base.Axe"), strength=s, skill=2))
    # facing: every 15 degrees from several sides of the target, plus the cone edge
    for bearing in (0.0, 90.0, 200.0):
        for face in list(range(0, 360, 15)) + [bearing + 180 - 67.4, bearing + 180 - 67.6, bearing + 180 + 67.4, bearing + 180 + 67.6]:
            out.append(hit_case(f"combat.hit.facing.b{number_text(bearing)}.f{number_text(round(face % 360, 1))}", "Base.BaseballBat", mk("Base.BaseballBat"),
                                skill=3, face=face % 360, bearing=bearing))
    for face in (0.0, 180.0, 90.0):
        out.append(hit_case(f"combat.hit.facing.pistol.f{number_text(face)}", "Base.Pistol", mk("Base.Pistol"), face=face))
    # the damage and delta factors
    for ds in (0.0, 0.25, 0.5, 1.0, 1.7, 3.0, 10.0, 250.0):
        for md in (0.25, 0.5, 1.0, 2.0, 3.0):
            out.append(hit_case(f"combat.hit.factors.d{number_text(ds)}.m{number_text(md)}", "Base.BaseballBat", mk("Base.BaseballBat"), damage=ds, delta=md, skill=1))
    # repeated hits on one zombie (the count of recent hits)
    for ds in (0.5, 2.0, 7.0):          # a thrown weapon (explosive, trap) takes a fixed rule
        out.append(hit_case(f"combat.hit.thrown.d{number_text(ds)}", "Base.PipeBomb", mk("Base.PipeBomb"), damage=ds, delta=2.0))
        out.append(hit_case(f"combat.hit.thrown.noise.d{number_text(ds)}", "Base.NoiseTrap", mk("Base.NoiseTrap"), damage=ds))
    for md in (0.5, 2.0, 3.0):
        for ds in (0.5, 2.0):
            out.append(hit_case(f"combat.hit.remote.d{number_text(ds)}.m{number_text(md)}", "Base.BaseballBat", mk("Base.BaseballBat"), damage=ds, delta=md, remote=True, skill=3, strength=4))
            out.append(hit_case(f"combat.hit.remote.pistol.d{number_text(ds)}.m{number_text(md)}", "Base.Pistol", mk("Base.Pistol"), damage=ds, delta=md, remote=True))
    for h in range(0, 12):
        out.append(hit_case(f"combat.hit.count{h}.bat", "Base.BaseballBat", mk("Base.BaseballBat"), hit_time=h, skill=4))
        out.append(hit_case(f"combat.hit.count{h}.pistol", "Base.Pistol", mk("Base.Pistol"), hit_time=h))
    # the remote and ignore-damage flags, kills
    for remote in (False, True):
        for ignore in (False, True):
            for ds in (0.0, 1.0, 5.0):
                out.append(hit_case(f"combat.hit.flags.r{int(remote)}i{int(ignore)}.d{number_text(ds)}", "Base.BaseballBat", mk("Base.BaseballBat"), remote=remote, ignore=ignore, damage=ds))
                out.append(hit_case(f"combat.hit.flags.pistol.r{int(remote)}i{int(ignore)}.d{number_text(ds)}", "Base.Pistol", mk("Base.Pistol"), remote=remote, ignore=ignore, damage=ds))
    for health in (0.0, 0.01, 0.05, 0.0675, 0.07, 0.2, 1.0, 3.8):
        out.append(hit_case(f"combat.hit.kill.bat.h{number_text(health)}", "Base.BaseballBat", mk("Base.BaseballBat"), health=health))
        out.append(hit_case(f"combat.hit.kill.pistol.h{number_text(health)}", "Base.Pistol", mk("Base.Pistol"), health=health))
    # every weapon of the game once: hands as the script says
    for w in sorted(table):
        out.append(hit_case(f"combat.hit.all.{w}", w, table[w], skill=4, strength=3))
    return out


def hit2_cases(table):
    """Second wave of hit cases: axes at every skill level, the ignore-damage hit force, a wider sweep of facing, health at the kill edge."""
    out = []
    mk = lambda w: table[w]
    axes = [w for w in ("Base.Axe", "Base.HandAxe", "Base.Hatchet", "Base.WoodAxe", "Base.PickAxe", "Base.Axe_Old") if w in table]
    for w in axes:
        for skill in range(11):
            out.append(hit_case(f"combat.hit2.axe.{w.split('.')[1]}.s{skill}", w, mk(w), skill=skill))
    for w in ("Base.BaseballBat", "Base.Machete", "Base.Spear", "Base.SpearCrafted", "Base.Sledgehammer", "Base.ClubHammer", "Base.PipeBomb"):
        if w in table:
            for skill in (6, 7, 8, 9, 10):
                out.append(hit_case(f"combat.hit2.high.{w.split('.')[1]}.s{skill}", w, mk(w), skill=skill))
    for ds in (0.1, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 5.0):
        for md in (1.0, 2.0):
            for strength in (0, 5, 10):
                out.append(hit_case(f"combat.hit2.ignore.d{number_text(ds)}.m{number_text(md)}.s{strength}", "Base.BaseballBat", mk("Base.BaseballBat"), damage=ds, delta=md, ignore=True, strength=strength, skill=2))
    for bearing in (30.0, 45.0, 135.0, 225.0, 300.0, 330.0):
        for face in range(0, 360, 15):
            out.append(hit_case(f"combat.hit2.facing.b{number_text(bearing)}.f{face}", "Base.BaseballBat", mk("Base.BaseballBat"), skill=3, face=float(face), bearing=bearing))
    for face in (22.4, 22.6, 67.4, 67.6, 112.4, 112.6, 157.4, 157.6):
        out.append(hit_case(f"combat.hit2.quant.f{number_text(face)}", "Base.BaseballBat", mk("Base.BaseballBat"), skill=3, face=face, bearing=180.0))
    return out


def hit3_cases(table):
    """The facing threshold: the zombie faces a compass direction exactly; the attacker's direction is swept in one degree steps around 60 to 90 degrees from it."""
    out = []
    bat = table["Base.BaseballBat"]
    for face in (0.0, 90.0, 225.0):
        for diff in list(range(58, 91, 1)):
            for side in (1, -1):
                to_attacker = (face + side * diff) % 360.0
                bearing = (to_attacker + 180.0) % 360.0
                out.append(hit_case(f"combat.hit3.f{int(face)}.d{diff}.{'p' if side > 0 else 'm'}", "Base.BaseballBat", bat, skill=3, face=face, bearing=bearing))
    for skill in (4, 5, 6, 7):
        for w in ("Base.Axe", "Base.HandAxe", "Base.Hatchet", "Base.MeatCleaver"):
            if w in table:
                out.append(hit_case(f"combat.hit3.axe.{w.split('.')[1]}.s{skill}", w, table[w], skill=skill))
    return out


# ------------------------------------------------------------------ which body part a hit lands on (statistical)
PART_DRAWS = 4000


def part_case(cid, weapon, rec, hands="auto"):
    both = hands == "both" or (hands == "auto" and rec["two_handed"])
    steps = [call("@", "instanceItem", [weapon], as_="w"), call("player", "setPrimaryHandItem", [ref("w")])]
    if both:
        steps.append(call("player", "setSecondaryHandItem", [ref("w")]))
    steps.append({"op": "zombie_at", "as": "z", "dx": 1.0, "dy": 0.0, "face": 180.0, "health": 100.0})       # one zombie, reset between hits (a zombie object is heavy)
    steps.append({"op": "repeat", "n": PART_DRAWS, "steps": [
        call("z", "setHealth", [100.0]), call("z", "setHitTime", [0]),
        call("z", "Hit", [ref("w"), ref("player"), 1.0, False, 1.0, False]),
        call("z", "getLastHitPart", read=True)]})
    return {"format": FMT, "id": cid, "area": "combat", "rule": "H3", "tier": "statistical", "note": "", "setup": {"multiplier": 4.5, "place": "indoors"},
            "desc": {"weapon": weapon, "draws": PART_DRAWS}, "steps": steps}


def part_cases(table):
    return [part_case("combat.hitpart.bat", "Base.BaseballBat", table["Base.BaseballBat"]),
            part_case("combat.hitpart.axe", "Base.Axe", table["Base.Axe"]),
            part_case("combat.hitpart.knife", "Base.KitchenKnife", table["Base.KitchenKnife"]),
            part_case("combat.hitpart.pistol", "Base.Pistol", table["Base.Pistol"]),
            part_case("combat.hitpart.shotgun", "Base.Shotgun", table["Base.Shotgun"])]


# ------------------------------------------------------------------ the weapon level of every weapon (exact)
def level_case(cid, weapon, rec):
    """The weapon level at the weapon's own skill 0 to 10; the other melee skills are held at (skill + 5) mod 11 (they must not matter). 11 reads."""
    steps = [call("@", "instanceItem", [weapon], as_="w"), call("player", "setPrimaryHandItem", [ref("w")])]
    for skill in range(11):
        for perk in MELEE_PERKS:
            steps.append(call("player", "setPerkLevelDebug", [{"enum": f"Perks.{perk}"}, skill if perk == rec["perk"] else (skill + 5) % 11]))
        steps.append(call("player", "getWeaponLevel", read=True))
    return {"format": FMT, "id": cid, "area": "combat", "rule": "C2.2", "tier": "exact", "note": "", "setup": {"multiplier": 4.5, "place": "indoors"},
            "desc": {"weapon": weapon, "rec": rec}, "steps": steps}


def level_cases(table):
    return [level_case(f"combat.level.{w}", w, table[w]) for w in sorted(table)]


# ------------------------------------------------------------------ the critical chance of a ranged weapon by distance, Aiming and the Marksman trait (exact)
RANGED_CRIT_WEAPONS = ("Base.Pistol", "Base.Revolver", "Base.Shotgun", "Base.HuntingRifle", "Base.AssaultRifle", "Base.Pistol2", "Base.DoubleBarrelShotgun")
RANGED_CRIT_DISTANCES = (0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 3.5, 4.0, 6.0, 10.0, 15.0, 25.0)


def ranged_crit_case(cid, weapon, aiming, distance, trait=None, panic=None, endurance=None):
    steps = [call("@", "instanceItem", [weapon], as_="w"), call("player", "setPrimaryHandItem", [ref("w")])]
    if weapon in ("Base.Shotgun", "Base.HuntingRifle", "Base.AssaultRifle", "Base.DoubleBarrelShotgun"):
        steps.append(call("player", "setSecondaryHandItem", [ref("w")]))
    steps.append(call("player", "setPerkLevelDebug", [{"enum": "Perks.Aiming"}, aiming]))
    if trait:
        steps += [call("player", "getCharacterTraits", as_="traits"), call("traits", "add", [{"enum": f"CharacterTrait.{trait}"}])]
    stats = []
    if panic is not None:
        stats.append(call("player", "getStats", as_="stats0"))
        stats.append(call("stats0", "set", [{"enum": "CharacterStat.PANIC"}, panic]))
    steps += stats
    steps += [{"op": "repeat", "n": 2, "steps": [call("player", "update")]},
              {"op": "zombie_at", "as": "z", "dx": distance, "dy": 0.0, "face": 180.0},
              call("w", "getCriticalChance", read=True),
              call("player", "calculateCritChance", [ref("z")], read=True)]
    return {"format": FMT, "id": cid, "area": "combat", "rule": "F3", "tier": "exact", "note": "", "setup": {"multiplier": 4.5, "place": "indoors"},
            "desc": {"weapon": weapon, "rec": _TABLE[weapon], "aiming": aiming, "distance": distance, "trait": trait, "panic": panic}, "steps": steps}


def ranged_crit_cases():
    out = []
    for w in RANGED_CRIT_WEAPONS:
        for d in RANGED_CRIT_DISTANCES:
            for aiming in (0, 3, 6, 10):
                out.append(ranged_crit_case(f"combat.critranged.{w.split('.')[1]}.d{number_text(d)}.a{aiming}", w, aiming, d))
    for aiming in range(11):
        for d in (0.0, 2.0, 8.0):
            out.append(ranged_crit_case(f"combat.critranged.pistol.aim{aiming}.d{number_text(d)}", "Base.Pistol", aiming, d))
    for trait in ("MARKSMAN", "DESENSITIZED", "NERVOUS"):
        for d in (0.0, 2.0, 8.0):
            out.append(ranged_crit_case(f"combat.critranged.trait.{trait.lower()}.d{number_text(d)}", "Base.Pistol", 3, d, trait=trait))
    for panic in (10.0, 40.0, 70.0, 90.0):
        out.append(ranged_crit_case(f"combat.critranged.panic{number_text(panic)}", "Base.Pistol", 3, 2.0, panic=panic))
    return out


# ------------------------------------------------------------------ the clumsy-shooter term of the jam chance and the by-hand ejection key (statistical)
JAM2_DRAWS = 25000


def jam2_case(cid, weapon, jam_chance, aiming, strength, racking):
    steps = [call("@", "instanceItem", [weapon], as_="w"), *([call("w", "setJamGunChance", [jam_chance])] if jam_chance is not None else []),
             call("player", "setPerkLevelDebug", [{"enum": "Perks.Aiming"}, aiming]), call("player", "setPerkLevelDebug", [{"enum": "Perks.Strength"}, strength]),
             call("w", "getJamGunChance", read=True),
             {"op": "repeat", "n": JAM2_DRAWS, "steps": [call("w", "setJammed", [False]), call("w", "checkJam", [ref("player"), racking], read=True)]}]
    return {"format": FMT, "id": cid, "area": "combat", "rule": "F1", "tier": "statistical", "note": "", "setup": {"multiplier": 4.5, "place": "indoors"},
            "desc": {"weapon": weapon, "rec": _TABLE[weapon], "jam_chance": jam_chance, "aiming": aiming, "strength": strength, "racking": racking, "draws": JAM2_DRAWS}, "steps": steps}


def jam2_cases():
    out = []
    for w in ("Base.Pistol", "Base.Revolver"):
        for aiming, strength, label in ((0, 0, "clumsy"), (10, 10, "skilled")):
            for racking in (False, True):
                if label == "skilled" and racking:
                    continue
                out.append(jam2_case(f"combat.jam2.{w.split('.')[1]}.{label}.r{int(racking)}", w, 1.0, aiming, strength, racking))
    out.append(jam2_case("combat.jam2.Revolver.native.clumsy.r0", "Base.Revolver", None, 0, 0, False))
    return out


# ------------------------------------------------------------------ the duration factor of a swing (calculateCombatSpeed): a random factor 1.1 to 1.2 on a deterministic base
SPEED_READS = 120


def speed_case(cid, weapon, rec, skill=0, fitness=0, both=None, endurance=1.0, load=0.0, pain=None, injury=None, wear=None, trait=None, strength=5):
    both = rec["two_handed"] if both is None else both
    steps = [call("@", "instanceItem", [weapon], as_="w"), call("player", "setPrimaryHandItem", [ref("w")])]
    if both:
        steps.append(call("player", "setSecondaryHandItem", [ref("w")]))
    for perk in MELEE_PERKS:
        steps.append(call("player", "setPerkLevelDebug", [{"enum": f"Perks.{perk}"}, skill]))
    steps += [call("player", "setPerkLevelDebug", [{"enum": "Perks.Fitness"}, fitness]), call("player", "setPerkLevelDebug", [{"enum": "Perks.Strength"}, strength])]
    if trait:
        steps += [call("player", "getCharacterTraits", as_="traits"), call("traits", "add", [{"enum": f"CharacterTrait.{trait}"}])]
    if load:
        steps += [call("@", "instanceItem", ["Base.Nails"], as_="ballast"), call("ballast", "setActualWeight", [load]), call("inventory", "AddItem", [ref("ballast")])]
    if wear:
        for i, full in enumerate(wear):
            steps += [call("@", "instanceItem", [full], as_=f"cl{i}"), call("inventory", "AddItem", [ref(f"cl{i}")]), call(f"cl{i}", "getBodyLocation", as_=f"loc{i}"),
                      call("player", "setWornItem", [ref(f"loc{i}"), ref(f"cl{i}")])]
    if injury:
        part, kind, value = injury
        steps += [call("player", "getBodyDamage", as_="bd"), call("bd", "getBodyPart", [{"enum": f"BodyPartType.{part}"}], as_="bp"), call("bp", kind, [value])]
    if pain:
        steps += [call("player", "getBodyDamage", as_="bd2"), call("bd2", "getBodyPart", [{"enum": f"BodyPartType.{pain[0]}"}], as_="bp2"), call("bp2", "setAdditionalPain", [pain[1]])]
    steps += [call("stats", "set", [{"enum": "CharacterStat.ENDURANCE"}, endurance]), {"op": "repeat", "n": 2, "steps": [call("player", "update")]}]
    steps += [call("player", "getMoodles", as_="moodles"), call("moodles", "getMoodleLevel", [{"enum": "MoodleType.ENDURANCE"}], read=True),
              call("moodles", "getMoodleLevel", [{"enum": "MoodleType.HEAVY_LOAD"}], read=True), call("player", "getWeaponLevel", read=True),
              {"op": "repeat", "n": SPEED_READS, "steps": [call("player", "calculateCombatSpeed", read=True)]}]
    return {"format": FMT, "id": cid, "area": "combat", "rule": "C5", "tier": "statistical", "note": "", "setup": {"multiplier": 4.5, "place": "indoors"},
            "desc": {"weapon": weapon, "rec": rec, "skill": skill, "fitness": fitness, "both": both, "endurance": endurance, "load": load, "pain": pain,
                     "injury": injury, "wear": wear, "trait": trait, "strength": strength}, "steps": steps}


def speed_cases(table):
    out = []
    mk = lambda w: table[w]
    for w in ("Base.BaseballBat", "Base.Axe", "Base.KitchenKnife", "Base.Machete", "Base.Sledgehammer", "Base.Crowbar", "Base.Pistol", "Base.Shotgun", "Base.SpearCrafted", "Base.HuntingKnife"):
        for skill, fit in ((0, 0), (4, 2), (7, 5), (10, 10)):
            out.append(speed_case(f"combat.speed.{w.split('.')[1]}.s{skill}f{fit}", w, mk(w), skill=skill, fitness=fit))
    bat = mk("Base.BaseballBat")
    out.append(speed_case("combat.speed.bat.onehand.s10", "Base.BaseballBat", bat, skill=10, fitness=10, both=False))
    out.append(speed_case("combat.speed.sledge.onehand.s10", "Base.Sledgehammer", mk("Base.Sledgehammer"), skill=10, fitness=10, both=False))
    out.append(speed_case("combat.speed.axe.axeman.s10", "Base.Axe", mk("Base.Axe"), skill=10, fitness=10, trait="AXEMAN"))
    out.append(speed_case("combat.speed.axe.onehand.s10", "Base.Axe", mk("Base.Axe"), skill=10, fitness=10, both=False))
    for e in (1.0, 0.8, 0.7, 0.55, 0.4, 0.2, 0.05):
        out.append(speed_case(f"combat.speed.bat.endurance{number_text(e)}", "Base.BaseballBat", bat, skill=10, fitness=10, endurance=e))
    for load in (7.0, 9.0, 10.5, 12.0, 14.0):
        out.append(speed_case(f"combat.speed.bat.load{number_text(load)}", "Base.BaseballBat", bat, skill=10, fitness=10, load=load))
    out.append(speed_case("combat.speed.bat.load10p5.endurance0p4", "Base.BaseballBat", bat, skill=10, fitness=10, load=10.5, endurance=0.4))
    for part in ("Hand_R", "Hand_L", "ForeArm_R", "ForeArm_L", "UpperArm_R", "UpperArm_L", "Torso_Upper", "Head"):
        for value in (15.0, 40.0, 100.0):
            out.append(speed_case(f"combat.speed.bat.pain.{part}.{number_text(value)}", "Base.BaseballBat", bat, skill=10, fitness=10, pain=(part, value)))
    for kind, value in (("setScratchTime", 5.0), ("setCutTime", 8.0), ("setBurnTime", 6.0), ("setDeepWoundTime", 5.0), ("setBiteTime", 5.0), ("setFractureTime", 20.0)):
        for part in ("Hand_R", "ForeArm_L"):
            out.append(speed_case(f"combat.speed.bat.injury.{part}.{kind}", "Base.BaseballBat", bat, skill=10, fitness=10, injury=(part, kind, value)))
    for full in ("Base.Jacket_Padded", "Base.Gloves_LeatherGloves", "Base.Vest_BulletPolice", "Base.Jumper_RoughWool", "Base.Shirt_Denim", "Base.Gloves_Surgical", "Base.Jacket_Fireman", "Base.Shoes_Black"):
        out.append(speed_case(f"combat.speed.bat.wear.{full.split('.')[1]}", "Base.BaseballBat", bat, skill=10, fitness=10, wear=[full]))
    return out


def speed2_cases(table):
    """Second wave of swing-speed states: right-arm pain and injuries in steps, clothing items of every modifier and in pairs, heavy weapons with the other terms."""
    out = []
    bat, sledge, axe = table["Base.BaseballBat"], table["Base.Sledgehammer"], table["Base.Axe"]
    for part in ("Hand_R", "ForeArm_R", "UpperArm_R"):
        for value in (16.0, 18.0, 20.0, 22.0, 25.0, 28.0, 31.0, 35.0):
            out.append(speed_case(f"combat.speed2.pain.{part}.{number_text(value)}", "Base.BaseballBat", bat, skill=10, fitness=10, pain=(part, value)))
        for kind, values in (("setScratchTime", (2.0, 10.0, 25.0)), ("setCutTime", (3.0, 10.0, 25.0)), ("setBurnTime", (2.0, 8.0, 15.0)), ("setDeepWoundTime", (3.0, 10.0, 20.0)),
                             ("setBiteTime", (1.0, 5.0)), ("setFractureTime", (3.0, 12.0)), ("setStitchTime", (4.0,)), ("setBandaged", (True,))):
            for value in values:
                step_value = value
                out.append(speed_case(f"combat.speed2.injury.{part}.{kind}.{number_text(value)}", "Base.BaseballBat", bat, skill=10, fitness=10, injury=(part, kind, step_value)))
    for value in (6.0, 12.0):
        out.append(speed_case(f"combat.speed2.pain.Hand_R.low{number_text(value)}", "Base.BaseballBat", bat, skill=10, fitness=10, pain=("Hand_R", value)))
    clothes = ("Base.Ghillie_Top", "Base.Gloves_IceHockeyGloves", "Base.Shoulderpad_Metal_R", "Base.Shoulderpad_Football_L", "Base.Cuirass_Metal", "Base.Chainmail_SleeveFull_R",
               "Base.JacketLong_Black", "Base.Jacket_Police", "Base.Chainmail_Hand_L", "Base.ElbowPad_Left", "Base.Chainmail_SleeveFull_L", "Base.Jacket_Padded")
    for full in clothes:
        out.append(speed_case(f"combat.speed2.wear.{full.split('.')[1]}", "Base.BaseballBat", bat, skill=10, fitness=10, wear=[full]))
    for a, b in (("Base.Cuirass_Metal", "Base.Gloves_IceHockeyGloves"), ("Base.Shoulderpad_Metal_R", "Base.Chainmail_SleeveFull_L"), ("Base.Jacket_Police", "Base.ElbowPad_Left"),
                 ("Base.Cuirass_Metal", "Base.Chainmail_SleeveFull_L")):
        out.append(speed_case(f"combat.speed2.wear.pair.{a.split('.')[1]}.{b.split('.')[1]}", "Base.BaseballBat", bat, skill=10, fitness=10, wear=[a, b]))
    out.append(speed_case("combat.speed2.heavy.endurance2", "Base.Sledgehammer", sledge, skill=10, fitness=10, endurance=0.4))
    out.append(speed_case("combat.speed2.heavy.clothing", "Base.Sledgehammer", sledge, skill=10, fitness=10, wear=["Base.Cuirass_Metal"]))
    out.append(speed_case("combat.speed2.heavy.scratchhand", "Base.Sledgehammer", sledge, skill=10, fitness=10, injury=("Hand_R", "setScratchTime", 10.0)))
    out.append(speed_case("combat.speed2.heavy.load", "Base.Sledgehammer", sledge, skill=10, fitness=10, load=14.0))
    out.append(speed_case("combat.speed2.axe.axeman.onehand", "Base.Axe", axe, skill=10, fitness=10, trait="AXEMAN", both=False))
    out.append(speed_case("combat.speed2.axe.axeman.endurance", "Base.Axe", axe, skill=10, fitness=10, trait="AXEMAN", endurance=0.4))
    for load in (16.0, 18.0, 20.0, 23.0):
        out.append(speed_case(f"combat.speed2.bat.load{number_text(load)}", "Base.BaseballBat", bat, skill=10, fitness=10, load=load))
    return out


# ------------------------------------------------------------------ phobias by room size and the nutrition weight (exact reads of single updates)
def phobia_cases():
    out = []
    for nth_size in ((2, 3), (4, 6), (7, 9), (10, 12), (13, 16), (17, 20), (21, 28), (29, 40), (41, 60)):
        for trait in ("CLAUSTROPHOBIC", None):
            steps = [{"op": "player_in_room", "as": "player", "min": nth_size[0], "max": nth_size[1], "nth": 1, "read": True},
                     call("player", "getCharacterTraits", as_="traits")]
            if trait:
                steps.append(call("traits", "add", [{"enum": f"CharacterTrait.{trait}"}]))
            steps += [call("player", "getStats", as_="st"), call("player", "update"), call("st", "get", [{"enum": "CharacterStat.PANIC"}], read=True),
                      call("player", "update"), call("st", "get", [{"enum": "CharacterStat.PANIC"}], read=True)]
            out.append({"format": FMT, "id": f"combat.phobia.room{nth_size[0]}to{nth_size[1]}.{(trait or 'none').lower()}", "area": "combat", "rule": "T8b", "tier": "exact", "note": "",
                        "setup": {"multiplier": 4.5, "minutes_per_day": 90, "server": {"SleepAllowed": True, "SleepNeeded": True}}, "steps": steps})
    for mult in (1.0, 2.0, 9.0):
        for mpd in (30, 90, 180):
            steps = [{"op": "player_in_room", "as": "player", "min": 10, "max": 20, "nth": 1, "read": True}, call("player", "getCharacterTraits", as_="traits"),
                     call("traits", "add", [{"enum": "CharacterTrait.CLAUSTROPHOBIC"}]), call("player", "getStats", as_="st"), call("player", "update"),
                     call("st", "get", [{"enum": "CharacterStat.PANIC"}], read=True)]
            out.append({"format": FMT, "id": f"combat.phobia.m{number_text(mult)}d{mpd}", "area": "combat", "rule": "T8b", "tier": "exact", "note": "",
                        "setup": {"multiplier": mult, "minutes_per_day": mpd, "server": {"SleepAllowed": True, "SleepNeeded": True}}, "steps": steps})
    return out


def nutrition_cases():
    out = []
    for w in (35.0, 50.0, 60.0, 70.0, 74.0, 74.9, 75.0, 75.1, 80.0, 100.0):
        for mult in (1.0, 4.5):
            steps = [call("player", "getNutrition", as_="nu"), call("nu", "setWeight", [w])]
            for count in (1, 20):
                steps += [{"op": "repeat", "n": count if count == 1 else count - 1, "steps": [call("player", "update")]},
                          call("nu", "getWeight", read=True), call("nu", "getCalories", read=True), call("nu", "getProteins", read=True), call("nu", "getCarbohydrates", read=True),
                          call("nu", "getLipids", read=True), call("nu", "isIncWeight", read=True), call("nu", "isDecWeight", read=True)]
            out.append({"format": FMT, "id": f"combat.nutrition.w{number_text(w)}.m{number_text(mult)}", "area": "combat", "rule": "N1", "tier": "exact", "note": "",
                        "setup": {"multiplier": mult, "minutes_per_day": 90, "place": "outdoors", "server": {"SleepAllowed": True, "SleepNeeded": True}}, "steps": steps})
    return out


def speed_all_cases(table):
    """Every weapon of the scripts: 30 reads of the swing duration factor at all melee skills and Fitness 0, then at 10 (the weapon held in both hands when it is two-handed)."""
    out = []
    for w in sorted(table):
        rec = table[w]
        steps = [call("@", "instanceItem", [w], as_="w"), call("player", "setPrimaryHandItem", [ref("w")])]
        if rec["two_handed"]:
            steps.append(call("player", "setSecondaryHandItem", [ref("w")]))
        for level in (0, 10):
            for perk in MELEE_PERKS + ("Fitness",):
                steps.append(call("player", "setPerkLevelDebug", [{"enum": f"Perks.{perk}"}, level]))
            steps += [{"op": "repeat", "n": 30, "steps": [call("player", "calculateCombatSpeed", read=True)]}]
        out.append({"format": FMT, "id": f"combat.speedall.{w}", "area": "combat", "rule": "C5", "tier": "statistical", "note": "", "setup": {"multiplier": 4.5, "place": "indoors"},
                    "desc": {"weapon": w, "rec": rec}, "steps": steps})
    return out


# ------------------------------------------------------------------ the weather factor of a zombie's hearing (exact)
def weather_cases():
    out = []
    for rain in (0.0, 0.2, 0.5, 0.8, 1.0):
        for fog in (0.0, 0.3, 0.6, 1.0):
            for wind in (0.0, 0.5, 1.0):
                climate = {"PRECIPITATION_INTENSITY": rain, "FOG_INTENSITY": fog, "WIND_INTENSITY": wind}
                steps = [{"op": "zombie_at", "as": "z", "dx": 1.0, "dy": 0.0}, call("z", "getWeatherHearingMultiplier", read=True)]
                out.append({"format": FMT, "id": f"combat.weather.r{number_text(rain)}f{number_text(fog)}w{number_text(wind)}", "area": "combat", "rule": "N7b", "tier": "exact", "note": "",
                            "setup": {"multiplier": 4.5, "place": "outdoors", "climate": climate}, "desc": {"rain": rain, "fog": fog, "wind": wind}, "steps": steps})
    return out


_TABLE = {}


def main():
    table = weapon_table()
    _TABLE.update(table)
    hit = hit_cases(table)
    print("hit", write("hit.jsonl", hit))
    print("hit2", write("hit2.jsonl", hit2_cases(table)))
    print("hit3", write("hit3.jsonl", hit3_cases(table)))
    print("phobia", write("phobia.jsonl", phobia_cases()))
    print("nutrition", write("nutrition.jsonl", nutrition_cases()))
    print("hitpart", write("hitpart.jsonl", part_cases(table)))
    print("weaponlevel", write("weaponlevel.jsonl", level_cases(table)))
    print("critranged", write("critranged.jsonl", ranged_crit_cases()))
    print("jam2", write("jam2.jsonl", jam2_cases()))
    print("combatspeed", write("combatspeed.jsonl", speed_cases(table)))
    print("weather", write("weather.jsonl", weather_cases()))
    print("combatspeed2", write("combatspeed2.jsonl", speed2_cases(table)))
    print("combatspeedall", write("combatspeedall.jsonl", speed_all_cases(table)))
    print("weapons", len(table))


if __name__ == "__main__":
    main()
