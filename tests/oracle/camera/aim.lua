-- Aim pan: the camera moves toward the mouse while the aim key (left control) is held and the option "pan camera while aiming" is on.
-- Mouse positions are window pixels of the 1280 by 720 window. Each leg holds the aim key with the mouse at one place for 300 updates, then
-- releases the key for 300 updates (the way back to the centre).
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
local core = getCore()
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)

local function leg(tag, mx, my, hold)
	Pz.mouse(640, 360)
	Pz.wait(30)
	C.on(tag)
	Pz.wait(10)
	Pz.mouse(mx, my)
	Pz.key("ctrl", true)
	Pz.wait(hold or 300)
	Pz.key("ctrl", false)
	Pz.wait(300)
	C.off()
	Pz.mouse(640, 360)
	Pz.wait(30)
end

leg("a_centre", 640, 360)
leg("a_right100", 740, 360)
leg("a_right250", 890, 360)
leg("a_right400", 1040, 360)
leg("a_right600", 1240, 360)
leg("a_up200", 640, 160)
leg("a_up340", 640, 20)
leg("a_downright", 1000, 600)
leg("a_upleft", 100, 60)
Pz.log({ ev = "aim_option", value = core:getOptionPanCameraWhileAiming() })
core:setOptionPanCameraWhileAiming(false)
Pz.wait(30)
leg("a_off_right400", 1040, 360)
leg("a_off_right600", 1240, 360)
core:setOptionPanCameraWhileAiming(true)
Pz.wait(30)
-- the right mouse button as the aim input (the second binding of the aim action)
do
	Pz.mouse(640, 360) Pz.wait(30)
	C.on("a_rmb_right600")
	Pz.wait(10)
	Pz.mouse(1240, 360)
	Pz.mouseButton(3, true)
	Pz.wait(300)
	Pz.mouseButton(3, false)
	Pz.wait(300)
	C.off()
	Pz.mouse(640, 360) Pz.wait(30)
end
core:doZoomScroll(0, 1) Pz.wait(60) core:doZoomScroll(0, 1) Pz.wait(120)    -- zoomed out to 1.5
leg("a_z15_right400", 1040, 360)
core:doZoomScroll(0, -1) Pz.wait(60) core:doZoomScroll(0, -1) Pz.wait(60) core:doZoomScroll(0, -1) Pz.wait(60) core:doZoomScroll(0, -1) Pz.wait(160)  -- 0.75
leg("a_z075_right400", 1040, 360)
if not Pz.suite then Pz.done() end
