-- World-object open and close in the stock, update by update (spec/render/object-animations.md OA-M1 to OA-M8; queue ANIM-HELD addendum (a), S4a.2b):
-- a row of objects is made on the gravel road (doors of every sprite kind, gates, a garage door leaf, a pair door, a window, a curtain), each is toggled
-- through the engine call the shipped actions use (ToggleDoor / ToggleWindow / ToggleCurtain through the object's own call), and for the next 40 updates one
-- row per object says: its sprite name, open flag, animating flag; at chosen updates the world is paused after the update and the frame is photographed (the
-- player hidden, the interface hidden). The same is done for closing. Only the objects' own change over time is measured here; the character's animation
-- on an open action is measured by the shipped actions (ISOpenCloseDoor and the others set no animation: see the spec). No sound: the client is silenced by
-- tools/oracle/client_motion.py. Run:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label object_frames --script tests/oracle/player_motion/object_frames.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local X0, Y0 = Pz.objX0 or 10618, Pz.objY0 or 9280      -- the first object square, on the open grass field of lib.lua (M.CENTRE); the others follow 3 squares to the east
local STEP = 3
local ROWS = 40
local SHOT_UPDATES = { [0] = true, [1] = true, [2] = true, [3] = true, [4] = true, [6] = true, [8] = true, [10] = true, [12] = true, [14] = true, [16] = true,
	[18] = true, [20] = true, [24] = true, [30] = true }

-- (label, class, sprite, north)
local SPECS = {
	{ "door_w", "IsoDoor", "fixtures_doors_01_44", false },
	{ "door_n", "IsoDoor", "fixtures_doors_01_45", true },
	{ "door02_w", "IsoDoor", "fixtures_doors_02_4", false },
	{ "gate_wood", "IsoDoor", "fixtures_doors_fences_01_12", false },
	{ "gate_metal", "IsoDoor", "fixtures_doors_fences_01_16", false },
	{ "bath_door", "IsoDoor", "fixtures_bathroom_01_48", false },
	{ "shack_door", "IsoDoor", "carpentry_01_48", false },
	{ "pair_left", "IsoDoor", "fixtures_doors_01_16", false },
}

local function hideUi()
	pcall(function() UIManager.setVisibleAllUI(false) end)
	pcall(function() p:setShowTag(false) p:setShowAdminTag(false) end)
	local ok, ui = pcall(UIManager.getUI)
	if ok and ui then for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end end
end

local function hidePlayer(hidden)
	pcall(function() p:setGhostMode(hidden) end)
	pcall(function() p:setInvisible(hidden) end)
	pcall(function() p:setAlphaAndTarget(hidden and 0.0 or 1.0) end)
	pcall(function() p:setAlphaAndTarget(0, hidden and 0.0 or 1.0) end)
end

-- the shot handshake of replay.lua: pause after the current update, ask the runner for a picture, wait for its answer in OnTickEvenPaused, run on
local reqSeq, shotWait = 100000, nil      -- far above the mod's own request numbers: this script must run after every script that uses Pz.key or Pz.shot
local function readAck()
	local r = getFileReader("pzr_motion_keys_ack.txt", false)
	if not r then return 0 end
	local line = r:readLine()
	r:close()
	return tonumber(line) or 0
end
local function setSpeed(n) pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(n) end) end
Events.OnTickEvenPaused.Add(function()
	if not shotWait or readAck() < shotWait then return end
	shotWait = nil
	setSpeed(1)
end)
local function pausedShot(name)
	reqSeq = reqSeq + 1
	local w = getFileWriter("pzr_motion_keys.txt", true, true)
	if w then w:write(reqSeq .. "|shot|" .. name .. "\n") w:close() end
	shotWait = reqSeq
	setSpeed(0)
	while shotWait do coroutine.yield() end
end

