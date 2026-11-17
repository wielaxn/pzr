-- pzr_ui, client half: user-interface probes and the call census of the stock client (tools/oracle/ui_oracle.py). Public Lua API only.
-- Input   <cachedir>/Lua/pzr_ui.txt, "|"-separated lines:
--   script|NAME      a Lua file in <cachedir>/Lua/ run as a coroutine with the helper table P (several lines: run in order). The file's first line
--                    `-- context: menu` runs it at the main menu, `-- context: world` after the solo world was started by this mod.
--   repl|1           also run Lua snippets that the runner writes to pzr_ui_cmd.txt ("#id" first line, then code); the answer is pzr_ui_repl_out.txt
--   census|1         wrap the engine API (instance methods, class-table functions, global functions, library functions, the Lua callbacks the
--                    engine invokes on interface tables) and count the events; the helper P.phase(name) writes the counts since the last mark
--   census_only|a,b  limit the wrapping to the groups methods, statics, globals, lib, callbacks (events are always counted)
--   solo|1           start the solo world even when no script asks for it
-- Output  <cachedir>/Lua/pzr_ui_out.txt, JSON lines: ready, state, probe (P.emit), census (P.phase), surface, error, end.
-- Input requests <cachedir>/Lua/pzr_ui_keys.txt: "seq|act|arg" (act: down, up, move, mousedown, mouseup, type, shot); the runner does them on the hidden
-- display and writes seq to pzr_ui_keys_ack.txt.
--
-- Helper table P (for scripts): P.start_solo()  P.emit(tag, tbl)  P.wait(frames)  P.waitMs(ms)  P.mouse(x, y)  P.click(button)  P.key(name)  P.keydown(name)  P.keyup(name)
--   P.type(text)  P.trace(name, max)  P.traceStop()  P.wheel(dir)  P.mousedown(b)  P.mouseup(b)  P.shot(name)  P.phase(name)  P.frame()  P.ms()  P.done()  P.surface()  P.call(obj, method, ...)  P.world()  P.spawn(fn)
-- The census wraps the library tables in place, so the mod keeps its own copies and does not count its own use.
local function copyTable(t) local c = {} for k, v in pairs(t) do c[k] = v end return c end
local string, table, math, os = copyTable(string), copyTable(table), copyTable(math), copyTable(os)
-- The game's own table.sort overflowed the stack once on 541 strings inside an event handler (census run s1; question ui.census.sort.001), so the mod sorts by merge.
local function sortStrings(t)
	local n = #t
	local width, src, dst = 1, t, {}
	while width < n do
		local i = 1
		while i <= n do
			local mid, hi = math.min(i + width, n + 1), math.min(i + 2 * width, n + 1)
			local a, b, k = i, mid, i
			while a < mid and b < hi do
				if src[b] < src[a] then dst[k] = src[b] b = b + 1 else dst[k] = src[a] a = a + 1 end
				k = k + 1
			end
			while a < mid do dst[k] = src[a] a = a + 1 k = k + 1 end
			while b < hi do dst[k] = src[b] b = b + 1 k = k + 1 end
			i = i + 2 * width
		end
		src, dst = dst, src
		width = width * 2
	end
	if src ~= t then for i = 1, n do t[i] = src[i] end end
	return t
end
local getTimestampMs, getFileWriter, getFileReader = getTimestampMs, getFileWriter, getFileReader
local OUT, CFGFILE, CMDFILE, REPLOUT = "pzr_ui_out.txt", "pzr_ui.txt", "pzr_ui_cmd.txt", "pzr_ui_repl_out.txt"
local KEYS, KEYACK = "pzr_ui_keys.txt", "pzr_ui_keys_ack.txt"
local MENU_SETTLE_FRAMES = 180
local WORLD_SETTLE_FRAMES = 420
local FLUSH_FRAMES = 20
local CMD_POLL_FRAMES = 20
local SIG_CALLS = 6          -- the first calls of a name whose argument kinds are recorded
local SIG_MAX = 4            -- distinct argument-kind lists kept per name
local EVSEQ_MAX = 3000        -- the first event firings recorded in order (run-length coded; the per-frame events are left out)
local EVSEQ_SKIP = { OnPreUIDraw = true, OnPostUIDraw = true, OnRenderTick = true, OnPostRender = true, OnTick = true, OnTickEvenPaused = true, OnPlayerUpdate = true, OnZombieUpdate = true, OnFETick = true, OnMouseMove = true, OnRenderUpdate = true,
	LoadGridsquare = true, LoadChunk = true, OnFillContainer = true, OnObjectAboutToBeRemoved = true, OnTileRemoved = true, OnKeyKeepPressed = true }

