-- Memory: how long a zombie keeps its target after the player is out of sight, per memory option. Shamblers are made 8 tiles west of the standing
-- player, facing it, and notice it by sight; the player is then put 30 tiles east, so the zombies are 38 tiles from it (out of every sight range, more
-- than a minute of walking: they cannot reach it in the time allowed) and the update at which each zombie drops its target is logged. (A target given
-- with spotted() is dropped after about 1,000 updates whatever the memory option, so it says nothing about the option.) A zombie that still has its
-- target when the time is up is logged as never lost. (With sprinters the zombies walked to the player's new place, attacked it and the player died.)
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local AWAY = 30
local START = 8
local ANGLES = { math.pi, 3 * math.pi / 4, -3 * math.pi / 4 }       -- all west of the player
local SPEED_SHAMBLERS = 3
local HEAD_START_UPDATES = 60
local NOTICE_UPDATES = 40
local WAIT_SECONDS = 50
local REPEATS = 3
local OPTIONS = Pz.memoryOptions or { 1, 2, 3, 4 }

local function targetCount(zs)
    local n = 0
    for _, z in ipairs(zs) do if Pz.call(z, "getTarget") ~= nil then n = n + 1 end end
    return n
end

local function trial(option, repeatNo, count)
    Pz.set("ZombieLore.Memory", option)
    Pz.set("ZombieLore.Speed", SPEED_SHAMBLERS)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
    Pz.track({})
    M.quiet(false)
    local zs = {}
    for i = 1, count do
        local a = ANGLES[i]
        local z = M.zombie(C.x + START * math.cos(a), C.y + START * math.sin(a), C.x, C.y, false)
        if z then zs[#zs + 1] = z end
    end
    Pz.track(zs)
    for _ = 1, NOTICE_UPDATES do                    -- the zombies face the player and see it (sight of a standing player: Z7); no spotted() call
        Pz.wait(1)
        if targetCount(zs) == #zs then break end
    end
    Pz.log({ ev = "mem_start", option = option, rep = repeatNo, zombies = #zs, targets = targetCount(zs),
        sandbox_memory = getSandboxOptions():getOptionByName("ZombieLore.Memory"):getValue() })
    Pz.wait(HEAD_START_UPDATES)
    local before = {}
    for i, z in ipairs(zs) do before[i] = math.sqrt((z:getX() - p:getX()) ^ 2 + (z:getY() - p:getY()) ^ 2) end
    local tAway = Pz.n()
    Pz.log({ ev = "mem_away", option = option, rep = repeatNo, targets = targetCount(zs), dist = before })
    Pz.tpHold(C.x + AWAY, C.y, 0, 5)
    local lost, lostCount = {}, 0
    while Pz.n() - tAway < WAIT_SECONDS * 60 and lostCount < #zs do
        Pz.wait(1)
        for i, z in ipairs(zs) do
            if not lost[i] and Pz.call(z, "getTarget") == nil then
                lost[i] = Pz.n() - tAway
                lostCount = lostCount + 1
                Pz.log({ ev = "mem_lost", option = option, rep = repeatNo, zombie = i, updates = lost[i], state = Pz.call(z, "getCurrentStateName"),
                    dist_player = math.sqrt((z:getX() - p:getX()) ^ 2 + (z:getY() - p:getY()) ^ 2) })
            end
        end
    end
    Pz.log({ ev = "mem_end", option = option, rep = repeatNo, waited = Pz.n() - tAway, still_targeting = targetCount(zs) })
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(30)
end

for rep = 1, REPEATS do
    for _, m in ipairs(OPTIONS) do trial(m, rep, 3) end
end
if not Pz.suite then Pz.done() end
