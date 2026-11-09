-- context: world
-- Rule I11: Lua events after the UI: OnMouseDown/Up, OnKeyStartPressed/OnKeyPressed(10000), OnKeyKeepPressed, right button events and the 0.15 s right-button delay.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
local LOG, frame = {}, 0
local function add(n) return function(a, b) LOG[#LOG + 1] = frame .. ":" .. n .. "(" .. tostring(a) .. (b and ("," .. tostring(b)) or "") .. ")" end end
local handlers = {}
for _, n in ipairs({ "OnMouseDown", "OnMouseUp", "OnRightMouseDown", "OnRightMouseUp", "OnKeyStartPressed", "OnKeyPressed", "OnKeyKeepPressed" }) do
	handlers[n] = add(n); Events[n].Add(handlers[n])
end
local pan = ISPanel:new(100, 100, 200, 200); pan:initialise(); pan:instantiate(); pan:addToUIManager()
P.wait(3)
local function step(tag, x, y, fn)
	moveTo(x, y); LOG = {}
	fn()
	for i = 1, 4 do P.wait(1); frame = frame + 1 end
	P.emit(tag, LOG)
end
step("left_click_in_world", 600, 500, function() P.click(1) end)
step("left_click_on_consuming_panel", 200, 200, function() P.click(1) end)
step("right_click_in_world", 600, 500, function() P.click(3) end)
step("right_click_on_consuming_panel", 200, 200, function() P.click(3) end)
if P.mousedown and P.mouseup then   -- optional primitives, see questions-A.md I-Q2
	moveTo(600, 500); LOG = {}
	P.mousedown(3)
	for i = 1, 30 do P.wait(1); frame = frame + 1 end
	P.mouseup(3); P.wait(2)
	P.emit("right_hold_30_frames", LOG)
	moveTo(600, 500); LOG = {}
	P.mousedown(1)
	for i = 1, 10 do P.wait(1); frame = frame + 1 end
	P.mouseup(1); P.wait(2)
	P.emit("left_hold_10_frames", LOG)
end
for n, h in pairs(handlers) do Events[n].Remove(h) end
pan:removeFromUIManager()
P.wait(2)
