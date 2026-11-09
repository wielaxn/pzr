-- context: world
-- Lua-owned behaviour (W5): placement and clamping of the context menu near screen corners, recorded so the harness can check that our Lua runtime reproduces it.
P.wait(30)
local sw, sh = getCore():getScreenWidth(), getCore():getScreenHeight()
local cases = { { "centre", 400, 300 }, { "right_edge", sw - 5, 300 }, { "bottom_edge", 400, sh - 5 }, { "bottom_right", sw - 5, sh - 5 }, { "top_left", 2, 2 } }
for _, c in ipairs(cases) do
	local ctx = ISContextMenu.get(0, c[2], c[3])
	for i = 1, 6 do ctx:addOption("Probe option " .. i, nil, function() end) end
	P.wait(40)   -- let the slide-in animation finish
	P.emit("menu_" .. c[1], { requestX = c[2], requestY = c[3], x = ctx:getX(), y = ctx:getY(), w = ctx:getWidth(), h = ctx:getHeight(), screenW = sw, screenH = sh,
		visible = ctx:isVisible(), forceCursor = ctx.javaObject:isForceCursorVisible() })
	ctx:hideAndChildren()
	P.wait(2)
end
