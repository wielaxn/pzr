-- Driver of the harness tools/parity/client_window/pick_zoom_window.py (copied from right_click_driver.lua: the same play and stand commands): it plays the creation screens of the client's menu to the loading screen with the Lua's own
-- calls, notes the stages of the game in the file pick_zoom.log of the cache's Lua folder, and answers the harness's commands in pick_zoom_cmd.txt of the same folder:
-- `play` (start the game), `stand_door` (the played character stands beside the door of the house at 10722, 10275, the door is unlocked and shut; the pixel of the
-- door on the screen is noted as `door_at X Y`) and `menu_state` (the entries of the world menu on the screen are noted as `menu NAME|NAME|...`, nested entries in
-- brackets, or `menu none`). The harness itself clicks with real X input. Public Lua API only.

local COMMAND_FILE = "pick_zoom_cmd.txt"
local LOG_FILE = "pick_zoom.log"
local POLL_EVERY = 30        -- frames between looks at the command file
local PRESS_EVERY = 20       -- frames between presses of the screens' NEXT button
local PRESSES = 10
local ACTION_TIME = 50       -- the time the wear and take-off actions are given

local function note(text)
	local writer = getFileWriter(LOG_FILE, true, true)
	writer:write(text .. "\n")
	writer:close()
end

local function command()
	local reader = getFileReader(COMMAND_FILE, false)
	if not reader then return nil end
	local line = reader:readLine()
	reader:close()
	return line
end

local function clear_command()
	local writer = getFileWriter(COMMAND_FILE, true, false)
	writer:write("")
	writer:close()
end

local function start_solo()
	local solo = MainScreen.instance.soloScreen
	ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
	solo:setVisible(true)
	solo:onItemClick(solo.panels[1], 0, 0)
	solo:clickPlay()
end

local function press_next()
	local main = MainScreen.instance
	local function press(screen)
		if screen and screen.getIsVisible and screen:getIsVisible() then
			screen:onOptionMouseDown({ internal = "NEXT" })
			return true
		end
	end
	if press(WorldSelect and WorldSelect.instance) then return end
	if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) return end
	if press(MapSpawnSelect and MapSpawnSelect.instance) then return end
	if press(main.charCreationProfession) then return end
	press(main.charCreationMain)
end

local state, frames, presses = "menu", 0, 0
local arrive_at = nil
note("menu")

Events.OnFETick.Add(function()
	frames = frames + 1
	if state == "menu" and frames % POLL_EVERY == 0 and command() == "play" then
		clear_command()
		start_solo()
		state, presses = "screens", 0
		note("screens")
	elseif state == "screens" and frames % PRESS_EVERY == 0 and presses < PRESSES then
		press_next()
		presses = presses + 1
	end
end)

Events.OnPreMapLoad.Add(function() state = "loading" note("loading") end)
Events.OnSave.Add(function() note("build_done") end)

Events.OnCreatePlayer.Add(function(_, player)
	state, frames = "game", 0
	note(string.format("in_game %.2f %.2f", player:getX(), player:getY()))
end)
local DOOR_X, DOOR_Y = 10722, 10275
local ARRIVE_TICKS = 30      -- the ticks the world is given to load the squares round the door after the character is put there

local function door()
	local square = getCell():getGridSquare(DOOR_X, DOOR_Y, 0)
	if not square then return nil end
	local objects = square:getObjects()
	for i = 0, objects:size() - 1 do
		if instanceof(objects:get(i), "IsoDoor") then return objects:get(i) end
	end
end

-- the game starts at a place of its own choosing: the character is put beside the door first and the world given a moment to load there
local function go_to_the_door()
	local player = getSpecificPlayer(0)
	player:setX(DOOR_X + 0.5)
	player:setY(DOOR_Y - 0.5)
end

local function stand_at_the_door()
	local player = getSpecificPlayer(0)
	local d = door()
	if not d then note("door_missing") return end
	-- the character window the game starts with covers the middle of the screen: it is shut so that the click reaches the world
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local t = ui:get(i):getTable()
		if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
	end
	d:setKeyId(4242)
	d:setLockedByKey(false)
	d:setLocked(false)
	if d:IsOpen() then d:ToggleDoorSilent() end
	player:setX(10722.5)
	player:setY(10274.5)
	local sx, sy = ISCoordConversion.ToScreen(10722.5, 10275.0, 0.5)
	note(string.format("door_at %.0f %.0f", sx, sy))
