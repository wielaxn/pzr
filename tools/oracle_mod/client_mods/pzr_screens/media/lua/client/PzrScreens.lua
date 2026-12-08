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
--   opt|dress|NAME|value              the description of the scene's character, set once before the scene settles through the Lua calls of the player and its HumanVisual
--                                      (NAME: female 0/1, hair STYLE, haircolor r,g,b (0 to 1), beard STYLE ("" for none), skin N (texture index), bodyhair 0/1)
--   opt|worn|ITEM_SPEC                 one garment of the starting worn list (the list is cleared first; repeat the line for each, in order), put on through setWornItem. An item spec is
--                                      TYPE or TYPE#r:g:b: the new item gets its first base texture and texture choice and the tint white or r, g, b (0 to 1), not the random ones of a new instance
--   opt|vis|radius|zmin|zmax           after each phase is ready, list every square within radius of the player, levels zmin..zmax
--                                      (can see, could see, seen, light colour, objects with alpha), and every character
--   opt|dbg|<debug option name>|0/1    set a debug option of the game (needs the client started with -debug)
--   opt|clock|free|sync                     the clock is set to the scene's hour once and then runs by itself (the server does not hold it either), so the
--                                      climate and the light follow the hour as in play; without it both clocks are held every frame
--   opt|psettle|N                      frames a phase settles before it is announced (default 120; the ground light follows a climate change after up to about 100 frames)
--   opt|trace|N                        every N frames while the scene settles or is held, one `trace` line: the camera numbers (hour and the climate values) and the
--                                      light colour and flags of the squares named by opt|tsq lines (a time series, for example over a whole game day)
--   opt|tbox|r|z                       also every square within r of the player on level z (the colour only, with its flags)
--   opt|tsq|x|y|z                      a square of the trace
--   opt|climcol|<COLOR_NAME>|off|...           (off gives the colour back to the game)
--   opt|climcol|<COLOR_NAME>|er|eg|eb|[ea|]ir|ig|ib[|ia]   override a climate colour (for example COLOR_GLOBAL_LIGHT): exterior and interior colour
--   opt|clim|<FLOAT_NAME>|off          (off gives the channel back to the game)
--   opt|clim|<FLOAT_NAME>|<value>      override a climate value of the game (for example FLOAT_NIGHT_STRENGTH) so a scene can be dark
--   phase|name|zoom|ox|oy|player       starts a phase of the last scene (each of zoom, ox, oy, player may be empty = the scene's own);
--                                      the scene is held once per phase
--   plamp|x|y|z|r|g|b|radius          a plain light source (colour 0..1, radius in squares) on the client during the last phase named
--   pact|kind|x|y|z|arg               an action at the start of the phase, undone at the start of the next one. kinds: switch (arg on/off: every light switch object on the
--                                      square is set), fire (a fire on the square), torch (arg on/off: a hand torch equipped and switched on), power (arg on/off: the
--                                      grid power flag of the world), light (arg "Item;hand;charge;state": a held light item, see actLightItem), door, curtain, window (arg open/closed: every such object on the square)
--             wear (arg ITEM_SPEC: a new item is put into the inventory and worn: setWornItem at its body location) and takeoff (arg ITEM_TYPE, full type or a body location
--                                      such as base:pants: the worn item is taken off: removeWornItem). These two stay in force in the phases after; the phase settles, then the model has been dressed again.
--             zread (the scene's zombie's item visuals and worn list are written to the output), zdress (arg a comma list of ITEM_SPEC: the zombie's worn list is cleared and set to it), attach
--                                      (arg "Slot=Type": an item attached at a slot of the player) and detach (the player's attached items cleared)
--   pclim|<FLOAT_NAME>|<value>        a climate value set for this phase and the ones after it (replaces the scene's own value of that channel)
--   pcolour|<COLOR_NAME>|er|eg|eb|ea|ir|ig|ib|ia   a climate colour set for this phase and the ones after it (replaces the scene's own override of that colour)
--   pbool|<BOOL_NAME>|0/1             a climate boolean (BOOL_IS_SNOW) set for this phase and the ones after it
--   psnow|<N>                         the snow cover target of the ground (0 to 100, the game's own scale; -1 gives it back): from this phase on the client forces the winter ground
--                                      and sets the target every frame (the climate's own update would overwrite it)
--   ppud|<FLOAT_NAME>|<value>         a puddle value (FLOAT_WETGROUND, FLOAT_PUDDLESSIZE, FLOAT_MUDDYPUDDLES, 0 to 1; `off` gives it back) set as an admin value for this phase and the ones after it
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
		dbg = {}, clim = {}, climcol = {}, phases = {}, stats = {}, traits = {}, dress = {}, worn = {} }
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
			elseif f[2] == "stat" then last.stats[#last.stats + 1] = { name = f[3], value = tonumber(f[4]) }
			elseif f[2] == "trait" then last.traits[#last.traits + 1] = f[3]
			elseif f[2] == "dress" then last.dress[f[3]] = f[4] or ""
			elseif f[2] == "worn" then last.worn[#last.worn + 1] = f[3]
			elseif f[2] == "srvsight" then last.srvsight = (f[3] == "1")
			elseif f[2] == "wiggle" then last.wiggle = { dx = tonumber(f[3]) or -1, dy = tonumber(f[4]) or 0 }
			elseif f[2] == "vis" then last.vis = { radius = tonumber(f[3]), zmin = tonumber(f[4]), zmax = tonumber(f[5]), verts = (f[6] == "1") }
			elseif f[2] == "dbg" then last.dbg[#last.dbg + 1] = { name = f[3], value = f[4] == "1" }
			elseif f[2] == "psettle" then last.psettle = tonumber(f[3])
			elseif f[2] == "trace" then last.trace = tonumber(f[3])
			elseif f[2] == "tbox" then last.tbox = { r = tonumber(f[3]), z = tonumber(f[4]) or 0 }
			elseif f[2] == "tsq" then last.tsq = last.tsq or {} last.tsq[#last.tsq + 1] = { x = tonumber(f[3]), y = tonumber(f[4]), z = tonumber(f[5]) }
			elseif f[2] == "clock" then last.clockFree = (f[3] == "free" or f[3] == "sync") last.clockSync = (f[3] == "sync")
			elseif f[2] == "climcol" then
				local nums = {}
				for i = 4, #f do nums[#nums + 1] = tonumber(f[i]) end
				local d = { name = f[3], off = (f[4] == "off") }
				if #nums >= 8 then
					d.ext = { nums[1], nums[2], nums[3], nums[4] } d.int = { nums[5], nums[6], nums[7], nums[8] }
				else
					d.ext = { nums[1], nums[2], nums[3], 1.0 } d.int = { nums[4], nums[5], nums[6], 1.0 }
				end
				last.climcol[#last.climcol + 1] = d
			elseif f[2] == "clim" then last.clim[#last.clim + 1] = { name = f[3], value = tonumber(f[4]) }
			end
		elseif f[1] == "phase" and last then last.phases[#last.phases + 1] = { name = f[2], zoom = tonumber(f[3]), ox = tonumber(f[4]), oy = tonumber(f[5]),
			player = (f[6] ~= "" and f[6]) or nil, px = tonumber(f[7]), py = tonumber(f[8]), watch = {}, tiles = {} }
		elseif f[1] == "pwatch" and last and #last.phases > 0 then
			local ph = last.phases[#last.phases]
			ph.watch[#ph.watch + 1] = { x = tonumber(f[2]), y = tonumber(f[3]), z = tonumber(f[4]) }
		elseif f[1] == "plamp" and last and #last.phases > 0 then
			local ph = last.phases[#last.phases]
			ph.lamps = ph.lamps or {}
			ph.lamps[#ph.lamps + 1] = { x = tonumber(f[2]), y = tonumber(f[3]), z = tonumber(f[4]), r = tonumber(f[5]), g = tonumber(f[6]), b = tonumber(f[7]), radius = tonumber(f[8]) }
		elseif f[1] == "pclim" and last and #last.phases > 0 then
			local ph = last.phases[#last.phases]
			ph.clim = ph.clim or {}
			ph.clim[#ph.clim + 1] = { name = f[2], value = tonumber(f[3]) }
		elseif f[1] == "pbool" and last and #last.phases > 0 then
			local ph = last.phases[#last.phases]
			ph.bools = ph.bools or {}
			ph.bools[#ph.bools + 1] = { name = f[2], value = (f[3] == "1") }
		elseif f[1] == "psnow" and last and #last.phases > 0 then
			last.phases[#last.phases].snow = tonumber(f[2])
		elseif f[1] == "ppud" and last and #last.phases > 0 then
			local ph = last.phases[#last.phases]
			ph.puddles = ph.puddles or {}
			ph.puddles[#ph.puddles + 1] = { name = f[2], off = (f[3] == "off"), value = tonumber(f[3]) }
		elseif f[1] == "pcolour" and last and #last.phases > 0 then
			local ph = last.phases[#last.phases]
			ph.climcol = ph.climcol or {}
			local nums = {}
			for i = 3, #f do nums[#nums + 1] = tonumber(f[i]) end
			ph.climcol[#ph.climcol + 1] = { name = f[2], off = false, ext = { nums[1], nums[2], nums[3], nums[4] or 1.0 }, int = { nums[5], nums[6], nums[7], nums[8] or 1.0 } }
		elseif f[1] == "pact" and last and #last.phases > 0 then
			local ph = last.phases[#last.phases]
			ph.acts = ph.acts or {}
			ph.acts[#ph.acts + 1] = { kind = f[2], x = tonumber(f[3]), y = tonumber(f[4]), z = tonumber(f[5]), arg = f[6] or "" }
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

-- Lua errors are logged by the game and counted in the red ERROR box of the screenshot even inside pcall, so every call below is guarded
-- against the absent value (a square outside a room has no room, an object may have no sprite) instead of being wrapped in pcall.
local function spriteNameOf(o)
	local sprite = o:getSprite()
	return sprite and sprite:getName() or nil
end

local function spritePropertiesOf(o)
	local sprite = o:getSprite()
	return sprite and sprite:getProperties() or nil
end

local function squareObjects(sq)
	local list = {}
	local objs = sq:getObjects()
	for i = 0, objs:size() - 1 do
		local o = objs:get(i)
		local sprite = spriteNameOf(o) or o:getSpriteName() or o:getTextureName()
		list[#list + 1] = sprite or tostring(o:getObjectName())
	end
	return list
end

local function scout(sc)
	for dx = -sc.radius, sc.radius do
		for dy = -sc.radius, sc.radius do
			local sq = getCell():getGridSquare(sc.x + dx, sc.y + dy, sc.z)
			if sq then
				local room = sq:getRoom()
				local info = { kind = "scout", x = sc.x + dx, y = sc.y + dy, z = sc.z, objs = squareObjects(sq),
					outside = sq:isOutside(), room = room ~= nil }
				if room then info.roomName = room:getName() end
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

-- opt stat|NAME|value and opt trait|NAME: the player's stats (a name of the game's stat list, for example FATIGUE, INTOXICATION, PANIC) are put to the
-- value every frame, and the traits (a name of the game's trait list, for example NIGHT_VISION, EAGLE_EYED) are added once. Names the game does not have are skipped.
local function applyPlayerState(p)
	local stats = p:getStats()
	if stats and CharacterStat then
		for _, st in ipairs(scene.stats) do
			local stat = CharacterStat[st.name]
			if stat then stats:set(stat, st.value) end
		end
	end
	local traits = p:getCharacterTraits()
	if traits and CharacterTrait then
		for _, name in ipairs(scene.traits) do
			local trait = CharacterTrait[name]
			if trait and not traits:get(trait) then traits:add(trait) end
		end
	end
end

local standingLevel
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
	applyPlayerState(p)
	local dx, dy = warmLoopOffset()
	if scene.wiggle and state == "settle" then
		local t = frame - stateFrame
		if t >= WIGGLE_START_FRAMES and t < WIGGLE_START_FRAMES + WIGGLE_FRAMES then dx, dy = scene.wiggle.dx, scene.wiggle.dy end
	end
	pcall(function() p:setX((scene.curX or scene.x) + scene.ox + dx) p:setY((scene.curY or scene.y) + scene.oy + dy) p:setZ(standingLevel()) end)
end

local function applyClock()
	if scene.clockFree then
		if scene.clockSet then return end
		scene.clockSet = true
	end
	pcall(function() getGameTime():setTimeOfDay(scene.hour) end)
end

local colourOverrideReported = false
weatherSnowTarget = nil          -- the snow cover target (0 to 100) a phase forces on the ground, nil when the game's own is in force
local function applySnow()
	if weatherSnowTarget == nil or weatherSnowTarget < 0 then return end
	pcall(function() getCore():setForceSnow(true) end)
	pcall(function() getCell():setSnowTarget(weatherSnowTarget) end)
end
Events.OnTick.Add(function() applySnow() end)     -- the climate's own update sets the target to its own value every update: set ours after it, every tick
local CLEAR_FLOATS = { "FLOAT_CLOUD_INTENSITY", "FLOAT_FOG_INTENSITY", "FLOAT_PRECIPITATION_INTENSITY", "FLOAT_WIND_INTENSITY" }
local function applyWeather()
	local cm = getClimateManager()
	applySnow()
	for _, d in ipairs(scene.clim) do
		pcall(function()
			local c = cm:getClimateFloat(ClimateManager[d.name])
			if d.value == nil then c:setEnableOverride(false) return end
			c:setEnableOverride(true)
			c:setOverride(d.value, 1)
		end)
	end
	for _, d in ipairs(scene.climcol) do
		local ok, err = pcall(function()
			local c = cm:getClimateColor(ClimateManager[d.name])
			if d.off then c:setEnableOverride(false) return end
			local info = ClimateColorInfo.new()
			info:setExterior(d.ext[1], d.ext[2], d.ext[3], d.ext[4])
			info:setInterior(d.int[1], d.int[2], d.int[3], d.int[4])
			c:setEnableOverride(true)
			c:setOverride(info, 1)
		end)
		if not ok and not colourOverrideReported then colourOverrideReported = true say("colour override failed: " .. tostring(err)) end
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
-- A tile argument is a sprite name, or "kind:sprite:edge:state" for a special object the game treats by class (kind door, curtain or window;
-- edge N or W, for a curtain also E or S as the sprite's side; state open or closed): "door:fixtures_doors_01_1:N:closed". The object is made
-- by the game's own constructor and added as a special object of this client's square; nothing is sent to the server.
local SPECIAL_CLASSES = { door = "IsoDoor", curtain = "IsoCurtain", window = "IsoWindow", tree = "IsoTree" }
local function parseSpecial(arg)
	local kind, sprite, edge, state = arg:match("^(%a+):([^:]+):(%a):(%a+)$")
	if kind and SPECIAL_CLASSES[kind] then return kind, sprite, edge, state end
	return nil
end

-- tree ("tree:e_redmapleJUMBOXXL_1_0:N:closed", edge and state unused): a real tree object of this client's square, so it fades near the player like a map tree.
local function makeTreeObject(sq, sprite)
	local class = _G[SPECIAL_CLASSES.tree]
	if not class then return nil end
	local ok, obj = pcall(function() return class.new(sq, sprite) end)
	if not ok or not obj then
		ok, obj = pcall(function() return class.new(getCell(), sq, getSprite(sprite)) end)
	end
	if not ok or not obj then return nil end
	sq:AddTileObject(obj)
	return obj
end

local function makeSpecialObject(sq, kind, sprite, edge, state)
	if kind == "tree" then return makeTreeObject(sq, sprite) end
	local class = _G[SPECIAL_CLASSES[kind]]
	if not class then return nil end
	local north = (edge == "N" or edge == "S")
	local spriteArg = sprite
	if kind == "window" and getSprite then spriteArg = getSprite(sprite) end
	local obj = class.new(getCell(), sq, spriteArg, north)
	if not obj then return nil end
	sq:AddSpecialObject(obj)
	local wantOpen = (state == "open")
	if obj.IsOpen and obj:IsOpen() ~= wantOpen and obj.ToggleDoorSilent then obj:ToggleDoorSilent() end
	return obj
end

local function addLocalTile(o)
	local sq = getCell():getGridSquare(o.x, o.y, o.z)
	if not sq then return false end
	local kind, sprite, edge, state = parseSpecial(o.arg)
	local obj
	if kind then
		obj = makeSpecialObject(sq, kind, sprite, edge, state)
		if not obj then return false end
	else
		-- made from the sprite of the sprite manager, so it carries the tile's properties (solid, wall and so on) like a map object
		local sprite = getSprite and getSprite(o.arg)
		obj = sprite and IsoObject.new(getCell(), sq, sprite) or IsoObject.new(sq, o.arg)
		sq:AddTileObject(obj)
	end
	sq:RecalcAllWithNeighbours(true)
	localTiles[#localTiles + 1] = { sq = sq, obj = obj }
	return true
end

local function placeLocalTiles()
	for _, o in ipairs(scene.objs) do
		if o.kind == "tile" then addLocalTile(o) end
	end
end

-- Tiles of phase `index` (those of the phase before are removed first). Returns how many were placed.
local phaseUndo = {}
local function undoActions()
	for _, fn in ipairs(phaseUndo) do pcall(fn) end
	phaseUndo = {}
end

local function lightSwitchesOn(x, y, z)
	local list = {}
	local sq = getCell():getGridSquare(x, y, z)
	if not sq then return list end
	local objs = sq:getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoLightSwitch") then list[#list + 1] = objs:get(i) end
	end
	return list
end

local function actSwitch(a)
	local on = a.arg == "on"
	for _, sw in ipairs(lightSwitchesOn(a.x, a.y, a.z)) do
		local before = sw:isActivated()
		pcall(function() sw:setActivated(on) end)
		pcall(function() sw:switchLight(on) end)
		say("switch " .. a.x .. "," .. a.y .. " was " .. tostring(before) .. " now " .. tostring(sw:isActivated()))
		phaseUndo[#phaseUndo + 1] = function() sw:setActivated(before) sw:switchLight(before) end
	end
end

local function actFire(a)
	local sq = getCell():getGridSquare(a.x, a.y, a.z)
	if not sq then return end
	local ok, err = pcall(function()
		local fire = IsoFire.new(getCell(), sq, true, 100)
		sq:AddSpecialObject(fire)
		phaseUndo[#phaseUndo + 1] = function() sq:RemoveTileObject(fire) end
	end)
	if not ok then say("fire not placed: " .. tostring(err)) end
end

local function actTorch(a)
	local p = getPlayer()
	if a.arg ~= "on" then return end
	local ok, err = pcall(function()
		local item = p:getInventory():AddItem("Base.HandTorch")
		p:setPrimaryHandItem(item)
		item:setActivated(true)
		phaseUndo[#phaseUndo + 1] = function() item:setActivated(false) p:setPrimaryHandItem(nil) p:getInventory():Remove(item) end
	end)
	if not ok then say("torch not placed: " .. tostring(err)) end
end

-- light: a held light item. arg "Base.Torch;primary;0.5;on" = item type ; hand (primary, secondary, both) | charge left (0 to 1; empty = as made) | on or off. The item is switched on when it
-- is one that switches (a torch, a lighter); an item made lit (a candle, a lantern) needs nothing. One `lightitem` line in the output records the charge at the start and
-- at the end of the phase (a drain measurement) and the item's own numbers (light distance, strength, cone dot, whether it is on).
local function actLightItem(a)
	local p = getPlayer()
	local itemType, hand, charge, state = a.arg:match("^([^;]*);?([^;]*);?([^;]*);?([^;]*)$")
	if itemType == "" or itemType == nil then itemType = "Base.HandTorch" end
	if hand == "" then hand = "primary" end
	local ok, err = pcall(function()
		local item = p:getInventory():AddItem(itemType)
		if not item then error("no item " .. itemType) end
		if hand == "primary" or hand == "both" then p:setPrimaryHandItem(item) end
		if hand == "secondary" or hand == "both" then p:setSecondaryHandItem(item) end
		if tonumber(charge) and item.setCurrentUsesFloat then item:setCurrentUsesFloat(tonumber(charge)) end
		if item.setActivated then item:setActivated(state ~= "off") end
		local function num(name) if not item[name] then return -1 end local ok2, r = pcall(function() return item[name](item) end) return ok2 and tonumber(r) or -1 end
		local function flag(name) if not item[name] then return false end local ok2, r = pcall(function() return item[name](item) end) return ok2 and r == true end
		local startDelta, startFrame = num("getCurrentUsesFloat"), frame
		emit({ kind = "lightitem", phase = "start", item = itemType, hand = hand, delta = startDelta, activated = flag("isActivated"), emitting = flag("isEmittingLight"), dist = num("getLightDistance"),
			strength = num("getLightStrength"), cone = flag("isTorchCone"), dot = num("getTorchDot") })
		phaseUndo[#phaseUndo + 1] = function()
			emit({ kind = "lightitem", phase = "end", item = itemType, hand = hand, delta = num("getCurrentUsesFloat"), start_delta = startDelta, frames = frame - startFrame,
				activated = flag("isActivated") })
			if item.setActivated then item:setActivated(false) end
			p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) p:getInventory():Remove(item)
		end
	end)
	if not ok then say("light item not placed: " .. tostring(err)) end
end

-- generator: a generator item placed on the square and started (arg "on;fuel;condition", fuel and condition 0 to 100, default 100); vehicle: a vehicle of the script named by arg added at the square (admin command), headlights on.
local function actGenerator(a)
	local sq = getCell():getGridSquare(a.x, a.y, a.z)
	if not sq then return end
	local ok, err = pcall(function()
		local item = getPlayer():getInventory():AddItem("Base.Generator")
		local gen = IsoGenerator.new(item, getCell(), sq)
		local state, fuel, cond = a.arg:match("^([^;]*);?([^;]*);?([^;]*)$")
		pcall(function() gen:setCondition(tonumber(cond) or 100) end)
		pcall(function() gen:setFuel(tonumber(fuel) or 100) end)
		pcall(function() gen:setConnected(true) end)
		pcall(function() gen:setActivated(state ~= "off") end)
		say("generator activated " .. tostring(gen:isActivated()))
		phaseUndo[#phaseUndo + 1] = function() gen:setActivated(false) sq:transmitRemoveItemFromSquare(gen) end
	end)
	if not ok then say("generator not placed: " .. tostring(err)) end
end

-- fireplace: an IsoFireplace object of the sprite named by arg ("sprite;fuel;lit") on the square, fuel 0 to 100, lit 1 or 0; one `fireplace` row says what the object reports.
local function actFireplace(a)
	local sq = getCell():getGridSquare(a.x, a.y, a.z)
	if not sq then emit({ kind = "fireplace", ok = false, msg = "no square" }) return end
	local sprite, fuel, lit = a.arg:match("^([^;]*);?([^;]*);?([^;]*)$")
	local ok, err = pcall(function()
		local fp = IsoFireplace.new(getCell(), sq, getSprite(sprite))
		sq:AddSpecialObject(fp)
		if fp.setFuelAmount then fp:setFuelAmount(tonumber(fuel) or 100) end
		if fp.setLit and lit ~= "0" then fp:setLit(true) end
		emit({ kind = "fireplace", ok = true, sprite = sprite, fuel = fp.getFuelAmount and fp:getFuelAmount() or -1, lit = fp.isLit and fp:isLit() or false })
		phaseUndo[#phaseUndo + 1] = function() sq:RemoveTileObject(fp) end
	end)
	if not ok then emit({ kind = "fireplace", ok = false, msg = tostring(err) }) end
end

local function vehicleNear(x, y)
	for dx = -3, 3 do
		for dy = -3, 3 do
			local sq = getCell():getGridSquare(x + dx, y + dy, 0)
			if sq then
				local ok, v = pcall(function() return sq:getVehicleContainer() end)
				if ok and v then return v end
			end
		end
	end
	return nil
end

local function vehicleReport(v, label)
	local function g(name) local ok, r = pcall(function() return v[name](v) end) return ok and tostring(r) or "n/a" end
	say("vehicle " .. label .. ": headlightsOn " .. g("getHeadlightsOn") .. " canEmit " .. g("getHeadlightCanEmmitLight") .. " hasHeadlights " .. g("hasHeadlights")
		.. " battery " .. g("getBatteryCharge") .. " liveBattery " .. g("hasLiveBattery") .. " engineRunning " .. g("isEngineRunning") .. " engineState " .. g("getEngineState")
		.. " lights " .. g("getLightCount") .. " windowLights " .. g("getWindowLightsOn") .. " driver " .. g("getDriver"))
end

local function actVehicle(a)
	local v = vehicleNear(a.x, a.y)
	if not v then say("vehicle not found near " .. a.x .. "," .. a.y) return end
	local ok, err = pcall(function()
		vehicleReport(v, "found")
		pcall(function() v:setHeadlightsOn(a.arg ~= "off") end)
		pcall(function() v:setWindowLightsOn(a.arg ~= "off") end)
		pcall(function() v:updateLights() end)
		vehicleReport(v, "after switches")
		phaseUndo[#phaseUndo + 1] = function() v:setHeadlightsOn(false) v:setWindowLightsOn(false) end
	end)
	if not ok then say("vehicle lights failed: " .. tostring(err)) end
end

local function actPower(a)
	local was = getWorld():isHydroPowerOn()
	pcall(function() getWorld():setHydroPowerOn(a.arg == "on") end)
	phaseUndo[#phaseUndo + 1] = function() getWorld():setHydroPowerOn(was) end
end

-- door, curtain: every openable object of that class on the square gets the asked state (arg open or closed); the old state is put back at the next phase.
local function actOpenable(class)
	return function(a)
		local sq = getCell():getGridSquare(a.x, a.y, a.z)
		if not sq then return end
		local want = a.arg == "open"
		local objs = sq:getObjects()
		for i = 0, objs:size() - 1 do
			local o = objs:get(i)
			if instanceof(o, class) then
				local was = o:IsOpen()
				if was ~= want then
					local ok = pcall(function() o:ToggleDoorSilent() end)
					if not ok then pcall(function() o:ToggleDoor(getPlayer()) end) end
				end
				say(class .. " " .. a.x .. "," .. a.y .. " was " .. tostring(was) .. " now " .. tostring(o:IsOpen()))
				phaseUndo[#phaseUndo + 1] = function() if o:IsOpen() ~= was then pcall(function() o:ToggleDoorSilent() end) end end
			end
		end
	end
end

-- wear and takeoff: the worn list of the player changes through the Lua calls the played game of our client answers too (setWornItem at the item's own body location,
-- removeWornItem, then resetModel), so the same calls dress both characters. (The shipped wear action cannot be used on this client: it is run by the server, which
-- does not send the change back for the scratch server's player.) They stay in force in the phases after, and the phase settles as usual, so the model has been
-- dressed again when it is announced.
-- A new item of a garment type picks its base texture, texture choice and tint at random, so two instances of one type look different. An item spec is TYPE or TYPE#r:g:b:
-- the item is made, its base texture and texture choice (where it has them) are set to the first, and its tint to white or to r, g, b (0 to 1), by the ItemVisual calls the played game answers too.
local function pinnedItem(spec)
	local kind, tint = spec:match("^([^#]+)#?(.*)$")
	local item = instanceItem(kind)
	if not item then return nil end
	pcall(function()
		local visual = item:getVisual()
		if visual:getBaseTexture() >= 0 then visual:setBaseTexture(0) end
		if visual:getTextureChoice() >= 0 then visual:setTextureChoice(0) end
		local r, g, b = 1.0, 1.0, 1.0
		if tint ~= "" then r, g, b = tint:match("^([%d%.]+):([%d%.]+):([%d%.]+)$") end
		visual:setTint(ImmutableColor.new(tonumber(r), tonumber(g), tonumber(b), 1.0))
	end)
	return item
end

-- the location a garment is worn at: its body location, or for a bag (no body location, only the place it can be equipped at) that place
local function wearLocation(item)
	local location = item:getBodyLocation()
	if location == nil or tostring(location) == "" then location = item:canBeEquipped() end
	return location
end

local function actWear(a)
	local p = getPlayer()
	local item = pinnedItem(a.arg)
	if not item then say("wear: no item " .. tostring(a.arg)) return end
	p:getInventory():AddItem(item)
	p:setWornItem(wearLocation(item), item)
	pcall(function() p:resetModel() end)
	say("wear " .. tostring(a.arg))
end

local function actTakeOff(a)
	local p = getPlayer()
	local worn = p:getWornItems()
	for i = 0, worn:size() - 1 do
		local item = worn:getItemByIndex(i)
		if item and (item:getFullType() == a.arg or item:getType() == a.arg or tostring(worn:get(i):getLocation()) == a.arg) then
			p:removeWornItem(item)
			pcall(function() p:resetModel() end)
			say("takeoff " .. tostring(a.arg))
			return
		end
	end
	say("takeoff: nothing worn matches " .. tostring(a.arg))
end

-- zdress, zread and zattach: the scene's zombie (the first zombie object of the scene). zread writes a `zombie_read` row to the output file (every item visual of the zombie: its type,
-- clothing item name, tint, base texture, texture choice, and the worn list the zombie reports), zdress puts the zombie's worn list together by the calls of the player's wear
-- (clearWornItems, then setWornItem per ITEM_SPEC of the comma list, then resetModel) and reads it back, zattach attaches an item at a slot ("Slot=Type") of the player or zombie.
local function sceneZombie()
	for _, o in ipairs(scene.objs) do
		if o.kind == "zombie" then
			local zl = getCell():getZombieList()
			for i = 0, zl:size() - 1 do
				local z = zl:get(i)
				if math.abs(z:getX() - o.x - 0.5) < ZOMBIE_MATCH_RADIUS and math.abs(z:getY() - o.y - 0.5) < ZOMBIE_MATCH_RADIUS then return z end
			end
			if zl:size() == 1 then return zl:get(0) end       -- the one zombie of the scene, walked off its square
		end
	end
	return nil
end

local function guarded(fn)
	local ok, value = pcall(fn)
	return ok and tostring(value) or "n/a"
end

local function colourText(c)
	return string.format("%.3f,%.3f,%.3f", c:getRedFloat(), c:getGreenFloat(), c:getBlueFloat())
end

local function zombieRead(z, label)
	local rows = {}
	pcall(function()
		local visuals = ItemVisuals.new()
		z:getItemVisuals(visuals)
		for i = 0, visuals:size() - 1 do
			local v = visuals:get(i)
			local clothing = v:getClothingItem()
			rows[#rows + 1] = { type = guarded(function() return v:getItemType() end), name = guarded(function() return v:getClothingItemName() end),
				tint = guarded(function() return colourText(v:getTint(clothing)) end), hue = guarded(function() return v:getHue(clothing) end),
				base = guarded(function() return v:getBaseTexture() end), choice = guarded(function() return v:getTextureChoice() end) }
		end
	end)
	local worn = {}
	pcall(function()
		local list = z:getWornItems()
		for i = 0, list:size() - 1 do worn[#worn + 1] = tostring(list:get(i):getLocation()) .. "=" .. list:getItemByIndex(i):getFullType() end
	end)
	local hv = z:getHumanVisual()
	emit({ kind = "zombie_read", scene = scene.name, label = label, visuals = rows, worn = table.concat(worn, ","),
		skin = guarded(function() return hv:getSkinTexture() end), skinIndex = guarded(function() return hv:getSkinTextureIndex() end),
		hair = guarded(function() return hv:getHairModel() end), beard = guarded(function() return hv:getBeardModel() end), female = guarded(function() return z:isFemale() end),
		outfit = guarded(function() return z:getOutfitName() end), skeleton = guarded(function() return z:isSkeleton() end) })
end

-- the client's copy of the scene's zombie walks off its square (the server holds the real one still): while a scene has a zombie and has asked for it (zdress or zread), the copy is put
-- back on its square, facing south, every tick: the scene asks for it with `opt|dress|zombie_hold|1` (an unknown key of the description is kept and not used for the player)
Events.OnTick.Add(function()
	if not scene or not scene.dress or scene.dress.zombie_hold ~= "1" then return end
	local z = sceneZombie()
	if not z then return end
	pcall(function() z:setX(scene.objs[1].x + 0.5) z:setY(scene.objs[1].y + 0.5) z:setLastX(scene.objs[1].x + 0.5) z:setLastY(scene.objs[1].y + 0.5) z:setDir(IsoDirections.S) end)
end)

local function actZombieRead(a)
	local z = sceneZombie()
	if not z then say("zread: no zombie") return end
	zombieRead(z, a.arg)
end

-- zdress: the zombie's drawn clothes are its item visuals (its worn list is another list the model does not read): the list is emptied and one visual per item of the comma list put in
-- (the visual of a new pinned item), then the model is built again.
local function actZombieDress(a)
	local z = sceneZombie()
	if not z then say("zdress: no zombie") return end
	local list = ItemVisuals.new()
	z:getItemVisuals(list)
	say("zdress: the zombie has " .. list:size() .. " visuals before")
	local ok, err = pcall(function()
		local own = z:getItemVisuals()
		own:clear()
		for spec in a.arg:gmatch("[^,]+") do own:add(pinnedItem(spec):getVisual()) end
	end)
	say("zdress: own list " .. tostring(ok) .. " " .. tostring(err))
	pcall(function() z:resetModelNextFrame() end)
	pcall(function() z:resetModel() end)
	zombieRead(z, "dressed")
end

local function actAttach(a)
	local slot, kind = a.arg:match("^([^=]+)=(.+)$")
	local target = scene.attachZombie and sceneZombie() or getPlayer()
	if not slot or not target then say("attach: bad arg " .. tostring(a.arg)) return end
	local ok, err = pcall(function() target:setAttachedItem(slot, instanceItem(kind)) end)
	say("attach " .. a.arg .. (ok and " ok" or " failed: " .. tostring(err)))
end

local function actDetach()
	pcall(function() getPlayer():getAttachedItems():clear() end)
	pcall(function() getPlayer():resetModel() end)
end

local function wornNow(p)
	local out, worn = {}, p:getWornItems()
	for i = 0, worn:size() - 1 do out[#out + 1] = tostring(worn:get(i):getLocation()) .. "=" .. worn:getItemByIndex(i):getFullType() end
	return table.concat(out, ",")
end

-- opt dress and opt worn: the description of the scene's character and its starting worn list, once per scene, through the calls of the player and its HumanVisual.
local function number3(text)
	local r, g, b = text:match("^([%d%.]+),([%d%.]+),([%d%.]+)$")
	return tonumber(r), tonumber(g), tonumber(b)
end

local function setDescription(p, d)
	local hv = p:getHumanVisual()
	if d.female ~= nil then
		local female = d.female == "1"
		pcall(function() p:getDescriptor():setFemale(female) end)
		pcall(function() p:setFemale(female) end)
	end
	if d.hair then pcall(function() hv:setHairModel(d.hair) end) end
	if d.beard then pcall(function() hv:setBeardModel(d.beard) end) end
	if d.haircolor then
		local r, g, b = number3(d.haircolor)
		local ok = pcall(function() local c = ImmutableColor.new(r, g, b, 1.0) hv:setHairColor(c) hv:setNaturalHairColor(c) hv:setBeardColor(c) hv:setNaturalBeardColor(c) end)
		if not ok then say("description: hair colour not set") end
	end
	if d.skin then pcall(function() hv:setSkinTextureIndex(tonumber(d.skin)) end) end
	if d.bodyhair then pcall(function() hv:setBodyHairIndex(d.bodyhair == "1" and 0 or -1) end) end
end

local function hasKeys(t)
	for _ in pairs(t) do return true end
	return false
end

local function applyDescription(p)
	if scene.descriptionDone or (not hasKeys(scene.dress) and #scene.worn == 0) then return end
	scene.descriptionDone = true
	setDescription(p, scene.dress)
	pcall(function() p:clearWornItems() end)
	for _, kind in ipairs(scene.worn) do
		local ok, err = pcall(function() local item = pinnedItem(kind) p:setWornItem(wearLocation(item), item) end)
		if not ok then say("worn " .. kind .. " not put on: " .. tostring(err)) end
	end
	pcall(function() p:resetModel() end)
	local hv = p:getHumanVisual()
	local function g(fn) local ok, v = pcall(fn) return ok and tostring(v) or "n/a" end
	emit({ kind = "description", scene = scene.name, female = g(function() return p:isFemale() end), hair = g(function() return hv:getHairModel() end),
		beard = g(function() return hv:getBeardModel() end), skin = g(function() return hv:getSkinTextureIndex() end), bodyhair = g(function() return hv:getBodyHairIndex() end),
		haircolor = g(function() local c = hv:getHairColor() return c:getRedFloat() .. "," .. c:getGreenFloat() .. "," .. c:getBlueFloat() end), worn = wornNow(p) })
end

local ACTIONS = { generator = actGenerator, vehicle = actVehicle, switch = actSwitch, fire = actFire, torch = actTorch, light = actLightItem, fireplace = actFireplace, power = actPower, door = actOpenable("IsoDoor"), curtain = actOpenable("IsoCurtain"),
	window = actOpenable("IsoWindow"), wear = actWear, takeoff = actTakeOff, zread = actZombieRead, zdress = actZombieDress, attach = actAttach, detach = actDetach }
local function doActions(ph)
	undoActions()
	for _, a in ipairs(ph.acts or {}) do
		local fn = ACTIONS[a.kind]
		if fn then local ok, err = pcall(fn, a) if not ok then say("action " .. a.kind .. " failed: " .. tostring(err)) end end
	end
end

local phaseLamps = {}
local function removePhaseLamps()
	for _, l in ipairs(phaseLamps) do pcall(function() getCell():removeLamppost(l) end) end
	phaseLamps = {}
end

local function placePhaseLamps(ph)
	removePhaseLamps()
	for _, l in ipairs(ph.lamps or {}) do
		local ok, err = pcall(function()
			local src = IsoLightSource.new(l.x, l.y, l.z, l.r, l.g, l.b, l.radius)
			getCell():addLamppost(src)
			phaseLamps[#phaseLamps + 1] = src
		end)
		if not ok then say("lamp not placed: " .. tostring(err)) end
	end
end

local function placePhaseTiles(index)
	local keep = {}
	for _, t in ipairs(localTiles) do
		if t.phase then pcall(function() t.sq:RemoveTileObject(t.obj) end) else keep[#keep + 1] = t end
	end
	localTiles = keep
	phaseTilesPlaced = 0
	local ph = scene.phases[index]
	if not ph then return 0 end
	placePhaseLamps(ph)
	doActions(ph)
	for _, d in ipairs(ph.clim or {}) do
		local replaced = false
		for _, c in ipairs(scene.clim) do if c.name == d.name then c.value = d.value replaced = true end end
		if not replaced then scene.clim[#scene.clim + 1] = { name = d.name, value = d.value } end
	end
	for _, d in ipairs(ph.bools or {}) do
		pcall(function()
			local c = getClimateManager():getClimateBool(ClimateManager[d.name])
			c:setEnableOverride(true)
			c:setOverride(d.value)
		end)
	end
	if ph.snow then weatherSnowTarget = ph.snow end
	for _, d in ipairs(ph.puddles or {}) do
		pcall(function()
			local f = IsoPuddles.getInstance():getPuddlesFloat(IsoPuddles[d.name])
			if d.off then f:setEnableAdmin(false) return end
			f:setEnableAdmin(true)
			f:setAdminValue(d.value)
		end)
	end
	for _, d in ipairs(ph.climcol or {}) do
		local replaced = false
		for i, c in ipairs(scene.climcol) do if c.name == d.name then scene.climcol[i] = d replaced = true end end
		if not replaced then scene.climcol[#scene.climcol + 1] = d end
	end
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
	removePhaseLamps()
	undoActions()
	for _, t in ipairs(localTiles) do pcall(function() t.sq:RemoveTileObject(t.obj) end) end
	localTiles = {}
end

local function sendScene()
	local parts = {}
	for _, o in ipairs(scene.objs) do parts[#parts + 1] = o.kind .. "|" .. o.x .. "|" .. o.y .. "|" .. o.z .. "|" .. o.arg end
	sendClientCommand(getPlayer(), MODULE, "scene", { name = scene.name, hour = tostring(scene.hour), free = scene.clockSync and "2" or (scene.clockFree and "1" or "0"), weather = scene.weather,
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

-- The climate's global light colour (an exterior and an interior colour, each r g b a), read through the colour object's getters.
local function colourParts(ci)
	if not ci then return nil end
	-- the colour object prints as "Color (r,g,b,a)": the alpha has no working getter
	local function part(c)
		if not c then return nil end
		local text = tostring(c)
		local r, g, b, a = text:match("%(([%-%d%.eE]+),([%-%d%.eE]+),([%-%d%.eE]+),([%-%d%.eE]+)%)")
		if not r then return { -1, -1, -1, -1 } end
		return { tonumber(r), tonumber(g), tonumber(b), tonumber(a) }
	end
	local ok1, ext = pcall(function() return ci:getExterior() end)
	local ok2, int = pcall(function() return ci:getInterior() end)
	return { ext = ok1 and part(ext) or nil, int = ok2 and part(int) or nil }
end

local function climateColours()
	local out = {}
	local ok, cm = pcall(getClimateManager)
	if not ok or not cm then return out end
	local ok1, g = pcall(function() return cm:getGlobalLight() end)
	if ok1 then out.globalColour = colourParts(g) end
	local ok2, f = pcall(function() return cm:getColorNewFog() end)
	if ok2 then out.fogColour = colourParts(f) end
	return out
end

local function moonInfo()
	local ok, m = pcall(function() return getClimateMoon() end)
	if not ok or not m then return { -1, -1 } end
	local ok1, f = pcall(function() return m:getMoonFloat() end)
	local ok2, ph = pcall(function() return m:getCurrentMoonPhase() end)
	return { ok1 and f or -1, ok2 and ph or -1 }
end

local function cameraInfo(p)
	local t = getGameTime()
	return { offX = getCameraOffX(), offY = getCameraOffY(), zoom = currentZoom(), screenW = getCore():getScreenWidth(),
		screenH = getCore():getScreenHeight(), left = getPlayerScreenLeft(0), top = getPlayerScreenTop(0),
		width = getPlayerScreenWidth(0), height = getPlayerScreenHeight(0), hour = t:getTimeOfDay(),
		erosion = erosionInfo(), px = p:getX(), py = p:getY(), pz = p:getZ(), playerAlpha = playerAlpha(p), daylight = climateValue("getDayLightStrength"),
		night = climateValue("getNightStrength"), globalLight = climateValue("getGlobalLightIntensity"),
		colours = climateColours(), ambient = climateValue("getAmbient"), desaturation = climateValue("getDesaturation"), temperature = climateValue("getTemperature"),
		fog = climateValue("getFogIntensity"), cloud = climateValue("getCloudIntensity"),
		precipitation = climateValue("getPrecipitationIntensity"), wind = climateValue("getWindIntensity"), moon = moonInfo(), day = t:getDay(), month = t:getMonth() }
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
	if o.kind == "vehicle" then return vehicleNear(o.x, o.y) ~= nil end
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
	add("sf", function() local pr = spritePropertiesOf(o); local v = pr and pr:getSurface(); if v and v ~= 0 then return v end end)
	add("ih", function() local pr = spritePropertiesOf(o); local v = pr and pr:getItemHeight(); if v and v ~= 0 then return v end end)
	if instanceof(o, "IsoWorldInventoryObject") then
		add("it", function() return o:getItem():getFullType() end)
		add("wx", function() return string.format("%.3f", o:getWorldPosX() - o:getSquare():getX()) end)
		add("wy", function() return string.format("%.3f", o:getWorldPosY() - o:getSquare():getY()) end)
		add("wz", function() return string.format("%.3f", o:getWorldPosZ() - o:getSquare():getZ()) end)
		add("rot", function() return string.format("%.1f", o:getItem():getWorldZRotation()) end)
	end
	return table.concat(parts, ";")
end

-- The open state the game holds for a door, curtain or window ("1" open, "0" closed); nil for any other object.
local OPENABLE_CLASSES = { "IsoDoor", "IsoCurtain", "IsoWindow" }
local function openStateOf(o)
	for _, class in ipairs(OPENABLE_CLASSES) do
		if instanceof(o, class) then return o:IsOpen() and "1" or "0" end
	end
	return nil
end

local function objectsWithAlpha(sq)
	local list = {}
	local objs = sq:getObjects()
	for i = 0, objs:size() - 1 do
		local o = objs:get(i)
		local name = spriteNameOf(o)
		local a, t = -1, -1
		pcall(function() a = o:getAlpha(0) end)
		pcall(function() t = o:getTargetAlpha(0) end)
		local extra = scene and scene.objinfo and objectExtras(o) or ""
		local open = openStateOf(o)
		if open then extra = extra .. (extra ~= "" and ";" or "") .. "op=" .. open end
		list[#list + 1] = string.format("%s:%.3f:%.3f", tostring(name or o:getObjectName()), a, t) .. (extra ~= "" and ("#" .. extra) or "")
	end
	return table.concat(list, "|")
end

local function bit(cond, v) return cond and v or 0 end

-- The eight vertex colours of a square for player 0 (four at the floor corners, four at the top of the wall), as the game's
-- packed integers; listed only when the scene asks for them (`vis` option, sixth field).
local function vertexColours(sq)
	local list = {}
	for i = 0, 7 do
		local ok, v = pcall(function() return sq:getVertLight(i, 0) end)
		list[#list + 1] = ok and v or 0
	end
	return list
end

local function squareRow(x, y, z)
	local sq = getCell():getGridSquare(x, y, z)
	if not sq then return { x, y, z, 0, 0, 0, 0, "" } end
	local flags = 1
	flags = flags + bit(sq:isCanSee(0), 2) + bit(sq:isCouldSee(0), 4)
	local seen = false
	pcall(function() seen = sq:getSeen(0) end)
	flags = flags + bit(seen, 8) + bit(sq:isOutside(), 16) + bit(sq:getRoom() ~= nil, 32)
	local c = colorOf(sq)
	local row = { x, y, z, flags, c[1], c[2], c[3], objectsWithAlpha(sq) }
	if scene.vis and scene.vis.verts then row[9] = vertexColours(sq) end
	return row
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
							local sprite, act, shows = spriteNameOf(o), nil, nil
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
local CUT_PROP_NORTH, CUT_PROP_WEST = 1, 2
-- Bits of the sprite flags cutN and cutW over the objects of a square (the property container answers has(flag), not Is(flag)).
local function wallCutProps(sq)
	local north, west = false, false
	local objs = sq:getObjects()
	for i = 0, objs:size() - 1 do
		local props = spritePropertiesOf(objs:get(i))
		if props then
			north = north or props:has(IsoFlagType.cutN)
			west = west or props:has(IsoFlagType.cutW)
		end
	end
	return (north and CUT_PROP_NORTH or 0) + (west and CUT_PROP_WEST or 0)
end

local function squareCutRow(x, y, z)
	local sq = getCell():getGridSquare(x, y, z)
	if not sq then return nil end
	local cut, room, bx, by, bw, bh, cp = 0, -1, -1, -1, 0, 0, 0
	pcall(function() cut = sq:getPlayerCutawayFlag(0, 0) end)
	pcall(function() room = sq:getRoomID() end)
	-- the room id is a 64 bit number that a Lua number cannot hold exactly (neighbouring rooms collide), so the room is named by its rectangle
	local roomObject = sq:getRoom()
	local def = roomObject and roomObject:getRoomDef()
	if def then
		room = string.format("%d,%d,%d,%d,%d,%s", def:getX(), def:getY(), def:getW(), def:getH(), def:getZ(), tostring(def:getName()))
	end
	local building = sq:getBuilding()
	local buildingDef = building and building:getDef()
	if buildingDef then bx, by, bw, bh = buildingDef:getX(), buildingDef:getY(), buildingDef:getW(), buildingDef:getH() end
	cp = wallCutProps(sq)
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
	if scene.srvsight then
		sendClientCommand(p, MODULE, "sight", { x = px, y = py, z = scene.z, radius = r, phase = phaseIndex })
	end
	emit({ kind = "vis", scene = scene.name, phase = phaseIndex, squares = rows, characters = charactersRows(),
		cuts = cutRows(px, py, r), cut_fields = { "x", "y", "z", "cutflag", "room_id", "building_x", "building_y", "building_w", "building_h", "cutprops" },
		player_dir = pdir,
		lights = lightSwitchRows(px, py, r),
		fields = (scene.vis.verts and { "x", "y", "z", "flags", "r", "g", "b", "objects", "vertex_lights" }
			or { "x", "y", "z", "flags", "r", "g", "b", "objects" }),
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
standingLevel = function() return cfg.mode == "scout" and 0 or scene.z end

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
				-- the page object (TextureID) is not a Lua-visible class, so its name and size cannot be read; the page size
				-- comes from the stock packs (tests/oracle/render/check_texture_lookup.py)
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

-- opt trace: a time series line every N frames.
local function emitTrace(p, since)
	if not scene.trace or (frame - since) % scene.trace ~= 0 then return end
	local rows = {}
	for _, q in ipairs(scene.tsq or {}) do rows[#rows + 1] = squareRow(q.x, q.y, q.z) end
	if scene.tbox then
		local px, py = math.floor(p:getX()), math.floor(p:getY())
		for dx = -scene.tbox.r, scene.tbox.r do
			for dy = -scene.tbox.r, scene.tbox.r do
				local row = squareRow(px + dx, py + dy, scene.tbox.z)
				row[8] = nil
				rows[#rows + 1] = row
			end
		end
	end
	local c = cameraInfo(p)
	emit({ kind = "trace", scene = scene.name, frame = frame, n = frame - since, cam = { hour = c.hour, daylight = c.daylight, night = c.night,
		globalLight = c.globalLight, colours = c.colours, ambient = c.ambient, desaturation = c.desaturation, temperature = c.temperature, fog = c.fog, cloud = c.cloud,
		precipitation = c.precipitation, wind = c.wind }, sq = rows })
end

local function onSettle(p)
	purgeStrayZombies()
	freezePlayer(p)
	applyDescription(p)
	emitTrace(p, stateFrame)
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
-- a private number of a tree object, through the Lua reflection helpers (they exist only when the client runs with -debug; nil otherwise)
local reflected = {}
local function treeField(o, name)
	local ok, v = pcall(function()
		local key = tostring(o:getClass()) .. "/" .. name
		if reflected[key] == nil then
			reflected[key] = false
			for i = 0, getNumClassFields(o) - 1 do
				local f = getClassField(o, i)
				if tostring(f):find("%." .. name .. "$") then reflected[key] = f break end
			end
		end
		if not reflected[key] then return nil end
		return getClassFieldVal(o, reflected[key])
	end)
	if ok then return v end
	return nil
end

local function emitFadeFrame(ph)
	if #ph.watch == 0 then return end
	local rows = {}
	for _, w in ipairs(ph.watch) do
		local sq = getCell():getGridSquare(w.x, w.y, w.z)
		if sq then
			local objs = sq:getObjects()
			for i = 0, objs:size() - 1 do
				local o = objs:get(i)
				local name, a, t = spriteNameOf(o) or "?", -1, -1
				pcall(function() a = o:getAlpha(0) end)
				pcall(function() t = o:getTargetAlpha(0) end)
				local fade, cut = treeField(o, "fadeAlpha"), treeField(o, "cutawayAlpha")
				rows[#rows + 1] = { w.x, w.y, w.z, i, tostring(name), a, t, fade, cut }
			end
		end
	end
	emit({ kind = "fade", scene = scene.name, phase = phaseIndex, n = frame - stateFrame, frame = frame, objs = rows })
end

local function onPhaseSettle(p)
	keepSceneStill(p)
	emitTrace(p, stateFrame)
	applyZoom()
	emitFadeFrame(scene.phases[phaseIndex])
	if frame - stateFrame >= (scene.psettle or PHASE_SETTLE_FRAMES) then
		local ph = scene.phases[phaseIndex]
		emitVisibility(p)
		emit({ kind = "ready", scene = scene.name, server = serverReady, phase = phaseIndex, phase_name = ph.name, worn = wornNow(p),
			phase_count = #scene.phases, phase_tiles = phaseTilesPlaced })
		holdFrames = 0
		setState("hold")
	end
end

local function onHold(p)
	keepSceneStill(p)
	emitTrace(p, stateFrame)
	holdFrames = holdFrames + 1
	emitFrame(p)
	emitFadeFrame(scene.phases[phaseIndex])    -- a phase that watches squares lists them while the shot is taken too (fade state at the grab)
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
	if command == "sight" and scene then
		emit({ kind = "server_sight", scene = scene.name, phase = tonumber(args.phase), rows = args.rows })
		return
	end
	if command == "scene_ready" and scene and args.name == scene.name then serverReady = args end
end

dontOpenDebuggerOnError()
Events.OnRenderTick.Add(onRender)
Events.OnServerCommand.Add(onServerCommand)
Events.OnGameStart.Add(function() inGame = true gameStartFrame = frame say("OnGameStart") end)
say("loaded")
