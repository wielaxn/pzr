-- Driver of the harness tools/parity/client_window/right_click_menus.py: it plays the creation screens of the client's menu to the loading screen with the Lua's own
-- calls, notes the stages of the game in the file right_click.log of the cache's Lua folder, and answers the harness's commands in right_click_cmd.txt of the same folder:
-- `play` (start the game), `stand_door` (the played character stands beside the door of the house at 10722, 10275, the door is unlocked and shut; the pixel of the
-- door on the screen is noted as `door_at X Y`) and `menu_state` (the entries of the world menu on the screen are noted as `menu NAME|NAME|...`, nested entries in
-- brackets, or `menu none`). The harness itself clicks with real X input. Public Lua API only.

local COMMAND_FILE = "right_click_cmd.txt"
local LOG_FILE = "right_click.log"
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
