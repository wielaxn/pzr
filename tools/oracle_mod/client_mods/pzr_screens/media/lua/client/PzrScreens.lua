-- pzr_screens, client half: drives the scenes of the screenshot oracle (tools/oracle/screens.py).
-- Input:  <cachedir>/Lua/pzr_screens_scenes.txt, "|"-separated lines:
--   mode|run|scout                     run = hold each scene for screenshots; scout = list the tiles around each scene
--   discover|1                         also write the API names the mod can see (pzr_screens_api.txt)
--   scene|name|x|y|z|zoom|hour|ui|weather|player|settle|hold|facing
--   obj|kind|x|y|z|arg                 belongs to the last scene (kinds: zombie, item, tile)
--   probe|label|x|y|z                  extra square whose screen position is dumped, last scene
--   opt|ox|0.5, opt|oy|0.5             player position inside the scene square (default 0.5, 0.5)
--   opt|look|frames                    while the scene settles the (hidden) player turns to face N, E, S, W for this many frames each (70 or more,
--                                      the settle must be longer than four times this), so every square around it has been in the view cone
--                                      (a fresh world otherwise shows black squares behind the player, also with the lighting off)
--   opt|warm|zoom|maxFrames|loopRadius|plateauFrames
--                                      warm-up before the scene settles: the hidden player dwells at the scene position (zoomed out to `zoom`, turning
--                                      through N, E, S, W every `look` frames, optionally walking a circle of loopRadius squares) until every existing
--                                      square of the window has been seen (the game's seen flag, readable per square), the count of unseen squares has not
--                                      fallen for plateauFrames, or maxFrames passed; one `warm` line records the dwell (see tools/oracle/README.md)
--   opt|seasons|year                   once per scene: the erosion season of every day of that year (a clone of the game's season object is set to each day):
--                                      [month 0-11, day 1-31, season id, day inside the season, season length]
--   opt|objinfo|1                      with vis: every object also lists, after a "#", its render height offset (ry), overlay sprite (ov), attached
--                                      sprites (at), the surface and item height of its sprite properties (sf, ih) and, for a floor item, its item type
--                                      and its position in the square (it, wx, wy, wz)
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
local WARM_CHECK_FRAMES = 20          -- how often the warm-up counts unseen squares
local WARM_LOOP_PERIOD_FRAMES = 360   -- one lap of the optional walk around the scene position
local WARM_LOOK_FRAMES = 70           -- frames per facing while warming, when the scene gives no look_around
local WARM_WINDOW_MARGIN_TILES = 1
-- opt wiggle: the cut-away walls of the stock client are worked out when the player's square changes, from what the player could see
-- then; a player who stayed on one square while the view filled in holds stale cut-aways. During the settle the player steps one
-- square aside for a while and back so the cut-aways are worked out again with the view complete.
local WIGGLE_START_FRAMES = 120
local WIGGLE_FRAMES = 60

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
			elseif f[2] == "seasons" then last.seasonYear = tonumber(f[3])
			elseif f[2] == "look" then last.lookFrames = tonumber(f[3])
			elseif f[2] == "warm" then last.warm = { zoom = tonumber(f[3]), maxFrames = tonumber(f[4]) or 3600, loop = tonumber(f[5]) or 0,
				plateau = tonumber(f[6]) or 600 }
			elseif f[2] == "objinfo" then last.objinfo = (f[3] == "1")
			elseif f[2] == "wiggle" then last.wiggle = { dx = tonumber(f[3]) or -1, dy = tonumber(f[4]) or 0 }
			elseif f[2] == "vis" then last.vis = { radius = tonumber(f[3]), zmin = tonumber(f[4]), zmax = tonumber(f[5]) }
			elseif f[2] == "dbg" then last.dbg[#last.dbg + 1] = { name = f[3], value = f[4] == "1" }
			elseif f[2] == "clim" then last.clim[#last.clim + 1] = { name = f[3], value = tonumber(f[4]) }
			end
		elseif f[1] == "phase" and last then last.phases[#last.phases + 1] = { name = f[2], zoom = tonumber(f[3]), ox = tonumber(f[4]), oy = tonumber(f[5]),
			player = (f[6] ~= "" and f[6]) or nil, px = tonumber(f[7]), py = tonumber(f[8]), watch = {}, tiles = {} }
		elseif f[1] == "pwatch" and last and #last.phases > 0 then
			local ph = last.phases[#last.phases]
			ph.watch[#ph.watch + 1] = { x = tonumber(f[2]), y = tonumber(f[3]), z = tonumber(f[4]) }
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

local LOOK_ORDER = { "N", "E", "S", "W" }
-- While the scene settles the player may turn through all four directions (opt look), then it faces the scene's own facing.
local function currentFacing()
	if state == "warm" then
		local step = math.floor((frame - stateFrame) / (scene.lookFrames or WARM_LOOK_FRAMES))
		return LOOK_ORDER[step % #LOOK_ORDER + 1]
	end
	local frames = scene.lookFrames
	if frames and state == "settle" then
		local step = math.floor((frame - stateFrame) / frames)
		if step < #LOOK_ORDER then return LOOK_ORDER[step + 1] end
	end
	return scene.facing
end

-- While warming, the player may walk a circle around the scene position (opt warm, loopRadius).
local function warmLoopOffset()
	local w = scene.warm
	if state ~= "warm" or not w or w.loop <= 0 then return 0, 0 end
	local angle = 2 * math.pi * ((frame - stateFrame) % WARM_LOOP_PERIOD_FRAMES) / WARM_LOOP_PERIOD_FRAMES
	return w.loop * math.cos(angle), w.loop * math.sin(angle)
end

local function freezePlayer(p)
	pcall(function() p:setDir(IsoDirections[currentFacing()]) end)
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
	local dx, dy = warmLoopOffset()
	if scene.wiggle and state == "settle" then
		local t = frame - stateFrame
		if t >= WIGGLE_START_FRAMES and t < WIGGLE_START_FRAMES + WIGGLE_FRAMES then dx, dy = scene.wiggle.dx, scene.wiggle.dy end
	end
	pcall(function() p:setX((scene.curX or scene.x) + scene.ox + dx) p:setY((scene.curY or scene.y) + scene.oy + dy) end)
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
local function applyZoom(target)
	local want = target or scene.zoom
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
	scene.curX, scene.curY = ph.px, ph.py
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

-- The game's erosion clock and season (Lua-visible: getErosion(), its getSeasons()): ticks since the world started, season
-- id (1 spring, 2 early summer, 3 late summer, 4 autumn, 5 winter), the day inside the season and the season's length.
local function erosionInfo()
	local info = {}
	local ok, er = pcall(getErosion)
	if not ok or not er then return info end
	local function get(name, fn) local o, v = pcall(fn) if o and v ~= nil then info[name] = v end end
	get("eTicks", function() return er:getEtick() end)
	local ok2, se = pcall(function() return er:getSeasons() end)
	if ok2 and se then
		get("season", function() return se:getSeason() end)
		get("seasonDay", function() return se:getSeasonDay() end)
		get("seasonDays", function() return se:getSeasonDays() end)
		get("seasonStrength", function() return se:getSeasonStrength() end)
		get("dayMeanTemperature", function() return se:getDayMeanTemperature() end)
	end
	local t = getGameTime()
	info.year, info.month, info.day = t:getYear(), t:getMonth(), t:getDay()
	return info
end

local function cameraInfo(p)
	local t = getGameTime()
	return { offX = getCameraOffX(), offY = getCameraOffY(), zoom = currentZoom(), screenW = getCore():getScreenWidth(),
		screenH = getCore():getScreenHeight(), left = getPlayerScreenLeft(0), top = getPlayerScreenTop(0),
		width = getPlayerScreenWidth(0), height = getPlayerScreenHeight(0), hour = t:getTimeOfDay(),
		erosion = erosionInfo(), px = p:getX(), py = p:getY(), pz = p:getZ(), playerAlpha = playerAlpha(p), daylight = climateValue("getDayLightStrength"),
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

local function objectExtras(o)
	local parts = {}
	local function add(key, fn)
		local ok, v = pcall(fn)
		if ok and v ~= nil and tostring(v) ~= "" then parts[#parts + 1] = key .. "=" .. tostring(v) end
	end
	add("ry", function() local v = o:getRenderYOffset(); if v ~= 0 then return v end end)
	add("ov", function() local sp = o:getOverlaySprite(); if sp then return sp:getName() end end)
	add("at", function()
		local list = o:getAttachedAnimSprite()
		if not list or list:size() == 0 then return nil end
		local names = {}
		for i = 0, list:size() - 1 do names[#names + 1] = list:get(i):getName() end
		return table.concat(names, ",")
	end)
	add("sf", function() local v = o:getSprite():getProperties():getSurface(); if v ~= 0 then return v end end)
	add("ih", function() local v = o:getSprite():getProperties():getItemHeight(); if v ~= 0 then return v end end)
	add("it", function() return o:getItem():getFullType() end)
	add("wx", function() return string.format("%.3f", o:getWorldPosX() - o:getSquare():getX()) end)
	add("wy", function() return string.format("%.3f", o:getWorldPosY() - o:getSquare():getY()) end)
	add("wz", function() return string.format("%.3f", o:getWorldPosZ() - o:getSquare():getZ()) end)
	return table.concat(parts, ";")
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
		local extra = scene and scene.objinfo and objectExtras(o) or ""
		list[#list + 1] = string.format("%s:%.3f:%.3f", tostring(name or o:getObjectName()), a, t) .. (extra ~= "" and ("#" .. extra) or "")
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

local DAYS_IN_MONTH = { 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 }
local function emitSeasonTable()
	if not scene.seasonYear or scene.seasonTableDone then return end
	scene.seasonTableDone = true
	local ok, err = pcall(function()
		local clone = getErosion():getSeasons():clone()
		local rows = {}
		for m = 1, 12 do
			for d = 1, DAYS_IN_MONTH[m] do
				clone:setDay(d, m - 1, scene.seasonYear)
				rows[#rows + 1] = { m - 1, d, clone:getSeason(), clone:getSeasonDay(), clone:getSeasonDays() }
			end
		end
		emit({ kind = "seasons", scene = scene.name, year = scene.seasonYear, days = rows })
		-- the live season object (its start-of-world parameters may differ from a clone's); the day is put back afterwards
		local live, liveRows = getErosion():getSeasons(), {}
		for m = 1, 12 do
			for d = 1, DAYS_IN_MONTH[m] do
				live:setDay(d, m - 1, scene.seasonYear)
				liveRows[#liveRows + 1] = { m - 1, d, live:getSeason(), live:getSeasonDay(), live:getSeasonDays() }
			end
		end
		local t = getGameTime()
		live:setDay(t:getDay(), t:getMonth(), t:getYear())
		emit({ kind = "seasons_live", scene = scene.name, year = scene.seasonYear, days = liveRows })
	end)
	if not ok then emit({ kind = "seasons_error", scene = scene.name, msg = tostring(err) }) end
end

-- Every light switch object (lamps, ceiling lights, street lights) within the radius on the levels asked for: whether it is switched
-- on and whether the game draws its "_on" overlay sprite (needs power around it; street lights only at night).
local function lightSwitchRows(px, py, r)
	local rows = {}
	for z = scene.vis.zmin, scene.vis.zmax do
		for dx = -r, r do
			for dy = -r, r do
				local sq = getCell():getGridSquare(px + dx, py + dy, z)
				if sq then
					local objs = sq:getObjects()
					for i = 0, objs:size() - 1 do
						local o = objs:get(i)
						local ok, is = pcall(instanceof, o, "IsoLightSwitch")
						if ok and is then
							local sprite, act, shows = nil, nil, nil
							pcall(function() sprite = o:getSprite():getName() end)
							pcall(function() act = o:isActivated() end)
							pcall(function() shows = o:shouldShowOnOverlay() end)
							rows[#rows + 1] = { px + dx, py + dy, z, sprite or "", act and 1 or 0, shows and 1 or 0 }
						end
					end
				end
			end
		end
	end
	return rows
end

-- Per square: the cut-away flags the game holds for the player (1 north wall cut, 2 west wall cut; spec/render/cutaway.md), the room id (-1 none),
-- the building definition's origin (bx, by; -1 none) and the sprite flags cutN / cutW of its objects (bits 1 and 2 of cutprops).
local function squareCutRow(x, y, z)
	local sq = getCell():getGridSquare(x, y, z)
	if not sq then return nil end
	local cut, room, bx, by, bw, bh, cp = 0, -1, -1, -1, 0, 0, 0
	pcall(function() cut = sq:getPlayerCutawayFlag(0, 0) end)
	pcall(function() room = sq:getRoomID() end)
	-- the room id is a 64 bit number that a Lua number cannot hold exactly (neighbouring rooms collide), so the room is named by its rectangle
	pcall(function()
		local def = sq:getRoom():getRoomDef()
		room = string.format("%d,%d,%d,%d,%d,%s", def:getX(), def:getY(), def:getW(), def:getH(), def:getZ(), tostring(def:getName()))
	end)
	pcall(function()
		local b = sq:getBuilding()
		if b then bx, by, bw, bh = b:getDef():getX(), b:getDef():getY(), b:getDef():getW(), b:getDef():getH() end
	end)
	local objs = sq:getObjects()
	for i = 0, objs:size() - 1 do
		pcall(function()
			local pr = objs:get(i):getSprite():getProperties()
			if pr:Is(IsoFlagType.cutN) and cp % 2 == 0 then cp = cp + 1 end
			if pr:Is(IsoFlagType.cutW) and cp < 2 then cp = cp + 2 end
		end)
	end
	if cut == 0 and room == -1 and cp == 0 then return nil end
	return { x, y, z, cut, room, bx, by, bw, bh, cp }
end

local function cutRows(px, py, r)
	local rows = {}
	for z = scene.vis.zmin, scene.vis.zmax do
		for dx = -r, r do
			for dy = -r, r do
				local row = squareCutRow(px + dx, py + dy, z)
				if row then rows[#rows + 1] = row end
			end
		end
	end
	return rows
end

local function emitVisibility(p)
	emitSeasonTable()
	if not scene.vis then return end
	local px, py = math.floor(p:getX()), math.floor(p:getY())
	local r = scene.vis.radius
	local rows = {}
	for z = scene.vis.zmin, scene.vis.zmax do
		for dx = -r, r do
			for dy = -r, r do rows[#rows + 1] = squareRow(px + dx, py + dy, z) end
		end
	end
	local pdir = ""
	pcall(function() pdir = tostring(p:getDir()) end)
	emit({ kind = "vis", scene = scene.name, phase = phaseIndex, squares = rows, characters = charactersRows(),
		cuts = cutRows(px, py, r), cut_fields = { "x", "y", "z", "cutflag", "room_id", "building_x", "building_y", "building_w", "building_h", "cutprops" },
		player_dir = pdir,
		lights = lightSwitchRows(px, py, r),
		fields = { "x", "y", "z", "flags", "r", "g", "b", "objects" },
		light_fields = { "x", "y", "z", "sprite", "activated", "shows_on_overlay" } })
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

-- ---------------------------------------------------------------- warm-up (opt warm)
-- A fresh world draws the squares the player has not had in view black, also with the lighting off, and the game's per-square flags
-- (seen, darkness) do not tell which ones: they read the same in a frame that is black and in one that is not. What changes the
-- frame is a dwell with the camera zoomed out (the zoom list's 1.5 and above): the squares of the whole window light up and stay lit
-- when the zoom comes back. So the warm-up measures the frame itself: every WARM_PROBE_FRAMES frames it asks the driver for the share
-- of black pixels of the game's frame (a "warm_probe" line; the driver answers "warm|scene|n|share" in the ack file) and stops when the
-- share is at most WARM_BLACK_DONE, has not fallen by WARM_MIN_GAIN for `plateau` frames, or maxFrames passed. The hidden player turns
-- through N, E, S, W while it waits (and walks a circle of `loop` squares when the scene asks for it).
local WARM_PROBE_FRAMES = 60
local WARM_BLACK_DONE = 0.005
local WARM_MIN_GAIN = 0.002
local WARM_ANSWER_TIMEOUT_FRAMES = 600

local function windowZoom()
	local z = scene.baseZoom or 1.0
	for _, ph in ipairs(scene.phases) do if ph.zoom and ph.zoom > z then z = ph.zoom end end
	return z
end

local function warmAnswer(n)
	local lines = readLines(ACK)
	if not lines then return nil end
	local prefix = "warm|" .. scene.name .. "|" .. n .. "|"
	for _, l in ipairs(lines) do
		if l:sub(1, #prefix) == prefix then return tonumber(l:sub(#prefix + 1)) end
	end
	return nil
end

local warmN, warmAsked, warmBest, warmBestFrame, warmFirst, warmZoomAt = 0, nil, 1, 0, nil, nil
local function startWarm()
	warmN, warmAsked, warmBest, warmFirst, warmZoomAt = 0, nil, 1, nil, nil
	warmBestFrame = frame
	emit({ kind = "warm_start", scene = scene.name, window_zoom = windowZoom(), warm_zoom = scene.warm.zoom, loop = scene.warm.loop })
	setState("warm")
end

local function finishWarm(reason, share)
	emit({ kind = "warm", scene = scene.name, reason = reason, frames = frame - stateFrame, frames_at_zoom = warmZoomAt and (frame - warmZoomAt) or -1,
		window_zoom = windowZoom(), black_first = warmFirst, black_end = share, probes = warmN, loop = scene.warm.loop })
	setState("settle")
end

local function noteShare(share)
	warmAsked = nil
	warmFirst = warmFirst or share
	if share < warmBest - WARM_MIN_GAIN then warmBest, warmBestFrame = share, frame end
	emit({ kind = "warm_share", scene = scene.name, n = warmN, elapsed = frame - stateFrame, share = share, zoom = currentZoom() })
end

local function onWarm(p)
	purgeStrayZombies()
	freezePlayer(p)
	applyClock()
	applyWeather()
	applyUi()
	applyDebugOptions()
	local target = scene.warm.zoom or scene.zoom
	applyZoom(target)
	if not warmZoomAt and math.abs(currentZoom() - target) < 0.001 then warmZoomAt = frame end
	local elapsed = frame - stateFrame
	if warmAsked then
		local share = warmAnswer(warmAsked.n)
		if share then noteShare(share)
		elseif frame - warmAsked.frame > WARM_ANSWER_TIMEOUT_FRAMES then finishWarm("no_answer", -1) return end
		if share and share <= WARM_BLACK_DONE and warmZoomAt then finishWarm("black_gone", share) return end
		if share and frame - warmBestFrame >= scene.warm.plateau and warmZoomAt then finishWarm("plateau", share) return end
	end
	if elapsed >= scene.warm.maxFrames then finishWarm("time_limit", warmFirst and warmBest or -1) return end
	if not warmAsked and elapsed % WARM_PROBE_FRAMES == 0 and warmZoomAt then
		warmN = warmN + 1
		warmAsked = { n = warmN, frame = frame }
		emit({ kind = "warm_probe", scene = scene.name, n = warmN })
	end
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


-- Texture lookup probe: for every name of <cachedir>/Lua/pzr_screens_textures.txt (one per line) call the game's texture lookup and write the
-- size, trimmed offsets, frame size and the place in the page (normalised start and end) of the answer (sidecar line kind "textures").
local texturesDone = false
local function numberOf(fn)
	local ok, v = pcall(fn)
	if ok and type(v) == "number" then return v end
	return nil
end
local function textureProbe()
	if texturesDone then return end
	texturesDone = true
	local names = readLines("pzr_screens_textures.txt")
	if not names then return end
	local rows, batch = {}, 0
	for _, name in ipairs(names) do
		if name ~= "" then
			local ok, t = pcall(getTexture, name)
			local row = { name = name }
			if ok and t then
				row.found = 1
				row.w = numberOf(function() return t:getWidth() end)
				row.h = numberOf(function() return t:getHeight() end)
				row.wo = numberOf(function() return t:getWidthOrig() end)
				row.ho = numberOf(function() return t:getHeightOrig() end)
				row.ox = numberOf(function() return t:getOffsetX() end)
				row.oy = numberOf(function() return t:getOffsetY() end)
				row.xs = numberOf(function() return t:getXStart() end)
				row.ys = numberOf(function() return t:getYStart() end)
				row.xe = numberOf(function() return t:getXEnd() end)
				row.ye = numberOf(function() return t:getYEnd() end)
				local nm = nil
				pcall(function() nm = t:getName() end)
				row.tname = nm and tostring(nm) or nil
				local pg = nil
				pcall(function() pg = t:getTextureId():getName() end)
				row.page = pg and tostring(pg) or nil
				row.pw = numberOf(function() return t:getTextureId():getWidth() end)
				row.ph = numberOf(function() return t:getTextureId():getHeight() end)
			else
				row.found = 0
			end
			rows[#rows + 1] = row
			if #rows >= 40 then emit({ kind = "textures", batch = batch, rows = rows }) rows = {} batch = batch + 1 end
		end
	end
	if #rows > 0 then emit({ kind = "textures", batch = batch, rows = rows }) end
	emit({ kind = "textures_done", names = #names })
end

local function onWaitServer(p)
	teleport(p, scene.x, scene.y, standingLevel())
	applyClock()
	if serverReady then
		textureProbe()
		placeLocalTiles()
		applyUi()
		if scene.warm then startWarm() else setState("settle") end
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
-- opt: a phase may name watched squares (pwatch lines); while the phase settles, every frame lists the alpha and target alpha of their objects
-- (fade speed measurements: the phase before puts the player elsewhere, so the targets change when the phase starts).
local function emitFadeFrame(ph)
	if #ph.watch == 0 then return end
	local rows = {}
	for _, w in ipairs(ph.watch) do
		local sq = getCell():getGridSquare(w.x, w.y, w.z)
		if sq then
			local objs = sq:getObjects()
			for i = 0, objs:size() - 1 do
				local o = objs:get(i)
				local name, a, t = "?", -1, -1
				pcall(function() name = o:getSprite():getName() end)
				pcall(function() a = o:getAlpha(0) end)
				pcall(function() t = o:getTargetAlpha(0) end)
				rows[#rows + 1] = { w.x, w.y, w.z, i, tostring(name), a, t }
			end
		end
	end
	emit({ kind = "fade", scene = scene.name, phase = phaseIndex, n = frame - stateFrame, frame = frame, objs = rows })
end

local function onPhaseSettle(p)
	keepSceneStill(p)
	applyZoom()
	emitFadeFrame(scene.phases[phaseIndex])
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
	phase_settle = onPhaseSettle, hold = onHold, warm = onWarm }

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
