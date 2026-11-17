-- Our side of the stock-unit-tests oracle (task UNIT-TESTS; the harness is tools/parity/unit_tests/run_ours.py, PZR_MENU_DRIVER): gives unit_tests_body.lua (the same text the stock
-- client runs through the probe mod) the helper table P and runs it as a coroutine, one step a frame. The files are in the cache's Lua folder:
--   unit_tests_body.lua, ut_desc.lua (the description table)   read
--   ut_out.txt          one JSON line per P.emit, like the probe mod's mod_output.jsonl: {"kind":"probe","tag":...,"d":...}
--   ut_shot_req.txt     the name of the picture the harness is asked to take; the harness writes the same name into ut_shot_ack.txt when it has
-- Public Lua API only.

local OUT_FILE, REQ_FILE, ACK_FILE = "ut_out.txt", "ut_shot_req.txt", "ut_shot_ack.txt"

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
local P = { capture_run_errors = true }

function P.emit(tag, row)
	local writer = getFileWriter(OUT_FILE, true, true)
	writer:write('{"kind":"probe","tag":' .. encode(tag) .. ',"f":' .. frame .. ',"d":' .. encode(row) .. "}\n")
	writer:close()
end

function P.wait(count) for _ = 1, count or 1 do coroutine.yield() end end
function P.in_game() return in_game end
function P.done()
	finished = true
	P.emit("end", {})
	local writer = getFileWriter(OUT_FILE, true, true)
	writer:write('{"kind":"end"}\n')
	writer:close()
end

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

local thread

local function step()
	if finished then return end
	if not thread then
		local body = loadstring(read_text("unit_tests_body.lua"), "unit_tests_body")()
		thread = coroutine.create(function() body(P, {}) end)
	end
	frame = frame + 1
	local ok, err = coroutine.resume(thread)
	if not ok then P.emit("error", { message = tostring(err) }) finished = true end
end

Events.OnFETick.Add(function() if not in_game then step() end end)
Events.OnTickEvenPaused.Add(function() if in_game then step() end end)
Events.OnGameStart.Add(function() in_game = true end)
Events.OnSave.Add(function() P.emit("build_done", {}) end)
