-- pzr_rates, client half: stamps the client's update and render events with the wall clock, samples the game clock and
-- the things that depend on it once a wall second (tools/oracle/client_rates.py). Public Lua API only.
-- Input  <cachedir>/Lua/pzr_rates.txt, "|"-separated lines:
--   mode|solo                           start the client's own world (no server) from the main menu: the Solo screen's Play button, then
--                                       Next on every creation screen. Zombies are placed by this mod itself.
--   zspeed|N                            solo only: the zombie speed setting (1 sprinters, 2 fast shamblers, 3 shamblers, 4 random) set before the phases
--   discover|1                          also write the API names of Core, Stats and others (pzr_rates_api.txt)
--   phase|name|seconds|zombies|cap|vsync|ring|speed
--       seconds   how long the phase lasts in wall seconds after its set-up
--       zombies   ask the server for this many zombies on a ring around the player at the start of the phase (0: none; -1: clear all)
--       cap       frame rate cap to set through the options object at the start of the phase (empty: leave)
--       vsync     1/0 to set vertical sync (empty: leave)
--       ring      tiles from the player (default 12)
--       speed     game speed multiplier request (empty: leave)
-- Output <cachedir>/Lua/pzr_rates_out.txt, JSON lines:
--   world   the player is in the world: position, game clock
--   phase   a phase started
--   stamps  ev, ph (phase), first, t = wall ms of each call (1 ms resolution)
--   tf      the game's frame-time multiplier at each OnTick (update) call
--   sec     once a wall second: ms, ph, calls (cumulative per event), age (game hours), tf, hunger, thirst, fatigue,
--           player x/y, zombies (count), z (tracked zombies: [id, x, y]), fps (the game's own average frame rate figure)
--   end     all phases done;  error  a Lua error
local OUT, CFGFILE, API = "pzr_rates_out.txt", "pzr_rates.txt", "pzr_rates_api.txt"
local MODULE = "pzr_rates"

local STAMPED = { "OnTick", "OnTickEvenPaused", "OnRenderTick", "OnRenderUpdate", "OnPreUIDraw", "OnPostUIDraw", "OnPostRender",
    "EveryOneMinute", "EveryTenMinutes" }
local COUNTED = { "OnPlayerUpdate", "OnZombieUpdate" }
local BOOT_FRAMES = 360
local SPAWN_DELAY_S = 3
local spawnAtMs = nil
local TRACKED_ZOMBIES = 8
local FLUSH_EVERY = 120

local cfg = { discover = false, mode = "server", phases = {} }
local frame, inGame, gameStartFrame = 0, false, 0
local state, phaseIndex, phaseStartMs = "boot", 0, 0
local calls, stamps, firstIdx = {}, {}, {}
local lastSecMs = 0
local phaseName = "boot"
local tfBuf, tfFirst = {}, 1
local serverReplies = {}

local function say(msg) print("[pzr_rates] f=" .. frame .. " " .. msg) end

local function jstr(s) return '"' .. tostring(s):gsub('[%c"\\]', function(c) return string.format("\\u%04x", c:byte()) end) .. '"' end

local function writeLine(s)
	local w = getFileWriter(OUT, true, true)
	if not w then return end
	w:write(s .. "\n")
	w:close()
end

local function try(fn, ...)
	local ok, v = pcall(fn, ...)
	if ok then return v end
	return nil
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

local function split(text, sep)
	local out = {}
	for piece in string.gmatch(text .. sep, "(.-)" .. sep:gsub("%p", "%%%0")) do out[#out + 1] = piece end
	return out
end

local function readConfig()
	local lines = readLines(CFGFILE)
	if not lines then return false end
	cfg.phases = {}
	for _, line in ipairs(lines) do
		local f = split(line, "|")
		if f[1] == "discover" then cfg.discover = f[2] == "1"
		elseif f[1] == "mode" then cfg.mode = f[2]
		elseif f[1] == "zspeed" then cfg.zspeed = tonumber(f[2])
		elseif f[1] == "phase" then
			cfg.phases[#cfg.phases + 1] = { name = f[2], seconds = tonumber(f[3]) or 60, zombies = tonumber(f[4]) or 0,
				cap = tonumber(f[5]), vsync = f[6] ~= "" and f[6] or nil, ring = tonumber(f[7]) or 12, speed = tonumber(f[8]) }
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
	dump("Core", getCore)
	dump("Stats", function() return getPlayer():getStats() end)
	dump("GameTime", getGameTime)
	dump("IsoPlayer", getPlayer)
	dump("CharacterStat", function() return CharacterStat end)
	dump("IsoZombie", function() return getCell():getZombieList():get(0) end)
	dump("MainScreen", function() return MainScreen.instance end)
	dump("globals", function()
		local g = {}
		for k in pairs(_G) do
			local s = tostring(k)
			if s:lower():find("fps") or s:lower():find("frame") or s:lower():find("solo") or s:lower():find("coop") or s:lower():find("newgame")
				or s:lower():find("createworld") or s:lower():find("loadgame") or s:lower():find("savegame") or s:lower():find("speed") then g[s] = true end
		end
		return g
	end)
	w:close()
	say("api names written")
end

-- ---------------------------------------------------------------- recording
local function flushStamps(name)
	local buf = stamps[name]
	if buf and #buf > 0 then
		writeLine('{"kind":"stamps","ev":"' .. name .. '","ph":' .. jstr(phaseName) .. ',"first":' .. firstIdx[name] .. ',"t":[' .. table.concat(buf, ",") .. "]}")
		firstIdx[name] = firstIdx[name] + #buf
		stamps[name] = {}
	end
end

local function flushTf()
	if #tfBuf > 0 then
		writeLine('{"kind":"tf","ph":' .. jstr(phaseName) .. ',"tf0":' .. tfFirst .. ',"v":[' .. table.concat(tfBuf, ",") .. "]}")
		tfFirst = tfFirst + #tfBuf
		tfBuf = {}
	end
end

local function flushAll()
	for _, name in ipairs(STAMPED) do flushStamps(name) end
	flushTf()
end

local function onStamped(name)
	calls[name] = (calls[name] or 0) + 1
	local buf = stamps[name]
	buf[#buf + 1] = getTimestampMs()
	if name == "OnTick" then
		local m = try(function() return getGameTime():getThirtyFPSMultiplier() end)
		tfBuf[#tfBuf + 1] = m and string.format("%.4f", m) or "null"
	end
	if #buf >= FLUSH_EVERY then
		flushStamps(name)
		if name == "OnTick" then flushTf() end
	end
end

local function statValue(stats, getterName, enumName)
	local v = try(function() return stats:get(CharacterStat[enumName]) end)
	if v ~= nil then return v end
	return try(function() return stats[getterName](stats) end)
end

local function numOrNull(v) return v and string.format("%.6f", v) or "null" end

local function trackedZombies(p)
	local list = try(function() return getCell():getZombieList() end)
	if not list or list:size() == 0 then return "[]", 0 end
	local items = {}
	for i = 0, list:size() - 1 do
		local z = list:get(i)
		local dx, dy = z:getX() - p:getX(), z:getY() - p:getY()
		items[#items + 1] = { d = dx * dx + dy * dy, z = z }
	end
	table.sort(items, function(a, b) return a.d < b.d end)
	local out = {}
	for i = 1, math.min(#items, TRACKED_ZOMBIES) do
		local z = items[i].z
		local id = try(function() return z:getOnlineID() end)
		if id == nil or id < 0 then id = try(function() return z:getID() end) end
		id = id or i
		out[#out + 1] = string.format("[%s,%.3f,%.3f]", tostring(id), z:getX(), z:getY())
	end
	return "[" .. table.concat(out, ",") .. "]", #items
end

local function callsJson()
	local parts = {}
	for _, name in ipairs(STAMPED) do parts[#parts + 1] = '"' .. name .. '":' .. (calls[name] or 0) end
	for _, name in ipairs(COUNTED) do parts[#parts + 1] = '"' .. name .. '":' .. (calls[name] or 0) end
	return "{" .. table.concat(parts, ",") .. "}"
end

local function sample()
	local p = getPlayer()
	if not p then return end
	pcall(function() p:setGodMod(true) end)
	local gt = getGameTime()
	local stats = p:getStats()
	local z, zn = trackedZombies(p)
	local fps = try(getAverageFPS) or try(function() return getCore():getFPS() end)
	writeLine('{"kind":"sec","ms":' .. getTimestampMs() .. ',"ph":' .. jstr(phaseName) .. ',"calls":' .. callsJson()
		.. ',"age":' .. numOrNull(try(function() return gt:getWorldAgeHours() end))
		.. ',"tod":' .. numOrNull(try(function() return gt:getTimeOfDay() end))
		.. ',"tf":' .. numOrNull(try(function() return gt:getThirtyFPSMultiplier() end))
		.. ',"mult":' .. numOrNull(try(function() return gt:getMultiplier() end))
		.. ',"hunger":' .. numOrNull(statValue(stats, "getHunger", "HUNGER"))
		.. ',"thirst":' .. numOrNull(statValue(stats, "getThirst", "THIRST"))
		.. ',"fatigue":' .. numOrNull(statValue(stats, "getFatigue", "FATIGUE"))
		.. ',"px":' .. numOrNull(p:getX()) .. ',"py":' .. numOrNull(p:getY())
		.. ',"zombies":' .. zn .. ',"z":' .. z .. ',"fps":' .. numOrNull(fps)
		.. ',"dead":' .. tostring(try(function() return p:isDead() end) == true)
		.. ',"health":' .. numOrNull(try(function() return p:getBodyDamage():getHealth() end))
		.. ',"serverfps":' .. numOrNull(try(getServerFPS)) .. "}")
end

-- ---------------------------------------------------------------- phases
local function setCap(cap)
	if not cap then return end
	local core = getCore()
	local done = {}
	for _, fn in ipairs({ "setFramerate", "setOptionFramerate", "setMaxFps" }) do
		if try(function() core[fn](core, cap) return true end) then done[#done + 1] = fn end
	end
	say("cap " .. tostring(cap) .. " set through " .. table.concat(done, ","))
end

local function setVsync(v)
	if not v then return end
	local core = getCore()
	local done = {}
	for _, fn in ipairs({ "setVSync", "setOptionVSync", "setVsync" }) do
		if try(function() core[fn](core, v == "1") return true end) then done[#done + 1] = fn end
	end
	say("vsync " .. v .. " set through " .. table.concat(done, ","))
end

local function placeZombiesHere(ph)
	local p = getPlayer()
	if ph.zombies ~= 0 then
		local list = getCell():getZombieList()
		for i = list:size() - 1, 0, -1 do pcall(function() local z = list:get(i) z:removeFromWorld() z:removeFromSquare() end) end
	end
	if ph.zombies > 0 then
		local px, py, pz = math.floor(p:getX()), math.floor(p:getY()), math.floor(p:getZ())
		for k = 1, ph.zombies do
			local ang = (k / ph.zombies) * 2 * math.pi
			pcall(addZombiesInOutfit, px + math.floor(ph.ring * math.cos(ang)), py + math.floor(ph.ring * math.sin(ang)), pz,
				1, "Generic01", 0, false, false, false, false, false, false, 1.0)
		end
	end
end

local function startPhase(index)
	flushAll()
	local ph = cfg.phases[index]
	phaseName = ph.name
	phaseStartMs = getTimestampMs()
	setCap(ph.cap)
	setVsync(ph.vsync)
	-- zombies: removed now, placed SPAWN_DELAY_S later (a zombie removed and made again in one step is not seen again by the client)
	if ph.zombies ~= 0 then
		if cfg.mode == "solo" then placeZombiesHere({ zombies = -1 }) else sendClientCommand(getPlayer(), MODULE, "clear", {}) end
		spawnAtMs = ph.zombies > 0 and phaseStartMs + SPAWN_DELAY_S * 1000 or nil
	end
	local core = getCore()
	local cap = try(function() return core:getOptionFramerate() end) or try(function() return core:getFramerate() end)
	local vs = try(function() return core:getOptionVSync() end)
	writeLine('{"kind":"phase","name":' .. jstr(ph.name) .. ',"index":' .. index .. ',"ms":' .. phaseStartMs .. ',"seconds":' .. ph.seconds
		.. ',"zombies":' .. ph.zombies .. ',"cap_now":' .. jstr(cap) .. ',"vsync_now":' .. jstr(vs) .. "}")
	say("phase " .. ph.name)
end

local function prepareWorld(p)
	pcall(function() p:setGodMod(true) end)
	pcall(function() getCore():setShowYourUsername(false) end)
	pcall(function() p:setNoClip(false) end)
end

local function onBoot()
	local p = getPlayer()
	if not inGame or frame - gameStartFrame < BOOT_FRAMES or not p then return end
	if #cfg.phases == 0 then say("no config") state = "done" return end
	if cfg.discover then discover() end
	prepareWorld(p)
	if cfg.zspeed and cfg.mode == "solo" then
		pcall(function() getSandboxOptions():set("ZombieLore.Speed", cfg.zspeed) getSandboxOptions():applySettings() end)
	end
	for _, name in ipairs(STAMPED) do stamps[name], firstIdx[name] = {}, 1 end
	local gt = getGameTime()
	writeLine('{"kind":"world","ms":' .. getTimestampMs() .. ',"x":' .. string.format("%.2f", p:getX()) .. ',"y":' .. string.format("%.2f", p:getY())
		.. ',"age":' .. numOrNull(try(function() return gt:getWorldAgeHours() end)) .. ',"phases":' .. #cfg.phases .. "}")
	phaseIndex = 1
	state = "run"
	startPhase(1)
end

local function onRunFrame()
	local now = getTimestampMs()
	if now - lastSecMs >= 1000 then
		lastSecMs = now
		local ok, err = pcall(sample)
		if not ok then writeLine('{"kind":"error","where":"sample","message":' .. jstr(err) .. "}") end
	end
	local ph = cfg.phases[phaseIndex]
	if spawnAtMs and now >= spawnAtMs then
		spawnAtMs = nil
		if cfg.mode == "solo" then placeZombiesHere(ph)
		else sendClientCommand(getPlayer(), MODULE, "spawn", { n = ph.zombies, ring = ph.ring }) end
	end
	if now - phaseStartMs >= ph.seconds * 1000 then
		if phaseIndex < #cfg.phases then
			phaseIndex = phaseIndex + 1
			startPhase(phaseIndex)
		else
			flushAll()
			writeLine('{"kind":"end","ms":' .. now .. "}")
			state = "done"
		end
	end
end

-- ---------------------------------------------------------------- creation screens (same mechanism as pzr_screens)
local SCREEN_PRESS_FIRST, SCREEN_PRESS_REPEAT = 60, 300
local screenSeen = {}
local function advanceScreen(name, screen)
	if not (screen and screen.getIsVisible and screen:getIsVisible()) then screenSeen[name] = nil return end
	screenSeen[name] = screenSeen[name] or frame
	if (frame - screenSeen[name]) % SCREEN_PRESS_REPEAT == SCREEN_PRESS_FIRST then
		say(name .. " screen: pressing NEXT")
		screen:onOptionMouseDown({ internal = "NEXT" })
	end
end

local soloStarted, menuFrames = false, 0
local function startSolo()
	local ms = MainScreen and MainScreen.instance
	if not (ms and ms.soloScreen and ms.soloScreen.panels and ActiveMods) then return end
	soloStarted = true
	local ok, err = pcall(function()
		ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
		ms.soloScreen:setVisible(true)
		ms.soloScreen:onItemClick(ms.soloScreen.panels[1], 0, 0)
		ms.soloScreen:clickPlay()
	end)
	say("solo start " .. tostring(ok) .. " " .. tostring(err))
end

local function visibleScreens()
	local names = {}
	local ms = MainScreen and MainScreen.instance
	if not ms then return names end
	for k, v in pairs(ms) do
		if type(v) == "table" and v.getIsVisible and pcall(v.getIsVisible, v) and v:getIsVisible() then names[#names + 1] = tostring(k) end
	end
	table.sort(names)
	return names
end

local function advanceCreationScreens()
	if inGame then return end
	local main = MainScreen and MainScreen.instance
	if cfg.mode == "solo" then
		menuFrames = menuFrames + 1
		if not soloStarted and menuFrames > 400 and main then startSolo() end
		if frame % 300 == 0 then say("visible screens: " .. table.concat(visibleScreens(), ",")) end
		advanceScreen("world", WorldSelect and WorldSelect.instance)
		if main and main.sandOptions and main.sandOptions.getIsVisible and main.sandOptions:getIsVisible()
			and (frame - (screenSeen.sand or frame)) % SCREEN_PRESS_REPEAT == SCREEN_PRESS_FIRST then
			screenSeen.sand = screenSeen.sand or frame
			say("sandbox options: pressing PLAY")
			pcall(function() main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) end)
		end
	end
	advanceScreen("spawn", MapSpawnSelect and MapSpawnSelect.instance)
	advanceScreen("occupation", main and main.charCreationProfession)
	advanceScreen("appearance", main and main.charCreationMain)
end

local function onRenderStep()
	frame = frame + 1
	advanceCreationScreens()
	if frame % 600 == 0 then say("heartbeat state=" .. state .. " inGame=" .. tostring(inGame)) end
	if state == "boot" then
		local ok, err = pcall(onBoot)
		if not ok then say("boot error " .. tostring(err)) writeLine('{"kind":"error","where":"boot","message":' .. jstr(err) .. "}") state = "done" end
	elseif state == "run" then
		local ok, err = pcall(onRunFrame)
		if not ok then writeLine('{"kind":"error","where":"run","message":' .. jstr(err) .. "}") state = "done" end
	end
end

local function hook(name, handler)
	local ev = Events and Events[name]
	if not ev or not ev.Add then return false end
	return pcall(function() ev.Add(handler) end)
end

for _, name in ipairs(STAMPED) do
	stamps[name], firstIdx[name] = {}, 1
	hook(name, function() if state == "run" then onStamped(name) end end)
end
for _, name in ipairs(COUNTED) do
	hook(name, function() if state == "run" then calls[name] = (calls[name] or 0) + 1 end end)
end
readConfig()
Events.OnRenderTick.Add(onRenderStep)
Events.OnServerCommand.Add(function(module, command, args)
	if module == MODULE then
		serverReplies[#serverReplies + 1] = command
		writeLine('{"kind":"server_reply","ms":' .. getTimestampMs() .. ',"command":' .. jstr(command) .. ',"ph":' .. jstr(phaseName) .. "}")
	end
end)
Events.OnGameStart.Add(function() inGame = true gameStartFrame = frame say("OnGameStart") end)
say("loaded")
