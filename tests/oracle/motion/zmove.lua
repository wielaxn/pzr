-- Zombie speed and state timings: one zombie at a time is made 14 tiles west of the standing player, facing it, and recorded until it has
-- reached the player and attacked for a while; then removed. Speed options 1 sprinters, 2 fast shamblers, 3 shamblers, 4 random; crawlers.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local DIST = 14
local ATTACK_SECONDS = 10

local function trial(tag, option, crawler)
    Pz.set("ZombieLore.Speed", option)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
    Pz.track({})
    local z = M.zombie(C.x - DIST, C.y, C.x, C.y, crawler)
    if not z then Pz.log({ ev = "spawn_failed", tag = tag }) return end
    Pz.track({ z })
    Pz.rec(tag)
    local n0, reached = Pz.n(), nil
    while Pz.n() - n0 < 60 * 120 do
        Pz.wait(1)
        local d = math.sqrt((z:getX() - p:getX()) ^ 2 + (z:getY() - p:getY()) ^ 2)
        if d < 1.6 and not reached then reached = Pz.n() end
        if reached and Pz.n() - reached > 60 * ATTACK_SECONDS then break end
    end
    Pz.rec(nil)
    Pz.track({})
    M.removeZombie(z)
    Pz.wait(30)
end

for k = 1, 4 do trial("zs1_k" .. k, k, false) end
for k = 1, 4 do trial("zs2_k" .. k, k, false) end
trial("zc1", 3, true)
trial("zc2", 3, true)
if not Pz.suite then Pz.done() end
