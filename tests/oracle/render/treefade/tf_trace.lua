-- Tree fade, per-frame state trace (spec/render/tree-fade.md): real tree objects made on this client, the player moved around them, and at every
-- rendered frame the tree's own fade state, the frame-time multipliers and the player's position written as one `tf` line.
-- Needs the client started with -debug (the Lua reflection helpers read the private numbers): 
--   python3 tools/oracle/client_motion.py --accept-tos --debug --label tf --script tests/oracle/render/treefade/tf_trace.lua
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local SPR = { ord = "e_americanholly_1_2", xl = "e_redmapleJUMBOXL_1_0", xxl = "e_redmapleJUMBOXXL_1_0", jumbo = "e_redmapleJUMBO_1_1" }

-- reflection: the private numbers of the tree and the player
local cache = {}
local function field(obj, name)
	local cls = tostring(obj:getClass())
	local key = cls .. "/" .. name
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

local tracked, order = {}, {}
local logging, tag, rf = false, "-", 0
local function mk(name, kind, dx, dy, ox, oy)
	local sq = getCell():getGridSquare(math.floor(ox or C.x) + dx, math.floor(oy or C.y) + dy, 0)
	if not sq then Pz.log({ ev = "no_square", name = name }) return nil end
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

local function snap()
	local rows = {}
	for _, name in ipairs(order) do
		local o = tracked[name]
		rows[#rows + 1] = { name, field(o, "fadeAlpha"), field(o, "cutawayAlpha"), field(o, "renderFlag") and 1 or 0 }
	end
	local gt = getGameTime()
	return { kind = "tf", tag = tag, rf = rf, tf = gt:getThirtyFPSMultiplier(), mult = gt:getMultiplier(), tm = gt:getTrueMultiplier(),
		px = p:getX(), py = p:getY(), pz = p:getZ(), aim = p:isAiming() and 1 or 0, rooms = field(p, "numNearbyBuildingsRooms"),
		inroom = p:getCurrentSquare() and p:getCurrentSquare():getRoom() and 1 or 0, rows = rows }
end
Events.OnPostRender.Add(function()
	rf = rf + 1
	if logging and p then Pz.log(snap()) end
end)
local function on(t) tag = t logging = true Pz.log({ ev = "tag", tag = t, rf = rf }) end
local function off() logging = false end
local function at(x, y, hold) Pz.tpHold(x, y, 0, hold or 60) Pz.wait(30) end

-- ---- A: a new tree. Player at the field centre; trees made at once at five places and the first 240 frames traced
at(C.x, C.y)
Pz.log({ ev = "start", rooms = field(p, "numNearbyBuildingsRooms"), tf = getGameTime():getThirtyFPSMultiplier() })
on("A_new")
mk("ord_p4p4", "ord", 4, 4) mk("ord_m4m4", "ord", -4, -4) mk("ord_p4m4", "ord", 4, -4) mk("xl_p6p6", "xl", 6, 6) mk("xxl_p7p3", "xxl", 7, 3)
Pz.wait(300)
off()

-- ---- B: stepping out of and into the trigger: the player is put 6 squares south-east (the tree at (+4,+4) is then north-west of it) and back
on("B_leave")
at(C.x + 6, C.y + 6, 2) Pz.wait(240)
off() on("B_return")
at(C.x, C.y, 2) Pz.wait(240)
off()

-- ---- C: game speed: the fade in and out at the speed buttons' multipliers
for _, spd in ipairs({ 2, 3, 4 }) do
	pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(spd) end)
	Pz.wait(20)
	on("C_speed" .. spd .. "_leave") at(C.x + 6, C.y + 6, 2) Pz.wait(120) off()
	on("C_speed" .. spd .. "_return") at(C.x, C.y, 2) Pz.wait(120) off()
end
pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(1) end)
Pz.wait(60)

-- ---- D: the aim button: a tree north-west of the player (not faded at rest) while the right button is down
on("D_aim_down") Pz.mouseButton(3, true) Pz.wait(240) off()
on("D_aim_up") Pz.mouseButton(3, false) Pz.wait(240) off()

-- ---- E: where the player stands within its square: a tree at (0, +3) of the square the player floors to
drop("ord_p4m4") drop("ord_m4m4")
mk("ord_p0p3", "ord", 0, 3)
for _, f in ipairs({ 0.02, 0.5, 0.98 }) do
	on("E_frac_x" .. f) at(math.floor(C.x) + f, C.y, 2) Pz.wait(120) off()
end
on("E_frac_x_minus") at(math.floor(C.x) - 0.02, C.y, 2) Pz.wait(120) off()
for _, f in ipairs({ 0.02, 0.98 }) do
	on("E_frac_y" .. f) at(C.x, math.floor(C.y) + 3 - 3 + f, 2) Pz.wait(120) off()
end
on("E_frac_y_minus") at(C.x, math.floor(C.y) - 0.02, 2) Pz.wait(120) off()

-- ---- F: far from the screen: a tree 40 squares south-east of the player is not drawn; its state stays what it was
mk("ord_far", "ord", 40, 40)
at(C.x, C.y, 2)
on("F_far") Pz.wait(120) off()

-- ---- G: the player near a building (the house at 10692..10699, 9378..9386), outside it, and inside it, with XL and XXL trees about
for _, n in ipairs({ "ord_p4p4", "ord_p0p3", "ord_far", "xl_p6p6", "xxl_p7p3" }) do drop(n) end
local HX, HY = 10704.5, 9383.5
at(HX, HY, 60)
mk("xl_g1", "xl", -3, -3, HX, HY) mk("xl_g2", "xl", 5, 5, HX, HY) mk("xl_g3", "xl", 12, 0, HX, HY) mk("xxl_g4", "xxl", -8, 8, HX, HY)
mk("xxl_g5", "xxl", 4, -8, HX, HY)
Pz.wait(60)
on("G_outside_near_house") Pz.wait(300) off()
on("G_aim_near_house") Pz.mouseButton(3, true) Pz.wait(200) off()
Pz.mouseButton(3, false) Pz.wait(60)
at(10697.5, 9383.5, 60)
on("G_inside_house") Pz.wait(300) off()
at(HX, HY, 60) Pz.wait(120)
on("G_back_outside") Pz.wait(300) off()
Pz.done()
