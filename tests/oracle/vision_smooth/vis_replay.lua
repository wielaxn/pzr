-- Vision smoothing probe (queue task VIS-SMOOTH, step 1): the stock client in its own solo world plays key scripts (the player-motion format, input at
-- update granularity: tests/oracle/player_motion/replay.lua) and logs, at EVERY update, what the player's sight and the light make of a fixed box of world squares:
--   "vs"  row per update: the player (place, look vector, body angle, forward direction), the camera (offsets, target offsets, right-click offsets, zoom),
--         the pointer, and for every square of the scenario's box in a fixed order: one hex digit of flags (1 can-see, 2 could-see, 4 seen), the dark
--         multiplier and its target (one letter each: 'a' + round(20 v)), and the light's red byte (two hex digits of 255 x r; the field's light is grey by day)
--   "vo"  row per update (only when the scenario lists `objs`): the objects of those squares: sprite name, alpha and target alpha for player 0
--   "vf"  row per drawn frame: frame counter, update counter, wall clock, the player's place, camera offsets, zoom and (scenarios that list `frameObjs`) the alphas of those squares' objects
--         (the fade steps run per drawn frame; the wall clock aligns the frames of a video of the window with the updates)
-- plus the header "vsh" (box, first update number, the clock) and the end "vse". The scenario table comes from pm_scenarios.lua (tools/oracle/player_motion_stock.py
-- format: name, start, facing, settle, updates, steps, pointer, shots) and the box and object lists from vs_cfg.lua, both written by tools/parity/vision_smooth/stock.py.
-- Public Lua API of the game only. The checker is tools/parity/vision_smooth/analyse.py.
local M = Pz.lib("lib.lua")
local SCEN = Pz.lib("pm_scenarios.lua")
local CFG = Pz.lib("vs_cfg.lua")
local p = Pz.player()

local RUN_RATE, WALK_RATE = 2.0, 1.95
local CLEAN_TF = 0.03
local PAN_KEY_LUA, PAN_KEY_XDO = "KEY_P", "p"

local function has(keys, k) return string.find(keys, k, 1, true) ~= nil end
local function moveVector(keys)
	local x, y = 0, 0
	if has(keys, "W") then y = -1 elseif has(keys, "S") then y = 1 end
	if has(keys, "A") then x = -1 elseif has(keys, "D") then x = 1 end
	local len = math.sqrt(x * x + y * y)
	if len == 0 then return 0, 0 end
	local rate = (has(keys, "R") or has(keys, "P")) and RUN_RATE or WALK_RATE
	return x / len * rate, y / len * rate
end
local function applyKeys(keys)
	local x, y = moveVector(keys)
	local moving = x ~= 0 or y ~= 0
	Pz.call(p, "setAutoWalk", moving)
	Pz.call(p, "setAutoWalkDirection", Vector2.new(x, y))
	Pz.call(p, "setForceRun", moving and (has(keys, "R") or has(keys, "P")))
	Pz.call(p, "setForceSprint", moving and has(keys, "P"))
	Pz.call(p, "setSneaking", has(keys, "C"))
end
local function keysAt(scn, u)
	local keys = ""
	for _, seg in ipairs(scn.steps) do
		if seg.u <= u then keys = seg.keys or keys else break end
	end
	return keys
end

-- ---------------------------------------------------------------- the pointer and the pan key (real events through the runner, not update exact)
local reqSeq = 0
local AIM_ORIGIN_RISE = 93
local function playerScreen()
	local x = IsoUtils.XToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffX()
	local y = IsoUtils.YToScreen(p:getX(), p:getY(), p:getZ(), 0) - getCameraOffY() - AIM_ORIGIN_RISE
	return x, y
end
local function firePointer(action, value)
	reqSeq = reqSeq + 1
	local w = getFileWriter("pzr_motion_keys.txt", true, true)
	if w then w:write(reqSeq .. "|" .. action .. "|" .. value .. "\n") w:close() end
end
local pointerAt = nil
local function applyPointer(ev)
	if ev.mouse then
		local sx, sy = playerScreen()
		pointerAt = { math.floor(sx + ev.mouse[1] + 0.5), math.floor(sy + ev.mouse[2] + 0.5) }
		firePointer("move", pointerAt[1] .. "," .. pointerAt[2])
	end
	if ev.button == "right" then firePointer("mousedown", "3")
	elseif ev.button == "pan" then firePointer("down", PAN_KEY_XDO)
	elseif ev.button == "none" then firePointer("mouseup", "3") firePointer("up", PAN_KEY_XDO) end
end
local function releasePointer() firePointer("mouseup", "3") firePointer("up", PAN_KEY_XDO) end

