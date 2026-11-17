-- Client run (fall and get-up key rules): the fence-vault stumble and the get-up for every gait, fence and key set, per update.
-- Owner report (2026-11-16): going over a fence and tripping, the get-up is quicker when a turn key (A or D) is held than with W only. One trial = a run at a
-- fence from a start place 4.5 tiles away with the keys of its direction (W: north-west, W+D: north, D: north-east, W+A: west, A: south-west) and a gait
-- (walk: no gait key, walkE: a walk with the interact key held, which hops fences, run: shift, sprint: alt, sneak: the crouch toggle), then at `at` updates after the vault's first update one more key goes down
-- (and stays), or one key goes up. The stumble is a random draw (clumsy, obese, fitness 0): a trial that vaults clean is dropped and played again.
-- Every update is recorded under the trial's tag (the recorder's rows: place, facing, state, node) plus a `tv` line with the variables the get-up reads.
-- Sets: probe (which fence and gait stumbles at all), variants (falls from a height: the get-up variants), a (W, W+D and D from the start, W then A or D pressed during the fall),
-- b (the west-bound keys at the west-edge fence), walk (a walk with and without the interact key), all (the five in this order).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label stumblekeys --script tests/oracle/traversal/stumble_keys.lua
-- (a set is chosen with a line `STUMBLE_SET = "a"` in an --extra-lua file or by editing the copy; the default is `all`)
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local SET = rawget(_G, "STUMBLE_SET") or "all"
local KEPT = tonumber(rawget(_G, "STUMBLE_KEPT") or 1)  -- the default of `keep`
local TRIES = tonumber(rawget(_G, "STUMBLE_TRIES") or 16)
local AFTER_CONTROL = 80
local CAP = 800
local LANE = 4.5

-- The fences of the start map (squares found by tests/oracle/object_collision/find_squares.py): `edge` N is crossed going north (the player comes from the
-- south), W going west (from the east); (cx, cy) is the point on the edge line the runs aim at.
local FENCES = {
    lowmetal = { kind = "low metal (chain link), north edge", edge = "N", cx = 10690.0, cy = 9373.0 },
    lowwood = { kind = "low wood, north edge", edge = "N", cx = 10663.0, cy = 9383.0 },
    tallwood = { kind = "tall wood, north edge", edge = "N", cx = 10718.0, cy = 9407.0 },
    tallmetal = { kind = "tall metal (chain link), north edge", edge = "N", cx = 10733.0, cy = 9405.0 },
    tallwoodW = { kind = "tall wood, west edge", edge = "W", cx = 10724.0, cy = 9393.5 },
    lowwoodW = { kind = "low wood, west edge", edge = "W", cx = 10670.0, cy = 9380.5 },
}
-- key sets by direction: letters and the step of the world position per update (screen W = north-west)
local DIRS = {
    W = { keys = { "w" }, dx = -1, dy = -1 },
    WD = { keys = { "w", "d" }, dx = 0, dy = -1 },
    D = { keys = { "d" }, dx = 1, dy = -1 },
    WA = { keys = { "w", "a" }, dx = -1, dy = 0 },
    A = { keys = { "a" }, dx = -1, dy = 1 },
}
local GAITS = { walk = nil, walkE = "e", run = "shift", sprint = "alt", sneak = "c" }

local PARTS = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
    "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }
local function heal()
    p:getBodyDamage():RestoreToFullHealth()
    for _, n in ipairs(PARTS) do p:getBodyDamage():getBodyPart(BodyPartType[n]):setStiffness(0) end
    p:getStats():set(CharacterStat.ENDURANCE, 0.7)
end
local function stateName() return Pz.call(p, "getCurrentStateName") end
local function vb(name) local ok, v = pcall(function() return p:getVariableBoolean(name) end) return ok and v or nil end
local function vs(name) local ok, v = pcall(function() return p:getVariableString(name) end) return ok and v or nil end
local function vf(name) local ok, v = pcall(function() return p:getVariableFloat(name, -1) end) return ok and v or nil end
local function logTv(tag)
    Pz.log({ ev = "tv", tag = tag, st = stateName(), an = Pz.call(p, "getAnimationStateName"), fall = p:isbFalling(), floor = p:isOnFloor(),
        kd = vb("bKnockedDown"), gq = vb("getUpQuick"), gw = vb("getUpWalk"), front = vb("fallOnFront"), bump = vb("BumpFall"), bdone = vb("BumpDone"),
        outcome = vs("ClimbFenceOutcome"), run = vb("isRunning"), spr = vb("isSprinting"), mov = vb("isMoving"), sneak = Pz.call(p, "isSneaking"),
        turning = vb("isTurning"), t90 = vb("isTurning90"), tar = vb("isTurningAround"), pm = vb("pressedMovement"), prb = vb("pressedRunButton"),
        turnaround = vb("turnaround"), ms = Pz.call(p, "getMoveSpeed"), mv = Pz.call(p, "getMovementSpeed"), wsv = vf("WalkSpeed"), rsv = vf("RunSpeed"),
        ssv = vf("SprintSpeed"), tdl = vf("TurnDelta") })
