-- context: world
-- Audio trace scenario `ui_world_hud` (tools/audio/trace_stock.py): the interface in a solo world. The loading screen and the click that ends it are before
-- this script (the runner starts the world and clicks; the trace holds them, cut by the mod's `state` rows). Then the idle world, the HUD buttons, the inventory
-- (close and open by its HUD button, hover, context menu, a choice in it, drag, a worn bag's container button, window drag, resize, collapse, close), the health
-- and crafting windows, a moodle, the speed buttons, a dialog and a text box, the map window, the pause menu (ESC). Every step writes a `mark` line; the
-- shipped Lua's calls to the sound surface are logged as `snd` probe rows. Pointer coordinates are window pixels; the game's pointer row is the host row
-- minus one, so `move` adds one.
local SETTLE_MS = 1500
local player = getPlayer()
local inv = player:getInventory()

local LOGGED = { playUISound = true, stopUISound = true, setMusicState = true, setMusicWakeState = true, playSound = true, playSoundLocal = true,
	playSoundLooped = true, stopSound = true, stopSoundByName = true, PlayWorldSound = true, PlaySound = true, pauseSoundAndMusic = true,
	resumeSoundAndMusic = true, StopMusic = true, playMusic = true, setUiSoundMuted = true, setSoundVolume = true, setMusicVolume = true,
	setVehicleEngineVolume = true, setAmbientVolume = true, setOptionSoundVolume = true, setOptionMusicVolume = true, setOptionVehicleEngineVolume = true,
	setOptionAmbientVolume = true, setOptionJumpScareVolume = true, playAmbientSound = true, setParameterValueByName = true, playClip = true }
local function shown(v) local t = type(v) if t == "string" then return string.sub(v, 1, 48) elseif t == "number" or t == "boolean" then return v elseif v == nil then return "nil" end return t end
for cls, mt in pairs(__classmetatables) do
	local idx = rawget(mt, "__index")
	if type(idx) == "table" then
		local cname = string.gsub(string.gsub(tostring(cls), "^class ", ""), "^.*%.", "")
		local keys = {}
		for k, v in pairs(idx) do if LOGGED[k] and type(v) == "function" then keys[#keys + 1] = k end end
		for _, k in ipairs(keys) do
			local orig = idx[k]
			idx[k] = function(...)
				local r = orig(...)
				local _, a, b = ...
				P.emit("snd", { m = k, c = cname, a = shown(a), b = shown(b), r = shown(r) })
				return r
			end
		end
	end
end

local function mark(name) P.emit("mark", { name = name }) end
local function move(x, y) P.mouse(x, y + 1) end
local function step(name, action, wait)
	mark(name .. "_start")
	action()
	P.waitMs(wait or SETTLE_MS)
	mark(name .. "_end")
end
local function center(el) return el:getAbsoluteX() + el:getWidth() / 2, el:getAbsoluteY() + el:getHeight() / 2 end
local function moveTo(el) local x, y = center(el) move(x, y) end
local function clickEl(el, button) if el then moveTo(el) P.waitMs(300) P.click(button or 1) end end
local function visible(el) return el and el:getIsVisible() end
local EMPTY_X, EMPTY_Y = 700, 420
local eq = ISEquippedItem and ISEquippedItem.instance
local keep = {}
local function openContextMenu()
	local list = UIManager.getUI()
	for i = 0, list:size() - 1 do
		local t = list:get(i):getTable()
		if t and t.Type == "ISContextMenu" and t:getIsVisible() then return t end
	end
	return nil
end

inv:AddItem("Base.Axe")
inv:AddItem("Base.Hammer")
inv:AddItem("Base.WaterBottleFull")
inv:AddItem("Base.Apple")
local bag = inv:AddItem("Base.Bag_Schoolbag")

step("world_idle", function() end, 8000)
step("pointer_in_world", function() move(EMPTY_X, EMPTY_Y) end)

-- the HUD buttons: a pointer over each (no sound expected)
step("hover_hud_buttons", function()
	for _, name in ipairs({ "invBtn", "healthBtn", "craftingBtn", "buildBtn", "searchBtn", "zoneBtn", "mapBtn" }) do
		local b = eq and eq[name]
		if b and visible(b) then moveTo(b) P.waitMs(400) end
	end
end, 800)

-- the inventory window is open at the start of the world: close it and open it with its HUD button
P.emit("hud", { inventory_visible = eq and eq.inventory and eq.inventory:getIsVisible() or false })
step("click_inventory_button_close", function() if eq and eq.invBtn then clickEl(eq.invBtn) end end, 2500)
step("click_inventory_button_open", function() if eq and eq.invBtn then clickEl(eq.invBtn) end end, 3000)
P.shot("inventory_open")

local page = getPlayerInventory and getPlayerInventory(0)
local loot = getPlayerLoot and getPlayerLoot(0)
local pane = page and page.inventoryPane
P.emit("windows", { page = page ~= nil, loot = loot ~= nil, pane = pane ~= nil, px = page and page:getAbsoluteX(), py = page and page:getAbsoluteY(),
	pw = page and page:getWidth(), ph = page and page:getHeight(), header = pane and pane.headerHgt, row = pane and pane.itemHgt })
local function itemRowY(n) return pane:getAbsoluteY() + (pane.headerHgt or 16) + (pane.itemHgt or 24) * (n - 0.5) + 2 end
step("hover_item", function() if pane then move(pane:getAbsoluteX() + 120, itemRowY(1)) end end, 2500)
step("context_menu_open", function() if pane then P.click(3) end end, 2500)
P.shot("context_menu")
step("context_menu_choose", function()
	local menu = openContextMenu()
	if menu then
		P.emit("context_menu", { options = menu.options and #menu.options or 0, x = menu:getAbsoluteX(), y = menu:getAbsoluteY(), w = menu:getWidth() })
		move(menu:getAbsoluteX() + 30, menu:getAbsoluteY() + 14) P.waitMs(500) P.click(1)
	else
		P.emit("context_menu", { options = 0 })
	end
end, 3500)
step("world_context_menu_open", function() move(640, 300) P.waitMs(300) P.click(3) end, 2500)
step("world_context_menu_close", function() move(1100, 650) P.waitMs(300) P.click(1) end, 1500)

step("item_drag", function()
	if pane then
		local x, y = pane:getAbsoluteX() + 120, itemRowY(2)
		move(x, y) P.waitMs(300)
		P.mousedown(1)
		for i = 1, 8 do move(x + i * 25, y + i * 15) P.wait(6) end
		P.waitMs(500)
		P.mouseup(1)
	end
end, 2000)

-- a worn bag adds a container button to the inventory window
step("wear_bag", function()
	if bag then ISTimedActionQueue.add(ISWearClothing:new(player, bag, 50)) end
end, 4500)
step("container_button", function()
	local buttons = page and page.backpacks
	P.emit("backpacks", { n = buttons and #buttons or 0 })
	if buttons and buttons[2] then clickEl(buttons[2]) end
end, 2500)
step("container_button_back", function()
	local buttons = page and page.backpacks
	if buttons and buttons[1] then clickEl(buttons[1]) end
end, 2500)

-- windows: drag by the title bar, resize at the corner, collapse, close
step("window_drag", function()
	if page then
		local x, y = page:getAbsoluteX() + page:getWidth() / 2, page:getAbsoluteY() + 6
		move(x, y) P.waitMs(300)
		P.mousedown(1)
		for i = 1, 8 do move(x - i * 10, y + i * 10) P.wait(6) end
		P.mouseup(1)
	end
end, 1500)
step("window_resize", function()
	if page and page.resizeWidget then
		local w = page.resizeWidget
		local x, y = w:getAbsoluteX() + w:getWidth() / 2, w:getAbsoluteY() + w:getHeight() / 2
		move(x, y) P.waitMs(300)
		P.mousedown(1)
		for i = 1, 6 do move(x + i * 12, y + i * 8) P.wait(6) end
		P.mouseup(1)
	end
end, 1500)
step("window_collapse", function() if page and page.collapseButton then clickEl(page.collapseButton) end end, 1500)
step("window_expand", function() if page and page.collapseButton then clickEl(page.collapseButton) end end, 1500)
step("window_close_button", function()
	P.emit("close_button", { present = page and page.closeButton ~= nil })
	if page and page.closeButton then clickEl(page.closeButton) end
end, 2500)
step("inventory_reopen", function() if eq and eq.invBtn and not visible(eq.inventory) then clickEl(eq.invBtn) end end, 2500)

step("crafting_open", function() clickEl(eq and eq.craftingBtn) end, 4000)
step("crafting_close", function()
	local win = ISEntityUI and ISEntityUI.GetWindowInstance and ISEntityUI.GetWindowInstance(0, "HandcraftWindow")
	P.emit("crafting_window", { present = win ~= nil, close = win and win.closeButton ~= nil })
	if win and win.closeButton then clickEl(win.closeButton) elseif win then win:close() end
end, 2000)
step("health_open", function() clickEl(eq and eq.healthBtn) end, 3000)
step("health_tab", function()
	local info = eq and eq.infopanel
	local panel = info and info.panel
	if panel and panel.viewList and #panel.viewList >= 2 then
		local x0 = panel:getAbsoluteX()
		for dx = 0, panel:getWidth(), 3 do
			if panel:getTabIndexAtX(dx) == 2 then move(x0 + dx + 6, panel:getAbsoluteY() + panel.tabHeight / 2) P.waitMs(300) P.click(1) break end
		end
	end
end, 2000)
step("health_close", function() clickEl(eq and eq.healthBtn) end, 2000)

-- a moodle (hunger) and the pointer over it
step("moodle_set", function()
	local ok = pcall(function() player:getStats():set(CharacterStat.HUNGER, 0.5) end)
	if not ok then pcall(function() player:getStats():setHunger(0.5) end) end
end, 4000)
step("moodle_hover", function()
	local ui = UIManager.getMoodleUI and UIManager.getMoodleUI(0)
	if ui then move(ui:getAbsoluteX() + 16, ui:getAbsoluteY() + 16) end
	P.emit("moodle", { present = ui ~= nil, x = ui and ui:getAbsoluteX(), y = ui and ui:getAbsoluteY() })
end, 2500)

-- the speed buttons
local sc = UIManager.getSpeedControls()
P.emit("speed", { present = sc ~= nil, x = sc and sc:getAbsoluteX(), y = sc and sc:getAbsoluteY(), w = sc and sc:getWidth(), h = sc and sc:getHeight() })
P.shot("speed_controls")
local function speedClick(slot)
	if sc then
		local x, y, w, h = sc:getAbsoluteX(), sc:getAbsoluteY(), sc:getWidth(), sc:getHeight()
		move(x + w * (slot - 0.5) / 5, y + h / 2) P.waitMs(300) P.click(1)
	end
end
step("speed_click_1", function() speedClick(1) end, 2000)
step("speed_click_2", function() speedClick(2) end, 2000)
step("speed_click_3", function() speedClick(3) end, 2000)
step("speed_click_back", function() speedClick(2) end, 2000)

-- a dialog and a text box made by the shipped Lua, the buttons clicked with the mouse
step("dialog_open", function()
	local d = ISModalDialog:new(getCore():getScreenWidth() / 2 - 150, getCore():getScreenHeight() / 2 - 60, 300, 120, "audio trace dialog", true, nil, nil, 0)
	d:initialise()
	d:addToUIManager()
	keep.dialog = d
end, 2000)
step("dialog_yes", function()
	local d = keep.dialog
	if d and d.yes then clickEl(d.yes) end
end, 2000)
step("text_box_open", function()
	local box = ISTextBox:new(300, 200, 400, 140, "audio trace text box", "", nil, function() end)
	box:initialise()
	box:addToUIManager()
	keep.box = box
end, 1500)
step("type_text", function() P.type("sound") end, 1500)
step("text_box_ok", function()
	local box = keep.box
	if box and box.yes then clickEl(box.yes) end
end, 2000)

-- the map window: opened by its HUD button, closed by ESC
step("map_open", function() if eq and eq.mapBtn then clickEl(eq.mapBtn) end end, 5000)
P.shot("map_open")
step("map_close_esc", function() P.key("esc") end, 3000)

-- the pause menu
step("esc_pause", function() P.key("esc") end, 4000)
P.shot("pause_menu")
-- the pause menu is the main screen again: a pointer over its entries, OPTIONS and back
local main = MainScreen and MainScreen.instance
step("pause_hover", function()
	local seen = 0
	if main and main.bottomPanel then
		for _, child in pairs(main.bottomPanel:getChildren()) do
			if child.fade and child:getIsVisible() and seen < 2 then moveTo(child) P.waitMs(700) seen = seen + 1 end
		end
	end
	P.emit("pause_menu", { entries_hovered = seen })
end, 1500)
step("pause_click_options", function() if main and main.optionsOption and main.optionsOption:getIsVisible() then clickEl(main.optionsOption) end end, 3000)
step("pause_options_back", function()
	local mo = main and main.mainOptions
	if mo and mo.backButton and mo.backButton:getIsVisible() then clickEl(mo.backButton) end
end, 3000)
step("esc_resume", function() P.key("esc") end, 3000)
step("world_idle_end", function() end, 3000)
mark("scenario_end")
