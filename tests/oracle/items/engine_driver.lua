-- Engine driver of the item probes: stands in for the stock server's driver mod (tools/oracle_mod/media/lua/server/PzrSim.lua) so the
-- probes `s1_*.lua` run unchanged on our engine. It gives them the same `ctx` (emit, tick, ticks, ms, player, encode) and writes every
-- emitted table as one JSON line (keys sorted, whole numbers as integers, other numbers with 17 digits) through the host function `emit`.
--
-- Called by the probe host with: the joined probe source, the x and y of the script player, the host function `emit`.
local probe_source, player_x, player_y, emit = ...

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

-- The first script player: the stock probes run beside a connected bot and read its position; ours makes a character of its own there.
local first_player
local function player()
    if first_player == nil then
        first_player = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), player_x, player_y, 0)
    end
    return first_player
end

local ticks_passed = 0
local ctx = {}
function ctx.emit(t) emit(encode(t)) end
function ctx.tick(count) ticks_passed = ticks_passed + (count or 1) end
function ctx.ticks() return ticks_passed end
function ctx.ms() return os.clock() * 1000 end
function ctx.player() return player() end
function ctx.encode(v) return encode(v) end
function ctx.read_lines() return nil end

emit('{"kind":"start"}')
local chunk, compile_error = loadstring(probe_source, "=probe")
if not chunk then
    emit('{"kind":"error","where":"compile","message":' .. json_string(compile_error) .. "}")
    return
end
local ok, run_error = pcall(chunk, ctx)
if ok then
    emit('{"kind":"end"}')
else
    emit('{"kind":"error","where":"script","message":' .. json_string(run_error) .. "}")
end
