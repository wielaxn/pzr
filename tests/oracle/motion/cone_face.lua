-- Face probe: the vision cone's axis against the head as drawn, per update (the cone audit of 2026-11-11).
-- Stock client, solo world, open field by day (tests/oracle/motion/lib.lua). While a case runs, a sampler logs at every update ("cs" events) the exact place,
-- the can-see and could-see flags of the 19 by 19 squares around the player (as cone.lua), the look vector and the aim vector (Lua calls), and sets the
-- player's mod data number "pzrTrace" to the update number: the java agent of .local/oracle-hooks/ (bonetrace.jar) polls every 0.5 ms while that number is set
-- and writes the animation angles and the rotation of the pelvis, spine, shoulder, neck and head bones to its own file, each line carrying the update number
-- it was taken in. The per-update rows of the motion mod (Pz.rec) hold the body angle, the keyed facing and the flags.
-- Cases (PARTS, nil = all):
--   aimseq    aim button held, the pointer stepped through eight directions about the player (180, 90 and 45 degree steps), standing; and the same
--             walking and running (keys held, the pointer at eight directions over two passes there and back)
--   circle    aim button held, the pointer moved round the player at 1.5 and 3 degrees an update, both senses, standing and walking
--   release   the aim button released with the pointer held, standing and walking
--   turn      the keys change at a walk, run and sprint (and standing): 45, 90 and 180 degrees
-- The checker is tests/oracle/motion/cone_face_report.py.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local PARTS = nil
local function want(name) return PARTS == nil or PARTS[name] end

local HALF = 9
local SETTLE_START = 700

-- world direction -> keys; the pointer's screen offset of a world direction (isometric 2:1)
local DIRS = { N = { "w", "d" }, NE = { "d" }, E = { "s", "d" }, SE = { "s" }, S = { "s", "a" }, SW = { "a" }, W = { "w", "a" }, NW = { "w" } }
local WORLD_DEG = { E = 0, SE = 45, S = 90, SW = 135, W = 180, NW = 225, N = 270, NE = 315 }   -- the pointer's world direction (atan2(y, x))
local POINTER_K = 295                                                                          -- pixels of screen offset per unit world direction

-- the player's place on the screen at body height (about 93 pixels above the feet: the aim is measured from there)
local AIM_ORIGIN_RISE = 93
local function playerScreen()
    local x = IsoUtils.XToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffX()
    local y = IsoUtils.YToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffY() - AIM_ORIGIN_RISE
    return x, y
end

local curTag = nil
local function setPointer(deg, label)
    local th = math.rad(deg)
    local sx, sy = playerScreen()
    local ox = POINTER_K * (math.cos(th) - math.sin(th))
    local oy = POINTER_K * 0.5 * (math.cos(th) + math.sin(th))
    Pz.log({ ev = "pt", tag = curTag, deg = deg % 360, label = label })
    Pz.mouse(math.floor(sx + ox + 0.5), math.floor(sy + oy + 0.5))
end

