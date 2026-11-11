-- Cone probe: the vision cone's axis against the character's body angle, per update, and the near circle and cone width against tiredness.
-- Stock client, solo world, open field by day (tests/oracle/motion/lib.lua). A sampler thread logs, at every update while it is on ("cs" events), the
-- player's exact position and, for the 19 by 19 squares around the player's square on level 0, the can-see and could-see flags as two strings of
-- '0'/'1' (row by row, y then x; 'x' = square not loaded), plus the look vector and the aim vector (Lua calls) when the game answers them.
-- Parts (set PARTS before running; nil = all):
--   turn    the body turns 90 and 180 degrees after a key change: standing, walking, running (shift), sprinting (alt)
--   aim     the aim button (right mouse) held, the pointer swung 90 and 180 degrees about the player
--   tired   fatigue held at levels from 0 to 1 (set through the stats every update): flags of the standing player after the cone has settled
-- The checker is tests/oracle/motion/cone_report.py.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local PARTS = nil
local function want(name) return PARTS == nil or PARTS[name] end

local HALF = 9
local SETTLE_START = 700        -- the cone value starts at 0 and opens by 3.3 percent of its distance per update: about 250 updates; 700 is safe
local SETTLE_FATIGUE = 500      -- after a change of the held fatigue

local DIRS = { N = { "w", "d" }, NE = { "d" }, E = { "s", "d" }, SE = { "s" }, S = { "s", "a" }, SW = { "a" }, W = { "w", "a" }, NW = { "w" } }
local MOUSE_UNIT = {            -- screen unit vectors of the eight world directions (isometric 2:1)
    NW = { 0, -1 }, NE = { 1, 0 }, SE = { 0, 1 }, SW = { -1, 0 },
    N = { 2 / math.sqrt(5), -1 / math.sqrt(5) }, E = { 2 / math.sqrt(5), 1 / math.sqrt(5) },
    S = { -2 / math.sqrt(5), 1 / math.sqrt(5) }, W = { -2 / math.sqrt(5), -1 / math.sqrt(5) },
}
local function mousePos(name, dist)
    local u = MOUSE_UNIT[name]
    return math.floor(640 + u[1] * dist + 0.5), math.floor(360 + u[2] * dist + 0.5)
end

-- ---------------------------------------------------------------- the sampler
local sampling, sampTag = false, nil
local lookV, aimV = Vector2.new(), Vector2.new()
Pz.spawn(function()
    while true do
        if sampling then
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
            local row = { ev = "cs", tag = sampTag, x = px, y = py, bx = bx, by = by, see = table.concat(see), could = table.concat(could) }
            local ok = Pz.call(p, "getLookVector", lookV)
            if ok then row.lx, row.ly = ok:getX(), ok:getY() end
            local oka = Pz.call(p, "getAimVector", aimV)
            if oka then row.ax, row.ay = oka:getX(), oka:getY() end
            Pz.log(row)
        end
        Pz.wait(1)
    end
end)

-- the fatigue is held (stat set at every update) while heldFatigue is not nil
local heldFatigue = nil
Pz.spawn(function()
    while true do
        if heldFatigue ~= nil then
            local stats = Pz.call(p, "getStats")
            if stats then Pz.call(stats, "set", CharacterStat.FATIGUE, heldFatigue) end
        end
        Pz.wait(1)
    end
end)

M.holdHour(12)
Pz.log({ ev = "setup", half = HALF, effective = Pz.call(p, "getEffectiveFatigue"), detection = Pz.call(p, "getDetectionRange") })
Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(SETTLE_START)

-- ---------------------------------------------------------------- turning
local GAITKEY = { stand = {}, walk = {}, run = { "shift" }, sprint = { "alt" } }

-- the player stands (or moves) facing `a`, then the keys change to `b`; sampled from before the first keys until 150 updates after the change
local function turnTest(gait, a, b)
    local tag = string.format("turn_%s_%s_%s", gait, a, b)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(120)
    local keysA, keysB = {}, {}
    for _, k in ipairs(GAITKEY[gait]) do keysA[#keysA + 1] = k keysB[#keysB + 1] = k end
    if gait == "stand" then keysA, keysB = {}, {} end
    for _, k in ipairs(DIRS[a]) do keysA[#keysA + 1] = k end
    for _, k in ipairs(DIRS[b]) do keysB[#keysB + 1] = k end
    Pz.rec(tag)
    sampTag = tag
    sampling = true
    Pz.log({ ev = "turn_begin", tag = tag, gait = gait, from = a, to = b })
    Pz.wait(20)
    M.hold(keysA, true)
    Pz.wait(gait == "stand" and 40 or 70)   -- the facing settles on a (a standing player takes one step first)
    Pz.log({ ev = "switch", tag = tag })
    M.release(keysA)
    if gait == "stand" then Pz.wait(80) end
    M.hold(keysB, true)
    Pz.wait(gait == "stand" and 40 or 150)
    Pz.log({ ev = "end", tag = tag })
    M.release(keysB)
    Pz.wait(30)
    sampling = false
    Pz.rec(nil)
end

if want("turn") then
    for _, gait in ipairs({ "stand", "walk", "run", "sprint" }) do
        turnTest(gait, "E", "S")        -- 90 degrees
        turnTest(gait, "E", "W")        -- 180 degrees
    end
end

-- ---------------------------------------------------------------- aiming: the pointer swings about the player while the aim button is held
local function aimTest(tag, from, to, dist)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(120)
    local fx, fy = mousePos(from, dist)
    Pz.mouse(fx, fy)
    Pz.wait(10)
    Pz.rec(tag)
    sampTag = tag
    sampling = true
    Pz.log({ ev = "aim_begin", tag = tag, from = from, to = to, dist = dist })
    Pz.mouseButton(3, true)
    Pz.wait(80)                    -- the character turns to the pointer and the cone follows
    Pz.log({ ev = "switch", tag = tag })
    local tx, ty = mousePos(to, dist)
    Pz.mouse(tx, ty)
    Pz.wait(150)
    Pz.log({ ev = "end", tag = tag })
    Pz.mouseButton(3, false)
    Pz.wait(60)
    sampling = false
    Pz.rec(nil)
end

if want("aim") then
    local core = getCore()
    Pz.call(core, "setOptionPanCameraWhileAiming", false)
    aimTest("aim_E_S", "E", "S", 330)       -- 90 degrees
    aimTest("aim_E_W", "E", "W", 330)       -- 180 degrees
    aimTest("aim_N_S", "N", "S", 330)
end

-- ---------------------------------------------------------------- tiredness
if want("tired") then
    local LEVELS = { 0.0, 0.5, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0 }
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(60)
    for _, f in ipairs(LEVELS) do
        heldFatigue = f
        local tag = string.format("fat_%.2f", f)
        Pz.wait(SETTLE_FATIGUE)
        Pz.rec(tag)
        sampTag = tag
        sampling = true
        Pz.log({ ev = "fat", tag = tag, fatigue = f, effective = Pz.call(p, "getEffectiveFatigue"), detection = Pz.call(p, "getDetectionRange") })
        Pz.wait(30)
        sampling = false
        Pz.rec(nil)
    end
    heldFatigue = nil
end

if not Pz.suite then Pz.done() end
