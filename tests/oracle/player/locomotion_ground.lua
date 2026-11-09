-- Ground wetness, sand and indoors against the base speed (spec/sim/player-locomotion.md PL-W): outdoors on natural ground the wet-ground value lowers the base
-- speed by a quarter of itself; sand lowers it by 0.05; a road or an indoor floor is not affected. Sets the wet-ground value through its admin override.
-- Run: python3 tools/oracle/client_motion.py --accept-tos --label player-ground --script tests/oracle/player/locomotion_ground.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local cell = getCell()
local EAST = { "s", "d" }

local function wet(v)
	local pf = IsoPuddles.getInstance():getPuddlesFloat(1)
	if v == nil then pf:setEnableAdmin(false) return end
	pf:setEnableAdmin(true)
	pf:setAdminValue(v)
	pf:setFinalValue(v)
end

local function standOn(x, y)
	Pz.tpHold(x, y, 0, 60, 6)
	Pz.wait(60)
	M.quiet(false)
	p:getStats():set(CharacterStat.ENDURANCE, 1.0)
	Pz.tpHold(x, y, 0, 20, 6)
	Pz.wait(10)
end

local function reading(tag)
	local sq = p:getCurrentSquare()
	Pz.log({ ev = "ground", tag = tag, base = p:calculateBaseSpeed(), walk = Pz.call(p, "getVariableFloat", "WalkSpeed", -99), run = Pz.call(p, "getVariableFloat", "RunSpeed", -99),
		outside = p:isOutside(), natural = sq and Pz.call(sq, "hasNaturalFloor"), sand = sq and Pz.call(sq, "hasSand"), wet = IsoPuddles.getInstance():getWetGroundFinalValue(),
		floor = sq and Pz.call(Pz.call(Pz.call(sq, "getFloor"), "getSprite"), "getName") })
end

-- natural ground: the one natural square of the east arm of the field (10634, 9278: blends_natural_01 floor, outdoors) at wetness 0, 0.25, 0.5, 1; the field itself is a
-- street floor (not natural: the wetness must not matter there)
local NAT = { 10634.5, 9278.5 }
for _, v in ipairs({ 0, 0.25, 0.5, 1 }) do
	wet(v)
	standOn(NAT[1], NAT[2])
	reading("natural_wet" .. v)
end
for _, v in ipairs({ 0, 1 }) do
	wet(v)
	standOn(C.x, C.y)
	reading("street_field_wet" .. v)
	M.run("field_walk_wet" .. v, EAST, 8, 900, p:getX(), p:getY())
	standOn(C.x, C.y)
	M.run("field_run_wet" .. v, { "shift", "s", "d" }, 8, 900, p:getX(), p:getY())
end
-- indoors (the room of terrain2.lua) and on a street square, wetness 1
wet(1)
standOn(10722.5, 10271.5)
reading("indoor_wet1")
local street
for x = math.floor(C.x) - 40, math.floor(C.x) + 40 do
	for y = math.floor(C.y) - 40, math.floor(C.y) + 40 do
		local sq = cell:getGridSquare(x, y, 0)
		if sq and not street and sq:isFree(false) and sq:isOutside() and not sq:hasNaturalFloor() then street = { x, y } end
	end
end
if street then standOn(street[1] + 0.5, street[2] + 0.5) reading("street_wet1") else Pz.log({ ev = "no_street" }) end
local sand
for x = math.floor(C.x) - 60, math.floor(C.x) + 60 do
	for y = math.floor(C.y) - 60, math.floor(C.y) + 60 do
		local sq = cell:getGridSquare(x, y, 0)
		if sq and not sand and sq:hasSand() and sq:isFree(false) then sand = { x, y } end
	end
end
wet(0)
if sand then standOn(sand[1] + 0.5, sand[2] + 0.5) reading("sand") else Pz.log({ ev = "no_sand" }) end
wet(nil)
if not Pz.suite then Pz.done() end
