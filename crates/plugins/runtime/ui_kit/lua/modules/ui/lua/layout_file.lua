-- pzr engine script (written for this project; not game material)
-- The layout file `pzr/ui-layout.ini` in the Lua cache folder (spec/ui/debug-framework.md DF19): a line `Version=1`, a `[ui]` section with the theme and
-- the scale, and for each window a `[window.<id>]` section with x, y, w, h, open and collapsed. It is written when a value changed and one second has
-- passed without another change, read when a window is first made, and a saved position is brought back on the screen. The file is written and
-- read through the Lua file calls of the game's own interface, so no new engine name is needed.

local ui = pzr.ui
local file = {}
ui.layout_file = file

local PATH = "pzr/ui-layout.ini"
local BAD_PATH = "pzr/ui-layout-bad.ini"
local VERSION = "Version=1"
local QUIET_MS = 1000
local WINDOW_PREFIX = "window."

local state = { loaded = false, windows = {}, ui = {}, dirty_at = nil }

local function read_lines(path)
	local reader = getFileReader(path, false)
	if not reader then return nil end
	local lines = {}
	local line = reader:readLine()
	while line do
		lines[#lines + 1] = line
		line = reader:readLine()
	end
	reader:close()
	return lines
end

local function write_text(path, text)
	local writer = getFileWriter(path, true, false)
	if not writer then return end
	writer:write(text)
	writer:close()
end

local function parse_value(text)
	if text == "true" then return true end
	if text == "false" then return false end
	return tonumber(text) or text
end

--- Reads the lines into the sections; nil when the file is not a layout file of this version.
local function parse(lines)
	if lines[1] ~= VERSION then return nil end
	local windows, settings = {}, {}
	local section = nil
	for i = 2, #lines do
		local line = lines[i]
		local name = line:match("^%[(.+)%]$")
		if name then
			if name == "ui" then
				section = settings
			elseif name:sub(1, #WINDOW_PREFIX) == WINDOW_PREFIX then
				section = {}
				windows[name:sub(#WINDOW_PREFIX + 1)] = section
			else
				section = {}
			end
		elseif line ~= "" then
			local key, value = line:match("^([%w_]+)=(.*)$")
			if not key or not section then return nil end
			section[key] = parse_value(value)
		end
	end
	return windows, settings
end

-- pzr:ext D906 a file that cannot be read is not renamed (the Lua has no rename call): its lines are copied to `ui-layout-bad.ini`
--- Reads the file once. A file that cannot be read is ignored and its lines are kept beside it as `ui-layout-bad.ini`.
function file.load()
	if state.loaded then return end
	state.loaded = true
	local lines = read_lines(PATH)
	if not lines then return end
	local windows, settings = parse(lines)
	if not windows then
		write_text(BAD_PATH, table.concat(lines, "\n") .. "\n")
		return
	end
	state.windows, state.ui = windows, settings
end

--- Forgets what was read and written (the next use reads the file again).
function file.reset()
	state = { loaded = false, windows = {}, ui = {}, dirty_at = nil }
end

--- The saved settings of the `[ui]` section.
function file.settings()
	file.load()
	return state.ui
end

local function screen_size()
	local core = getCore()
	return core:getScreenWidth(), core:getScreenHeight()
end

--- A position kept so that at least two units of the title bar are on the screen.
function file.clamp_position(x, y, w)
	local screen_w, screen_h = screen_size()
	local m = ui.theme.metrics
	local keep = 2 * m.u
	x = math.max(keep - w, math.min(screen_w - keep, x))
	y = math.max(0, math.min(screen_h - m.title_bar, y))
	return x, y
end

--- Gives a new window its saved place and state, when the file holds them.
function file.apply(win)
	file.load()
	local saved = state.windows[win.id]
	if not saved then return end
	if type(saved.w) == "number" and type(saved.h) == "number" then
		win.w, win.h = saved.w, saved.h
	end
	if type(saved.x) == "number" and type(saved.y) == "number" then
		win.x, win.y = file.clamp_position(saved.x, saved.y, win.w)
	end
	if type(saved.open) == "boolean" then win.open = saved.open end
	if type(saved.collapsed) == "boolean" then win.collapsed = saved.collapsed end
end

--- Notes that a window's place or state changed: the file is written after a quiet second.
function file.note(win)
	file.load()
	state.windows[win.id] = { x = win.x, y = win.y, w = win.w, h = win.h, open = win.open, collapsed = win.collapsed }
	state.dirty_at = getTimestampMs()
end

--- Notes a change of the theme or the scale.
function file.note_settings(theme_name, scale)
	file.load()
	state.ui = { theme = theme_name, scale = scale }
	state.dirty_at = getTimestampMs()
end

local WINDOW_KEYS = { "x", "y", "w", "h", "open", "collapsed" }

local function text_of_file()
	local lines = { VERSION, "[ui]" }
	for _, key in ipairs({ "theme", "scale" }) do
		if state.ui[key] ~= nil then lines[#lines + 1] = key .. "=" .. tostring(state.ui[key]) end
	end
	local ids = {}
	for id in pairs(state.windows) do ids[#ids + 1] = id end
	table.sort(ids)
	for _, id in ipairs(ids) do
		lines[#lines + 1] = "[" .. WINDOW_PREFIX .. id .. "]"
		for _, key in ipairs(WINDOW_KEYS) do
			local value = state.windows[id][key]
			if value ~= nil then lines[#lines + 1] = key .. "=" .. tostring(value) end
		end
	end
	return table.concat(lines, "\n") .. "\n"
end

--- Writes the file now when something changed.
function file.flush()
	if not state.dirty_at then return end
	state.dirty_at = nil
	write_text(PATH, text_of_file())
end

--- Called every frame: writes the file when a change has stood for a quiet second.
function file.tick()
	if state.dirty_at and getTimestampMs() - state.dirty_at >= QUIET_MS then file.flush() end
end
