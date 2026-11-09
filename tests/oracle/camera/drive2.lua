-- Driving with the car the player is already in (see drive.lua): throttle for 8 s at zoom 2.5 with the pan-while-driving option on, then off.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
local core = getCore()
local p = Pz.player()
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
local function drive(tag, keys, n)
	C.on(tag)
	Pz.wait(10)
	M.hold(keys, true)
	Pz.wait(n)
	M.release(keys)
	Pz.wait(240)
	C.off()
end
core:setOptionPanCameraWhileDriving(true)
goto_zoom(2.5)
drive("d2_fwd_on", { "w" }, 420)
drive("d2_rev_on", { "s" }, 300)
core:setOptionPanCameraWhileDriving(false)
drive("d2_fwd_off", { "w" }, 420)
if not Pz.suite then Pz.done() end
