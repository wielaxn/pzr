-- Animation trace 3 (spec/render/animation-state.md): a recorder thread writes ONE row per client update (no gaps while keys are sent), with the
-- animation variables the machine tests, for: the walking turn-around, run reversals (D then A overlapping, spam), and the sprint start twice.
-- Run: python3 tools/oracle/resource_guard.py run --role anim -- python3 tools/oracle/client_motion.py --accept-tos --label anim_turns --script tests/oracle/anim/trace_turns.lua --seconds 900
local M = Pz.lib("lib.lua")
M.quiet()
local p = Pz.player()

local BOOLS = { "isMoving", "isRunning", "isSprinting", "isTurning", "isTurning90", "isTurningAround", "input(run)", "sneaking", "bMoving", "aim" }
local FLOATS = { "momentumScalar", "targetTwist", "WalkSpeed", "WalkInjury", "IdleSpeed", "RunSpeed", "twist" }

local function tracks(c)
    local out = {}
    for layer = 0, 2 do
        for ti = 0, 23 do
            local name = Pz.call(c, "dbgGetAnimTrackName", layer, ti)
            if name == nil or name == "" then break end
            out[#out + 1] = { layer, ti, name, Pz.call(c, "dbgGetAnimTrackTime", layer, ti), Pz.call(c, "dbgGetAnimTrackWeight", layer, ti) }
        end
    end
    return out
end

local tag, withDebug = "idle", false
local function snap()
    local c = p
    local v = {}
    for _, name in ipairs(BOOLS) do v[name] = Pz.call(c, "getVariableBoolean", name) end
    for _, name in ipairs(FLOATS) do v[name] = Pz.call(c, "getVariableFloat", name, -9) end
    local r = { kind = "anim", tag = tag, who = "player", n = Pz.n(), ms = getTimestampMs(),
        act = Pz.call(c, "getActionStateName"), an = Pz.call(c, "getAnimationStateName"), tr = tracks(c), v = v,
        x = c:getX(), y = c:getY(), mv = Pz.call(c, "getMovementSpeed"), st = Pz.call(c, "getCurrentStateName"),
        fl = { moving = Pz.call(c, "isMoving"), run = Pz.call(c, "isRunning"), spr = Pz.call(c, "isSprinting"), snk = Pz.call(c, "isSneaking"), aim = Pz.call(c, "isAiming") },
        ang = Pz.call(c, "getDirectionAngle"), aa = Pz.call(c, "getAnimAngle"), asd = Pz.call(c, "getAnimAngleStepDelta"), atd = Pz.call(c, "getAnimAngleTwistDelta") }
    local dm = Pz.call(c, "getDeferredMovement", Vector2.new())
    if dm then r.dm = { dm:getX(), dm:getY() } end
    r.dad = Pz.call(c, "getDeferredAngleDelta")
    r.daw = Pz.call(c, "getDeferredRotationWeight")
    if withDebug then r.dbg = Pz.call(c, "getAnimationDebug") end
    Pz.log(r)
end

-- one row every update, from now on
Pz.spawn(function() while true do snap() coroutine.yield() end end)

local function mark(name) Pz.log({ ev = "mark", name = name }) end
local function press(keys, t, updates)
    tag = t
    mark("press_" .. t)
    M.hold(keys, true)
    Pz.wait(updates)
    mark("release_" .. t)
    M.release(keys)
end

local x0, y0 = M.place(M.EAST)
Pz.wait(60)
tag = "idle" Pz.wait(60)

-- 1. the walking turn-around, three times (the keys of anim_loco2, then single keys)
for i = 1, 3 do
    withDebug = (i == 1)
    press({ "s", "d" }, "walk_a" .. i, 150)
    press({ "w", "a" }, "turn_a" .. i, 100)
    tag = "stop_a" .. i Pz.wait(100)
    withDebug = false
end
-- the same with one key: walk d, then release d and press a
for i = 1, 2 do
    tag = "walk_b" .. i mark("press_d") Pz.key("d", true) Pz.wait(150)
    tag = "turn_b" .. i mark("swap") Pz.key("d", false) Pz.key("a", true) Pz.wait(100)
    mark("release_a") Pz.key("a", false)
    tag = "stop_b" .. i Pz.wait(100)
end
-- 2. a run, then the opposite key while the first is held (overlap), released in turn
for i = 1, 2 do
    press({ "shift", "d" }, "run_c" .. i, 150)
    tag = "overlap_c" .. i mark("a_down") Pz.key("a", true) Pz.wait(20)
    mark("d_up") Pz.key("d", false) Pz.wait(60)
    mark("all_up") M.release({ "shift", "a" })
    tag = "stop_c" .. i Pz.wait(100)
end
-- 3. a run, then spam: a taps and d taps in quick turns
press({ "shift", "d" }, "run_d", 150)
tag = "spam_d"
for i = 1, 8 do
    Pz.key("d", false) Pz.key("a", true) Pz.wait(3)
    Pz.key("a", false) Pz.key("d", true) Pz.wait(3)
end
for i = 1, 6 do
    Pz.key("d", false) Pz.wait(1) Pz.key("d", true) Pz.wait(8)
end
M.release({ "d", "shift" })
tag = "stop_d" Pz.wait(100)
-- 4. the sprint start from rest, three times (alt first, as anim_loco2; then the direction keys first; then a walk that turns to a sprint)
for i = 1, 2 do
    press({ "alt", "s", "d" }, "sprint_e" .. i, 120)
    tag = "stop_e" .. i Pz.wait(120)
end
tag = "sprint_f1" mark("dir_first") Pz.key("s", true) Pz.key("d", true) Pz.key("alt", true) Pz.wait(120)
mark("release_f1") M.release({ "alt", "s", "d" })
tag = "stop_f1" Pz.wait(120)
-- walk first, then the sprint key (a sprint from a walk)
tag = "walk_g" Pz.key("s", true) Pz.key("d", true) Pz.wait(90)
tag = "sprint_g" mark("alt_down") Pz.key("alt", true) Pz.wait(90)
mark("release_g") M.release({ "alt", "s", "d" })
tag = "stop_g" Pz.wait(100)
-- 5. a run, then a stop with a walk key: the walk to run to walk changes (a node chosen again while it fades): taps of the run key
press({ "s", "d" }, "walk_h", 90)
tag = "runtap_h"
for i = 1, 4 do
    Pz.key("shift", true) Pz.wait(4) Pz.key("shift", false) Pz.wait(4)
end
Pz.wait(60)
M.release({ "s", "d" })
tag = "stop_h" Pz.wait(100)
Pz.done()
