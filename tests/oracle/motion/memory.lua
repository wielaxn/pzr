-- Memory: how long a zombie keeps its target after the player is out of sight. Zombies are made to notice the standing player, run up to it, and the
-- player is then put 26 tiles away (out of every sight range); the zombies' targets are recorded until they have all given up.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local AWAY = 26
local ANGLES = { math.pi, math.pi / 2, -math.pi / 2, 3 * math.pi / 4 }
local WAIT_SECONDS = 50

local function trial(tag, option, count)
    Pz.set("ZombieLore.Memory", option)
    Pz.set("ZombieLore.Speed", 1)           -- sprinters: they arrive quickly
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
    Pz.track({})
    M.quiet(false)
    local zs = {}
    for i = 1, count do
        local a = ANGLES[i]
        local z = M.zombie(C.x + 7 * math.cos(a), C.y + 7 * math.sin(a), C.x, C.y, false)
        if z then zs[#zs + 1] = z end
    end
    Pz.track(zs)
    Pz.rec(tag)
    Pz.wait(30)
    for _, z in ipairs(zs) do Pz.call(z, "spotted", p, true) end
    Pz.wait(75)       -- the sprinters are on their way (7 tiles take about 2 s); a zombie that has reached the player drops its target after its attack
    Pz.log({ ev = "away", tag = tag })
    Pz.tpHold(C.x + AWAY, C.y, 0, 5)
    Pz.wait(WAIT_SECONDS * 60)
    Pz.rec(nil)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(30)
end

for _, m in ipairs({ 1, 3 }) do trial("mem_opt" .. m, m, 3) end
if not Pz.suite then Pz.done() end
