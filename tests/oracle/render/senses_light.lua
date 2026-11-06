-- Zombie sight by the light the player stands in (spec/render/lighting.md Li26, sim/client-rates Z7): senses3.lua with the climate overridden per condition (ambient value, white or black
-- exterior colour) and optionally a held torch. Run: PZR_CLIENT_LOCK_POLL_S=0.2 python3 tools/oracle/resource_guard.py run --role lighting -- python3 tools/oracle/client_motion.py \
--accept-tos --label slight --script tests/oracle/render/senses_light_suite.lua --seconds 3000
-- Zombies are made on a ring round the player at a given distance, each facing the player turned away by a given offset (clear line of sight checked).
-- A zombie is removed the moment it has a target or leaves the idle state for a chase, so nothing ever reaches the player: the player stays upright
-- (a downed player voids later readings). One event per zombie: where it was, what it did, when. Conditions come from Pz.sightCfg (a suite file) or the default.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local DEFAULT = { { sight = 2, hour = 12, god = false, stance = "stand" } }
local CONDITIONS = Pz.sightCfg or DEFAULT
local lightMode = nil
local MODES = { dark = { amb = 0.0, night = 1.0, col = 0.0 }, twilight = { amb = 0.15, night = 0.0, col = 1.0 }, dusk = { amb = 0.3, night = 0.0, col = 1.0 },
  bright = { amb = 0.5, night = 0.0, col = 1.0 } }
local function applyMode(m)
  local cm = getClimateManager()
  pcall(function()
    local a = cm:getClimateFloat(ClimateManager.FLOAT_AMBIENT) a:setEnableOverride(true) a:setOverride(m.amb, 1)
    local n = cm:getClimateFloat(ClimateManager.FLOAT_NIGHT_STRENGTH) n:setEnableOverride(true) n:setOverride(m.night, 1)
    local col = cm:getClimateColor(ClimateManager.COLOR_GLOBAL_LIGHT)
    local info = ClimateColorInfo.new() info:setExterior(m.col, m.col, m.col, 1) info:setInterior(1, 1, 1, 1)
    col:setEnableOverride(true) col:setOverride(info, 1)
  end)
end
Pz.spawn(function() while true do if lightMode then applyMode(lightMode) end Pz.wait(10) end end)
local torchItem = nil
local function setTorch(on)
  if on and not torchItem then
    torchItem = p:getInventory():AddItem("Base.HandTorch") p:setPrimaryHandItem(torchItem) torchItem:setActivated(true)
  elseif not on and torchItem then
    torchItem:setActivated(false) p:setPrimaryHandItem(nil) p:getInventory():Remove(torchItem) torchItem = nil
  end
end
local DISTANCES = { 3, 6, 10, 15 }
local OFFSETS = { 0, 60 }                 -- degrees between the facing and the direction to the player
local COPIES = 2                                        -- zombies per offset in one trial (one turned each way)
local TRIALS = 4                                        -- trials per distance: TRIALS * COPIES zombies per cell
local GOLDEN = 0.6180339887
local TRIES_PER_ZOMBIE = 8
local CHASE = { WalkTowardState = true, PathFindState = true, LungeState = true, AttackState = true }
local GAIT_KEYS = { walk = { "w", "d" } }
local bearingIndex = 0

local losFailure = nil
-- true when nothing blocks the view from the player's square to (x, y); if the game's line test cannot be called the cause is logged once and every place is taken
local function clearLine(x, y)
    local ok, res = pcall(function() return LosUtil.lineClear(getCell(), C.x, C.y, 0, x, y, 0, false) end)
    if not ok then
        if not losFailure then losFailure = tostring(res) Pz.log({ ev = "los_unavailable", message = losFailure }) end
        return true
    end
    return tostring(res) == "Clear"
end

local function turned(dx, dy, degrees)
    local a = math.rad(degrees)
    return dx * math.cos(a) - dy * math.sin(a), dx * math.sin(a) + dy * math.cos(a)
end

-- one zombie at `d` tiles on a fresh bearing with a clear line, facing the player turned by `off` degrees (sign by copy); when no bearing out of
-- TRIES_PER_ZOMBIE has a clear line the last one is used and the zombie is marked `blocked` (the report leaves it out)
local function makeZombie(d, off, sign)
    local last = nil
    for _ = 1, TRIES_PER_ZOMBIE do
        bearingIndex = bearingIndex + 1
        local bearing = 2 * math.pi * ((bearingIndex * GOLDEN) % 1)
        local x, y = C.x + d * math.cos(bearing), C.y + d * math.sin(bearing)
        last = { x = x, y = y, bearing = bearing, blocked = not clearLine(x, y) }
        if not last.blocked then break end
    end
    local z = Pz.addZombie(last.x, last.y, 0, "Generic01", false)
    if not z then return nil end
    local len = math.sqrt((C.x - last.x) ^ 2 + (C.y - last.y) ^ 2)
    local fx, fy = turned((C.x - last.x) / len, (C.y - last.y) / len, sign * off)
    Pz.call(z, "setForwardDirection", Vector2.new(fx, fy))
    return { z = z, d = d, off = off, sign = sign, bearing = math.deg(last.bearing), x = last.x, y = last.y, blocked = last.blocked }