local function makeObject(spec, x)
	local label, class, sprite, north = spec[1], spec[2], spec[3], spec[4]
	local sq = getCell():getGridSquare(x, Y0, 0)
	if not sq then Pz.log({ ev = "obj_nosq", label = label }) return nil end
	local obj
	local ok, err = pcall(function()
		if class == "IsoDoor" then obj = IsoDoor.new(getCell(), sq, sprite, north)
		elseif class == "IsoWindow" then obj = IsoWindow.new(getCell(), sq, sprite, north)
		elseif class == "IsoCurtain" then obj = IsoCurtain.new(getCell(), sq, sprite, north) end
		sq:AddSpecialObject(obj)
	end)
	Pz.log({ ev = "obj_made", label = label, sprite = sprite, ok = ok, err = (not ok) and tostring(err) or nil })
	return ok and obj or nil
end

local function info(obj)
	local spr = Pz.call(obj, "getSprite")
	local sm = Pz.call(obj, "getSpriteModel")
	return { sprite = spr and Pz.call(spr, "getName") or nil, open = Pz.call(obj, "IsOpen"), anim = Pz.call(obj, "isAnimating"),
		model = sm and Pz.call(sm, "getModelScriptName") or nil, animName = sm and sm.animationName or nil, alpha = Pz.call(obj, "getAlpha", 0) }
end

local objects = {}
local function logAll(phase, i)
	local row = { ev = "obj_u", phase = phase, i = i, n = Pz.n(), objs = {} }
	for _, o in ipairs(objects) do row.objs[o.label] = info(o.obj) end
	Pz.log(row)
end

local function toggleAll()
	for _, o in ipairs(objects) do
		pcall(function() o.obj:ToggleDoor(p) end)
	end
end

hideUi()
Pz.tpHold(X0 + 8, Y0 + 3, 0, 60)
Pz.wait(60)
-- zoom in to about 0.5 (the body about 250 pixels tall): the scroll step that lowers the zoom value is found by trying one step (the zoom changes over about 30 frames)
local function zoomTo(target)
	for _ = 1, 8 do
		local z0 = getCore():getZoom(0)
		if z0 <= target then break end
		pcall(function() getCore():doZoomScroll(0, -1) end)
		Pz.wait(40)
		if getCore():getZoom(0) > z0 then pcall(function() getCore():doZoomScroll(0, 1) end) Pz.wait(40) end
	end
end
zoomTo(0.5)
hidePlayer(true)
Pz.log({ ev = "obj_zoom", zoom = getCore():getZoom(0), camx = getCameraOffX(), camy = getCameraOffY(),
	sx = IsoUtils.XToScreen(X0, Y0, 0, 0), sy = IsoUtils.YToScreen(X0, Y0, 0, 0) })
for k, spec in ipairs(SPECS) do
	local obj = makeObject(spec, X0 + (k - 1) * STEP)
	if obj then objects[#objects + 1] = { label = spec[1], obj = obj, x = X0 + (k - 1) * STEP } end
end
-- when the objects could not be made, the doors of the map near the start are used instead
if #objects == 0 then
	local seen = {}
	for x = 10640, 10730 do
		for y = 9330, 9430 do
			local sq = getCell():getGridSquare(x, y, 0)
			if sq then
				local objs = sq:getObjects()
				for i = 0, objs:size() - 1 do
					local o = objs:get(i)
					if instanceof(o, "IsoDoor") and #objects < 8 then
						local name = Pz.call(Pz.call(o, "getSprite"), "getName")
						if not seen[name] then seen[name] = true objects[#objects + 1] = { label = "map_" .. tostring(name), obj = o, x = x } end
					end
				end
			end
		end
	end
	Pz.log({ ev = "obj_fallback", count = #objects })
end
Pz.wait(60)
logAll("made", 0)
pausedShot("obj_closed")

for _, phase in ipairs({ "open", "close" }) do
	logAll(phase .. "_before", 0)
	toggleAll()
	for i = 1, ROWS do
		Pz.wait(1)
		logAll(phase, i)
		if SHOT_UPDATES[i] then pausedShot("obj_" .. phase .. "_" .. i) end
	end
	Pz.wait(30)
	pausedShot("obj_" .. phase .. "_settled")
end

for _, o in ipairs(objects) do pcall(function() o.obj:removeFromSquare() o.obj:removeFromWorld() end) end
hidePlayer(false)
if not Pz.suite then Pz.done() end
