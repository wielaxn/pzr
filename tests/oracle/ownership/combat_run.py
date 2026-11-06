#!/usr/bin/env python3
"""Melee damage rolled by the server (spec/sim/movement-combat.md C-rules), on the stock dedicated server with two protocol bots.

    python3 tests/oracle/ownership/combat_run.py meleedmg [--debug] [--port N]

The hit report of a player against a zombie normally carries the damage the attacking client rolled. A claim outside 0 to 200 is
replaced by the server's own roll for the weapon and the attacker's state (anti-cheat D2 in spec/protocol/simulation-ownership.md); this
phase sends such claims and reads the number the server relays to the second bot, for several weapons and attacker states. Results:
.local/golden/ownership/<run id>/events.jsonl ("melee_sample" lines). Builds on net_run.py; private port, scratch server, exact-pid stop."""
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[2] / "tools" / "protocol"))
import net_run  # noqa: E402
from net_run import LUA_PLAYER, give_item, hit_zombie_packet, register  # noqa: E402
import net_phases  # noqa: E402,F401  (registers the earlier phases and two_bots)
from net_phases import two_bots  # noqa: E402

HIT = 152
SERVER_ROLL_CLAIM = 250.0        # a claimed damage above 200 makes the server roll its own
SPACING_S = 0.4                  # hits per second stay below the attack-rate check
WEAPON_PERKS = "Axe Blunt SmallBlunt LongBlade SmallBlade Spear"
WEAPONS = ["Base.BaseballBat", "Base.Axe", "Base.Crowbar", "Base.KitchenKnife", "Base.Machete", "Base.Sledgehammer"]


def zombie_ids(run, x, y, radius=6):
    """Online ids of the zombies near (x, y) and their distances to botA, as two lists in the same order."""
    out = run.lua(LUA_PLAYER + "local a = pl('botA') local zl = getCell():getZombieList() local ids, ds = {}, {} for i = 0, zl:size() - 1 do local z = zl:get(i) "
                  f"if math.abs(z:getX() - {x}) < {radius} and math.abs(z:getY() - {y}) < {radius} then ids[#ids + 1] = z:getOnlineID() "
                  "ds[#ds + 1] = string.format('%.3f', math.sqrt((z:getX() - a:getX()) ^ 2 + (z:getY() - a:getY()) ^ 2)) end end "
                  "emit('ids=' .. table.concat(ids, ',') .. ' dist=' .. table.concat(ds, ','))")
    text = " ".join(out)
    ids = [int(v) for v in text.split("ids=")[1].split()[0].split(",") if v] if "ids=" in text else []
    ds = [float(v) for v in text.split("dist=")[1].split()[0].split(",") if v] if "dist=" in text else []
    return ids, ds


def strip_zombies(run, x, y, naked=True):
    return run.lua("local zl = getCell():getZombieList() local n, w = 0, 0 for i = 0, zl:size() - 1 do local z = zl:get(i) "
                   f"if math.abs(z:getX() - {x}) < 6 and math.abs(z:getY() - {y}) < 6 then n = n + 1 w = w + z:getWornItems():size() "
                   f"{'z:clearWornItems()' if naked else ''} end end emit('zombies=' .. n .. ' worn=' .. w)")


def set_attacker(run, perk_level=0, strength=5, endurance=None, fatigue=None, panic=None, stress=None):
    lua = (LUA_PLAYER + "local p = pl('botA') for _, name in ipairs({%s}) do p:setPerkLevelDebug(Perks[name], %d) end "
           % (", ".join(f"'{n}'" for n in WEAPON_PERKS.split()), perk_level))
    lua += f"p:setPerkLevelDebug(Perks.Strength, {strength}) "
    st = {"ENDURANCE": endurance, "FATIGUE": fatigue, "PANIC": panic, "STRESS": stress}
    for k, v in st.items():
        if v is not None:
            lua += f"p:getStats():set(CharacterStat.{k}, {v}) "
    lua += ("local m = p:getMoodles() emit(string.format('end=%d tired=%d panic=%d stress=%d heavy=%d', m:getMoodleLevel(MoodleType.ENDURANCE), "
            "m:getMoodleLevel(MoodleType.TIRED), m:getMoodleLevel(MoodleType.PANIC), m:getMoodleLevel(MoodleType.STRESS), "
            "m:getMoodleLevel(MoodleType.HEAVY_LOAD)))")
    return run.lua(lua)


