-- BUG-DOUBLE-SWING and BUG-SHOVE-LOOK on the stock client (harness author, 2026-11-23; spec/sim/weapon-melee.md WM3, WM4; task BUG-SWING-FIX in docs/plans/agent-queue.md).
-- The trials of trials.py (stock_trials.lua, made by make_stock_trials.py) played with REAL input events (xdotool on the hidden display, through the runner's key channel): run south,
-- the aim input or the camera pan key held, the attack click, the shove key, stop, let go. The player is alone (no zombies), at the open ground south of the scene start; the item
-- is put in the hands by the setters. One row per update from the trial's first update (kind "bsrow"): the update counter, the place, the state names, the melee delay, the
-- animation variables of an attack, the clip tracks of the animator (layer, index, clip, time, weight) and the frame-time multiplier; "bsev" rows for the events the Lua sees
-- (OnWeaponSwing, OnWeaponSwingHitPoint, OnPlayerAttackFinished); "bsstep" rows with the update each step was asked at and answered at (the keys are real events: they land a few
-- updates after the asked one); "bsstart" and "bsend" rows round a trial. A trial with `shot` pauses the world after that update and takes two pictures (with the player and with
-- the player hidden); the update after a paused shot is a double step, so such a trial is not read for timing.
-- Run (stock only through the oracle tooling; the client lock; silent audio; scratch profile; see tests/oracle/bug_swing_shove/README.md):
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label bug_swing --script tests/oracle/bug_swing_shove/stock_suite.lua --lock-wait 21600 --seconds 3000
local M = Pz.lib("lib.lua")
local TR = Pz.lib("stock_trials.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
Pz.call(p, "setGodMod", true)
pcall(function() getCore():addKeyBinding("PanCamera", Keyboard["KEY_F8"], 0, false, false, false) end)

local function S(v) if v == nil then return "nil" end return tostring(v) end

-- ---------------------------------------------------------------- the input channel: our own sequence numbers (Pz.key is not used, so the runner's counter follows these)
local reqSeq = 0
local function readAck()
	local r = getFileReader("pzr_motion_keys_ack.txt", false)
	if not r then return 0 end
	local line = r:readLine()
	r:close()
	return tonumber(line) or 0
end
local function request(action, name)
	reqSeq = reqSeq + 1
	local w = getFileWriter("pzr_motion_keys.txt", true, true)
	if w then w:write(reqSeq .. "|" .. action .. "|" .. name .. "\n") w:close() end
	return reqSeq
end
local function waitAck(seq)
	local n = 0
	while readAck() < seq and n < 300 do Pz.wait(1) n = n + 1 end
	return readAck() >= seq
end
local function fire(step)
	local kind = step[2]
	if kind == "key" then return request(step[4] and "down" or "up", step[3])
	elseif kind == "button" then return request(step[4] and "mousedown" or "mouseup", tostring(step[3]))
	else return request("move", step[3] .. "," .. step[4]) end
end
local function releaseAll()
	local last
	for _, k in ipairs({ "shift", "s", "a", "F8", "ctrl", "space" }) do last = request("up", k) end
	for _, b in ipairs({ "1", "3" }) do last = request("mouseup", b) end
	waitAck(last)
end

-- ---------------------------------------------------------------- the paused pictures (the handshake of tests/oracle/player_motion/replay.lua)
local shotWait, shotPhase, shotName = nil, nil, nil
local function setSpeed(n) pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(n) end) end
local function hideUi()
	local ok, ui = pcall(UIManager.getUI)
	if ok and ui then for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end end
	pcall(function() UIManager.setVisibleAllUI(false) end)
	pcall(function() p:setShowTag(false) p:setShowAdminTag(false) end)
end
local function hidePlayer(hidden)
	pcall(function() p:setGhostMode(hidden) end)
	pcall(function() p:setInvisible(hidden) end)
	pcall(function() p:setAlphaAndTarget(hidden and 0.0 or 1.0) end)
	pcall(function() p:setAlphaAndTarget(0, hidden and 0.0 or 1.0) end)
end
local function askShot(name) shotWait = request("shot", name) end
Events.OnTickEvenPaused.Add(function()
	if not shotWait or readAck() < shotWait then return end
	if shotPhase == "with" then
		hidePlayer(true)
		shotPhase = "without"
		askShot(shotName .. "_bg")
	else
		hidePlayer(false)
		shotWait, shotPhase = nil, nil
		setSpeed(1)
	end
end)
local function takeShots(name)
	hideUi()
	shotName, shotPhase = name, "with"
	askShot(name)
	setSpeed(0)
	while shotWait do coroutine.yield() end
end

-- ---------------------------------------------------------------- what is logged each update
local BOOLS = { "AttackAnim", "ShoveAnim", "StompAnim", "initiateAttack", "bDoShove", "isAttacking", "Aim", "isMoving", "isRunning", "isSprinting", "AimFloorAnim", "CriticalHit", "bAimAtFloor" }
local STRINGS = { "Weapon", "AttackType" }
local METHODS = { "isAttackStarted", "isInitiateAttack", "isDoShove", "isDoStomp", "isAiming", "isRunning", "isSprinting", "isAimAtFloor", "isPerformingAttackAnimation" }
local function tracks()
	local out = {}
	for layer = 0, 3 do
		for ti = 0, 15 do
			local name = Pz.call(p, "dbgGetAnimTrackName", layer, ti)
			if name == nil or name == "" then break end
			out[#out + 1] = { layer, ti, name, Pz.call(p, "dbgGetAnimTrackTime", layer, ti), Pz.call(p, "dbgGetAnimTrackWeight", layer, ti) }
		end
	end
	return out
end
local current, base = nil, 0
local function row()
	local r = { kind = "bsrow", t = current, u = Pz.n() - base, n = Pz.n(), x = p:getX(), y = p:getY(),
		st = Pz.call(p, "getCurrentStateName"), act = Pz.call(p, "getActionStateName"), an = Pz.call(p, "getAnimationStateName"), md = Pz.call(p, "getMeleeDelay"),
		tf = Pz.call(getGameTime(), "getThirtyFPSMultiplier"), vb = {}, vs = {}, mt = {}, tr = tracks() }
	for _, n in ipairs(BOOLS) do r.vb[n] = Pz.call(p, "getVariableBoolean", n) end
	for _, n in ipairs(STRINGS) do local v = Pz.call(p, "getVariableString", n) if v ~= nil and v ~= "" then r.vs[n] = v end end
	for _, n in ipairs(METHODS) do local v = Pz.call(p, n) if v ~= nil then r.mt[n] = v end end
	local fd = Pz.call(p, "getForwardDirection")
	if fd then r.fx, r.fy = fd:getX(), fd:getY() end
	Pz.log(r)
end
for _, name in ipairs({ "OnWeaponSwing", "OnWeaponSwingHitPoint", "OnPlayerAttackFinished" }) do
	if Events[name] then Events[name].Add(function(chr) if chr == p then Pz.log({ kind = "bsev", t = current, name = name, u = Pz.n() - base, n = Pz.n() }) end end) end
end

-- ---------------------------------------------------------------- one trial
local function equip(item)
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
	if not item then return end
	local name, hands = item:match("^([^:]+):?(.*)$")
	local it = instanceItem(name)
	p:getInventory():AddItem(it)
	pcall(function() it:setCondition(it:getConditionMax()) end)
	Pz.call(p, "setPrimaryHandItem", it)
	if hands == "both" then Pz.call(p, "setSecondaryHandItem", it) end
end

local function advanceTo(t, u)
	while Pz.n() - base < u do
		if t.shot and Pz.n() - base >= t.shot then takeShots(t.name) t.shot = nil end
		Pz.wait(1)
	end
end

local function trial(t)
	releaseAll()
	Pz.tpHold(t.x, t.y, 0, 45)
	equip(t.item)
	Pz.wait(90)
	pcall(function() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end)
	current, base = t.name, Pz.n()
	Pz.log({ kind = "bsstart", t = t.name, n = base, x = p:getX(), y = p:getY(), item = t.item, weapon = S(Pz.call(p, "getVariableString", "Weapon")), hands = S(Pz.call(p, "getPrimaryHandItem") and p:getPrimaryHandItem():getType()) })
	local running = true
	Pz.spawn(function() while running do row() Pz.wait(1) end end)
	for _, step in ipairs(t.steps) do
		advanceTo(t, step[1])
		local asked = Pz.n() - base
		local seq = fire(step)
		waitAck(seq)
		Pz.log({ kind = "bsstep", t = t.name, step = step, asked = asked, answered = Pz.n() - base })
	end
	advanceTo(t, t.updates)
	running = false
	Pz.wait(2)
	releaseAll()
	Pz.log({ kind = "bsend", t = t.name, n = Pz.n(), u = Pz.n() - base })
end

for _, t in ipairs(TR) do
	pcall(function() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end)
	trial(t)
end
Pz.done()
