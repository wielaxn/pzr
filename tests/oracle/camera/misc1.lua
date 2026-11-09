-- Zoom keys, a teleport, automatic zoom (outdoors idle, running, indoors), and stairs, all traced at every event.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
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
local function tap(key, frames) Pz.key(key, true) Pz.wait(frames or 4) Pz.key(key, false) Pz.wait(30) end

Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)
goto_zoom(1.0)

-- zoom keys: '=' is zoom in, '-' zoom out; a tap, then the key held for 90 updates (does it repeat?)
C.on("k_tap_equal") tap("equal") Pz.wait(120) C.off() settle()
C.on("k_tap_minus") tap("minus") Pz.wait(120) C.off() settle()
C.on("k_hold_minus") Pz.key("minus", true) Pz.wait(90) Pz.key("minus", false) Pz.wait(240) C.off() settle()
goto_zoom(1.0)

-- teleport: 40 tiles east in one update, standing, then a short walk
C.on("t_teleport")
Pz.wait(30)
local x0, y0 = p:getX(), p:getY()
p:setX(x0 + 40) p:setY(y0) Pz.call(p, "setLx", x0 + 40) Pz.call(p, "setLy", y0)
Pz.wait(120)
C.off()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)

-- automatic zoom, player 0: outdoors idle, running, then indoors (the stairs house)
core:setAutoZoom(0, true)
Pz.wait(30)
C.on("az_idle_out") Pz.wait(900) C.off()
C.on("az_run_out")
M.hold({ "shift", "s", "d" }, true) Pz.wait(900) M.release({ "shift", "s", "d" })
Pz.wait(30)
C.off()
Pz.tpHold(10771.5, 10168.5, 0, 90)
Pz.wait(120)
Pz.log({ ev = "indoors", outside = Pz.call(p:getCurrentSquare(), "isOutside") })
C.on("az_idle_in") Pz.wait(900) C.off()
core:setAutoZoom(0, false)
goto_zoom(1.0)

-- stairs: walk north up the stairway at x 10771
Pz.tpHold(10771.5, 10168.5, 0, 90)
Pz.wait(60)
C.on("s_stairs")
Pz.wait(20)
M.hold({ "w", "d" }, true) Pz.wait(260) M.release({ "w", "d" })
Pz.wait(60)
C.off()
if not Pz.suite then Pz.done() end
