-- Client run (turning audit): CHANGING keys during a fall, a stumble, the knock-down and the get-up, by phase offset, gait and load.
-- Models: fall_keys.lua (falls from a height) and trip_keys.lua (the fence-vault stumble). One trial = one fall or stumble with a key pattern: at `T`
-- updates after the fall starts (the drop for a fall, the vault's start for a stumble) the pattern changes the keys; every update is recorded under the
-- trial's tag (the recorder's rows: state, angle, body angle, place) plus a `tv` line with the variables of the fall and the get-up.
-- Patterns: hold (no change), rev (D to A), quarter (D to W), diag (S added), gaitoff (the gait key let go), swap (alt to shift), relpress (all let go, pressed 20 later), tap (D let go for 3).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label fallkc --script tests/oracle/traversal/fall_keychange.lua [--extra-lua FILE with FALLKC_SET = "hard"|"light"|"stumble"|"loaded"]
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local X, Y = 10690.5, 9377.5                 -- the start place of the motion scenarios (the fence of trip_keys.lua)
local AFTER_CONTROL = 60
local CAP = 700
local SET = rawget(_G, "FALLKC_SET") or "all"

local PARTS = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
    "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }
local function heal()
    p:getBodyDamage():RestoreToFullHealth()
    for _, n in ipairs(PARTS) do p:getBodyDamage():getBodyPart(BodyPartType[n]):setStiffness(0) end
    p:getStats():set(CharacterStat.ENDURANCE, 1.0)
end
local LOAD_SHARE = { [0] = 0, [1] = 1.02, [2] = 1.27, [3] = 1.52, [4] = 1.77 }
local function loadTo(level)
    local inv = p:getInventory()
    pcall(function() Pz.call(inv, "RemoveAll", "Base.Axe") Pz.call(inv, "RemoveAll", "Base.Pencil") end)
    if level == 0 then return end
    local want, k = LOAD_SHARE[level] * p:getMaxWeight(), 0
    while inv:getCapacityWeight() < want and k < 400 do
        inv:AddItem((inv:getCapacityWeight() + 3.0 <= want) and "Base.Axe" or "Base.Pencil") k = k + 1
    end
    Pz.log({ ev = "load", level = level, weight = inv:getCapacityWeight(), maxw = p:getMaxWeight() })
end
local function stateName() return Pz.call(p, "getCurrentStateName") end
local function vb(name) local ok, v = pcall(function() return p:getVariableBoolean(name) end) return ok and v or nil end
local function vs(name) local ok, v = pcall(function() return p:getVariableString(name) end) return ok and v or nil end
local function logTv(tag)
    Pz.log({ ev = "tv", tag = tag, st = stateName(), an = Pz.call(p, "getAnimationStateName"), fall = p:isbFalling(), floor = p:isOnFloor(),
        kd = vb("bKnockedDown"), gq = vb("getUpQuick"), gw = vb("getUpWalk"), front = vb("fallOnFront"), outcome = vs("ClimbFenceOutcome"),
        run = vb("isRunning"), spr = vb("isSprinting"), mov = vb("isMoving"), turning = vb("isTurning"), t90 = vb("isTurning90"),
        ms = Pz.call(p, "getMoveSpeed"), mv = Pz.call(p, "getMovementSpeed") })
end
local function settle(cap)
    local n0 = Pz.n()
    while Pz.n() - n0 < cap do
        if stateName() == "IdleState" and not p:isOnFloor() and not p:isbFalling() then return Pz.n() - n0 end
        Pz.wait(1)
    end
    return -1
end
local DOWN = { ClimbOverFenceState = true, PlayerGetUpState = true, PlayerKnockedDown = true, PlayerFallingState = true, PlayerOnGroundState = true,
    PlayerFallDownState = true, CollideWithWallState = true, ClimbOverWallState = true }
local function controlBack() return not DOWN[stateName()] and not p:isOnFloor() and not p:isbFalling() and not vb("bKnockedDown") end

