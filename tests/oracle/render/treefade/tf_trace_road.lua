-- Tree fade along a road (render.tree.flicker.001): the player is put on a path along the road east of the spawn house, a quarter of a square
-- each frame, and at every rendered frame the numbers of the natural trees near the path (fade, crown, flag), the player's place, the frame
-- multiplier and the number of rooms near are written as one `tf` line, so the picture of each tree per frame can be compared with ours.
-- Needs -debug (the Lua reflection helpers):
--   python3 tools/oracle/client_motion.py --accept-tos --debug --label tfroad --script tests/oracle/render/treefade/tf_trace_road.lua
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()

local cache = {}
local function field(obj, name)
	local key = tostring(obj:getClass()) .. "/" .. name
	if cache[key] == nil then
		cache[key] = false
		for i = 0, getNumClassFields(obj) - 1 do
			local f = getClassField(obj, i)
			if tostring(f):find("%." .. name .. "$") then cache[key] = f break end
		end
	end
	if not cache[key] then return nil end
	return getClassFieldVal(obj, cache[key])
end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return nil end

local PATH_Y, X0, X1, STEP = 9377.5, 10680.5, 10718.5, 0.25
local WATCH_X, WATCH_Y = 22, 30        -- natural trees within this many squares of the path
local watched = {}
local logging, tag, rf = false, "-", 0
local function snap()
	local rows = {}
	for _, w in ipairs(watched) do
		local sq = getCell():getGridSquare(w.x, w.y, 0)
		local t = sq and try(function() return sq:getTree() end)
		if t then rows[#rows + 1] = { w.name, field(t, "fadeAlpha"), field(t, "cutawayAlpha"), field(t, "renderFlag") and 1 or 0 }
		else rows[#rows + 1] = { w.name, -1, -1, -1 } end
	end
	local gt = getGameTime()
	return { kind = "tf", tag = tag, rf = rf, tf = gt:getThirtyFPSMultiplier(), px = p:getX(), py = p:getY(), pz = p:getZ(),
		aim = p:isAiming() and 1 or 0, rooms = field(p, "numNearbyBuildingsRooms"),
		inroom = p:getCurrentSquare() and p:getCurrentSquare():getRoom() and 1 or 0, rows = rows }
end
Events.OnPostRender.Add(function()
	rf = rf + 1
	if logging and p then Pz.log(snap()) end
end)

Pz.tpHold(X0, PATH_Y, 0, 60) Pz.wait(60)
for x = math.floor(X0) - WATCH_X, math.floor(X1) + WATCH_X do
	for y = math.floor(PATH_Y) - WATCH_Y, math.floor(PATH_Y) + WATCH_Y do
		local sq = getCell():getGridSquare(x, y, 0)
		local t = sq and try(function() return sq:getTree() end)
		if t then
			local sprite = try(function() return t:getSprite():getName() end) or "?"
			watched[#watched + 1] = { name = string.format("t_%d_%d", x, y), x = x, y = y, sprite = sprite }
		end
	end
end
Pz.log({ ev = "natural_trees", n = #watched, list = watched })
logging, tag = true, "road_east"
Pz.wait(120)
for x = X0, X1, STEP do Pz.tpHold(x, PATH_Y, 0, 1) end
Pz.wait(120)
tag = "road_west"
for x = X1, X0, -STEP do Pz.tpHold(x, PATH_Y, 0, 1) end
Pz.wait(120)
logging = false
Pz.done()
