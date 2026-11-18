-- Driver of the harness tools/parity/client_window/door_swing_drawn.py: it plays the creation screens of the client's menu to the loading screen with the Lua's own
-- calls, notes the stages of the game in the file doorswing_game.log of the cache's Lua folder, and toggles the doors the harness names while it pauses the game after a
-- chosen number of updates, so the picture of the real window shows the swing at that update.
-- The harness writes the word `play`, `hideui`, `teleport X Y` (the player stands there), `toggle X Y N` (the door of the square X, Y is toggled with the same call the shipped actions
-- use, and the game is paused after N updates: `paused N` is noted with the door's sprite, open flag and animating flag), `resume` or `exit` into doorswing_cmd.txt of the same folder.
-- The client runs this file in each new Lua world (PZR_MENU_DRIVER). Public Lua API only.

local COMMAND_FILE = "doorswing_cmd.txt"
local LOG_FILE = "doorswing_game.log"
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


local function door(x, y)
	local square = getCell():getGridSquare(x, y, 0)
	if not square then return nil end
	local objs = square:getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoDoor") then return objs:get(i) end
	end
end

local pause_after, ticks, watched = nil, 0, nil

local function row(d)
	return string.format("%s %s %s", d:getSpriteName(), tostring(d:IsOpen()), tostring(d:isAnimating()))
end

local function toggle(x, y, updates)
	local d = door(x, y)
	if not d then note("no_door") return end
	ticks, pause_after, watched = 0, updates, d
	d:ToggleDoorSilent()
	note("toggled " .. row(d))
end

Events.OnTick.Add(function()
	if not pause_after then return end
	ticks = ticks + 1
	if ticks >= pause_after then
		local n = pause_after
		pause_after = nil
		UIManager.getSpeedControls():Pause()
		note(string.format("paused %d %s", n, row(watched)))
	end
end)

Events.OnTickEvenPaused.Add(function()
	frames = frames + 1
	if state ~= "game" then return end
	if frames % POLL_EVERY ~= 0 then return end
	local word = command()
	if word == "exit" then
		clear_command()
		note("exit")
		getCore():exitToMenu()
		return
	end
	local x, y = (word or ""):match("^teleport ([%d%.]+) ([%d%.]+)$")
	if x then
		clear_command()
		local player = getSpecificPlayer(0)
		player:setX(tonumber(x)) player:setY(tonumber(y)) player:setZ(0)
		note(string.format("teleported %.3f %.3f", player:getX(), player:getY()))
		return
	end
	local dx, dy, updates = (word or ""):match("^toggle (%d+) (%d+) (%d+)$")
	if dx then clear_command() toggle(tonumber(dx), tonumber(dy), tonumber(updates)) return end
	if word == "resume" then
		clear_command()
		UIManager.getSpeedControls():SetCurrentGameSpeed(1)
		note("resumed")
		return
	end
	if word == "hideui" then
		clear_command()
		pcall(function() UIManager.setVisibleAllUI(false) end)
		local ok, ui = pcall(UIManager.getUI)
		if ok and ui then
			for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end
		end
		note("ui_hidden")
	end
end)