-- the key events of a pattern at T: a list of { since, down = {...}, up = {...} }
local function events(pattern, T, gait)
    local g = gait[1]
    if pattern == "hold" then return {}
    elseif pattern == "rev" then return { { T, { "a" }, { "d" } } }
    elseif pattern == "quarter" then return { { T, { "w" }, { "d" } } }
    elseif pattern == "diag" then return { { T, { "s" }, {} } }
    elseif pattern == "gaitoff" then return { { T, {}, { g } } }
    elseif pattern == "swap" then return { { T, { "shift" }, { "alt" } } }
    elseif pattern == "relpress" then return { { T, {}, { g, "d" } }, { T + 20, { g, "d" }, {} } }
    elseif pattern == "tap" then return { { T, {}, { "d" } }, { T + 3, { "d" }, {} } }
    end
    return {}
end
local function applyEvents(tag, evs, since, doneSet)
    for i, e in ipairs(evs) do
        if not doneSet[i] and since >= e[1] then
            doneSet[i] = true
            for _, k in ipairs(e[3]) do Pz.key(k, false) end
            for _, k in ipairs(e[2]) do Pz.key(k, true) end
            Pz.log({ ev = "keyev", tag = tag, since = since, n = Pz.n(), down = table.concat(e[2], "+"), up = table.concat(e[3], "+") })
        end
    end
end
local function allKeys(gait) return { gait[1], "d" } end

-- a fall from `height` levels; returns when control has been back for AFTER_CONTROL updates
local function fallTrial(tag, gait, pattern, T, height, level)
    Pz.tpHold(C.x, C.y, 0, 60, 6); Pz.wait(60); M.quiet(false); heal(); loadTo(level)
    local all = allKeys(gait)
    Pz.rec(tag)
    Pz.wait(5)
    M.hold(all, true)
    Pz.wait(40)
    local start = Pz.n()
    p:setZ(height); Pz.call(p, "setLastZ", height)
    Pz.log({ ev = "drop", tag = tag, n_start = start, h = height, pattern = pattern, T = T, gait = gait[2], load = level })
    local evs, done, back_at = events(pattern, T, gait), {}, nil
    while Pz.n() - start < CAP do
        Pz.wait(1)
        logTv(tag)
        local since = Pz.n() - start
        applyEvents(tag, evs, since, done)
        if not back_at and since > 20 and controlBack() and p:getZ() < 0.01 and since > T + 25 then back_at = Pz.n() Pz.log({ ev = "control_back", tag = tag, since = since }) end
        if back_at and Pz.n() - back_at >= AFTER_CONTROL then break end
    end
    M.release({ "d", "a", "w", "s", "shift", "alt" })
    Pz.log({ ev = "trial_end", tag = tag, control_back = back_at })
    Pz.rec(nil)
    settle(CAP)
end

-- the fence vault stumble: character set up for a high stumble chance; a trial whose vault does not come out as a stumble is dropped and played again
local function stumbleSetup(on)
    for _, name in ipairs({ "CLUMSY", "OBESE" }) do
        pcall(function() local t = p:getCharacterTraits() if on then t:add(CharacterTrait[name]) else t:remove(CharacterTrait[name]) end end)
    end
    pcall(function() p:setPerkLevelDebug(Perks.Fitness, on and 0 or 5) end)
