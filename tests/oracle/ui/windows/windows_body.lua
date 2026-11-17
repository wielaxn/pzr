-- The body of the window sweep oracle (task WINDOW-SWEEP). It runs on the stock client (through the probe mod, windows_a.lua next to it) and on ours (the driver windows_driver.lua),
-- the same text on both sides, so every difference is a difference of the two games and not of the scripts. Public Lua API only.
-- It plays the creation screens for one description, waits for the world, then opens one window after the other the way the game's own Lua opens it (the entries of CATALOG),
-- and for each: emits the element tree (class, position, size, absolute position, visibility, anchors, colours, text) and takes a picture of the whole screen.
-- The chunk returns function(P, D): P has emit(tag, table), wait(frames), shot(name) and in_game(); D = {name =, profession =, only = {entry names} or nil}.

local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return S(v) end return "err:" .. S(v):sub(1, 100) end

local function press_next(P)
	local main = MainScreen.instance
	local function press(screen)
		if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
	end
	if press(WorldSelect and WorldSelect.instance) then return end
	if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) return end
	if press(MapSpawnSelect and MapSpawnSelect.instance) then return end
	if press(main.charCreationProfession) then return end
	press(main.charCreationMain)
end

local function start_solo()
	local solo = MainScreen.instance.soloScreen
	ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
	solo:setVisible(true)
	solo:onItemClick(solo.panels[1], 0, 0)
	solo:clickPlay()
end

local function pick(list, text, handler, screen)
	for i = 1, #list.items do
		if list.items[i].text == text then list.selected = i handler(screen, list.items[i].item) return true end
	end
	return false
end

local function play_creation(P, D)
	P.wait(60)
	if P.start_solo then P.start_solo() else start_solo() end
	local chosen = false
	for _ = 1, 400 do
		P.wait(20)
		if P.in_game() then return end
		local main = MainScreen.instance
		if not chosen and main.charCreationProfession and main.charCreationProfession:getIsVisible() then
			P.wait(20)
			local screen = main.charCreationProfession
			if D.profession then P.emit("choose_profession", { name = D.profession, found = pick(screen.listboxProf, D.profession, screen.onSelectProf, screen) }) end
			chosen = true
			P.wait(20)
		end
		press_next(P)
	end
end

local function wait_for_world(P)
	for _ = 1, 3000 do
		if P.in_game() and getPlayer() then break end
		P.wait(10)
	end
	P.wait(120)
end

-- ---------------------------------------------------------------- the element tree
local TEXT_KEYS = { "title", "name", "text", "tooltip", "description" }
local COLOUR_KEYS = { "backgroundColor", "borderColor", "textColor", "color" }
local ANCHOR_KEYS = { "anchorLeft", "anchorRight", "anchorTop", "anchorBottom" }
local TREE_LIMIT = 500
local DEPTH_LIMIT = 9

local function colour_text(c)
	if type(c) ~= "table" then return nil end
	return string.format("%.3f,%.3f,%.3f,%.3f", tonumber(c.r) or -1, tonumber(c.g) or -1, tonumber(c.b) or -1, tonumber(c.a) or -1)
end

