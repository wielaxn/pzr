-- Zombie speed by kind and the state sequence: three zombies at a time are made 10 tiles from the standing player (facing it), made to notice it,
-- and recorded until all have reached it and attacked for a while. Speed option 1 sprinters, 2 fast shamblers, 3 shamblers, 4 random; crawlers.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local DIST, ATTACK_SECONDS = 10, 8
local ANGLES = { math.pi, math.pi / 3, -math.pi / 3, 0 }

local function trial(tag, option, crawler, count)
    Pz.set("ZombieLore.Speed", option)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
    Pz.track({})
    M.quiet(false)
    local zs = {}
    for i = 1, count do
        local a = ANGLES[i]
        local z = M.zombie(C.x + DIST * math.cos(a), C.y + DIST * math.sin(a), C.x, C.y, crawler)
        if z then zs[#zs + 1] = z end
    end
    Pz.track(zs)
    Pz.rec(tag)
    Pz.wait(30)
    for _, z in ipairs(zs) do Pz.call(z, "spotted", p, true) end
    local n0, reached = Pz.n(), nil
    while Pz.n() - n0 < 60 * 150 do
        Pz.wait(1)
        if (Pz.n() - n0) % 90 == 0 then
            for _, z in ipairs(zs) do if not Pz.call(z, "getTarget") then Pz.call(z, "spotted", p, true) end end
        end
        local all = true
        for _, z in ipairs(zs) do
            if math.sqrt((z:getX() - p:getX()) ^ 2 + (z:getY() - p:getY()) ^ 2) > 1.6 then all = false end
        end
        if all and not reached then reached = Pz.n() end
        if reached and Pz.n() - reached > 60 * ATTACK_SECONDS then break end
    end
    Pz.rec(nil)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(30)
end

for rep = 1, 2 do
    for k = 1, 3 do trial("zk" .. k .. "_" .. rep, k, false, 3) end
end
for rep = 1, 3 do trial("zk4_" .. rep, 4, false, 4) end
trial("zcrawl_1", 3, true, 3)
if not Pz.suite then Pz.done() end
