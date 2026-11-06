#!/usr/bin/env python3
"""Combat wave: the damage the server rolls for a melee hit report (claim above 200), read together with what the server's own hit events say.
Builds on tests/oracle/ownership/combat_run.py (two protocol bots, a scratch stock server behind the resource guard).

    python3 tools/oracle/resource_guard.py run --role combatnet -- python3 tests/oracle/combat_wave/net_chain.py chain [--debug] [--port N]

A server-side logger records, for every hit the server applies: the damage the hit event reports, the target's health before and after, its position
and forward vector, the attacker's position, the body part, the weapon. Sets: weapons, skill levels, strength, endurance, panic, stress, arm pain.
Results: .local/golden/ownership/<run id>/events.jsonl ("chain_rows" lines, one per batch). Never touches ~/Zomboid."""
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
OWN = HERE.parents[1] / "oracle" / "ownership"
sys.path.insert(0, str(OWN))
sys.path.insert(0, str(HERE.parents[2] / "tools" / "protocol"))
import net_run  # noqa: E402
from net_run import LUA_PLAYER, register  # noqa: E402
import combat_run  # noqa: E402  (registers meleerange and meleedmg too)
from combat_run import batch, set_attacker  # noqa: E402
from net_phases import two_bots  # noqa: E402

LOGGER = r"""
PZR_LOG = {}
PZR_PART = {}
Events.OnHitZombie.Add(function(z, a, part, w) PZR_PART[z:getOnlineID()] = tostring(part) end)
Events.OnWeaponHitCharacter.Add(function(a, t, w, d)
  local f = t:getForwardDirection()
  PZR_LOG[#PZR_LOG + 1] = string.format('%d|%.5f|%.4f|%.4f|%.4f|%.4f|%.5f|%.5f|%.4f|%s|%s', t:getOnlineID(), d, t:getX(), t:getY(), a:getX(), a:getY(), f:getX(), f:getY(), t:getHealth(), tostring(PZR_PART[t:getOnlineID()]), w:getFullType())
end)
emit('logger on')
"""
DUMP = "for i = 1, #PZR_LOG do emit(PZR_LOG[i]) end PZR_LOG = {} emit('end')"


def chain_batch(run, a, label, weapon, count, **kw):
    run.lua("PZR_LOG = {}")
    damages = batch(run, a, label, weapon, count, **kw)
    rows = run.lua(DUMP)
    run.event("chain_rows", label=label, weapon=weapon, relayed=damages, rows=rows)
    return damages


@register("chain")
def phase_chain(run):
    a, b = two_bots(run)
    print(run.lua(LOGGER))
    for w in ("Base.BaseballBat", "Base.Axe", "Base.Machete", "Base.KitchenKnife", "Base.Sledgehammer", "Base.Crowbar"):
        chain_batch(run, a, f"w.{w}", w, 60)
    for level in (0, 2, 5, 10):
        chain_batch(run, a, f"skill.{level}", "Base.BaseballBat", 60, state={"perk_level": level})
    for s in (0, 3, 5, 10):
        chain_batch(run, a, f"strength.{s}", "Base.BaseballBat", 60, state={"strength": s})
    for e in (1.0, 0.7, 0.4, 0.2, 0.05):
        chain_batch(run, a, f"endurance.{e}", "Base.BaseballBat", 40, state={"endurance": e}, restate_each=True)
    for p in (10, 40, 70, 90):
        chain_batch(run, a, f"panic.{p}", "Base.BaseballBat", 40, state={"panic": p}, restate_each=True)
    for s in (0.3, 0.6, 0.8, 1.0):
        chain_batch(run, a, f"stress.{s}", "Base.BaseballBat", 40, state={"stress": s}, restate_each=True)
    for fat in (0.6, 0.8, 0.95):
        chain_batch(run, a, f"fatigue.{fat}", "Base.BaseballBat", 40, state={"fatigue": fat}, restate_each=True)


