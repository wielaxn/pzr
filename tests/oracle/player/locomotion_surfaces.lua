-- Walking and running speed on different floor tilesets (spec/sim/player-locomotion.md PL-S): finds, in the loaded map around the field, the longest
-- east-west run of free squares for each floor tileset (street, grass, concrete, interior floors, ...) and walks and runs along it.
-- Run: python3 tools/oracle/client_motion.py --accept-tos --label player-surfaces --script tests/oracle/player/locomotion_surfaces.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local SETTLE = 60
local EAST = { "s", "d" }
local cell = getCell()
local MIN_RUN, MAX_SETS = 14, (Pz.quick and 6 or 14)

local function joined(...)
	local out = {}
	for _, list in ipairs({ ... }) do for _, k in ipairs(list) do out[#out + 1] = k end end
	return out
end

local function tileset(name)
	return name and (name:gsub("_%d+$", "")) or nil
end

local function floorOf(sq)
	local f = Pz.call(sq, "getFloor")
	local sp = f and Pz.call(f, "getSprite")
	return sp and Pz.call(sp, "getName")
end

local best = {}
local R = 48
for y = math.floor(C.y) - R, math.floor(C.y) + R do
	local run, set, startX = 0, nil, nil
	for x = math.floor(C.x) - R, math.floor(C.x) + R do
		local sq = cell:getGridSquare(x, y, 0)
		local nxt = cell:getGridSquare(x + 1, y, 0)
		local ts = sq and tileset(floorOf(sq))
		local good = sq and nxt and ts and sq:isFree(false) and not sq:isBlockedTo(nxt) and not sq:HasStairs() and not Pz.call(sq, "hasBush") and not Pz.call(sq, "HasTree")
		if good and (set == nil or ts == set) then
			if set == nil then set, startX, run = ts, x, 0 end
			run = run + 1
		else
			if set and run >= MIN_RUN and (not best[set] or run > best[set].len) then best[set] = { x = startX, y = y, len = run } end
			if good then set, startX, run = ts, x, 1 else set, startX, run = nil, nil, 0 end
		end
	end
	if set and run >= MIN_RUN and (not best[set] or run > best[set].len) then best[set] = { x = startX, y = y, len = run } end
end

local order = {}
for set in pairs(best) do order[#order + 1] = set end
table.sort(order, function(a, b)
	local pa = (a:find("natural") or a:find("street") or a:find("interior")) and 0 or 1
	local pb = (b:find("natural") or b:find("street") or b:find("interior")) and 0 or 1
	if pa ~= pb then return pa < pb end
	return a < b
end)
local n = 0
for _, set in ipairs(order) do
	local b = best[set]
	if n >= MAX_SETS then break end
	n = n + 1
	local outdoors = cell:getGridSquare(b.x, b.y, 0):isOutside()
	Pz.log({ ev = "surface_run", set = set, x = b.x, y = b.y, len = b.len, outside = outdoors })
	local wets = { 0 }
	if set:find("blends_natural") then wets = { 0, 1 } end          -- natural ground is also walked with the wet-ground value at 1
	for _, wetv in ipairs(wets) do
	local pf = IsoPuddles.getInstance():getPuddlesFloat(1)
	pf:setEnableAdmin(true) pf:setAdminValue(wetv) pf:setFinalValue(wetv)
	for _, gait in ipairs({ "walk", "run" }) do
		Pz.tpHold(b.x + 0.5, b.y + 0.5, 0, 60, 6)
		Pz.wait(SETTLE)
		M.quiet(false)
		Pz.tpHold(b.x + 0.5, b.y + 0.5, 0, 20, 6)
		Pz.wait(8)
		local keys = (gait == "walk") and EAST or joined({ "shift" }, EAST)
		M.run("surf_" .. set .. "_" .. gait .. (wetv > 0 and "_wet" or ""), keys, math.min(b.len - 3, 11), 900, p:getX(), p:getY())
	end
	end
	IsoPuddles.getInstance():getPuddlesFloat(1):setEnableAdmin(false)
end
if not Pz.suite then Pz.done() end
