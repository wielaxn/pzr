-- Roof floors probe, second round: rooms near the solo spawn whose roof floors have sprites of every kind of the rule (spec/render/cutaway.md C31): the
-- roof groups 1 to 5 and 7 and the invisible floor, two or three kinds in one room. The reference model (tests/oracle/render/roof_floor_model.py) predicts
-- the squares and sprites; the listing before and after the player's visit is compared with it by roof_floor_report.py. Stock client, solo world.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
Pz.call(p, "setGodMod", true)               -- a fall from the roof level does not end the run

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

local LEVELS_ABOVE = 3           -- the levels from the player's level up to this many above are listed (the rule may put a floor higher up)
local function snap(tag, r)
    local cell = getCell()
    for z = r[5], r[5] + LEVELS_ABOVE do
        for y = r[2], r[4] do
            for x = r[1], r[3] do
                local sq = cell:getGridSquare(x, y, z)
                if sq then Pz.log({ ev = "sq", tag = tag, x = x, y = y, z = z, objs = names(sq), solid = Pz.call(sq, "TreatAsSolidFloor") }) end
            end
        end
    end
end

local PLACES = {
    { name = "medical", x = 10862.5, y = 10040.5, z = 1, rect = { 10861, 10039, 10867, 10045, 1 } },
    { name = "empty", x = 10772.5, y = 9806.5, z = 1, rect = { 10771, 9805, 10777, 9813, 1 } },
    { name = "storageunit", x = 10697.5, y = 10132.5, z = 1, rect = { 10696, 10131, 10702, 10138, 1 } },
    { name = "livingroom", x = 10676.5, y = 9876.5, z = 1, rect = { 10675, 9871, 10683, 9879, 1 } },
    { name = "motelroom", x = 10752.5, y = 10572.5, z = 2, rect = { 10746, 10571, 10755, 10577, 2 } },
    { name = "garage", x = 10752.5, y = 10588.5, z = 2, rect = { 10746, 10587, 10755, 10597, 2 } },
    { name = "catwalk", x = 11611.5, y = 9788.5, z = 3, rect = { 11597, 9787, 11615, 9839, 3 } },
    { name = "officechurch", x = 10769.5, y = 10168.5, z = 2, rect = { 10768, 10160, 10774, 10170, 2 } },
    { name = "restaurantdining", x = 10619.5, y = 10036.5, z = 1, rect = { 10613, 10035, 10633, 10061, 1 } },
}

for _, pl in ipairs(PLACES) do
    Pz.tpHold(pl.x, pl.y, pl.z - 1, 60, 0)            -- the room's level first, so that the area loads
    Pz.wait(90)
    snap(pl.name .. "_before", pl.rect)
    local below = getCell():getGridSquare(math.floor(pl.x), math.floor(pl.y), pl.z - 1)
    local room = below and Pz.call(below, "getRoom")
    local def = room and Pz.call(room, "getRoomDef")
    Pz.log({ ev = "room_before", tag = pl.name, fixed = def and Pz.call(def, "isRoofFixed") })
    Pz.tpHold(pl.x, pl.y, pl.z, 90, 0)
    Pz.log({ ev = "arrived", tag = pl.name, z = p:getZ() })
    Pz.wait(45)
    snap(pl.name .. "_after", pl.rect)
    Pz.log({ ev = "room_after", tag = pl.name, fixed = def and Pz.call(def, "isRoofFixed"), pz = p:getZ() })
end
if not Pz.suite then Pz.done() end
