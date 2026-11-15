-- Driver of the memory probe tools/perf/mem_probe.py: it plays the creation screens of the client's menu to the loading screen with the Lua's own calls
-- (as live_game_driver.lua does), notes the stages in mem_probe.log of the cache's Lua folder, and writes the Lua heap to lua_heap.csv of the same folder.
-- Public Lua API only. The probe writes the words `play`, `exit`, `gc LABEL` and `census LABEL` into probe_cmd.txt of the same folder.
--   lua_heap.csv   epoch_ms,state,kb          the heap as the VM counts it, about every second, with no collection (the heap a player's session holds)
--   mem_probe.log  `gc LABEL before_kb after_kb`  after a full collection (what the Lua side really keeps), `census LABEL tables keys globals`

local COMMAND_FILE = "probe_cmd.txt"
local LOG_FILE = "mem_probe.log"
local HEAP_FILE = "lua_heap.csv"
local POLL_EVERY = 30        -- frames between looks at the command file
local PRESS_EVERY = 20       -- frames between presses of the screens' NEXT button
local PRESSES = 10
local HEAP_EVERY_MS = 1000
local CENSUS_TABLE_CAP = 5000000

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
local last_heap_ms = 0

-- the heap, about once a second, without a collection
local function log_heap()
	local now = getTimestampMs()
	if now - last_heap_ms < HEAP_EVERY_MS then return end
	last_heap_ms = now
	local writer = getFileWriter(HEAP_FILE, true, true)
	writer:write(string.format("%d,%s,%.0f\n", now, state, collectgarbage("count")))
	writer:close()
end

-- a full collection, twice (finalizers can free more on the second), and the heap before and after
local function full_collect(label)
	local before = collectgarbage("count")
	collectgarbage("collect")
	collectgarbage("collect")
	note(string.format("gc %s %.0f %.0f", label, before, collectgarbage("count")))
end

-- the tables reachable from the globals, their keys, and how many globals there are. Bounded on every axis (tables, keys in all, keys of one table):
-- a table that does not end (an emulated object that makes new entries as it is walked) stops the census, which then names it.
local CENSUS_KEYS_CAP = 3000000
local CENSUS_ONE_TABLE_CAP = 200000
local function census(label)
	local seen, queue, head, keys, globals, path = {}, { _G }, 1, 0, 0, { [_G] = "_G" }
	seen[_G] = true
	for _ in pairs(_G) do globals = globals + 1 end
	local function add(v, name)
		if type(v) == "table" and not seen[v] then
			seen[v] = true
			queue[#queue + 1] = v
			if #queue < 20000 then path[v] = name end
		end
	end
	while head <= #queue and #queue < CENSUS_TABLE_CAP and keys < CENSUS_KEYS_CAP do
		local t = queue[head]
		head = head + 1
		local own = 0
		for k, v in pairs(t) do
			own = own + 1
			if own > CENSUS_ONE_TABLE_CAP then
				note(string.format("census_overflow %s %s", label, tostring(path[t] or "?")))
				break
			end
			add(v, (path[t] or "?") .. "." .. tostring(k))
			add(k, (path[t] or "?") .. ".<key>")
		end
		keys = keys + own
	end
	note(string.format("census %s %d %d %d", label, #queue, keys, globals))
end

local function answer(word)
	local gc_label = word:match("^gc (%S+)$")
	if gc_label then clear_command() full_collect(gc_label) return true end
	local census_label = word:match("^census (%S+)$")
	if census_label then clear_command() census(census_label) return true end
	return false
end

note("menu")

Events.OnFETick.Add(function()
	frames = frames + 1
	log_heap()
	if state == "screens" and frames % PRESS_EVERY == 0 and presses < PRESSES then
		press_next()
		presses = presses + 1
	end
	if frames % POLL_EVERY ~= 0 then return end
	local word = command()
	if not word then return end
	if answer(word) then return end
	if state == "menu" and word == "play" then
		clear_command()
		start_solo()
		state, presses = "screens", 0
		note("screens")
	end
end)

Events.OnPreMapLoad.Add(function() state = "loading" note("loading") end)
Events.OnSave.Add(function() note("build_done") end)

Events.OnCreatePlayer.Add(function(_, player)
	state, frames = "game", 0
	note(string.format("in_game %.2f %.2f", player:getX(), player:getY()))
end)

Events.OnTickEvenPaused.Add(function()
	frames = frames + 1
	log_heap()
	if state ~= "game" then return end
	if frames % POLL_EVERY ~= 0 then return end
	local word = command()
	if not word then return end
	if answer(word) then return end
	if word == "exit" then
		clear_command()
		note("exit")
		getCore():exitToMenu()
	end
end)