end
local function setup()
    pcall(function() p:getCharacterTraits():add(CharacterTrait.CLUMSY) end)
    pcall(function() p:getCharacterTraits():add(CharacterTrait.OBESE) end)
    pcall(function() p:setPerkLevelDebug(Perks.Fitness, 0) end)
    Pz.log({ ev = "setup", set = SET })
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

local function startPlace(fence, dir)
    local f, d = FENCES[fence], DIRS[dir]
    return f.cx - d.dx * LANE, f.cy - d.dy * LANE
end
local function tap(key) Pz.key(key, true) Pz.wait(2) Pz.key(key, false) Pz.wait(2) end

-- spec: { fence, dir, gait, add = { key, at } | nil, up = { key, at } | nil }
local function trial(tag, spec)
    local sx, sy = startPlace(spec.fence, spec.dir)
    Pz.tpHold(sx, sy, 0, 60, 6)
    local d = DIRS[spec.dir]
    local len = math.sqrt(d.dx * d.dx + d.dy * d.dy)
    Pz.call(p, "setForwardDirection", Vector2.new(d.dx / len, d.dy / len))
    Pz.wait(60)
    M.quiet(false)
    heal()
    if Pz.call(p, "isSneaking") then tap("c") end
    if spec.gait == "sneak" then tap("c") end
    local dirKeys = DIRS[spec.dir].keys
    local held = {}
    for _, k in ipairs(dirKeys) do held[#held + 1] = k end
    if GAITS[spec.gait] and spec.gait ~= "sneak" then held[#held + 1] = GAITS[spec.gait] end
    Pz.rec(tag)
    M.hold(held, true)
    local n0, outcome, started = Pz.n(), nil, nil
    local seen = {}
    while Pz.n() - n0 < 360 do
        Pz.wait(1)
        logTv(tag)
        local st = stateName()
        if not seen[st] then seen[st] = Pz.n() - n0 end
        if st == "ClimbOverFenceState" then outcome = vs("ClimbFenceOutcome") started = Pz.n() break end
    end
    local ps = {}
    for k, v in pairs(seen) do ps[#ps + 1] = k .. "@" .. v end
    Pz.log({ ev = "vault", tag = tag, fence = spec.fence, dir = spec.dir, gait = spec.gait, outcome = outcome, n_start = started,
        add = spec.add and (spec.add.key .. "@" .. spec.add.at) or nil, up = spec.up and (spec.up.key .. "@" .. spec.up.at) or nil,
        x = p:getX(), y = p:getY(), states = table.concat(ps, ",") })
    if outcome ~= "fall" then
        M.release({ "w", "a", "s", "d", "shift", "alt", "e" }); Pz.rec(nil); settle(CAP); return false, outcome
    end
    local addDone, upDone, back_at = false, false, nil
    while Pz.n() - started < CAP do
        Pz.wait(1)
        logTv(tag)
        local since = Pz.n() - started
        if spec.add and not addDone and since >= spec.add.at then
            addDone = true
            Pz.key(spec.add.key, true)
            Pz.log({ ev = "keyev", tag = tag, since = since, n = Pz.n(), down = spec.add.key })
        end
        if spec.up and not upDone and since >= spec.up.at then
            upDone = true
            Pz.key(spec.up.key, false)
            Pz.log({ ev = "keyev", tag = tag, since = since, n = Pz.n(), up = spec.up.key })
        end
        if not back_at and since > 20 and controlBack() and since > ((spec.add and spec.add.at) or 0) + 25 then
            back_at = Pz.n()
            Pz.log({ ev = "control_back", tag = tag, since = since })
        end
        if back_at and Pz.n() - back_at >= AFTER_CONTROL then break end
    end
    M.release({ "w", "a", "s", "d", "shift", "alt", "e" })
    Pz.log({ ev = "trial_end", tag = tag, control_back = back_at })
    Pz.rec(nil)
    settle(CAP)
    return true, outcome
end

local function keep(tag, spec, wanted)
    local kept, tries = 0, 0
    local KEPT = wanted or KEPT
    local outcomes = {}
    while kept < KEPT and tries < TRIES do
        tries = tries + 1
        local ok, outcome = trial(string.format("%s_k%d", tag, kept + 1), spec)
        outcomes[#outcomes + 1] = tostring(outcome)
        if ok then kept = kept + 1 end
    end
    Pz.log({ ev = "set_done", tag = tag, kept = kept, tries = tries, outcomes = table.concat(outcomes, ",") })
end

-- the get-up variants after a hard fall (1.6 levels) from the fall_keychange trials: run in the first minutes of a session, in this order, to see whether the
-- sprint get-up (115 or 140 updates in the stock) changes after a fall with no key held
local FALL_X, FALL_Y = M.CENTRE.x, M.CENTRE.y
local function fallTrial(tag, gait, pattern)
    Pz.tpHold(FALL_X, FALL_Y, 0, 60, 6)
    Pz.wait(60)
    M.quiet(false)
    heal()
    p:getStats():set(CharacterStat.ENDURANCE, 1.0)
    local keys = { gait, "d" }
    Pz.rec(tag)
    Pz.wait(5)
    M.hold(keys, true)
    Pz.wait(40)
    local start = Pz.n()
    p:setZ(1.6)
    Pz.call(p, "setLastZ", 1.6)
    Pz.log({ ev = "drop", tag = tag, n_start = start, pattern = pattern, gait = gait })
    local back_at, released, pressed = nil, false, false
    while Pz.n() - start < 700 do
        Pz.wait(1)
        logTv(tag)
        local since = Pz.n() - start
        if pattern == "nokey" and not released and since >= 110 then
            released = true
            M.release(keys)
            Pz.log({ ev = "keyev", tag = tag, since = since, n = Pz.n(), up = "all" })
        end
        if pattern == "nokey" and released and not pressed and since >= 130 then
            pressed = true
            M.hold(keys, true)
            Pz.log({ ev = "keyev", tag = tag, since = since, n = Pz.n(), down = "all" })
        end
        if not back_at and since > 140 and controlBack() and p:getZ() < 0.01 then
            back_at = Pz.n()
            Pz.log({ ev = "control_back", tag = tag, since = since })
        end
        if back_at and Pz.n() - back_at >= 60 then break end
    end
    M.release({ "w", "a", "s", "d", "shift", "alt", "e" })
    Pz.log({ ev = "trial_end", tag = tag, control_back = back_at })
    Pz.rec(nil)
    settle(CAP)
end

local function times(gait)
    if gait == "sprint" then return { 5, 60, 100, 135 } end
    return { 5, 30, 50 }
end

setup()
if SET == "probe" then
    for _, fence in ipairs({ "lowmetal", "lowwood", "tallwood", "tallmetal" }) do
        for _, gait in ipairs({ "walk", "run", "sprint", "sneak" }) do
            keep(string.format("pr_%s_%s_W", fence, gait), { fence = fence, dir = "W", gait = gait })
        end
    end
elseif SET == "variants" or SET == "all" then
    for i = 1, 3 do fallTrial("var_a_sprint_hold_" .. i, "alt", "hold") end
    fallTrial("var_b_sprint_nokey_1", "alt", "nokey")
    for i = 1, 3 do fallTrial("var_c_sprint_hold_" .. i, "alt", "hold") end
    fallTrial("var_d_run_hold_1", "shift", "hold")
    for i = 1, 2 do fallTrial("var_e_sprint_hold_" .. i, "alt", "hold") end
    for i = 1, 2 do fallTrial("var_f_run_nokey_" .. i, "shift", "nokey") end
    for i = 1, 2 do fallTrial("var_g_sprint_hold_" .. i, "alt", "hold") end
end
if SET == "a" or SET == "all" then
    local fences = rawget(_G, "STUMBLE_FENCES") or { "lowmetal", "lowwood" }
    local gaits = rawget(_G, "STUMBLE_GAITS") or { "run", "sprint" }
    for _, fence in ipairs(fences) do
        for _, gait in ipairs(gaits) do
            for _, dir in ipairs({ "W", "WD", "D" }) do
                keep(string.format("%s_%s_%s", fence, gait, dir), { fence = fence, dir = dir, gait = gait }, 3)
            end
            for _, at in ipairs(times(gait)) do
                keep(string.format("%s_%s_W_A%03d", fence, gait, at), { fence = fence, dir = "W", gait = gait, add = { key = "a", at = at } })
                keep(string.format("%s_%s_W_D%03d", fence, gait, at), { fence = fence, dir = "W", gait = gait, add = { key = "d", at = at } })
            end
        end
    end
end
if SET == "b" or SET == "all" then
    for _, gait in ipairs({ "run", "sprint" }) do
        for _, dir in ipairs({ "W", "WA", "A" }) do
            keep(string.format("lowwoodW_%s_%s", gait, dir), { fence = "lowwoodW", dir = dir, gait = gait }, 2)
        end
    end
end
if SET == "walk" or SET == "all" then
    -- a walk and a sneak never vault without the interact key and the stumble is drawn for run and sprint only: one check each
    keep("walkE_lowmetal_W", { fence = "lowmetal", dir = "W", gait = "walkE" }, 2)
    keep("walk_lowmetal_W", { fence = "lowmetal", dir = "W", gait = "walk" }, 1)
end
Pz.done()
