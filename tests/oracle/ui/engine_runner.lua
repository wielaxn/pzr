-- The engine-side probe runner of the harness ui_tree (the stock side is tools/oracle_mod/client_mods/pzr_ui): runs the oracle's probe scripts (tests/oracle/ui/probes/A_*.lua) on the engine the way the stock
-- client's probe mod runs them: one coroutine per script, resumed once per frame from OnRenderTick, P.wait(n) yields n frames, P.emit(tag, table)
-- writes one row. The rows are the lines of mod_output.jsonl, which tests/oracle/ui/check_A.py reads.
-- `P.shot(name)` asks the host for the picture of the frame: the example `ui_draw_probe` writes it.
-- The examples `ui_tree_probe` and `ui_draw_probe` load this file and the scripts (PZR_SCRIPTS: a list of {name =, text =}) and run frames until the runner is done.

local lines = {}
local frame = 0
local scriptIndex, currentThread = 0, nil
local rootBefore = nil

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

local function emit(row) lines[#lines + 1] = encode(row) end

P = {}
function P.emit(tag, tbl)
	emit({ kind = "probe", tag = tag, f = frame, ms = getTimestampMs(), d = tbl })
	-- A host that writes the audio call trace (PZR_MARK, the audio_trace probe) puts the scenario's steps into it, in order with the calls.
	if tag == "mark" and PZR_MARK then PZR_MARK(tbl.name, frame) end
end
function P.frame() return frame end
function P.ms() return getTimestampMs() end
function P.wait(n) for _ = 1, (n or 1) do coroutine.yield() end end
-- Waits until the frame clock has moved on by the given milliseconds (the host's frames are a fixed step, so this is a count of frames).
function P.waitMs(ms)
	local start = getTimestampMs()
	while getTimestampMs() - start < ms do coroutine.yield() end
end
-- The stock's pointer row is the requested row minus one (measured, spec/ui/element-tree.md oracle results), so a probe that asks for a row gets the row before it.
-- A host that gives devices (`PZR_INPUT`, the example `ui_input_probe`) takes the pointer, the buttons, the keys and the wheel as the stock's
-- window would; a host with none moves the pointer directly.
function P.mouse(x, y)
	if PZR_INPUT then return PZR_INPUT("move", math.floor(x) .. "," .. math.floor(y)) end
	setMouseXY(math.floor(x), math.floor(y) - 1)
end
local function send(action, argument) if PZR_INPUT then return PZR_INPUT(action, argument) end end
function P.keydown(name) return send("down", name) end
function P.keyup(name) return send("up", name) end
function P.key(name) send("down", name) P.wait(2) return send("up", name) end
function P.type(text) return send("type", text) end
function P.wheel(direction) return send("wheel", tostring(direction > 0 and 1 or -1)) end
function P.mousedown(button) return send("mousedown", tostring(button or 1)) end
function P.mouseup(button) return send("mouseup", tostring(button or 1)) end
function P.click(button)
	send("mousedown", tostring(button or 1)) P.wait(3)
	return send("mouseup", tostring(button or 1))
end
-- A picture of the frame that is finished now (the engine draws the frame, then resumes the scripts): the host takes the names after each frame
-- (PZR_TAKE_SHOTS) and writes the picture it painted to shots/<name>.png.
local requestedShots = {}
function P.shot(name)
	requestedShots[#requestedShots + 1] = name
	-- The stock's screenshot takes three frames before the script goes on (its event counts over a script with two pictures are 14 in 14 frames).
	P.wait(3)
end
function PZR_TAKE_SHOTS()
	local names = table.concat(requestedShots, "\n")
	requestedShots = {}
	return names
end

local function rootElements()
	local set, list = {}, UIManager.getUI()
	for i = 0, list:size() - 1 do set[list:get(i)] = true end
	return set, list
end

-- Elements a script added to the root are removed when it ends, so the next script starts from the same screen.
local function removeAddedElements()
	if not rootBefore then return end
	local _, list = rootElements()
	local extra = {}
	for i = 0, list:size() - 1 do
		local element = list:get(i)
		if not rootBefore[element] then extra[#extra + 1] = element end
	end
	for _, element in ipairs(extra) do UIManager.RemoveElement(element) end
	rootBefore = nil
end

local function finishScript(name)
	emit({ kind = "script_end", script = name, f = frame, ms = getTimestampMs() })
	currentThread = nil
	removeAddedElements()
end

local function step()
	if currentThread then
		local name = PZR_SCRIPTS[scriptIndex].name
		local ok, err = coroutine.resume(currentThread)
		if not ok then
			emit({ kind = "error", where = "script", script = name, message = tostring(err) })
			currentThread = nil
			removeAddedElements()
		elseif coroutine.status(currentThread) == "dead" then
			finishScript(name)
		end
		return
	end
	local nextScript = PZR_SCRIPTS[scriptIndex + 1]
	if not nextScript then
		PZR_DONE = true
		return
	end
	scriptIndex = scriptIndex + 1
	local fn, err = loadstring(nextScript.text, nextScript.name)
	if not fn then
		emit({ kind = "error", where = "compile", script = nextScript.name, message = tostring(err) })
		return
	end
	rootBefore = rootElements()
	emit({ kind = "script_start", script = nextScript.name, context = "menu", f = frame, ms = getTimestampMs() })
	currentThread = coroutine.create(fn)
end

Events.OnRenderTick.Add(function()
	frame = frame + 1
	step()
end)

function PZR_OUTPUT() return table.concat(lines, "\n") end
