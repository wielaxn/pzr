-- pzr oracle probe: writes one JSON line per sample to <cachedir>/Lua/pzr_oracle_out.txt.
-- Settings come from <cachedir>/Lua/pzr_oracle_scenario.txt (key=value lines):
--   id, every_ticks, samples, tick_rate, region (scenario world_region: x0,x1,y0,y1,z0,z1)
local OUT = "pzr_oracle_out.txt"
local CFG = "pzr_oracle_scenario.txt"

local cfg = { id = "unset", every_ticks = 100, samples = 5, tick_rate = "0" }
local state = { n = 0, ticks = 0, ptick = 0, done = false }
local mapDumpState = nil   -- scenario map_dump: the chunk sampler while it runs (PzrMapDump.step)
local stepMapDump          -- defined with the map_dump scenario below
local regionState = nil    -- scenario world_region: the chunk loader while it runs (PzrRegionDump.step)
local stepRegionDump       -- defined with the world_region scenario below

local function readConfig()
    local r = getFileReader(CFG, false)
    if not r then return false end
    local line = r:readLine()
    while line do
        local k, v = string.match(line, "^%s*([%w_]+)%s*=%s*(.-)%s*$")
        if k then cfg[k] = v end
        line = r:readLine()
    end
    r:close()
    cfg.every_ticks = tonumber(cfg.every_ticks) or 100
    cfg.samples = tonumber(cfg.samples) or 5
    return true
end

local function writeLine(s)
    local w = getFileWriter(OUT, true, true)
    if not w then return false end
    w:write(s .. "\n")
    w:close()
    return true
end

local function field(name, fn)
    local ok, v = pcall(fn)
    if ok and v ~= nil then return v end
    return nil
end

