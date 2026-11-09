-- A paused game (speed 0: no update event fires, so this script is driven by the render event): pan while aiming is skipped (the pan glides to the centre),
-- the zoom still steps, the zoom keys do not act, and the pan key still pans. Also the pan key (bound here to Z) unpaused.
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
local core = getCore()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)
for _ = 1, 10 do
	if core:getNextZoom(0, 0) == 1 then break end
	core:doZoomScroll(0, core:getNextZoom(0, 0) < 1 and 1 or -1)
	Pz.wait(2)
end
Pz.wait(60)
core:addKeyBinding(KeybindId.PAN_CAMERA, Keyboard.KEY_Z, 0, false, false, false)
Pz.log({ ev = "pan_bound", key = core:getKey(KeybindId.PAN_CAMERA) })
local speed = UIManager.getSpeedControls()
C.rspawn(function()
	local rwait = C.rwait
	Pz.mouse(640, 360)
	rwait(20)
	-- 1. aim pan, unpaused
	C.on("pa_aim_run")
	Pz.mouse(1240, 360)
	Pz.key("ctrl", true)
	rwait(200)
	-- 2. pause while still aiming and panned
	speed:SetCurrentGameSpeed(0)
	C.on("pa_aim_paused")
	rwait(200)
	-- 3. a scroll and a zoom key while paused
	C.on("pa_zoom_paused")
	core:doZoomScroll(0, 1)
	rwait(80)
	Pz.key("minus", true) rwait(4) Pz.key("minus", false)
	rwait(80)
	Pz.key("equal", true) rwait(4) Pz.key("equal", false)
	rwait(80)
	Pz.key("ctrl", false)
	rwait(100)
	-- 4. the pan key held while paused, mouse at 1100,500
	C.on("pa_pankey_paused")
	Pz.mouse(1100, 500)
	Pz.key("z", true)
	rwait(240)
	Pz.key("z", false)
	rwait(200)
	-- 5. unpaused, the pan key again
	speed:SetCurrentGameSpeed(1)
	C.on("pa_pankey_run")
	rwait(30)
	Pz.key("z", true)
	rwait(240)
	Pz.key("z", false)
	rwait(240)
	-- 6. pan key and aim key together
	C.on("pa_both")
	Pz.key("ctrl", true) Pz.key("z", true)
	Pz.mouse(1240, 360)
	rwait(240)
	Pz.key("z", false) Pz.key("ctrl", false)
	rwait(240)
	C.off()
	Pz.mouse(640, 360)
	Pz.log({ ev = "pause_done" })
end)
-- keep the update thread alive until the render thread has finished
while C.rthreadsAlive() > 0 or not Pz.paused_done do Pz.wait(1) if C.rthreadsAlive() == 0 then break end end
Pz.wait(30)
if not Pz.suite then Pz.done() end
