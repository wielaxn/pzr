-- Zombie state durations at close range: three zombies of one speed kind are made 2.5 tiles from the standing player (facing it) and recorded
-- for 25 seconds (lunge, attack, stagger and eat repeat); then one of each is knocked down and recorded through the fall and the getting up.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local ANGLES = { math.pi, math.pi / 3, -math.pi / 3 }

local function trial(tag, option, knock)
    Pz.set("ZombieLore.Speed", option)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
    Pz.track({})
    M.quiet(false)
    local zs = {}
    for i = 1, 3 do
        local a = ANGLES[i]
        local z = M.zombie(C.x + 2.5 * math.cos(a), C.y + 2.5 * math.sin(a), C.x, C.y, false)
        if z then zs[#zs + 1] = z end
    end
    Pz.track(zs)
    Pz.rec(tag)
    if knock then
        Pz.wait(30)
        for _, z in ipairs(zs) do Pz.call(z, "setKnockedDown", true) end
        Pz.wait(60 * 12)
    else
        Pz.wait(60 * 25)
    end
    Pz.rec(nil)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(30)
end

for k = 1, 3 do trial("zclose_k" .. k, k, false) end
for k = 2, 3 do trial("zknock_k" .. k, k, true) end
if not Pz.suite then Pz.done() end
