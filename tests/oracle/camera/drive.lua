-- Driving: the camera in a vehicle (z of the camera, the pan while driving option, the zoom threshold of the pan, reverse), on the east line of the field.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local core = getCore()
local p = Pz.player()
local L = { x = M.CENTRE.x - 6, y = M.CENTRE.y }
local function settle()
	local n0 = Pz.n()
	while Pz.n() - n0 < 1200 and core:getZoom(0) ~= core:getNextZoom(0, 0) do Pz.wait(1) end
	Pz.wait(30)
end
local function goto_zoom(z)
	for _ = 1, 20 do
		local cur = core:getNextZoom(0, 0)
		if math.abs(cur - z) < 0.001 then break end
		core:doZoomScroll(0, cur < z and 1 or -1)
		Pz.wait(2)
	end
	settle()
end
-- no cars left from earlier trials
local function clear_cars()
	if p:getVehicle() then pcall(function() p:getVehicle():exit(p) end) end
	Pz.wait(10)
	local vs = getCell():getVehicles():toArray()
	for _, v in ipairs(vs) do
		pcall(function() v:permanentlyRemove() end)
	end
	Pz.wait(30)
end
clear_cars()
-- a car on the line, the player in the driver's seat, engine running
local function new_car()
	clear_cars()
	Pz.tpHold(L.x - 3, L.y, 0, 60)
	local sq = getCell():getGridSquare(math.floor(L.x), math.floor(L.y), 0)
	local v = addVehicleDebug("Base.CarNormal", IsoDirections.E, 0, sq)
	Pz.wait(20)
	v:repair()
	v:setHotwired(true)
	local g = v:getPartById("GasTank")
	g:setContainerContentAmount(g:getContainerCapacity())
	Pz.call(p, "setNoClip", false)
	v:enter(0, p)
	Pz.wait(20)
	pcall(function() v:setEngineFeature(100, 100, 100) end)
	v:engineDoRunning()
	Pz.wait(60)
	return v
end
local V = new_car()
Pz.log({ ev = "car", running = V:isEngineRunning(), invehicle = p:getVehicle() ~= nil, px = p:getX(), py = p:getY(), vx = V:getX(), vy = V:getY() })
goto_zoom(1.0)
C.on("d_enter_idle") Pz.wait(120) C.off()
-- exit and enter again at the same spot: the step in the camera z
C.on("d_exit_enter")
Pz.wait(20)
V:exit(p)
Pz.wait(60)
V:enter(0, p)
Pz.wait(60)
C.off()
core:setOptionPanCameraWhileDriving(true)
Pz.log({ ev = "option", drive = core:getOptionPanCameraWhileDriving() })
goto_zoom(2.5)
local function drive(tag, z, n, keys)
	C.on(tag)
	Pz.wait(10)
	M.hold(keys or { "w" }, true)
	Pz.wait(n)
	M.release(keys or { "w" })
	Pz.wait(180)
	C.off()
end
drive("d_pan_z25", 2.5, 300)
Pz.log({ ev = "pos", x = p:getX(), y = p:getY() })
-- back to the start, brake
Pz.tpHold(L.x - 3, L.y, 0, 30)
V = new_car()
core:setOptionPanCameraWhileDriving(false)
drive("d_pan_off_z25", 2.5, 360)
clear_cars()
Pz.call(p, "setNoClip", true)
Pz.tpHold(M.CENTRE.x, M.CENTRE.y, 0, 45)
if not Pz.suite then Pz.done() end
