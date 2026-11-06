-- Zombie sight, front and back: zombies at fixed distances stand facing the standing player (in the cone) or facing away (behind), by day and by night;
-- the first update at which a zombie has a target or leaves the idle state is its notice. Nine distances per trial, spread on the arms of the field.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
Pz.zcompact, Pz.zevery = true, 6
-- god mode off (it may keep zombies from targeting the player); the zombies are told not to attack so the player survives
Pz.noGod = true
Pz.call(p, "setGodMod", false)
Pz.call(p, "setZombiesDontAttack", true)
Pz.log({ ev = "god_state", god = Pz.call(p, "isGodMod"), dont = Pz.call(p, "isZombiesDontAttack") })
local DISTANCES = { 2, 4, 6, 8, 11, 14, 18, 22, 27 }
local SECONDS = 15

local function trial(tag, hour, facing_player)
    M.holdHour(hour)
    Pz.wait(60)
    Pz.tpHold(C.x, C.y, 0, 60)
    Pz.wait(30)
    Pz.track({})
    M.quiet(false)
    local zs = {}
    for i, d in ipairs(DISTANCES) do
        local a = 2 * math.pi * (i - 1) / #DISTANCES + 0.3
        local x, y = C.x + d * math.cos(a), C.y + d * math.sin(a)
        local z = Pz.addZombie(x, y, 0, "Generic01", false)
        if z then
            local sx, sy = C.x - x, C.y - y
            local len = math.sqrt(sx * sx + sy * sy)
            local k = facing_player and 1 or -1
            Pz.call(z, "setForwardDirection", Vector2.new(k * sx / len, k * sy / len))
            zs[#zs + 1] = z
        end
    end
    Pz.track(zs)
    Pz.log({ ev = "trial", tag = tag, hour = hour, facing = facing_player, zombies = #zs })
    Pz.rec(tag)
    Pz.wait(SECONDS * 60)
    Pz.rec(nil)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(20)
end

for rep = 1, 2 do
    trial("sight2_day_front_" .. rep, 12, true)
    trial("sight2_day_back_" .. rep, 12, false)
    trial("sight2_night_front_" .. rep, 0, true)
    trial("sight2_night_back_" .. rep, 0, false)
end
if not Pz.suite then Pz.done() end
