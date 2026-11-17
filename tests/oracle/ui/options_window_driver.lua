-- Driver of the harness tools/parity/ui_options/window_options.py: answers the harness's commands in options_window_cmd.txt of the cache's Lua folder with the Lua's own calls on the
-- core, and notes what the core says afterwards in options_window.log of the same folder. Commands (one a line, read every POLL_EVERY frames, the file emptied after a read):
-- `window W H FULL` (setResolutionAndFullScreen), `borderless true|false` (setOptionBorderlessWindow), `vsync true|false`, `framerate N` (the cap of the performance settings),
-- `state` (writes the state line). Public Lua API only.
local COMMAND_FILE = "options_window_cmd.txt"
local LOG_FILE = "options_window.log"
local POLL_EVERY = 20

local function note(text)
	local writer = getFileWriter(LOG_FILE, true, true)
	writer:write(text .. "\n")
	writer:close()
end

local function state()
	local core = getCore()
	note(string.format("state screen=%dx%d fullScreen=%s borderless=%s vsync=%s frameRate=%d", core:getScreenWidth(), core:getScreenHeight(), tostring(core:isFullScreen()),
		tostring(core:getOptionBorderlessWindow()), tostring(core:getOptionVSync()), getPerformance():getFramerate()))
end

local function boolean(text) return text == "true" end

local function run(line)
	local words = {}
	for word in string.gmatch(line, "%S+") do words[#words + 1] = word end
	local name = words[1]
	if name == "window" then
		getCore():setResolutionAndFullScreen(tonumber(words[2]), tonumber(words[3]), boolean(words[4]))
	elseif name == "borderless" then
		getCore():setOptionBorderlessWindow(boolean(words[2]))
	elseif name == "vsync" then
		getCore():setOptionVSync(boolean(words[2]))
	elseif name == "framerate" then
		getPerformance():setFramerate(tonumber(words[2]))
	end
	state()
end

local frames = 0
Events.OnFETick.Add(function()
	frames = frames + 1
	if frames % POLL_EVERY ~= 0 then return end
	local reader = getFileReader(COMMAND_FILE, false)
	if not reader then return end
	local line = reader:readLine()
	reader:close()
	if not line or line == "" then return end
	local writer = getFileWriter(COMMAND_FILE, true, false)
	writer:write("")
	writer:close()
	run(line)
end)
note("ready")