local function sample(kind, extra)
    local t = getGameTime()
    local parts = {
        '"scenario":"' .. cfg.id .. '"',
        '"kind":"' .. kind .. '"',
        '"sample":' .. state.n,
        '"ticks":' .. state.ticks,
        '"ptick":' .. state.ptick,
        '"ms":' .. tostring(getTimestampMs()),
        '"year":' .. t:getYear(),
        '"month":' .. t:getMonth(),
        '"day":' .. t:getDay(),
        '"hour":' .. string.format("%.4f", t:getTimeOfDay()),
    }
    local z = field("zombies", function() return getCell():getZombieList():size() end)
    if z ~= nil then parts[#parts + 1] = '"zombies":' .. z end
    if extra then parts[#parts + 1] = extra end
    state.n = state.n + 1
    writeLine("{" .. table.concat(parts, ",") .. "}")
end

local function onTick()
    state.ticks = state.ticks + 1
end

-- Sampling is driven by the always-firing event; "ticks" counts the normal tick event alongside it.
local function onTickAlways()
    if mapDumpState then stepMapDump() return end
    if regionState then stepRegionDump() return end
    if state.done then return end
    if cfg.id == "luavm" or cfg.id == "items_dump" or cfg.id == "items_dump_inst" or cfg.id == "recipes_dump"
        or cfg.id == "fluids_dump" or cfg.id == "scripts_dump" or cfg.id == "explore" or cfg.id == "tiles_dump" or cfg.id == "map_dump"
        or cfg.id == "map_dump_basements" or cfg.id == "map_basements" or cfg.id == "world_region"
        or cfg.id == "api_dump" or cfg.id == "api_signatures" or cfg.id == "lua_globals" or cfg.id == "lua_values" then return end
    state.ptick = state.ptick + 1
    if state.ptick % cfg.every_ticks == 0 then
        sample("tick")
        if state.n >= cfg.samples + 1 then
            state.done = true
            sample("end")
        end
    end
end

-- Scenario "luavm": run the Lua VM probe battery (PzrLuaVm.lua) and report the load order of the marker files.
local function runLuaVm()
    local n, last = 0, 0
    local function emit(i, name, text)
        n = n + 1
        last = i
        writeLine(PzrLuaVm.jsonLine(cfg.id, i, name, text))
    end
    local from = 1
    while from <= PzrLuaVm.count() do
        local ok, err = pcall(PzrLuaVm.run, emit, from)
        if ok then break end
        -- the probe after the last emitted one took the host down; record it and carry on after it
        emit(last + 1, PzrLuaVm.name(last + 1), "host-abort: " .. tostring(err))
        from = last + 1
    end
    local log = PzrOrderLog or {}
    for i, entry in ipairs(log) do
        writeLine('{"scenario":"' .. cfg.id .. '","kind":"order","sample":' .. i .. ',"entry":'
            .. PzrLuaVm.jsonString(entry) .. "}")
    end
    for _, k in ipairs({ "S", "V" }) do
        writeLine('{"scenario":"' .. cfg.id .. '","kind":"seen","root":"' .. k .. '","value":'
            .. PzrLuaVm.jsonString((PzrOrderSeen or {})[k] or "unset") .. "}")
    end
    sample("end", '"probes":' .. n .. ',"order_entries":' .. #log)
end

-- Scenarios "items_dump" and "items_dump_inst": every item the script manager knows, one JSON line each (PzrItemsDump.lua).
local function runItemsDump()
    local n = PzrItemsDump.run(function(line) writeLine(line) end, cfg.id, cfg.id == "items_dump_inst")
    sample("end", '"items":' .. n)
end

-- Scenario "recipes_dump": every craft recipe and the recipe-derived values of every item (PzrRecipesDump.lua).
local function runRecipesDump()
    local recipes, items = PzrRecipesDump.run(function(line) writeLine(line) end, cfg.id)
    sample("end", '"recipes":' .. recipes .. ',"items":' .. items)
end

-- Scenario "fluids_dump": every fluid definition, fluid and energy definition (PzrFluidsDump.lua).
local function runFluidsDump()
    local scripts, fluids, energies = PzrFluidsDump.run(function(line) writeLine(line) end, cfg.id)
    sample("end", '"fluid_scripts":' .. scripts .. ',"fluids":' .. fluids .. ',"energy_scripts":' .. energies)
end

-- Scenario "scripts_dump": evolved recipes, fixings, timed actions, ... one line per script object (PzrScriptsDump.lua).
local function runScriptsDump()
    local counts = PzrScriptsDump.run(function(line) writeLine(line) end, cfg.id)
    sample("end", '"counts":' .. counts)
end

-- Scenario "tiles_dump": every sprite the sprite manager holds, with its properties and flags (PzrTilesDump.lua).
local function runTilesDump()
    local sprites = PzrTilesDump.run(function(line) writeLine(line) end, cfg.id)
    sample("end", '"sprites":' .. sprites)
end

-- Scenario "map_dump": meta grid cells, buildings, rooms and the squares of sampled chunks (PzrMapDump.lua).
local function runMapDump()
    mapDumpState = PzrMapDump.start(function(line) writeLine(line) end, cfg.id)
end

function stepMapDump()
    local ok, done = pcall(PzrMapDump.step, mapDumpState, 10)
    if not ok then
        writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(done)) .. "}")
        done = true
    end
    if done then
        local c = mapDumpState.counts
        mapDumpState = nil
        state.done = true
        sample("end", '"cells":' .. c.cell .. ',"buildings":' .. c.building .. ',"rooms":' .. c.room
            .. ',"chunks":' .. c.chunk .. ',"squares":' .. c.square)
    end
end

-- Scenario "world_region": the squares of a box of the map in the world snapshot format (PzrRegionDump.lua).
-- The box comes from the scenario file line region=x0,x1,y0,y1,z0,z1 (inclusive).
local function runRegionDump()
    regionState = PzrRegionDump.start(function(line) writeLine(line) end, cfg.id, cfg.region)
end

function stepRegionDump()
    local ok, done = pcall(PzrRegionDump.step, regionState, 4)
    if not ok then
        writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(done)) .. "}")
        done = true
    end
    if done then
        local counts = ok and PzrRegionDump.finish(regionState) or { squares = 0, empty = 0, characters = 0, chunk_errors = 0 }
        regionState = nil
        state.done = true
        sample("end", '"squares":' .. counts.squares .. ',"empty_squares":' .. counts.empty .. ',"characters":' .. counts.characters
            .. ',"chunk_errors":' .. counts.chunk_errors)
    end
