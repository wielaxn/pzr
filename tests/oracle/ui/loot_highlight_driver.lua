-- Driver of the harness tools/parity/client_window/loot_highlight_window.py (task OBJ-HIGHLIGHT-2, 2026-11-17): it plays the creation screens of the client's menu to the game with the Lua's own calls,
-- notes the stages in loot_highlight.log of the cache's Lua folder and answers the harness's commands in loot_highlight_cmd.txt of the same folder (one line, then cleared):
--   play                      start the game
--   scene TX TY AX AY         the container of the square TX,TY (the one with a container that is no floor item) is the scene's container; the character is put on the square AX,AY and the character
--                             window shut; notes `scene TYPE SPRITE` or `scene_missing`
--   stand_at X Y              the character stands at the world place X,Y; notes `stood`
--   loot_open                 shows the loot window pinned, refreshes its buttons; notes `loot_open`
--   buttons                   notes `buttons N` and one `button I TYPE X Y W H SELECTED SQUARE` per container button (the screen place of the button's middle, SELECTED 1 for the selected one, SQUARE the x,y of the object the container belongs to or `-`)
--   flags                     notes `flags highlighted colour outline attached packed selected` of the scene's container for the first player
--   outline_option 0|1        sets the container-outline option; notes `outline_option V`
--   time_of_day H             sets the hour; notes `time_of_day H`
--   zoom_state                notes `zoom_state ZOOM`
-- Public Lua API only.
local COMMAND_FILE = "loot_highlight_cmd.txt"
local LOG_FILE = "loot_highlight.log"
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
local container = nil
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

local function container_at(tx, ty)
	local square = getCell():getGridSquare(tx, ty, 0)
	if not square then return nil end
	local objects = square:getObjects()
	for i = 0, objects:size() - 1 do
		local o = objects:get(i)
		if o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") then return o end
	end
end

local function set_scene(tx, ty, ax, ay)
	stand_at(ax + 0.5, ay + 0.5)
	shut_character_window()
	container = container_at(tx, ty)
	if not container then note("scene_missing") return end
	note(string.format("scene %s %s", tostring(container:getContainer():getType()), tostring(container:getSpriteName())))
end

local function loot_open()
	local page = getPlayerLoot(0)
	page:setVisible(true)
	page:setPinned()
	page:refreshBackpacks()
	note("loot_open")
end

local function buttons()
	local page = getPlayerLoot(0)
	local list = page.backpacks or {}
	note("buttons " .. #list)
	for i, b in ipairs(list) do
		local inv = b.inventory
		local selected = (page.inventory == inv) and 1 or 0
		local parent = inv and inv:getParent()
		local square = parent and parent.getSquare and parent:getSquare()
		note(string.format("button %d %s %.0f %.0f %d %d %d %s", i, tostring(inv and inv:getType()), b:getAbsoluteX() + b:getWidth() / 2, b:getAbsoluteY() + b:getHeight() / 2,
			b:getWidth(), b:getHeight(), selected, square and (square:getX() .. "," .. square:getY()) or "-"))
	end
end

local function flags()
	if not container then note("flags none") return end
	local page = getPlayerLoot(0)
	note(string.format("flags %s %s %s %s %s %s", tostring(container:isHighlighted(0)), tostring(container:getHighlightColor(0)), tostring(container:isOutlineHighlight(0)),
		tostring(container:isOutlineHlAttached(0)), tostring(container:getOutlineHighlightCol(0)), tostring(page.inventory ~= nil and page.inventory:getParent() == container)))
end

local function run(line)
	local word, rest = line:match("^(%S+)%s*(.*)$")
	if word == "scene" then
		local a, b, c, d = rest:match("^(%-?%d+) (%-?%d+) (%-?%d+) (%-?%d+)$")
		set_scene(tonumber(a), tonumber(b), tonumber(c), tonumber(d))
	elseif word == "stand_at" then
		local x, y = rest:match("^(%S+) (%S+)$")
		stand_at(tonumber(x), tonumber(y))
		note("stood")
	elseif word == "loot_open" then
		loot_open()
	elseif word == "loot_hide" then
		getPlayerLoot(0):setVisible(false)
		note("loot_hide")
	elseif word == "buttons" then
		buttons()
	elseif word == "flags" then
		flags()
	elseif word == "outline_option" then
		getCore():setOptionDoContainerOutline(rest == "1")
		note("outline_option " .. tostring(getCore():getOptionDoContainerOutline()))
	elseif word == "time_of_day" then
		getGameTime():setTimeOfDay(tonumber(rest))
		note("time_of_day " .. rest)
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
