-- The body of the stock-unit-tests oracle (task UNIT-TESTS). It runs on the stock client (through the probe mod, script unit_tests_stock.lua next to it) and on ours (the
-- driver ut_driver.lua), the same text on both sides, so every difference is a difference of the two games and not of the scripts. Public Lua API only.
-- It plays the creation screens, waits for the world, stands the player on a fixed open square, opens the shipped Debug Menu (the Dev tab) and presses its Unit Tests button, and
-- then presses the Run button of every test of the shipped Unit Tests window (pass "single", one test at a time) and/or the Run All Tests button (pass "all").
-- The chunk returns a function(P, D): P has emit(tag, table), wait(frames), shot(name), in_game() and done(); D is the description
-- {mode = "single"|"all"|"both", only = {test names}, test_timeout_s = N, idle_hang_s = N, console = true|false, shots = true|false, shim = true|false}; a file ut_desc.lua (returning such a table) in the Lua
-- folder overrides the defaults.
-- A test's status is the text of its result label in the window (the shipped Lua writes "Success (Ns)" or "Fail (Ns)", and "Started" while it runs). A test the harness has to
-- stop (its action queue never empties within test_timeout_s) is "hang" and is recorded as such here; the window itself would still say "Started".

local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return S(v) end return "err:" .. S(v):sub(1, 120) end
-- The game logs every Lua error, also one a pcall catches, and a call of a missing method kills the probe's coroutine: call only what exists.
local function has(obj, name)
	if obj == nil then return false end
	local ok, f = pcall(function() return obj[name] end)
	return ok and f ~= nil
end
local function call_if(obj, name, ...)
	if has(obj, name) then return obj[name](obj, ...) end
	return nil
end

local DEFAULTS = { mode = "single", test_timeout_s = 150, idle_hang_s = 10, console = true, shots = true, shim = false }
local FIELD = { x = 10628.5, y = 9278.5, z = 0 }     -- the open grass field north of the town (tests/oracle/motion/lib.lua CENTRE): every test's squares lie on it
local SETTLE_FRAMES = 60
local TEST_GAP_MS = 1500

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

local function description()
	local d = {}
	for k, v in pairs(DEFAULTS) do d[k] = v end
	local text = read_text("ut_desc.lua")
	if text then
		local fn = loadstring(text, "ut_desc")
		local given = fn and fn()
		for k, v in pairs(given or {}) do d[k] = v end
	end
	return d
end

-- ------------------------------------------------------------------ the way into the world (the creation screens are played with the Lua's own calls)
local function press_next(P)
	local main = MainScreen.instance
	local function press(screen)
		if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
	end
	if press(WorldSelect and WorldSelect.instance) then return end
	if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) return end
	if press(MapSpawnSelect and MapSpawnSelect.instance) then return end
	if press(main.charCreationProfession) then return end
	press(main.charCreationMain)
end

local function start_solo()
	local solo = MainScreen.instance.soloScreen
	ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
	solo:setVisible(true)
	solo:onItemClick(solo.panels[1], 0, 0)
	solo:clickPlay()
end

local function play_creation(P)
	P.wait(60)
	if P.start_solo then P.start_solo() else start_solo() end
	for _ = 1, 400 do
		P.wait(20)
		if P.in_game() then return end
		press_next(P)
	end
end

local function wait_for_world(P)
	for _ = 1, 3000 do
		if P.in_game() and getPlayer() then break end
		P.wait(10)
	end
	P.wait(120)
end

-- Stand on the field: set the position every frame until the squares round it are loaded (a single set is undone far away).
local function squares_loaded(x, y, z)
	local cell = getCell()
	for dx = -3, 3 do
		for dy = -3, 3 do
			if not cell:getGridSquare(math.floor(x) + dx, math.floor(y) + dy, z) then return false end
		end
	end
	return true
end

local function stand_on_field(P)
	local player = getPlayer()
	local n = 0
	while n < 1800 do
		player:setX(FIELD.x) player:setY(FIELD.y) player:setZ(FIELD.z)
		call_if(player, "setLx", FIELD.x) call_if(player, "setLy", FIELD.y) call_if(player, "setLz", FIELD.z)
		call_if(player, "setLastX", FIELD.x) call_if(player, "setLastY", FIELD.y) call_if(player, "setLastZ", FIELD.z)
		n = n + 1
		P.wait(1)
		if n >= 60 and squares_loaded(FIELD.x, FIELD.y, FIELD.z) then break end
	end
	P.wait(SETTLE_FRAMES)
	call_if(getPlayer(), "setGodMod", true)
	return n
