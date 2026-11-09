-- Animation trace (spec/render/animation-state.md, animation-clips.md): the player and a zombie in a free field, every client update records the
-- action state, the animator's state, every live animation track (layer, index, name, time, weight), the speed variables and the deferred movement.
-- Run: python3 tools/oracle/resource_guard.py run --role anim -- python3 tools/oracle/client_motion.py --accept-tos --label anim_loco --script tests/oracle/anim/trace_locomotion.lua --seconds 600
local M = Pz.lib("lib.lua")
M.quiet()
local p = Pz.player()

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

local function snap(c, tag, who, withDebug)
    local r = { kind = "anim", tag = tag, who = who, n = Pz.n(), ms = getTimestampMs(),
        act = Pz.call(c, "getActionStateName"), an = Pz.call(c, "getAnimationStateName"), tr = tracks(c),
        ws = Pz.call(c, "getVariableFloat", "WalkSpeed", -9), wi = Pz.call(c, "getVariableFloat", "WalkInjury", -9),
        x = c:getX(), y = c:getY(), mv = Pz.call(c, "getMovementSpeed"), st = Pz.call(c, "getCurrentStateName"),
        fl = { moving = Pz.call(c, "isMoving"), run = Pz.call(c, "isRunning"), spr = Pz.call(c, "isSprinting"), snk = Pz.call(c, "isSneaking"), aim = Pz.call(c, "isAiming"),
               attack = Pz.call(c, "isAttacking"), floor = Pz.call(c, "isOnFloor") },
        zwt = Pz.call(c, "getVariableString", "zombieWalkType"), asd = Pz.call(c, "getAnimAngleStepDelta"), atd = Pz.call(c, "getAnimAngleTwistDelta"), ang = Pz.call(c, "getDirectionAngle"), aa = Pz.call(c, "getAnimAngle") }
    local dm = Pz.call(c, "getDeferredMovement", Vector2.new())
    if dm then r.dm = { dm:getX(), dm:getY() } end
    r.dad = Pz.call(c, "getDeferredAngleDelta")
    r.daw = Pz.call(c, "getDeferredRotationWeight")
    if withDebug then r.dbg = Pz.call(c, "getAnimationDebug") end
    Pz.log(r)
end

local function record(tag, updates, who, c)
    for i = 1, updates do
        snap(c, tag, who, i == 1 or i % 30 == 0)
        Pz.wait(1)
    end
end

local function press(keys, tag, updates)
    M.hold(keys, true)
    record(tag, updates, "player", p)
    M.release(keys)
end

local x0, y0 = M.place(M.EAST)
Pz.wait(60)
record("idle", 90, "player", p)
press({ "s", "d" }, "walk", 180)
record("walk_stop", 120, "player", p)
press({ "shift", "s", "d" }, "run", 180)
record("run_stop", 120, "player", p)
press({ "alt", "s", "d" }, "sprint", 180)
record("sprint_stop", 120, "player", p)
press({ "s", "d" }, "walk2", 60)
press({ "w", "a" }, "turn_back", 120)
record("turn_stop", 90, "player", p)
Pz.key("c", true) Pz.wait(3) Pz.key("c", false) Pz.wait(30)            -- sneak on
press({ "s", "d" }, "sneak_walk", 120)
record("sneak_stop", 60, "player", p)
Pz.key("c", true) Pz.wait(3) Pz.key("c", false) Pz.wait(30)            -- sneak off
Pz.mouse(900, 300)
Pz.key("ctrl", true)
record("aim", 90, "player", p)
Pz.key("ctrl", false)
record("aim_stop", 60, "player", p)

-- a zombie ten squares east that has noticed the player, walking toward it for a while
local z = Pz.addZombie(x0 + 10, y0, 0, "Generic01", false)
if z then
    Pz.track({ z })
    z:spotted(p, true)
    record("zombie_idle", 5, "zombie", z)
    for i = 1, 900 do
        snap(z, "zombie_walk", "zombie", i % 60 == 1)
        Pz.wait(1)
    end
end
-- a crawler
local cz = Pz.addZombie(x0 + 8, y0, 0, "Generic01", true)
if cz then
    Pz.track({ cz })
    cz:spotted(p, true)
    for i = 1, 300 do
        snap(cz, "crawler_walk", "zombie", i % 60 == 1)
        Pz.wait(1)
    end
end
Pz.done()
