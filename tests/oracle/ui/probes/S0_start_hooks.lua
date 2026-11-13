-- context: menu
-- S0 probe, part 1 (menu): what the stock client's new solo game hands over and what its start looks like, as it happens.
-- Reads the choice file s0_choice.txt (copied next to the scripts with --extra-lua; "key=value" lines: profession=<name>, trait=<name> (repeatable),
-- sandbox.<Option>=<number> (a key of the Lua table SandboxVars; a dotted name goes into the nested table)), then
--   * sets the sandbox values before the map load and starts a thread that applies the profession and traits on the occupation screen before the mod presses its button,
--   * hooks the start events and takes a snapshot of the world, the clock and the player at the ones that matter, with the milliseconds since the first hook.
-- Part 2 (S0_world_after.lua, context world) takes the settled snapshots and the clock rate. Output rows: tag s0_choice, s0_event, s0_snap.
-- Public Lua API only. The snapshot function is a global so part 2 can use it.

local choice = { traits = {}, sandbox = {} }
do
	local r = getFileReader("s0_choice.txt", false)
	if r then
		local line = r:readLine()
		while line do
			local k, v = string.match(line, "^%s*([%w%._]+)%s*=%s*(.-)%s*$")
			if k == "profession" then choice.profession = v
			elseif k == "trait" then choice.traits[#choice.traits + 1] = v
			elseif k and string.sub(k, 1, 8) == "sandbox." then choice.sandbox[string.sub(k, 9)] = tonumber(v) end
			line = r:readLine()
		end
		r:close()
	end
end
P.emit("s0_choice", { profession = choice.profession or "(default)", traits = table.concat(choice.traits, ","), sandbox = choice.sandbox })

local t0 = nil
local function ms() local now = getTimestampMs() if not t0 then t0 = now end return now - t0 end

local function safe(row, name, fn)
	local ok, v = pcall(fn)
	if ok then
		if type(v) == "number" or type(v) == "boolean" then row[name] = v else row[name] = tostring(v) end
	else
		row[name] = "ERR " .. tostring(v)
	end
end

local function invList(c)
	local t = {}
	local items = c:getItems()
	for i = 0, items:size() - 1 do
		local it = items:get(i)
		local s = it:getFullType()
		if it:IsInventoryContainer() then s = s .. "[" .. invList(it:getInventory()) .. "]" end
		t[#t + 1] = s
	end
	return table.concat(t, ",")
end

local STATS = { "ANGER", "BOREDOM", "DISCOMFORT", "ENDURANCE", "FATIGUE", "FITNESS", "FOOD_SICKNESS", "HUNGER", "IDLENESS", "INTOXICATION", "MORALE",
	"NICOTINE_WITHDRAWAL", "PAIN", "PANIC", "POISON", "SANITY", "SICKNESS", "STRESS", "TEMPERATURE", "THIRST", "UNHAPPINESS", "WETNESS", "ZOMBIE_FEVER", "ZOMBIE_INFECTION" }

local function snapPlayer(row, p)
	safe(row, "x", function() return p:getX() end)
	safe(row, "y", function() return p:getY() end)
	safe(row, "z", function() return p:getZ() end)
	safe(row, "dir", function() return p:getDir() end)
	safe(row, "forename", function() return p:getDescriptor():getForename() end)
	safe(row, "surname", function() return p:getDescriptor():getSurname() end)
	safe(row, "female", function() return p:isFemale() end)
	safe(row, "profession", function() return p:getDescriptor():getCharacterProfession() end)
	safe(row, "traits", function()
		local t, l = {}, p:getCharacterTraits():getKnownTraits()
		for i = 0, l:size() - 1 do t[#t + 1] = tostring(l:get(i)) end
		table.sort(t)
		return table.concat(t, ",")
	end)
	safe(row, "perks", function()
		local t = {}
		for i = 0, PerkFactory.PerkList:size() - 1 do
			local pk = PerkFactory.PerkList:get(i)
			local lv, xp = p:getPerkLevel(pk:getType()), p:getXp():getXP(pk:getType())
			if lv ~= 0 or xp ~= 0 then t[#t + 1] = tostring(pk:getType()) .. "=" .. lv .. "/" .. xp end
		end
		return table.concat(t, " ")
	end)
	safe(row, "boost", function()
		local t = {}
		for k, v in pairs(transformIntoKahluaTable(p:getDescriptor():getXPBoostMap())) do t[#t + 1] = tostring(k) .. "=" .. tostring(v) end
		table.sort(t)
		return table.concat(t, " ")
	end)
	safe(row, "recipes", function() return p:getKnownRecipes():size() end)
	safe(row, "weight", function() return p:getNutrition():getWeight() end)
	safe(row, "calories", function() return p:getNutrition():getCalories() end)
	safe(row, "maxw", function() return p:getMaxWeight() end)
	safe(row, "inv_weight", function() return p:getInventory():getCapacityWeight() end)
	safe(row, "inv", function() return invList(p:getInventory()) end)
	safe(row, "worn", function()
		local worn, w = p:getWornItems(), {}
		for i = 0, worn:size() - 1 do
			local it = worn:getItemByIndex(i)
			if it then w[#w + 1] = tostring(worn:getLocation(it)) .. "=" .. it:getFullType() end
		end
		return table.concat(w, ",")
	end)
	safe(row, "primary", function() return p:getPrimaryHandItem() end)
	safe(row, "secondary", function() return p:getSecondaryHandItem() end)
	safe(row, "health", function() return p:getBodyDamage():getHealth() end)
	safe(row, "body_temp", function() return p:getBodyDamage():getTemperature() end)
	safe(row, "asleep", function() return p:isAsleep() end)
	safe(row, "invisible", function() return p:isInvisible() end)
	safe(row, "safety", function() return p:getSafety():isEnabled() end)
	safe(row, "squats_regularity", function() return p:getFitness():getRegularity("squats") end)
	local s = p:getStats()
	for _, n in ipairs(STATS) do safe(row, "stat." .. n, function() return s:get(CharacterStat[n]) end) end
	safe(row, "room", function() local sq = p:getCurrentSquare() local r = sq and sq:getRoom() return r and r:getName() or "none" end)
	safe(row, "outside", function() return p:isOutside() end)
	safe(row, "sq_free", function() local sq = p:getCurrentSquare() return sq and sq:isFree(false) end)
	safe(row, "vehicle", function() return p:getVehicle() end)
end

local function snapClock(row)
	local gt = getGameTime()
	safe(row, "year", function() return gt:getYear() end)
	safe(row, "month", function() return gt:getMonth() end)
	safe(row, "day", function() return gt:getDay() end)
	safe(row, "time_of_day", function() return gt:getTimeOfDay() end)
	safe(row, "nights", function() return gt:getNightsSurvived() end)
	safe(row, "world_age_hours", function() return gt:getWorldAgeHours() end)
	safe(row, "minutes_per_day", function() return gt:getMinutesPerDay() end)
	safe(row, "multiplier", function() return gt:getMultiplier() end)
	safe(row, "speed", function() return getGameSpeed() end)
	safe(row, "paused", function() return isGamePaused() end)
end

local function snapClimate(row)
	local c = getClimateManager()
	for _, n in ipairs({ "getTemperature", "getHumidity", "getWindIntensity", "getCloudIntensity", "getFogIntensity", "getRainIntensity", "getSnowIntensity",
		"getNightStrength", "getDayLightStrength", "getGlobalLightIntensity", "getAirMassTemperature", "getBaseTemperature" }) do
		safe(row, "climate." .. n, function() return c[n](c) end)
	end
	safe(row, "climate.raining", function() return c:isRaining() end)
	safe(row, "climate.season", function() return c:getSeasonName() end)
end

local function snapOptions(row)
	local o = getSandboxOptions()
	for _, n in ipairs({ "Zombies", "StartYear", "StartMonth", "StartDay", "StartTime", "DayLength", "WaterShut", "ElecShut", "WaterShutModifier", "ElecShutModifier", "StarterKit",
		"CharacterFreePoints", "Helicopter", "MetaEvent" }) do
		safe(row, "opt." .. n, function() return o:getOptionByName(n):getValue() end)
	end
	safe(row, "opt.Zombies.pop_mult", function() return o:getOptionByName("ZombieConfig.PopulationMultiplier"):getValue() end)
	safe(row, "opt.PlayerSpawnZombieRemoval", function() return o:getOptionByName("ZombieLore.PlayerSpawnZombieRemoval"):getValue() end)
end

local function snapWorld(row, p)
	safe(row, "map", function() return getWorld():getMap() end)
	safe(row, "world_name", function() return getWorld():getWorld() end)
	safe(row, "mode", function() return getCore():getGameMode() end)
	safe(row, "lua_pos_x", function() return getWorld():getLuaPosX() end)
	safe(row, "lua_pos_y", function() return getWorld():getLuaPosY() end)
	safe(row, "lua_pos_z", function() return getWorld():getLuaPosZ() end)
	safe(row, "screen_w", function() return getCore():getScreenWidth() end)
	safe(row, "screen_h", function() return getCore():getScreenHeight() end)
	local cell = getCell()
	if not cell then return end
	safe(row, "zombies", function() return cell:getZombieList():size() end)
	safe(row, "vehicles", function() return cell:getVehicles():size() end)
	safe(row, "objects", function() return cell:getObjectList():size() end)
	safe(row, "chunk_x_min_tiles", function() return cell:getChunkMap(0):getWorldXMinTiles() end)
	safe(row, "chunk_x_max_tiles", function() return cell:getChunkMap(0):getWorldXMaxTiles() end)
	safe(row, "chunk_y_min_tiles", function() return cell:getChunkMap(0):getWorldYMinTiles() end)
	safe(row, "chunk_y_max_tiles", function() return cell:getChunkMap(0):getWorldYMaxTiles() end)
	safe(row, "chunk_width_tiles", function() return cell:getChunkMap(0):getWidthInTiles() end)
	if p then
		safe(row, "zombie_bands", function()
			local list, near15, near30, near60, inRoom = cell:getZombieList(), 0, 0, 0, 0
			local sq = p:getCurrentSquare()
			local bld = sq and sq:getBuilding()
			local closest = 99999
			for i = 0, list:size() - 1 do
				local z = list:get(i)
				local d = math.max(math.abs(z:getX() - p:getX()), math.abs(z:getY() - p:getY()))
				if d < closest then closest = d end
				if d <= 15 then near15 = near15 + 1 end
				if d <= 30 then near30 = near30 + 1 end
				if d <= 60 then near60 = near60 + 1 end
				local zs = z:getCurrentSquare()
				if bld and zs and zs:getBuilding() == bld then inRoom = inRoom + 1 end
			end
			return "within15=" .. near15 .. " within30=" .. near30 .. " within60=" .. near60 .. " in_spawn_building=" .. inRoom .. " closest=" .. closest
		end)
	end
end

function PZR_S0_snap(tag, p)
	local row = { tag = tag, ms = ms(), frame = P.frame() }
	p = p or getSpecificPlayer(0)
	snapClock(row)
	snapOptions(row)
	snapClimate(row)
	snapWorld(row, p)
	if p then snapPlayer(row, p) end
	P.emit("s0_snap", row)
end

-- the start events: one row each with the time since the first hook, the first-frame number and the argument kinds
local ORDER = { "OnSpawnRegionsLoaded", "OnPreMapLoad", "OnClimateManagerInit", "OnPreDistributionMerge", "OnDistributionMerge", "OnPostDistributionMerge", "OnInitWorld",
	"OnLoadedTileDefinitions", "OnTemplateTextInit", "OnInitRecordedMedia", "OnLoadRadioScripts", "OnInitGlobalModData", "OnInitSeasons", "OnLoadMapZones",
	"OnLoadedMapZones", "OnPostMapLoad", "OnCreateLivingCharacter", "OnNewGame", "OnGameTimeLoaded", "OnSGlobalObjectSystemInit", "OnCGlobalObjectSystemInit", "OnSave",
	"OnCreateUI", "OnCreatePlayer", "OnSpawnVehicleStart", "OnSpawnVehicleEnd", "OnContainerUpdate", "OnZombieCreate", "OnDeadBodySpawn", "OnClimateTick", "OnGameStart", "OnLoad",
	"EveryOneMinute", "EveryTenMinutes", "LoadChunk", "OnWeatherPeriodStart", "OnWeatherPeriodStop", "LevelPerk", "OnFillContainer", "OnObjectAboutToBeRemoved", "OnTileRemoved",
	"OnPostSave", "OnPreSave" }
local SNAP_AT = { OnNewGame = true, OnCreatePlayer = true, OnGameStart = true, OnLoad = true, OnSave = true, OnGameTimeLoaded = true, OnPostMapLoad = true }
local COUNTED = { LoadChunk = true, OnWeatherPeriodStart = true, OnWeatherPeriodStop = true, LevelPerk = true, OnFillContainer = true, OnObjectAboutToBeRemoved = true,
	OnTileRemoved = true, OnZombieCreate = true, OnContainerUpdate = true, OnDeadBodySpawn = true, EveryOneMinute = true, EveryTenMinutes = true, OnClimateTick = true }
local seen = {}
for _, name in ipairs(ORDER) do
	local ev = Events[name]
	if ev and ev.Add then
		ev.Add(function(a, b, c)
			local first = not seen[name]
			seen[name] = (seen[name] or 0) + 1
			if COUNTED[name] and not first and seen[name] % 50 ~= 0 then return end
			local row = { name = name, n = seen[name], ms = ms(), frame = P.frame(), a = tostring(a), b = tostring(b), c = tostring(c) }
			P.emit("s0_event", row)
			if SNAP_AT[name] and first then
				local p = nil
				if name == "OnNewGame" then p = a elseif name == "OnCreatePlayer" then p = b end
				PZR_S0_snap(name, p)
			end
		end)
	else
		P.emit("s0_event", { name = name, missing = true })
	end
end

-- the thread that applies the choice on the screens, before the mod presses their buttons
local function nameMatches(typeObj, name)
	local s = string.lower(tostring(typeObj))
	return s == name or string.sub(s, -(#name + 1)) == ":" .. name
end

-- the sandbox values of the choice go into the Lua table the world reads at its start (the preset's own table, as the sandbox screen leaves it); the default mode's
-- preset (Apocalypse) shows no sandbox screen, so the screen's controls are not used
local function setSandboxVar(name, value)
	local tbl, key = SandboxVars, name
	local head, rest = string.match(name, "^([%w_]+)%.(.+)$")
	if head then tbl, key = SandboxVars[head], rest end
	if type(tbl) ~= "table" then P.emit("s0_choice_error", { what = "sandbox table missing", name = name }) return end
	tbl[key] = value
end
local hasSandbox = false
for _ in pairs(choice.sandbox) do hasSandbox = true end
if hasSandbox then
	Events.OnPreMapLoad.Add(function()
		for name, value in pairs(choice.sandbox) do setSandboxVar(name, value) end
		P.emit("s0_choice_applied", { where = "sandbox", ms = ms() })
	end)
end

local occupationDone = false
P.spawn(function()
	while not occupationDone do
		local main = MainScreen and MainScreen.instance
		local prof = main and main.charCreationProfession
		if not occupationDone and prof and prof.getIsVisible and prof:getIsVisible() and prof.listboxProf and #prof.listboxProf.items > 0 then
			if choice.profession then
				local found = false
				for i, it in ipairs(prof.listboxProf.items) do
					if nameMatches(it.item:getType(), choice.profession) then
						prof.listboxProf.selected = i
						prof:onSelectProf(it.item)
						found = true
						break
					end
				end
				if not found then P.emit("s0_choice_error", { what = "profession not in the list", name = choice.profession }) end
			end
			local defs = CharacterTraitDefinition.getTraits()
			for _, tname in ipairs(choice.traits) do
				local found = false
				for i = 0, defs:size() - 1 do
					if nameMatches(defs:get(i):getType(), tname) then
						prof:addTrait(defs:get(i))
						prof:checkXPBoost()
						found = true
						break
					end
				end
				if not found then P.emit("s0_choice_error", { what = "trait not found", name = tname }) end
			end
			local chosen = {}
			for _, it in ipairs(prof.listboxTraitSelected.items) do chosen[#chosen + 1] = tostring(it.item:getType()) end
			P.emit("s0_choice_applied", { where = "occupation", ms = ms(), profession = tostring(prof.profession and prof.profession:getType()), chosen_traits = table.concat(chosen, ","),
				points = prof.pointToSpend, cost = prof.cost })
			occupationDone = true
		end
		coroutine.yield()
	end
end)
