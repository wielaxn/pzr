-- Traversal captures in the stock client (solo world, quiet): stairs with a run-up, a ladder climbed from the ground to a roof square, and three falls.
-- Spec: spec/sim/player-traversal.md (TV rules). Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label trv --script tests/oracle/traversal/traversal_client.lua
-- (holds .local/client.lock, silenced, scratch profile; never use another start). Output rows are the `row` lines of tests/oracle/motion/lib.lua's recorder
-- (position, height, state names, flags per update) plus the `ev` lines written here. Checker: tests/oracle/traversal/check_paths.py --client RUN.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local cell = getCell()
local C = M.CENTRE

local function heal()
    p:getBodyDamage():RestoreToFullHealth()
    p:getStats():set(CharacterStat.ENDURANCE, 1.0)
end
local function stateName() return Pz.call(p, "getCurrentStateName") end
local function settle(cap)
    local n0 = Pz.n()
    while Pz.n() - n0 < (cap or 900) do
        if stateName() == "IdleState" and not p:isOnFloor() and not p:isbFalling() then return Pz.n() - n0 end
        Pz.wait(1)
    end
    return -1
end

-- ---------------------------------------------------------------- A. stairs with a run-up (stairway of client-rates O3: along y at x = 10771, bottom step y 10167, top step y 10165)
local NORTH, SOUTH = { "w", "d" }, { "s", "a" }
local GAITS = { { "walk", {} }, { "run", { "shift" } }, { "sprint", { "alt" } } }
local function gait_keys(g, dir)
    local keys = {}
    for _, k in ipairs(g[2]) do keys[#keys + 1] = k end
    for _, k in ipairs(dir) do keys[#keys + 1] = k end
    return keys
end
-- load the area first (the squares exist only once the player stands near them), then check the run-up
Pz.tpHold(10771.5, 10175.5, 0, 90, 6)
Pz.wait(60)
M.quiet(false)
local free = true
for y = 10168, 10175 do
    local sq, nx = cell:getGridSquare(10771, y, 0), cell:getGridSquare(10771, y - 1, 0)
    if not sq or not sq:isFree(false) or (nx and sq:isBlockedTo(nx)) then free = false end
    Pz.log({ ev = "stairs_runup_square", y = y, exists = sq ~= nil, free = sq and sq:isFree(false) })
end
if free then
    for _, g in ipairs(GAITS) do
        for rep = 1, 2 do
            Pz.tpHold(10771.5, 10175.5, 0, 30, 6); Pz.wait(60); heal()
            M.run("trv_stairs_up_" .. g[1] .. "_" .. rep, gait_keys(g, NORTH), 13, 900, 10771.5, 10175.5)
        end
    end
else
    Pz.log({ ev = "stairs_runup_blocked" })
end
-- down: from two squares behind the top step on the upper floor
for _, g in ipairs(GAITS) do
    Pz.tpHold(10771.5, 10163.5, 1, 60, 3); Pz.wait(60); heal()
    M.run("trv_stairs_down_" .. g[1], gait_keys(g, SOUTH), 8, 900, 10771.5, 10163.5)
end

-- ---------------------------------------------------------------- B. a ladder from the ground to a roof square (placed here; the stock's own ladder tiles carpentry_02_84 to 87)
local LX, LY = math.floor(C.x), math.floor(C.y) + 6
Pz.tpHold(LX + 0.5, LY + 0.5, 0, 60, 4)
Pz.wait(30)
local sq0 = cell:getGridSquare(LX, LY, 0)
local ok, err = pcall(function()
    local obj = IsoObject.new(sq0, "carpentry_02_85", "Ladder", false)      -- ladderN: the climber faces north
    sq0:AddSpecialObject(obj)
    local roof = cell:getGridSquare(LX, LY - 1, 1) or cell:createNewGridSquare(LX, LY - 1, 1, true)
    roof:addFloor("floors_exterior_tilesandstone_01_0")
    sq0:RecalcAllWithNeighbours(true)
    roof:RecalcAllWithNeighbours(true)
end)
Pz.log({ ev = "ladder_built", ok = ok, err = tostring(err), ladder = sq0 and sq0:getLadder() ~= nil, climbable = p:getClimbLadder(sq0) ~= nil,
    roofSolid = (cell:getGridSquare(LX, LY - 1, 1) ~= nil) and cell:getGridSquare(LX, LY - 1, 1):TreatAsSolidFloor() or false })
if ok and p:getClimbLadder(sq0) ~= nil then
    heal()
    Pz.tpHold(LX + 0.54, LY + 0.6, 0, 30, 4)
    Pz.wait(30)
    Pz.rec("trv_ladder_up")
    Pz.wait(10)
    Pz.log({ ev = "ladder_start", z = p:getZ(), x = p:getX(), y = p:getY() })
    p:climb()                                                               -- what the shipped action does after it is queued (maximum time 0)
    local n0 = Pz.n()
    while Pz.n() - n0 < 900 do
        Pz.log({ ev = "lad", z = p:getZ(), x = p:getX(), y = p:getY(), dir = Pz.call(p, "getVariableString", "ladderDirection"),
            loop = Pz.call(p, "getVariableBoolean", "climbLadderLoop"), fin = Pz.call(p, "getVariableBoolean", "climbLadderEnd"), st = stateName() })
        Pz.wait(1)
        if Pz.n() - n0 > 30 and stateName() == "IdleState" then break end
    end
    Pz.wait(60)
    Pz.rec(nil)
end

-- ---------------------------------------------------------------- C. falls from set heights (empty hands, grass): the states, the clips and where the character ends
for _, h in ipairs({ 1.0, 2.0, 3.0 }) do
    Pz.tpHold(C.x, C.y, 0, 60, 6); Pz.wait(60); M.quiet(false); heal()
    local inv = p:getInventory()
    while inv:contains("Base.Hammer") do inv:Remove("Base.Hammer") end
    local tag = string.format("trv_fall_h%.1f", h)
    Pz.rec(tag)
    Pz.wait(5)
    Pz.log({ ev = "fall_start", tag = tag, h = h, health = p:getBodyDamage():getHealth() })
    p:setZ(h); Pz.call(p, "setLastZ", h)
    local n0 = Pz.n()
    while Pz.n() - n0 < 400 and (p:getZ() > 0.001 or Pz.n() - n0 < 3) do Pz.wait(1) end
    Pz.log({ ev = "fall_landed", tag = tag, updates = Pz.n() - n0, severity = tostring(Pz.call(p, "getFallSpeedSeverity")), speed = Pz.call(p, "getImpactIsoSpeed") })
    Pz.log({ ev = "fall_settled", tag = tag, updates = settle(900), health = p:getBodyDamage():getHealth(), x = p:getX(), y = p:getY() })
    Pz.rec(nil)
end
Pz.done()
