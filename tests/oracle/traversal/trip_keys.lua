-- Client run: what the keys do after a fence vault that ends in a trip (the stumble outcome), by gait and key case.
-- Cases: a = every key stays held the whole time; b = the run or sprint key is released during the fall and pressed again once control
-- returns; c = every key is released during the fall and pressed again once control returns.
-- The fence is the one north-east of the motion scenarios' start place (the stock vaults it in stop_sprint_d), with open ground beyond. The stumble is a random draw, so the character is set up for a high
-- chance (clumsy, fitness 0, tired) and a trial that vaults without a stumble is dropped and repeated. Every update of a kept trial is logged
-- under its tag (the recorder's rows) plus an `tv` line with the variables of the fall and the get-up.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label trip --script tests/oracle/traversal/trip_keys.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local EAST = { "d" }                         -- the key of the scenario letter D: north-east from the motion scenarios' start place
local X, Y = 10690.5, 9377.5                 -- the start place of the motion scenarios; the fence is 5 to 6 tiles away
local KEPT_PER_SET = tonumber(rawget(_G, "TRIP_KEPT") or 2)
local ATTEMPTS_PER_SET = 14
local RELEASE_AFTER = 12      -- updates after the stumble starts at which the keys are released (cases b and c)
local AFTER_CONTROL = 240     -- updates recorded after control returns
local CAP = 900

local PARTS = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
    "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }
local function heal()
    p:getBodyDamage():RestoreToFullHealth()
    for _, n in ipairs(PARTS) do p:getBodyDamage():getBodyPart(BodyPartType[n]):setStiffness(0) end
    p:getStats():set(CharacterStat.ENDURANCE, 0.7)
end
local function stand()
    Pz.tpHold(X, Y, 0, 60, 6)
    Pz.wait(60)
    M.quiet(false)
end
local function stateName() return Pz.call(p, "getCurrentStateName") end
local function settle(cap)
    local n0 = Pz.n()
    while Pz.n() - n0 < cap do
        if stateName() == "IdleState" and not p:isOnFloor() and not p:isbFalling() then return Pz.n() - n0 end
        Pz.wait(1)
    end
    return -1
end
local function vb(name) local ok, v = pcall(function() return p:getVariableBoolean(name) end) return ok and v or nil end
local function vs(name) local ok, v = pcall(function() return p:getVariableString(name) end) return ok and v or nil end
local function logTv(tag)
    Pz.log({ ev = "tv", tag = tag, st = stateName(), an = Pz.call(p, "getAnimationStateName"), fall = p:isbFalling(), floor = p:isOnFloor(),
        kd = vb("bKnockedDown"), gq = vb("getUpQuick"), gw = vb("getUpWalk"), front = vb("fallOnFront"), bump = vb("BumpFall"),
        outcome = vs("ClimbFenceOutcome"), run = vb("isRunning"), spr = vb("isSprinting"), mov = vb("isMoving"), sprb = vb("isSprintButtonDown"),
        ms = Pz.call(p, "getMoveSpeed"), mv = Pz.call(p, "getMovementSpeed") })
end
local function setup()
    local ok = pcall(function() p:getCharacterTraits():add(CharacterTrait.CLUMSY) end)
    local ok2 = pcall(function() p:setPerkLevelDebug(Perks.Fitness, 0) end)
    local ok3 = pcall(function() p:getCharacterTraits():add(CharacterTrait.OBESE) end)
    Pz.log({ ev = "setup", clumsy = ok, fitness = ok2, obese = ok3 })
end

-- control is back once the character is in none of the states of the fall, the knock-down, the get-up and the vault
local DOWN = { ClimbOverFenceState = true, PlayerGetUpState = true, PlayerKnockedDown = true, PlayerFallingState = true, PlayerOnGroundState = true,
    PlayerFallDownState = true, CollideWithWallState = true, ClimbOverWallState = true }
local function controlBack() return not DOWN[stateName()] and not p:isOnFloor() and not p:isbFalling() and not vb("bKnockedDown") end

local function trial(tag, gait, case)
    stand()
    heal()
    local all = { unpack(gait) }
    for _, k in ipairs(EAST) do all[#all + 1] = k end
    Pz.rec(tag)
    M.hold(all, true)
    local n0 = Pz.n()
    local outcome, started
    while Pz.n() - n0 < 320 do
        Pz.wait(1)
        logTv(tag)
        if stateName() == "ClimbOverFenceState" then outcome = vs("ClimbFenceOutcome") started = Pz.n() break end
    end
    Pz.log({ ev = "vault", tag = tag, outcome = outcome, n_start = started })
    if outcome ~= "fall" then
        M.release(all); Pz.rec(nil); settle(CAP); return false
    end
    local released, pressed = false, false
    local back_at = nil
    while Pz.n() - started < CAP do
        Pz.wait(1)
        logTv(tag)
        local since = Pz.n() - started
        if case ~= "a" and not released and since >= RELEASE_AFTER then
            if case == "b" then M.release(gait) else M.release(all) end
            released = true
            Pz.log({ ev = "keys_released", tag = tag, case = case, since = since })
        end
        if not back_at and since > RELEASE_AFTER + 5 and controlBack() then
            back_at = Pz.n()
            Pz.log({ ev = "control_back", tag = tag, since = since })
            if case == "b" then M.hold(gait, true) pressed = true
            elseif case == "c" then M.hold(all, true) pressed = true end
            Pz.log({ ev = "keys_pressed", tag = tag, case = case, n = Pz.n() })
        end
        if back_at and Pz.n() - back_at >= AFTER_CONTROL then break end
    end
    M.release(all)
    Pz.log({ ev = "trial_end", tag = tag, case = case, control_back = back_at, released = released, pressed = pressed })
    Pz.rec(nil)
    settle(CAP)
    return true
end

setup()
for _, gaitInfo in ipairs({ { "sprint", { "alt" } }, { "run", { "shift" } } }) do
    for _, case in ipairs({ "a", "b", "c" }) do
        local kept, tries = 0, 0
        while kept < KEPT_PER_SET and tries < ATTEMPTS_PER_SET do
            tries = tries + 1
            if trial("trip_" .. gaitInfo[1] .. "_" .. case .. "_" .. (kept + 1), gaitInfo[2], case) then kept = kept + 1 end
        end
        Pz.log({ ev = "set_done", gait = gaitInfo[1], case = case, kept = kept, tries = tries })
    end
end
if not Pz.suite then Pz.done() end
