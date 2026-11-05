-- pzr benchmark probe: records the server's tick timeline and runs a scenario's fixed per-tick workload (tools/bench/).
-- Written for this project; it uses only the public Lua API, so a future engine can run the same file.
-- Inert unless <cachedir>/Lua/pzr_bench_scenario.txt exists, so it does nothing in the parity scenarios that load the
-- whole oracle mod folder.
--
-- Why the workloads are Lua-driven: on the stock server with nobody connected no map chunk is ever loaded (measured:
-- squares stay nil, addZombiesInOutfit places nothing, a player object made in Lua loads nothing, virtual zombies
-- added with addVirtualZombie cost nothing visible), so scenarios that need a loaded world need a connected player.
--
-- Config (key=value lines): id, flush_every (ticks per output batch), workload, plus the workload's keys:
--   workload = none                     no work: the idle server
--   workload = containers               build `containers` standalone containers holding `items_per_container` items of
--                                       `item_type`, then every tick walk `touch_containers` of them in turn (round
--                                       robin), summing each item's weight and the container's content weight
--   workload = compute                  every tick run `compute_iterations` steps of integer table arithmetic and a
--                                       short string build (pure Lua, no engine calls)
--   workload = observe                  no work: only the census below (scenarios that run with connected bots)
--   setup_timeout_ticks                 give up on the setup after this many ticks
--   census_every                        every this many ticks write a `census` line (0 or absent: none)
-- Output (<cachedir>/Lua/pzr_bench_out.txt, JSON lines):
--   start   server started, config seen
--   ready   setup finished: what exists now
--   ticks   a batch: first (tick number of the first entry), t (wall ms of each tick, taken at the start of the
--           tick's Lua event), units (workload units done so far), checksum (sum of what the workload computed,
--           to show the work ran identically)
--   census  what the world holds now: players (online players), zombies (the cell's zombie list), chunks (of the 9 by 9
--           chunk block around each online player, how many have a square at their middle tile: the loaded ones),
--           player positions
--   error   a Lua error in the mod
local OUT = "pzr_bench_out.txt"
local CFG = "pzr_bench_scenario.txt"
local CONTAINERS_PER_SETUP_TICK = 50

local cfg = nil
local state = { n = 0, phase = "off", setupTicks = 0, units = 0, checksum = 0, cursor = 0 }
local buf = { t = {}, firstN = 1 }
local containers = {}
local acc = {}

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

local function num(key, default)
    return tonumber(cfg[key]) or default
end

local function writeLine(s)
    local w = getFileWriter(OUT, true, true)
    if not w then return end
    w:write(s .. "\n")
    w:close()
end

local function jsonStr(s)
    return '"' .. string.gsub(tostring(s), '[%c"\\]', function(c) return string.format("\\u%04x", string.byte(c)) end) .. '"'
end

local function fail(where, err)
    writeLine('{"kind":"error","where":' .. jsonStr(where) .. ',"message":' .. jsonStr(err) .. "}")
    state.phase = "failed"
end

-- ---------------------------------------------------------------- workloads

