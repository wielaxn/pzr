-- Client run: what the keys do after a FALL from a height (light: 1.0 level, hard: 1.6 levels) on open grass, with the run keys held through it (case a)
-- or all let go in the air and pressed again once control returns (case c). Companion of trip_keys.lua (the vault stumble).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label fallkeys --script tests/oracle/traversal/fall_keys.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local DIR = { "d" }
local C = M.CENTRE
local AFTER_CONTROL = 240     -- updates recorded after control returns
local CAP = 900

local PARTS = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
    "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }
local function heal()
    p:getBodyDamage():RestoreToFullHealth()
    for _, n in ipairs(PARTS) do p:getBodyDamage():getBodyPart(BodyPartType[n]):setStiffness(0) end
    p:getStats():set(CharacterStat.ENDURANCE, 1.0)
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
        outcome = vs("ClimbFenceOutcome"), fb_s = vs("fromBehind"), fb_b = vb("fromBehind"), gfall = vb("bGetUpFromFall"), run = vb("isRunning"), spr = vb("isSprinting"), mov = vb("isMoving"), sprb = vb("isSprintButtonDown"),
        ms = Pz.call(p, "getMoveSpeed"), mv = Pz.call(p, "getMovementSpeed") })
end
local function setup() Pz.log({ ev = "setup" }) end

-- control is back once the character is in none of the states of the fall, the knock-down, the get-up and the vault
local DOWN = { ClimbOverFenceState = true, PlayerGetUpState = true, PlayerKnockedDown = true, PlayerFallingState = true, PlayerOnGroundState = true,
    PlayerFallDownState = true, CollideWithWallState = true, ClimbOverWallState = true }
local function controlBack() return not DOWN[stateName()] and not p:isOnFloor() and not p:isbFalling() and not vb("bKnockedDown") end

local function trial(tag, gait, case, height)
    Pz.tpHold(C.x, C.y, 0, 60, 6); Pz.wait(60); M.quiet(false); heal()
    local all = { unpack(gait) }
    for _, k in ipairs(DIR) do all[#all + 1] = k end
    Pz.rec(tag)
    Pz.wait(5)
    M.hold(all, true)
    Pz.wait(40)                                   -- moving at the gait before the drop
    local start = Pz.n()
    p:setZ(height); Pz.call(p, "setLastZ", height)
    Pz.log({ ev = "drop", tag = tag, n_start = start, h = height })
    local released, back_at = false, nil
    while Pz.n() - start < CAP do
        Pz.wait(1)
        logTv(tag)
        local since = Pz.n() - start
        if case == "c" and not released and since >= 4 then M.release(all) released = true Pz.log({ ev = "keys_released", tag = tag, since = since }) end
        if not back_at and since > 20 and controlBack() and p:getZ() < 0.01 then
            back_at = Pz.n()
            Pz.log({ ev = "control_back", tag = tag, since = since })
            if case == "c" then M.hold(all, true) end
        end
        if back_at and Pz.n() - back_at >= AFTER_CONTROL then break end
    end
    M.release(all)
    Pz.log({ ev = "trial_end", tag = tag, case = case, control_back = back_at })
    Pz.rec(nil)
    settle(CAP)
end

setup()
for _, h in ipairs({ 1.0, 1.6 }) do
    for _, g in ipairs({ { "run", { "shift" } }, { "sprint", { "alt" } } }) do
        for _, case in ipairs({ "a", "c" }) do
            for rep = 1, 2 do trial(string.format("fall_h%.1f_%s_%s_%d", h, g[1], case, rep), g[2], case, h) end
        end
    end
end
Pz.done()