local function element_row(el, depth, path)
	local row = { path = path, depth = depth, class = S(el.Type or el.type),
		x = try(el.getX, el), y = try(el.getY, el), w = try(el.getWidth, el), h = try(el.getHeight, el),
		ax = try(el.getAbsoluteX, el), ay = try(el.getAbsoluteY, el), visible = try(el.getIsVisible, el) }
	local anchors = {}
	for _, key in ipairs(ANCHOR_KEYS) do anchors[#anchors + 1] = el[key] and "1" or "0" end
	row.anchors = table.concat(anchors)
	for _, key in ipairs(TEXT_KEYS) do local v = el[key] if type(v) == "string" then row[key] = v end end
	for _, key in ipairs(COLOUR_KEYS) do local v = colour_text(el[key]) if v then row[key] = v end end
	local textures = {}
	for key, value in pairs(el) do
		if type(value) == "userdata" and type(key) == "string" then
			local ok, wide = pcall(function() return value:getWidth() end)
			local ok_high, high = pcall(function() return value:getHeight() end)
			local ok_name, name = pcall(function() return value:getName() end)
			if ok and ok_high then textures[#textures + 1] = key .. "=" .. (ok_name and S(name) or "?") .. ":" .. S(wide) .. "x" .. S(high) end
		end
	end
	if #textures > 0 then table.sort(textures) row.textures = table.concat(textures, "|") end
	if type(el.font) ~= "nil" then row.font = S(el.font) end
	if type(el.scrollwidth) == "number" then row.scrollwidth = el.scrollwidth end
	if el.items and type(el.items) == "table" then
		local texts = {}
		for i, item in ipairs(el.items) do if i > 40 then break end texts[#texts + 1] = S(item.text) end
		row.items = table.concat(texts, "|")
	end
	return row
end

local function sorted_children(el)
	local list = {}
	if type(el.children) == "table" then
		for key, child in pairs(el.children) do if type(child) == "table" then list[#list + 1] = { key = tonumber(key) or 0, child = child } end end
	end
	table.sort(list, function(a, b) return a.key < b.key end)
	return list
end

local function walk(P, tag, el, depth, path, count)
	if count[1] >= TREE_LIMIT or depth > DEPTH_LIMIT then return end
	count[1] = count[1] + 1
	P.emit(tag .. "_element", element_row(el, depth, path))
	for index, entry in ipairs(sorted_children(el)) do walk(P, tag, entry.child, depth + 1, path .. "/" .. index, count) end
end

local function dump_window(P, name, root)
	if type(root) ~= "table" then P.emit(name .. "_missing", { root = S(root) }) return false end
	walk(P, name, root, 0, "0", { 0 })
	return true
end

-- every plain field of a Lua table (numbers, strings, booleans) and the kind of the others, sorted
local function field_summary(tbl)
	local rows = {}
	for key, value in pairs(tbl) do
		if type(key) == "string" then
			local kind = type(value)
			if kind == "number" or kind == "string" or kind == "boolean" then rows[#rows + 1] = key .. "=" .. S(value):sub(1, 60) else rows[#rows + 1] = key .. ":" .. kind end
		end
	end
	table.sort(rows)
	return rows
end

-- ---------------------------------------------------------------- finding things
local function find_child(el, predicate, depth)
	depth = depth or 0
	if depth > DEPTH_LIMIT then return nil end
	for _, entry in ipairs(sorted_children(el)) do
		if predicate(entry.child) then return entry.child end
		local deeper = find_child(entry.child, predicate, depth + 1)
		if deeper then return deeper end
	end
	return nil
end

local function click(button)
	if button.onclick then button.onclick(button.target, button, button.onClickArg1, button.onClickArg2, button.onClickArg3, button.onClickArg4) end
end

local function info_panel_view(name)
	local window = getPlayerInfoPanel(0)
	window:removeFromUIManager()
	window:addToUIManager()
	window:setVisible(true)
	window.panel:activateView(name)
	for _, view in ipairs(window.panel.viewList) do if view.name == name then return window, view.view end end
	return window, nil
end

local function plain_window(width, height, populate)
	local window = ISCollapsableWindow:new(120, 120, width, height)
	window:initialise()
	window:addToUIManager()
	local ok, why = pcall(populate, window)
	if not ok then window:removeFromUIManager() error(why, 0) end
	return window
end

-- ---------------------------------------------------------------- the catalog: one entry per window; open() returns the root element, close(root) puts it away
local CATALOG = {}
local function entry(name, open, close) CATALOG[#CATALOG + 1] = { name = name, open = open, close = close } end

local function remove_root(root) if root and root.removeFromUIManager then root:removeFromUIManager() end end

entry("hud", function() return ISEquippedItem and ISEquippedItem.instance end, function() end)

entry("fitness", function()
	local _, health = info_panel_view("Health")
	local button = find_child(health, function(c) return c.title == getText("ContextMenu_Fitness") or c.title == "Exercise" end)
	click(button)
	return ISFitnessUI.instance and ISFitnessUI.instance[1]
end, remove_root)

for _, tab in ipairs({ "Health", "Protection", "Temperature", "Clothing", "Info", "Skills" }) do
	entry("tab_" .. tab, function() local window = info_panel_view(tab) return window end, function(window) window:setVisible(false) end)
end

local function expanded(pane)
	pane:setVisible(true)
	if pane.isCollapsed and pane.collapseButton then click(pane.collapseButton) end
	return pane
end

entry("inventory", function() return expanded(getPlayerInventory(0)) end, function() end)
entry("loot", function() return expanded(getPlayerLoot(0)) end, function() end)

entry("handcraft", function()
	if ISEntityUI and ISEntityUI.OpenHandcraftWindow then ISEntityUI.OpenHandcraftWindow(getPlayer(), nil) end
	return ISHandcraftWindow and ISHandcraftWindow.instance or (ISEntityUI and ISEntityUI.players and ISEntityUI.players[0] and ISEntityUI.players[0].windows and next(ISEntityUI.players[0].windows) and select(2, next(ISEntityUI.players[0].windows)))
end, remove_root)

entry("world_map", function()
	ISWorldMap.ShowWorldMap(0)
	return ISWorldMap_instance
end, function() if ISWorldMap and ISWorldMap.HideWorldMap then ISWorldMap.HideWorldMap(0) end end)

entry("context_menu", function()
	local menu = ISContextMenu.get(0, 400, 300)
	menu:addOption("First option", nil, function() end)
	local second = menu:addOption("Second option, a longer one", nil, function() end)
	second.notAvailable = true
	local sub = menu:addOption("With a submenu", nil, nil)
	local subMenu = ISContextMenu:getNew(menu)
	menu:addSubMenu(sub, subMenu)
	subMenu:addOption("Inner one", nil, function() end)
	menu:addOption("Last", nil, function() end)
	return menu
end, function(menu) if menu then menu:closeAll() end end)

entry("modal_dialog", function()
	local modal = ISModalDialog:new(300, 200, 360, 130, "A question for the player?", true, nil, function() end)
	modal:initialise()
	modal:addToUIManager()
	return modal
end, remove_root)

entry("text_box", function()
	local box = ISTextBox:new(300, 200, 320, 140, "Name the thing:", "default", nil, function() end)
	box:initialise()
	box:addToUIManager()
	return box
end, remove_root)

entry("rich_text_modal", function()
	local modal = ISModalRichText:new(300, 150, 420, 240, "Some <LINE> rich text <LINE> in a modal.", true)
	modal:initialise()
	modal:addToUIManager()
	return modal
end, remove_root)

entry("tooltip", function()
	local tip = ISToolTip:new()
	tip:initialise()
	tip:addToUIManager()
	tip:setName("A tooltip title")
	tip.description = "Description line one <LINE> line two <LINE> line three."
	tip:setVisible(true)
	tip:setX(500)
	tip:setY(300)
	return tip
end, remove_root)

entry("item_tooltip", function()
	local item = getPlayer():getInventory():AddItem("Base.Axe")
	local tip = ISToolTipInv:new(item)
	tip:initialise()
	tip:setVisible(true)
	tip:setX(500)
	tip:setY(300)
	tip:addToUIManager()
	tip.item = item
	return tip
end, remove_root)

entry("gallery_buttons", function()
	return plain_window(420, 260, function(window)
		window:addChild(ISButton:new(10, 30, 100, 25, "Button one", nil, function() end))
		window:addChild(ISButton:new(120, 30, 140, 25, "A longer title", nil, function() end))
		window:addChild(ISLabel:new(10, 70, 18, "Label text", 1, 1, 1, 1, UIFont.Small, true))
		window:addChild(ISLabel:new(10, 95, 18, "Medium label", 1, 0.8, 0.3, 1, UIFont.Medium, true))
		local ticks = ISTickBox:new(10, 130, 150, 20, "", nil, nil)
		ticks:initialise()
		ticks:addOption("First tick")
		ticks:addOption("Second tick")
		window:addChild(ticks)
	end)
end, remove_root)

entry("gallery_lists", function()
	return plain_window(420, 300, function(window)
		local list = ISScrollingListBox:new(10, 30, 200, 160)
		list:initialise()
		list:instantiate()
		list.itemheight = 22
		list.font = UIFont.Small
		list.drawBorder = true
		window:addChild(list)
		for i = 1, 12 do list:addItem("Row number " .. i, i) end
		local entryBox = ISTextEntryBox:new("typed text", 220, 30, 150, 24)
		entryBox:initialise()
		entryBox:instantiate()
		window:addChild(entryBox)
		local combo = ISComboBox:new(220, 70, 150, 24, nil, nil)
		combo:initialise()
		combo:addOption("first")
		combo:addOption("second")
		window:addChild(combo)
		local rich = ISRichTextPanel:new(220, 110, 180, 100)
		rich:initialise()
		rich:instantiate()
		rich.autosetheight = false
		rich:setText("Rich <LINE> text <RGB:1,0,0> red <RGB:1,1,1> white")
		rich.background = true
		window:addChild(rich)
		rich:paginate()
	end)
end, remove_root)

entry("gallery_tabs", function()
	return plain_window(420, 260, function(window)
		local tabs = ISTabPanel:new(10, 30, 400, 200)
		tabs:initialise()
		tabs:setAnchorRight(true)
		tabs:setAnchorBottom(true)
		window:addChild(tabs)
		local one = ISPanel:new(0, 0, 400, 150)
		one:initialise()
		tabs:addView("First", one)
		local two = ISPanel:new(0, 0, 400, 150)
		two:initialise()
		tabs:addView("Second tab", two)
	end)
end, remove_root)

entry("gallery_alpha", function()
	return plain_window(460, 300, function(window)
		local back = ISPanel:new(10, 30, 440, 120)
		back:initialise()
		back.backgroundColor = { r = 1, g = 1, b = 1, a = 1 }
		window:addChild(back)
		for index, alpha in ipairs({ 0.25, 0.5, 0.75, 1 }) do
			local panel = ISPanel:new(10 + (index - 1) * 105, 10, 95, 60)
			panel:initialise()
			panel.backgroundColor = { r = 0, g = 0, b = 0, a = alpha }
			panel.borderColor = { r = 1, g = 0, b = 0, a = alpha }
			back:addChild(panel)
			local inner = ISPanel:new(10, 10, 40, 30)
			inner:initialise()
			inner.backgroundColor = { r = 0, g = 0.6, b = 0, a = 0.5 }
			panel:addChild(inner)
		end
		local faded = ISPanel:new(10, 160, 200, 100)
		faded:initialise()
		faded.backgroundColor = { r = 0.2, g = 0.2, b = 0.8, a = 0.8 }
		window:addChild(faded)
		faded:instantiate()
		local label = ISLabel:new(10, 10, 18, "Half faded label", 1, 1, 1, 1, UIFont.Small, true)
		faded:addChild(label)
		local picture = ISImage:new(230, 170, 64, 64, getTexture("media/ui/BugIcon.png"))
		picture:initialise()
		picture.alpha = 0.5
		window:addChild(picture)
		local drawn = ISPanel:new(310, 160, 140, 100)
		drawn:initialise()
		drawn.render = function(self)
			self:drawRect(0, 0, 70, 100, 0.5, 1, 1, 1)
			self:drawRect(10, 10, 100, 20, 0.5, 1, 0, 0)
			self:drawRectBorder(5, 40, 120, 30, 0.5, 0, 1, 0)
			self:drawTextureScaled(getTexture("media/ui/BugIcon.png"), 90, 70, 32, 28, 0.5, 1, 1, 1)
			self:drawText("drawn text", 10, 75, 0, 1, 1, 0.5, UIFont.Small)
		end
		window:addChild(drawn)
	end)
end, remove_root)

entry("gallery_resize", function()
	local window = plain_window(300, 200, function(w)
		local panel = ISPanel:new(10, 30, 280, 160)
		panel:initialise()
		panel:setAnchorRight(true)
		panel:setAnchorBottom(true)
		w:addChild(panel)
		local corner = ISButton:new(190, 130, 90, 25, "Corner", nil, function() end)
		corner:setAnchorLeft(false)
		corner:setAnchorTop(false)
		corner:setAnchorRight(true)
		corner:setAnchorBottom(true)
		panel:addChild(corner)
	end)
	window:setWidth(450)
	window:setHeight(320)
	return window
end, remove_root)

entry("inventory_context", function()
	local menu = ISContextMenu.get(0, 200, 200)
	local inventory = getPlayerInventory(0)
	local items = inventory.inventoryPane and inventory.inventoryPane.itemslist
	if inventory.inventoryPane and ISInventoryPaneContextMenu and items and items[1] then
		pcall(ISInventoryPaneContextMenu.createMenu, 0, false, { items[1] }, 200, 200)
		return ISContextMenu.instance and ISContextMenu.instance.instanceMap and ISContextMenu.instance.instanceMap[1] or menu
	end
	return menu
end, function(menu) if menu and menu.closeAll then menu:closeAll() end end)

-- ---------------------------------------------------------------- the screen behind a window, the same on both sides
-- The world behind a window differs between two games (another house, another weather), so a picture of a window is taken over a plain pattern of bars: a window added after
-- the cover is drawn over it, and a window that was there before is brought to the top.
local COVER_BARS = { { 1, 0, 0 }, { 0, 1, 0 }, { 0, 0, 1 }, { 1, 1, 1 }, { 0, 0, 0 }, { 0.5, 0.5, 0.5 }, { 1, 1, 0 }, { 0, 1, 1 }, { 1, 0, 1 }, { 0.25, 0.25, 0.25 } }
local BAR_WIDTH = 128

local function make_cover()
	local cover = ISPanel:new(0, 0, getCore():getScreenWidth(), getCore():getScreenHeight())
	cover:initialise()
	cover.render = function(self)
		for index, colour in ipairs(COVER_BARS) do self:drawRect((index - 1) * BAR_WIDTH, 0, BAR_WIDTH, self:getHeight(), 1, colour[1], colour[2], colour[3]) end
		for y = 0, self:getHeight(), 40 do self:drawRect(0, y, self:getWidth(), 2, 1, 0.8, 0.8, 0.8) end
	end
	cover:addToUIManager()
	return cover
end

local function raise(root)
	if root == nil then return end
	local ok = pcall(function() root:bringToTop() end)
	if not ok then pcall(function() root:BringToTop(root) end) end
end

-- ---------------------------------------------------------------- the root list
local function root_keys()
	local keys, rows = {}, {}
	local roots = UIManager.getUI()
	for i = 0, roots:size() - 1 do
		local el = roots:get(i)
		local row = S(el:getClass()) .. "@" .. try(el.getX, el) .. "," .. try(el.getY, el) .. " " .. try(el.getWidth, el) .. "x" .. try(el.getHeight, el) .. " v=" .. try(el.isVisible, el)
		keys[row] = el
		rows[#rows + 1] = row
	end
	return keys, rows
end

local function emit_roots(P, tag)
	local _, rows = root_keys()
	P.emit(tag, rows)
end

-- the visible roots that were not visible in `before`
local function new_roots(before)
	local now, _ = root_keys()
	local fresh = {}
	for row, el in pairs(now) do
		if string.find(row, "v=true", 1, true) and not before[row] then fresh[#fresh + 1] = { row = row, el = el } end
	end
	table.sort(fresh, function(a, b) return a.row < b.row end)
	return fresh
end

-- ---------------------------------------------------------------- flows done with the mouse, as the player does them
local function centre_of(el) return el:getAbsoluteX() + el:getWidth() / 2, el:getAbsoluteY() + el:getHeight() / 2 end

local function click_element(P, el)
	local x, y = centre_of(el)
	P.mouse(x, y)
	P.wait(10)
	P.click(1)
	P.wait(40)
end

local function hud_button(index) return sorted_children(ISEquippedItem.instance)[index].child end

-- The HUD buttons, each pressed with the mouse; the windows that came are dumped and shown over the cover; a second press puts them away.
local HUD_BUTTONS = { { 3, "inventory_button" }, { 4, "health_button" }, { 5, "crafting_button" }, { 6, "building_button" }, { 7, "stove_button" }, { 9, "search_button" }, { 10, "animals_button" }, { 11, "map_button" } }

local function press_hud_button(P, index, name)
	local button = hud_button(index)
	local before = root_keys()
	click_element(P, button)
	local fresh = new_roots(before)
	P.emit(name .. "_open", { ok = #fresh > 0, count = #fresh })
	local cover = make_cover()
	for _, item in ipairs(fresh) do raise(item.el) end
	P.wait(10)
	for number, item in ipairs(fresh) do
		P.emit(name .. "_root", { n = number, row = item.row })
		local ok, lua_table = pcall(function() return item.el:getTable() end)
		if ok and type(lua_table) == "table" then dump_window(P, name .. "_w" .. number, lua_table) end
	end
	P.shot(name)
	cover:removeFromUIManager()
	P.wait(5)
	click_element(P, button)
	P.wait(20)
	P.mouse(900, 600)
	P.wait(10)
end

local function hud_buttons(P)
	for _, entry_row in ipairs(HUD_BUTTONS) do press_hud_button(P, entry_row[1], entry_row[2]) end
end

-- The health button, then the Exercise button, then the mouse over the body: the player's own way to the Fitness window.
local HEALTH_HOVERS = { { 60, 60 }, { 90, 200 }, { 110, 300 }, { 330, 60 } }

local function health_and_fitness_by_mouse(P)
	click_element(P, hud_button(4))
	local window = getPlayerInfoPanel(0)
	local health = nil
	for _, view in ipairs(window.panel.viewList) do if view.name == "Health" then health = view.view end end
	P.emit("health_by_mouse", { visible = S(window:getIsVisible()), active = S(window.panel.activeView and window.panel.activeView.name) })
	local cover = make_cover()
	raise(window)
	P.wait(20)
	for number, spot in ipairs(HEALTH_HOVERS) do
		P.mouse(window:getAbsoluteX() + spot[1], window:getAbsoluteY() + spot[2])
		P.wait(30)
		P.shot("health_hover" .. number)
	end
	dump_window(P, "health_by_mouse", window)
	for _, child in ipairs(sorted_children(health)) do P.emit("health_fields_" .. S(child.child.Type), field_summary(child.child)) end
	P.emit("health_fields_panel", field_summary(health))
	local exercise = find_child(health, function(c) return c.title == "Exercise" end)
	click_element(P, exercise)
	local root = ISFitnessUI.instance and ISFitnessUI.instance[1]
	P.emit("fitness_mouse_open", { ok = root ~= nil })
	dump_window(P, "fitness_mouse", root)
	P.shot("fitness_mouse")
	P.mouse(root and (root:getAbsoluteX() + 100) or 640, root and (root:getAbsoluteY() + 100) or 360)
	P.wait(30)
	P.shot("fitness_mouse_hover")
	if root then root:removeFromUIManager() ISFitnessUI.instance[1] = nil end
	cover:removeFromUIManager()
	P.wait(5)
	click_element(P, hud_button(4))
	P.mouse(900, 600)
	P.wait(20)
end

-- one element whose callbacks fail while others around it work: does the rest still draw, update and answer
local function failing_panel(x, y, colour, failing)
	local panel = ISPanel:new(x, y, 160, 100)
	panel:initialise()
	panel:addToUIManager()
	panel.backgroundColor = { r = colour[1], g = colour[2], b = colour[3], a = 1 }
	panel.counts = { update = 0, prerender = 0, render = 0 }
	local base = ISPanel
	panel.update = function(self) self.counts.update = self.counts.update + 1 if failing == "update" then error("update fails") end end
	panel.prerender = function(self) self.counts.prerender = self.counts.prerender + 1 base.prerender(self) if failing == "prerender" then error("prerender fails") end end
	panel.render = function(self)
		self.counts.render = self.counts.render + 1
		self:drawText("panel " .. S(failing), 8, 8, 1, 1, 1, 1, UIFont.Small)
		if failing == "render" then
			self:setStencilRect(0, 0, 60, 40)
			error("render fails after a clip was set")
		end
		if failing == "render_paired" then
			self:setStencilRect(0, 0, 60, 40)
			self:clearStencilRect()
			error("render fails after the clip was cleared")
		end
	end
	return panel
end

local function error_isolation(P)
	local panels = {
		failing_panel(400, 80, { 0.6, 0, 0 }, "prerender"),
		failing_panel(500, 120, { 0, 0.6, 0 }, nil),
		failing_panel(700, 80, { 0, 0, 0.6 }, "update"),
		failing_panel(400, 300, { 0.6, 0, 0.6 }, "render_paired"),
		failing_panel(700, 320, { 0, 0.6, 0.6 }, nil),
		failing_panel(560, 460, { 0.6, 0.6, 0 }, "render"),
	}
	P.wait(20)
	local counts = {}
	for i, panel in ipairs(panels) do counts[#counts + 1] = i .. ":" .. panel.counts.update .. "/" .. panel.counts.prerender .. "/" .. panel.counts.render end
	P.emit("error_isolation_counts", counts)
	P.shot("error_isolation")
	for _, panel in ipairs(panels) do panel:removeFromUIManager() end
	P.wait(20)
	P.shot("error_isolation_after")
end

-- ---------------------------------------------------------------- the run
local function names_matching(pattern)
	local names = {}
	for key, value in pairs(_G) do
		if type(key) == "string" and string.match(key, pattern) and type(value) == "table" then names[#names + 1] = key end
	end
	table.sort(names)
	return names
end

local function text_probes(P)
	local manager = getTextManager()
	local rows = {}
	for _, font in ipairs({ "Small", "Medium", "Large", "Massive", "Code", "MainMenu1", "MainMenu2" }) do
		local f = UIFont[font]
		rows[#rows + 1] = font .. ":h=" .. try(manager.getFontHeight, manager, f) .. ",w(Squats)=" .. try(manager.MeasureStringX, manager, f, "Squats") .. ",w(Push-ups)=" .. try(manager.MeasureStringX, manager, f, "Push-ups")
			.. ",w(Overall Body Status)=" .. try(manager.MeasureStringX, manager, f, "Overall Body Status")
	end
	P.emit("text_measures", rows)
	P.emit("text_args", {
		stiffness = try(getText, "IGUI_StiffnessIn", 3, 7), stiffnessText = try(getText, "IGUI_StiffnessIn", "a", "b"), need = try(getText, "IGUI_FitnessNeedItem", "Dumbbell"),
		one = try(getText, "IGUI_Fitness_ArmsStiffness"), time = try(getText, "IGUI_FitnessTime"), regularity = try(getText, "IGUI_FitnessRegularity"), exercise = try(getText, "ContextMenu_Fitness"),
		ok = try(getText, "UI_Ok"), displayName = try(getItemDisplayName, "Dumbbell"), axeName = try(getItemDisplayName, "Base.Axe"), axeShort = try(getItemDisplayName, "Axe"),
		itemNameOfAxe = try(function() return getScriptManager():getItem("Base.Axe"):getDisplayName() end),
	})
	local player = getPlayer()
	local fitness = player:getFitness()
	P.emit("fitness_values", {
		timerArms = try(fitness.getCurrentExeStiffnessTimer, fitness, "arms"), incArms = try(fitness.getCurrentExeStiffnessInc, fitness, "arms"),
		timerLegs = try(fitness.getCurrentExeStiffnessTimer, fitness, "legs"), incLegs = try(fitness.getCurrentExeStiffnessInc, fitness, "legs"),
		regularity = try(fitness.getRegularity, fitness, "squats"), timerAbs = try(fitness.getCurrentExeStiffnessTimer, fitness, "abs"), incAbs = try(fitness.getCurrentExeStiffnessInc, fitness, "abs"),
		regularityPushups = try(fitness.getRegularity, fitness, "pushups"), regularityMapSize = try(function() return fitness:getRegularityMap():size() end),
		regularityMapKeys = try(function() local t = {} local map = fitness:getRegularityMap() for _, k in ipairs({ "squats", "pushups", "situps", "burpees", "barbellcurl", "dumbbellpress", "bicepscurl" }) do t[#t + 1] = k .. "=" .. S(map:get(k)) end return table.concat(t, ",") end),
		currentExe = try(fitness.getCurrentExe, fitness),
	})
	local exercises = {}
	if FitnessExercises and FitnessExercises.exercisesType then
		for key, data in pairs(FitnessExercises.exercisesType) do
			exercises[#exercises + 1] = S(key) .. ":item=" .. S(type(data) == "table" and data.item) .. ",stiffness=" .. S(type(data) == "table" and data.stiffness) .. ",name=" .. S(type(data) == "table" and data.name)
				.. ",displayName=" .. try(function() return getItemDisplayName(data.item) end)
		end
		table.sort(exercises)
	end
	P.emit("exercises", exercises)
	local parts = player:getBodyDamage():getBodyParts()
	local names = {}
	for i = 0, parts:size() - 1 do
		local part = parts:get(i)
		names[#names + 1] = S(part:getType()) .. "=" .. try(BodyPartType.getDisplayName, part:getType()) .. "/" .. try(part.getHealth, part)
	end
	P.emit("body_parts", names)
end

local NO_COVER = { hud = true }
-- where the mouse rests while a window is looked at: over nothing
local MOUSE_REST = { 1200, 700 }

local function run_entry(P, item)
	P.mouse(MOUSE_REST[1], MOUSE_REST[2])
	local before = root_keys()
	local cover = (not NO_COVER[item.name]) and make_cover() or nil
	local ok, root = pcall(item.open)
	if not ok then
		P.emit(item.name .. "_open", { ok = false, error = S(root):sub(1, 300) })
		if cover then cover:removeFromUIManager() end
		return
	end
	if cover then raise(root) end
	P.wait(40)
	P.emit(item.name .. "_open", { ok = true, root = S(root and root.Type) })
	dump_window(P, item.name, root)
	P.shot(item.name)
	local closed, why = pcall(item.close, root)
	if not closed then P.emit(item.name .. "_close", { ok = false, error = S(why):sub(1, 300) }) end
	if cover then cover:removeFromUIManager() end
	P.wait(20)
end

local function entry_named(name) for _, item in ipairs(CATALOG) do if item.name == name then return item end end end

return function(P, D)
	play_creation(P, D)
	wait_for_world(P)
	P.emit("start", { name = D.name })
	P.emit("size", { w = getCore():getScreenWidth(), h = getCore():getScreenHeight() })
	P.emit("classes", names_matching("^IS"))
	emit_roots(P, "roots_at_start")
	text_probes(P)
	P.shot("start")
	if not D.only or D.only.error_isolation then error_isolation(P) end
	if not D.only or D.only.health_by_mouse then health_and_fitness_by_mouse(P) end
	if not D.only or D.only.hud_buttons then hud_buttons(P) end
	for _, item in ipairs(CATALOG) do
		if not D.only or D.only[item.name] then run_entry(P, item) end
	end
	if not D.only or D.only.fitness then
		local second = entry_named("fitness")
		second.name = "fitness_again"
		run_entry(P, second)
	end
	emit_roots(P, "roots_at_end")
	P.done()
end
