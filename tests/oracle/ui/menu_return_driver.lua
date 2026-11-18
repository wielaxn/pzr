-- Driver of the harness tools/parity/client_window/menu_return_video_drawn.py: it takes a word from the file menu_return_cmd.txt of the cache's Lua folder and takes
-- the routes back to the main menu that the stock has: `tutorial` (the tutorial button), `reset` (the Lua world made again), and, from a game, `exit` (exit to the menu).
-- `solo` opens the new game screen and `close` shuts it; `play` plays the creation screens to the loading screen. Stages are noted in menu_return.log (`menu` each time the
-- menu is entered, `loading`, `build_done`, `in_game`). Public Lua API only.

local COMMAND_FILE = "menu_return_cmd.txt"
local LOG_FILE = "menu_return.log"
local POLL_EVERY = 30        -- frames between looks at the command file
local PRESS_EVERY = 20       -- frames between presses of the screens' NEXT button
local PRESSES = 10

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

local function open_solo()
	ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
	MainScreen.instance.soloScreen:setVisible(true)
end

local function start_solo()
	local solo = MainScreen.instance.soloScreen
	open_solo()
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
note("menu")

Events.OnFETick.Add(function()
	frames = frames + 1
	if state == "screens" and frames % PRESS_EVERY == 0 and presses < PRESSES then
		press_next()
		presses = presses + 1
	end
	if state == "screens" or frames % POLL_EVERY ~= 0 then return end
	local word = command()
	if word == "play" then
		clear_command()
		start_solo()
		state, presses = "screens", 0
		note("screens")
	elseif word == "solo" then
		clear_command()
		open_solo()
		note("solo")
	elseif word == "close" then
		clear_command()
		MainScreen.instance.soloScreen:setVisible(false)
		note("closed")
	elseif word == "tutorial" then
		clear_command()
		note("tutorial")
		MainScreen.instance:startTutorial()
	elseif word == "reset" then
		clear_command()
		note("reset")
		getCore():ResetLua("default", "test")
	end
end)

Events.OnPreMapLoad.Add(function()
	state = "loading"
	note("loading")
end)
Events.OnSave.Add(function() note("build_done") end)

Events.OnCreatePlayer.Add(function(_, player)
	state, frames = "game", 0
	note("in_game")
end)

Events.OnTickEvenPaused.Add(function()
	frames = frames + 1
	if state ~= "game" or frames % POLL_EVERY ~= 0 then return end
	if command() == "exit" then
		clear_command()
		note("exit")
		getCore():exitToMenu()
	end
end)
