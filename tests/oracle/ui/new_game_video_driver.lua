-- Driver of the harness tools/parity/client_window/new_game_video_drawn.py: notes `menu` in the file new_game_video.log of the cache's Lua folder when the main menu is
-- up, and answers the harness's words in new_game_video_cmd.txt of the same folder: `solo` opens the new game screen, `pick N` picks its panel number N
-- (the mode list: Apocalypse first), `where` notes the pixel of the survival button (`button X Y`), `close` hides it (the screen's Back button leads to the menu).
-- Public Lua API only.

local COMMAND_FILE = "new_game_video_cmd.txt"
local LOG_FILE = "new_game_video.log"
local POLL_EVERY = 30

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

local frames = 0
local function answer(word)
	local solo = MainScreen.instance.soloScreen
	if word == "solo" then
		ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
		solo:setVisible(true)
	elseif word == "where" then
		local button = MainScreen.instance.survivalOption
		note(string.format("button %d %d", button:getAbsoluteX() + button:getWidth() / 2, button:getAbsoluteY() + button:getHeight() / 2))
	elseif word == "close" then
		solo:setVisible(false)
	else
		local number = tonumber(string.match(word, "^pick (%d+)$"))
		if number and solo.panels[number] then solo:onItemClick(solo.panels[number], 0, 0) end
	end
	note(word)
end

note("menu")
Events.OnFETick.Add(function()
	frames = frames + 1
	if frames % POLL_EVERY ~= 0 then return end
	local word = command()
	if word and word ~= "" then
		clear_command()
		answer(word)
	end
end)
