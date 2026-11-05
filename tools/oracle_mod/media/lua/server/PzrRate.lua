-- pzr update-rate probe: stamps the server's tick events with the wall clock and samples the game clock once a wall second
-- (tools/bench/rates.py). Written for this project; public Lua API only. Inert unless <cachedir>/Lua/pzr_rate_scenario.txt exists.
--
-- Config (key=value lines): id, flush_every (stamps per batch), zombies (spawn this many near each online player once its
-- chunks are loaded), zombie_ring (tiles from the player, default 8), sleep (1: ask the server's player objects to sleep
-- once; hold: ask again on every update; an experiment), burn_ms (busy wait in every update), stall_ms and stall_every (a busy
-- wait of stall_ms once every stall_every updates), log_every (print a log line every this many updates).
-- Output <cachedir>/Lua/pzr_rate_out.txt, JSON lines:
--   start   events the probe could hook, events the Events table lists, getters that answered
--   stamps  ev (event name), t (wall ms of each call, 1 ms resolution), first (index of the first call)
--   tf      the game's own per-update frame-time multiplier (v) and the world age in game hours (ag), one value per OnTickEvenPaused call (tf0 = index of the first)
--   sec     once per wall second: ms, calls (cumulative per event), age (world age in game hours), tod, mult, players, zombies,
--           and the zombie positions seen (zpos, first 6)
--   note    free text (spawn, sleep)
--   error   a Lua error
local OUT, CFG = "pzr_rate_out.txt", "pzr_rate_scenario.txt"

-- Events whose calls are counted. Stamped (every call recorded): STAMPED. Per-entity events are only counted.
local STAMPED = { "OnTick", "OnTickEvenPaused", "EveryOneMinute", "EveryTenMinutes", "EveryHours", "OnPostUpdate", "OnServerUpdate" }
local COUNTED = { "OnPlayerUpdate", "OnZombieUpdate", "OnObjectAboutToBeRemoved", "OnWeaponHitCharacter", "OnClimateTick", "OnThunder" }
local SAMPLE_EVERY_MS = 1000
local ZOMBIE_SPAWN_AFTER_SEC = 20

local cfg = nil
local calls, stamps, stampFirst = {}, {}, {}
local tfBuf, agBuf, tfFirst, tfCount = {}, {}, 1, 0
local lastSecMs, secN = 0, 0
local spawned, sleepDone, startedAt = false, false, 0
local hooked = {}

local function readConfig()
    local ok, r = pcall(getFileReader, CFG, false)
    if not ok or not r then return nil end
    local c = {}
    local line = r:readLine()
    while line do
        local k, v = string.match(line, "^%s*([%w_]+)%s*=%s*(.-)%s*$")
        if k then c[k] = v end
        line = r:readLine()
    end
    r:close()
    return c
end

local function writeLine(s)
    local w = getFileWriter(OUT, true, true)
    if not w then return end
    w:write(s .. "\n")
    w:close()
end

local function jstr(s)
    return '"' .. string.gsub(tostring(s), '[%c"\\]', function(c) return string.format("\\u%04x", string.byte(c)) end) .. '"'
end

local function try(fn, ...)
    local ok, v = pcall(fn, ...)
    if ok then return v end
    return nil
end

local function flushStamps(name)
    local buf = stamps[name]
    if buf and #buf > 0 then
        writeLine('{"kind":"stamps","ev":"' .. name .. '","first":' .. stampFirst[name] .. ',"t":[' .. table.concat(buf, ",") .. "]}")
        stampFirst[name] = stampFirst[name] + #buf
        stamps[name] = {}
    end
end

local function flushTf()
    if #tfBuf > 0 then
        writeLine('{"kind":"tf","tf0":' .. tfFirst .. ',"v":[' .. table.concat(tfBuf, ",") .. '],"ag":[' .. table.concat(agBuf, ",") .. "]}")
        tfFirst = tfFirst + #tfBuf
        tfBuf, agBuf = {}, {}
    end
end

local function flushAll()
    for _, name in ipairs(STAMPED) do flushStamps(name) end
    flushTf()
end

local function thirtyFpsMultiplier(gt)
    return try(function() return gt:getThirtyFPSMultiplier() end)
