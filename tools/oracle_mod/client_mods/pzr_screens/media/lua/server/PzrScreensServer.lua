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
	pcall(function() zed:setLx(x + dx) zed:setLy(y + dy) end)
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

-- arg is "Module.Type" or "Module.Type@dx,dy,dz": the position inside the square (0..1) and the height above the floor.
local function itemPlacement(arg)
	local fullType, at = arg:match("^([^@]+)@(.+)$")
	if not fullType then return arg, 0.5, 0.5, 0 end
	local dx, dy, dz = at:match("^([%d%.%-]+),([%d%.%-]+),([%d%.%-]+)$")
	return fullType, tonumber(dx), tonumber(dy), tonumber(dz)
end

local function placeItem(o)
	local sq = squareOf(o)
	if not sq then return false end
	local fullType, dx, dy, dz = itemPlacement(o.arg)
	local item = sq:AddWorldInventoryItem(fullType, dx, dy, dz)
	if not item then return false end
	placedObjects[#placedObjects + 1] = { kind = "item", sq = sq, ref = item }
	return true
end

local PLACERS = { zombie = placeZombie, item = placeItem }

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
		elseif p.kind == "item" then
			pcall(function() p.sq:removeWorldObject(p.ref) end)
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

local function reply(player, p)
	local found = 0
	for _, o in ipairs(placedObjects) do found = found + 1 end
	say("scene " .. p.name .. " placed " .. found .. " of " .. p.wanted)
	sendServerCommand(player, MODULE, "scene_ready", { name = p.name, placed = found, wanted = p.wanted })
end

local function finish(player, p)
	activeHour = p.hour
	applyClock(p.hour)
	if p.weather == "clear" then applyWeatherClear() end
	local _, wanted = placeAll(p.objs)
	p.wanted = wanted
	p.stage = "wait_zombies"
	p.player = player
	p.ticks = 0
	pending = p
end

local function onTick()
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

local function onClientCommand(module, command, player, args)
	if module ~= MODULE then return end
	if command == "scene" then
		removeAll()
		pending = { player = player, name = args.name, hour = tonumber(args.hour), weather = args.weather,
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