end

-- Scenario "explore": runs the Lua text in <cachedir>/Lua/pzr_probe.lua with `emit(table)` writing JSON lines.
-- A development aid for spec writers; its output is not a golden run.
local function runExplore()
    local r = getFileReader("pzr_probe.lua", false)
    local lines = {}
    if r then
        local line = r:readLine()
        while line do lines[#lines + 1] = line; line = r:readLine() end
        r:close()
    end
    local fn, err = loadstring(table.concat(lines, "\n"))
    if not fn then
        writeLine('{"scenario":"explore","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(err)) .. "}")
    else
        local ok, e = pcall(fn, function(text) writeLine('{"scenario":"explore","kind":"out","text":'
            .. PzrItemsDump.jsonString(tostring(text)) .. "}") end)
        if not ok then
            writeLine('{"scenario":"explore","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(e)) .. "}")
        end
    end
    sample("end")
end

-- Scenarios "api_dump", "api_signatures" and "lua_globals": the Lua-visible API and the Lua globals (PzrApiDump.lua).
local API_RUNNERS = { api_dump = "runSurface", api_signatures = "runSignatures", lua_globals = "runGlobals", lua_values = "runValues" }
local function runApiDump()
    local extra = PzrApiDump[API_RUNNERS[cfg.id]](function(line) writeLine(line) end, cfg.id)
    sample("end", extra)
end

Events.OnServerStarted.Add(function()
    readConfig()
    sample("start")
    if API_RUNNERS[cfg.id] then
        local ok, err = pcall(runApiDump)
        if not ok then
            writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(err)) .. "}")
            sample("end", '"failed":true')
        end
        state.done = true
    end
    if cfg.id == "items_dump" or cfg.id == "items_dump_inst" then
        local ok, err = pcall(runItemsDump)
        if not ok then
            writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(err)) .. "}")
            sample("end", '"items":0')
        end
        state.done = true
    elseif cfg.id == "recipes_dump" then
        local ok, err = pcall(runRecipesDump)
        if not ok then
            writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(err)) .. "}")
            sample("end", '"recipes":0,"items":0')
        end
        state.done = true
    elseif cfg.id == "fluids_dump" then
        local ok, err = pcall(runFluidsDump)
        if not ok then
            writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(err)) .. "}")
            sample("end", '"fluid_scripts":0,"fluids":0,"energy_scripts":0')
        end
        state.done = true
    elseif cfg.id == "scripts_dump" then
        local ok, err = pcall(runScriptsDump)
        if not ok then
            writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(err)) .. "}")
            sample("end", '"counts":{}')
        end
        state.done = true
    elseif cfg.id == "tiles_dump" then
        local ok, err = pcall(runTilesDump)
        if not ok then
            writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(err)) .. "}")
            sample("end", '"sprites":0')
        end
        state.done = true
    elseif cfg.id == "map_dump" or cfg.id == "map_dump_basements" or cfg.id == "map_basements" then
        local ok, err = pcall(runMapDump)
        if not ok then
            writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(err)) .. "}")
            sample("end", '"cells":0,"buildings":0,"rooms":0,"chunks":0,"squares":0')
            state.done = true
        end
    elseif cfg.id == "world_region" then
        local ok, err = pcall(runRegionDump)
        if not ok then
            writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrItemsDump.jsonString(tostring(err)) .. "}")
            sample("end", '"squares":0,"empty_squares":0,"characters":0,"chunk_errors":0')
            state.done = true
        end
    elseif cfg.id == "explore" then
        pcall(runExplore)
        state.done = true
    end
    if cfg.id == "luavm" then
        local ok, err = pcall(runLuaVm)
        if not ok then
            writeLine('{"scenario":"' .. cfg.id .. '","kind":"error","message":' .. PzrLuaVm.jsonString(tostring(err)) .. "}")
            sample("end", '"probes":0,"order_entries":0')
        end
        state.done = true
    end
end)
Events.OnTick.Add(onTick)
Events.OnTickEvenPaused.Add(onTickAlways)
