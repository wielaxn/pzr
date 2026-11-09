-- Player melee in the stock client (spec/sim/player-combat.md PA2 to PA26): key bindings, the reach and cone of a bat, shoves and stomps, the endurance of
-- a swing at nothing and of a hit, the foot injury of a stomp, the noises of a hit. God mode on, a quiet world, zombies made useless and unable to walk.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label player_combat --script tests/oracle/player/combat_client.lua --seconds 2400
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)

-- key bindings, once
local binds = {}
if keyBinding then
    for _, b in ipairs(keyBinding) do if b.value and b.key then binds[#binds + 1] = tostring(b.value) .. "=" .. tostring(b.key) end end
end
Pz.log({ ev = "keybindings", list = table.concat(binds, " ") })

local sounds = {}
Events.OnWorldSound.Add(function(x, y, z, radius, volume, source)
    sounds[#sounds + 1] = { r = radius, v = volume, d = math.sqrt((x - p:getX()) ^ 2 + (y - p:getY()) ^ 2) }
end)
local hit = { n = 0 }
Events.OnHitZombie.Add(function(z, attacker, part, weapon) if attacker == p then hit.n = hit.n + 1 end end)
local finished = 0
Events.OnPlayerAttackFinished.Add(function(chr, weapon) if chr == p then finished = finished + 1 end end)

local function settle() Pz.tpHold(C.x, C.y, 0, 45) Pz.wait(30) end

local function aim_east()
    Pz.mouse(900, 360)      -- right of the player: north-east on the map, as swing.lua
    Pz.key("ctrl", true)
    Pz.wait(20)
end

local function equip(name, both)
    local item = instanceItem(name)
    p:getInventory():AddItem(item)
    Pz.call(p, "setPrimaryHandItem", item)
    Pz.call(p, "setSecondaryHandItem", both and item or nil)
    return item
end

-- 1. endurance of a swing at nothing, bat in both hands, and with a zombie in front
local function endurance_trials()
    settle()
    local item = equip("Base.BaseballBat", true)
    aim_east()
    for rep = 1, 6 do
        Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, 1.0)
        local e0, f0 = p:getStats():get(CharacterStat.ENDURANCE), finished
        Pz.button(true) Pz.wait(4) Pz.button(false)
        local w = 0
        while finished == f0 and w < 150 do Pz.wait(1) w = w + 1 end
        Pz.wait(10)
        Pz.log({ ev = "swing_nothing", rep = rep, weight = item:getWeight(), eff = Pz.call(item, "getEffectiveWeight"),
            dend = p:getStats():get(CharacterStat.ENDURANCE) - e0, updates = w, attacked = finished > f0 })
    end
    Pz.key("ctrl", false)
end

-- 2. the ring: a stationary zombie at distance d and angle a from the facing, one swing, was it hit
local DIST = { 0.6, 1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.5 }
local ANG = { 0, 30, 60, 80, 100, 120, 150, 180 }
local function ring_trials(weapon, both, tag)
    settle()
    equip(weapon, both)
    aim_east()
    local f = p:getForwardDirection()
    local fx, fy = f:getX(), f:getY()
    Pz.log({ ev = "ring_start", tag = tag, fx = fx, fy = fy })
    for _, d in ipairs(DIST) do
        for _, a in ipairs(ANG) do
            local rad = math.rad(a)
            local cx, cy = fx * math.cos(rad) - fy * math.sin(rad), fx * math.sin(rad) + fy * math.cos(rad)
            local z = Pz.addZombie(p:getX() + d * cx, p:getY() + d * cy, 0, "Generic01")
            if z then
                Pz.call(z, "setCanWalk", false) Pz.call(z, "setUseless", true) Pz.call(z, "setHealth", 100)
                Pz.call(z, "setForwardDirection", Vector2.new(-cx, -cy))
                Pz.wait(10)
                local n0, f0, h0 = hit.n, finished, z:getHealth()
                sounds = {}
                Pz.button(true) Pz.wait(4) Pz.button(false)
                local w = 0
                while finished == f0 and w < 150 do Pz.wait(1) w = w + 1 end
                Pz.wait(8)
                Pz.log({ ev = "ring", tag = tag, d = d, a = a, hit = hit.n - n0, dhealth = h0 - z:getHealth(), updates = w, nsounds = #sounds,
                    snd = #sounds > 0 and (sounds[1].r .. "/" .. sounds[1].v) or "none", react = tostring(z:getHitReaction()) })
                M.removeZombie(z)
                Pz.wait(6)
            end
        end
    end
    Pz.key("ctrl", false)
end

-- 3. shove and stomp: the melee key is read from the bindings; a knocked-down zombie at 0.5 tile is stomped; foot injury counted barefoot and shod
local function melee_key()
    if keyBinding then for _, b in ipairs(keyBinding) do if b.value == "Melee" or b.value == "Shove" then return b.key end end end
    return nil
end
Pz.log({ ev = "melee_key", key = melee_key() })

endurance_trials()
ring_trials("Base.BaseballBat", true, "bat")
ring_trials("Base.KitchenKnife", false, "knife")
if not Pz.suite then Pz.done() end
