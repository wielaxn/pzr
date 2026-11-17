-- STAIRS-TOP capture in the stock client (solo world, quiet): the basement stairs of the house south of the town square (the stairs run west along
-- row 9378 on level -1, foot at x 10697, top at x 10695, the exit square (10694, 9378) is on level 0), walked up and down at walk and run, per update;
-- plus the square facts around the top. The basement of this house exists in every world seed (spec map-extras B6).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label stairstop --script tests/oracle/traversal/stairs_top_client.lua
-- Output: the `row` lines of tests/oracle/motion/lib.lua's recorder under the tags stt_*, `sq` lines (the character's own square per update) and `ev` lines.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local cell = getCell()

local ROW = 9378
local function heal()
    p:getBodyDamage():RestoreToFullHealth()
    p:getStats():set(CharacterStat.ENDURANCE, 1.0)
end

local function squareFacts(x, y, z)
    local sq = cell:getGridSquare(x, y, z)
    if not sq then return { ev = "sqfacts", x = x, y = y, z = z, exists = false } end
    local objs = {}
    local list = sq:getObjects()
    for i = 0, list:size() - 1 do
        local o = list:get(i)
        local spr = o:getSprite()
        objs[#objs + 1] = (spr and spr:getName() or "?")
    end
    local facts = { ev = "sqfacts", x = x, y = y, z = z, exists = true, objs = objs,
        stairs = Pz.call(sq, "HasStairs"), free = Pz.call(sq, "isFree", false), solid = Pz.call(sq, "isSolid"),
        solidFloor = Pz.call(sq, "TreatAsSolidFloor"), hasFloor = Pz.call(sq, "hasFloor"), room = sq:getRoom() ~= nil,
        outside = Pz.call(sq, "isOutside") }
    local nW, nE, nN, nS = cell:getGridSquare(x - 1, y, z), cell:getGridSquare(x + 1, y, z), cell:getGridSquare(x, y - 1, z), cell:getGridSquare(x, y + 1, z)
    facts.blockedW = nW and Pz.call(sq, "isBlockedTo", nW) or "nosq"
    facts.blockedE = nE and Pz.call(sq, "isBlockedTo", nE) or "nosq"
    facts.blockedN = nN and Pz.call(sq, "isBlockedTo", nN) or "nosq"
    facts.blockedS = nS and Pz.call(sq, "isBlockedTo", nS) or "nosq"
    return facts
end

local logging = false
Pz.spawn(function()
    while true do
        if logging then
            local sq = p:getCurrentSquare()
            Pz.log({ ev = "sq", x = p:getX(), y = p:getY(), z = p:getZ(), sx = sq and sq:getX() or nil, sy = sq and sq:getY() or nil,
                sz = sq and sq:getZ() or nil, stairs = sq and Pz.call(sq, "HasStairs") or nil, lz = Pz.call(p, "getLastZ"),
                coll = Pz.call(p, "isCollidedWithVehicle") })
        end
        coroutine.yield()
    end
end)

local function placeAt(x, y, z)
    Pz.tpHold(x, ROW + 2.5, 0, 90, 3)       -- load the chunks on the ground level first
    Pz.tpHold(x, y, z, 45, 0)
    Pz.wait(60)
    heal()
end

-- one walk: hold the keys until the character stopped (or the cap), record every update under the tag
local function walk(tag, keys, cap)
    local x0, y0 = p:getX(), p:getY()
    Pz.rec(tag)
    Pz.wait(20)
    logging = true
    Pz.log({ ev = "press", tag = tag, keys = keys, x = p:getX(), y = p:getY(), z = p:getZ() })
    M.hold(keys, true)
    local n0, still = Pz.n(), 0
    local lx, ly = p:getX(), p:getY()
    while Pz.n() - n0 < cap and not p:isDead() do
        Pz.wait(1)
        local x, y = p:getX(), p:getY()
        if math.abs(x - lx) + math.abs(y - ly) < 0.0005 then still = still + 1 else still = 0 end
        lx, ly = x, y
        if still >= 90 then break end
    end
    Pz.log({ ev = "release", tag = tag, x = p:getX(), y = p:getY(), z = p:getZ() })
    M.release(keys)
    logging = false
    Pz.wait(30)
    Pz.rec(nil)
end

-- the squares of the stairs row and the exit, on both levels
placeAt(10697.5, ROW + 0.5, -1)
for z = -1, 0 do
    for x = 10693, 10699 do
        for y = ROW - 1, ROW + 1 do Pz.log(squareFacts(x, y, z)) end
    end
end

local WEST = { "w", "a" }
local EAST = { "s", "d" }
local GAITS = { { "walk", {} }, { "run", { "shift" } } }
local function keysFor(g, dir)
    local keys = {}
    for _, k in ipairs(g[2]) do keys[#keys + 1] = k end
    for _, k in ipairs(dir) do keys[#keys + 1] = k end
    return keys
end

for _, g in ipairs(GAITS) do
    placeAt(10698.4, ROW + 0.5, -1)
    walk("stt_up_" .. g[1], keysFor(g, WEST), 500)
end
-- down: from the exit square on level 0, east along the row
for _, g in ipairs(GAITS) do
    placeAt(10694.6, ROW + 0.5, 0)
    walk("stt_down_" .. g[1], keysFor(g, EAST), 500)
end
Pz.done()
