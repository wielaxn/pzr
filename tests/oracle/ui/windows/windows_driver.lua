-- Our side of the window sweep oracle (task WINDOW-SWEEP; the harness is tools/parity/client_window/windows_sweep.py, PZR_MENU_DRIVER): gives windows_body.lua (the same text the stock
-- client runs through the probe mod) the helper table P and runs it as a coroutine, one step a frame. The files are in the cache's Lua folder:
--   windows_body.lua, windows_desc.lua (the description table)   read
--   windows_out.txt      one JSON line per P.emit, like the probe mod's mod_output.jsonl: {"kind":"probe","tag":...,"d":...}
--   windows_shot_req.txt   the name of the picture the harness is asked to take; the harness writes the same name into windows_shot_ack.txt when it has
-- Public Lua API only.

local OUT_FILE, REQ_FILE, ACK_FILE = "windows_out.txt", "windows_shot_req.txt", "windows_shot_ack.txt"

local function read_text(name)
	local reader = getFileReader(name, false)
	if not reader then return nil end
	local rows = {}
	while true do
		local line = reader:readLine()
		if line == nil then break end
		rows[#rows + 1] = line
	end
	reader:close()
	return table.concat(rows, "\n")
end

local function encode(value)
	local kind = type(value)
	if kind == "nil" then return "null" end
	if kind == "boolean" then return tostring(value) end
	if kind == "number" then
		if value ~= value or value == math.huge or value == -math.huge then return "null" end
		if value == math.floor(value) and math.abs(value) < 2 ^ 53 then return string.format("%d", value) end
		return string.format("%.17g", value)
	end
	if kind == "string" then
		local escaped = string.gsub(value, '[%c"\\]', function(c) return string.format("\\u%04x", string.byte(c)) end)
		return '"' .. escaped .. '"'
	end
	if kind == "table" then
		local parts = {}
		local empty = true
		for _ in pairs(value) do empty = false break end
		if empty or #value > 0 then
			for i = 1, #value do parts[#parts + 1] = encode(value[i]) end
			return "[" .. table.concat(parts, ",") .. "]"
		end
		for key, item in pairs(value) do parts[#parts + 1] = encode(tostring(key)) .. ":" .. encode(item) end
		return "{" .. table.concat(parts, ",") .. "}"
	end
	return '"' .. tostring(value) .. '"'
end

local frame, in_game, finished = 0, false, false
local P = {}

function P.emit(tag, row)
	local writer = getFileWriter(OUT_FILE, true, true)
	writer:write('{"kind":"probe","tag":' .. encode(tag) .. ',"f":' .. frame .. ',"d":' .. encode(row) .. "}\n")
	writer:close()
end

function P.wait(count) for _ = 1, count or 1 do coroutine.yield() end end
function P.in_game() return in_game end
function P.done() finished = true P.emit("end", {}) end

function P.shot(name)
	local writer = getFileWriter(REQ_FILE, true, false)
	writer:write(name .. "\n")
	writer:close()
	for _ = 1, 3000 do
		P.wait(5)
		local answer = read_text(ACK_FILE)
		if answer and answer:match("^" .. name .. "%s*$") then return end
	end
end

-- Mouse input, the same calls as the probe mod's (the harness presses them on the display and writes the sequence number done to the ack file).
local KEYS_FILE, KEYS_ACK = "windows_keys.txt", "windows_keys_ack.txt"
local key_seq = 0

local function send_input(action, arg)
	key_seq = key_seq + 1
	local writer = getFileWriter(KEYS_FILE, true, true)
	writer:write(key_seq .. "|" .. action .. "|" .. arg .. "\n")
	writer:close()
	for _ = 1, 3000 do
		local answer = read_text(KEYS_ACK)
		if answer and tonumber(answer:match("^%d+")) and tonumber(answer:match("^%d+")) >= key_seq then return true end
		coroutine.yield()
	end
	return false
end

function P.mouse(x, y) return send_input("move", math.floor(x) .. "," .. math.floor(y)) end
function P.mousedown(button) return send_input("mousedown", tostring(button or 1)) end
function P.mouseup(button) return send_input("mouseup", tostring(button or 1)) end
function P.click(button)
	P.mousedown(button)
	P.wait(3)
	return P.mouseup(button)
end

local thread

local function step()
	if finished then return end
	if not thread then
		local body = loadstring(read_text("windows_body.lua"), "windows_body")()
		local description = loadstring(read_text("windows_desc.lua"), "windows_desc")()
		thread = coroutine.create(function() body(P, description) end)
	end
	frame = frame + 1
	local ok, err = coroutine.resume(thread)
	if not ok then P.emit("error", { message = tostring(err) }) finished = true end
end

Events.OnFETick.Add(function() if not in_game then step() end end)
Events.OnTickEvenPaused.Add(function() if in_game then step() end end)
Events.OnGameStart.Add(function() in_game = true end)
Events.OnSave.Add(function() P.emit("build_done", {}) end)
