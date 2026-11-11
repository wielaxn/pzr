-- Roof floors probe: which squares get a floor when the player stands at a roof level above a room, and when. Stock client, solo world.
-- Places (all on the stock map near the solo spawn):
--   warehouse  the roof structure at level 3 over the 3-storey warehouse (10609, 9305): the roof pieces over the room (10614, 9306, 3 by 4) at level 2
--   shed       the pitched roof at level 1 over the shed (10703, 9408): two rooms below (10703, 9408, 2 by 4) and (10705, 9408, 6 by 4)
--   tilted     a pitched roof at level 2 (10649 to 10656, 9390 to 9391) of the house at (10650, 9391), roof tiles with a roof group other than none
-- Every square of the rectangles is listed (objects, room, floor flags) before the player comes and after each visit ("sq" events), and the player's
-- level over the 120 updates after each arrival ("pz" events: the player falls when the square has no floor). The checker is the analysis in the spec
-- (spec/render/cutaway.md C31).
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()

local function names(sq)
    local out = {}
    if not sq then return out end
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local spr = Pz.call(o, "getSprite")
        out[#out + 1] = spr and Pz.call(spr, "getName") or "?"
    end
    return out
end

local function roomInfo(sq)
    if not sq then return nil end
    local room = Pz.call(sq, "getRoom")
    if not room then return nil end
    local def = Pz.call(room, "getRoomDef")
    return { name = Pz.call(room, "getName"), fixed = def and Pz.call(def, "isRoofFixed"), x = def and Pz.call(def, "getX"), y = def and Pz.call(def, "getY"),
             w = def and Pz.call(def, "getW"), h = def and Pz.call(def, "getH"), z = def and Pz.call(def, "getZ") }
end

local function snap(tag, x0, y0, x1, y1, z)
    local cell = getCell()
    for y = y0, y1 do
        for x = x0, x1 do
            local sq = cell:getGridSquare(x, y, z)
            Pz.log({ ev = "sq", tag = tag, x = x, y = y, z = z, ex = sq ~= nil, objs = names(sq), solid = sq and Pz.call(sq, "TreatAsSolidFloor") or false,
                     room = roomInfo(sq) })
        end
    end
end

local PLACES = {
    warehouse = { x = 10614.5, y = 9307.5, z = 3, rect = { 10612, 9304, 10618, 9312, 3 }, below = { 10612, 9304, 10618, 9312, 2 } },
    shed_b = { x = 10706.5, y = 9409.5, z = 1, rect = { 10701, 9406, 10712, 9413, 1 }, below = { 10701, 9406, 10712, 9413, 0 } },
    shed_a = { x = 10703.5, y = 9409.5, z = 1, rect = { 10701, 9406, 10712, 9413, 1 }, below = { 10701, 9406, 10712, 9413, 0 } },
    tilted = { x = 10650.5, y = 9391.5, z = 2, rect = { 10647, 9388, 10659, 9394, 2 }, below = { 10647, 9388, 10659, 9394, 1 } },
}
local function snapPlace(tag, pl)
    snap(tag .. "_roof", pl.rect[1], pl.rect[2], pl.rect[3], pl.rect[4], pl.rect[5])
    snap(tag .. "_below", pl.below[1], pl.below[2], pl.below[3], pl.below[4], pl.below[5])
end

local function visit(name, hold, after)
    local pl = PLACES[name]
    Pz.tpHold(pl.x, pl.y, 0, 60, 0)                -- the ground first, so that the area loads
    Pz.wait(60)
    Pz.log({ ev = "visit", tag = name, phase = "before", z = p:getZ() })
    snapPlace(name .. "_before", pl)
    Pz.rec(name)
    Pz.tpHold(pl.x, pl.y, pl.z, hold, 0)
    Pz.log({ ev = "arrived", tag = name, z = p:getZ() })
    for i = 1, after do
        if i % 20 == 0 then Pz.log({ ev = "pz", tag = name, i = i, x = p:getX(), y = p:getY(), z = p:getZ(), st = Pz.call(p, "getCurrentStateName") }) end
        Pz.wait(1)
    end
    snapPlace(name .. "_after", pl)
    Pz.rec(nil)
end

Pz.tpHold(10614.5, 9307.5, 0, 90, 0)
Pz.wait(120)
visit("warehouse", 90, 240)
visit("shed_b", 90, 240)
visit("shed_a", 90, 240)
visit("tilted", 90, 240)
visit("warehouse", 90, 120)                         -- a second visit
if not Pz.suite then Pz.done() end
