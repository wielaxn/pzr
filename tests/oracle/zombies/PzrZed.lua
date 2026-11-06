-- Zombie research probe mod (written for this project; spec writer research on zombie population, behaviour and navigation).
-- Runs Lua blocks the driver appends to <cachedir>/Lua/pzr_zed_cmd.txt (a block starts with a line "--@@ <id>") once each and
-- writes JSON lines to <cachedir>/Lua/pzr_zed_out.txt. Test use only.
local OUT, CMD = "pzr_zed_out.txt", "pzr_zed_cmd.txt"
local done, ticks = {}, 0

local function esc(s) return (tostring(s):gsub("\\", "\\\\"):gsub('"', '\\"'):gsub("\n", "\\n"):gsub("\r", "")) end
local function writeLine(s)
    local w = getFileWriter(OUT, true, true)
    if w then w:write(s .. "\n") w:close() end
end

local function runBlock(id, text)
    local fn, err = loadstring(text)
    if not fn then writeLine('{"kind":"err","id":"' .. esc(id) .. '","text":"' .. esc(err) .. '"}') return end
    local ok, e = pcall(fn, function(t) writeLine('{"kind":"out","id":"' .. esc(id) .. '","ms":' .. getTimestampMs() .. ',"tick":' .. ticks .. ',"text":"' .. esc(t) .. '"}') end)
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

-- helper shared by blocks: a function that writes one line per zombie of the cell (PzrZedList)
function PzrZedList(emit, tag)
    local zl = getCell():getZombieList()
    for i = 0, zl:size() - 1 do
        local z = zl:get(i)
        local sq = z:getCurrentSquare()
        local zone = ""
        if sq then
            local okz, zn = pcall(function()
                local zs = getWorld():getMetaGrid():getZonesAt(sq:getX(), sq:getY(), sq:getZ())
                local parts = {}
                for k = 0, zs:size() - 1 do local zz = zs:get(k) parts[#parts + 1] = tostring(zz:getType()) .. ":" .. tostring(zz:getName()) end
                return table.concat(parts, "|")
            end)
            if okz then zone = tostring(zn) end
        end
        local function g(f) local ok, v = pcall(f) if ok then return v end return "err" end
        local pid = 0
        pcall(function() pid = z:getPersistentOutfitID() z:dressInPersistentOutfitID(pid) end)
        emit(string.format('{"t":"%s","id":%d,"x":%.2f,"y":%.2f,"z":%.1f,"out":"%s","crawl":%s,"fake":%s,"sit":%s,"skel":%s,"fem":%s,"speed":%s,"walk":"%s","floor":%s,"hp":%.3f,"room":%s,"outside":%s,"zone":"%s","dead":%s,"state":"%s","remote":%s,"pid":%d}',
            tag or "z", z:getOnlineID(), z:getX(), z:getY(), z:getZ(), esc(g(function() return z:getOutfitName() end)),
            tostring(g(function() return z:isCrawling() end)), tostring(g(function() return z:isFakeDead() end)),
            tostring(g(function() return z:isSitAgainstWall() end)), tostring(g(function() return z:isSkeleton() end)),
            tostring(g(function() return z:isFemale() end)), tostring(g(function() return z:getSpeedType() end)), esc(g(function() return z:getWalkType() end)),
            tostring(g(function() return z:isOnFloor() end)), g(function() return z:getHealth() end),
            tostring(sq ~= nil and sq:getRoom() ~= nil), tostring(sq ~= nil and sq:isOutside()), esc(zone), tostring(z:isDead()),
            esc(g(function() return z:getCurrentStateName() end)), tostring(z:isRemoteZombie()), pid))
    end
end

Events.OnServerStarted.Add(function() writeLine('{"kind":"start","ms":' .. getTimestampMs() .. "}") end)
Events.OnTickEvenPaused.Add(function()
    ticks = ticks + 1
    if ticks % 5 == 0 then pcall(pollCommands) end
end)
