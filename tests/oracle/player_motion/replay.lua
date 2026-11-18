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
	"isJustMoved", "isPlayerMoving", "isCollidedN", "isCollidedS", "isCollidedE", "isCollidedW", "isCollidedThisFrame", "isCollidedWithDoor" }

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
			Pz.log({ ev = "key_req", letter = letter, down = down })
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
	if scn.zoomed then
		local z = getCore():getZoom(0)
		local ox, oy = getCameraOffX(), getCameraOffY()
		r.cam = { z = z, ox = ox, oy = oy,
			sx = (IsoUtils.XToScreen(p:getX(), p:getY(), p:getZ(), 0) - ox) / z, sy = (IsoUtils.YToScreen(p:getX(), p:getY(), p:getZ(), 0) - oy) / z,
			mx = getMouseX(), my = getMouseY() }
	end
	local dm = Pz.call(p, "getDeferredMovement", Vector2.new())
	if dm then r.dm = { dm:getX(), dm:getY() } end
	r.dad, r.daw = Pz.call(p, "getDeferredAngleDelta"), Pz.call(p, "getDeferredRotationWeight")
	r.fl = {}
	for _, f in ipairs(FLAGS) do
		local v = Pz.call(p, f)
		if v ~= nil then r.fl[f] = v end
	end
	local co = Pz.call(p, "getCollidedObject")
	if co then
		r.co = tostring(Pz.call(Pz.call(co, "getSprite"), "getName")) .. "|" .. tostring(Pz.call(co, "getObjectName"))
	end
	r.vs, r.vf = variables()
	r.tr = tracks()
	r.dbg = Pz.call(p, "getAnimationDebug")
	Pz.log(r)
end

