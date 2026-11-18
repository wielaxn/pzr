-- Driver of the harness tools/parity/client_window/object_highlight_window.py (the play commands are those of pick_zoom_driver.lua): it plays the creation screens of the client's menu to the game, notes the
-- stages in object_highlight.log of the cache's Lua folder, and answers the harness's commands in object_highlight_cmd.txt of the same folder:
--   play                          start the game
--   stand X Y                     the character stands beside the door of the square X Y (the stock probe's place) and the character window is shut; notes `stood X Y`
--   targets                       notes `targets door X,Y window X,Y box X,Y item X,Y`: the door of the stand square, the nearest window and container, and a hammer laid beside the character
--   highlight KIND [R G B A]      sets the highlight flag (held, not for one render) of door, window, box or item, with the colour when given; notes `highlighted KIND`
--   unhighlight                   turns every highlight set by this driver off; notes `unhighlighted`
--   flags KIND                    notes `flags KIND isHighlighted isHighlighted0`
--   zoom_state                    notes `zoom_state ZOOM X Y Z`
-- Public Lua API only.
local COMMAND_FILE = "object_highlight_cmd.txt"
local LOG_FILE = "object_highlight.log"
local POLL_EVERY = 30
local PRESS_EVERY = 20
local PRESSES = 10
local ARRIVE_TICKS = 30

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
local arrive_at, arrive_square = nil, nil
local targets = {}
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

local function door_at(x, y)
	local square = getCell():getGridSquare(x, y, 0)
	if not square then return nil end
	local objects = square:getObjects()
	for i = 0, objects:size() - 1 do
		if instanceof(objects:get(i), "IsoDoor") then return objects:get(i) end
	end
end

-- the character is put at the place beside the door first (the squares there load), then the door's square is read again and the character window shut
local function go_to_the_door(x, y)
	local player = getSpecificPlayer(0)
	player:setX(x + 0.5)
	player:setY(y + 0.5)
	arrive_square = { x, y }
end

local function stand_beside_the_door()
	local x, y = arrive_square[1], arrive_square[2]
	local door = door_at(x, y)
	if not door then note("door_missing") return end
	local player = getSpecificPlayer(0)
	local stand_x, stand_y = x + 0.5, y + 0.5
	if door:getNorth() then stand_y = stand_y - 1 else stand_x = stand_x - 1 end
	player:setX(stand_x)
	player:setY(stand_y)
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local t = ui:get(i):getTable()
		if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
	end
	note(string.format("stood %d %d", x, y))
end

local function find_near(test, cx, cy)
	for r = 0, 12 do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local square = getCell():getGridSquare(cx + dx, cy + dy, 0)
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

local function find_targets()
	local x, y = arrive_square[1], arrive_square[2]
	targets.door = door_at(x, y)
	targets.window = find_near(function(o) return instanceof(o, "IsoWindow") end, x, y)
	targets.box = find_near(function(o) return o:getContainerCount() > 0 and not instanceof(o, "IsoWorldInventoryObject") end, x, y)
	local player = getSpecificPlayer(0)
	local square = getCell():getGridSquare(math.floor(player:getX()) + 1, math.floor(player:getY()), 0)
	local item = square and square:AddWorldInventoryItem("Base.Hammer", 0.5, 0.5, 0)
	targets.item = item and item:getWorldItem()
	local function at(o) if not o then return "-" end local s = o:getSquare() return s:getX() .. "," .. s:getY() end
	note(string.format("targets door %s window %s box %s item %s", at(targets.door), at(targets.window), at(targets.box), at(targets.item)))
end

local function highlight(kind, r, g, b, a)
	local object = targets[kind]
	if not object then note("no_target " .. kind) return end
	if r then object:setHighlightColor(r, g, b, a) end
	object:setHighlighted(true, false)
	note("highlighted " .. kind)
end

local function unhighlight()
	for _, object in pairs(targets) do object:setHighlighted(false, false) end
	note("unhighlighted")
end

local function flags(kind)
	local object = targets[kind]
	if not object then note("no_target " .. kind) return end
	note(string.format("flags %s %s %s", kind, tostring(object:isHighlighted()), tostring(object:isHighlighted(0))))
end

local function zoom_state()
	local player = getSpecificPlayer(0)
	note(string.format("zoom_state %.4f %.4f %.4f %.4f", getCore():getZoom(0), player:getX(), player:getY(), player:getZ()))
end

local polls = 0
Events.OnTickEvenPaused.Add(function()
	polls = polls + 1
	if arrive_at and polls >= arrive_at then
		arrive_at = nil
		stand_beside_the_door()
	end
	if state ~= "game" or polls % POLL_EVERY ~= 0 then return end
	local line = command()
	if not line or line == "" then return end
	clear_command()
	if line:match("^stand %d+ %d+$") then
		local x, y = line:match("^stand (%d+) (%d+)$")
		go_to_the_door(tonumber(x), tonumber(y))
		arrive_at = polls + ARRIVE_TICKS
	elseif line == "targets" then
		find_targets()
	elseif line:match("^highlight %a+") then
		local kind, r, g, b, a = line:match("^highlight (%a+) ?([%d%.]*) ?([%d%.]*) ?([%d%.]*) ?([%d%.]*)$")
		if r and r ~= "" then highlight(kind, tonumber(r), tonumber(g), tonumber(b), tonumber(a)) else highlight(kind) end
	elseif line == "unhighlight" then
		unhighlight()
	elseif line:match("^flags %a+$") then
		flags(line:match("^flags (%a+)$"))
	elseif line == "zoom_state" then
		zoom_state()
	end
end)
