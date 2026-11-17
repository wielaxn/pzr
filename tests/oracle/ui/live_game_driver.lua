-- Driver of the harness tools/parity/client_window/live_game.py: it plays the creation screens of the client's menu to the loading screen with the Lua's
-- own calls, notes the stages of the game in the file live_game.log of the cache's Lua folder, and leaves the game when the harness asks.
-- The harness writes the word `play`, `exit`, `until H` (run the game fast until its clock reads the hour H) or `drop TYPE,TYPE,...` (the character puts these items on
-- the floor with the shipped transfer action; `drop_done` is noted when its queue is empty), `place X Y` (the character is put at that place; `placed` is noted), `weather KIND` (clear, rain, fog, snow, storm: the climate's admin
-- values and the shipped `triggerCustomWeatherStage`; `weather_set KIND` is noted) or `play NAME=VALUE` (the sandbox variable is set when the build starts) into live_cmd.txt of the same folder. The client runs this file in each new Lua world (PZR_MENU_DRIVER).
-- Public Lua API only.

local COMMAND_FILE = "live_cmd.txt"
local LOG_FILE = "live_game.log"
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

local sandbox_choice = nil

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
	local word = state == "menu" and frames % POLL_EVERY == 0 and command() or nil
	local choice = word and word:match("^play (%S+=%S+)$")
	if choice then sandbox_choice = { choice:match("^(%S-)=(%S+)$") } end
	if word == "play" or choice then
		clear_command()
		start_solo()
		state, presses = "screens", 0
		note("screens")
	elseif state == "screens" and frames % PRESS_EVERY == 0 and presses < PRESSES then
		press_next()
		presses = presses + 1
	end
end)

Events.OnPreMapLoad.Add(function()
	state = "loading"
	note("loading")
	if sandbox_choice then SandboxVars[sandbox_choice[1]] = tonumber(sandbox_choice[2]) end
end)
Events.OnSave.Add(function() note("build_done") end)

Events.OnCreatePlayer.Add(function(_, player)
	state, frames = "game", 0
	note(string.format("in_game %.2f %.2f", player:getX(), player:getY()))
end)

local FAST_BUTTON = "Wait"  -- the speed control's fastest button: the clock runs 40 times as fast
local NORMAL_BUTTON = "Play"
local REACHED_WITHIN = 0.05  -- hours: the target hour counts as reached when the clock is this near it
local target_hour = nil

-- the hours until the clock reads `hour` (the game's Lua takes the remainder with the sign of the dividend, so the dividend is kept above zero)
local function hours_to(hour)
	return (hour - getGameTime():getTimeOfDay() + 24) % 24
end

-- `until H`: the game runs at the fastest speed until its clock reaches the hour H, then at the normal speed again
local function start_running_to(hour)
	target_hour = hour
	UIManager.getSpeedControls():ButtonClicked(FAST_BUTTON)
end

local function stop_when_reached()
	if not target_hour then return end
	local remaining = hours_to(target_hour)
	if remaining < REACHED_WITHIN or remaining > 24 - REACHED_WITHIN then
		UIManager.getSpeedControls():ButtonClicked(NORMAL_BUTTON)
		note(string.format("hour_reached %.2f", getGameTime():getTimeOfDay()))
		target_hour = nil
	end
end

-- `drop TYPE,TYPE,...`: the items come into the character's inventory and go to the floor of its square through the shipped transfer action
local dropping = false

local function start_dropping(list)
	local player = getSpecificPlayer(0)
	local inventory = player:getInventory()
	local floor = ItemContainer.new("floor", nil, nil)
	for kind in list:gmatch("[^,]+") do
		local item = instanceItem(kind)
		inventory:AddItem(item)
		ISTimedActionQueue.add(ISInventoryTransferAction:new(player, item, inventory, floor))
	end
	dropping = true
end

local function note_when_dropped()
	if dropping and getSpecificPlayer(0):getCharacterActions():size() == 0 then
		dropping = false
		note("drop_done")
	end
end

-- `weather KIND`: the climate's admin values (a channel with its admin value on reads that value whatever the weather does), and for the storm the
-- shipped call that starts a stage
local function admin(channel_id, value)
	local channel = getClimateManager():getClimateFloat(channel_id)
	channel:setEnableAdmin(value ~= nil)
	if value ~= nil then channel:setAdminValue(value) end
end

local function set_weather(kind)
	local climate = getClimateManager()
	climate:stopWeatherAndThunder()
	climate:resetAdmin()
	local snow = climate:getClimateBool(ClimateManager.BOOL_IS_SNOW)
	if kind == "rain" then
		admin(ClimateManager.FLOAT_PRECIPITATION_INTENSITY, 0.8)
		admin(ClimateManager.FLOAT_CLOUD_INTENSITY, 0.6)
		admin(ClimateManager.FLOAT_WIND_INTENSITY, 0.3)
	elseif kind == "fog" then
		admin(ClimateManager.FLOAT_FOG_INTENSITY, 0.85)
	elseif kind == "snow" then
		snow:setEnableAdmin(true)
		snow:setAdminValue(true)
		admin(ClimateManager.FLOAT_PRECIPITATION_INTENSITY, 0.8)
		admin(ClimateManager.FLOAT_CLOUD_INTENSITY, 0.5)
		admin(ClimateManager.FLOAT_WIND_INTENSITY, 0.2)
	elseif kind == "storm" then
		climate:triggerCustomWeatherStage(3, 2)
	end
	note("weather_set " .. kind)
end

Events.OnTickEvenPaused.Add(function()
	frames = frames + 1
	if state ~= "game" then return end
	stop_when_reached()
	note_when_dropped()
	if frames % POLL_EVERY ~= 0 then return end
	local word = command()
	if word == "exit" then
		clear_command()
		note("exit")
		getCore():exitToMenu()
		return
	end
	local list = word and word:match("^drop (%S+)$")
	if list then
		clear_command()
		start_dropping(list)
		return
	end
	local px, py = nil, nil
	if word then px, py = word:match("^place (%S+) (%S+)$") end
	if px then
		clear_command()
		getSpecificPlayer(0):setX(tonumber(px))
		getSpecificPlayer(0):setY(tonumber(py))
		note("placed")
		return
	end
	local kind = word and word:match("^weather (%S+)$")
	if kind then
		clear_command()
		set_weather(kind)
		return
	end
	local hour = word and word:match("^until (%S+)$")
	if hour then
		clear_command()
		start_running_to(tonumber(hour))
	end
end)
