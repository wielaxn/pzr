-- context: world
-- Lua-owned (V14): item tooltip placement relative to the pointer and clamping at the screen edges, with real pointer positions.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
P.wait(30)
local pl = getPlayer()
local items = pl:getInventory():getItems()
if items:size() == 0 then
	P.emit("no_items", { n = 0 })
else
	local tt = ISToolTipInv:new(items:get(0))
	tt:initialise(); tt:instantiate(); tt:setVisible(true); tt:addToUIManager()
	local sw, sh = getCore():getScreenWidth(), getCore():getScreenHeight()
	for _, c in ipairs({ { "centre", 400, 300 }, { "right_edge", sw - 10, 300 }, { "bottom_edge", 400, sh - 10 }, { "corner", sw - 5, sh - 5 }, { "top_left", 2, 2 } }) do
		moveTo(c[2], c[3]); P.wait(4)
		P.emit("tooltip_" .. c[1], { mouseX = getMouseX(), mouseY = getMouseY(), x = tt:getX(), y = tt:getY(), w = tt:getWidth(), h = tt:getHeight(), screenW = sw, screenH = sh })
	end
	tt:removeFromUIManager()
	P.wait(2)
end