-- ---------------------------------------------------------------- the sampler
local sampling = false
local lookV, aimV = Vector2.new(), Vector2.new()
Pz.spawn(function()
    while true do
        local md = p:getModData()
        if sampling then
            md.pzrTrace = Pz.n()
            local c = getCell()
            local px, py = p:getX(), p:getY()
            local bx, by = math.floor(px), math.floor(py)
            local see, could = {}, {}
            for dy = -HALF, HALF do
                for dx = -HALF, HALF do
                    local sq = c:getGridSquare(bx + dx, by + dy, 0)
                    if sq then
                        see[#see + 1] = sq:isCanSee(0) and "1" or "0"
                        could[#could + 1] = sq:isCouldSee(0) and "1" or "0"
                    else
                        see[#see + 1] = "x"
                        could[#could + 1] = "x"
                    end
                end
            end
            local row = { ev = "cs", tag = curTag, x = px, y = py, bx = bx, by = by, see = table.concat(see), could = table.concat(could) }
            local ok = Pz.call(p, "getLookVector", lookV)
            if ok then row.lx, row.ly = ok:getX(), ok:getY() end
            local oka = Pz.call(p, "getAimVector", aimV)
            if oka then row.ax, row.ay = oka:getX(), oka:getY() end
            Pz.log(row)
        else
            md.pzrTrace = false
        end
        Pz.wait(1)
    end
end)

M.holdHour(12)
Pz.log({ ev = "setup", half = HALF })
Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(SETTLE_START)
Pz.call(getCore(), "setOptionPanCameraWhileAiming", false)

local function begin(tag, extra)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(120)
    curTag = tag
    Pz.rec(tag)
    sampling = true
    local e = { ev = "case_begin", tag = tag }
    for k, v in pairs(extra or {}) do e[k] = v end
    Pz.log(e)
end

local function finish(tag)
    Pz.log({ ev = "end", tag = tag })
    Pz.wait(30)
    sampling = false
    Pz.wait(2)
    Pz.rec(nil)
end

local function keysOf(gait, dir)
    local k = {}
    local gk = { stand = {}, walk = {}, run = { "shift" }, sprint = { "alt" } }
    if gait ~= "stand" then for _, x in ipairs(gk[gait]) do k[#k + 1] = x end end
    if dir then for _, x in ipairs(DIRS[dir]) do k[#k + 1] = x end end
    return k
end

-- ---------------------------------------------------------------- plain key turns (no aim)
local function turnTest(gait, a, b)
    local tag = string.format("turn_%s_%s_%s", gait, a, b)
    local keysA, keysB = keysOf(gait, a), keysOf(gait, b)
    if gait == "stand" then keysA, keysB = {}, {} for _, k in ipairs(DIRS[a]) do keysA[#keysA + 1] = k end for _, k in ipairs(DIRS[b]) do keysB[#keysB + 1] = k end end
    begin(tag, { gait = gait, from = a, to = b })
    Pz.wait(20)
    M.hold(keysA, true)
    Pz.wait(gait == "stand" and 40 or 70)
    Pz.log({ ev = "switch", tag = tag })
    M.release(keysA)
    if gait == "stand" then Pz.wait(80) end
    M.hold(keysB, true)
    Pz.wait(gait == "stand" and 40 or 150)
    M.release(keysB)
    finish(tag)
end

if want("turn") then
    for _, gait in ipairs({ "walk", "run", "sprint", "stand" }) do
        turnTest(gait, "E", "SE")        -- 45 degrees
        turnTest(gait, "E", "S")         -- 90 degrees
        turnTest(gait, "E", "W")         -- 180 degrees
    end
    turnTest("walk", "E", "N")           -- 90 degrees the other way
    turnTest("run", "E", "N")
end

-- press the aim button and check that the game aims; press again (up to three more times) when it does not, and log it
local function aimOn(tag)
    Pz.mouseButton(3, true)
    for attempt = 1, 4 do
        Pz.wait(15)
        if Pz.call(p, "isAiming") then
            if attempt > 1 then Pz.log({ ev = "aim_retry_ok", tag = tag, attempt = attempt }) end
            return true
        end
        Pz.log({ ev = "aim_not_on", tag = tag, attempt = attempt })
        Pz.mouseButton(3, false)
        Pz.wait(5)
        Pz.mouseButton(3, true)
    end
    return false
end

-- ---------------------------------------------------------------- aiming: the pointer steps through directions while the aim button is held
local function aimSeq(tag, keys, list, hold)
    begin(tag, { keys = table.concat(keys, "+") })
    setPointer(WORLD_DEG[list[1]], list[1])
    Pz.wait(10)
    aimOn(tag)
    M.hold(keys, true)
    for i, name in ipairs(list) do
        if i > 1 then setPointer(WORLD_DEG[name], name) end
        Pz.wait(hold)
    end
    M.release(keys)
    Pz.mouseButton(3, false)
    finish(tag)
end

local SEQ = { "E", "W", "S", "N", "NW", "SE", "NE", "SW" }      -- steps of 180, 90, 180, 45, 180, 90, 180 degrees

-- a pass there with keys A over the first half of the list and back with keys B over the second half (the player ends where it began)
local function aimSeqMoving(tag, gait, dirA, dirB, hold)
    local keysA, keysB = keysOf(gait, dirA), keysOf(gait, dirB)
    begin(tag, { keys = table.concat(keysA, "+") .. "/" .. table.concat(keysB, "+") })
    setPointer(WORLD_DEG[SEQ[1]], SEQ[1])
    Pz.wait(10)
    aimOn(tag)
    M.hold(keysA, true)
    for i, name in ipairs(SEQ) do
        if i == 5 then
            M.release(keysA)
            M.hold(keysB, true)
            Pz.log({ ev = "keys_back", tag = tag })
        end
        if i > 1 then setPointer(WORLD_DEG[name], name) end
        Pz.wait(hold)
    end
    M.release(keysB)
    Pz.mouseButton(3, false)
    finish(tag)
end

if want("aimseq") then
    aimSeq("aimseq_stand", {}, SEQ, 110)
    aimSeqMoving("aimseq_walk", "walk", "NE", "SW", 70)
    aimSeqMoving("aimseq_run", "run", "NE", "SW", 60)
end

-- ---------------------------------------------------------------- the pointer moves round the player
local function circleTest(tag, keysA, keysB, omega, direction, revolutions, start)
    begin(tag, { omega = omega, dir = direction, revs = revolutions, keys = table.concat(keysA, "+") })
    setPointer(start, "start")
    Pz.wait(10)
    aimOn(tag)
    M.hold(keysA, true)
    Pz.wait(60)
    local n0 = Pz.n()
    Pz.log({ ev = "circle_start", tag = tag })
    while (Pz.n() - n0) * omega < revolutions * 360 do
        setPointer(start + direction * omega * (Pz.n() - n0), "c")
    end
    Pz.log({ ev = "circle_end", tag = tag })
    Pz.wait(80)
    M.release(keysA)
    Pz.mouseButton(3, false)
    finish(tag)
end

if want("circle") then
    circleTest("circ_stand_slow_cw", {}, nil, 1.5, 1, 1, 0)
    circleTest("circ_stand_slow_ccw", {}, nil, 1.5, -1, 1, 0)
    circleTest("circ_stand_fast_cw", {}, nil, 3.0, 1, 2, 0)
    circleTest("circ_walk_slow_cw", { "d" }, nil, 1.5, 1, 1, 0)
    circleTest("circ_walk_slow_ccw", { "a" }, nil, 1.5, -1, 1, 0)
end

-- ---------------------------------------------------------------- the aim button released
local function releaseTest(tag, keys, pointer)
    -- the pointer starts east of the player: a press with the pointer over the left side of the screen does not aim (the game's windows are there)
    begin(tag, { keys = table.concat(keys, "+"), pointer = pointer })
    setPointer(WORLD_DEG.E, "E")
    Pz.wait(10)
    aimOn(tag)
    M.hold(keys, true)
    Pz.wait(60)
    setPointer(WORLD_DEG[pointer], pointer)
    Pz.wait(100)
    Pz.log({ ev = "switch", tag = tag })
    Pz.mouseButton(3, false)
    Pz.wait(150)
    M.release(keys)
    finish(tag)
end

-- the button released while the twist is still large: the pointer swung to `pointer` and the button let go `after` updates later
local function releaseEarlyTest(tag, keys, pointer, after)
    begin(tag, { keys = table.concat(keys, "+"), pointer = pointer, after = after })
    setPointer(WORLD_DEG.E, "E")
    Pz.wait(10)
    aimOn(tag)
    M.hold(keys, true)
    Pz.wait(60)
    setPointer(WORLD_DEG[pointer], pointer)
    Pz.wait(after)
    Pz.log({ ev = "switch", tag = tag })
    Pz.mouseButton(3, false)
    Pz.wait(120)
    M.release(keys)
    finish(tag)
end

if want("release") then
    releaseTest("rel_stand_W", {}, "W")
    releaseTest("rel_stand_S", {}, "S")
    releaseTest("rel_walk_S", { "d" }, "S")
    releaseTest("rel_walk_W", { "d" }, "W")
    releaseTest("rel_run_W", { "shift", "d" }, "W")
    releaseEarlyTest("relearly_stand_W_14", {}, "W", 14)
    releaseEarlyTest("relearly_stand_W_30", {}, "W", 30)
    releaseEarlyTest("relearly_stand_S_14", {}, "S", 14)
    releaseEarlyTest("relearly_walk_W_14", { "d" }, "W", 14)
end

if not Pz.suite then Pz.done() end