-- ---------------------------------------------------------------- what is read
local lookV = Vector2.new()
local function num(f, ...)
	local ok, v = pcall(f, ...)
	if ok and type(v) == "number" then return v end
	return nil
end

local HEX = { "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "a", "b", "c", "d", "e", "f" }
local function squareChars(sq)
	local f = 0
	if sq:isCanSee(0) then f = f + 1 end
	if sq:isCouldSee(0) then f = f + 2 end
	if sq:getSeen(0) then f = f + 4 end
	local dm = num(function() return sq:getDarkMulti(0) end) or 0
	local td = num(function() return sq:getTargetDarkMulti(0) end) or 0
	local lum = 0
	local ok, li = pcall(function() return sq:getLightInfo(0) end)
	if ok and li then lum = math.floor(255 * li:getR() + 0.5) end
	if lum > 255 then lum = 255 end
	local hi, lo = math.floor(lum / 16), lum - 16 * math.floor(lum / 16)
	return HEX[f + 1] .. string.char(97 + math.min(25, math.max(0, math.floor(20 * dm + 0.5)))) .. string.char(97 + math.min(25, math.max(0, math.floor(20 * td + 0.5)))) .. HEX[hi + 1] .. HEX[lo + 1]
end

local function boxString(box)
	local c, z = getCell(), box.z or 0
	local out = {}
	for y = box.y0, box.y1 do
		for x = box.x0, box.x1 do
			local sq = c:getGridSquare(x, y, z)
			out[#out + 1] = sq and squareChars(sq) or "-----"
		end
	end
	return table.concat(out)
end

local function objectList(list, z)
	local c = getCell()
	local out = {}
	for _, q in ipairs(list) do
		local sq = c:getGridSquare(q[1], q[2], q[3] or z or 0)
		if sq then
			local objs = sq:getObjects()
			for i = 0, objs:size() - 1 do
				local o = objs:get(i)
				local spr = o:getSprite()
				local name = spr and spr:getName() or ""
				local kind = tostring(o:getObjectName())
				if kind ~= "IsoGrass" and not string.find(name, "blends_", 1, true) and not string.find(name, "e_newgrass", 1, true) and not string.find(name, "floors_", 1, true) then
					out[#out + 1] = { q[1], q[2], q[3] or z or 0, i, name, kind, num(function() return o:getAlpha(0) end), num(function() return o:getTargetAlpha(0) end) }
				end
			end
		end
	end
	return out
end

local function playerRow(scn, su, cfg)
	local r = { kind = "vs", scn = scn.name, su = su, n = Pz.n(), ms = getTimestampMs(), x = p:getX(), y = p:getY(), z = p:getZ(),
		tf = Pz.call(getGameTime(), "getThirtyFPSMultiplier"), aa = Pz.call(p, "getAnimAngle"), tw = Pz.call(p, "getTwist"),
		st = Pz.call(p, "getCurrentStateName"), an = Pz.call(p, "getAnimationStateName"), aim = Pz.call(p, "isAiming") }
	local lv = Pz.call(p, "getLookVector", lookV)
	if lv then r.lx, r.ly = lv:getX(), lv:getY() end
	local fd = Pz.call(p, "getForwardDirection")
	if fd then r.fx, r.fy = fd:getX(), fd:getY() end
	r.ox, r.oy = getCameraOffX(), getCameraOffY()
	r.tx, r.ty = num(IsoCamera.getTOffX), num(IsoCamera.getTOffY)
	r.rx, r.ry = num(IsoCamera.getRightClickOffX), num(IsoCamera.getRightClickOffY)
	r.zoom = getCore():getZoom(0)
	r.mx, r.my = getMouseX(), getMouseY()
	local t0 = getTimestampMs()
	r.box = boxString(cfg.box)
	r.cost = getTimestampMs() - t0
	Pz.log(r)
	if cfg.objs then Pz.log({ kind = "vo", scn = scn.name, su = su, o = objectList(cfg.objs, cfg.box.z) }) end
end

-- per drawn frame
local frameCfg, frameNo, frameScn = nil, 0, nil
Events.OnRenderTick.Add(function()
	if not frameCfg then return end
	frameNo = frameNo + 1
	local ok, err = pcall(function()
		local row = { kind = "vf", scn = frameScn, f = frameNo, n = Pz.n(), ms = getTimestampMs(), x = p:getX(), y = p:getY(), ox = getCameraOffX(), oy = getCameraOffY(),
			zoom = getCore():getZoom(0) }
		if frameCfg.frameObjs then row.o = objectList(frameCfg.frameObjs, frameCfg.box.z) end
		Pz.log(row)
	end)
	if not ok then Pz.log({ ev = "frame_error", err = tostring(err) }) frameCfg = nil end
end)

-- ---------------------------------------------------------------- pictures of the paused world (optional: scenario `shots`)
local shotWait = nil
local function setSpeed(n) pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(n) end) end
local function readAck()
	local r = getFileReader("pzr_motion_keys_ack.txt", false)
	if not r then return 0 end
	local line = r:readLine()
	r:close()
	return tonumber(line) or 0
end
local function hideUi()
	local ok, ui = pcall(UIManager.getUI)
	if ok and ui then
		for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end
	end
	pcall(function() UIManager.setVisibleAllUI(false) end)
	pcall(function() p:setShowTag(false) p:setShowAdminTag(false) end)
end
Events.OnTickEvenPaused.Add(function()
	if not shotWait or readAck() < shotWait then return end
	shotWait = nil
	setSpeed(1)
end)
local function takeShot(name)
	reqSeq = reqSeq + 1
	local w = getFileWriter("pzr_motion_keys.txt", true, true)
	if w then w:write(reqSeq .. "|shot|" .. name .. "\n") w:close() end
	shotWait = reqSeq
	setSpeed(0)
	while shotWait do coroutine.yield() end
end

-- ---------------------------------------------------------------- one scenario
local hitches = 0
local function openDoors(cfg)
	for _, q in ipairs(cfg.openDoors or {}) do
		local sq = getCell():getGridSquare(q[1], q[2], q[3] or 0)
		local objs = sq and sq:getObjects()
		for i = 0, (objs and objs:size() or 0) - 1 do
			local o = objs:get(i)
			if instanceof(o, "IsoDoor") then
				pcall(function() o:setLockedByKey(false) end)
				pcall(function() o:setLocked(false) end)
				if not o:IsOpen() then pcall(function() o:ToggleDoorSilent() end) end
				Pz.log({ ev = "door_opened", x = q[1], y = q[2], open = o:IsOpen(), north = o:getNorth() })
			end
		end
	end
end

local function place(scn, cfg)
	local s = scn.start
	Pz.tpHold(s[1], s[2], s[3], 60)
	p:setX(s[1]) p:setY(s[2]) p:setZ(s[3])
	applyKeys("")
	releasePointer()
	for _, ev in ipairs(scn.pointer or {}) do
		if ev.u < 0 then applyPointer(ev) end
	end
	local dir = scn.facing
	if dir then Pz.call(p, "setForwardDirection", Vector2.new(dir[1], dir[2])) end
	openDoors(cfg)
	Pz.wait(scn.settle or 120)
end

local function run(scn)
	local cfg = CFG[scn.name] or CFG.default
	hitches = 0
	frameCfg = nil
	if #(scn.shots or {}) > 0 then hideUi() end
	place(scn, cfg)
	local shots = {}
	for _, u in ipairs(scn.shots or {}) do shots[u] = true end
	local box = cfg.box
	Pz.log({ kind = "vsh", scn = scn.name, start = scn.start, updates = scn.updates, settle = scn.settle, n0 = Pz.n(), x0 = p:getX(), y0 = p:getY(),
		box = { box.x0, box.y0, box.x1, box.y1, box.z or 0 }, zoom = getCore():getZoom(0), hour = getGameTime():getTimeOfDay(),
		objs = cfg.objs, frames = cfg.frames == true })
	applyKeys(keysAt(scn, 0))
	for _, ev in ipairs(scn.pointer or {}) do
		if ev.u == 0 then applyPointer(ev) end
	end
	frameScn = scn.name
	frameCfg = cfg
	for su = 0, scn.updates - 1 do
		Pz.wait(1)
		pcall(function() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end)
		local tf = Pz.call(getGameTime(), "getThirtyFPSMultiplier")
		if tf and math.abs(tf - 0.5) > CLEAN_TF then hitches = hitches + 1 end
		local ok, err = pcall(playerRow, scn, su, cfg)
		if not ok then Pz.log({ ev = "row_error", su = su, err = tostring(err) }) end
		applyKeys(su + 1 < scn.updates and keysAt(scn, su + 1) or "")
		for _, ev in ipairs(scn.pointer or {}) do
			if ev.u == su + 1 then applyPointer(ev) end
		end
		if shots[su] then takeShot(scn.name .. "_" .. su) end
	end
	frameCfg = nil
	applyKeys("")
	releasePointer()
	Pz.wait(30)
	Pz.log({ kind = "vse", scn = scn.name, n = Pz.n(), hitches = hitches })
	return hitches
end

M.quiet(false)
M.holdHour(12)
pcall(function() getCore():addKeyBinding("PanCamera", Keyboard[PAN_KEY_LUA], 0, false, false, false) end)
Pz.call(getCore(), "setToggleToRun", true)
Pz.call(getCore(), "setOptionPanCameraWhileAiming", false)
for _, scn in ipairs(SCEN) do
	run(scn)
end
Pz.done()
