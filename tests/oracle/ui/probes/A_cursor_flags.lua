-- context: menu
-- Rules V11, V12, W6: pointer flags per frame, the reset from the display-cursor switch, option value; screenshot with the pointer at a known place.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
P.emit("start", { visible = Mouse.isCursorVisible(), display = getCore():isDisplayCursor(), lockToWindow = getCore():getOptionLockCursorToWindow() })
Mouse.setCursorVisible(false)
local rows = { tostring(Mouse.isCursorVisible()) }
for i = 1, 4 do P.wait(1); rows[#rows + 1] = tostring(Mouse.isCursorVisible()) end
P.emit("set_false_then_per_frame", rows)
getCore():setDisplayCursor(false)
rows = {}
for i = 1, 3 do P.wait(1); rows[#rows + 1] = tostring(Mouse.isCursorVisible()) end
P.emit("display_cursor_false_per_frame", rows)
getCore():setDisplayCursor(true); P.wait(2)
moveTo(400, 300)
P.shot("pointer_at_400_300")
P.emit("end", { visible = Mouse.isCursorVisible(), x = getMouseX(), y = getMouseY() })
