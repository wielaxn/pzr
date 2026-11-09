-- Tree fade, second per-frame trace (spec/render/tree-fade.md): the aim key (left control with the mouse at the middle), game speed multipliers,
-- where the player stands inside its square, and the tall trees round a house, with the object's own target alpha and the square's cut flags.
-- Needs -debug (the Lua reflection helpers):
--   python3 tools/oracle/client_motion.py --accept-tos --debug --label tf2 --script tests/oracle/render/treefade/tf_trace2.lua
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

-- ---- A: the aim key. Trees north-west and north-east of the player (not faded at rest), one east-south for company
at(C.x, C.y)
mk("nw4", "ord", FX - 4, FY - 4) mk("ne4", "ord", FX + 4, FY - 4) mk("se4", "ord", FX + 4, FY + 4) mk("xl_nw5", "xl", FX - 5, FY - 5)
Pz.wait(150)
Pz.mouse(640, 360) Pz.wait(30)
on("A_aim_down") Pz.key("ctrl", true) Pz.wait(240) off()
on("A_aim_up") Pz.key("ctrl", false) Pz.wait(240) off()

-- ---- B: game speed. SetCurrentGameSpeed first (what the buttons do), then the multiplier itself
for _, spd in ipairs({ 2, 3, 4 }) do
	Pz.log({ ev = "speed_button", spd = spd, ok = pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(spd) end) })
	Pz.wait(20)
	Pz.log({ ev = "speed_seen", spd = spd, mult = getGameTime():getMultiplier(), tf = getGameTime():getThirtyFPSMultiplier(), tm = getGameTime():getTrueMultiplier() })
	on("B_btn" .. spd .. "_leave") at(C.x + 6, C.y + 6, 2) Pz.wait(90) off()
	on("B_btn" .. spd .. "_return") at(C.x, C.y, 2) Pz.wait(90) off()
end
pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(1) end)
Pz.wait(30)
for _, m in ipairs({ 0.5, 2, 5 }) do
	getGameTime():setMultiplier(m)
	Pz.wait(10)
	on("B_mult" .. m .. "_leave") at(C.x + 6, C.y + 6, 2) Pz.wait(90) off()
	on("B_mult" .. m .. "_return") at(C.x, C.y, 2) Pz.wait(90) off()
end
getGameTime():setMultiplier(1)
Pz.wait(30)

-- ---- C: where the player stands in its square. A tree at (fx, fy + 3), and one at (fx + 3, fy)
dropAll()
mk("tx", "ord", FX, FY + 3) mk("ty", "ord", FX + 3, FY)
Pz.wait(120)
local function frac(label, x, y) on("C_" .. label) at(x, y, 2) Pz.wait(100) off() end
frac("x0.02", FX + 0.02, FY + 0.5) frac("x0.98", FX + 0.98, FY + 0.5) frac("x1.02", FX + 1.02, FY + 0.5) frac("x-0.02", FX - 0.02, FY + 0.5)
frac("y0.02", FX + 0.5, FY + 0.02) frac("y0.98", FX + 0.5, FY + 0.98) frac("y1.02", FX + 0.5, FY + 1.02) frac("y-0.02", FX + 0.5, FY - 0.02)
-- the square the player stands on is the floor of the position, so these are the tests: x 0.98 stays, x 1.02 leaves

-- ---- D: tall trees round a house. House rooms 10692..10699 by 9378..9386; the door square is (10700, 9383).
dropAll()
local HX, HY = 10704.5, 9383.5
at(HX, HY, 60)
-- a ring of XL trees at distances 3, 6, 9, 12 on the squares east, south-east and north-east, away from the house walls
local spots = { { "e3", 3, 0 }, { "e6", 6, 0 }, { "e9", 9, 0 }, { "e12", 12, 0 }, { "ne6", 6, -6 }, { "ne9", 9, -9 }, { "se6", 6, 6 }, { "se9", 9, 9 }, { "s8", 0, 8 }, { "n8", 0, -8 }, { "w10", -10, 0 } }
for _, s in ipairs(spots) do mk("xl_" .. s[1], "xl", math.floor(HX) + s[2], math.floor(HY) + s[3]) end
Pz.wait(150)
on("D_outside_near_house") Pz.wait(240) off()
on("D_aim_near_house") Pz.mouse(640, 360) Pz.key("ctrl", true) Pz.wait(200) off()
Pz.key("ctrl", false) Pz.wait(120)
at(HX + 20, HY, 60) Pz.wait(60)
on("D_beside_far") Pz.wait(120) off()
at(HX, HY, 60)
at(10697.5, 9383.5, 60)
on("D_inside_house") Pz.wait(240) off()
at(HX, HY, 60)
on("D_back_outside") Pz.wait(240) off()

-- ---- E: a vehicle: the player inside one stops being tested against its position (the speed of the fade doubles)
dropAll()
at(C.x, C.y, 60)
mk("ne5", "ord", FX + 5, FY - 5) mk("se5", "ord", FX + 5, FY + 5) mk("xl_nw8", "xl", FX - 8, FY - 8)
local sq = getCell():getGridSquare(FX + 2, FY + 2, 0)
local veh = try(function() return addVehicleDebug("Base.CarNormal", IsoDirections.N, nil, sq) end)
Pz.log({ ev = "vehicle_made", ok = veh ~= nil })
if veh then
	Pz.wait(60)
	local entered = try(function() veh:enter(0, p) return true end)
	Pz.log({ ev = "vehicle_enter", ok = entered, inveh = p:getVehicle() ~= nil })
	Pz.wait(60)
	on("E_in_vehicle") Pz.wait(240) off()
	try(function() veh:exit(p) end)
	Pz.wait(60)
	on("E_out_vehicle") Pz.wait(240) off()
end
Pz.done()
