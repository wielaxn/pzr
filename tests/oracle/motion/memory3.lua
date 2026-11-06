-- Memory option, second approach: zombies of all four memory options are made together (the option is read at the zombie's creation), notice the standing
-- player by sight, and then the player is hidden in one of several ways; the update at which each zombie drops its target is logged per option.
--   far      the player is put `away` tiles from the zombies' middle, in the open field (out of sight when away is large)
--   house    the zombies stand in a room, the player is put outside behind its windowless wall (a blocked line of sight), 3 to 9 tiles from them
--   invisible the player stays where it is and is made invisible
-- A zombie that gets within REACHED tiles of the player is removed and logged "reached" (a zombie must never attack: a downed player voids the run).
-- Conditions come from Pz.mem3 (a suite file) or the default list.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
local OPTIONS = { 1, 2, 3, 4 }
local PER_OPTION = 3
local NOTICE_UPDATES = 60
local HEAD_START = 10
local CAP_UPDATES = 1800
local REACHED = 4.0
local SPAN = math.rad(35)
local SPRINTERS, SHAMBLERS = 1, 3
local DEFAULT = {
    { name = "house_shambler", speed = SHAMBLERS, mode = "house" },
    { name = "far15_shambler", speed = SHAMBLERS, mode = "far", away = 15 },
    { name = "far22_shambler", speed = SHAMBLERS, mode = "far", away = 22 },
    { name = "far15_sprinter", speed = SPRINTERS, mode = "far", away = 15 },
    { name = "far22_sprinter", speed = SPRINTERS, mode = "far", away = 22 },
    { name = "far30_sprinter", speed = SPRINTERS, mode = "far", away = 30 },
}
local CASES = Pz.mem3 or DEFAULT
local REPEATS = Pz.mem3repeats or 3

local function distTo(z, x, y) return math.sqrt((z:getX() - x) ^ 2 + (z:getY() - y) ^ 2) end

-- the room of the house at x 10719 to 10724, y 10271 to 10274 (free floor squares found with the squares dump): the exterior wall on the east edge of
-- x 10725 has no window on the rows 10267 to 10271, so a player standing outside east of it cannot be seen from the room
local HOUSE_SPOTS = {
    { 10719.5, 10271.5 }, { 10720.5, 10271.5 }, { 10721.5, 10271.5 }, { 10722.5, 10271.5 }, { 10723.5, 10271.5 }, { 10719.5, 10273.5 },
    { 10720.5, 10273.5 }, { 10722.5, 10273.5 }, { 10723.5, 10273.5 }, { 10724.5, 10273.5 }, { 10722.5, 10274.5 }, { 10723.5, 10274.5 },
}
local HOUSE_PLAYER, HOUSE_HIDDEN = { 10724.5, 10271.5 }, { 10727.5, 10271.5 }

-- where the player stands when it is noticed, the direction and radius of the zombies' arc (or the fixed spots), and where it hides
local function layout(case)
    if case.mode == "house" then
        return { px = HOUSE_PLAYER[1], py = HOUSE_PLAYER[2], spots = HOUSE_SPOTS, hx = HOUSE_HIDDEN[1], hy = HOUSE_HIDDEN[2], load = 6 }
    end
    local r = case.speed == SPRINTERS and 9 or 8
    local lay = { px = C.x, py = C.y, a0 = math.pi, r = r, load = 16 }
    if case.mode == "far" then lay.hx, lay.hy = C.x - r + case.away, C.y end
    if case.mode == "invisible" then lay.hx, lay.hy = C.x, C.y end
    return lay
end

local function spotAt(lay, i, total)
    if lay.spots then return lay.spots[i][1], lay.spots[i][2] end
    local a = lay.a0 + SPAN * (2 * (i - 1) / (total - 1) - 1)
    return lay.px + lay.r * math.cos(a), lay.py + lay.r * math.sin(a)
end

local function makeZombies(case, lay)
    local zs, total = {}, #OPTIONS * PER_OPTION
    Pz.set("ZombieLore.Speed", case.speed)
    for i = 1, total do
        local option = OPTIONS[(i - 1) % #OPTIONS + 1]
        Pz.set("ZombieLore.Memory", option)
        local x, y = spotAt(lay, i, total)
        local z = M.zombie(x, y, lay.px, lay.py, false)
        if z then zs[#zs + 1] = { z = z, option = option, index = i, minDist = 99, seenUpdates = 0, regained = 0,
            sandbox = getSandboxOptions():getOptionByName("ZombieLore.Memory"):getValue() } end
    end
    return zs
end

local function targets(zs)
    local n = 0
    for _, e in ipairs(zs) do if Pz.call(e.z, "getTarget") ~= nil then n = n + 1 end end
    return n
end

local function lostLine(case, rep, e, how, n)
    e.how = how
    Pz.log({ ev = "mem3_zombie", case = case.name, rep = rep, option = e.option, index = e.index, how = how, updates = n, state = Pz.call(e.z, "getCurrentStateName"),
        dist = distTo(e.z, p:getX(), p:getY()), min_dist = e.minDist, seen_updates = e.seenUpdates, regained = e.regained,
        sandbox_memory = e.sandbox })
end

-- a zombie that gets too near the player at any time (also before the player is hidden) is removed: the god mode does not keep the player alive
local function guardNear(case, rep, zs)
    for _, e in ipairs(zs) do
        if not e.how and distTo(e.z, p:getX(), p:getY()) < REACHED then
            lostLine(case, rep, e, "reached_early", 0)
            M.removeZombie(e.z)
        end
    end
end

local function hide(case, lay)
    if case.mode == "invisible" then
        Pz.call(p, "setInvisible", true)
        return
    end
    Pz.tpHold(lay.hx, lay.hy, 0, 5, lay.load)
end

local function watch(case, rep, zs, lay, tAway)
    local open = 0
    for _, e in ipairs(zs) do if not e.how then open = open + 1 end end
    while Pz.n() - tAway < CAP_UPDATES and open > 0 do
        Pz.wait(1)
        local n = Pz.n() - tAway
        for _, e in ipairs(zs) do
            if not e.how then
                local d = distTo(e.z, p:getX(), p:getY())
                e.minDist = math.min(e.minDist, d)
                if Pz.call(e.z, "isTargetVisible") then e.seenUpdates = e.seenUpdates + 1 end
                if Pz.call(e.z, "getTarget") == nil then
                    lostLine(case, rep, e, "lost", n)
                    open = open - 1
                elseif d < REACHED then
                    lostLine(case, rep, e, "reached", n)
                    M.removeZombie(e.z)
                    open = open - 1
                end
            end
        end
    end
    for _, e in ipairs(zs) do if not e.how then lostLine(case, rep, e, "kept", Pz.n() - tAway) end end
end

local function trial(case, rep)
    if not M.upright() then Pz.log({ ev = "mem3_player_down", case = case.name, rep = rep, state = Pz.call(p, "getCurrentStateName") }) return false end
    local lay = layout(case)
    if not lay then Pz.log({ ev = "mem3_skip", case = case.name }) return end
    Pz.call(p, "setInvisible", false)
    Pz.tpHold(lay.px, lay.py, 0, 45, lay.load)
    Pz.wait(30)
    Pz.track({})
    M.quiet(false)
    local zs = makeZombies(case, lay)
    local list = {}
    for _, e in ipairs(zs) do list[#list + 1] = e.z end
    Pz.track(list)
    for _ = 1, NOTICE_UPDATES do
        Pz.wait(1)
        guardNear(case, rep, zs)
        if targets(zs) == #zs then break end
    end
    for _ = 1, HEAD_START do
        Pz.wait(1)
        guardNear(case, rep, zs)
    end
    local blocked = nil
    if lay.hx and #zs > 0 then
        local z = zs[math.ceil(#zs / 2)].z
        local ok, res = pcall(function() return LosUtil.lineClear(getCell(), lay.hx, lay.hy, 0, z:getX(), z:getY(), 0, false) end)
        blocked = ok and tostring(res) or "error"
    end
    for _, e in ipairs(zs) do
        if Pz.call(e.z, "getTarget") == nil then e.how = "never" Pz.log({ ev = "mem3_zombie", case = case.name, rep = rep, option = e.option, index = e.index, how = "never", updates = 0 }) end
    end
    local tAway = Pz.n()
    Pz.log({ ev = "mem3_start", case = case.name, rep = rep, mode = case.mode, speed = case.speed, away = case.away, zombies = #zs, targets = targets(zs),
        los_to_hidden = blocked, sandbox_memory = getSandboxOptions():getOptionByName("ZombieLore.Memory"):getValue() })
    hide(case, lay)
    watch(case, rep, zs, lay, tAway)
    Pz.call(p, "setInvisible", false)
    Pz.track({})
    for _, e in ipairs(zs) do M.removeZombie(e.z) end
    Pz.wait(30)
    Pz.log({ ev = "mem3_end", case = case.name, rep = rep, dead = Pz.call(p, "isDead") })
    return true
end

for rep = 1, REPEATS do
    for _, case in ipairs(CASES) do
        if trial(case, rep) == false then return end
    end
end
if not Pz.suite then Pz.done() end
