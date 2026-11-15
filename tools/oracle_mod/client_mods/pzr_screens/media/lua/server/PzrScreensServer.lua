-- pzr_screens, server half: places the objects of a scene on request and fixes the clock and the weather.
-- Client command module "pzr_screens", command "scene", args { name, hour, weather, objs }.
-- objs is a string: entries "kind|x|y|z|arg" separated by ";". Kinds placed here: zombie (arg = outfit), item (arg = full
-- type). Tiles (kind "tile") are drawn by the client itself and ignored here.
-- Reply: server command "scene_ready" with args { name, placed, wanted }.
-- "cleanup" removes what the last scene placed.
if isClient() then return end

local MODULE = "pzr_screens"
local MAX_WAIT_TICKS = 600
local pending = nil          -- scene waiting for its squares to load
local syncClimate = false  -- free clock with the climate updated by hand every tick
local activeHour = nil       -- the clock is held here while a scene is active
local placedObjects = {}     -- what the current scene put in the world, for cleanup

local function say(msg)
	print("[pzr_screens:server] " .. msg)
end

local function splitOn(text, sep)
	local out = {}
	for piece in string.gmatch(text .. sep, "(.-)" .. sep:gsub("%p", "%%%0")) do out[#out + 1] = piece end
	return out
end

local function parseObjects(text)
	local list = {}
	if not text or text == "" then return list end
	for _, entry in ipairs(splitOn(text, ";")) do
		local f = splitOn(entry, "|")
		if #f >= 4 then
			list[#list + 1] = { kind = f[1], x = tonumber(f[2]), y = tonumber(f[3]), z = tonumber(f[4]), arg = f[5] or "" }
		end
	end
	return list
end

local function squareOf(o)
	return getCell():getGridSquare(o.x, o.y, o.z)
end

local function freezeZombie(zed, x, y, dx, dy)
	pcall(function() zed:setUseless(true) end)
	pcall(function() zed:setCanWalk(false) end)
	pcall(function() zed:setX(x + dx) zed:setY(y + dy) end)
	pcall(function() zed:setDir(IsoDirections.S) end)
end

local function zombieNear(x, y, z)
	local list = getCell():getZombieList()
	for i = 0, list:size() - 1 do
		local zed = list:get(i)
		if math.abs(zed:getX() - x - 0.5) < 1.5 and math.abs(zed:getY() - y - 0.5) < 1.5 and math.floor(zed:getZ()) == z then return zed end
	end
	return nil
end

-- A zombie made by addZombiesInOutfit appears a few ticks later, so it is looked up again until it shows.
local awaitingZombies = {}
local ZOMBIE_WAIT_TICKS = 300

-- arg is "Outfit" or "Outfit@dx,dy": the position inside the square.
local function placeZombie(o)
	local name, at = o.arg:match("^([^@]*)@(.+)$")
	o.dx, o.dy = 0.5, 0.5
	if name then
		local dx, dy = at:match("^([%d%.%-]+),([%d%.%-]+)$")
		o.dx, o.dy = tonumber(dx), tonumber(dy)
		o.arg = name
	end
	local outfit = o.arg ~= "" and o.arg or "Generic01"
	local ok, err = pcall(addZombiesInOutfit, o.x, o.y, o.z, 1, outfit, 0, false, false, false, false, true, false, 1.0)
	if not ok then say("addZombiesInOutfit failed: " .. tostring(err)) return false end
	awaitingZombies[#awaitingZombies + 1] = o
	return true
end

local function resolveZombies()
	local left = {}
	for _, o in ipairs(awaitingZombies) do
		local zed = zombieNear(o.x, o.y, o.z)
		if zed then
			freezeZombie(zed, o.x, o.y, o.dx or 0.5, o.dy or 0.5)
			placedObjects[#placedObjects + 1] = { kind = "zombie", ref = zed }
		else
			left[#left + 1] = o
		end
	end
	awaitingZombies = left
	return #left == 0
end

-- arg is "Module.Type", "Module.Type@dx,dy,dz" or "Module.Type@dx,dy,dz,turn": the position inside the square (0..1), the height above the
-- floor and, when given, the item's turn about the vertical axis in degrees (without it the game draws a turn of its own).
local function itemPlacement(arg)
	local fullType, at = arg:match("^([^@]+)@(.+)$")
	if not fullType then return arg, 0.5, 0.5, 0, nil end
	local dx, dy, dz, turn = at:match("^([%d%.%-]+),([%d%.%-]+),([%d%.%-]+),([%d%.%-]+)$")
	if not dx then dx, dy, dz = at:match("^([%d%.%-]+),([%d%.%-]+),([%d%.%-]+)$") end
	return fullType, tonumber(dx), tonumber(dy), tonumber(dz), tonumber(turn)
end

local function placeItem(o)
	local sq = squareOf(o)
	if not sq then return false end
	local fullType, dx, dy, dz, turn = itemPlacement(o.arg)
	local made = instanceItem(fullType)
	if not made then return false end
	if turn then made:setWorldZRotation(turn) end
	local item = sq:AddWorldInventoryItem(made, dx, dy, dz)
	if not item then return false end
	placedObjects[#placedObjects + 1] = { kind = "item", sq = sq, ref = item }
	return true
end

-- vehicle: arg is the vehicle script ("Base.CarNormal"); it is added by the server (debug call), its battery filled, and kept until the scene is cleaned up.
local function placeVehicle(o)
	local sq = squareOf(o)
	if not sq then return false end
	local ok, v = pcall(function() return addVehicleDebug(o.arg ~= "" and o.arg or "Base.CarNormal", IsoDirections.S, nil, sq) end)
	if not ok or not v then say("vehicle not added: " .. tostring(v)) return false end
	pcall(function()
		local battery = v:getPartById("Battery")
		if battery and battery:getInventoryItem() then battery:getInventoryItem():setUsedDelta(1.0) end
	end)
	local function g(name) local okk, r = pcall(function() return v[name](v) end) return okk and tostring(r) or "n/a" end
	-- the engine into its running state and the headlights on, on the server where the vehicle lives
	pcall(function() v:engineDoStarting() end)
	pcall(function() v:engineDoStartingSuccess() end)
	pcall(function() v:engineDoRunning() end)
	pcall(function() v:setHeadlightsOn(true) end)
	pcall(function() v:transmitEngine() end)
	say("vehicle place x " .. g("getX") .. " y " .. g("getY") .. " z " .. g("getZ"))
	say("vehicle engine state " .. g("getEngineState") .. " running " .. g("isEngineRunning") .. " headlights " .. g("getHeadlightsOn"))
	say("vehicle added: script " .. g("getScriptName") .. " hasHeadlights " .. g("hasHeadlights") .. " lights " .. g("getLightCount") .. " battery " .. g("getBatteryCharge"))
	placedObjects[#placedObjects + 1] = { kind = "vehicle", ref = v }
	return true
end

local PLACERS = { zombie = placeZombie, item = placeItem, vehicle = placeVehicle }

local function placeAll(objs)
	local placed, wanted = 0, 0
	for _, o in ipairs(objs) do
		local place = PLACERS[o.kind]
		if place then
			wanted = wanted + 1
			if place(o) then placed = placed + 1 else say("not placed: " .. o.kind .. " " .. o.arg .. " at " .. o.x .. "," .. o.y .. "," .. o.z) end
		end
	end
	return placed, wanted
end

local function allSquaresLoaded(objs)
	for _, o in ipairs(objs) do
		if not squareOf(o) then return false end
	end
	return true
end

-- The game puts zombies in buildings when chunks load; a scene wants only its own, so every other one is removed.
local function isPlaced(zed)
	for _, p in ipairs(placedObjects) do if p.ref == zed then return true end end
	return false
end

local function awaited(zed)
	for _, o in ipairs(awaitingZombies) do
		if math.abs(zed:getX() - o.x - 0.5) < 1.5 and math.abs(zed:getY() - o.y - 0.5) < 1.5 then return true end
	end
	return false
end

local function purgeStrangers()
	local list = getCell():getZombieList()
	local strangers = {}
	for i = 0, list:size() - 1 do
		local zed = list:get(i)
		if not isPlaced(zed) and not awaited(zed) then strangers[#strangers + 1] = zed end
	end
	for _, zed in ipairs(strangers) do pcall(function() zed:removeFromWorld() zed:removeFromSquare() end) end
end

local function removeAll()
	for _, p in ipairs(placedObjects) do
		if p.kind == "zombie" then
			pcall(function() p.ref:removeFromWorld() p.ref:removeFromSquare() end)
		elseif p.kind == "vehicle" then
			pcall(function() p.ref:permanentlyRemove() end)
		elseif p.kind == "item" then
			-- AddWorldInventoryItem answers the inventory item; the square removes the world object that holds it and tells the clients
			local worldObject = p.ref:getWorldItem()
			if worldObject then
				if not pcall(function() p.sq:transmitRemoveItemFromSquare(worldObject) end) then p.sq:removeWorldObject(worldObject) end
			end
		end
	end
	placedObjects = {}
	awaitingZombies = {}
end

local function applyClock(hour)
	if hour then getGameTime():setTimeOfDay(hour) end
end

local function applyWeatherClear()
	local cm = getClimateManager()
	pcall(function() cm:stopWeatherAndThunder() end)
	pcall(function() cm:transmitStopWeather() end)
end

-- The server's own climate numbers and clock, written into the log (and the reply) so a run shows whether the climate followed the hour.
local function colourText(ci)
	local ok1, ext = pcall(function() return ci:getExterior() end)
	local ok2, int = pcall(function() return ci:getInterior() end)
	return "ext " .. (ok1 and tostring(ext) or "?") .. " int " .. (ok2 and tostring(int) or "?")
end

local function serverClimate()
	local cm = getClimateManager()
	local function v(fn) local ok, x = pcall(fn) return ok and x or -1 end
	local colour = "?"
	pcall(function() colour = colourText(cm:getGlobalLight()) end)
	return { ambient = v(function() return cm:getAmbient() end), desat = v(function() return cm:getDesaturation() end),
		cloud = v(function() return cm:getCloudIntensity() end), fog = v(function() return cm:getFogIntensity() end),
		rain = v(function() return cm:getPrecipitationIntensity() end), colour = colour, hour = v(function() return getGameTime():getTimeOfDay() end), night = v(function() return cm:getNightStrength() end),
		daylight = v(function() return cm:getDayLightStrength() end), globalLight = v(function() return cm:getGlobalLightIntensity() end),
		stamp = v(function() return getGameTime():getMinutesStamp() end) }
end

-- Weather other than clear: "kind:value" with kind rain, snow (a custom weather period of that intensity), fog or cloud (an admin value on that channel).
local ADMIN_CHANNELS = { fog = "FLOAT_FOG_INTENSITY", cloud = "FLOAT_CLOUD_INTENSITY", wind = "FLOAT_WIND_INTENSITY", rainadmin = "FLOAT_PRECIPITATION_INTENSITY" }
local function applyWeatherSpec(spec)
	local kind, value = spec:match("^(%a+):([%d%.]+)$")
	value = tonumber(value)
	if not kind or not value then say("weather spec not understood: " .. spec) return end
	local cm = getClimateManager()
	local ok, err
	if kind == "rain" or kind == "snow" then pcall(function() cm:stopWeatherAndThunder() end) end     -- a running period would refuse the new one
	if kind == "rain" then ok, err = pcall(function() cm:triggerCustomWeather(value, false) end)
	elseif kind == "snow" then ok, err = pcall(function() cm:triggerCustomWeather(value, true) end)
	elseif ADMIN_CHANNELS[kind] then
		ok, err = pcall(function()
			local c = cm:getClimateFloat(ClimateManager[ADMIN_CHANNELS[kind]])
			c:setEnableAdmin(true)
			c:setAdminValue(value)
		end)
	else ok, err = false, "unknown kind" end
	say("weather " .. spec .. " -> " .. tostring(ok) .. " " .. tostring(err))
	pcall(function() cm:update() end)
end

local function reply(player, p)
	local found = 0
	for _, o in ipairs(placedObjects) do found = found + 1 end
	local c = serverClimate()
	say("scene " .. p.name .. " placed " .. found .. " of " .. p.wanted .. " server hour " .. c.hour .. " night " .. c.night .. " daylight " .. c.daylight .. " globalLight " .. c.globalLight .. " ambient " .. c.ambient .. " desat " .. c.desat .. " cloud " .. c.cloud .. " fog " .. c.fog .. " rain " .. c.rain .. " colour " .. c.colour)
	sendServerCommand(player, MODULE, "scene_ready", { name = p.name, placed = found, wanted = p.wanted, hour = c.hour, night = c.night, daylight = c.daylight, globalLight = c.globalLight })
end

local function finish(player, p)
	activeHour = (not p.free) and p.hour or nil
	syncClimate = p.sync == true
	applyClock(p.hour)
	if p.weather == "clear" then applyWeatherClear() elseif p.weather and p.weather ~= "" and p.weather ~= "natural" then applyWeatherSpec(p.weather) end
	local _, wanted = placeAll(p.objs)
	p.wanted = wanted
	p.stage = "wait_zombies"
	p.player = player
	p.ticks = 0
	pending = p
end

local LOG_EVERY_TICKS = 150
local tickCount = 0
local function onTick()
	tickCount = tickCount + 1
	if syncClimate then pcall(function() getClimateManager():update() end) end
	if pending == nil and not activeHour and tickCount % LOG_EVERY_TICKS == 0 then
		local c = serverClimate()
		say("clock hour " .. c.hour .. " stamp " .. c.stamp .. " night " .. c.night .. " daylight " .. c.daylight .. " globalLight " .. c.globalLight .. " ambient " .. c.ambient .. " desat " .. c.desat .. " cloud " .. c.cloud .. " fog " .. c.fog .. " rain " .. c.rain .. " colour " .. c.colour)
	end
	if activeHour then applyClock(activeHour) purgeStrangers() end
	if not pending then return end
	pending.ticks = pending.ticks + 1
	if pending.stage == "wait_squares" then
		if allSquaresLoaded(pending.objs) or pending.ticks > MAX_WAIT_TICKS then finish(pending.player, pending) end
	elseif resolveZombies() or pending.ticks > ZOMBIE_WAIT_TICKS then
		local p = pending
		pending = nil
		reply(p.player, p)
	end
end

-- "sight" command, args { x, y, z, radius, phase }: the server's own could-see and can-see flags of the squares in the box round (x, y) for the player who
-- asked (the server keeps a block of could-see flags per connected player). Reply: server command "sight" with args { phase, rows }, rows a string of
-- "x,y,flags" entries separated by ";" (flags 1 square exists, 2 can see, 4 could see).
local function sightRows(player, x0, y0, z, radius)
	local index = player:getPlayerNum()
	local rows = {}
	for dx = -radius, radius do
		for dy = -radius, radius do
			local sq = getCell():getGridSquare(x0 + dx, y0 + dy, z)
			local flags = 0
			if sq then
				flags = 1
				if sq:isCanSee(index) then flags = flags + 2 end
				if sq:isCouldSee(index) then flags = flags + 4 end
			end
			rows[#rows + 1] = (x0 + dx) .. "," .. (y0 + dy) .. "," .. flags
		end
	end
	return table.concat(rows, ";")
end

local function onClientCommand(module, command, player, args)
	if module ~= MODULE then return end
	if command == "sight" then
		sendServerCommand(player, MODULE, "sight", { phase = args.phase, rows = sightRows(player, args.x, args.y, args.z, args.radius) })
	elseif command == "scene" then
		removeAll()
		pending = { player = player, name = args.name, hour = tonumber(args.hour), free = args.free == "1" or args.free == "2", sync = args.free == "2", weather = args.weather,
			objs = parseObjects(args.objs), ticks = 0, stage = "wait_squares" }
		say("scene request " .. tostring(args.name))
	elseif command == "cleanup" then
		removeAll()
		activeHour = nil
	end
end

Events.OnClientCommand.Add(onClientCommand)
Events.OnTick.Add(onTick)
say("loaded")