end

local function names(menu, depth)
	local out = {}
	for i = 1, (menu.numOptions or 1) - 1 do
		local option = menu.options[i]
		local text = tostring(option.name)
		if option.subOption and depth < 3 then text = text .. "[" .. names(menu:getSubMenu(option.subOption), depth + 1) .. "]" end
		out[#out + 1] = text
	end
	return table.concat(out, "|")
end

local function menu_state()
	local menu = getPlayerContextMenu(0)
	if menu and menu:getIsVisible() and (menu.numOptions or 1) > 1 then
		note(string.format("menu_box %.0f %.0f %.0f %.0f alpha=%s visible=%s parent=%s", menu:getAbsoluteX(), menu:getAbsoluteY(), menu:getWidth(), menu:getHeight(), tostring(menu.backgroundColor and menu.backgroundColor.a), tostring(menu:isVisible()), tostring(menu.parent)))
		note("menu " .. names(menu, 0))
	else
		note("menu none")
	end
end


-- `health_at` notes the pixel of the equipment bar's health button, `ui_state` notes the interface's root list (`ui N: TYPE:visible,...`) and the first player's
-- context menu state, `ground_at` notes a pixel of open ground two squares from the door.
local function health_button_at()
	local bar = ISEquippedItem and ISEquippedItem.instance
	local button = bar and bar.healthBtn
	if not button then note("health_missing") return end
	note(string.format("health_at %.0f %.0f", button:getAbsoluteX() + button:getWidth() / 2, button:getAbsoluteY() + button:getHeight() / 2))
end

-- `panel_at` notes the character window's absolute place and size (`panel_at X Y W H`), or `panel_missing`: its tab strip is 28 pixels below its top, and the window
-- moves when a tab makes it taller than the screen.
local function panel_place()
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local element = ui:get(i)
		local t = element:getTable()
		if t and t.Type == "ISCharacterInfoWindow" then
			note(string.format("panel_at %.0f %.0f %.0f %.0f", element:getAbsoluteX(), element:getAbsoluteY(), element:getWidth(), element:getHeight()))
			return
		end
	end
	note("panel_missing")
end

local function ui_state()
	local ui = UIManager.getUI()
	local out = {}
	for i = 0, ui:size() - 1 do
		local element = ui:get(i)
		local t = element:getTable()
		out[#out + 1] = string.format("%s:%s", (t and t.Type) or "?", tostring(element:isVisible()))
	end
	note("ui " .. ui:size() .. ": " .. table.concat(out, ","))
end

-- `open_inventory` opens the player's inventory page, expanded and pinned open, the way the inventory tests open it; `item_at` then notes the pixel of its first row.
local function open_inventory()
	getPlayerInventory(0):setVisible(true)
	getPlayerInventory(0):setPinned()
	getPlayerInventory(0):refreshBackpacks()
	note("inventory_open")
end

local function item_pixel()
	local pane = getPlayerInventory(0).inventoryPane
	note(string.format("item_at %.0f %.0f", pane:getAbsoluteX() + 60, pane:getAbsoluteY() + pane.headerHgt + pane.itemHgt / 2))
end

local function ground_pixel()
	local sx, sy = ISCoordConversion.ToScreen(10722.5, 10270.5, 0)
	note(string.format("ground_at %.0f %.0f", sx, sy))
end

Events.OnTick.Add(function()
	frames = frames + 1
	if arrive_at and frames >= arrive_at then
		arrive_at = nil
		stand_at_the_door()
	end
	if state ~= "game" or frames % POLL_EVERY ~= 0 then return end
	local line = command()
	if line == "stand_door" then
		clear_command()
		go_to_the_door()
		arrive_at = frames + ARRIVE_TICKS
	elseif line == "menu_state" then
		clear_command()
		menu_state()
	elseif line == "health_at" then
		clear_command()
		health_button_at()
	elseif line == "ui_state" then
		clear_command()
		ui_state()
	elseif line == "panel_at" then
		clear_command()
		panel_place()
	elseif line == "open_inventory" then
		clear_command()
		open_inventory()
	elseif line == "item_at" then
		clear_command()
		item_pixel()
	elseif line == "ground_at" then
		clear_command()
		ground_pixel()
	end
end)

-- The picks at every zoom (tools/parity/client_window/pick_zoom_window.py): the commands `probe` (notes where the nearest container, a window and the door near the door
-- of the house at 10722, 10275 are and where the player stands), `pick_door X Y` (notes whether the door picker finds the door at that pixel), `zoom_state` (notes the zoom the Lua reads and the player's place) (the
-- character window is shut by `stand_door`). `floor_item` lays a nail beside the player. Every click the world's object events report is noted as `picked KIND X,Y`.
local function find_near(test)
	local player = getSpecificPlayer(0)
	local px, py = math.floor(player:getX()), math.floor(player:getY())
	for r = 0, 12 do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local square = getCell():getGridSquare(px + dx, py + dy, 0)
					if square then
						local objects = square:getObjects()
						for i = 0, objects:size() - 1 do
							if test(objects:get(i)) then return objects:get(i) end
						end
					end
				end
			end
		end
	end
end

local function is_box(o)
	return o:getContainerCount() > 0
end

local function probe()
	local box = find_near(is_box)
	local window = find_near(function(o) return instanceof(o, "IsoWindow") end)
	local d = door()
	local player = getSpecificPlayer(0)
	note(string.format("probe box %d %d window %d %d %s door %d %d player %.4f %.4f %.4f", box:getSquare():getX(), box:getSquare():getY(), window:getSquare():getX(),
		window:getSquare():getY(), tostring(window:getNorth()), d:getSquare():getX(), d:getSquare():getY(), player:getX(), player:getY(), player:getZ()))
end

-- `floor_item` lays one nail on the square north of the player's and notes its square as `floor_item X Y`.
local function floor_item()
	local player = getSpecificPlayer(0)
	local square = getCell():getGridSquare(math.floor(player:getX()), math.floor(player:getY()) - 1, 0)
	for i = square:getWorldObjects():size() - 1, 0, -1 do square:getWorldObjects():get(i):removeFromWorld() end
	square:AddWorldInventoryItem("Base.Nails", 0.5, 0.5, 0)
	note(string.format("floor_item %d %d", square:getX(), square:getY()))
end

-- `open_loot` shows the loot (container) page pinned open and notes the pixel of its first row as `loot_at X Y`.
local function open_loot()
	local page = getPlayerLoot(0)
	page:setVisible(true)
	page:setPinned()
	page:refreshBackpacks()
	local pane = page.inventoryPane
	note(string.format("loot_at %.0f %.0f", pane:getAbsoluteX() + 60, pane:getAbsoluteY() + pane.headerHgt + pane.itemHgt / 2))
end

local function zoom_state()
	local player = getSpecificPlayer(0)
	note(string.format("zoom_state %.4f %.4f %.4f %.4f", getCore():getZoom(0), player:getX(), player:getY(), player:getZ()))
end

local function object_kind(o)
	if instanceof(o, "IsoWindow") then return "window" end
	if instanceof(o, "IsoDoor") then return "door" end
	if o.getContainerCount and o:getContainerCount() > 0 then return "container" end
	return "other"
end

for _, name in ipairs({ "OnObjectLeftMouseButtonDown", "OnObjectRightMouseButtonDown" }) do
	Events[name].Add(function(o, x, y)
		local square = o and o:getSquare()
		note(string.format("picked %s %s %s,%s at %.0f %.0f", name:sub(9, 12), o and object_kind(o) or "nothing", square and square:getX() or "-", square and square:getY() or "-", x, y))
	end)
end

-- The options screens (tools/parity/client_window/options_zoom_window.py): `buttons` notes every visible button or menu entry of the interface as `buttons TITLE@X,Y|...` (the pixel of its
-- middle), `option_at NAME` shows the tab of the options screen that holds the option of that name, scrolls to it and notes the pixel of its control (`option_at X Y`), `combo_row_at NAME ROW`
-- notes the pixel of a row of the open list of a choice box, `core_state` notes the options the camera reads and the frame rate.
local function visible_buttons()
	local found = {}
	local function walk(table_, depth)
		if depth > 14 or type(table_) ~= "table" then return end
		local label = table_.title or table_.name
		if type(label) == "string" and table_.getAbsoluteX and table_.getIsVisible and table_:getIsVisible() and (table_.isButton or table_.onMouseDown or table_.onclick) then
			found[#found + 1] = string.format("%s@%.0f,%.0f", label, table_:getAbsoluteX() + table_.width / 2, table_:getAbsoluteY() + table_.height / 2)
		end
		if type(table_.children) == "table" then
			for _, child in pairs(table_.children) do
				if type(child) == "table" and (not child.getIsVisible or child:getIsVisible()) then walk(child, depth + 1) end
			end
		end
	end
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local element = ui:get(i)
		if element:isVisible() then walk(element:getTable(), 0) end
	end
	note("buttons " .. table.concat(found, "|"))
end

local function holds(root, target, depth)
	if root == target then return true end
	if depth > 12 or type(root.children) ~= "table" then return false end
	for _, child in pairs(root.children) do
		if type(child) == "table" and holds(child, target, depth + 1) then return true end
	end
	return false
end

local function option_control(name)
	for _, option in ipairs(MainOptions.instance.gameOptions.options) do
		if option.name == name then return option.control end
	end
end

local OPTION_TAB_X = { 297, 461, 574, 671, 787, 903, 1015 }
local OPTION_TAB_Y = 115
local function option_at(name)
	local control = option_control(name)
	if not control then note("option_missing " .. name) return end
	for index, tab in ipairs(MainOptions.instance.tabs.viewList) do
		if tab.view and holds(tab.view, control, 0) then
			note(string.format("option_tab %d %d %d", index, OPTION_TAB_X[index], OPTION_TAB_Y))
			MainOptions.instance.tabs:activateView(tab.name)
			if tab.view.setYScroll then tab.view:setYScroll(-math.max(0, control.y - 100)) end
			if control.isTickBox then
				note(string.format("option_at %.0f %.0f", control:getAbsoluteX() + (control.boxSize or 22) / 2, control:getAbsoluteY() + (control.itemHgt or 22) / 2))
			else
				note(string.format("option_at %.0f %.0f", control:getAbsoluteX() + control.width / 2, control:getAbsoluteY() + control.height / 2))
			end
			return
		end
	end
	note("option_not_in_a_tab " .. name)
end

local function combo_row_at(name, row)
	local control = option_control(name)
	local popup = control and control.popup
	if not popup then note("combo_row_missing") return end
	local height = popup.itemheight or 24
	note(string.format("combo_row_at %.0f %.0f", popup:getAbsoluteX() + 20, popup:getAbsoluteY() + (row - 1) * height + height / 2))
end

local function core_state()
	local core = getCore()
	local values = {}
	for i = 0, core:getOptionCount() - 1 do
		local o = core:getOptionByIndex(i)
		values[o:getName()] = tostring(o:getValueAsString())
	end
	local function option(name) return values[name] or "?" end
	note(string.format("core_state zoom=%s zoomLevels2x=%s autozoom=%s frameRate=%s vsync=%s fullScreen=%s width=%s height=%s perf=%s uncapped=%s zoom0=%.4f", option("zoom"), option("zoomLevels2x"), option("autozoom"),
		option("frameRate"), option("vsync"), tostring(core:isFullScreen()), tostring(core:getScreenWidth()), tostring(core:getScreenHeight()), tostring(getPerformance():getFramerate()),
		tostring(getPerformance():isFramerateUncapped()), core:getZoom(0)))
end

-- these answer also while the game is paused (the Escape menu is up): the tick that runs when paused counts its own frames
local polls = 0
Events.OnTickEvenPaused.Add(function()
	polls = polls + 1
	if state ~= "game" or polls % POLL_EVERY ~= 0 then return end
	local line = command()
	if line == "probe" then
		clear_command()
		probe()
	elseif line and line:match("^pick_door %d+ %d+$") then
		clear_command()
		local x, y = line:match("^pick_door (%d+) (%d+)$")
		local picked = IsoObjectPicker.Instance:PickDoor(tonumber(x), tonumber(y), true)
		note("door_pick " .. ((picked and instanceof(picked, "IsoDoor")) and "door" or "nothing"))
	elseif line == "zoom_state" then
		clear_command()
		zoom_state()
	elseif line == "buttons" then
		clear_command()
		visible_buttons()
	elseif line == "core_state" then
		clear_command()
		core_state()
	elseif line and line:match("^option_at %S+$") then
		clear_command()
		option_at(line:match("^option_at (%S+)$"))
	elseif line and line:match("^combo_row_at %S+ %d+$") then
		clear_command()
		local name, row = line:match("^combo_row_at (%S+) (%d+)$")
		combo_row_at(name, tonumber(row))
	elseif line == "open_loot" then
		clear_command()
		open_loot()
	elseif line == "floor_item" then
		clear_command()
		floor_item()
	end
end)