end

local function facingError(e)
    local fd = Pz.call(e.z, "getForwardDirection")
    if not fd then return nil end
    local tx, ty = C.x - e.z:getX(), C.y - e.z:getY()
    local len = math.sqrt(tx * tx + ty * ty)
    local dot = (fd:getX() * tx + fd:getY() * ty) / (len * math.sqrt(fd:getX() ^ 2 + fd:getY() ^ 2))
    return math.deg(math.acos(math.max(-1, math.min(1, dot))))
end

local function noticed(e, how, tick)
    e.how, e.t = how, tick
    e.dn = math.sqrt((e.z:getX() - p:getX()) ^ 2 + (e.z:getY() - p:getY()) ^ 2)
    e.snd = Pz.call(e.z, "isRespondingToPlayerSound")
    e.st = Pz.call(e.z, "getCurrentStateName")
    M.removeZombie(e.z)
end

local function watch(list, seconds)
    for tick = 1, seconds * 60 do
        Pz.wait(1)
        if tick == 2 then for _, e in ipairs(list) do e.seen_off = facingError(e) end end
        for _, e in ipairs(list) do
            if not e.how then
                if Pz.call(e.z, "getTarget") ~= nil then noticed(e, "target", tick)
                elseif CHASE[Pz.call(e.z, "getCurrentStateName")] then noticed(e, "state", tick) end
            end
        end
    end
end

local function report(cond, trial, list)
    for _, e in ipairs(list) do
        Pz.log({ ev = "sight3", sight = cond.sight, hour = cond.hour, light = cond.light, torch = cond.torch, god = cond.god, stance = cond.stance, trial = trial, d = e.d, off = e.off,
            speed = cond.speed, sign = e.sign, bearing = e.bearing, blocked = e.blocked, seen_off = e.seen_off, how = e.how, t = e.t, dn = e.dn, snd = e.snd, st = e.st })
        if not e.how then M.removeZombie(e.z) end
    end
end

local function trial(cond, tag, d, offsets, seconds)
    Pz.tpHold(C.x, C.y, 0, 60)
    Pz.wait(30)
    Pz.track({})
    M.quiet(false)
    local list = {}
    for _, off in ipairs(offsets) do
        for copy = 1, COPIES do
            local e = makeZombie(d, off, copy == 1 and 1 or -1)
            if e then list[#list + 1] = e end
        end
    end
    local zs = {}
    for _, e in ipairs(list) do zs[#zs + 1] = e.z end
    Pz.track(zs)
    Pz.log({ ev = "sight3_trial", trial = tag, d = d, zombies = #zs, wanted = #offsets * COPIES })
    local keys = GAIT_KEYS[cond.stance]
    if keys then M.hold(keys, true) end
    watch(list, seconds)
    if keys then M.release(keys) end
    report(cond, tag, list)
    Pz.track({})
    Pz.wait(20)
end

local function toggleSneak() Pz.key("c", true) Pz.wait(3) Pz.key("c", false) Pz.wait(40) end

for _, cond in ipairs(CONDITIONS) do
    Pz.set("ZombieLore.Sight", cond.sight)
    if cond.speed then Pz.set("ZombieLore.Speed", cond.speed) end
    Pz.noGod = not cond.god
    Pz.call(p, "setGodMod", cond.god and true or false)
    Pz.call(p, "setZombiesDontAttack", true)
    M.holdHour(cond.hour)
    lightMode = cond.light and MODES[cond.light] or nil
    setTorch(cond.torch and true or false)
    if cond.light then Pz.wait(240) end
    Pz.wait(60)
    M.climateNote("sight3")
    Pz.log({ ev = "sight3_condition", light = cond.light, torch = cond.torch, sight = cond.sight, hour = cond.hour, god = cond.god, stance = cond.stance,
        sandbox_sight = getSandboxOptions():getOptionByName("ZombieLore.Sight"):getValue(), god_read = Pz.call(p, "isGodMod"),
        speed = cond.speed, sandbox_speed = getSandboxOptions():getOptionByName("ZombieLore.Speed"):getValue() })
    if cond.stance == "sneak" then toggleSneak() end
    for t = 1, TRIALS do
        for _, d in ipairs(cond.distances or DISTANCES) do
            trial(cond, t, d, cond.offsets or OFFSETS, cond.seconds or 6)
        end
    end
    if cond.stance == "sneak" then toggleSneak() end
end
setTorch(false)
lightMode = nil
Pz.noGod = false
if not Pz.suite then Pz.done() end