end

local function onStamped(name)
    calls[name] = (calls[name] or 0) + 1
    local buf = stamps[name]
    buf[#buf + 1] = getTimestampMs()
    if name == "OnTickEvenPaused" then
        local m = thirtyFpsMultiplier(getGameTime())
        tfBuf[#tfBuf + 1] = m and string.format("%.4f", m) or "null"
        local age = try(function() return getGameTime():getWorldAgeHours() end)
        agBuf[#agBuf + 1] = age and string.format("%.9f", age) or "null"
    end
    if #buf >= (tonumber(cfg.flush_every) or 40) then
        flushStamps(name)
        if name == "OnTickEvenPaused" then flushTf() end
    end
end

-- ---------------------------------------------------------------- once-a-second sample

local function zombiePositions(list)
    local out = {}
    for i = 0, math.min(list:size(), 6) - 1 do
        local z = list:get(i)
        out[#out + 1] = string.format("[%.2f,%.2f]", z:getX(), z:getY())
    end
    return "[" .. table.concat(out, ",") .. "]"
end

local function callsJson()
    local parts = {}
    for _, name in ipairs(STAMPED) do parts[#parts + 1] = '"' .. name .. '":' .. (calls[name] or 0) end
    for _, name in ipairs(COUNTED) do parts[#parts + 1] = '"' .. name .. '":' .. (calls[name] or 0) end
    return "{" .. table.concat(parts, ",") .. "}"
end

local function sample()
    local gt = getGameTime()
    local players = try(getOnlinePlayers)
    local zl = try(function() return getCell():getZombieList() end)
    local mult = try(function() return gt:getMultiplier() end)
    local trueMult = try(function() return gt:getTrueMultiplier() end)
    local tod = try(function() return gt:getTimeOfDay() end)
    local age = try(function() return gt:getWorldAgeHours() end)
    secN = secN + 1
    if secN % 5 == 0 then flushAll() end
    writeLine('{"kind":"sec","n":' .. secN .. ',"ms":' .. getTimestampMs() .. ',"calls":' .. callsJson()
        .. ',"age":' .. (age and string.format("%.7f", age) or "null")
        .. ',"tod":' .. (tod and string.format("%.5f", tod) or "null")
        .. ',"mult":' .. (mult and string.format("%.4f", mult) or "null")
        .. ',"tmult":' .. (trueMult and string.format("%.4f", trueMult) or "null")
        .. ',"players":' .. (players and players:size() or 0)
        .. ',"zombies":' .. (zl and zl:size() or 0)
        .. ',"zpos":' .. (zl and zl:size() > 0 and zombiePositions(zl) or "[]") .. "}")
end

-- ---------------------------------------------------------------- experiments

local function spawnZombies()
    local players = try(getOnlinePlayers)
    if not players or players:size() == 0 then return end
    local want, ring = tonumber(cfg.zombies) or 0, tonumber(cfg.zombie_ring) or 8
    for i = 0, players:size() - 1 do
        local p = players:get(i)
        local px, py, pz = math.floor(p:getX()), math.floor(p:getY()), math.floor(p:getZ())
        local placed = 0
        for k = 1, want do
            local ang = (k / want) * 2 * math.pi
            local ok = pcall(addZombiesInOutfit, px + math.floor(ring * math.cos(ang)), py + math.floor(ring * math.sin(ang)), pz,
                1, "Generic01", 0, false, false, false, false, false, false, 1.0)
            if ok then placed = placed + 1 end
        end
        writeLine('{"kind":"note","what":"zombies_requested","player":' .. i .. ',"asked":' .. want .. ',"ok":' .. placed .. "}")
    end
    spawned = true
end

local function sleepPlayers()
    local players = try(getOnlinePlayers)
    if not players or players:size() == 0 then return end
    local n = 0
    for i = 0, players:size() - 1 do
        if pcall(function() players:get(i):setAsleep(true) end) then n = n + 1 end
    end
    writeLine('{"kind":"note","what":"asleep_requested","ok":' .. n .. "}")
    sleepDone = true
end

local function experiments(nowMs)
    local sinceStart = (nowMs - startedAt) / 1000
    if not spawned and (tonumber(cfg.zombies) or 0) > 0 and sinceStart > ZOMBIE_SPAWN_AFTER_SEC then
        local players = try(getOnlinePlayers)
        if players and players:size() > 0 then spawnZombies() end
    end
    if not sleepDone and (cfg.sleep == "1" or cfg.sleep == "hold") and sinceStart > ZOMBIE_SPAWN_AFTER_SEC + 20 then
        local players = try(getOnlinePlayers)
        if players and players:size() > 0 then sleepPlayers() end
    end
end

local function holdSleep()
    local players = try(getOnlinePlayers)
    if not players then return end
    for i = 0, players:size() - 1 do pcall(function() players:get(i):setAsleep(true) end) end
end

local function busyWait(ms)
    local t0 = getTimestampMs()
    while getTimestampMs() - t0 < ms do end
end

-- Artificial load: burn_ms of busy waiting in every update; stall_ms of it once every stall_every updates.
local function addLoad(n)
    local burn, stall, every = tonumber(cfg.burn_ms) or 0, tonumber(cfg.stall_ms) or 0, tonumber(cfg.stall_every) or 0
    if burn > 0 then busyWait(burn) end
    if stall > 0 and every > 0 and n % every == 0 then busyWait(stall) end
end

local function afterTick(name)
    if name ~= "OnTickEvenPaused" then return end
    addLoad(calls[name] or 0)
    if sleepDone and cfg.sleep == "hold" then holdSleep() end
    local now = getTimestampMs()
    local logEvery = tonumber(cfg.log_every) or 100
    if logEvery > 0 and (calls[name] or 0) % logEvery == 0 then
        print("[pzr_rate] n=" .. calls[name] .. " ms=" .. now)
    end
    if now - lastSecMs >= SAMPLE_EVERY_MS then
        lastSecMs = now
        local ok, err = pcall(sample)
        if not ok then writeLine('{"kind":"error","where":"sample","message":' .. jstr(err) .. "}") end
        local ok2, err2 = pcall(experiments, now)
        if not ok2 then writeLine('{"kind":"error","where":"experiments","message":' .. jstr(err2) .. "}") end
    end
end

-- ---------------------------------------------------------------- hooks

local function hook(name, handler)
    local ev = Events and Events[name]
    if not ev or not ev.Add then return false end
    local ok = pcall(function() ev.Add(handler) end)
    if not ok then ok = pcall(function() ev:Add(handler) end) end
    if ok then hooked[#hooked + 1] = name end
    return ok
end

Events.OnServerStarted.Add(function()
    cfg = readConfig()
    if not cfg then return end
    startedAt = getTimestampMs()
    for _, name in ipairs(STAMPED) do
        stamps[name], stampFirst[name] = {}, 1
        hook(name, function() onStamped(name) afterTick(name) end)
    end
    for _, name in ipairs(COUNTED) do
        hook(name, function() calls[name] = (calls[name] or 0) + 1 end)
    end
    local listed = {}
    pcall(function() for k in pairs(Events) do listed[#listed + 1] = tostring(k) end end)
    table.sort(listed)
    local getters = {}
    local gt = getGameTime()
    for _, g in ipairs({ "getThirtyFPSMultiplier", "getMultiplier", "getTrueMultiplier", "getWorldAgeHours", "getTimeOfDay" }) do
        if try(function() return gt[g](gt) end) ~= nil then getters[#getters + 1] = g end
    end
    writeLine('{"kind":"start","ms":' .. getTimestampMs() .. ',"id":' .. jstr(cfg.id or "?") .. ',"hooked":' .. "[" ..
        table.concat((function() local t = {} for i, n in ipairs(hooked) do t[i] = jstr(n) end return t end)(), ",") .. "]"
        .. ',"listed":' .. "[" .. table.concat((function() local t = {} for i, n in ipairs(listed) do t[i] = jstr(n) end return t end)(), ",") .. "]"
        .. ',"getters":' .. "[" .. table.concat((function() local t = {} for i, n in ipairs(getters) do t[i] = jstr(n) end return t end)(), ",") .. "]}")
end)
