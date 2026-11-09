-- Client probe of the light state of the squares in the stock game (spec/render/lighting-grid.md, lighting-sky.md, vision-darkening.md).
-- Run in the solo world of the motion oracle (its own scratch profile, silent):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label lgprobe \
--       --script tests/oracle/render/lighting/light_probe.lua --seconds 1500
-- Rows (kind "lg"): sec = section name. Only the public Lua API of the game is called.
local L = Pz.lib("lib.lua")
local OPEN = { x = 10628.5, y = 9278.5 }          -- the open field north of town (tests/oracle/motion/lib.lua CENTRE)
local HOUSE = { x = 10697.5, y = 9383.5 }         -- inside house_a (the place of r_indoor_full)

local function num(f, ...)
	local ok, v = pcall(f, ...)
	if ok and type(v) == "number" then return v end
	return nil
end

local function col(c)
	if not c then return nil end
	return { c:getR(), c:getG(), c:getB() }
end

local function squareRow(sq)
	local r = { x = sq:getX(), y = sq:getY(), z = sq:getZ() }
	r.cs = sq:isCanSee(0) and 1 or 0
	r.cl = sq:isCouldSee(0) and 1 or 0
	r.sn = sq:getSeen(0) and 1 or 0
	r.out = sq:isOutside() and 1 or 0
	r.rm = sq:getRoom() ~= nil and 1 or 0
	local ok, li = pcall(function() return sq:getLightInfo(0) end)
	if ok and li then r.li = col(li) end
	r.dm = num(function() return sq:getDarkMulti(0) end)
	r.tdm = num(function() return sq:getTargetDarkMulti(0) end)
	r.ll = num(function() return sq:getLightLevel(0) end)
	local v = {}
	for i = 0, 7 do v[#v + 1] = num(function() return sq:getVertLight(i, 0) end) end
	r.v = v
	return r
end

local function dumpBox(tag, cx, cy, r, z)
	local c = getCell()
	for dy = -r, r do
		for dx = -r, r do
			local sq = c:getGridSquare(math.floor(cx) + dx, math.floor(cy) + dy, z or 0)
			if sq then
				local row = squareRow(sq)
				row.kind = "lg" row.sec = tag
				Pz.log(row)
			end
		end
	end
end

local function climate()
	local cm = getClimateManager()
	local t = { kind = "lg", sec = "climate" }
	local function f(name) t[name] = num(function() return cm:getClimateFloat(ClimateManager["FLOAT_" .. name]):getFinalValue() end) end
	for _, n in ipairs({ "AMBIENT", "NIGHT_STRENGTH", "DAYLIGHT_STRENGTH", "GLOBAL_LIGHT_INTENSITY", "DESATURATION", "CLOUD_INTENSITY", "FOG_INTENSITY", "PRECIPITATION_INTENSITY", "TEMPERATURE", "WIND_INTENSITY" }) do f(n) end
	local ok, ex = pcall(function() return cm:getGlobalLight():getExterior() end)
	if ok and ex then t.ext = tostring(ex) end
	local ok2, it = pcall(function() return cm:getGlobalLight():getInterior() end)
	if ok2 and it then t.int = tostring(it) end
	local gt = getGameTime()
	t.tod = num(function() return gt:getTimeOfDay() end)
	t.night = num(function() return gt:getNight() end)
	t.sky = num(function() return gt:getSkyLightLevel(0) end)
	t.moon = num(function() return getClimateMoon():getMoonFloat() end)
	t.month = num(function() return gt:getMonth() end)
	t.day = num(function() return gt:getDay() end)
	Pz.log(t)
end

local function face(dir)
	local p = Pz.player()
	pcall(function() p:setDir(dir) end)
end

L.quiet(true)
Pz.log({ ev = "start" })

-- 1: the open field, the player facing east: every square within 9, after the state settled
Pz.tpHold(OPEN.x, OPEN.y, 0, 60)
Pz.wait(300)
Pz.time(12)
Pz.wait(300)
face(IsoDirections.E)
Pz.wait(240)
climate()
dumpBox("open_E", OPEN.x, OPEN.y, 9)

-- 2: the cone dark multiplier over time: turn to the west and sample the squares every 3 updates
local watch = { { 3, 0 }, { 8, 0 }, { -3, 0 }, { -8, 0 }, { 0, 6 }, { 5, 5 }, { -5, 5 } }
face(IsoDirections.W)
for i = 0, 150 do
	if i % 3 == 0 then
		for _, w in ipairs(watch) do
			local sq = getCell():getGridSquare(math.floor(OPEN.x) + w[1], math.floor(OPEN.y) + w[2], 0)
			if sq then
				local row = squareRow(sq)
				row.kind = "lg" row.sec = "turn" row.t = i
				row.v = nil
				Pz.log(row)
			end
		end
	end
	Pz.wait(1)
end

-- 3: the hour of the day in the solo world: set the hour, let the climate follow, log the numbers and the ground light of one open square
local hours = { 0, 2, 4, 5, 5.5, 6, 6.5, 7, 9, 12, 16, 18, 19, 20, 21, 22, 23 }
for _, h in ipairs(hours) do
	Pz.time(h)
	for k = 1, 8 do
		Pz.wait(75)
		climate()
		local sq = getCell():getGridSquare(math.floor(OPEN.x) + 2, math.floor(OPEN.y), 0)
		local row = squareRow(sq)
		row.kind = "lg" row.sec = "hourground" row.h = h row.k = k
		Pz.log(row)
	end
end

-- 4: a house: the squares round the player inside, facing south
Pz.time(12)
Pz.wait(200)
Pz.tpHold(HOUSE.x, HOUSE.y, 0, 60)
face(IsoDirections.S)
Pz.wait(400)
climate()
dumpBox("house_S", HOUSE.x, HOUSE.y, 9)
Pz.log({ ev = "done" })
Pz.done()
