-- Player-motion replay (tools/parity/player_motion): runs the scenarios of pm_scenarios.lua (generated from the JSONL key scripts by
-- tools/oracle/player_motion_stock.py) in the stock client, one after the other, and logs one line for each game update.
--
-- Input is applied at update granularity: before update u the script sets the movement vector the held keys would make (the same rule as the
-- keyboard: forward beats backward, left beats right, length 1.95, 2.0 with run) through the player's auto-walk, and the run, sprint and sneak
-- flags through the player's force flags. No key event is sent, so there is no window-system delay. Which parts of the keyboard path this does
-- not exercise is listed in docs/parity/oracle.md ("Player motion").
-- Output lines (mod output file, kind "pm"): "pmh" scenario header, "pm" one per update (state AFTER the update), "pme" scenario end.
-- A shot at update u pauses the world after that update, asks the runner for a screenshot (key request channel) and resumes.
local M = Pz.lib("lib.lua")
local SCEN = Pz.lib("pm_scenarios.lua")
local p = Pz.player()

local FORCE_QUIET = true
local RUN_RATE, WALK_RATE = 2.0, 1.95
local VAR_STRINGS = { "isMoving", "isRunning", "isSprinting", "sneaking", "isTurning", "isTurning90", "isTurningAround", "Aim", "Ext", "bFalling",
	"SlowingMovement", "inTrees", "nearWallCrouching", "pressedMovement", "pressedRunButton", "isStrafing", "Weapon", "PerformingAction",
	"turnaround", "bPathfind", "IsMoving" }
local VAR_FLOATS = { "WalkSpeed", "RunSpeed", "SprintSpeed", "StrafeSpeed", "IdleSpeed", "WalkInjury", "DeltaX", "DeltaY", "momentumScalar",
	"targetTwist", "AimFloorAnim", "turnaroundstrength", "TurnDelta", "AnimSpeed" }
local FLAGS = { "isMoving", "isRunning", "isSprinting", "isSneaking", "isAiming", "isCollided", "isTurning", "isAutoWalk", "isAnimatingBackwards",
	"isJustMoved", "isPlayerMoving" }

local function has(keys, k) return string.find(keys, k, 1, true) ~= nil end

-- the vector the keyboard makes from the held movement keys
local function moveVector(keys)
	local x, y = 0, 0
	if has(keys, "W") then y = -1 elseif has(keys, "S") then y = 1 end
	if has(keys, "A") then x = -1 elseif has(keys, "D") then x = 1 end
	local len = math.sqrt(x * x + y * y)
	if len == 0 then return 0, 0 end
	local rate = (has(keys, "R") or has(keys, "P")) and RUN_RATE or WALK_RATE
	return x / len * rate, y / len * rate
end

-- input "keys": real key events through the runner (xdotool on the hidden display), fired without waiting for the answer. The window system
-- and the runner's polling delay them by several updates; this mode exists to measure that delay and to check the update-exact mode against.
local reqSeq, heldNow = 0, {}
local XDO = { W = "w", A = "a", S = "s", D = "d", R = "shift", P = "alt", C = "c" }
local function fireKeys(keys)
	for letter, name in pairs(XDO) do
		local down = has(keys, letter)
		if down ~= (heldNow[letter] or false) then
			heldNow[letter] = down
			reqSeq = reqSeq + 1
			local w = getFileWriter("pzr_motion_keys.txt", true, true)
			if w then w:write(reqSeq .. "|" .. (down and "down" or "up") .. "|" .. name .. "\n") w:close() end
		end
	end
end

local useKeys = false
local function applyKeys(keys)
	if useKeys then return fireKeys(keys) end
	local x, y = moveVector(keys)
	local moving = x ~= 0 or y ~= 0
	Pz.call(p, "setAutoWalk", moving)
	Pz.call(p, "setAutoWalkDirection", Vector2.new(x, y))
	Pz.call(p, "setForceRun", moving and (has(keys, "R") or has(keys, "P")))
	Pz.call(p, "setForceSprint", moving and has(keys, "P"))
	Pz.call(p, "setSneaking", has(keys, "C"))
end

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

local function variables()
	local s, f = {}, {}
	for _, v in ipairs(VAR_STRINGS) do
		local x = Pz.call(p, "getVariableString", v)
		if x ~= nil and x ~= "" then s[v] = x end
	end
	for _, v in ipairs(VAR_FLOATS) do
		local x = Pz.call(p, "getVariableFloat", v, -9999)
		if x ~= nil and x ~= -9999 then f[v] = x end
	end
	return s, f
end

