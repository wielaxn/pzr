-- pzr_screens, client half: drives the scenes of the screenshot oracle (tools/oracle/screens.py).
-- Input:  <cachedir>/Lua/pzr_screens_scenes.txt, "|"-separated lines:
--   mode|run|scout                     run = hold each scene for screenshots; scout = list the tiles around each scene
--   discover|1                         also write the API names the mod can see (pzr_screens_api.txt)
--   scene|name|x|y|z|zoom|hour|ui|weather|player|settle|hold|facing
--   obj|kind|x|y|z|arg                 belongs to the last scene (kinds: zombie, item, tile)
--   probe|label|x|y|z                  extra square whose screen position is dumped, last scene
--   opt|ox|0.5, opt|oy|0.5             player position inside the scene square (default 0.5, 0.5)
--   opt|vis|radius|zmin|zmax           after each phase is ready, list every square within radius of the player, levels zmin..zmax
--                                      (can see, could see, seen, light colour, objects with alpha), and every character
--   opt|dbg|<debug option name>|0/1    set a debug option of the game (needs the client started with -debug)
--   opt|clim|<FLOAT_NAME>|<value>      override a climate value of the game (for example FLOAT_NIGHT_STRENGTH) so a scene can be dark
--   phase|name|zoom|ox|oy|player       starts a phase of the last scene (each of zoom, ox, oy, player may be empty = the scene's own);
--                                      the scene is held once per phase
--   ptile|x|y|z|sprite                 tile drawn only during the last phase named (on top of the scene's own tiles)
--   scout|radius                       radius in squares of the scout listing, last scene
-- Output: <cachedir>/Lua/pzr_screens_out.txt, one JSON line per event (the driver reads it), and console lines
--   starting "[pzr_screens]". Acknowledgement from the driver: <cachedir>/Lua/pzr_screens_ack.txt (one scene name per line).
-- The player stays where the scene puts it, so the camera is still; each frame while a scene is held writes the
-- screen position of every probed square.
local OUT, SCENES, ACK, API = "pzr_screens_out.txt", "pzr_screens_scenes.txt", "pzr_screens_ack.txt", "pzr_screens_api.txt"
local MODULE = "pzr_screens"
local ZOMBIE_MATCH_RADIUS = 1.5   -- squares: a placed zombie may drift a little
local GRID_RADIUS = 4            -- squares around the player probed in every scene
local WAIT_SQUARE_FRAMES = 1800
local WAIT_SERVER_FRAMES = 3600
local ACK_POLL_FRAMES = 10
local STEP_PAUSE_FRAMES = 60

local frame, inGame, gameStartFrame = 0, false, 0
local state, stateFrame = "boot", 0
local cfg = { mode = "run", discover = false, scenes = {} }
local sceneIndex, scene = 0, nil
local serverReady = nil
local holdFrames = 0
local phaseIndex = 1
local PHASE_SETTLE_FRAMES = 120

local function say(msg) print("[pzr_screens] f=" .. frame .. " " .. msg) end

-- ---------------------------------------------------------------- json
local function jstr(s) return '"' .. tostring(s):gsub('[%c"\\]', function(c) return string.format("\\u%04x", c:byte()) end) .. '"' end
local function isEmpty(t)
	for _ in pairs(t) do return false end
	return true
end
local function json(v)
	local t = type(v)
	if t == "number" then
		if v ~= v or v == math.huge or v == -math.huge then return "null" end
		if v == math.floor(v) and math.abs(v) < 1e9 then return string.format("%d", v) end
		return string.format("%.4f", v)
	elseif t == "boolean" then return tostring(v)
	elseif t == "string" then return jstr(v)
	elseif t == "table" then
		if v[1] ~= nil or isEmpty(v) then
			local parts = {}
			for i = 1, #v do parts[i] = json(v[i]) end
			return "[" .. table.concat(parts, ",") .. "]"
		end
		local keys = {}
		for k in pairs(v) do keys[#keys + 1] = k end
		table.sort(keys)
		local parts = {}
		for _, k in ipairs(keys) do parts[#parts + 1] = jstr(k) .. ":" .. json(v[k]) end
		return "{" .. table.concat(parts, ",") .. "}"
	end
	return "null"
end

local function emit(tbl)
	tbl.f = frame
	tbl.ms = getTimestampMs and tostring(getTimestampMs()) or "0"
	local w = getFileWriter(OUT, true, true)
	if not w then return end
	w:write(json(tbl) .. "\n")
	w:close()
end

-- ---------------------------------------------------------------- config
local function split(text, sep)
	local out = {}
	for piece in string.gmatch(text .. sep, "(.-)" .. sep:gsub("%p", "%%%0")) do out[#out + 1] = piece end
	return out
end

local function readLines(name)
	local r = getFileReader(name, false)
	if not r then return nil end
	local lines = {}
	local line = r:readLine()
	while line do lines[#lines + 1] = line line = r:readLine() end
	r:close()
	return lines
end

local function parseScene(f)
	return { name = f[2], x = tonumber(f[3]), y = tonumber(f[4]), z = tonumber(f[5]), zoom = tonumber(f[6]),
		hour = tonumber(f[7]), ui = f[8] == "1", weather = f[9], player = f[10], settle = tonumber(f[11]) or 300,
		hold = tonumber(f[12]) or 3000, baseZoom = tonumber(f[6]), basePlayer = f[10], facing = f[13] or "S", objs = {}, probes = {}, ox = 0.5, oy = 0.5,
		dbg = {}, clim = {}, phases = {} }
end

local function readConfig()
	local lines = readLines(SCENES)
	if not lines then return false end
	local last = nil
	for _, line in ipairs(lines) do
		local f = split(line, "|")
		if f[1] == "mode" then cfg.mode = f[2]
		elseif f[1] == "discover" then cfg.discover = f[2] == "1"
		elseif f[1] == "scene" then last = parseScene(f) cfg.scenes[#cfg.scenes + 1] = last
		elseif f[1] == "obj" and last then
			last.objs[#last.objs + 1] = { kind = f[2], x = tonumber(f[3]), y = tonumber(f[4]), z = tonumber(f[5]), arg = f[6] or "" }
		elseif f[1] == "probe" and last then
			last.probes[#last.probes + 1] = { label = f[2], x = tonumber(f[3]), y = tonumber(f[4]), z = tonumber(f[5]) }
		elseif f[1] == "scout" and last then last.radius = tonumber(f[2])
		elseif f[1] == "opt" and last then
			if f[2] == "ox" then last.ox = tonumber(f[3]) last.baseOx = last.ox
			elseif f[2] == "oy" then last.oy = tonumber(f[3]) last.baseOy = last.oy
			elseif f[2] == "vis" then last.vis = { radius = tonumber(f[3]), zmin = tonumber(f[4]), zmax = tonumber(f[5]) }
			elseif f[2] == "dbg" then last.dbg[#last.dbg + 1] = { name = f[3], value = f[4] == "1" }
			elseif f[2] == "clim" then last.clim[#last.clim + 1] = { name = f[3], value = tonumber(f[4]) }
			end
		elseif f[1] == "phase" and last then last.phases[#last.phases + 1] = { name = f[2], zoom = tonumber(f[3]), ox = tonumber(f[4]), oy = tonumber(f[5]),
			player = (f[6] ~= "" and f[6]) or nil, tiles = {} }
		elseif f[1] == "ptile" and last and #last.phases > 0 then
			local ph = last.phases[#last.phases]
			ph.tiles[#ph.tiles + 1] = { kind = "tile", x = tonumber(f[2]), y = tonumber(f[3]), z = tonumber(f[4]), arg = f[5] or "" }
		end
	end
	return true
end

-- ---------------------------------------------------------------- discovery
local function namesOf(obj)
	local names = {}
	if type(obj) == "table" then
		for k in pairs(obj) do names[#names + 1] = tostring(k) end
	else
		local ok, mt = pcall(getmetatable, obj)
		if ok and type(mt) == "table" and type(mt.__index) == "table" then
			for k in pairs(mt.__index) do names[#names + 1] = tostring(k) end
		end
	end
	table.sort(names)
	return names
end

local function discover()
	local w = getFileWriter(API, true, false)
	local function dump(label, make)
		local ok, obj = pcall(make)
		if ok and obj ~= nil then w:write(label .. ": " .. table.concat(namesOf(obj), " ") .. "\n")
		else w:write(label .. ": unavailable " .. tostring(obj) .. "\n") end
	end
	local function playerSquare()
		local p = getPlayer()
		return getCell():getGridSquare(p:getX(), p:getY(), p:getZ())
	end
	dump("Core", getCore)
	dump("IsoPlayer", getPlayer)
	dump("ClimateManager", getClimateManager)
	dump("GameTime", getGameTime)
	dump("IsoCell", getCell)
	dump("IsoUtils", function() return IsoUtils end)
	dump("IsoCamera", function() return IsoCamera end)
	dump("UIManager", function() return UIManager end)
	dump("ClimateManager(class)", function() return ClimateManager end)
	dump("IsoGridSquare", playerSquare)
	dump("IsoWorld", getWorld)
	dump("Renderer", getRenderer)
	dump("SpriteRenderer", function() return SpriteRenderer end)
	local ok, zoom = pcall(function() return getCore():getZoom(0) end)
	w:write("zoom now: " .. tostring(zoom) .. "\n")
	w:close()
	say("api names written")
end

local function squareObjects(sq)
	local list = {}
	local objs = sq:getObjects()
	for i = 0, objs:size() - 1 do
		local o = objs:get(i)
		local sprite = nil
		pcall(function() sprite = o:getSprite():getName() end)
		if not sprite then pcall(function() sprite = o:getSpriteName() end) end
		if not sprite then pcall(function() sprite = o:getTextureName() end) end
		list[#list + 1] = sprite or tostring(o:getObjectName())
	end
	return list
end

local function scout(sc)
	for dx = -sc.radius, sc.radius do
		for dy = -sc.radius, sc.radius do
			local sq = getCell():getGridSquare(sc.x + dx, sc.y + dy, sc.z)
			if sq then
				local info = { kind = "scout", x = sc.x + dx, y = sc.y + dy, z = sc.z, objs = squareObjects(sq),
					outside = sq:isOutside(), room = sq:getRoom() ~= nil }
				local ok, name = pcall(function() return sq:getRoom():getName() end)
				if ok then info.roomName = name end
				emit(info)
			end
		end
	end
end

-- ---------------------------------------------------------------- scene control
local function setState(s)
	say("state " .. state .. " -> " .. s)
	state, stateFrame = s, frame
end

local function teleport(p, x, y, z)
	local cx, cy = x + (scene and scene.ox or 0.5), y + (scene and scene.oy or 0.5)
	pcall(function() p:setX(cx) p:setY(cy) p:setZ(z) end)
	pcall(function() p:setLx(cx) p:setLy(cy) p:setLz(z) end)
	pcall(function() p:setLastX(cx) p:setLastY(cy) p:setLastZ(z) end)
end

local function freezePlayer(p)
	pcall(function() p:setDir(IsoDirections[scene.facing]) end)
	pcall(function() getCore():setShowYourUsername(false) end)
	pcall(function() p:setGodMod(true) end)
	pcall(function() p:setNoClip(true) end)
	if scene.player == "hidden" then
		pcall(function() p:setGhostMode(true) end)
		pcall(function() p:setInvisible(true) end)
		pcall(function() p:setAlphaAndTarget(0.0) end)
		pcall(function() p:setAlphaAndTarget(0, 0.0) end)
		pcall(function() p:setShowTag(false) p:setShowAdminTag(false) end)
	else
		pcall(function() p:setGhostMode(false) end)
		pcall(function() p:setInvisible(false) end)
		pcall(function() p:setAlphaAndTarget(1.0) end)
		pcall(function() p:setAlphaAndTarget(0, 1.0) end)
	end
	pcall(function() p:setX(scene.x + scene.ox) p:setY(scene.y + scene.oy) end)
end

local function applyClock()
	pcall(function() getGameTime():setTimeOfDay(scene.hour) end)
end

local CLEAR_FLOATS = { "FLOAT_CLOUD_INTENSITY", "FLOAT_FOG_INTENSITY", "FLOAT_PRECIPITATION_INTENSITY", "FLOAT_WIND_INTENSITY" }
local function applyWeather()
	local cm = getClimateManager()
	for _, d in ipairs(scene.clim) do
		pcall(function()
			local c = cm:getClimateFloat(ClimateManager[d.name])
			c:setEnableOverride(true)
			c:setOverride(d.value, 1)
		end)
	end
	if scene.weather ~= "clear" then return end
	for _, name in ipairs(CLEAR_FLOATS) do
		pcall(function()
			local c = cm:getClimateFloat(ClimateManager[name])
			c:setEnableOverride(true)
			c:setOverride(0, 1)
		end)
	end
end

local function applyUi()
	if scene.ui then return end
	local ok, ui = pcall(UIManager.getUI)
	if ok and ui then
		for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end
	end
	pcall(function() UIManager.setVisibleAllUI(false) end)
end

local function currentZoom() return getCore():getZoom(0) end

-- The zoom moves toward its target a little every frame; one list step is asked for only when it has come to rest, so it
-- cannot run past the wanted level.
local lastZoomSeen, lastScrollFrame = nil, -100
local ZOOM_SCROLL_COOLDOWN_FRAMES = 15
local function applyZoom()
	local want = scene.zoom
	if want == nil or frame - lastScrollFrame < ZOOM_SCROLL_COOLDOWN_FRAMES then return end
	local now = currentZoom()
	local moving = lastZoomSeen ~= nil and math.abs(now - lastZoomSeen) > 0.0001
	lastZoomSeen = now
	if moving or math.abs(now - want) < 0.001 then return end
	lastScrollFrame = frame
	pcall(function() getCore():doZoomScroll(0, now > want and -1 or 1) end)
end

-- Tiles are drawn by this client only (nothing is sent to the server): walls, trees, furniture, any sprite by name.
local localTiles = {}
local phaseTilesPlaced = 0
local function addLocalTile(o)
	local sq = getCell():getGridSquare(o.x, o.y, o.z)
	if not sq then return false end
	local obj = IsoObject.new(sq, o.arg)
	sq:AddTileObject(obj)
	localTiles[#localTiles + 1] = { sq = sq, obj = obj }
	return true
end

local function placeLocalTiles()
	for _, o in ipairs(scene.objs) do
		if o.kind == "tile" then addLocalTile(o) end
	end
end

-- Tiles of phase `index` (those of the phase before are removed first). Returns how many were placed.
local function placePhaseTiles(index)
	local keep = {}
	for _, t in ipairs(localTiles) do
		if t.phase then pcall(function() t.sq:RemoveTileObject(t.obj) end) else keep[#keep + 1] = t end
	end
	localTiles = keep
	phaseTilesPlaced = 0
	local ph = scene.phases[index]
	if not ph then return 0 end
	scene.zoom = ph.zoom or scene.baseZoom
	scene.ox = ph.ox or scene.baseOx
	scene.oy = ph.oy or scene.baseOy
	scene.player = ph.player or scene.basePlayer
	for _, o in ipairs(ph.tiles) do
		if addLocalTile(o) then
			localTiles[#localTiles].phase = true
			phaseTilesPlaced = phaseTilesPlaced + 1
		end
	end
	return phaseTilesPlaced
end

local function removeLocalTiles()
	for _, t in ipairs(localTiles) do pcall(function() t.sq:RemoveTileObject(t.obj) end) end
	localTiles = {}
end

local function sendScene()
	local parts = {}
	for _, o in ipairs(scene.objs) do parts[#parts + 1] = o.kind .. "|" .. o.x .. "|" .. o.y .. "|" .. o.z .. "|" .. o.arg end
	sendClientCommand(getPlayer(), MODULE, "scene", { name = scene.name, hour = tostring(scene.hour), weather = scene.weather,
		objs = table.concat(parts, ";") })
end

-- ---------------------------------------------------------------- projection dump
local function project(label, x, y, z)
	local ix, iy = IsoUtils.XToScreen(x, y, z, 0), IsoUtils.YToScreen(x, y, z, 0)
	local ok, ex, ey = pcall(function() return IsoUtils.XToScreenExact(x, y, z, 0), IsoUtils.YToScreenExact(x, y, z, 0) end)
	return { label, x, y, z, ix, iy, ok and ex or -1, ok and ey or -1 }
end

local function probePoints(p)
	local pts = {}
	local px, py = math.floor(p:getX()), math.floor(p:getY())
	for dx = -GRID_RADIUS, GRID_RADIUS do
		for dy = -GRID_RADIUS, GRID_RADIUS do
			pts[#pts + 1] = project("grid:" .. dx .. "," .. dy, px + dx, py + dy, scene.z)
		end
	end
	for i, o in ipairs(scene.objs) do pts[#pts + 1] = project("obj" .. i .. ":" .. o.kind, o.x, o.y, o.z) end
	for _, pr in ipairs(scene.probes) do pts[#pts + 1] = project(pr.label, pr.x, pr.y, pr.z) end
	return pts
end

local function playerAlpha(p)
	local ok, v = pcall(function() return p:getAlpha() end)
	if not ok then ok, v = pcall(function() return p:getAlpha(0) end) end
	return ok and v or -1
end

local function climateValue(getter)
	local ok, v = pcall(function() return getClimateManager()[getter](getClimateManager()) end)
	return ok and v or -1
end

local function cameraInfo(p)
	local t = getGameTime()
	return { offX = getCameraOffX(), offY = getCameraOffY(), zoom = currentZoom(), screenW = getCore():getScreenWidth(),
		screenH = getCore():getScreenHeight(), left = getPlayerScreenLeft(0), top = getPlayerScreenTop(0),
		width = getPlayerScreenWidth(0), height = getPlayerScreenHeight(0), hour = t:getTimeOfDay(),
		px = p:getX(), py = p:getY(), pz = p:getZ(), playerAlpha = playerAlpha(p), daylight = climateValue("getDayLightStrength"),
		night = climateValue("getNightStrength"), globalLight = climateValue("getGlobalLightIntensity"),
		fog = climateValue("getFogIntensity"), cloud = climateValue("getCloudIntensity"),
		precipitation = climateValue("getPrecipitationIntensity"), wind = climateValue("getWindIntensity") }
end

local function zombieNearObject(o)
	local zl = getCell():getZombieList()
	for i = 0, zl:size() - 1 do
		local z = zl:get(i)
		if math.abs(z:getX() - o.x - 0.5) < ZOMBIE_MATCH_RADIUS and math.abs(z:getY() - o.y - 0.5) < ZOMBIE_MATCH_RADIUS then return true end
	end
	return false
end

local function objectPresent(o)
	local sq = getCell():getGridSquare(o.x, o.y, o.z)
	if not sq then return false end
	if o.kind == "item" then return sq:getWorldObjects():size() > 0 end
	if o.kind == "zombie" then return zombieNearObject(o) end
	if o.kind == "tile" then
		for _, t in ipairs(localTiles) do
			if t.sq == sq and sq:getObjects():contains(t.obj) then return true end
		end
	end
	return false
end

local function objectsPresent()
	local found, detail = 0, {}
	for i, o in ipairs(scene.objs) do
		local present = objectPresent(o)
		if present then found = found + 1 end
		detail[i] = present
	end
	return found, detail
end

-- Zombies the game made on its own (the server removes most; the client list can still hold one) are removed from the
-- client's world too, so the screenshot shows only the scene's zombies. The count is reported.
local strayZombiesRemoved = 0
local function purgeStrayZombies()
	local zl = getCell():getZombieList()
	local strays = {}
	for i = 0, zl:size() - 1 do
		local z = zl:get(i)
		local ours = false
		for _, o in ipairs(scene.objs) do
			if o.kind == "zombie" and math.abs(z:getX() - o.x - 0.5) < ZOMBIE_MATCH_RADIUS and math.abs(z:getY() - o.y - 0.5) < ZOMBIE_MATCH_RADIUS then ours = true end
		end
		if not ours then strays[#strays + 1] = z end
	end
	for _, z in ipairs(strays) do
		pcall(function() z:removeFromWorld() z:removeFromSquare() end)
		strayZombiesRemoved = strayZombiesRemoved + 1
	end
end

local function emitFrame(p)
	local found, detail = objectsPresent()
	emit({ kind = "frame", scene = scene.name, phase = phaseIndex, cam = cameraInfo(p), pts = probePoints(p), objs_found = found,
		objs_present = detail, zombies = getCell():getZombieList():size(), strays_removed = strayZombiesRemoved, hold = holdFrames })
end

-- ---------------------------------------------------------------- visibility dump
-- One line per phase: every square within the radius and the levels asked for (flags: 1 exists, 2 can see, 4 could see,
-- 8 seen, 16 outside, 32 has a room), its light colour for player 0, its objects with their current alpha and target alpha.
local function colorOf(sq)
	local ok, c = pcall(function() return sq:getLightInfo(0) end)
	if ok and c then return { c:getR(), c:getG(), c:getB() } end
	return { -1, -1, -1 }
end

local function objectsWithAlpha(sq)
	local list = {}
	local objs = sq:getObjects()
	for i = 0, objs:size() - 1 do
		local o = objs:get(i)
		local name = nil
		pcall(function() name = o:getSprite():getName() end)
		local a, t = -1, -1
		pcall(function() a = o:getAlpha(0) end)
		pcall(function() t = o:getTargetAlpha(0) end)
		list[#list + 1] = string.format("%s:%.3f:%.3f", tostring(name or o:getObjectName()), a, t)
	end
	return table.concat(list, "|")
end

local function bit(cond, v) return cond and v or 0 end

local function squareRow(x, y, z)
	local sq = getCell():getGridSquare(x, y, z)
	if not sq then return { x, y, z, 0, 0, 0, 0, "" } end
	local flags = 1
	flags = flags + bit(sq:isCanSee(0), 2) + bit(sq:isCouldSee(0), 4)
	local seen = false
	pcall(function() seen = sq:getSeen(0) end)
	flags = flags + bit(seen, 8) + bit(sq:isOutside(), 16) + bit(sq:getRoom() ~= nil, 32)
	local c = colorOf(sq)
	return { x, y, z, flags, c[1], c[2], c[3], objectsWithAlpha(sq) }
end

local function charactersRows()
	local rows = {}
	local function add(kind, c)
		local x, y, z = c:getX(), c:getY(), c:getZ()
		local a = -1
		pcall(function() a = c:getAlpha(0) end)
		rows[#rows + 1] = { kind, x, y, z, a, IsoUtils.XToScreenExact(x, y, z, 0), IsoUtils.YToScreenExact(x, y, z, 0) }
	end
	local zl = getCell():getZombieList()
	for i = 0, zl:size() - 1 do add("zombie", zl:get(i)) end
	add("player", getPlayer())
	return rows
end

local function emitVisibility(p)
	if not scene.vis then return end
	local px, py = math.floor(p:getX()), math.floor(p:getY())
	local r = scene.vis.radius
	local rows = {}
	for z = scene.vis.zmin, scene.vis.zmax do
		for dx = -r, r do
			for dy = -r, r do rows[#rows + 1] = squareRow(px + dx, py + dy, z) end
		end
	end
	emit({ kind = "vis", scene = scene.name, phase = phaseIndex, squares = rows, characters = charactersRows(),
		fields = { "x", "y", "z", "flags", "r", "g", "b", "objects" } })
end

local function applyDebugOptions()
	for _, d in ipairs(scene.dbg) do
		pcall(function() getDebugOptions():setBoolean(d.name, d.value) end)
	end
end

local function ackToken()
	if phaseIndex < #scene.phases then return scene.name .. "@" .. phaseIndex end
	return scene.name
end

local function acknowledged()
	local lines = readLines(ACK)
	if not lines then return false end
	local token = ackToken()
	for _, l in ipairs(lines) do if l == token then return true end end
	return false
end

-- ---------------------------------------------------------------- state machine
-- A scout visit lists the squares of a level without standing on it (an upper level may be empty air), so the player waits on the ground.
local function standingLevel() return cfg.mode == "scout" and 0 or scene.z end

local function nextScene()
	sceneIndex = sceneIndex + 1
	scene = cfg.scenes[sceneIndex]
	if not scene then
		emit({ kind = "end", scenes = #cfg.scenes })
		setState("done")
		return
	end
	serverReady = nil
	strayZombiesRemoved = 0
	phaseIndex = 1
	if #scene.phases == 0 then scene.phases[1] = { name = "", tiles = {} } end
	local p = getPlayer()
	teleport(p, scene.x, scene.y, standingLevel())
	emit({ kind = "scene_start", scene = scene.name })
	setState("wait_square")
end

local function onWaitSquare(p)
	teleport(p, scene.x, scene.y, standingLevel())
	if getCell():getGridSquare(scene.x, scene.y, standingLevel()) and frame - stateFrame > 60 then
		sendScene()
		setState("wait_server")
	elseif frame - stateFrame > WAIT_SQUARE_FRAMES then
		emit({ kind = "error", scene = scene.name, msg = "square never loaded" })
		setState("done")
	end
end

local function onWaitServer(p)
	teleport(p, scene.x, scene.y, standingLevel())
	applyClock()
	if serverReady then
		placeLocalTiles()
		applyUi()
		setState("settle")
	elseif frame - stateFrame > WAIT_SERVER_FRAMES then
		emit({ kind = "error", scene = scene.name, msg = "server never answered" })
		setState("done")
	end
end

local function onSettle(p)
	purgeStrayZombies()
	freezePlayer(p)
	applyClock()
	applyWeather()
	applyUi()
	applyDebugOptions()
	applyZoom()
	if cfg.mode == "scout" and frame - stateFrame >= scene.settle then
		scout(scene)
		setState("between")
	elseif frame - stateFrame >= scene.settle then
		holdFrames = 0
		placePhaseTiles(phaseIndex)
		setState("phase_settle")
	end
end

local function keepSceneStill(p)
	purgeStrayZombies()
	applyUi()
	freezePlayer(p)
	applyClock()
	applyWeather()
	applyDebugOptions()
end

-- After the phase's tiles are placed the world needs a few frames to draw them before the phase is announced.
local function onPhaseSettle(p)
	keepSceneStill(p)
	applyZoom()
	if frame - stateFrame >= PHASE_SETTLE_FRAMES then
		local ph = scene.phases[phaseIndex]
		emitVisibility(p)
		emit({ kind = "ready", scene = scene.name, server = serverReady, phase = phaseIndex, phase_name = ph.name,
			phase_count = #scene.phases, phase_tiles = phaseTilesPlaced })
		holdFrames = 0
		setState("hold")
	end
end

local function onHold(p)
	keepSceneStill(p)
	holdFrames = holdFrames + 1
	emitFrame(p)
	if holdFrames % ACK_POLL_FRAMES == 0 and acknowledged() then
		if phaseIndex < #scene.phases then
			phaseIndex = phaseIndex + 1
			placePhaseTiles(phaseIndex)
			setState("phase_settle")
			return
		end
		sendClientCommand(p, MODULE, "cleanup", {})
		removeLocalTiles()
		emit({ kind = "scene_done", scene = scene.name, frames = holdFrames })
		setState("between")
	elseif holdFrames > scene.hold then
		emit({ kind = "error", scene = scene.name, msg = "no acknowledgement" })
		setState("done")
	end
end

local function onBoot()
	if not inGame or frame - gameStartFrame < 240 or not getPlayer() then return end
	if not readConfig() then say("no scene file") setState("done") return end
	emit({ kind = "world", player = { getPlayer():getX(), getPlayer():getY(), getPlayer():getZ() } })
	if cfg.discover then discover() end
	if #cfg.scenes > 0 then nextScene() else emit({ kind = "end", scenes = 0 }) setState("done") end
end

local HANDLERS = { boot = onBoot, wait_square = onWaitSquare, wait_server = onWaitServer, settle = onSettle,
	phase_settle = onPhaseSettle, hold = onHold }

-- Joining a server reloads the client's Lua with the server's mod list, so pzr_autojoin is gone after the connect and this
-- mod (which the server lists) presses Next on the screens that follow: spawn location, occupation, appearance.
local SCREEN_PRESS_FIRST, SCREEN_PRESS_REPEAT = 60, 300
local screenSeen = {}
local function creationScreens()
	local main = MainScreen and MainScreen.instance
	return {
		spawn = MapSpawnSelect and MapSpawnSelect.instance,
		occupation = main and main.charCreationProfession,
		appearance = main and main.charCreationMain,
	}
end

local function advanceScreen(name, screen)
	if not (screen and screen.getIsVisible and screen:getIsVisible()) then screenSeen[name] = nil return end
	screenSeen[name] = screenSeen[name] or frame
	if (frame - screenSeen[name]) % SCREEN_PRESS_REPEAT == SCREEN_PRESS_FIRST then
		say(name .. " screen: pressing NEXT")
		screen:onOptionMouseDown({ internal = "NEXT" })
	end
end

local function advanceCreationScreens()
	if inGame then return end
	for name, screen in pairs(creationScreens()) do advanceScreen(name, screen) end
end

local HEARTBEAT_FRAMES = 300
-- With the game started with -debug an error caught by pcall opens the Lua debugger and stops the game. The scenes call many
-- functions that may not exist on every object (inside pcall), so the debugger is told not to open on errors.
local function dontOpenDebuggerOnError()
	pcall(function() UIManager.setShowLuaDebuggerOnError(false) end)
end

local function onRender()
	dontOpenDebuggerOnError()
	frame = frame + 1
	if frame % HEARTBEAT_FRAMES == 0 then say("heartbeat state=" .. state .. " inGame=" .. tostring(inGame)) end
	advanceCreationScreens()
	if state == "between" then
		if frame - stateFrame > STEP_PAUSE_FRAMES then nextScene() end
		return
	end
	local handler = HANDLERS[state]
	if not handler then return end
	local ok, err = pcall(handler, getPlayer())
	if not ok then
		say("error in " .. state .. ": " .. tostring(err))
		emit({ kind = "error", scene = scene and scene.name or "", msg = state .. ": " .. tostring(err) })
		setState("done")
	end
end

local function onServerCommand(module, command, args)
	if module ~= MODULE then return end
	if command == "scene_ready" and scene and args.name == scene.name then serverReady = args end
end

dontOpenDebuggerOnError()
Events.OnRenderTick.Add(onRender)
Events.OnServerCommand.Add(onServerCommand)
Events.OnGameStart.Add(function() inGame = true gameStartFrame = frame say("OnGameStart") end)
say("loaded")