local function setupContainers()
    local want, perContainer = num("containers", 0), num("items_per_container", 0)
    local itemType = cfg.item_type or "Base.Nails"
    local batch = math.min(CONTAINERS_PER_SETUP_TICK, want - #containers)
    for _ = 1, batch do
        local c = ItemContainer.new()
        for _ = 1, perContainer do c:AddItem(itemType) end
        containers[#containers + 1] = c
    end
    return #containers >= want
end

local function containersWorkload()
    local touch = num("touch_containers", 10)
    for _ = 1, touch do
        state.cursor = state.cursor % #containers + 1
        local c = containers[state.cursor]
        local items = c:getItems()
        local weight = 0
        for j = 0, items:size() - 1 do weight = weight + items:get(j):getWeight() end
        state.checksum = state.checksum + weight + c:getContentsWeight()
        state.units = state.units + 1
    end
end

local function computeWorkload()
    local n = num("compute_iterations", 20000)
    for i = 1, n do
        local slot = i % 128 + 1
        acc[slot] = ((acc[slot] or 0) + i * i) % 1000003
    end
    local s = ""
    for i = 1, 50 do s = s .. tostring(acc[i] or 0) end
    state.checksum = (state.checksum + #s) % 1000003
    state.units = state.units + n
end

local function setupStep()
    if cfg.workload == "containers" then return setupContainers() end
    return true
end

local function tickWorkload()
    if cfg.workload == "containers" then containersWorkload()
    elseif cfg.workload == "compute" then computeWorkload() end
end

-- ---------------------------------------------------------------- census (for scenarios with bots)

local CENSUS_RADIUS_CHUNKS = 4
local CHUNK_TILES = 8

local function loadedChunksAround(x, y)
    local cx, cy = math.floor(x / CHUNK_TILES), math.floor(y / CHUNK_TILES)
    local cell, n = getCell(), 0
    for dx = -CENSUS_RADIUS_CHUNKS, CENSUS_RADIUS_CHUNKS do
        for dy = -CENSUS_RADIUS_CHUNKS, CENSUS_RADIUS_CHUNKS do
            local sq = cell:getGridSquare((cx + dx) * CHUNK_TILES + CHUNK_TILES / 2, (cy + dy) * CHUNK_TILES + CHUNK_TILES / 2, 0)
            if sq then n = n + 1 end
        end
    end
    return n
end

local function census()
    local players = getOnlinePlayers()
    local chunks, where = 0, {}
    for i = 0, players:size() - 1 do
        local p = players:get(i)
        chunks = chunks + loadedChunksAround(p:getX(), p:getY())
        where[#where + 1] = string.format("[%.1f,%.1f]", p:getX(), p:getY())
    end
    writeLine('{"kind":"census","tick":' .. state.n .. ',"ms":' .. tostring(getTimestampMs()) .. ',"players":' .. players:size()
        .. ',"zombies":' .. getCell():getZombieList():size() .. ',"chunks":' .. chunks
        .. ',"positions":[' .. table.concat(where, ",") .. "]}")
end

-- ---------------------------------------------------------------- tick recording

local function flush()
    if #buf.t == 0 then return end
    writeLine('{"kind":"ticks","first":' .. buf.firstN .. ',"t":[' .. table.concat(buf.t, ",") .. '],"units":'
        .. string.format("%d", state.units)
        .. ',"checksum":' .. string.format("%.3f", state.checksum) .. "}")
    buf.t = {}
    buf.firstN = state.n + 1
end

local function record()
    buf.t[#buf.t + 1] = getTimestampMs()
end

local function onTickAlways()
    if state.phase == "off" or state.phase == "failed" then return end
    state.n = state.n + 1
    if state.phase == "setup" then
        state.setupTicks = state.setupTicks + 1
        local ok, done = pcall(setupStep)
        if not ok then fail("setup", done) return end
        if done then
            writeLine('{"kind":"ready","tick":' .. state.n .. ',"ms":' .. tostring(getTimestampMs())
                .. ',"containers":' .. #containers .. "}")
            buf.firstN = state.n + 1
            state.phase = "run"
        elseif state.setupTicks > num("setup_timeout_ticks", 3000) then
            fail("setup", "timeout after " .. state.setupTicks .. " ticks")
        end
        return
    end
    record()
    local ok, err = pcall(tickWorkload)
    if not ok then fail("workload", err) return end
    local every = num("census_every", 0)
    if every > 0 and state.n % every == 0 then
        local okc, errc = pcall(census)
        if not okc then fail("census", errc) return end
    end
    if #buf.t >= num("flush_every", 20) then flush() end
end

Events.OnServerStarted.Add(function()
    cfg = readConfig()
    if not cfg then return end
    state.phase = "setup"
    writeLine('{"kind":"start","scenario":' .. jsonStr(cfg.id or "?") .. ',"ms":' .. tostring(getTimestampMs()) .. "}")
end)
Events.OnTickEvenPaused.Add(onTickAlways)
