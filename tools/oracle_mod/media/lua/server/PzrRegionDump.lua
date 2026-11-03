-- pzr world region dump: the squares of a box of the map as the world snapshot format (docs/dev/tool-formats.md,
-- section 3). Written for this project; nothing here is copied from the game.
--
-- Lines (all carry scenario, kind, sample; the wrapper keys are ignored by the snapshot comparator):
--   header     format, producer, region, counts to come are in the footer
--   square     x, y, z, room id ("-1" when none), square flags (sorted), objects in square order (sprite name "s", object
--              kind "t", "tile" when different from the sprite name, attached sprites "a", object flags "f" sorted,
--              containers "c" with their items, "sp" when special), floor items "floor" (sorted)
--   vehicle    not dumped yet (the header's parts list says what is)
--   character  one per zombie or player in the region (needs a loaded cell; none on a fresh chunk)
--   footer     counts
-- Squares come from chunks loaded with a fresh chunk object (no player is needed), like PzrMapDump, so floor items,
-- vehicles and characters are present only where the map files place them. The server must run with -no-worldgen
-- -no-foraging -no-attachment and a fixed seed (the runner's map setup).
PzrRegionDump = {}

local FORMAT = "pzr-world-snapshot/1"
local CHUNK_SQUARES = 8
local MAX_CHUNKS = 100            -- the Java pathfinder buffers grow with every loaded chunk while no player is connected
local DEFAULT_REGION = "10688,10703,9376,9391,0,1"
local POSITION_DECIMALS = 3
local CONDITION_DECIMALS = 3

local function jsonString(s) return PzrItemsDump.jsonString(s) end

-- Fixed-point text with trailing zeros trimmed, the same text printf-style formatting gives in every language.
local function num(v, decimals)
    local text = string.format("%." .. decimals .. "f", v)
    if string.find(text, ".", 1, true) then text = string.gsub(string.gsub(text, "0+$", ""), "%.$", "") end
    if text == "-0" then text = "0" end
    return text
end

local function int(n) return string.format("%d", n) end

local function sortedNames(list)
    local names = {}
    for i = 0, list:size() - 1 do names[#names + 1] = tostring(list:get(i)) end
    table.sort(names)
    return names
end

local function stringArray(names)
    local out = {}
    for _, n in ipairs(names) do out[#out + 1] = jsonString(n) end
    return "[" .. table.concat(out, ",") .. "]"
end

local function flagNames(props)
    local ok, names = pcall(function() return sortedNames(props:getFlagsList()) end)
    return ok and names or {}
end

-- One item: full type, and condition as a fraction when it has one.
local function itemJson(item)
    local fields = { '"full":' .. jsonString(tostring(item:getFullType())) }
    local ok, frac = pcall(function()
        local max = item:getConditionMax()
        if max and max > 0 then return item:getCondition() / max end
        return nil
    end)
    if ok and frac then fields[#fields + 1] = '"cond":' .. num(frac, CONDITION_DECIMALS) end
    return "{" .. table.concat(fields, ",") .. "}", tostring(item:getFullType()) .. "|" .. (frac and num(frac, CONDITION_DECIMALS) or "")
end

local function sortedItems(items)
    local rows = {}
    for i = 0, items:size() - 1 do
        local json, key = itemJson(items:get(i))
        rows[#rows + 1] = { json = json, key = key }
    end
    table.sort(rows, function(a, b) return a.key < b.key end)
    local out = {}
    for _, r in ipairs(rows) do out[#out + 1] = r.json end
    return "[" .. table.concat(out, ",") .. "]"
end

local function containerJson(container)
    return '{"type":' .. jsonString(tostring(container:getType())) .. ',"cap":' .. int(container:getCapacity())
        .. ',"items":' .. sortedItems(container:getItems()) .. "}"
end

local function objectJson(o, special)
    local spr = o:getSprite()
    local name = spr and spr:getName() or nil
    local fields = { '"s":' .. (name and jsonString(name) or "null"), '"t":' .. jsonString(tostring(o:getObjectName())) }
    local okTile, tile = pcall(function() return o:getTile() end)
    if okTile and tile and tile ~= name then fields[#fields + 1] = '"tile":' .. jsonString(tile) end
    local attached = o:getAttachedAnimSprite()
    if attached and attached:size() > 0 then
        local names = {}
        for i = 0, attached:size() - 1 do
            local p = attached:get(i):getParentSprite()
            names[#names + 1] = tostring(p and p:getName())
        end
        fields[#fields + 1] = '"a":' .. stringArray(names)
    end
    local flags = flagNames(o:getProperties())
    if #flags > 0 then fields[#fields + 1] = '"f":' .. stringArray(flags) end
    local n = o:getContainerCount()
    if n > 0 then
        local rows = {}
        for i = 0, n - 1 do rows[#rows + 1] = containerJson(o:getContainerByIndex(i)) end
        fields[#fields + 1] = '"c":[' .. table.concat(rows, ",") .. "]"
    end
    if special[o] then fields[#fields + 1] = '"sp":true' end
    return "{" .. table.concat(fields, ",") .. "}"
end

local function isFloorItem(o)
    local ok, yes = pcall(function() return instanceof(o, "IsoWorldInventoryObject") end)
    return ok and yes
end

-- Floor items of a square, sorted by (full type, offset), offsets as the position inside the square.
local function floorJson(sq)
    local rows = {}
    local ok = pcall(function()
        local list = sq:getWorldObjects()
        for i = 0, list:size() - 1 do
            local wo = list:get(i)
            local dx, dy, dz = wo:getWorldPosX() - sq:getX(), wo:getWorldPosY() - sq:getY(), wo:getWorldPosZ() - sq:getZ()
            local json, key = itemJson(wo:getItem())
            rows[#rows + 1] = { key = key .. "|" .. num(dx, POSITION_DECIMALS) .. "|" .. num(dy, POSITION_DECIMALS) .. "|" .. num(dz, POSITION_DECIMALS),
                json = '{"item":' .. json .. ',"dx":' .. num(dx, POSITION_DECIMALS) .. ',"dy":' .. num(dy, POSITION_DECIMALS)
                    .. ',"dz":' .. num(dz, POSITION_DECIMALS) .. "}" }
        end
    end)
    if not ok then return "[]" end
    table.sort(rows, function(a, b) return a.key < b.key end)
    local out = {}
    for _, r in ipairs(rows) do out[#out + 1] = r.json end
    return "[" .. table.concat(out, ",") .. "]"
end

local function roomId(sq)
    local def = getWorld():getMetaGrid():getRoomAt(sq:getX(), sq:getY(), sq:getZ())
    if not def then return "-1" end
    local ok, s = pcall(function() return def:getIDString() end)
    return ok and s or "?"
end

local function squareLine(scenario, sample, sq)
    -- squares of a fresh chunk have not merged their objects' flags yet; the game does this when a chunk joins the world
    pcall(function() sq:RecalcProperties() end)
    local special = {}
    local so = sq:getSpecialObjects()
    for i = 0, so:size() - 1 do special[so:get(i)] = true end
    local objs = sq:getObjects()
    local parts = {}
    for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        if not isFloorItem(o) then parts[#parts + 1] = objectJson(o, special) end
    end
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"square","sample":' .. sample
        .. ',"x":' .. int(sq:getX()) .. ',"y":' .. int(sq:getY()) .. ',"z":' .. int(sq:getZ())
        .. ',"room":' .. jsonString(roomId(sq)) .. ',"flags":' .. stringArray(flagNames(sq:getProperties()))
        .. ',"objects":[' .. table.concat(parts, ",") .. '],"floor":' .. floorJson(sq) .. "}"
end

-- region text "x0,x1,y0,y1,z0,z1" (inclusive) -> table
local function parseRegion(text)
    local v = {}
    for n in string.gmatch(text or DEFAULT_REGION, "[%-%d]+") do v[#v + 1] = tonumber(n) end
    return { x0 = v[1], x1 = v[2], y0 = v[3], y1 = v[4], z0 = v[5], z1 = v[6] }
end

local function inRegion(r, x, y, z)
    return x >= r.x0 and x <= r.x1 and y >= r.y0 and y <= r.y1 and z >= r.z0 and z <= r.z1
end

local function chunkList(r)
    local list = {}
    for wy = math.floor(r.y0 / CHUNK_SQUARES), math.floor(r.y1 / CHUNK_SQUARES) do
        for wx = math.floor(r.x0 / CHUNK_SQUARES), math.floor(r.x1 / CHUNK_SQUARES) do
            list[#list + 1] = { wx = wx, wy = wy }
        end
    end
    return list
end

local function characterLine(scenario, sample, kind, c)
    local function field(name, fn)
        local ok, v = pcall(fn)
        if ok and v ~= nil then return ',"' .. name .. '":' .. v end
        return ""
    end
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"character","sample":' .. sample .. ',"type":' .. jsonString(kind)
        .. ',"x":' .. num(c:getX(), POSITION_DECIMALS) .. ',"y":' .. num(c:getY(), POSITION_DECIMALS)
        .. ',"z":' .. num(c:getZ(), POSITION_DECIMALS)
        .. field("dir", function() return jsonString(tostring(c:getDir())) end)
        .. field("state", function() return jsonString(tostring(c:getCurrentStateName())) end)
        .. field("health", function() return num(c:getHealth(), CONDITION_DECIMALS) end)
        .. field("outfit", function() return jsonString(tostring(c:getOutfitName())) end)
        .. field("dead", function() return tostring(c:isDead()) end)
        .. field("on_floor", function() return tostring(c:isOnFloor()) end) .. "}"
end

function PzrRegionDump.start(write, scenario, regionText)
    local region = parseRegion(regionText)
    local chunks = chunkList(region)
    local state = { scenario = scenario, region = region, chunks = chunks, next = 1, write = write, squares = {}, empty = 0, chunk_errors = 0 }
    write('{"scenario":' .. jsonString(scenario) .. ',"kind":"header","sample":0,"format":' .. jsonString(FORMAT)
        .. ',"producer":"stock","region":{"x":[' .. int(region.x0) .. "," .. int(region.x1) .. '],"y":[' .. int(region.y0) .. ","
        .. int(region.y1) .. '],"z":[' .. int(region.z0) .. "," .. int(region.z1) .. ']},"parts":["squares","containers","floor","characters"],"chunks":' .. #chunks .. "}")
    if #chunks > MAX_CHUNKS then error("region covers " .. #chunks .. " chunks, more than " .. MAX_CHUNKS) end
    return state
end

local function loadChunk(state, c)
    local ch = IsoChunk.new(getCell())
    ch:assignLoadID()
    local ok = pcall(function() return ch:LoadChunk(c.wx, c.wy, nil) end)
    if not ok then state.chunk_errors = state.chunk_errors + 1 return end
    local r = state.region
    for z = math.max(r.z0, ch:getMinLevel()), math.min(r.z1, ch:getMaxLevel()) do
        for y = 0, CHUNK_SQUARES - 1 do
            for x = 0, CHUNK_SQUARES - 1 do
                local sq = ch:getGridSquare(x, y, z)
                if sq and inRegion(r, sq:getX(), sq:getY(), sq:getZ()) then
                    if sq:getObjects():size() > 0 then
                        state.squares[#state.squares + 1] = { x = sq:getX(), y = sq:getY(), z = sq:getZ(), sq = sq }
                    else
                        state.empty = state.empty + 1
                    end
                end
            end
        end
    end
end

-- Loads up to n chunks; true when all are loaded.
function PzrRegionDump.step(state, n)
    local last = math.min(#state.chunks, state.next + n - 1)
    for i = state.next, last do loadChunk(state, state.chunks[i]) end
    state.next = last + 1
    return state.next > #state.chunks
end

local function liveCharacters(state)
    local rows = {}
    local r = state.region
    local ok = pcall(function()
        local zl = getCell():getZombieList()
        for i = 0, zl:size() - 1 do
            local z = zl:get(i)
            if inRegion(r, math.floor(z:getX()), math.floor(z:getY()), math.floor(z:getZ())) then rows[#rows + 1] = { "zombie", z } end
        end
    end)
    return ok and rows or {}
end

-- Writes the sorted square lines, the characters and the footer; returns the counts for the end line.
function PzrRegionDump.finish(state)
    local scenario = state.scenario
    table.sort(state.squares, function(a, b)
        if a.z ~= b.z then return a.z < b.z end
        if a.y ~= b.y then return a.y < b.y end
        return a.x < b.x
    end)
    local batch = {}
    local function flush() if #batch > 0 then state.write(table.concat(batch, "\n")); batch = {} end end
    for i, s in ipairs(state.squares) do
        batch[#batch + 1] = squareLine(scenario, i, s.sq)
        if #batch >= 200 then flush() end
    end
    local chars = liveCharacters(state)
    for i, c in ipairs(chars) do batch[#batch + 1] = characterLine(scenario, i, c[1], c[2]) end
    batch[#batch + 1] = '{"scenario":' .. jsonString(scenario) .. ',"kind":"footer","sample":0,"squares":' .. #state.squares
        .. ',"empty_squares":' .. state.empty .. ',"characters":' .. #chars .. ',"chunk_errors":' .. state.chunk_errors .. "}"
    flush()
    return { squares = #state.squares, empty = state.empty, characters = #chars, chunk_errors = state.chunk_errors }
end