-- Per drawn frame (render tick) rows, for scenarios with frames=true: the frame's wall time, the update counter, the place the game holds, the
-- sneak flag, the first tracks of the animation (clip, time, weight), the zoom and the camera offsets, and the screen place of the player and of a
-- fixed tile. The display's refresh paces the stock (client_motion.py --refresh), so the rows say whether the stock steps and draws once per
-- update or once per frame. Kind "pmf"; the stock position-log converter ignores them (tools/parity/player_motion/frames_report.py reads them).
local frameLog, frameNo = false, 0
local FIXED_TILE = { 10693.5, 9378.5, 0 }
local function frameRow()
	frameNo = frameNo + 1
	local px = IsoUtils.XToScreen(p:getX(), p:getY(), p:getZ(), 0)
	local py = IsoUtils.YToScreen(p:getX(), p:getY(), p:getZ(), 0)
	local tx = IsoUtils.XToScreen(FIXED_TILE[1], FIXED_TILE[2], FIXED_TILE[3], 0)
	local ty = IsoUtils.YToScreen(FIXED_TILE[1], FIXED_TILE[2], FIXED_TILE[3], 0)
	local tr = {}
	for layer = 0, 1 do
		for ti = 0, 5 do
			local name = Pz.call(p, "dbgGetAnimTrackName", layer, ti)
			if name == nil or name == "" then break end
			tr[#tr + 1] = { layer, name, Pz.call(p, "dbgGetAnimTrackTime", layer, ti), Pz.call(p, "dbgGetAnimTrackWeight", layer, ti) }
		end
	end
	Pz.log({ kind = "pmf", f = frameNo, ms = getTimestampMs(), x = p:getX(), y = p:getY(), sn = Pz.call(p, "isSneaking"),
		an = Pz.call(p, "getAnimationStateName"), aa = Pz.call(p, "getAnimAngle"), z = getCore():getZoom(0), ox = getCameraOffX(), oy = getCameraOffY(),
		px = px, py = py, tx = tx, ty = ty, tf = Pz.call(getGameTime(), "getThirtyFPSMultiplier"), tr = tr })
end
Events.OnRenderTick.Add(function() if frameLog then pcall(frameRow) end end)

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
-- zoomed scenarios (head flag `zoomed`): the pointer offsets are screen pixels from the chest's place at the run's zoom: the window shows the world
-- `zoom` times larger, so the world pixel offsets of the feet and the chest rise are divided by the zoom (screen = (world - camera offset) / zoom)
local function playerScreenZoomed()
	local z = getCore():getZoom(0)
	local x = (IsoUtils.XToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffX()) / z
	local y = (IsoUtils.YToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffY() - AIM_ORIGIN_RISE) / z
	return x, y
end
local zoomedPointer = false
local zoomScrolled = 0
local PAN_KEY_LUA, PAN_KEY_XDO = "KEY_P", "p"
local pointerAt = nil
local function firePointer(action, value)
	reqSeq = reqSeq + 1
	local w = getFileWriter("pzr_motion_keys.txt", true, true)
	if w then w:write(reqSeq .. "|" .. action .. "|" .. value .. "\n") w:close() end
end
local function applyPointer(ev)
	if ev.zoomscroll then
		local del = ev.zoomscroll < 0 and -1 or 1
		for _ = 1, math.abs(ev.zoomscroll) do
			pcall(function() getCore():doZoomScroll(0, del) end)
			zoomScrolled = zoomScrolled + del
		end
		Pz.log({ ev = "zoomscroll", steps = ev.zoomscroll, target = Pz.call(getCore(), "getZoom", 0) })
	end
	if ev.mouse then
		local sx, sy
		if zoomedPointer then sx, sy = playerScreenZoomed() else sx, sy = playerScreen() end
		pointerAt = { math.floor(sx + ev.mouse[1] + 0.5), math.floor(sy + ev.mouse[2] + 0.5) }
		firePointer("move", pointerAt[1] .. "," .. pointerAt[2])
	end
	if ev.screen then
		pointerAt = { ev.screen[1], ev.screen[2] }
		firePointer("move", pointerAt[1] .. "," .. pointerAt[2])
	end
	if ev.wheel then
		Pz.log({ ev = "wheel_req", dir = ev.wheel })
		firePointer("click", ev.wheel > 0 and "4" or "5")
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

-- A loaded character (head field `load`, the turning audit): axes (then pencils to the exact share) are added to the inventory until the carried weight reaches the share of the limit
-- that the heavy-load level asks for (level 1 just above the limit, 2 from 1.25 times, 3 from 1.5 times, 4 from 1.75 times); removed again at the end.
local LOAD_SHARE = { [1] = 1.02, [2] = 1.27, [3] = 1.52, [4] = 1.77 }
local loadedItems = {}
local function unload()
	pcall(function() for _, it in ipairs(loadedItems) do p:getInventory():Remove(it) end end)
	loadedItems = {}
end
local function applyLoad(level)
	unload()
	if not level or level <= 0 then return end
	pcall(function()
		local inv = p:getInventory()
		local want = LOAD_SHARE[level] * p:getMaxWeight()
		local k = 0
		while inv:getCapacityWeight() < want and k < 400 do
			local kind = (inv:getCapacityWeight() + 3.0 <= want) and "Base.Axe" or "Base.Pencil"
			loadedItems[#loadedItems + 1] = inv:AddItem(kind) k = k + 1
		end
	end)
	Pz.log({ ev = "load", level = level, items = #loadedItems, maxw = Pz.call(p, "getMaxWeight"), weight = Pz.call(p:getInventory(), "getCapacityWeight") })
end

-- Object-collision study (spec/sim/object-collision.md): for the squares a scenario lists under `probe`, one "pmo" row each with the objects (tile name, class,
-- type), the square's collision-relevant flags, whether the square is free, the moving objects on it, and the engine's own grid verdict from the square to the
-- next one along the walk (`link`: {x, y, dx, dy}). One "pmv" row counts the vehicles and zombies near the player.
local PROBE_FLAGS = { "solid", "solidtrans", "collideN", "collideW", "HoppableN", "HoppableW", "TallHoppableN", "TallHoppableW", "blocksight", "vegitation",
	"pushable", "solidfloor", "water", "trans", "exterior", "canPathN", "canPathW", "windowN", "windowW", "doorN", "doorW" }
local OBJECT_FLAGS = { "solid", "solidtrans", "collideN", "collideW", "HoppableN", "HoppableW", "TallHoppableN", "TallHoppableW", "canPathN", "canPathW", "WallN", "WallW", "WallNTrans", "WallWTrans" }
local function squareRow(x, y, z)
	local sq = getCell():getGridSquare(x, y, z)
	if not sq then return { x = x, y = y, z = z, none = true } end
	local objs = {}
	local list = sq:getObjects()
	for i = 0, list:size() - 1 do
		local o = list:get(i)
		local spr = Pz.call(o, "getSprite")
		local entry = { n = tostring(spr and Pz.call(spr, "getName") or ""), c = tostring(Pz.call(o, "getObjectName")), t = tostring(Pz.call(o, "getType")) }
		-- the flags this object's own property set holds and those of its sprite (the hoppable and collide flags: do they agree with the tile definition?)
		local own, sprite = {}, {}
		for _, name in ipairs(OBJECT_FLAGS) do
			local f = IsoFlagType[name]
			local op = Pz.call(o, "getProperties")
			local sp = spr and Pz.call(spr, "getProperties")
			if f ~= nil and op ~= nil and Pz.call(op, "has", f) == true then own[#own + 1] = name end
			if f ~= nil and sp ~= nil and Pz.call(sp, "has", f) == true then sprite[#sprite + 1] = name end
		end
		entry.own, entry.spr = table.concat(own, ","), table.concat(sprite, ",")
		objs[#objs + 1] = entry
	end
	local fl = {}
	for _, name in ipairs(PROBE_FLAGS) do
		local f = IsoFlagType[name]
		if f ~= nil and Pz.call(sq, "has", f) == true then fl[#fl + 1] = name end
	end
	return { x = x, y = y, z = z, objs = objs, fl = table.concat(fl, ","), free = Pz.call(sq, "isFree", false), mov = Pz.call(Pz.call(sq, "getMovingObjects"), "size"),
		veh = Pz.call(sq, "getVehicleContainer") ~= nil }
end
local function dumpProbe(scn)
	for _, q in ipairs(scn.probe or {}) do
		local row = squareRow(q[1], q[2], q[3] or 0)
		row.kind, row.scn = "pmo", scn.name
		local link = q[4]
		if link then
			local a = getCell():getGridSquare(q[1], q[2], q[3] or 0)
			local b = getCell():getGridSquare(q[1] + link[1], q[2] + link[2], q[3] or 0)
			if a and b then
				row.blockedTo = Pz.call(a, "isBlockedTo", b)
				row.testCollide = Pz.call(a, "testCollideAdjacent", p, link[1], link[2], 0)
			end
		end
		Pz.log(row)
	end
	local near = {}
	local cx, cy = math.floor(p:getX()), math.floor(p:getY())
	for x = cx - 12, cx + 12 do
		for y = cy - 12, cy + 12 do
			local sq = getCell():getGridSquare(x, y, 0)
			if sq and Pz.call(sq, "getVehicleContainer") ~= nil then near[#near + 1] = { x, y } end
		end
	end
	local nz = 0
	local zs = getCell():getZombieList()
	for i = 0, zs:size() - 1 do
		local z = zs:get(i)
		if math.max(math.abs(z:getX() - p:getX()), math.abs(z:getY() - p:getY())) < 20 then nz = nz + 1 end
	end
	Pz.log({ kind = "pmv", scn = scn.name, vehicles = near, zombies = nz, x = p:getX(), y = p:getY() })
end

local function keysAt(scn, u)
	local keys = ""
	for _, seg in ipairs(scn.steps) do
		if seg.u <= u then keys = seg.keys or keys else break end
	end
	return keys
end

-- timed settle (head flag `timed`, the armleft scenarios): the pointer lines and key lines with a negative `u` are applied at their update of the
-- settle, one update at a time (the other scenarios apply every negative pointer line at the start of the settle); the zoom steps (`zoomscroll`) and the
-- zoomed pointer need the time between them. Lines at update 0 are applied before the first update.
local function settleTimed(scn)
	local last = nil
	local function keysNow(k)
		local keys = keysAt(scn, k)
		if keys ~= last then last = keys applyKeys(keys) end
	end
	for k = -(scn.settle or 120), -1 do
		for _, ev in ipairs(scn.pointer or {}) do
			if ev.u == k then applyPointer(ev) end
		end
		keysNow(k)
		Pz.wait(1)
	end
	for _, ev in ipairs(scn.pointer or {}) do
		if ev.u == 0 then applyPointer(ev) end
	end
end

-- window states for the window scenarios (head `windows`: {x, y, edge, op}; op is "open", "smashed" or "glass_removed"): the window on that square's north
-- (or west) edge is put into the state before the settle, and one "pmw" row logs what the window reports afterwards (or why it could not be changed).
local function setWindowState(scn, w)
	local row = { kind = "pmw", scn = scn.name, x = w.x, y = w.y, edge = w.edge, op = w.op, found = false, errors = {} }
	local sq = getCell():getGridSquare(w.x, w.y, w.z or 0)
	local list = sq and sq:getObjects()
	for i = 0, (list and list:size() or 0) - 1 do
		local o = list:get(i)
		if Pz.call(o, "getObjectName") == "Window" and (Pz.call(o, "getNorth") == (w.edge == "N")) then
			row.found = true
			local function try(label, fn)
				local ok, err = pcall(fn)
				if not ok then row.errors[#row.errors + 1] = label .. ": " .. tostring(err) end
			end
			try("unlock", function() o:setIsLocked(false) o:setPermaLocked(false) end)
			if w.op == "open" then
				try("open", function() if not o:IsOpen() then o:ToggleWindow(p) end end)
			else
				try("smash", function() o:smashWindow() end)
				if w.op == "glass_removed" then try("glass", function() o:removeBrokenGlass() end) end
			end
			row.open, row.smashed, row.glass_removed = Pz.call(o, "IsOpen"), Pz.call(o, "isDestroyed"), Pz.call(o, "isGlassRemoved")
			local spr = Pz.call(o, "getSprite")
			row.sprite = tostring(spr and Pz.call(spr, "getName") or "")
		end
	end
	Pz.log(row)
end

-- a fall, a trip or a scratch of one scenario must not carry into the next (the turning audit found a leg wound of a sprint through a hedge slowing the walks after it)
local function heal()
	pcall(function() p:getBodyDamage():RestoreToFullHealth() end)
	pcall(function() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end)
end

local function place(scn)
	local s = scn.start
	heal()
	Pz.tpHold(s[1], s[2], s[3], 60)
	p:setX(s[1]) p:setY(s[2]) p:setZ(s[3])
	applyKeys("")
	releasePointer()
	equip(scn.equip)
	applyLoad(scn.load)
	zoomedPointer = scn.zoomed == true
	if not scn.timed then
		for _, ev in ipairs(scn.pointer or {}) do
			if ev.u < 0 then applyPointer(ev) end
		end
	end
	local dir = scn.facing
	if dir then Pz.call(p, "setForwardDirection", Vector2.new(dir[1], dir[2])) end
	for _, w in ipairs(scn.windows or {}) do setWindowState(scn, w) end
	if scn.probe then pcall(Pz.clearZombies) end
	if scn.timed then settleTimed(scn) else Pz.wait(scn.settle or 120) end
	if scn.probe then
		pcall(Pz.clearZombies)
		local ok, err = pcall(dumpProbe, scn)
		if not ok then Pz.log({ ev = "probe_error", scn = scn.name, err = tostring(err) }) end
	end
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
local CLEAN_TF, RETRIES, STUMBLE_TRIES = 0.03, 4, 16
local hitches = 0

-- the stock's spine twist can be switched off (a debug option of the animator): scenarios with notwist=true play without it, the others with it
local TWIST_OPTION = "Character.Debug.Animate.NoBoneTwists"
local function setTwist(off)
	pcall(function() getDebugOptions():setBoolean(TWIST_OPTION, off) end)
	local ok, now = pcall(function() return getDebugOptions():getBoolean(TWIST_OPTION) end)
	Pz.log({ ev = "twist_option", off = off, readback = ok and now or "error" })
end

-- stumble scenarios (head flag `stumble`, the fence-vault picture comparison): the character is set up for a high stumble chance (clumsy, obese, fitness 0)
-- and a trial whose vault does not come out as the stumble is stopped and played again from the start (the shots of the stopped trial are overwritten)
local STUMBLE_TRAITS = { "CLUMSY", "OBESE" }
local function setStumbleSetup(on)
	for _, name in ipairs(STUMBLE_TRAITS) do
		pcall(function()
			local traits = p:getCharacterTraits()
			if on then traits:add(CharacterTrait[name]) else traits:remove(CharacterTrait[name]) end
		end)
	end
	pcall(function() p:setPerkLevelDebug(Perks.Fitness, on and 0 or 5) end)
	Pz.log({ ev = "stumble_setup", on = on })
end
local function vaultOutcome()
	if Pz.call(p, "getCurrentStateName") ~= "ClimbOverFenceState" then return nil end
	local ok, v = pcall(function() return p:getVariableString("ClimbFenceOutcome") end)
	return ok and v or ""
end

local function run(scn)
	useKeys = scn.input == "keys"
	hitches = 0
	frameLog = false
	setTwist(scn.notwist == true)
	pictureSetup(scn)
	place(scn)
	local shots = {}
	for _, u in ipairs(scn.shots or {}) do shots[u] = true end
	Pz.log({ kind = "pmh", scn = scn.name, start = scn.start, updates = scn.updates, settle = scn.settle, zoom = getCore():getZoom(0),
		x0 = p:getX(), y0 = p:getY(), n0 = Pz.n(), pointer = pointerAt, screen = { playerScreen() } })
	applyKeys(keysAt(scn, 0))
	frameLog = scn.frames == true
	for su = 0, scn.updates - 1 do
		Pz.wait(1)
		pcall(function() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end)
		local tf = Pz.call(getGameTime(), "getThirtyFPSMultiplier")
		if tf and not scn.frames and math.abs(tf - 0.5) > CLEAN_TF then hitches = hitches + 1 end   -- frames scenarios run at the display's rate (tf is not 0.5 above 60 Hz)
		snapshot(scn, su)
		applyKeys(su + 1 < scn.updates and keysAt(scn, su + 1) or "")
		for _, ev in ipairs(scn.pointer or {}) do
			if ev.u == su + 1 then applyPointer(ev) end
		end
		if shots[su] then
			takeShots(scn.name .. "_" .. su)
		end
		local outcome = scn.stumble and vaultOutcome()
		if outcome then
			Pz.log({ ev = "vault_outcome", scn = scn.name, su = su, outcome = outcome })
			if outcome ~= "fall" then hitches = hitches + 1 break end
		end
	end
	frameLog = false
	applyKeys("")
	releasePointer()
	equip(nil)
	unload()
	if zoomScrolled ~= 0 then
		pcall(function() for _ = 1, math.abs(zoomScrolled) do getCore():doZoomScroll(0, zoomScrolled < 0 and 1 or -1) end end)
		zoomScrolled = 0
	end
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
	local limit = scn.timed and 1 or (scn.stumble and STUMBLE_TRIES or RETRIES)
	if scn.stumble then setStumbleSetup(true) end      -- a timed (pointer-driven) scenario is not repeated for a hitch: the pointer makes it a steady-state run anyway, and a hitch pair at the same update showed in every repeat
	while run(scn) > 0 and attempt < limit do attempt = attempt + 1 end
	if scn.stumble then setStumbleSetup(false) end
end
Pz.done()