local cfg = { scripts = {}, repl = false, census = false, only = nil, solo = false }
local frame, inGame, gameStartFrame = 0, false, 0
local state = "boot"
local lines = {}
local menuReadyFrame = nil
local lastCmdId = nil
local threads = {}
local phaseMs, phaseName = nil, "start"

local function say(msg) print("[pzr_ui] f=" .. frame .. " " .. msg) end

-- ---------------------------------------------------------------- small helpers
local function escapeChar(c) return string.format("\\u%04x", string.byte(c)) end
local function jstr(s) return '"' .. string.gsub(tostring(s), '[%c"\\]', escapeChar) .. '"' end

local function num(v)
	if type(v) ~= "number" then return "null" end
	if v ~= v or v == math.huge or v == -math.huge then return "null" end
	if v == math.floor(v) and v > -1e15 and v < 1e15 then return string.format("%.0f", v) end
	return string.format("%.6f", v)
end

local function isList(v)
	if #v > 0 then return true end
	for _ in pairs(v) do return false end
	return true
end

local function enc(v)
	local t = type(v)
	if t == "number" then return num(v) end
	if t == "boolean" then return tostring(v) end
	if t == "string" then return jstr(v) end
	if t == "table" then
		if isList(v) then
			local parts = {}
			for i = 1, #v do parts[i] = enc(v[i]) end
			return "[" .. table.concat(parts, ",") .. "]"
		end
		local parts = {}
		for k, val in pairs(v) do parts[#parts + 1] = jstr(k) .. ":" .. enc(val) end
		sortStrings(parts)
		return "{" .. table.concat(parts, ",") .. "}"
	end
	return "null"
end

local function flush()
	if #lines == 0 then return end
	local w = getFileWriter(OUT, true, true)
	if not w then return end
	w:write(table.concat(lines, "\n") .. "\n")
	w:close()
	lines = {}
end

local function emit(tbl)
	lines[#lines + 1] = enc(tbl)
	if #lines >= 200 then flush() end
end

local function readLines(name)
	local r = getFileReader(name, false)
	if not r then return nil end
	local out = {}
	local line = r:readLine()
	while line do out[#out + 1] = line line = r:readLine() end
	r:close()
	return out
end

local function split(text, sep)
	local out = {}
	for piece in string.gmatch(text .. sep, "(.-)" .. string.gsub(sep, "%p", "%%%0")) do out[#out + 1] = piece end
	return out
end

local function call(obj, name, ...)
	if obj == nil then return nil end
	local ok, f = pcall(function() return obj[name] end)
	if not ok or f == nil then return nil end
	local ok2, v = pcall(f, obj, ...)
	if ok2 then return v end
	return nil
end

local function readConfig()
	local ls = readLines(CFGFILE)
	if not ls then return false end
	for _, line in ipairs(ls) do
		local f = split(line, "|")
		if f[1] == "script" then cfg.scripts[#cfg.scripts + 1] = f[2]
		elseif f[1] == "repl" then cfg.repl = f[2] == "1"
		elseif f[1] == "census" then cfg.census = f[2] == "1"
		elseif f[1] == "solo" then cfg.solo = f[2] == "1"
		elseif f[1] == "census_only" then
			cfg.only = {}
			for _, g in ipairs(split(f[2], ",")) do cfg.only[g] = true end
		end
	end
	return true
end

-- ---------------------------------------------------------------- the call census
local COUNTS, LAST, NAMES, SIGN, SIGS, NAMED = {}, {}, {}, {}, {}, {}
local nextId = 0
local CLASSOF = {}      -- metatable -> class name, for the argument kinds
local EVC, EVLAST, EVSIG = {}, {}, {}
local evSeq, evSeqLast, evSeqCount = {}, nil, 0
local SKIP_GLOBALS = { pairs = true, ipairs = true, next = true, type = true, tostring = true, tonumber = true, pcall = true, xpcall = true,
	select = true, unpack = true, rawget = true, rawset = true, rawequal = true, setmetatable = true, getmetatable = true, loadstring = true,
	load = true, error = true, assert = true, collectgarbage = true, getfenv = true, setfenv = true, dofile = true, require = true, print = true }
local CALLBACKS = { "prerender", "render", "update", "onResize", "onMouseDown", "onMouseUp", "onMouseMove", "onMouseMoveOutside", "onMouseUpOutside",
	"onMouseDownOutside", "onMouseWheel", "onRightMouseDown", "onRightMouseUp", "onRightMouseDownOutside", "onRightMouseUpOutside",
	"onMouseDoubleClick", "onFocus", "onScrollPosChanged", "onKeyPress", "onKeyRelease", "onKeyRepeat", "onGainJoypadFocus", "onLoseJoypadFocus",
	"onJoypadDown", "onJoypadDirUp", "onJoypadDirDown", "onJoypadDirLeft", "onJoypadDirRight", "onJoypadBeforeDeactivate", "onJoypadReactivate",
	"onJoypadReactivate", "onJoypadRepeat", "onLoseJoypadFocus", "new", "createChildren", "initialise", "instantiate", "setVisible", "addChild",
	"removeChild", "bringToTop", "onOptionMouseDown", "onClick", "onTextChange", "onCommandEntered", "onPressDown", "onPressUp", "onKeyPressed",
	"onTick", "onTickBox", "onSelectChange" }

local function kindOf(v)
	local t = type(v)
	if t == "number" then if v == math.floor(v) then return "i" else return "n" end end
	if t == "userdata" then
		local mt = getmetatable(v)
		local c = mt and CLASSOF[mt]
		if c then return "u:" .. c end
		return "u"
	end
	if t == "table" then return "t" end
	if t == "string" then return "s" end
	if t == "boolean" then return "b" end
	if t == "function" then return "f" end
	return t
end

local function signature(...)
	local n = select("#", ...)
	local parts = {}
	for i = 1, n do parts[i] = kindOf((select(i, ...))) end
	return table.concat(parts, ",")
end

local function recordSig(id, ...)
	local sig = signature(...)
	local list = SIGS[id]
	if not list then list = {} SIGS[id] = list end
	for _, s in ipairs(list) do if s == sig then return end end
	if #list < SIG_MAX then list[#list + 1] = sig end
end

-- A call trace: P.trace(name, maxCalls) records the next wrapped calls in order (their numbers as given, other values as kinds), P.traceStop() writes them.
local TRACE = { on = false, n = 0, max = 0, calls = {}, name = nil, start = 0 }
local TRACE_ARGS = 12
local TRACE_STR = 24

local function traceCall(id, ...)
	if TRACE.n >= TRACE.max then TRACE.on = false return end
	TRACE.n = TRACE.n + 1
	local rec = { id }
	for i = 1, math.min(select("#", ...), TRACE_ARGS) do
		local v = (select(i, ...))
		local t = type(v)
		if t == "number" or t == "boolean" then rec[#rec + 1] = v
		elseif t == "string" then rec[#rec + 1] = "s:" .. string.sub(v, 1, TRACE_STR)
		elseif v == nil then rec[#rec + 1] = "nil"
		else rec[#rec + 1] = kindOf(v) end
	end
	TRACE.calls[TRACE.n] = rec
end

local function wrap(orig, label)
	nextId = nextId + 1
	local id = nextId
	NAMES[id] = label
	COUNTS[id] = 0
	LAST[id] = 0
	SIGN[id] = 0
	return function(...)
		COUNTS[id] = COUNTS[id] + 1
		if TRACE.on then traceCall(id, ...) end
		if SIGN[id] < SIG_CALLS then
			SIGN[id] = SIGN[id] + 1
			recordSig(id, ...)
		end
		return orig(...)
	end
end

local function shortClass(cls) return (string.gsub(string.gsub(tostring(cls), "^class ", ""), "^interface ", "")) end

local function wantGroup(g) return not cfg.only or cfg.only[g] end

local function wrapMethods()
	local classes = {}
	for cls, mt in pairs(__classmetatables) do
		local name = shortClass(cls)
		CLASSOF[mt] = string.gsub(name, "^.*%.", "")
		classes[#classes + 1] = { name = name, mt = mt }
	end
	local count = 0
	for _, c in ipairs(classes) do
		local idx = rawget(c.mt, "__index")
		if type(idx) == "table" then
			local keys = {}
			for k, v in pairs(idx) do if type(v) == "function" then keys[#keys + 1] = k end end
			for _, k in ipairs(keys) do
				idx[k] = wrap(idx[k], "M|" .. c.name .. "|" .. tostring(k))
				count = count + 1
			end
		end
	end
	return count
end

local function wrapTable(tbl, prefix, depth)
	local keys, count = {}, 0
	for k, v in pairs(tbl) do
		if type(v) == "function" then keys[#keys + 1] = k end
	end
	for _, k in ipairs(keys) do
		tbl[k] = wrap(tbl[k], prefix .. "|" .. tostring(k))
		count = count + 1
	end
	return count
end

local function wrapStatics()
	local roots, count = {}, 0
	for name, v in pairs(_G) do
		if type(v) == "table" and rawget(v, "class") ~= nil and not string.find(tostring(name), "^Pzr") then roots[#roots + 1] = { name = tostring(name), tbl = v } end
	end
	for _, r in ipairs(roots) do
		count = count + wrapTable(r.tbl, "S|" .. r.name)
	end
	return count
end

local function wrapGlobals()
	local names, count = {}, 0
	for name, v in pairs(_G) do
		if type(v) == "function" and not SKIP_GLOBALS[name] and not string.find(tostring(name), "^Pzr") then names[#names + 1] = name end
	end
	for _, name in ipairs(names) do
		_G[name] = wrap(_G[name], "G|" .. tostring(name))
		count = count + 1
	end
	return count
end

local function wrapLibraries()
	local count = 0
	for _, libName in ipairs({ "string", "table", "math", "os", "coroutine" }) do
		local lib = _G[libName]
		if type(lib) == "table" and libName ~= "coroutine" then count = count + wrapTable(lib, "L|" .. libName) end
	end
	return count
end

local function wrapCallbacks()
	local count, seen = 0, {}
	local roots = {}
	for name, v in pairs(_G) do
		if type(v) == "table" and rawget(v, "class") == nil and name ~= "_G" and name ~= "__classmetatables" and not string.find(tostring(name), "^Pzr")
			and type(rawget(v, "Type")) == "string" then roots[#roots + 1] = { name = tostring(name), tbl = v } end
	end
	for _, r in ipairs(roots) do
		for _, cb in ipairs(CALLBACKS) do
			local f = rawget(r.tbl, cb)
			if type(f) == "function" then
				r.tbl[cb] = wrap(f, "C|" .. r.name .. "|" .. cb)
				count = count + 1
			end
		end
	end
	return count
end

local function countEvents()
	local n = 0
	for name, ev in pairs(Events) do
		if type(ev) == "table" and type(ev.Add) == "function" then
			EVC[name] = 0
			EVLAST[name] = 0
			ev.Add(function(...)
				EVC[name] = EVC[name] + 1
				if TRACE.on and TRACE.n < TRACE.max then TRACE.n = TRACE.n + 1 TRACE.calls[TRACE.n] = { "E:" .. name } end
				if EVC[name] <= 3 then
					local sig = signature(...)
					local list = EVSIG[name]
					if not list then list = {} EVSIG[name] = list end
					for _, s in ipairs(list) do if s == sig then return end end
					if #list < SIG_MAX then list[#list + 1] = sig end
				end
				if evSeqCount < EVSEQ_MAX and not EVSEQ_SKIP[name] then
					if evSeqLast and evSeq[#evSeq][1] == name then evSeq[#evSeq][2] = evSeq[#evSeq][2] + 1
					else evSeq[#evSeq + 1] = { name, 1, frame } evSeqCount = evSeqCount + 1 end
					evSeqLast = name
				end
			end)
			n = n + 1
		end
	end
	return n
end

local function installCensus()
	local report = {}
	if wantGroup("methods") then report.methods = wrapMethods() end
	if wantGroup("statics") then report.statics = wrapStatics() end
	if wantGroup("globals") then report.globals = wrapGlobals() end
	if wantGroup("lib") then report.lib = wrapLibraries() end
	if wantGroup("callbacks") then report.callbacks = wrapCallbacks() end
	report.events = countEvents()
	report.wrapped = nextId
	say("census installed " .. enc(report))
	emit({ kind = "census_installed", report = report, ms = getTimestampMs() })
end

local function snapshot(name)
	local calls, names, sigs, ev = {}, {}, {}, {}
	for id = 1, nextId do
		local d = COUNTS[id] - LAST[id]
		if d ~= 0 then
			LAST[id] = COUNTS[id]
			calls[tostring(id)] = d
			if not NAMED[id] then
				NAMED[id] = true
				names[tostring(id)] = NAMES[id]
			end
			if SIGS[id] and not NAMED["s" .. id] then NAMED["s" .. id] = true sigs[tostring(id)] = SIGS[id] end
		end
	end
	local evsigs = {}
	for n, c in pairs(EVC) do
		local d = c - EVLAST[n]
		if d ~= 0 then ev[n] = d EVLAST[n] = c if EVSIG[n] and not NAMED["e" .. n] then NAMED["e" .. n] = true evsigs[n] = EVSIG[n] end end
	end
	local now = getTimestampMs()
	emit({ kind = "census", ph = name, ms = now, span_ms = phaseMs and (now - phaseMs) or 0, calls = calls, names = names, sigs = sigs, ev = ev, evsigs = evsigs })
	phaseMs = now
end

-- ---------------------------------------------------------------- the helpers a script calls
P = {}
local keySeq = 0

function P.emit(tag, tbl) emit({ kind = "probe", tag = tag, f = frame, ms = getTimestampMs(), d = tbl }) end
function P.frame() return frame end
function P.ms() return getTimestampMs() end
function P.call(obj, name, ...) return call(obj, name, ...) end
function P.wait(n) for _ = 1, (n or 1) do coroutine.yield() end end
function P.waitMs(ms)
	local t0 = getTimestampMs()
	while getTimestampMs() - t0 < ms do coroutine.yield() end
end
function P.spawn(fn) local co = coroutine.create(fn) threads[#threads + 1] = co return co end
function P.world() return inGame end
function P.trace(name, maxCalls)
	TRACE.name, TRACE.max, TRACE.n, TRACE.calls, TRACE.start, TRACE.on = name, maxCalls or 4000, 0, {}, frame, true
end
function P.traceStop()
	TRACE.on = false
	local used, names = {}, {}
	for _, rec in ipairs(TRACE.calls) do
		local id = rec[1]
		if type(id) == "number" and not used[id] then used[id] = true names[tostring(id)] = NAMES[id] end
	end
	emit({ kind = "trace", name = TRACE.name, f = TRACE.start, f_end = frame, n = TRACE.n, names = names, calls = TRACE.calls })
	TRACE.calls = {}
end
function P.phase(name)
	if cfg.census then
		snapshot(phaseName)
	end
	phaseName = name
	emit({ kind = "phase", ph = name, f = frame, ms = getTimestampMs() })
end

local function sendInput(action, arg)
	keySeq = keySeq + 1
	local w = getFileWriter(KEYS, true, true)
	if w then w:write(keySeq .. "|" .. action .. "|" .. arg .. "\n") w:close() end
	local t0 = getTimestampMs()
	while getTimestampMs() - t0 < 15000 do
		local ls = readLines(KEYACK)
		if ls and tonumber(ls[1]) and tonumber(ls[1]) >= keySeq then return true end
		coroutine.yield()
	end
	emit({ kind = "error", where = "input", message = "no answer for request " .. keySeq })
	return false
end
function P.keydown(name) return sendInput("down", name) end
function P.keyup(name) return sendInput("up", name) end
function P.key(name) sendInput("down", name) P.wait(2) return sendInput("up", name) end
function P.type(text) return sendInput("type", text) end
function P.wheel(dir) return sendInput("click", dir > 0 and "4" or "5") end
function P.mouse(x, y) return sendInput("move", math.floor(x) .. "," .. math.floor(y)) end
function P.click(button)
	local b = tostring(button or 1)
	sendInput("mousedown", b) P.wait(3)
	return sendInput("mouseup", b)
end
function P.mousedown(b) return sendInput("mousedown", tostring(b or 1)) end
function P.mouseup(b) return sendInput("mouseup", tostring(b or 1)) end
function P.shot(name) return sendInput("shot", name) end
local function emitEventOrder()
	local seq = {}
	for i, e in ipairs(evSeq) do seq[i] = { e[1], e[2], e[3] } end
	emit({ kind = "evseq", seq = seq })
end
function P.done() emitEventOrder() emit({ kind = "end", ms = getTimestampMs() }) flush() state = "done" end

-- the client's whole Lua-visible surface as seen at the menu: classes with method names, class tables with member kinds, global functions, events
function P.surface()
	local function sorted(t) local ks = {} for k in pairs(t) do ks[#ks + 1] = tostring(k) end sortStrings(ks) return ks end
	for cls, mt in pairs(__classmetatables) do
		local idx = rawget(mt, "__index")
		emit({ kind = "surface", what = "class", name = shortClass(cls), methods = type(idx) == "table" and sorted(idx) or {} })
	end
	for name, v in pairs(_G) do
		local t = type(v)
		if t == "function" then emit({ kind = "surface", what = "function", name = tostring(name) })
		elseif t == "table" and rawget(v, "class") ~= nil then
			local members = {}
			for k, m in pairs(v) do members[#members + 1] = tostring(k) .. ":" .. type(m) end
			sortStrings(members)
			emit({ kind = "surface", what = "classtable", name = tostring(name), class = shortClass(rawget(v, "class")), members = members })
		end
	end
	for name in pairs(Events) do emit({ kind = "surface", what = "event", name = tostring(name) }) end
	flush()
end

-- ---------------------------------------------------------------- scripts
local scriptIndex, currentThread, currentContext = 0, nil, nil
local soloStarted = false

local function scriptContext(name)
	local ls = readLines(name)
	if not ls then return nil, nil end
	local ctx = string.match(ls[1] or "", "^%-%-%s*context:%s*(%a+)") or "menu"
	return ctx, table.concat(ls, "\n")
end

local function startSolo()
	local ms = MainScreen and MainScreen.instance
	if not (ms and ms.soloScreen and ms.soloScreen.panels and ActiveMods) then return false end
	soloStarted = true
	emit({ kind = "state", state = "loading", f = frame, ms = getTimestampMs() })
	if cfg.census then snapshot(phaseName) phaseName = "newgame_start" end
	local ok, err = pcall(function()
		ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
		ms.soloScreen:setVisible(true)
		ms.soloScreen:onItemClick(ms.soloScreen.panels[1], 0, 0)
		ms.soloScreen:clickPlay()
	end)
	say("solo start " .. tostring(ok) .. " " .. tostring(err))
	return true
end

-- For a menu-context script that plays the creation screens itself: starts the solo world (and tells the runner the loading screen is up, so that it clicks it away).
function P.start_solo() return startSolo() end

local SCREEN_PRESS_FIRST, SCREEN_PRESS_REPEAT = 60, 300
local screenSeen = {}
local function advanceScreen(name, screen)
	if not (screen and screen.getIsVisible and screen:getIsVisible()) then screenSeen[name] = nil return end
	if not screenSeen[name] and cfg.census then snapshot(phaseName) phaseName = "screen_" .. name end
	screenSeen[name] = screenSeen[name] or frame
	if (frame - screenSeen[name]) % SCREEN_PRESS_REPEAT == SCREEN_PRESS_FIRST then
		say(name .. " screen: pressing NEXT")
		screen:onOptionMouseDown({ internal = "NEXT" })
	end
end

local function advanceCreationScreens()
	if inGame or not soloStarted then return end
	local main = MainScreen and MainScreen.instance
	advanceScreen("world", WorldSelect and WorldSelect.instance)
	if main and main.sandOptions and main.sandOptions.getIsVisible and main.sandOptions:getIsVisible()
		and (frame - (screenSeen.sand or frame)) % SCREEN_PRESS_REPEAT == SCREEN_PRESS_FIRST then
		screenSeen.sand = screenSeen.sand or frame
		pcall(function() main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) end)
	end
	advanceScreen("spawn", MapSpawnSelect and MapSpawnSelect.instance)
	advanceScreen("occupation", main and main.charCreationProfession)
	advanceScreen("appearance", main and main.charCreationMain)
end

-- Elements a script added to the root are removed when it ends, so the next script starts from the same screen.
local rootBefore = nil
local function rootElements()
	local set, list = {}, nil
	local ok = pcall(function() list = UIManager.getUI() end)
	if ok and list then for i = 0, list:size() - 1 do set[list:get(i)] = true end end
	return set, list
end
local function removeAddedElements()
	if not rootBefore then return end
	local _, list = rootElements()
	if not list then return end
	local extra = {}
	for i = 0, list:size() - 1 do
		local el = list:get(i)
		if not rootBefore[el] then extra[#extra + 1] = el end
	end
	for _, el in ipairs(extra) do pcall(function() UIManager.RemoveElement(el) end) end
	rootBefore = nil
end
local worldWaitFrames = 0
local function stepScripts()
	if currentThread then
		local ok, err = coroutine.resume(currentThread)
		if not ok then emit({ kind = "error", where = "script", script = cfg.scripts[scriptIndex], message = tostring(err) }) flush() currentThread = nil removeAddedElements()
		elseif coroutine.status(currentThread) == "dead" then
			emit({ kind = "script_end", script = cfg.scripts[scriptIndex], f = frame, ms = getTimestampMs() })
			currentThread = nil
			removeAddedElements()
		end
		return
	end
	local nextName = cfg.scripts[scriptIndex + 1]
	if not nextName then
		if not cfg.repl and state ~= "done" then P.done() end
		return
	end
	local ctx, text = scriptContext(nextName)
	if not ctx then
		emit({ kind = "error", where = "script", message = "no file " .. nextName }) flush()
		scriptIndex = scriptIndex + 1
		return
	end
	if ctx == "world" and not (inGame and frame - gameStartFrame >= WORLD_SETTLE_FRAMES) then
		if not soloStarted then startSolo() end
		return
	end
	scriptIndex = scriptIndex + 1
	local fn, err = loadstring(text, nextName)
	if not fn then emit({ kind = "error", where = "compile", script = nextName, message = tostring(err) }) flush() return end
	rootBefore = rootElements()
	emit({ kind = "script_start", script = nextName, context = ctx, f = frame, ms = getTimestampMs() })
	currentThread = coroutine.create(fn)
end

local function pollCommand()
	local ls = readLines(CMDFILE)
	if not ls or not ls[1] or ls[1] == lastCmdId then return end
	lastCmdId = ls[1]
	table.remove(ls, 1)
	local code = table.concat(ls, "\n")
	local out = { lastCmdId }
	local fn, err = loadstring(code, "repl")
	if not fn then out[#out + 1] = "COMPILE ERROR " .. tostring(err)
	else
		local ok, res = pcall(fn)
		out[#out + 1] = (ok and "OK " or "ERROR ") .. tostring(res)
	end
	local w = getFileWriter(REPLOUT, true, false)
	if w then w:write(table.concat(out, "\n") .. "\n") w:close() end
end

local function runThreads()
	local keep = {}
	for _, co in ipairs(threads) do
		local ok, err = coroutine.resume(co)
		if not ok then emit({ kind = "error", where = "thread", message = tostring(err) }) flush()
		elseif coroutine.status(co) ~= "dead" then keep[#keep + 1] = co end
	end
	threads = keep
end

local function onRenderStep()
	frame = frame + 1
	if frame % FLUSH_FRAMES == 0 then flush() end
	if frame % 600 == 0 then say("heartbeat state=" .. state .. " inGame=" .. tostring(inGame)) end
	advanceCreationScreens()
	if state == "boot" then
		local main = MainScreen and MainScreen.instance
		if menuReadyFrame and frame - menuReadyFrame >= MENU_SETTLE_FRAMES and main then
			state = "run"
			emit({ kind = "ready", where = "menu", f = frame, ms = getTimestampMs() })
			if cfg.census then emitEventOrder() end
			if cfg.census then snapshot("boot") phaseName = "menu_idle" end
			if cfg.solo then startSolo() end
		end
	elseif state == "run" then
		local ok, err = pcall(stepScripts)
		if not ok then emit({ kind = "error", where = "step", message = tostring(err) }) flush() end
		runThreads()
		if cfg.repl and frame % CMD_POLL_FRAMES == 0 then
			local ok2, err2 = pcall(pollCommand)
			if not ok2 then emit({ kind = "error", where = "repl", message = tostring(err2) }) flush() end
		end
	end
end

readConfig()
if cfg.census then
	local ok, err = pcall(installCensus)
	if not ok then print("[pzr_ui] census install failed: " .. tostring(err)) end
end
-- The render-tick event fires in menus only (the game switches it off at a game start); in a game one frame is one post-render event of player 0.
Events.OnRenderTick.Add(function() if not inGame then onRenderStep() end end)
Events.OnPostRender.Add(function(...) if inGame then onRenderStep() end end)
Events.OnMainMenuEnter.Add(function() menuReadyFrame = menuReadyFrame or frame say("OnMainMenuEnter") end)
Events.OnGameStart.Add(function() inGame = true gameStartFrame = frame say("OnGameStart") if cfg.census then snapshot(phaseName) phaseName = "world_boot" end emit({ kind = "state", state = "ingame", f = frame, ms = getTimestampMs() }) end)
Events.OnGameBoot.Add(function() say("OnGameBoot") end)
say("loaded")
