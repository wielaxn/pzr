-- Zoom: the list of reachable zoom factors, the smooth approach to a new factor (per-update trace), a scroll while the factor is still moving,
-- and the offsets while zoomed (rule C1 with the factor). Scrolls are made through the Core function the Lua UI uses, and by the mouse wheel.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
local core = getCore()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)

local function settle(maxUpdates)
	local n0 = Pz.n()
	while Pz.n() - n0 < (maxUpdates or 900) do
		if core:getZoom(0) == core:getNextZoom(0, 0) then break end
		Pz.wait(1)
	end
	Pz.wait(30)
end

-- the list: scroll out (larger factor) to the end, then in to the end; the factors met are the list
local list_out, list_in = { core:getZoom(0) }, {}
for _ = 1, 14 do
	local nxt = core:getNextZoom(0, 1)
	if nxt == core:getNextZoom(0, 0) then break end
	core:doZoomScroll(0, 1)
	settle()
	list_out[#list_out + 1] = core:getZoom(0)
end
for _ = 1, 24 do
	local nxt = core:getNextZoom(0, -1)
	if nxt == core:getNextZoom(0, 0) then break end
	core:doZoomScroll(0, -1)
	settle()
	list_in[#list_in + 1] = core:getZoom(0)
end
Pz.log({ ev = "zoom_list", out = list_out, ["in"] = list_in, min = core:getMinZoom(), max = core:getMaxZoom() })

-- the approach of one step, traced at every event
local function step(tag, del, wait)
	C.on(tag)
	Pz.wait(20)
	core:doZoomScroll(0, del)
	Pz.wait(wait or 240)
	C.off()
	settle()
end
core:doZoomScroll(0, 1) settle()      -- back to 1.0 from 0.25 takes several scrolls: bring it to 1.0 first
for _ = 1, 8 do if core:getZoom(0) < 1 then core:doZoomScroll(0, 1) settle() end end
Pz.log({ ev = "zoom_at", zoom = core:getZoom(0) })
step("z_out1", 1)
step("z_out2", 1)
step("z_in1", -1)
step("z_in2", -1)
-- two scrolls with the factor still on its way
C.on("z_double")
Pz.wait(20)
core:doZoomScroll(0, 1) Pz.wait(8) core:doZoomScroll(0, 1) Pz.wait(8) core:doZoomScroll(0, 1)
Pz.wait(300)
C.off()
settle()
-- every level in one go, 1 step each way, long trace
C.on("z_walk")
Pz.wait(10)
M.hold({ "s", "d" }, true)
core:doZoomScroll(0, -1)
Pz.wait(120)
core:doZoomScroll(0, 1)
Pz.wait(120)
M.release({ "s", "d" })
Pz.wait(60)
C.off()
if not Pz.suite then Pz.done() end
