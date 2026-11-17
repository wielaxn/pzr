-- Helpers of the window climb captures (window_climb.lua, window_climb2.lua, window_shots.lua): the window of tests/oracle/world_interaction/interact_client.lua on the
-- west edge of (10725, 10266) (its west side is a room, its east side is outdoors), the places to stand, the resets of its state and the recorded trial.
local M = Pz.lib("lib.lua")
local W = {}
local p = Pz.player()
local cell = getCell()
local SETTLE = 60
local WATCH = 180

local ROOM = { 10724.6, 10266.5 }
local OUTSIDE = { 10725.4, 10266.5 }
local ROOM_FAR = { 10723.5, 10266.5 }
local OUTSIDE_FAR = { 10726.5, 10266.5 }
local EAST, WEST = { "s", "d" }, { "w", "a" }

local function window() return cell:getGridSquare(10725, 10266, 0):getWindow() end
local function vb(name) local ok, v = pcall(function() return p:getVariableBoolean(name) end) return ok and v or nil end
local function vs(name) local ok, v = pcall(function() return p:getVariableString(name) end) return ok and v or nil end
local function stateName() return Pz.call(p, "getCurrentStateName") end
local function node()
    local ok, v = pcall(function() return p:getAdvancedAnimator():getRootLayer():getDebugNodeName() end)
    if ok then return v end
    local ok2, v2 = pcall(function() return p:getAdvancedAnimator():getRootLayer():getCurrentStateName() end)
    if ok2 then return v2 end
    return nil
end
local PARTS = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
    "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }
local function scratches()
    local n = 0
    for _, name in ipairs(PARTS) do
        local ok, hurt = pcall(function()
            local part = p:getBodyDamage():getBodyPart(BodyPartType[name])
            return part:scratched() or part:isCut()
        end)
        if ok and hurt then n = n + 1 end
    end
    return n
end
-- the noises the world is told about (a climb, a smash): position, radius and volume, with the update at which they came
local heard = 0
pcall(function()
    Events.OnWorldSound.Add(function(x, y, z, radius, volume, source)
        heard = heard + 1
        Pz.log({ ev = "world_sound", n = Pz.n(), x = x, y = y, z = z, radius = radius, volume = volume })
    end)
end)
local function winState(w)
    return { open = Pz.call(w, "IsOpen"), smashed = Pz.call(w, "isSmashed"), glassRemoved = Pz.call(w, "isGlassRemoved"), barricaded = Pz.call(w, "isBarricaded"),
        locked = Pz.call(w, "isLocked"), perma = Pz.call(w, "isPermaLocked"), canClimb = Pz.call(w, "canClimbThrough", p),
        curtain = w:HasCurtains() and tostring(Pz.call(w:HasCurtains(), "IsOpen")) or "none" }
end
local function logTv(tag)
    Pz.log({ ev = "tv", tag = tag, st = stateName(), an = Pz.call(p, "getAnimationStateName"), node = node(), z = p:getZ(), climbing = Pz.call(p, "isClimbing"),
        started = vb("ClimbWindowStarted"), wend = vb("ClimbWindowEnd"), finished = vb("ClimbWindowFinished"), outcome = vs("ClimbWindowOutcome"),
        falling = p:isbFalling(), moving = vb("isMoving"), running = vb("isRunning"), sprinting = vb("isSprinting"), ms = Pz.call(p, "getMoveSpeed") })
end
local function heal() p:getBodyDamage():RestoreToFullHealth() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end
local function settle(cap)
    local n0 = Pz.n()
    while Pz.n() - n0 < (cap or 300) do
        if stateName() == "IdleState" and not p:isOnFloor() and not p:isbFalling() then return Pz.n() - n0 end
        Pz.wait(1)
    end
    return -1
end

local function stand(spot, dir)
    Pz.tpHold(spot[1], spot[2], 0, 45, 6)
    Pz.wait(SETTLE)
    M.quiet(false)
    Pz.tpHold(spot[1], spot[2], 0, 10, 6)
    pcall(function() p:faceDirection(dir) end)
    Pz.wait(30)
    heal()
end

local function reset(open, smashed, glassRemoved, curtainOpen)
    local w = window()
    pcall(function() w:setSmashed(smashed or false) end)
    pcall(function() w:setGlassRemoved(glassRemoved or false) end)
    pcall(function() w:setIsLocked(false) w:setPermaLocked(false) end)
    if Pz.call(w, "IsOpen") ~= (open or false) then Pz.call(w, "ToggleWindow", p) Pz.wait(60) end
    local c = w:HasCurtains()
    if c and curtainOpen ~= nil and Pz.call(c, "IsOpen") ~= curtainOpen then Pz.call(c, "ToggleDoorSilent") Pz.wait(5) end
    return w
end

-- keys held for `hold` updates (0: none), then released; the trial is watched for WATCH updates after the key-down request
local function trial(tag, spot, dir, keys, hold, action)
    stand(spot, dir)
    local w = window()
    Pz.rec(tag)
    Pz.log({ ev = "trial_start", tag = tag, x = p:getX(), y = p:getY(), z = p:getZ(), st = stateName(), keys = table.concat(keys, "+"), hold = hold,
        window = winState(w), scratches = scratches(), health = p:getBodyDamage():getHealth() })
    local n0 = Pz.n()
    if #keys > 0 then M.hold(keys, true) end
    if action then action(w) end
    for i = 1, WATCH + hold do
        if i == hold + 1 and #keys > 0 then M.release(keys) end
        Pz.wait(1)
        logTv(tag)
    end
    if #keys > 0 then M.release(keys) end
    Pz.log({ ev = "trial_end", tag = tag, n = Pz.n() - n0, x = p:getX(), y = p:getY(), z = p:getZ(), st = stateName(), window = winState(w), scratches = scratches(),
        health = p:getBodyDamage():getHealth() })
    Pz.rec(nil)
    settle(300)
end

local function with(...) local out = {} for _, list in ipairs({ ... }) do for _, k in ipairs(list) do out[#out + 1] = k end end return out end


-- the path follower's walk action (`ISWalkToTimedAction`) to the square across the window: with the window open, and with it shut (does the route go through it?)
local function walkTo(tag, spot, dir, tx, ty, cap)
    stand(spot, dir)
    local w = window()
    Pz.rec(tag)
    Pz.log({ ev = "trial_start", tag = tag, x = p:getX(), y = p:getY(), z = p:getZ(), st = stateName(), window = winState(w), target = { tx, ty } })
    local n0 = Pz.n()
    ISTimedActionQueue.add(ISWalkToTimedAction:new(p, cell:getGridSquare(tx, ty, 0)))
    local queue = ISTimedActionQueue.getTimedActionQueue(p)
    while #queue.queue > 0 and Pz.n() - n0 < (cap or 700) do
        Pz.wait(1)
        logTv(tag)
    end
    Pz.log({ ev = "trial_end", tag = tag, n = Pz.n() - n0, x = p:getX(), y = p:getY(), z = p:getZ(), st = stateName(), queue = #queue.queue, window = winState(w) })
    Pz.rec(nil)
    settle(300)
end

W.M, W.p, W.cell = M, p, cell
W.ROOM, W.OUTSIDE, W.ROOM_FAR, W.OUTSIDE_FAR = ROOM, OUTSIDE, ROOM_FAR, OUTSIDE_FAR
W.EAST, W.WEST = EAST, WEST
W.window, W.reset, W.trial, W.walkTo, W.stand, W.winState, W.with = window, reset, trial, walkTo, stand, winState, with
return W
