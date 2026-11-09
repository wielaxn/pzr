-- context: world
-- Call census, in the solo world: HUD, inventory, tooltip, context menu, equipment, crafting, health and the character windows, map, a dialog,
-- a drag, the pause menu, walking. Real mouse and key events through the runner; the shipped Lua opens the windows.
local player = getPlayer()
local eq = ISEquippedItem and ISEquippedItem.instance
local function center(el) return el:getAbsoluteX() + el:getWidth() / 2, el:getAbsoluteY() + el:getHeight() / 2 end
local function clickEl(el, button)
	if not el then return false end
	local x, y = center(el)
	P.mouse(x, y)
	P.waitMs(400)
	P.click(button or 1)
	P.waitMs(300)
	return true
end
local function visible(el) return el and el:getIsVisible() end

-- a few items to look at
local inv = player:getInventory()
inv:AddItem("Base.Axe")
inv:AddItem("Base.Hammer")
inv:AddItem("Base.WaterBottleFull")
inv:AddItem("Base.Apple")
inv:AddItem("Base.Bag_Schoolbag")

P.phase("hud_idle")
P.waitMs(6000)

P.trace("hud_frame", 12000)
P.wait(2)
P.traceStop()

P.phase("hud_mouse_world")
for i = 1, 24 do
	P.mouse(500 + i * 15, 300 + (i % 6) * 25)
	P.wait(4)
end

P.phase("inventory_open")
if eq and not visible(eq.inventory) then clickEl(eq.invBtn) end
P.waitMs(4000)

local page = getPlayerInventory and getPlayerInventory(0)
local pane = page and page.inventoryPane
P.emit("inventory", { page = page ~= nil, pane = pane ~= nil, x = page and page:getAbsoluteX(), y = page and page:getAbsoluteY(), w = page and page:getWidth(), h = page and page:getHeight() })

P.trace("inventory_frame", 12000)
P.wait(2)
P.traceStop()

P.phase("inventory_hover_tooltip")
if pane then
	P.mouse(pane:getAbsoluteX() + 120, pane:getAbsoluteY() + 40)
	P.waitMs(2500)
	P.trace("tooltip_frame", 12000)
	P.wait(2)
	P.traceStop()
end

P.phase("inventory_context_menu")
if pane then
	P.mouse(pane:getAbsoluteX() + 120, pane:getAbsoluteY() + 40)
	P.waitMs(300)
	P.click(3)
	P.waitMs(2500)
	P.trace("context_menu_frame", 12000)
	P.wait(2)
	P.traceStop()
	P.mouse(900, 600)
	P.waitMs(300)
	P.click(1)
	P.waitMs(500)
end

P.phase("world_context_menu")
P.mouse(640, 300)
P.waitMs(300)
P.click(3)
P.waitMs(2500)
P.mouse(1100, 650)
P.waitMs(300)
P.click(1)
P.waitMs(800)

P.phase("inventory_drag")
if pane then
	local x, y = pane:getAbsoluteX() + 120, pane:getAbsoluteY() + 40
	P.mouse(x, y)
	P.waitMs(300)
	P.mousedown(1)
	for i = 1, 8 do P.mouse(x + i * 25, y + i * 15) P.wait(6) end
	P.waitMs(800)
	P.mouseup(1)
	P.waitMs(1000)
end

P.phase("equipment")
inv:AddItem("Base.BaseballBat")
local bat = inv:FindAndReturn("Base.BaseballBat")
if bat then player:setPrimaryHandItem(bat) end
P.waitMs(4000)

P.phase("window_drag")
if page then
	local x, y = page:getAbsoluteX() + page:getWidth() / 2, page:getAbsoluteY() + 6
	P.mouse(x, y)
	P.waitMs(300)
	P.emit("window_drag_from", { x = x, y = y })
	P.mousedown(1)
	for i = 1, 8 do P.mouse(x - i * 10, y + i * 10) P.wait(6) end
	P.mouseup(1)
end
P.waitMs(500)

P.phase("crafting_open")
if eq then clickEl(eq.craftingBtn) end
P.waitMs(6000)
P.trace("crafting_frame", 12000)
P.wait(2)
P.traceStop()
P.phase("crafting_close")
if eq then clickEl(eq.craftingBtn) end
P.waitMs(1500)

P.phase("health_open")
if eq then clickEl(eq.healthBtn) end
P.waitMs(4000)
local info = eq and eq.infopanel
local views = info and info.panel and info.panel.viewList
local n = views and #views or 0
P.emit("info_views", { count = n })
for i = 1, n do
	P.phase("charinfo_view_" .. i)
	info.panel:activateViewById(i)
	P.waitMs(3500)
end
P.phase("charinfo_close")
if eq then clickEl(eq.healthBtn) end
P.waitMs(1500)

P.phase("map_open")
if eq and eq.mapBtn then clickEl(eq.mapBtn) end
P.waitMs(6000)
P.phase("map_interact")
P.mouse(640, 360)
P.waitMs(300)
P.wheel(1); P.waitMs(500)
P.wheel(-1); P.waitMs(500)
P.waitMs(1000)
P.phase("map_close")
if eq and eq.mapBtn then clickEl(eq.mapBtn) end
P.waitMs(1500)

P.phase("dialog")
local dialog = ISModalDialog:new(getCore():getScreenWidth() / 2 - 150, getCore():getScreenHeight() / 2 - 60, 300, 120, "census dialog", true, nil, nil, 0)
dialog:initialise()
dialog:addToUIManager()
P.waitMs(3000)
P.mouse(dialog:getAbsoluteX() + 20, dialog:getAbsoluteY() + 20)
P.waitMs(1000)
dialog:removeFromUIManager()
P.waitMs(500)

P.phase("text_entry")
local box = ISTextBox:new(300, 200, 400, 140, "census text box", "", nil, function() end)
box:initialise()
box:addToUIManager()
P.waitMs(1500)
P.type("census")
P.waitMs(1500)
box:removeFromUIManager()
P.waitMs(500)

P.phase("pause_menu")
P.key("esc")
P.waitMs(4000)
P.key("esc")
P.waitMs(1500)

P.phase("walk")
P.keydown("w")
P.waitMs(4000)
P.keyup("w")
P.waitMs(500)

P.phase("hud_idle_end")
P.waitMs(3000)
P.phase("end")
