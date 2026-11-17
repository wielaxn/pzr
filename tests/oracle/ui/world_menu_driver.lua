-- Driver of the harness tools/parity/client_window/world_menu_drawn.py: it plays the creation screens of the client's menu to the loading screen with the Lua's own
-- calls, notes the stages of the game in the file world_menu.log of the cache's Lua folder, and answers the harness's commands in world_menu_cmd.txt of the same folder:
-- `play` (start the game), `stand_door` (the played character stands beside the door of the house at 10722, 10275, the door is unlocked and shut; the pixel of the
-- door on the screen is noted as `door_at X Y`) and `menu_state` (the entries of the world menu on the screen are noted as `menu NAME|NAME|...`, nested entries in
-- brackets, or `menu none`). The harness itself clicks with real X input. Public Lua API only.

local COMMAND_FILE = "world_menu_cmd.txt"
local LOG_FILE = "world_menu.log"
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
		note("menu " .. names(menu, 0))
	else
		note("menu none")
	end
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
	end
end)