local function snapshot(scn, su)
	local r = { kind = "pm", scn = scn.name, su = su, n = Pz.n(), ms = getTimestampMs(), x = p:getX(), y = p:getY(), z = p:getZ(),
		act = Pz.call(p, "getActionStateName"), an = Pz.call(p, "getAnimationStateName"), st = Pz.call(p, "getCurrentStateName"),
		ang = Pz.call(p, "getDirectionAngle"), aa = Pz.call(p, "getAnimAngle"), td = Pz.call(p, "getTurnDelta"),
		asd = Pz.call(p, "getAnimAngleStepDelta"), atd = Pz.call(p, "getAnimAngleTwistDelta"), tw = Pz.call(p, "getTwist"),
		ms_ = Pz.call(p, "getMoveSpeed"), mv = Pz.call(p, "getMovementSpeed"), tf = Pz.call(getGameTime(), "getThirtyFPSMultiplier") }
	local fd = Pz.call(p, "getForwardDirection")
	if fd then r.fx, r.fy = fd:getX(), fd:getY() end
	local dm = Pz.call(p, "getDeferredMovement", Vector2.new())
	if dm then r.dm = { dm:getX(), dm:getY() } end
	r.dad, r.daw = Pz.call(p, "getDeferredAngleDelta"), Pz.call(p, "getDeferredRotationWeight")
	r.fl = {}
	for _, f in ipairs(FLAGS) do
		local v = Pz.call(p, f)
		if v ~= nil then r.fl[f] = v end
	end
	r.vs, r.vf = variables()
	r.tr = tracks()
	r.dbg = Pz.call(p, "getAnimationDebug")
	Pz.log(r)
end

-- shot handshake: pause, ask, wait for the runner's answer, resume. OnTickEvenPaused keeps running while the world is paused.
local shotWait = nil
local function setSpeed(n) pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(n) end) end
local function readAck()
	local r = getFileReader("pzr_motion_keys_ack.txt", false)
	if not r then return 0 end
	local line = r:readLine()
	r:close()
	return tonumber(line) or 0
end
local function askShot(name)
	reqSeq = reqSeq + 1
	local w = getFileWriter("pzr_motion_keys.txt", true, true)
	if w then w:write(reqSeq .. "|shot|" .. name .. "\n") w:close() end
	shotWait = reqSeq
end
-- the paused frame is asked for twice: with the player, and with the player hidden through the API (the pair gives an exact mask of the
-- player on any scenery); the world stays paused for both, and the player is shown again before the world runs on
local function hideUi()
	local ok, ui = pcall(UIManager.getUI)
	if ok and ui then
		for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end
	end
	pcall(function() UIManager.setVisibleAllUI(false) end)
	pcall(function() p:setShowTag(false) p:setShowAdminTag(false) end)
end

local shotPhase, shotName = nil, nil
local function hidePlayer(hidden)
	pcall(function() p:setGhostMode(hidden) end)
	pcall(function() p:setInvisible(hidden) end)
	pcall(function() p:setAlphaAndTarget(hidden and 0.0 or 1.0) end)
	pcall(function() p:setAlphaAndTarget(0, hidden and 0.0 or 1.0) end)
end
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

-- the pointer: offsets from the player's place on the screen, a real pointer on the hidden display (not update-exact: steady states only)
-- the aim is measured from the player's place at body height, not at the feet: about 93 screen pixels above the feet (measured: the facing of
-- the aim grid with the pointer to the right of the character, scenarios aim_e400_*)
local AIM_ORIGIN_RISE = 93
local function playerScreen()
	local x = IsoUtils.XToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffX()
	local y = IsoUtils.YToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffY() - AIM_ORIGIN_RISE
	return x, y
end
local PAN_KEY_LUA, PAN_KEY_XDO = "KEY_P", "p"
local pointerAt = nil
local function firePointer(action, value)
	reqSeq = reqSeq + 1
	local w = getFileWriter("pzr_motion_keys.txt", true, true)
	if w then w:write(reqSeq .. "|" .. action .. "|" .. value .. "\n") w:close() end
end
local function applyPointer(ev)
	if ev.mouse then
		local sx, sy = playerScreen()
		pointerAt = { math.floor(sx + ev.mouse[1] + 0.5), math.floor(sy + ev.mouse[2] + 0.5) }
		firePointer("move", pointerAt[1] .. "," .. pointerAt[2])
	end
	if ev.screen then
		pointerAt = { ev.screen[1], ev.screen[2] }
		firePointer("move", pointerAt[1] .. "," .. pointerAt[2])
	end
	if ev.button == "right" then firePointer("mousedown", "3")
	elseif ev.button == "pan" then firePointer("keydown", PAN_KEY_XDO)
	elseif ev.button == "none" then firePointer("mouseup", "3") firePointer("keyup", PAN_KEY_XDO) end