HEARING_BLOCK = r"""
local function g(o, n) local ok, v = pcall(function() return o[n](o) end) if ok then return tostring(v) end return 'E' end
local a = pl('botA')
local zl = getCell():getZombieList()
local z = nil
for i = 0, zl:size() - 1 do local c = zl:get(i) if math.abs(c:getX() - a:getX()) < 8 and math.abs(c:getY() - a:getY()) < 8 then z = c break end end
if not z then emit('no zombie') return end
emit('using=' .. g(z, 'isUsingWornItems') .. ' worn=' .. z:getWornItems():size())
local sets = {{}, {'Base.Hat_EarMuff_Protectors'}, {'Base.Hat_BaseballHelmet'}, {'Base.Hat_HeadSack_Burlap'}, {'Base.Hat_EarMuff_Protectors', 'Base.Hat_BaseballHelmet'},
              {'Base.Glasses_Eyepatch_Left'}, {'Base.Glasses_Eyepatch_Left', 'Base.Glasses_Eyepatch_Right'}, {'Base.Glasses_MonocleLeft'}, {'Base.Hat_Spiffo'},
              {'Base.Glasses_Novelty_Xray'}, {'Base.Hat_HeadSack_Burlap', 'Base.Glasses_OldWeldingGoggles'}, {'Base.Hat_Army'}, {'Base.Hat_BikerHelmet'}, {'Base.Hat_EarMuff_Protectors', 'Base.Glasses_Eyepatch_Left', 'Base.Hat_HeadSack_Burlap'}}
for _, s in ipairs(sets) do
  z:clearWornItems()
  for _, f in ipairs(s) do pcall(function() local it = instanceItem(f) z:getInventory():AddItem(it) z:setWornItem(it:getBodyLocation(), it) end) end
  emit(table.concat(s, '+') .. ' n=' .. z:getWornItems():size() .. ' hear=' .. g(z, 'getWornItemsHearingMultiplier') .. ' vis=' .. g(z, 'getWornItemsVisionMultiplier') .. ' weather=' .. g(z, 'getWeatherHearingMultiplier'))
end
"""

DEATH_LOGGER = r"""
PZR_DEATH = {}
for _, n in ipairs({'OnPlayerDeath', 'OnCharacterDeath', 'OnDeadBodySpawn', 'OnZombieDead', 'OnPlayerGetDamage'}) do
  pcall(function() Events[n].Add(function(...) local a = {...} local t = {} for i = 1, select('#', ...) do t[#t + 1] = tostring(a[i]):sub(1, 40) end PZR_DEATH[#PZR_DEATH + 1] = n .. '(' .. table.concat(t, ',') .. ')' end) end)
end
emit('death logger on')
"""


@register("misc")
def phase_misc(run):
    a, b = two_bots(run)
    run.spawn(int(a.x) + 2, int(a.y), 1)
    time.sleep(3)
    for line in run.lua(LUA_PLAYER + HEARING_BLOCK):
        run.event("hearing_row", text=line)
    print(run.lua(DEATH_LOGGER))
    # give botB an item or two, then kill botB's character in several ways; read what the server does
    give = run.lua(LUA_PLAYER + "local p = pl('botB') p:getInventory():AddItem('Base.Axe') p:getInventory():AddItem('Base.Bandage') emit('items=' .. p:getInventory():getItems():size())")
    run.event("death_setup", lines=give)
    before = run.lua(LUA_PLAYER + "local p = pl('botB') local sq = p:getCurrentSquare() emit('x=' .. p:getX() .. ' y=' .. p:getY() .. ' dead=' .. tostring(p:isDead()) .. ' health=' .. p:getHealth() .. ' bodies=' .. sq:getDeadBodys():size())")
    run.event("death_before", lines=before)
    kill = run.lua(LUA_PLAYER + "local p = pl('botB') local ok, e = pcall(function() p:Kill(nil) end) emit('kill ok=' .. tostring(ok) .. ' ' .. tostring(e))")
    run.event("death_kill", lines=kill)
    time.sleep(4)
    after = run.lua(LUA_PLAYER + "local p = pl('botB') if not p then emit('botB gone') else local sq = p:getCurrentSquare() emit('dead=' .. tostring(p:isDead()) .. ' health=' .. p:getHealth() .. ' bodies=' .. (sq and sq:getDeadBodys():size() or -1) .. ' items=' .. p:getInventory():getItems():size()) end "
                    "for i = 1, #PZR_DEATH do emit(PZR_DEATH[i]) end local n = 0 local zl = getCell():getObjectList() emit('objects=' .. zl:size())")
    run.event("death_after", lines=after)
    bodies = run.lua("local a = getPlayerByUserName and nil local out = {} local cx, cy = 0, 0 local ps = getOnlinePlayers() local pa = ps:get(0) "
                     "for dx = -4, 4 do for dy = -4, 4 do local sq = getCell():getGridSquare(math.floor(pa:getX()) + dx, math.floor(pa:getY()) + dy, 0) if sq then local bs = sq:getDeadBodys() for i = 0, bs:size() - 1 do "
                     "local body = bs:get(i) emit('body at ' .. sq:getX() .. ',' .. sq:getY() .. ' items=' .. body:getContainer():getItems():size() .. ' player=' .. tostring(body:isPlayer())) end end end end")
    run.event("death_bodies", lines=bodies)


if __name__ == "__main__":
    net_run.main(sys.argv[1:])
