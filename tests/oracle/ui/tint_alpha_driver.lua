-- Driver of the harness tools/parity/client_window/tint_alpha_window.py (task OBJ-HIGHLIGHT-5, 2026-11-21): it plays the creation screens of the client's menu to the game with the Lua's own calls,
-- notes the stages in tint_alpha.log of the cache's Lua folder and answers the harness's commands in tint_alpha_cmd.txt of the same folder (one line, then cleared):
--   play                      start the game
--   stand_at X Y              the character stands at the world place X,Y, the character window shut; notes `stood`
--   tint TX TY INDEX 0|1      the INDEXth object (from 0) of the square TX,TY is highlighted for the first player in the loot window's colour (held, outline off) or not; notes `tint TYPE SPRITE FLAG` or `tint_missing`
--   alpha TX TY INDEX         notes `alpha A TARGET` of that object for the first player (`alpha err` where the call is missing)
--   time_of_day H             sets the hour; notes `time_of_day H`
--   face DIRECTION            the character faces N, NE, E, SE, S, SW, W or NW; notes `face DIRECTION`
--   desaturation V            holds the climate's desaturation at V (the administrator value); notes `desaturation V`
--   climate                   notes the climate's desaturation, daylight and night strength
--   zoom_state                notes `zoom_state ZOOM`
-- Public Lua API only.
local COMMAND_FILE = "tint_alpha_cmd.txt"
local LOG_FILE = "tint_alpha.log"
local POLL_EVERY = 20
local PRESS_EVERY = 20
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

local function shut_character_window()
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local t = ui:get(i):getTable()
		if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
	end
end

local function stand_at(x, y)
	local player = getSpecificPlayer(0)
	player:setX(x)
	player:setY(y)
	if player.setLx then player:setLx(x) player:setLy(y) end
end


local function object_at(tx, ty, index)
	local square = getCell():getGridSquare(tx, ty, 0)
	if not square then return nil end
	local objects = square:getObjects()
	if index < 0 or index >= objects:size() then return nil end
	return objects:get(index)
end

local function tint(tx, ty, index, on)
	local o = object_at(tx, ty, index)
	if not o or o:getContainerCount() == 0 then note("tint_missing") return end
	if on then
		o:setHighlighted(0, true, false)
		o:setHighlightColor(0, getCore():getObjectHighlitedColor())
		o:setOutlineHighlight(0, false)
	else
		o:setHighlighted(0, false, false)
	end
	note(string.format("tint %s %s %s", tostring(o:getContainer():getType()), tostring(o:getSpriteName()), tostring(o:isHighlighted(0))))
end

local function alpha(tx, ty, index)
	local o = object_at(tx, ty, index)
	if not o then note("alpha err") return end
	local ok, a = pcall(function() return o:getAlpha(0) end)
	local ok2, t = pcall(function() return o:getTargetAlpha(0) end)
	note(string.format("alpha %s %s", ok and tostring(a) or "err", ok2 and tostring(t) or "err"))
end

local function run(line)
	local word, rest = line:match("^(%S+)%s*(.*)$")
	if word == "stand_at" then
		local x, y = rest:match("^(%S+) (%S+)$")
		stand_at(tonumber(x), tonumber(y))
		shut_character_window()
		note("stood")
	elseif word == "tint" then
		local a, b, c, d = rest:match("^(%-?%d+) (%-?%d+) (%d+) (%d)$")
		tint(tonumber(a), tonumber(b), tonumber(c), d == "1")
	elseif word == "alpha" then
		local a, b, c = rest:match("^(%-?%d+) (%-?%d+) (%d+)$")
		alpha(tonumber(a), tonumber(b), tonumber(c))
	elseif word == "time_of_day" then
		getGameTime():setTimeOfDay(tonumber(rest))
		note("time_of_day " .. rest)
	elseif word == "face" then
		getSpecificPlayer(0):setDir(IsoDirections[rest])
		note("face " .. rest)
	elseif word == "desaturation" then
		local value = getClimateManager():getClimateFloat(ClimateManager.FLOAT_DESATURATION)
		value:setEnableAdmin(true)
		value:setAdminValue(tonumber(rest))
		note("desaturation " .. rest)
	elseif word == "climate" then
		local cm = getClimateManager()
		local function read(name)
			local ok, value = pcall(function() return cm[name](cm) end)
			return ok and string.format("%.4f", value) or "err"
		end
		note(string.format("climate desaturation %s daylight %s night %s", read("getDesaturation"), read("getDayLightStrength"), read("getNightStrength")))
	elseif word == "zoom_state" then
		note(string.format("zoom_state %.4f", getCore():getZoom(0)))
	else
		note("unknown " .. line)
	end
end

local polls = 0
Events.OnTickEvenPaused.Add(function()
	polls = polls + 1
	if state ~= "game" or polls % POLL_EVERY ~= 0 then return end
	local line = command()
	if line and line ~= "" then
		clear_command()
		run(line)
	end
end)
