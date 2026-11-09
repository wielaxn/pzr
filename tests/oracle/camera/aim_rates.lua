-- Aim pan approach and release rates against the zoom factor and the frame rate: the mouse far right (inside the pan zone), aim key held 240 updates
-- (or 120 at 144 Hz scaled), then released. Needs the aim.lua conventions (1280 by 720 window).
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
local core = getCore()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)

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
local function setcap(index)
	for _, fn in ipairs({ "setFramerate", "setOptionFramerate" }) do
		if core[fn] then core[fn](core, index) end
	end
	Pz.wait(180)
end
local function leg(tag, hold)
	Pz.mouse(640, 360)
	Pz.wait(30)
	C.on(tag)
	Pz.wait(10)
	Pz.mouse(1240, 360)
	Pz.key("ctrl", true)
	Pz.wait(hold)
	Pz.key("ctrl", false)
	Pz.wait(hold)
	C.off()
	Pz.mouse(640, 360)
	Pz.wait(30)
end
goto_zoom(1.5) leg("ar_z150", 300)
goto_zoom(0.75) leg("ar_z075", 300)
goto_zoom(2.5) leg("ar_z250", 300)
goto_zoom(0.25) leg("ar_z025", 300)
goto_zoom(1.0)
setcap(13) leg("ar_cap30", 150)
setcap(5) leg("ar_cap144", 500)
setcap(10)
if not Pz.suite then Pz.done() end
