-- Mouse wheel: one notch up zooms in one level, one notch down zooms out one level; notches that arrive together; the mouse over the world.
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
Pz.mouse(640, 360)
Pz.wait(30)
local seen = {}
Events.OnMouseWheel.Add(function(w) seen[#seen + 1] = w end)
C.on("w_up") Pz.wheel(true) Pz.wait(120) C.off() settle()
C.on("w_down") Pz.wheel(false) Pz.wait(120) C.off() settle()
C.on("w_down2") Pz.wheel(false) Pz.wait(120) C.off() settle()
C.on("w_up3_burst") Pz.wheel(true) Pz.wheel(true) Pz.wheel(true) Pz.wait(240) C.off() settle()
C.on("w_down3_burst") Pz.wheel(false) Pz.wheel(false) Pz.wheel(false) Pz.wait(240) C.off() settle()
C.on("w_down_far_end") for _ = 1, 8 do Pz.wheel(false) Pz.wait(40) end Pz.wait(240) C.off() settle()
C.on("w_up_far_end") for _ = 1, 12 do Pz.wheel(true) Pz.wait(40) end Pz.wait(240) C.off() settle()
Pz.log({ ev = "wheel_events", list = seen })
if not Pz.suite then Pz.done() end
