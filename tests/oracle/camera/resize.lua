-- Window size changes after the world is loaded: the zoom returns to 1.0, the zoom the game reports is scaled by (load width / width) when the window is wider than at
-- load, and the offsets keep rule C1 with the reported zoom and the player's viewport.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
local core = getCore()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)
local function settle()
	local n0 = Pz.n()
	while Pz.n() - n0 < 1200 and core:getZoom(0) ~= core:getNextZoom(0, 0) * (core:getScreenWidth() > INITIAL_W and INITIAL_W / core:getScreenWidth() or 1) do Pz.wait(1) end
	Pz.wait(30)
end
INITIAL_W = core:getScreenWidth()
local function sizes(ev)
	Pz.log({ ev = ev, W = core:getScreenWidth(), H = core:getScreenHeight(), zoom = core:getZoom(0), tz = core:getNextZoom(0, 0), offW = core:getOffscreenWidth(0),
		offH = core:getOffscreenHeight(0), pw = getPlayerScreenWidth(0), ph = getPlayerScreenHeight(0), min = core:getMinZoom(), max = core:getMaxZoom() })
end
local function size_leg(w, h)
	core:setResolution(w .. "x" .. h)
	Pz.wait(120)
	sizes("size_" .. w)
	C.on("rs_" .. w .. "_z1") Pz.wait(60) C.off()
	core:doZoomScroll(0, 1) Pz.wait(120) sizes("size_" .. w .. "_out")
	C.on("rs_" .. w .. "_zout") Pz.wait(60) C.off()
	core:doZoomScroll(0, -1) Pz.wait(2) core:doZoomScroll(0, -1) Pz.wait(120) sizes("size_" .. w .. "_in")
	C.on("rs_" .. w .. "_zin") Pz.wait(60) C.off()
end
-- start at 2.0 so the reset to 1.0 is seen
core:doZoomScroll(0, 1) Pz.wait(2) core:doZoomScroll(0, 1) Pz.wait(2) core:doZoomScroll(0, 1) Pz.wait(2) core:doZoomScroll(0, 1) Pz.wait(120)
sizes("before")
size_leg(1600, 900)
size_leg(1024, 576)
size_leg(1920, 1080)
size_leg(1280, 720)
if not Pz.suite then Pz.done() end
