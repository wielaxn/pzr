-- Aim pan while WALKING with the right mouse button held (owner report 2026-11-08: our pan camera looks wrong while moving).
-- Per leg: the pointer goes to one window pixel (1280 by 720 window, 520 pixels from the centre at 16 angles, 22.5 degrees apart), the right
-- button goes down and a walk key is held for 180 updates (a and d alternate), then both are released and the pan is traced for 180 updates
-- (the way back to the centre). Then the right-button tap legs (the length of a press that makes the player aim and pan: 6 to 18 updates) and a
-- control-key leg for comparison. camlib.lua traces four events per frame (aim flag, pan, offsets, mouse, player position).
local C = Pz.lib("camlib.lua")
local M = Pz.lib("lib.lua")
M.quiet(true)
local CENTRE = M.CENTRE
Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
Pz.wait(60)

local RADIUS = 520
local function window_point(angle)
	local x = math.floor(640 + RADIUS * math.cos(math.rad(angle)) + 0.5)
	local y = math.floor(360 + RADIUS * math.sin(math.rad(angle)) + 0.5)
	return math.max(0, math.min(1279, x)), math.max(0, math.min(719, y))
end

local function walk_leg(tag, mx, my, key)
	Pz.tpHold(CENTRE.x, CENTRE.y, 0, 30)
	Pz.mouse(640, 360)
	Pz.wait(30)
	C.on(tag)
	Pz.wait(10)
	Pz.mouse(mx, my)
	Pz.wait(10)
	Pz.log({ ev = "press", tag = tag, n = Pz.n(), ms = getTimestampMs() })
	Pz.mouseButton(3, true)
	Pz.log({ ev = "pressed", tag = tag, n = Pz.n(), ms = getTimestampMs() })
	Pz.key(key, true)
	Pz.wait(180)
	Pz.key(key, false)
	Pz.mouseButton(3, false)
	Pz.log({ ev = "released", tag = tag, n = Pz.n(), ms = getTimestampMs() })
	Pz.wait(180)
	C.off()
	Pz.mouse(640, 360)
	Pz.wait(30)
end

for i = 0, 15 do
	local angle = 22.5 * i
	local mx, my = window_point(angle)
	walk_leg(string.format("w_a%05.1f", angle), mx, my, (i % 2 == 0) and "a" or "d")
end

-- standing taps of the right button with the pointer at (1160, 360): how long the button must be held before the player aims
local function tap_leg(tag, updates)
	Pz.tpHold(CENTRE.x, CENTRE.y, 0, 30)
	Pz.mouse(640, 360)
	Pz.wait(30)
	C.on(tag)
	Pz.wait(10)
	Pz.mouse(1160, 360)
	Pz.wait(10)
	Pz.log({ ev = "press", tag = tag, n = Pz.n(), ms = getTimestampMs() })
	Pz.mouseButton(3, true)
	Pz.log({ ev = "pressed", tag = tag, n = Pz.n(), ms = getTimestampMs() })
	Pz.wait(updates)
	Pz.mouseButton(3, false)
	Pz.log({ ev = "released", tag = tag, n = Pz.n(), ms = getTimestampMs() })
	Pz.wait(120)
	C.off()
	Pz.mouse(640, 360)
	Pz.wait(30)
end
for _, n in ipairs({ 6, 9, 12, 15, 18, 24 }) do
	tap_leg("tap_" .. n, n)
end

-- the control key as the aim input, walking, same pointer as the east leg
do
	local mx, my = window_point(0)
	Pz.tpHold(CENTRE.x, CENTRE.y, 0, 30)
	Pz.mouse(640, 360)
	Pz.wait(30)
	C.on("w_ctrl_a000")
	Pz.wait(10)
	Pz.mouse(mx, my)
	Pz.wait(10)
	Pz.log({ ev = "press", tag = "w_ctrl_a000", n = Pz.n(), ms = getTimestampMs() })
	Pz.key("ctrl", true)
	Pz.log({ ev = "pressed", tag = "w_ctrl_a000", n = Pz.n(), ms = getTimestampMs() })
	Pz.key("a", true)
	Pz.wait(180)
	Pz.key("a", false)
	Pz.key("ctrl", false)
	Pz.wait(180)
	C.off()
	Pz.mouse(640, 360)
	Pz.wait(30)
end
if not Pz.suite then Pz.done() end
