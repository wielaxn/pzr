-- Ownership probe mod (written for this project; spec writer research, multiplayer ownership of the simulation).
-- Runs a Lua chunk the driver puts in <cachedir>/Lua/pzr_own_cmd.txt (blocks start with a line "--@@ <id>"), each block once,
-- and writes JSON lines to <cachedir>/Lua/pzr_own_out.txt. Every PERIOD updates it also writes a world line: the online
-- players (name, x, y, z) and every zombie in the cell (online id, x, y, and the owner field read by the debug reflection helpers
-- when the server runs in debug mode). Test use only.
local OUT, CMD, PERIOD = "pzr_own_out.txt", "pzr_own_cmd.txt", 20
local done, ticks = {}, 0

local function esc(s) return (tostring(s):gsub("\\", "\\\\"):gsub('"', '\\"'):gsub("\n", "\\n"):gsub("\r", "")) end
local function writeLine(s)
    local w = getFileWriter(OUT, true, true)
    if w then w:write(s .. "\n") w:close() end
end

-- read a private field of a Java object by name (needs debug mode)
function PzrFieldOf(obj, name)
    local n = getNumClassFields(obj)
    if not n then return nil end
    for i = 0, n - 1 do
        local f = getClassField(obj, i)
        if f and tostring(f):find("%." .. name .. "$") then return getClassFieldVal(obj, f) end
    end
end

local function ownerText(z)
    local o = z:getOwnerPlayer()
    local c = z:getOwner()
    if o == nil then return (c ~= nil) and "connection-only" or "none" end
    return esc(tostring(o:getUsername()))
end

local function worldLine()
    local ps, out = getOnlinePlayers(), {}
    for i = 0, ps:size() - 1 do
        local p = ps:get(i)
        out[#out + 1] = string.format('{"name":"%s","x":%.3f,"y":%.3f,"z":%.2f,"hp":%.3f}', esc(p:getUsername()), p:getX(), p:getY(), p:getZ(),
            p:getBodyDamage():getOverallBodyHealth())
    end
    local zl, zs = getCell():getZombieList(), {}
    for i = 0, zl:size() - 1 do
        local z = zl:get(i)
        local ok, own = pcall(ownerText, z)
        zs[#zs + 1] = string.format('{"id":%d,"x":%.3f,"y":%.3f,"dead":%s,"owner":"%s","remote":%s}', z:getOnlineID(), z:getX(), z:getY(),
            tostring(z:isDead()), ok and own or "err", tostring(z:isRemoteZombie()))
    end
    writeLine('{"kind":"world","ms":' .. getTimestampMs() .. ',"tick":' .. ticks .. ',"players":[' .. table.concat(out, ",") .. '],"zombies":[' .. table.concat(zs, ",") .. "]}")
end

local function runBlock(id, text)
    local fn, err = loadstring(text)
    if not fn then writeLine('{"kind":"err","id":"' .. esc(id) .. '","text":"' .. esc(err) .. '"}') return end
    local ok, e = pcall(fn, function(t) writeLine('{"kind":"out","id":"' .. esc(id) .. '","ms":' .. getTimestampMs() .. ',"text":"' .. esc(t) .. '"}') end)
    if not ok then writeLine('{"kind":"err","id":"' .. esc(id) .. '","text":"' .. esc(e) .. '"}') end
    writeLine('{"kind":"done","id":"' .. esc(id) .. '","ms":' .. getTimestampMs() .. "}")
end

local function pollCommands()
    local r = getFileReader(CMD, false)
    if not r then return end
    local blocks, curId, cur = {}, nil, {}
    local line = r:readLine()
    while line do
        local id = line:match("^%-%-@@ (%S+)")
        if id then
            if curId then blocks[#blocks + 1] = { curId, table.concat(cur, "\n") } end
            curId, cur = id, {}
        elseif curId then
            cur[#cur + 1] = line
        end
        line = r:readLine()
    end
    r:close()
    if curId then blocks[#blocks + 1] = { curId, table.concat(cur, "\n") } end
    for _, b in ipairs(blocks) do
        if not done[b[1]] then done[b[1]] = true runBlock(b[1], b[2]) end
    end
end

Events.OnServerStarted.Add(function() writeLine('{"kind":"start","ms":' .. getTimestampMs() .. "}") end)
Events.OnTickEvenPaused.Add(function()
    ticks = ticks + 1
    if ticks % 5 == 0 then pcall(pollCommands) end
    if ticks % PERIOD == 0 then pcall(worldLine) end
end)
