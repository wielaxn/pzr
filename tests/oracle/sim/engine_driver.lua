-- Engine driver of the sim runner: stands in for the oracle's driver mod (tools/oracle_mod/media/lua/server/PzrSim.lua) so the sim runner Lua
-- (tests/oracle/sim/runner/) runs unchanged on our engine. It gives the runner its `ctx` and writes each emitted table as
-- one JSON line through the host function `emit`.
local runner_source, cases_source, bot_x, bot_y, emit = ...

local function json_string(s)
    return '"' .. string.gsub(tostring(s), '[%c"\\]', function(c)
        if c == '"' then return '\\"' elseif c == "\\" then return "\\\\" end
        return string.format("\\u%04x", string.byte(c))
    end) .. '"'
end

local function is_array(t)
    local count = 0
    for _ in pairs(t) do count = count + 1 end
    return count == #t
end

local function encode(v)
    local tv = type(v)
    if tv == "nil" then return "null"
    elseif tv == "boolean" then return v and "true" or "false"
    elseif tv == "number" then
        if v ~= v or v == math.huge or v == -math.huge then return json_string(tostring(v)) end
        if v == math.floor(v) and math.abs(v) < 1e15 then return string.format("%d", v) end
        return string.format("%.17g", v)
    elseif tv == "string" then return json_string(v)
    elseif tv == "table" then
        if v.__nil then return "null" end
        local parts = {}
        if is_array(v) then
            for i = 1, #v do parts[#parts + 1] = encode(v[i]) end
            return "[" .. table.concat(parts, ",") .. "]"
        end
        local keys = {}
        for k in pairs(v) do keys[#keys + 1] = tostring(k) end
        table.sort(keys)
        for _, k in ipairs(keys) do
            local val = v[k]
            if val == nil then val = v[tonumber(k)] end
            parts[#parts + 1] = json_string(k) .. ":" .. encode(val)
        end
        return "{" .. table.concat(parts, ",") .. "}"
    end
    return json_string(tostring(v))
end

local bot = { getX = function() return bot_x end, getY = function() return bot_y end }
local ctx = {}
function ctx.emit(t) emit(encode(t)) end
function ctx.tick() end
function ctx.ms() return os.clock() * 1000 end
function ctx.player() return bot end
function ctx.read_lines(name)
    assert(name == "pzr_sim_cases.lua", "the driver has only the cases file")
    local lines = {}
    for line in string.gmatch(cases_source, "[^\n]+") do lines[#lines + 1] = line end
    return lines
end

local chunk = assert(loadstring(runner_source, "=sim_runner"))
chunk(ctx)
