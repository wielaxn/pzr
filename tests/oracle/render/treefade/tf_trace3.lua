-- Tree fade, third per-frame trace (spec/render/tree-fade.md): the aim key (left control with the mouse at the middle), game speed multipliers,
-- where the player stands inside its square, and the tall trees round a house, with the object's own target alpha and the square's cut flags.
-- Needs -debug (the Lua reflection helpers):
--   python3 tools/oracle/client_motion.py --accept-tos --debug --label tf3 --script tests/oracle/render/treefade/tf_trace3.lua
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local SPR = { ord = "e_americanholly_1_2", xl = "e_redmapleJUMBOXL_1_0", xxl = "e_redmapleJUMBOXXL_1_0", jumbo = "e_redmapleJUMBO_1_1" }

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

local tracked, order = {}, {}
local watched = {}   -- natural trees of the map, by square: { name, x, y }
local logging, tag, rf = false, "-", 0
local function mk(name, kind, x, y)
	local sq = getCell():getGridSquare(x, y, 0)
	if not sq then Pz.log({ ev = "no_square", name = name, x = x, y = y }) return nil end
	local obj = IsoTree.new(sq, SPR[kind])
	sq:AddTileObject(obj)
	tracked[name] = obj
	order[#order + 1] = name
	return obj
end
local function drop(name)
	local o = tracked[name]
	if o then pcall(function() o:getSquare():RemoveTileObject(o) end) end
	tracked[name] = nil
	for i, n in ipairs(order) do if n == name then table.remove(order, i) break end end
end
local function dropAll() local l = {} for _, n in ipairs(order) do l[#l + 1] = n end for _, n in ipairs(l) do drop(n) end end

local function flagOf(sq, name) return try(function() return sq:has(IsoFlagType[name]) and 1 or 0 end) end
local function snap()
	local rows = {}
	for _, name in ipairs(order) do
		local o = tracked[name]
		local sq = o:getSquare()
		rows[#rows + 1] = { name, field(o, "fadeAlpha"), field(o, "cutawayAlpha"), field(o, "renderFlag") and 1 or 0,
			try(function() return o:getTargetAlpha(0) end), try(function() return o:getAlpha(0) end), flagOf(sq, "cutN"), flagOf(sq, "cutW") }
	end
	for _, w in ipairs(watched) do
		local sq2 = getCell():getGridSquare(w.x, w.y, 0)
		local t = sq2 and try(function() return sq2:getTree() end)
		if t then rows[#rows + 1] = { w.name, field(t, "fadeAlpha"), field(t, "cutawayAlpha"), field(t, "renderFlag") and 1 or 0, 1, 1, 0, 0 }
		else rows[#rows + 1] = { w.name, -1, -1, -1, -1, -1, 0, 0 } end
	end
	local gt = getGameTime()
	local veh = p:getVehicle()
	return { kind = "tf", tag = tag, rf = rf, tf = gt:getThirtyFPSMultiplier(), mult = gt:getMultiplier(), tm = gt:getTrueMultiplier(),
		px = p:getX(), py = p:getY(), pz = p:getZ(), aim = p:isAiming() and 1 or 0, veh = veh and 1 or 0, rooms = field(p, "numNearbyBuildingsRooms"),
		inroom = p:getCurrentSquare() and p:getCurrentSquare():getRoom() and 1 or 0, rows = rows }
end
Events.OnPostRender.Add(function()
	rf = rf + 1
	if logging and p then Pz.log(snap()) end
end)
local function on(t) tag = t logging = true Pz.log({ ev = "tag", tag = t, rf = rf }) end
local function off() logging = false end
local function at(x, y, hold) Pz.tpHold(x, y, 0, hold or 60) Pz.wait(30) end
local FX, FY = math.floor(C.x), math.floor(C.y)


local function room_info(sq)
	local r = sq and sq:getRoom()
	if not r then return nil end
	local out = { name = try(function() return r:getName() end) }
	-- the room's bounding box: the extent of the squares round the player that belong to the same room
	local x0, y0, x1, y1
	local cx, cy = sq:getX(), sq:getY()
	for dx = -20, 20 do
		for dy = -20, 20 do
			local s2 = getCell():getGridSquare(cx + dx, cy + dy, 0)
			if s2 and s2:getRoom() == r then
				x0 = x0 and math.min(x0, s2:getX()) or s2:getX() x1 = x1 and math.max(x1, s2:getX()) or s2:getX()
				y0 = y0 and math.min(y0, s2:getY()) or s2:getY() y1 = y1 and math.max(y1, s2:getY()) or s2:getY()
			end
		end
	end
	out.minx, out.maxx, out.miny, out.maxy = x0, x1, y0, y1
	return out
end

-- ---- A: a vehicle. Trees north-east (flagged only by the vehicle), south-east and north-west of the player's square; logged from before the player gets in
at(C.x, C.y, 60)
mk("ne5", "ord", FX + 5, FY - 5) mk("se5", "ord", FX + 5, FY + 5) mk("nw5", "ord", FX - 5, FY - 5) mk("xl_nw9", "xl", FX - 4, FY - 4)
Pz.wait(180)
local sq = getCell():getGridSquare(FX + 2, FY + 2, 0)
local veh = try(function() return addVehicleDebug("Base.CarNormal", IsoDirections.N, nil, sq) end)
Pz.log({ ev = "vehicle_made", ok = veh ~= nil })
if veh then
	Pz.wait(60)
	on("A_enter") try(function() veh:enter(0, p) end) Pz.wait(120)
	Pz.log({ ev = "vehicle_enter", inveh = p:getVehicle() ~= nil })
	off() on("A_in_vehicle") Pz.wait(120) off()
	on("A_exit") try(function() veh:exit(p) end) Pz.wait(120) off()
end
Pz.wait(60)

-- ---- B: the pause. The game speed 0 (the pause button); no update event fires while it lasts, so the script waits for the update that the
-- render-driven code brings back by setting the speed to 1 again. The player is put 6 squares south-east at the 5th frame of the pause (a tree
-- north-west of it would start to fade in), and the pause ends at the 90th frame.
dropAll()
at(C.x, C.y, 60)
mk("se4", "ord", FX + 4, FY + 4)
Pz.wait(150)
local pause = { n = 0, done = false }
Events.OnRenderTick.Add(function()
	if not pause.running then return end
	pause.n = pause.n + 1
	if pause.n == 5 then p:setX(C.x + 6) p:setY(C.y + 6) Pz.call(p, "setLx", C.x + 6) Pz.call(p, "setLy", C.y + 6) end
	if pause.n == 90 then pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(1) end) pause.running = false pause.done = true end
end)
on("B_paused_leave")
pause.running = true
pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(0) end)
Pz.wait(1)
Pz.log({ ev = "pause_over", done = pause.done, mult = getGameTime():getMultiplier(), tf = getGameTime():getThirtyFPSMultiplier() })
off()
on("B_resumed") Pz.wait(120) off()
at(C.x, C.y, 60)

-- ---- C: the aim key with a tall tree in sight (open field, no room near): trees ahead of the player and behind it
dropAll()
mk("xl_se4", "xl", FX + 4, FY + 2) mk("xl_sw4", "xl", FX - 3, FY + 4) mk("xl_nw4", "xl", FX - 4, FY - 4) mk("xl_ne7", "xl", FX + 7, FY - 3)
Pz.wait(150)
on("C_rest") Pz.wait(60) off()
Pz.mouse(1000, 500) Pz.wait(30)
on("C_aim_se") Pz.key("ctrl", true) Pz.wait(240) off()
Pz.key("ctrl", false) Pz.wait(120)
Pz.mouse(300, 150) Pz.wait(30)
on("C_aim_nw") Pz.key("ctrl", true) Pz.wait(240) off()
Pz.key("ctrl", false) Pz.mouse(640, 360) Pz.wait(120)

-- ---- D: where a tall tree is cut near a house. Player outside (10704.5, 9383.5), rooms near, not in a room. Trees at square offsets (a, b) from the player's
-- square; the distance from the tree's square corner to the player's position is sqrt((a - 0.5)^2 + (b - 0.5)^2)
dropAll()
local HX, HY = 10704.5, 9383.5
at(HX, HY, 60)
local offs = { { 9, 3 }, { 9, 4 }, { 8, 5 }, { 8, 6 }, { -8, -2 }, { -8, -3 }, { 7, 6 }, { 9, 0 }, { 10, 0 }, { 0, 8 }, { 0, 9 }, { 0, 10 }, { -9, 0 }, { -10, 0 } }
for _, o in ipairs(offs) do mk(string.format("xl_%d_%d", o[1], o[2]), "xl", math.floor(HX) + o[1], math.floor(HY) + o[2]) end
mk("jumbo_e3", "jumbo", math.floor(HX) + 3, math.floor(HY)) mk("ord_e4", "ord", math.floor(HX) + 4, math.floor(HY) + 2)
Pz.wait(240)
on("D_outside") Pz.wait(120) off()

-- ---- E: inside the room: its numbers, and tall trees round it
at(10697.5, 9383.5, 90) Pz.wait(60)
local sqin = p:getCurrentSquare()
Pz.log({ ev = "room", info = room_info(sqin), x = p:getX(), y = p:getY() })
dropAll()
local rx = 10697
local ry = 9383
local spotsE = { { -6, -6 }, { -3, -3 }, { -1, -1 }, { 0, -4 }, { -4, 0 }, { 3, 3 }, { 8, 0 }, { 12, 0 }, { 16, 0 }, { 0, 8 }, { 0, 12 }, { 14, 10 }, { 6, -4 }, { -4, 6 } }
for _, o in ipairs(spotsE) do mk(string.format("xle_%d_%d", o[1], o[2]), "xl", rx + o[1], ry + o[2]) end
Pz.wait(240)
on("E_inside") Pz.wait(120) off()

-- ---- F: a chunk that is loaded again. Natural trees found round the field centre are watched by their square; the player goes 600 squares away
-- (the chunks unload and their trees go back to the game's pool) and returns: does a tree of the reloaded chunk start from 0 or from 1?
dropAll()
at(C.x, C.y, 60) Pz.wait(120)
for dx = -24, 24 do
	for dy = -24, 24 do
		if #watched < 6 then
			local sq3 = getCell():getGridSquare(FX + dx, FY + dy, 0)
			local t = sq3 and try(function() return sq3:getTree() end)
			if t and (dx * dx + dy * dy) > 100 then watched[#watched + 1] = { name = string.format("nat_%d_%d", dx, dy), x = FX + dx, y = FY + dy } end
		end
	end
end
Pz.log({ ev = "natural_trees", n = #watched, list = watched })
on("F_before") Pz.wait(60) off()
at(C.x + 600, C.y + 600, 60) Pz.wait(300)
on("F_return") at(C.x, C.y, 2) Pz.wait(240) off()

-- ---- G: the screen box that limits the flag. The aim key is held (every tree is then flagged by the first test), so what is left is the box.
-- Trees along the four screen directions and the two screen verticals, at zooms 1, 1.5, 2, 2.5; the flag of each is read after 110 frames.
local core = getCore()
local function goto_zoom(z)
	for _ = 1, 20 do
		local cur = core:getNextZoom(0, 0)
		if math.abs(cur - z) < 0.001 then break end
		core:doZoomScroll(0, cur < z and 1 or -1)
		Pz.wait(2)
	end
	local n0 = Pz.n()
	while Pz.n() - n0 < 1200 and core:getZoom(0) ~= core:getNextZoom(0, 0) do Pz.wait(1) end
	Pz.wait(30)
end
dropAll()
local GX, GY = math.floor(C.x), math.floor(C.y)
at(C.x, C.y, 60)
Pz.mouse(640, 360) Pz.wait(30)
for _, z in ipairs({ 1.0, 1.5, 2.0, 2.5 }) do
	goto_zoom(z)
	for n = 8, 17 do
		mk(string.format("e%d", n), "ord", GX + n, GY) mk(string.format("s%d", n), "ord", GX, GY + n)
		mk(string.format("w%d", n), "ord", GX - n, GY) mk(string.format("n%d", n), "ord", GX, GY - n)
	end
	for n = 10, 26, 2 do
		mk(string.format("se%d", n), "ord", GX + n, GY + n) mk(string.format("nw%d", n), "ord", GX - n, GY - n)
	end
	Pz.key("ctrl", true)
	Pz.wait(110)
	on("G_box_zoom" .. z) Pz.wait(4) off()
	Pz.key("ctrl", false)
	Pz.wait(30)
	dropAll()
end
goto_zoom(1.0)
Pz.done()
