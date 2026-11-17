-- Driver of the harness tools/parity/client_window/sandbox_screen.py: it takes the client's menu through the Custom Sandbox choice and the map screen to the
-- sandbox screen with the Lua's own calls, notes the stages in sandbox_screen.log of the cache's Lua folder, and shows the sandbox page the command file asks for.
-- The harness writes the word `go` (the path to the sandbox screen) or `page N` (the N-th page of the sandbox screen) into sandbox_cmd.txt of the same folder.
-- The client runs this file in each new Lua world (PZR_MENU_DRIVER). Public Lua API only.

local COMMAND_FILE = "sandbox_cmd.txt"
local LOG_FILE = "sandbox_screen.log"
local POLL_EVERY = 30
local PRESS_EVERY = 30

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

local function press_next(screen)
	if screen and screen.getIsVisible and screen:getIsVisible() then
		screen:onOptionMouseDown({ internal = "NEXT" })
		return true
	end
end

local state, frames = "menu", 0
note("menu")

Events.OnFETick.Add(function()
	frames = frames + 1
	local word = (frames % POLL_EVERY == 0) and command() or nil
	if state == "menu" and word == "go" then
		clear_command()
		local solo = MainScreen.instance.soloScreen
		ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
		solo:setVisible(true)
		solo:onItemClick(solo.panels[5], 0, 0)
		solo:clickPlay()
		state = "to_map"
	elseif state == "to_map" and frames % PRESS_EVERY == 0 then
		if press_next(MapSpawnSelect and MapSpawnSelect.instance) then state = "to_sandbox" end
	elseif state == "to_sandbox" and frames % PRESS_EVERY == 0 then
		local screen = MainScreen.instance.sandOptions
		if screen and screen:getIsVisible() then state = "sandbox" note("sandbox") end
	elseif state == "sandbox" and word and string.sub(word, 1, 5) == "page " then
		clear_command()
		local screen = MainScreen.instance.sandOptions
		local at = tonumber(string.sub(word, 6))
		screen.listbox.selected = at
		screen:onMouseDownListbox(screen.listbox.items[at].item)
		note("page " .. at)
	end
end)