end

local function field_facts(P, tag)
	local player = getPlayer()
	local sq = player and player:getCurrentSquare()
	P.emit(tag, { x = try(player.getX, player), y = try(player.getY, player), z = try(player.getZ, player), square = sq ~= nil,
		outside = sq and try(sq.isOutside, sq) or "nil", objects = sq and try(function() return sq:getObjects():size() end) or "nil",
		queue_empty = try(function() local q = ISTimedActionQueue.getTimedActionQueue(player) return q.queue[1] == nil end) })
end

-- ------------------------------------------------------------------ the window
local function open_unit_tests_window(P)
	local menu = ISDebugMenu and ISDebugMenu.OnOpenPanel and ISDebugMenu.OnOpenPanel()
	P.emit("debug_menu", { opened = menu ~= nil, debug = try(function() return getCore():getDebug() end),
		is_debug_enabled = type(isDebugEnabled) == "function" and try(isDebugEnabled) or "missing",
		global_getdebug = type(getDebug) == "function" and try(getDebug) or "missing" })
	if not menu then return nil, "the Debug Menu did not open" end
	P.wait(30)
	menu:onClick_Dev()
	P.wait(10)
	local titles, target = {}, nil
	for _, button in ipairs(menu.devTab._buttons) do
		local title = button.customData and button.customData.title or button.title
		titles[#titles + 1] = S(title)
		if title == getText("IGUI_DebugMenu_Dev_UnitTests") then target = button end
	end
	P.emit("debug_menu_dev_buttons", titles)
	if not target then return nil, "the Debug Menu has no Unit Tests button" end
	menu:onClick(target)
	P.wait(30)
	local window = UnitTestsDebug and UnitTestsDebug.instance
	if not window then return nil, "the Unit Tests window did not open" end
	local categories = {}
	for _, info in ipairs(window.panelInfo or {}) do categories[#categories + 1] = S(info.buttonTitle) end
	P.emit("categories", categories)
	return window
end

local function test_names_in_panel_order()
	local names = {}
	for name in pairs(TimedActionTests.getTests()) do names[#names + 1] = name end
	return names
end

local function label_text(name)
	local row = UnitTestsTimedActionsPanelTestResults[name]
	return row and row.resultLabel and S(row.resultLabel.name) or "nil"
end

local function status_word(text)
	if text:find(getText("IGUI_UnitTests_Success"), 1, true) == 1 then return "pass" end
	if text:find(getText("IGUI_UnitTests_Fail"), 1, true) == 1 then return "fail" end
	if text:find(getText("IGUI_UnitTests_Started"), 1, true) == 1 or text == "Started" then return "started" end
	if text == getText("IGUI_UnitTests_Untested") then return "untested" end
	return "other"
end

local function queue_idle()
	local ok, idle = pcall(function()
		local q = ISTimedActionQueue.getTimedActionQueue(getPlayer())
		return not q or not q.queue or q.queue[1] == nil
	end)
	return ok and idle
end

local function click(button)
	button:forceClick()
end

-- DoLuaError is the global the window's shipped Lua replaces to learn about errors: record what the engine passes to it, then call the shipped one.
local lua_errors = {}
local function watch_lua_errors()
	local shipped = DoLuaError
	DoLuaError = function(...)
		local parts = {}
		for i = 1, select("#", ...) do parts[#parts + 1] = S((select(i, ...))):sub(1, 300) end
		lua_errors[#lua_errors + 1] = table.concat(parts, " | ")
		if shipped then return shipped(...) end
	end
end

-- Our side only (P.capture_run_errors): the text of an error raised by a test's own set-up step, caught and raised again unchanged, because our client keeps no per-test log.
local run_errors = {}
local function capture_run_errors()
	for name, test in pairs(TimedActionTests.getTests()) do
		local shipped = test.run
		test.run = function(self)
			local ok, err = pcall(shipped, self)
			if not ok then
				run_errors[name] = S(err):sub(1, 400)
				error(err, 0)
			end
		end
	end
end

-- Names the shipped window needs that an engine may lack. With D.shim a missing one is defined here (and listed in the "shims" row), to see what fails behind it.
-- name -> {does the engine's own answer work?, a stand-in}
local SHIMS = {
	getTimeInMillis = { works = function() return type(getTimeInMillis) == "function" and type(getTimeInMillis()) == "number" end, stand_in = function() return getTimestampMs() end },
}
local function apply_shims(P, D)
	local missing = {}
	for name, shim in pairs(SHIMS) do
		if not shim.works() then
			missing[#missing + 1] = name
			if D.shim then _G[name] = shim.stand_in end
		end
	end
	P.emit("shims", { missing = missing, applied = D.shim and missing or {}, answer = try(function() return getTimeInMillis() end), answer_type = type(getTimeInMillis) == "function" and type(getTimeInMillis()) or "missing" })
end

local function stop_everything(P)
	pcall(function() TimedActionTests.stop() end)
	pcall(function() ISTimedActionQueue.clear(getPlayer()) end)
end

local function reset_labels()
	for name, row in pairs(UnitTestsTimedActionsPanelTestResults) do
		if row.resultLabel then row.resultLabel.name = getText("IGUI_UnitTests_Untested") end
	end
	UnitTestsTimedActionsPanelLastStarted = nil
end

local function wait_ms(P, ms)
	local t0 = getTimestampMs()
	while getTimestampMs() - t0 < ms do P.wait(1) end
end

-- ------------------------------------------------------------------ pass "single": the Run button of one test at a time
local function run_one(P, D, name)
	local row = UnitTestsTimedActionsPanelTestResults[name]
	local errors_before = #lua_errors
	local t0 = getTimestampMs()
	P.emit("test_begin", { name = name, label = label_text(name) })
	local ok, err = pcall(click, row.runButton)
	if not ok then P.emit("test_click_error", { name = name, message = S(err):sub(1, 300) }) end
	local limit_ms = D.test_timeout_s * 1000
	local status, hung, why = "untested", false, ""
	local idle_since = nil
	while true do
		P.wait(5)
		status = status_word(label_text(name))
		if status ~= "untested" and status ~= "started" then
			if queue_idle() then break end            -- a failed test says Fail at once, while its action may still be queued
		end
		-- the window is still waiting for the test although the player's queue is empty: the runner of the window is stuck, not the action
		if queue_idle() then idle_since = idle_since or getTimestampMs() else idle_since = nil end
		if idle_since and getTimestampMs() - idle_since > D.idle_hang_s * 1000 then hung, why = true, "idle" break end
		if getTimestampMs() - t0 > limit_ms then hung, why = true, "limit" break end
	end
	if hung then stop_everything(P) end
	local final = status_word(label_text(name))
	local result = hung and "hang" or final
	local errors = {}
	for i = errors_before + 1, #lua_errors do errors[#errors + 1] = lua_errors[i] end
	P.emit("test_result", { name = name, result = result, label = label_text(name), ms = getTimestampMs() - t0, lua_errors = errors,
		queue_idle = queue_idle(), hang_why = why, run_error = run_errors[name] })
	wait_ms(P, TEST_GAP_MS)
	if hung then wait_ms(P, 2000) end
	return result
end

local function run_single_pass(P, D, names)
	local counts = {}
	for _, name in ipairs(names) do
		if getPlayer() and getPlayer():isDead() then P.emit("player_dead", { before = name }) break end
		local result = run_one(P, D, name)
		counts[result] = (counts[result] or 0) + 1
	end
	P.emit("single_summary", counts)
end

-- ------------------------------------------------------------------ pass "all": the Run All Tests button
local function run_all_pass(P, D, names, window)
	reset_labels()
	local panel = window.panelInfo[1].panel
	local button
	for _, child in pairs(panel.children or {}) do
		if child.customData and type(child.customData) == "table" and child.customData.id == "runAll" then button = child end
	end
	if not button then P.emit("all_error", { message = "no Run All Tests button" }) return end
	local before = #lua_errors
	click(button)
	local t0, started_at, last_started, last_change = getTimestampMs(), getTimestampMs(), nil, getTimestampMs()
	local limit_ms = D.test_timeout_s * 1000
	local per_test = {}
	while true do
		P.wait(10)
		local waiting, running = 0, nil
		for _, name in ipairs(names) do
			local status = status_word(label_text(name))
			if status == "untested" then waiting = waiting + 1 end
			if status == "started" then running = name end
			if status ~= "untested" and status ~= "started" and not per_test[name] then per_test[name] = getTimestampMs() - started_at end
		end
		if running ~= last_started then last_started, last_change = running, getTimestampMs() end
		if waiting == 0 and not running and queue_idle() then break end
		if running and getTimestampMs() - last_change > limit_ms then
			P.emit("all_hang", { name = running })
			stop_everything(P)
			break
		end
		if getTimestampMs() - t0 > limit_ms * (#names + 2) then P.emit("all_error", { message = "overall time limit" }) break end
	end
	wait_ms(P, 3000)
	local counts = {}
	for _, name in ipairs(names) do
		local status = status_word(label_text(name))
		counts[status] = (counts[status] or 0) + 1
		P.emit("all_result", { name = name, result = status, label = label_text(name) })
	end
	local errors = {}
	for i = before + 1, #lua_errors do errors[#errors + 1] = lua_errors[i] end
	P.emit("all_summary", counts)
	P.emit("all_lua_errors", errors)
end

-- ------------------------------------------------------------------ the other shipped tests (called from the debug console in the stock; not in the window)
local function captured_prints(fn, ...)
	local shipped, seen = print, {}
	print = function(...) local parts = {} for i = 1, select("#", ...) do parts[#parts + 1] = S((select(i, ...))) end seen[#seen + 1] = table.concat(parts, " ") shipped(...) end
	local ok, err = pcall(fn, ...)
	print = shipped
	return ok, err, seen
end

local function run_console_tests(P)
	local tests = { "MapObjectTestCampfire", "MapObjectTestFarming", "RecipeTestAvailableItems", "RecipeTestNumberOfTimes", "RecipeTestSelectedItem" }
	for _, name in ipairs(tests) do
		local fn = _G[name]
		if type(fn) ~= "function" then
			P.emit("console_result", { name = name, result = "missing" })
		else
			local errors_before = #lua_errors
			local ok, err, seen = captured_prints(fn)
			P.wait(30)
			local verdict = ok and "pass" or "fail"
			for _, line in ipairs(seen) do
				if line:find("FAILED", 1, true) then verdict = "fail" end
			end
			local errors = {}
			for i = errors_before + 1, #lua_errors do errors[#errors + 1] = lua_errors[i] end
			P.emit("console_result", { name = name, result = verdict, error = ok and "" or S(err):sub(1, 300), printed = seen, lua_errors = errors })
			wait_ms(P, 500)
		end
	end
end

return function(P, D0)
	local D = description()
	for k, v in pairs(D0 or {}) do D[k] = v end
	P.in_game = P.in_game or P.world
	play_creation(P)
	wait_for_world(P)
	P.emit("start", {})
	P.emit("world", { x = try(function() return getPlayer():getX() end), y = try(function() return getPlayer():getY() end), mode = D.mode })
	stand_on_field(P)
	field_facts(P, "field")
	watch_lua_errors()
	apply_shims(P, D)
	if P.capture_run_errors then capture_run_errors() end
	-- In debug mode a Lua error opens the Lua debugger and pauses the world until someone presses Resume: a run that has to go on past a failing test switches that off.
	local break_was = has(UIManager, "isShowLuaDebuggerOnError") and try(UIManager.isShowLuaDebuggerOnError) or "missing"
	if has(UIManager, "setShowLuaDebuggerOnError") then UIManager.setShowLuaDebuggerOnError(false) end
	P.emit("break_on_error", { was = break_was })
	local window, problem = open_unit_tests_window(P)
	if not window then
		P.emit("blocked", { reason = problem })
		P.done()
		return
	end
	if D.shots and P.shot then P.shot("unit_tests_window") end
	local names = D.only or test_names_in_panel_order()
	if not D.only then
		P.emit("tests", names)
	end
	if D.mode == "single" or D.mode == "both" then run_single_pass(P, D, names) end
	if D.mode == "all" or D.mode == "both" then run_all_pass(P, D, names, window) end
	if D.shots and P.shot then P.shot("unit_tests_window_end") end
	if D.console then run_console_tests(P) end
	P.done()
end
