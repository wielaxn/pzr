-- pzr_motion, client half: runs a scenario script (Lua, written by the oracle author) in the stock client's own solo world and logs, at every
-- client update, the player's and the tracked zombies' position, state and variables (tools/oracle/client_motion.py). Public Lua API only.
-- Input   <cachedir>/Lua/pzr_motion.txt, "|"-separated lines:
--   mode|solo            start the client's own world from the main menu (Solo screen's Play, then Next on every creation screen)
--   zspeed|N             zombie speed option 1 sprinters, 2 fast shamblers, 3 shamblers, 4 random, set before the script
--   script|NAME          scenario script file in <cachedir>/Lua/ (Lua source; it runs as a coroutine and may call the helpers of the global Pz)
--   repl|1               also run Lua snippets that the runner writes to pzr_motion_cmd.txt ("#id" first line, then code); answer in pzr_motion_repl_out.txt
-- Output  <cachedir>/Lua/pzr_motion_out.txt, JSON lines: world, row (one per update: see recordRow), zrow, ev (script events), end, error.
-- Key requests <cachedir>/Lua/pzr_motion_keys.txt: "seq|down|KEY" / "seq|up|KEY"; the runner presses them on the hidden display and writes seq to
-- pzr_motion_keys_ack.txt.
local OUT, CFGFILE, CMDFILE, REPLOUT = "pzr_motion_out.txt", "pzr_motion.txt", "pzr_motion_cmd.txt", "pzr_motion_repl_out.txt"
local KEYS, KEYACK = "pzr_motion_keys.txt", "pzr_motion_keys_ack.txt"

local BOOT_FRAMES = 360
local FLUSH_EVERY = 90
local FLUSH_FRAMES = 30
local CMD_POLL_FRAMES = 20

local cfg = { mode = "solo", script = nil, repl = false }
local frame, inGame, gameStartFrame = 0, false, 0
local state = "boot"
local updateNo, playerUpdates = 0, 0
local lines = {}
local recTag, tracked = nil, {}
local threads = {}
local lastCmdId = nil

local function say(msg) print("[pzr_motion] f=" .. frame .. " " .. msg) end

