-- context: menu
-- Rule I2: pointer coordinates, scaled getters, button edges seen from event handlers.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local pts = { { 0, 0 }, { 10, 20 }, { 333, 444 }, { getCore():getScreenWidth() - 1, getCore():getScreenHeight() - 1 } }
for i, p in ipairs(pts) do
	moveTo(p[1], p[2])
	P.emit("pointer", { wantX = p[1], wantY = p[2], x = getMouseX(), y = getMouseY(), scaledX = getMouseXScaled(), scaledY = getMouseYScaled(),
		mouseXA = Mouse.getXA(), mouseYA = Mouse.getYA(), screenW = getCore():getScreenWidth(), screenH = getCore():getScreenHeight() })
end
local ev = {}
local function onDown(x, y) ev[#ev + 1] = "down:" .. x .. "," .. y .. ":pressed=" .. tostring(isMouseButtonPressed(0)) .. ":isDown=" .. tostring(isMouseButtonDown(0)) end
local function onUp(x, y) ev[#ev + 1] = "up:" .. x .. "," .. y .. ":pressed=" .. tostring(isMouseButtonPressed(0)) .. ":isDown=" .. tostring(isMouseButtonDown(0)) end
Events.OnMouseDown.Add(onDown); Events.OnMouseUp.Add(onUp)
moveTo(600, 400)
P.click(1); P.wait(4)
P.emit("left_click_events", ev)
Events.OnMouseDown.Remove(onDown); Events.OnMouseUp.Remove(onUp)