end
local function stumbleTrial(tag, gait, pattern, T, level)
    Pz.tpHold(X, Y, 0, 60, 6); Pz.wait(60); M.quiet(false); heal(); loadTo(level)
    local all = allKeys(gait)
    Pz.rec(tag)
    M.hold(all, true)
    local n0, outcome, started = Pz.n(), nil, nil
    while Pz.n() - n0 < 320 do
        Pz.wait(1); logTv(tag)
        if stateName() == "ClimbOverFenceState" then outcome = vs("ClimbFenceOutcome") started = Pz.n() break end
    end
    Pz.log({ ev = "vault", tag = tag, outcome = outcome, n_start = started, pattern = pattern, T = T, gait = gait[2], load = level })
    if outcome ~= "fall" then M.release({ "d", "shift", "alt" }); Pz.rec(nil); settle(CAP); return false end
    local evs, done, back_at = events(pattern, T, gait), {}, nil
    while Pz.n() - started < CAP do
        Pz.wait(1); logTv(tag)
        local since = Pz.n() - started
        applyEvents(tag, evs, since, done)
        if not back_at and since > 20 and controlBack() and since > T + 25 then back_at = Pz.n() Pz.log({ ev = "control_back", tag = tag, since = since }) end
        if back_at and Pz.n() - back_at >= AFTER_CONTROL then break end
    end
    M.release({ "d", "a", "w", "s", "shift", "alt" })
    Pz.log({ ev = "trial_end", tag = tag, control_back = back_at })
    Pz.rec(nil)
    settle(CAP)
    return true
end

local GAITS = { { "shift", "run" }, { "alt", "sprint" } }
local PATTERNS = { "hold", "rev", "quarter", "diag", "gaitoff", "swap", "relpress", "tap" }
local function want(name) return SET == "all" or SET == name end
local function patternsFor(g, list) local out = {} for _, pt in ipairs(list) do if not (pt == "swap" and g[2] ~= "sprint") then out[#out + 1] = pt end end return out end

if want("hard") then
    for _, g in ipairs({ GAITS[2], GAITS[1] }) do
        for _, pt in ipairs(patternsFor(g, PATTERNS)) do
            for _, T in ipairs({ 5, 45, 110 }) do
                if pt ~= "hold" or T == 5 then fallTrial(string.format("hard_%s_%s_t%03d", g[2], pt, T), g, pt, T, 1.6, 0) end
            end
        end
    end
end
if want("light") then
    for _, pt in ipairs(PATTERNS) do
        for _, T in ipairs({ 5, 15, 30 }) do
            if pt ~= "hold" or T == 5 then fallTrial(string.format("light_sprint_%s_t%03d", pt, T), GAITS[2], pt, T, 1.0, 0) end
        end
    end
end
if want("loaded") then
    for _, level in ipairs({ 2, 4 }) do
        for _, g in ipairs(GAITS) do
            for _, pt in ipairs({ "hold", "rev", "quarter", "relpress" }) do
                for _, T in ipairs({ 5, 45, 110 }) do
                    -- a loaded character that lands with no key held lay in the on-ground state for good in the first run (`relpress` at 110): every later trial started down; it is the last pattern and its trial is the last of a level
                    if (pt ~= "hold" or T == 5) and not (pt == "relpress" and T == 110) then fallTrial(string.format("ldfall%d_%s_%s_t%03d", level, g[2], pt, T), g, pt, T, 1.6, level) end
                end
            end
        end
    end
end
if want("loadedstuck") then
    -- the case that left the loaded character lying (level 2, run, all keys let go at 110 and pressed at 130), alone and last, then the same unloaded for comparison
    fallTrial("ldfall2_run_relpress_t110", GAITS[1], "relpress", 110, 1.6, 2)
end
if want("stumble") then
    stumbleSetup(true)
    -- the stumble is a random draw (a trial that vaults clean is played again, up to 14 times): the sets are kept small
    for _, spec in ipairs({ { 0, GAITS[2] }, { 0, GAITS[1] }, { 3, GAITS[2] } }) do
        local level, g = spec[1], spec[2]
        for _, pt in ipairs({ "hold", "rev", "quarter", "relpress" }) do
            for _, T in ipairs(pt == "hold" and { 5 } or { 10, 40 }) do
                local kept, tries = 0, 0
                while kept < 1 and tries < 14 do
                    tries = tries + 1
                    if stumbleTrial(string.format("stumble%s_%s_%s_t%03d", level > 0 and ("_ld" .. level) or "", g[2], pt, T), g, pt, T, level) then kept = kept + 1 end
                end
                Pz.log({ ev = "set_done", g = g[2], pt = pt, T = T, kept = kept, tries = tries })
            end
        end
    end
    stumbleSetup(false)
end
Pz.done()
