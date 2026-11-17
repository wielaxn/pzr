-- Driver of the tool tools/parity/client_window/lua_session.py (PZR_MENU_DRIVER): runs Lua snippets that the tool writes into the cache's Lua folder while
-- the client runs, in the menu and in the game, and writes what they print. Public Lua API only.
-- Input   session_cmd.txt   first line `#ID`, then the code; each ID runs once.
-- Output  session_out.txt   first line `#ID`, then what the code gave to out(...) (values joined by tabs, one line per call) or the error text.
-- A snippet runs to its end in one frame (no waiting inside it: the tool waits between requests).

local CMD_FILE, OUT_FILE = "session_cmd.txt", "session_out.txt"
local POLL_EVERY = 10
local frames, last_id, lines = 0, nil, {}

local function read_all(name)
	local reader = getFileReader(name, false)
	if not reader then return nil end
	local rows = {}
	while true do
		local line = reader:readLine()
		if line == nil then break end
		rows[#rows + 1] = line
	end
	reader:close()
	return rows
end

local function write_answer(id, rows)
	local writer = getFileWriter(OUT_FILE, true, false)
	writer:write("#" .. id .. "\n" .. table.concat(rows, "\n") .. "\n")
	writer:close()
end

function out(...)
	local parts = {}
	for i = 1, select("#", ...) do parts[#parts + 1] = tostring((select(i, ...))) end
	lines[#lines + 1] = table.concat(parts, "\t")
end

local function run(id, code)
	lines = {}
	local fn, err = loadstring(code, "session")
	if not fn then write_answer(id, { "compile error: " .. tostring(err) }) return end
	local ok, problem = pcall(fn)
	if not ok then lines[#lines + 1] = "error: " .. tostring(problem) end
	write_answer(id, lines)
end

local function poll()
	local rows = read_all(CMD_FILE)
	if not rows or not rows[1] or rows[1]:sub(1, 1) ~= "#" then return end
	local id = rows[1]:sub(2)
	if id == last_id then return end
	last_id = id
	table.remove(rows, 1)
	run(id, table.concat(rows, "\n"))
end

local function tick()
	frames = frames + 1
	if frames % POLL_EVERY == 0 then poll() end
end

Events.OnFETick.Add(tick)
Events.OnTickEvenPaused.Add(tick)