end
local function releasePointer() firePointer("mouseup", "3") firePointer("keyup", PAN_KEY_XDO) end

-- items in the hands for the armed grid (set directly; the item is removed again at the end of the scenario)
local carried = nil
local function equip(spec)
	if carried then
		pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) p:getInventory():Remove(carried) end)
		carried = nil
	end
	if not spec then return end
	pcall(function()
		carried = p:getInventory():AddItem(spec.item)
		p:setPrimaryHandItem(carried)
		if spec.two then p:setSecondaryHandItem(carried) end
	end)
	Pz.log({ ev = "equip", item = spec.item, ok = carried ~= nil, prim = tostring(Pz.call(p, "getPrimaryHandItem")) })
end

local function place(scn)
	local s = scn.start
	Pz.tpHold(s[1], s[2], s[3], 60)
	p:setX(s[1]) p:setY(s[2]) p:setZ(s[3])
	applyKeys("")
	releasePointer()
	equip(scn.equip)
	for _, ev in ipairs(scn.pointer or {}) do
		if ev.u < 0 then applyPointer(ev) end
	end
	local dir = scn.facing
	if dir then Pz.call(p, "setForwardDirection", Vector2.new(dir[1], dir[2])) end
	Pz.wait(scn.settle or 120)
end

local function keysAt(scn, u)
	local keys = ""
	for _, seg in ipairs(scn.steps) do
		if seg.u <= u then keys = seg.keys or keys else break end
	end
	return keys
end

local function pictureSetup(scn)
	if #(scn.shots or {}) == 0 then return end
	hideUi()
	pcall(function() getCore():setShowYourUsername(false) end)
	if scn.fullbright then
		pcall(function() getDebugOptions():setBoolean("FBORenderChunk.NoLighting", true) end)
		pcall(function() getDebugOptions():setBoolean("FBORenderChunk.RenderVisionPolygon", false) end)
	end
end

-- the game's time step follows the real frame time (a slow frame makes a longer step and a longer movement); a run is clean when every step
-- had the length of 60 updates a second. An unclean run is run again (up to RETRIES times) so that the golden holds clean runs.
local CLEAN_TF, RETRIES = 0.03, 4
local hitches = 0

-- the stock's spine twist can be switched off (a debug option of the animator): scenarios with notwist=true play without it, the others with it
local TWIST_OPTION = "Character.Debug.Animate.NoBoneTwists"
local function setTwist(off)
	pcall(function() getDebugOptions():setBoolean(TWIST_OPTION, off) end)
	local ok, now = pcall(function() return getDebugOptions():getBoolean(TWIST_OPTION) end)
	Pz.log({ ev = "twist_option", off = off, readback = ok and now or "error" })
end

local function run(scn)
	useKeys = scn.input == "keys"
	hitches = 0
	setTwist(scn.notwist == true)
	pictureSetup(scn)
	place(scn)
	local shots = {}
	for _, u in ipairs(scn.shots or {}) do shots[u] = true end
	Pz.log({ kind = "pmh", scn = scn.name, start = scn.start, updates = scn.updates, settle = scn.settle, zoom = getCore():getZoom(0),
		x0 = p:getX(), y0 = p:getY(), n0 = Pz.n(), pointer = pointerAt, screen = { playerScreen() } })
	applyKeys(keysAt(scn, 0))
	for su = 0, scn.updates - 1 do
		Pz.wait(1)
		pcall(function() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end)
		local tf = Pz.call(getGameTime(), "getThirtyFPSMultiplier")
		if tf and math.abs(tf - 0.5) > CLEAN_TF then hitches = hitches + 1 end
		snapshot(scn, su)
		applyKeys(su + 1 < scn.updates and keysAt(scn, su + 1) or "")
		for _, ev in ipairs(scn.pointer or {}) do
			if ev.u == su + 1 then applyPointer(ev) end
		end
		if shots[su] then
			takeShots(scn.name .. "_" .. su)
		end
	end
	applyKeys("")
	releasePointer()
	equip(nil)
	Pz.wait(30)
	Pz.log({ kind = "pme", scn = scn.name, n = Pz.n(), hitches = hitches })
	return hitches
end

if FORCE_QUIET then M.quiet(false) end
pcall(function() getCore():addKeyBinding("PanCamera", Keyboard[PAN_KEY_LUA], 0, false, false, false) end)
-- the force flags of run and sprint are cleared every frame unless the toggle-to-run option is on (measured: probe_input.lua)
Pz.call(getCore(), "setToggleToRun", true)
for _, scn in ipairs(SCEN) do
	local attempt = 1
	while run(scn) > 0 and attempt < RETRIES do attempt = attempt + 1 end
end
Pz.done()