def equip(run, item_type):
    item, _ = give_item(run, "botA", item_type)
    run.lua(LUA_PLAYER + f"local p = pl('botA') local it = p:getInventory():getItemById({item}) "
            "if it then p:setPrimaryHandItem(it) if it:isTwoHandWeapon() then p:setSecondaryHandItem(it) end emit('equipped ' .. it:getFullType() "
            "..  ' min=' .. it:getMinDamage() .. ' max=' .. it:getMaxDamage() .. ' mod=' .. it:getDamageMod(p) .. ' hit=' .. p:getHittingMod()) end")
    return item


def batch(run, a, label, weapon_type, count, naked=True, state=None, restate_each=False, dx=2):
    state = dict(state or {})
    state.setdefault('endurance', 1.0)
    state.setdefault('fatigue', 0.0)
    item = equip(run, weapon_type)
    attacker = set_attacker(run, **state)
    run.event("melee_batch", label=label, weapon=weapon_type, count=count, naked=naked, state=state, attacker=attacker)
    x, y = int(a.x) + dx, int(a.y)
    run.spawn(x, y, count)
    time.sleep(3.0)
    ids, dists = zombie_ids(run, x, y)
    run.event("melee_zombies", label=label, found=len(ids), worn=strip_zombies(run, x, y, naked))
    t0 = time.time()
    sent = 0
    for zid in ids[:count]:
        if restate_each:
            set_attacker(run, **state)
        run.send(a, HIT, hit_zombie_packet(0, item, a.online_id, zid, SERVER_ROLL_CLAIM))
        sent += 1
        time.sleep(SPACING_S)
    time.sleep(1.5)
    seen = run.decoded("botB", t0, {HIT}, "s2c")
    damages = [h["damage"] for s in seen for r in (s["body"] or {}).get("reports", []) for h in r["hits"]]
    run.event("melee_sample", label=label, weapon=weapon_type, naked=naked, state=state, sent=sent, damages=damages, distances=dists[:count])
    run.lua(LUA_PLAYER + "local p = pl('botA') p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) p:getInventory():clear() emit('cleared items')")
    run.lua("local zl = getCell():getZombieList() for i = zl:size() - 1, 0, -1 do local z = zl:get(i) z:removeFromWorld() z:removeFromSquare() end emit('cleared')")
    time.sleep(1.0)
    return damages


@register("meleerange")
def phase_meleerange(run):
    a, b = two_bots(run)
    for dx in (1, 2, 3, 4):
        batch(run, a, f"range.bat.{dx}", "Base.BaseballBat", 30, dx=dx)
    for w in ("Base.Axe", "Base.Machete", "Base.KitchenKnife", "Base.Sledgehammer"):
        batch(run, a, f"range.{w}.2", w, 30, dx=2)
    for level in (0, 3, 7, 10):
        batch(run, a, f"skill.bat.{level}", "Base.BaseballBat", 30, state={"perk_level": level}, dx=2)
    for level in (1, 3, 8, 10):
        batch(run, a, f"strength.bat.{level}", "Base.BaseballBat", 30, state={"strength": level}, dx=2)
    for e in (0.7, 0.4, 0.2, 0.05):
        batch(run, a, f"endurance.bat.{e}", "Base.BaseballBat", 30, state={"endurance": e}, restate_each=True, dx=2)
    batch(run, a, "panic.bat.40", "Base.BaseballBat", 30, state={"panic": 40}, restate_each=True, dx=2)
    batch(run, a, "stress.bat.0.6", "Base.BaseballBat", 30, state={"stress": 0.6}, restate_each=True, dx=2)


@register("meleedmg")
def phase_meleedmg(run):
    a, b = two_bots(run)
    for w in WEAPONS:
        batch(run, a, f"weapon.{w}", w, 40)
    batch(run, a, "clothed.bat", "Base.BaseballBat", 40, naked=False)
    for level in (3, 5, 7, 10):
        batch(run, a, f"skill.bat.{level}", "Base.BaseballBat", 40, state={"perk_level": level})
    for level in (1, 3, 8, 10):
        batch(run, a, f"strength.bat.{level}", "Base.BaseballBat", 40, state={"strength": level})
    for e in (0.6, 0.4, 0.2, 0.05):
        batch(run, a, f"endurance.bat.{e}", "Base.BaseballBat", 30, state={"endurance": e}, restate_each=True)
    batch(run, a, "panic.bat.40", "Base.BaseballBat", 30, state={"panic": 40}, restate_each=True)
    batch(run, a, "stress.bat.0.6", "Base.BaseballBat", 30, state={"stress": 0.6}, restate_each=True)


if __name__ == "__main__":
    net_run.main(sys.argv[1:])
