-- pzr sim oracle driver: runs a Lua script step by step inside the stock dedicated server and writes JSON lines.
-- Written for this project (spec/sim/oracle-capabilities.md). Inert unless <cachedir>/Lua/pzr_sim_cfg.txt exists.
--
-- Files in <cachedir>/Lua/:
--   pzr_sim_cfg.txt     key=value lines: id, need_player (1: wait for a connected player and its loaded square first),
--                       timeout_ticks (give up after this many server updates, default 6000)
--   pzr_sim_script.lua  the script: a chunk that receives `ctx` and may call ctx.tick(n) to let n server updates pass.
--                       It runs as a coroutine, one resume per update.
--   pzr_sim_out.txt     output, JSON lines: {"kind":"start"}, whatever ctx.emit writes, {"kind":"end"} or {"kind":"error"}
-- ctx:
--   ctx.emit(table)          write one JSON line (keys sorted, numbers as the engine prints them)
--   ctx.tick(n)              yield for n server updates (default 1)
--   ctx.ticks()              server updates since the script started
--   ctx.ms()                 wall clock, milliseconds (1 ms resolution)
--   ctx.player()             first online player, or nil
--   ctx.read_lines(name)     the lines of a file in the cache Lua folder, or nil
--   ctx.cfg                  the cfg table
local OUT = "pzr_sim_out.txt"
local CFG = "pzr_sim_cfg.txt"
local SCRIPT = "pzr_sim_script.lua"
local DEFAULT_TIMEOUT_TICKS = 6000

local cfg, co, phase = nil, nil, "off"
local n, waitLeft, waitedTicks = 0, 0, 0

local function readLines(name)
    local ok, r = pcall(getFileReader, name, false)
    if not ok or not r then return nil end
    local lines = {}
    local line = r:readLine()
    while line do lines[#lines + 1] = line; line = r:readLine() end
    r:close()
    return lines
end

local function writeLine(s)
    local w = getFileWriter(OUT, true, true)
    if not w then return end
    w:write(s .. "\n")
    w:close()
end

local function jsonString(s)
    return '"' .. string.gsub(tostring(s), '[%c"\\]', function(c)
        if c == '"' then return '\\"' elseif c == "\\" then return "\\\\" end
        return string.format("\\u%04x", string.byte(c))
    end) .. '"'
end

local function isArray(t)
    local count = 0
    for _ in pairs(t) do count = count + 1 end
    return count == #t
end

local function encode(v)
    local tv = type(v)
    if tv == "nil" then return "null"
    elseif tv == "boolean" then return v and "true" or "false"
    elseif tv == "number" then
        if v ~= v or v == math.huge or v == -math.huge then return jsonString(tostring(v)) end
        if v == math.floor(v) and math.abs(v) < 1e15 then return string.format("%d", v) end
        return string.format("%.17g", v)
    elseif tv == "string" then return jsonString(v)
    elseif tv == "table" then
        if v.__nil then return "null" end
        local parts = {}
        if isArray(v) then
            for i = 1, #v do parts[#parts + 1] = encode(v[i]) end
            return "[" .. table.concat(parts, ",") .. "]"
        end
        local keys = {}
        for k in pairs(v) do keys[#keys + 1] = tostring(k) end
        table.sort(keys)
        for _, k in ipairs(keys) do
            local val = v[k]
            if val == nil then val = v[tonumber(k)] end
            parts[#parts + 1] = jsonString(k) .. ":" .. encode(val)
        end
        return "{" .. table.concat(parts, ",") .. "}"
    end
    return jsonString(tostring(v))
end

local function firstPlayer()
    local list = getOnlinePlayers()
    if list and list:size() > 0 then return list:get(0) end
    return nil
end

local ctx = {}
function ctx.emit(t) writeLine(encode(t)) end
function ctx.tick(count) waitLeft = (count or 1) - 1; coroutine.yield() end
function ctx.ticks() return n end
function ctx.ms() return getTimestampMs() end
function ctx.player() return firstPlayer() end
function ctx.encode(v) return encode(v) end
function ctx.read_lines(name) return readLines(name) end

local function playerWorldReady()
    local p = firstPlayer()
    if not p then return false end
    local sq = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), 0)
    return sq ~= nil
end

local function fail(where, err)
    writeLine('{"kind":"error","where":' .. jsonString(where) .. ',"message":' .. jsonString(err) .. "}")
    phase = "failed"
end

local function start()
    local text = readLines(SCRIPT)
    if not text then return fail("script", "no script file") end
    local fn, err = loadstring(table.concat(text, "\n"))
    if not fn then return fail("compile", err) end
    co = coroutine.create(function() return fn(ctx) end)
    phase = "run"
    ctx.started_ms = getTimestampMs()
    writeLine('{"kind":"start","id":' .. jsonString(cfg.id or "?") .. ',"ms":' .. tostring(getTimestampMs()) .. "}")
end

local function onTick()
    if phase == "off" or phase == "failed" or phase == "done" then return end
    n = n + 1
    if phase == "wait_player" then
        waitedTicks = waitedTicks + 1
        if playerWorldReady() then
            writeLine('{"kind":"ready","tick":' .. n .. ',"waited_ticks":' .. waitedTicks .. "}")
            n = 0
            start()
        elseif waitedTicks > (tonumber(cfg.wait_player_ticks) or 12000) then
            fail("wait_player", "no player with a loaded square after " .. waitedTicks .. " updates")
        end
        return
    end
    if phase ~= "run" then return end
    if waitLeft > 0 then waitLeft = waitLeft - 1 return end
    local ok, err = coroutine.resume(co)
    if not ok then return fail("script", tostring(err)) end
    if coroutine.status(co) == "dead" then
        writeLine('{"kind":"end","ticks":' .. n .. ',"ms":' .. tostring(getTimestampMs()) .. "}")
        phase = "done"
    elseif n > (tonumber(cfg.timeout_ticks) or DEFAULT_TIMEOUT_TICKS) then
        fail("timeout", "script still running after " .. n .. " updates")
    end
end

Events.OnServerStarted.Add(function()
    local lines = readLines(CFG)
    if not lines then return end
    cfg = {}
    for _, line in ipairs(lines) do
        local k, v = string.match(line, "^%s*([%w_]+)%s*=%s*(.-)%s*$")
        if k then cfg[k] = v end
    end
    ctx.cfg = cfg
    if cfg.need_player == "1" then
        phase = "wait_player"
    else
        start()
    end
end)
Events.OnTickEvenPaused.Add(onTick)
