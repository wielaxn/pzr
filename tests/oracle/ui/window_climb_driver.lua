-- Driver of the harness tools/parity/client_window/wear_drawn.py: it plays the creation screens of the client's menu to the loading screen with the Lua's own
-- calls, notes the stages of the game in the file wear_game.log of the cache's Lua folder, and puts clothes on and off the played character when the harness asks.
-- The harness writes the word `play`, `wear TYPE` (a new item of that type is worn through the shipped wear action), `takeoff LOCATION` (the item worn at that
-- body location, such as `base:pants`, is taken off through the shipped take-off action) or `exit` into wear_cmd.txt of the same folder; `action_done` is noted when the action queue is empty again.
-- The harness tools/parity/wear_stockpic/capture_ours.py also writes `describe KEY=VALUE;...` (the character's description and starting worn list: female, hair, haircolor,
-- beard, skin, bodyhair, worn=TYPE,TYPE; name=SCENE is only written back in the note `description`), `put SPEC` (a new item, TYPE or TYPE#r:g:b, worn: setWornItem at its body location) and `off TYPE` (the worn item of that type, full type
-- or body location is taken off: removeWornItem): the same Lua calls as the stock's screens mod (tools/oracle_mod/client_mods/pzr_screens, scene keys dress, worn, wear and takeoff),
-- so both sides dress the same description in the same way; `dressed WORN` or `dress_failed ...` is noted when the call is done.
-- The client runs this file in each new Lua world (PZR_MENU_DRIVER). Public Lua API only.

local COMMAND_FILE = "winclimb_cmd.txt"
local LOG_FILE = "winclimb_game.log"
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

local ROOM, OUTSIDE = { 10724.6, 10266.5 }, { 10725.4, 10266.5 }

local function window()
	local square = getCell():getGridSquare(10725, 10266, 0)
	if not square then return nil end
	local objs = square:getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoWindow") then return objs:get(i) end
	end
end

local function teleport()
	local player = getSpecificPlayer(0)
	player:setX(ROOM[1])
	player:setY(ROOM[2])
	player:setZ(0)
	note(string.format("teleported %.3f %.3f", player:getX(), player:getY()))
end

local function setup(side)
	local player = getSpecificPlayer(0)
	local w = window()
	if not w then note("no_window") return end
	w:setIsLocked(false)
	w:setPermaLocked(false)
	if not w:IsOpen() then w:ToggleWindow(player) end
	local spot = side == "in" and ROOM or OUTSIDE
	player:setX(spot[1])
	player:setY(spot[2])
	player:setZ(0)
	note(string.format("setup %s %.3f %.3f open=%s", side, player:getX(), player:getY(), tostring(w:IsOpen())))
end

local pause_after, ticks = nil, 0

local function climb(updates)
	local w = window()
	ticks, pause_after = 0, updates
	ISWorldObjectContextMenu.onClimbThroughWindow({ w }, w, 0)
	note("climb_called " .. updates)
end

Events.OnTick.Add(function()
	if not pause_after then return end
	ticks = ticks + 1
	if ticks >= pause_after then
		local n, player = pause_after, getSpecificPlayer(0)
		pause_after = nil
		UIManager.getSpeedControls():Pause()
		note(string.format("paused %d %.3f %.3f", n, player:getX(), player:getY()))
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
	if word == "teleport" then clear_command() teleport() return end
	local side = word and word:match("^setup (%a+)$")
	if side then clear_command() setup(side) return end
	local updates = word and word:match("^climb (%d+)$")
	if updates then clear_command() climb(tonumber(updates)) return end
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
