-- Zoom speed against the frame rate and the game speed: one step out and one step in at frame caps 30, 60, 144 and at game speeds 2 and 3.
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
local function steps(tag, updates)
	C.on(tag)
	Pz.wait(20)
	core:doZoomScroll(0, 1)
	Pz.wait(updates)
	core:doZoomScroll(0, -1)
	Pz.wait(updates)
	C.off()
	settle()
end
local function cap(name, index)
	for _, fn in ipairs({ "setFramerate", "setOptionFramerate" }) do
		if core[fn] then core[fn](core, index) end
	end
	Pz.wait(180)
	steps("zr_" .. name, name == "cap30" and 60 or (name == "cap144" and 300 or 120))
end
cap("cap30", 13)
cap("cap144", 5)
cap("cap60", 10)
for _, sp in ipairs({ 2, 3 }) do
	UIManager.getSpeedControls():SetCurrentGameSpeed(sp)
	Pz.wait(60)
	steps("zr_speed" .. sp, 120)
end
UIManager.getSpeedControls():SetCurrentGameSpeed(1)
Pz.wait(60)
if not Pz.suite then Pz.done() end
