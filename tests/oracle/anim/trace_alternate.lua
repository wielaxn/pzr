-- Animation trace 4 (alternating A and D at run: repeated reversals; the owner's live pattern)
-- Animation trace 3 (spec/render/animation-state.md): a recorder thread writes ONE row per client update (no gaps while keys are sent), with the
-- animation variables the machine tests, for: the walking turn-around, run reversals (D then A overlapping, spam), and the sprint start twice.
-- Run: python3 tools/oracle/resource_guard.py run --role anim -- python3 tools/oracle/client_motion.py --accept-tos --label anim_alt --script tests/oracle/anim/trace_alternate.lua --seconds 600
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

-- the middle of the 39-square free diagonal (south-east): the single keys S and W run along it, one way and the other
Pz.tpHold(M.SE.x + 19, M.SE.y + 19, 0, 60)
Pz.wait(90)
Pz.wait(60)
tag = "idle" Pz.wait(60)

-- shift held (run); the direction keys swap every `half` updates, `swaps` times; `mode` "gap": release then press; "overlap": press then release
local function alternate(name, half, swaps, mode)
    tag = name .. "_start"
    mark("shift_down") Pz.key("shift", true)
    Pz.key("s", true)
    Pz.wait(half)
    local down, other = "s", "w"
    for i = 1, swaps do
        tag = name .. "_swap" .. i
        mark("swap_" .. other)
        if mode == "overlap" then
            Pz.key(other, true) Pz.wait(4) Pz.key(down, false)
        else
            Pz.key(down, false) Pz.key(other, true)
        end
        down, other = other, down
        Pz.wait(half)
    end
    mark("release") M.release({ down, "shift" })
    tag = name .. "_stop" Pz.wait(120)
end
alternate("alt70gap", 70, 6, "gap")
alternate("alt70over", 70, 6, "overlap")
alternate("alt45gap", 45, 6, "gap")
alternate("alt100gap", 100, 4, "gap")
Pz.done()