-- ---------------------------------------------------------------- small helpers
local function jstr(s) return '"' .. tostring(s):gsub('[%c"\\]', function(c) return string.format("\\u%04x", c:byte()) end) .. '"' end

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
		table.sort(parts)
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
	if #lines >= FLUSH_EVERY then flush() end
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
	for piece in string.gmatch(text .. sep, "(.-)" .. sep:gsub("%p", "%%%0")) do out[#out + 1] = piece end
	return out
end

-- call a method only if the object has it (a missing method is a logged Lua error even under pcall)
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
		if f[1] == "mode" then cfg.mode = f[2]
		elseif f[1] == "zspeed" then cfg.zspeed = tonumber(f[2])
		elseif f[1] == "script" then cfg.script = f[2]
		elseif f[1] == "repl" then cfg.repl = f[2] == "1" end
	end
	return true
end

-- ---------------------------------------------------------------- the per-update record
local function stat(p, enumName)
	local stats = call(p, "getStats")
	if not stats then return nil end
	local ok, v = pcall(function() return stats:get(CharacterStat[enumName]) end)
	if ok then return v end
	return nil
end

local PLAYER_VARS = { "WalkSpeed", "RunSpeed", "WalkInjury", "StrafeSpeed", "IdleSpeed", "DeltaX", "DeltaY", "AimFloorAnim" }
local PLAYER_FLAGS = { "isMoving", "isRunning", "isSprinting", "isSneaking", "isAiming", "isCollided", "isClimbing", "isAnimatingBackwards",
	"isTurning", "isPathing", "isAutoWalk", "isForwardButtonDown", "isSprintButtonDown" }

local function playerRow(p)
	local r = { x = p:getX(), y = p:getY(), z = p:getZ(), st = call(p, "getCurrentStateName"), an = call(p, "getAnimationStateName") }
	local fd = call(p, "getForwardDirection")
	if fd then r.fx, r.fy = fd:getX(), fd:getY() end
	r.ang = call(p, "getDirectionAngle")
	r.aa, r.td = call(p, "getAnimAngle"), call(p, "getTurnDelta")
	r.dir = call(p, "getDir") and tostring(call(p, "getDir")) or nil
	r.end_ = stat(p, "ENDURANCE")
	r.vars = {}
	for _, v in ipairs(PLAYER_VARS) do
		local x = call(p, "getVariableFloat", v, -999)
		if x ~= nil and x ~= -999 then r.vars[v] = x end
	end
	r.flags = {}
	for _, f in ipairs(PLAYER_FLAGS) do
		local x = call(p, f)
		if x ~= nil then r.flags[f] = x end
	end
	r.god, r.dead = call(p, "isGodMod"), call(p, "isDead")
	r.ms = call(p, "getMoveSpeed")
	r.mv = call(p, "getMovementSpeed")
	local ml = call(p, "getMovementLastFrame")
	if ml then r.mlf = { ml:getX(), ml:getY() } end
	return r
end

local ZOMBIE_FLAGS = { tvis = "isTargetVisible", tknown = "isTargetLocationKnown", crawl = "isCrawling", floor = "isOnFloor",
	climb = "isClimbing", fall = "isFalling", kd = "isKnockedDown", att = "isAttacking", stag = "isStaggerBack", path = "isPathing", dead = "isDead",
	snd = "isRespondingToPlayerSound", mvsnd = "isMovingToPlayerSound", fake = "isFakeDead" }

local function zombieRow(z, p)
	local r = { x = z:getX(), y = z:getY(), z = z:getZ(), st = call(z, "getCurrentStateName"), an = call(z, "getAnimationStateName"),
		h = call(z, "getHealth"), ang = call(z, "getDirectionAngle"), aa = call(z, "getAnimAngle"), td = call(z, "getTurnDelta") }
	r.id = call(z, "getOnlineID")
	if r.id == nil or r.id < 0 then r.id = call(z, "getID") end
	local fd = call(z, "getForwardDirection")
	if fd then r.fx, r.fy = fd:getX(), fd:getY() end
	local tgt = call(z, "getTarget")
	if tgt then r.tgt = { tgt:getX(), tgt:getY() } end
	for key, method in pairs(ZOMBIE_FLAGS) do
		local v = call(z, method)
		if v ~= nil then r[key] = v end
	end
	r.tseen = call(z, "getTargetSeenTime")
	r.sp = call(z, "getSpeedType")
	r.wt = call(z, "getWalkType")
	r.thump = call(z, "getThumpTarget") ~= nil
	r.mv = call(z, "getMovementSpeed")
	r.var = {}
	for _, v in ipairs({ "bMoving", "bPathfind", "bAttack", "bFalling", "bClimbing", "bKnockedDown", "TurnSpeed" }) do
		local b = call(z, "getVariableString", v)
		if b ~= nil and b ~= "" then r.var[v] = b end
	end
	return r
end

-- short zombie record for trials with many zombies: id, position, state, target flag, vision flags
local function zombieRowShort(z)
	local r = { x = z:getX(), y = z:getY(), st = call(z, "getCurrentStateName"), fx = nil, fy = nil }
	r.id = call(z, "getOnlineID")
	if r.id == nil or r.id < 0 then r.id = call(z, "getID") end
	local fd = call(z, "getForwardDirection")
	if fd then r.fx, r.fy = fd:getX(), fd:getY() end
	r.g = call(z, "getTarget") ~= nil
	r.v = call(z, "isTargetVisible")
	r.k = call(z, "isTargetLocationKnown")
	r.sn = call(z, "isRespondingToPlayerSound")
	return r
end

local function recordRow()
	local p = getPlayer()
	if not (p and recTag) then return end
	local gt = getGameTime()
	local row = { kind = "row", tag = recTag, n = updateNo, pu = playerUpdates, ms = getTimestampMs(), tf = call(gt, "getThirtyFPSMultiplier"),
		tod = call(gt, "getTimeOfDay"), p = playerRow(p), z = {}, nz = getCell():getZombieList():size() }
	if not Pz.zevery or updateNo % Pz.zevery == 0 then
		for i, z in ipairs(tracked) do
			local ok, zr = pcall(Pz.zcompact and zombieRowShort or zombieRow, z, p)
			if ok then row.z[#row.z + 1] = zr end
		end
	end
	emit(row)
end

-- ---------------------------------------------------------------- the helpers a script calls
Pz = {}
local keySeq = 0

function Pz.log(tbl) tbl.kind = tbl.kind or "ev" tbl.ms = tbl.ms or getTimestampMs() tbl.n = updateNo emit(tbl) end
function Pz.player() return getPlayer() end
function Pz.n() return updateNo end
function Pz.rec(tag) recTag = tag end
function Pz.track(list) tracked = list or {} end
function Pz.call(obj, name, ...) return call(obj, name, ...) end
function Pz.wait(n) for _ = 1, n do coroutine.yield() end end
function Pz.waitMs(ms)
	local t0 = getTimestampMs()
	while getTimestampMs() - t0 < ms do coroutine.yield() end
end
function Pz.spawn(fn)
	local co = coroutine.create(fn)
	threads[#threads + 1] = co
	return co
end
function Pz.tp(x, y, z)
	local p = getPlayer()
	p:setX(x) p:setY(y) p:setZ(z or 0)
	call(p, "setLx", x) call(p, "setLy", y) call(p, "setLz", z or 0)
	call(p, "setNextX", x) call(p, "setNextY", y)
end
-- teleport by setting the position at every update until the square is loaded and `hold` updates passed (a single set is undone far away)
local function squaresLoaded(x, y, level, radius)
	local c = getCell()
	for _, d in ipairs({ { 0, 0 }, { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 }, { 1, 1 }, { 1, -1 }, { -1, 1 }, { -1, -1 } }) do
		if not c:getGridSquare(math.floor(x + d[1] * radius), math.floor(y + d[2] * radius), level) then return false end
	end
	return true
end
function Pz.tpHold(x, y, z, hold, radius)
	local p = getPlayer()
	local n, level = 0, z or 0
	while n < 1800 do
		p:setX(x) p:setY(y) p:setZ(level)
		call(p, "setLastX", x) call(p, "setLastY", y) call(p, "setLastZ", level)
		n = n + 1
		coroutine.yield()
		if n >= (hold or 30) and squaresLoaded(x, y, level, radius or 16) then break end
	end
	return n
end
-- run another script file inside the calling script (it may wait and yield like the caller)
function Pz.dofile(name)
	local ls = readLines(name)
	if not ls then Pz.log({ ev = "no_file", file = name }) return end
	local fn = loadstring(table.concat(ls, "\n"), name)
	if fn then return fn() end
end
function Pz.clearZombies()
	local list = getCell():getZombieList()
	for i = list:size() - 1, 0, -1 do
		local z = list:get(i)
		call(z, "removeFromWorld") call(z, "removeFromSquare")
	end
	tracked = {}
end
function Pz.zombieList()
	local out, list = {}, getCell():getZombieList()
	for i = 0, list:size() - 1 do out[#out + 1] = list:get(i) end
	return out
end
function Pz.addZombie(x, y, z, outfit, crawler)
	local list = addZombiesInOutfit(x, y, z or 0, 1, outfit or "Generic01", 0, crawler and true or false, false, false, false, false, false, 1.0)
	if list and list:size() > 0 then return list:get(0) end
	return nil
end
local function sendInput(action, name)
	keySeq = keySeq + 1
	local w = getFileWriter(KEYS, true, true)
	if w then w:write(keySeq .. "|" .. action .. "|" .. name .. "\n") w:close() end
	local t0 = getTimestampMs()
	while getTimestampMs() - t0 < 5000 do
		local ls = readLines(KEYACK)
		if ls and tonumber(ls[1]) and tonumber(ls[1]) >= keySeq then return true end
		coroutine.yield()
	end
	Pz.log({ ev = "key_timeout", seq = keySeq })
	return false
end
function Pz.key(name, down) return sendInput(down and "down" or "up", name) end
function Pz.mouse(x, y) return sendInput("move", x .. "," .. y) end
function Pz.button(down) return sendInput(down and "mousedown" or "mouseup", "1") end
-- mouse button n (1 left, 2 middle, 3 right) pressed or released; and wheel notches (up > 0 is button 4, down is button 5; the camera scripts use them)
function Pz.mouseButton(n, down) return sendInput(down and "mousedown" or "mouseup", tostring(n)) end
function Pz.wheel(up) return sendInput("click", up and "4" or "5") end
-- a screenshot of the running (unpaused) frame, saved by the runner as <run>/shots/<name>.png (the world is not paused: a paused world draws no aim marker)
function Pz.shot(name) return sendInput("shot", name) end
function Pz.done()
	if cfg.repl then emit({ kind = "ev", ev = "script_end", ms = getTimestampMs(), n = updateNo }) flush() return end
	emit({ kind = "end", ms = getTimestampMs(), n = updateNo }) flush() state = "done"
end
function Pz.set(path, value)
	local so = getSandboxOptions()
	so:set(path, value)
	so:applySettings()
end
function Pz.time(h) getGameTime():setTimeOfDay(h) end

local function loadScript(name)
	local ls = readLines(name)
	if not ls then emit({ kind = "error", where = "script", message = "no file " .. name }) flush() return end
	local fn, err = loadstring(table.concat(ls, "\n"), name)
	if not fn then emit({ kind = "error", where = "script", message = tostring(err) }) flush() return end
	Pz.spawn(fn)
end

function Pz.run(name) loadScript(name) end

function Pz.lib(name)
	local ls = readLines(name)
	if not ls then return nil end
	local fn = loadstring(table.concat(ls, "\n"), name)
	if not fn then return nil end
	return fn()
end

local function runThreads()
	local keep = {}
	for _, co in ipairs(threads) do
		local ok, err = coroutine.resume(co)
		if not ok then emit({ kind = "error", where = "script", message = tostring(err) }) flush()
		elseif coroutine.status(co) ~= "dead" then keep[#keep + 1] = co end
	end
	threads = keep
end

-- ---------------------------------------------------------------- REPL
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

-- ---------------------------------------------------------------- creation screens (same mechanism as pzr_rates)
local SCREEN_PRESS_FIRST, SCREEN_PRESS_REPEAT = 60, 300
local screenSeen = {}
local function advanceScreen(name, screen)
	if not (screen and screen.getIsVisible and screen:getIsVisible()) then screenSeen[name] = nil return end
	screenSeen[name] = screenSeen[name] or frame
	if (frame - screenSeen[name]) % SCREEN_PRESS_REPEAT == SCREEN_PRESS_FIRST then
		say(name .. " screen: pressing NEXT")
		screen:onOptionMouseDown({ internal = "NEXT" })
	end
end

local soloStarted, menuFrames = false, 0
local function startSolo()
	local ms = MainScreen and MainScreen.instance
	if not (ms and ms.soloScreen and ms.soloScreen.panels and ActiveMods) then return end
	soloStarted = true
	local ok, err = pcall(function()
		ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
		ms.soloScreen:setVisible(true)
		ms.soloScreen:onItemClick(ms.soloScreen.panels[1], 0, 0)
		ms.soloScreen:clickPlay()
	end)
	say("solo start " .. tostring(ok) .. " " .. tostring(err))
end

local function advanceCreationScreens()
	if inGame then return end
	local main = MainScreen and MainScreen.instance
	menuFrames = menuFrames + 1
	if not soloStarted and menuFrames > 400 and main then startSolo() end
	advanceScreen("world", WorldSelect and WorldSelect.instance)
	if main and main.sandOptions and main.sandOptions.getIsVisible and main.sandOptions:getIsVisible()
		and (frame - (screenSeen.sand or frame)) % SCREEN_PRESS_REPEAT == SCREEN_PRESS_FIRST then
		screenSeen.sand = screenSeen.sand or frame
		say("sandbox options: pressing PLAY")
		pcall(function() main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) end)
	end
	advanceScreen("spawn", MapSpawnSelect and MapSpawnSelect.instance)
	advanceScreen("occupation", main and main.charCreationProfession)
	advanceScreen("appearance", main and main.charCreationMain)
end

-- ---------------------------------------------------------------- boot and the loop
local function onBoot()
	local p = getPlayer()
	if not inGame or frame - gameStartFrame < BOOT_FRAMES or not p then return end
	call(p, "setGodMod", true)
	call(getCore(), "setShowYourUsername", false)
	if cfg.zspeed then Pz.set("ZombieLore.Speed", cfg.zspeed) end
	emit({ kind = "world", ms = getTimestampMs(), x = p:getX(), y = p:getY(), z = p:getZ(), script = cfg.script, zspeed = cfg.zspeed })
	flush()
	state = "run"
	if cfg.script then loadScript(cfg.script) end
end

local function onRenderStep()
	frame = frame + 1
	advanceCreationScreens()
	if frame % 600 == 0 then say("heartbeat state=" .. state .. " inGame=" .. tostring(inGame)) end
	if frame % FLUSH_FRAMES == 0 then flush() end
	if state == "boot" then
		local ok, err = pcall(onBoot)
		if not ok then emit({ kind = "error", where = "boot", message = tostring(err) }) flush() state = "done" end
	elseif state == "run" and cfg.repl and frame % CMD_POLL_FRAMES == 0 then
		local ok, err = pcall(pollCommand)
		if not ok then emit({ kind = "error", where = "repl", message = tostring(err) }) flush() end
	end
end

-- remove every zombie that is not tracked (the world makes some when chunks load, whatever the population options say)
local function removeUntracked()
	local list = getCell():getZombieList()
	if list:size() <= #tracked then return end
	local keep = {}
	for _, z in ipairs(tracked) do keep[z] = true end
	for i = list:size() - 1, 0, -1 do
		local z = list:get(i)
		if not keep[z] then call(z, "removeFromWorld") call(z, "removeFromSquare") end
	end
end

local function onUpdate()
	if state ~= "run" then return end
	updateNo = updateNo + 1
	if not Pz.noGod then call(getPlayer(), "setGodMod", true) end
	if Pz.keepClear then pcall(removeUntracked) end
	local ok, err = pcall(recordRow)
	if not ok then emit({ kind = "error", where = "record", message = tostring(err) }) flush() end
	runThreads()
end

readConfig()
Events.OnRenderTick.Add(onRenderStep)
Events.OnTick.Add(onUpdate)
-- every sound the world is told about (position, radius, volume; and who made it when the event says): one "snd" line, under the current record tag
Events.OnWorldSound.Add(function(...)
	if state ~= "run" then return end
	local a = { ... }
	emit({ kind = "snd", tag = recTag, n = updateNo, ms = getTimestampMs(), a = { a[1], a[2], a[3], a[4], a[5] }, src = a[6] and tostring(a[6]):gsub("@.*", "") or nil })
end)
Events.OnPlayerUpdate.Add(function() if state == "run" then playerUpdates = playerUpdates + 1 end end)
Events.OnGameStart.Add(function() inGame = true gameStartFrame = frame say("OnGameStart") end)
say("loaded")
