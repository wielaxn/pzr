-- context: world
-- Lua-owned (V13): context menu hover, selection and close on outside press; display-cursor switch around the menu's life.
local function moveTo(x, y)   -- P.mouse is in window pixels (1280x720): no calibration
	P.mouse(x, y + 1); P.wait(2)   -- the game's pointer row is the host row minus one (measured, run s4)
end
P.wait(30)
local picked = {}
local ctx = ISContextMenu.get(0, 500, 300)
for i = 1, 4 do ctx:addOption("Probe option " .. i, nil, function() picked[#picked + 1] = i end) end
P.wait(40)
P.emit("open", { x = ctx:getX(), y = ctx:getY(), w = ctx:getWidth(), h = ctx:getHeight(), visible = ctx:isVisible(), display = getCore():isDisplayCursor(), force = UIManager.isForceCursorVisible() })
moveTo(ctx:getX() + 20, ctx:getY() + 30)
P.wait(3)
P.emit("hover_first_rows", { mouseOver = ctx.mouseOver })
moveTo(ctx:getX() + 20, ctx:getY() + 30 + 2 * ctx.itemHgt)
P.wait(3)
P.emit("hover_third_rows", { mouseOver = ctx.mouseOver, itemHgt = ctx.itemHgt, pad = ctx.padTopBottom })
P.click(1); P.wait(4)
P.emit("after_select_click", { picked = picked, visible = ctx:isVisible(), display = getCore():isDisplayCursor() })
local ctx2 = ISContextMenu.get(0, 500, 300)
for i = 1, 3 do ctx2:addOption("Probe option " .. i, nil, function() picked[#picked + 1] = 10 + i end) end
P.wait(40)
moveTo(80, 80)
P.click(1); P.wait(4)
P.emit("after_outside_left_click", { picked = picked, visible = ctx2:isVisible(), display = getCore():isDisplayCursor() })
local ctx3 = ISContextMenu.get(0, 500, 300)
ctx3:addOption("Probe option", nil, function() end)
P.wait(40)
moveTo(80, 80)
P.click(3); P.wait(4)
P.emit("after_outside_right_click", { visible = ctx3:isVisible() })
ctx3:hideAndChildren()
P.wait(2)
