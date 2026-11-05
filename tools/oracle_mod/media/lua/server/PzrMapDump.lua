-- pzr map dump: what a Lua script on the dedicated server can read about the loaded map, after start-up. Written for
-- this project; nothing here is copied from the game.
--
-- Lines (all carry scenario, kind, sample):
--   meta      lot directories, world cell bounds, meta grid bounds, sizes, counts, the sample rule constants
--   cell      one per meta grid cell that exists: x, y, room and building counts, the 1024 unadjusted zombie
--             intensities (two hex digits per chunk, chunk index = chunk x + chunk y * 32 inside the cell; reading a
--             chunk's value makes the game create that chunk's meta data, which has no other effect here)
--   building  one per building in the meta grid's list: id (exact decimal text), order (position in the list),
--             bounds, levels, basement flag, room and emptyoutside ids
--   room      one per room of those buildings: id, name, level, rects (absolute squares), bounds, area, building id,
--             meta objects (type, x, y as stored: relative to the room's bounds)
--   chunk     one per sampled chunk: wx, wy, min and max level, why it was sampled, squares that exist but are empty
--   square    one per square of a sampled chunk that holds objects: x, y, z, room id ("-1" when none), objects in
--             square order: sprite name, object kind, tile name when it differs from the sprite name, attached
--             sprite names, container types, special (true when the object is in the square's special list)
-- Sampled chunks: rule S1 (one chunk per cell with (cx + cy) even, at the position given by the multipliers
-- below) and rule S2 (every chunk overlapping a building that is not a basement and whose bounds start in a chunk
-- with both chunk coordinates divisible by 16, or that has a level of 8 or more or of -2 or less). Chunks are loaded with a fresh chunk object (no player is
-- needed); the server must run with -no-worldgen -no-foraging -no-attachment and a fixed seed.
PzrMapDump = {}

local S1_A, S1_B, S1_C, S1_D = 7, 13, 11, 3

local function jsonString(s) return PzrItemsDump.jsonString(s) end
local function int(n) return string.format("%d", n) end

local function idText(def)
    local ok, s = pcall(function() return def:getIDString() end)
    if ok and s then return s end
    return "?"
end

local function listJson(list, fn)
    local out = {}
    if list then
        for i = 0, list:size() - 1 do out[#out + 1] = fn(list:get(i)) end
    end
    return "[" .. table.concat(out, ",") .. "]"
end

local function roomLine(scenario, sample, room)
    local rects = listJson(room:getRects(), function(r)
        return "[" .. int(r:getX()) .. "," .. int(r:getY()) .. "," .. int(r:getW()) .. "," .. int(r:getH()) .. "]"
    end)
    local objects = listJson(room:getObjects(), function(o)
        return "[" .. int(o:getType()) .. "," .. int(o:getX()) .. "," .. int(o:getY()) .. "]"
    end)
    local b = room:getBuilding()
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"room","sample":' .. sample
        .. ',"id":' .. jsonString(idText(room)) .. ',"name":' .. jsonString(room:getName())
        .. ',"level":' .. int(room:getZ()) .. ',"rects":' .. rects
        .. ',"x":' .. int(room:getX()) .. ',"y":' .. int(room:getY()) .. ',"x2":' .. int(room:getX2())
        .. ',"y2":' .. int(room:getY2()) .. ',"area":' .. int(room:getArea())
        .. ',"emptyoutside":' .. tostring(room:isEmptyOutside())
        .. ',"building":' .. (b and jsonString(idText(b)) or "null") .. ',"objects":' .. objects .. "}"
end

local function buildingLine(scenario, sample, order, b)
    local function ids(list) return listJson(list, function(r) return jsonString(idText(r)) end) end
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"building","sample":' .. sample
        .. ',"id":' .. jsonString(idText(b)) .. ',"order":' .. order
        .. ',"x":' .. int(b:getX()) .. ',"y":' .. int(b:getY()) .. ',"x2":' .. int(b:getX2()) .. ',"y2":' .. int(b:getY2())
        .. ',"min_level":' .. int(b:getMinLevel()) .. ',"max_level":' .. int(b:getMaxLevel())
        .. ',"basement":' .. tostring(b:isBasement())
        .. ',"rooms":' .. ids(b:getRooms()) .. ',"emptyoutside":' .. ids(b:getEmptyOutside()) .. "}"
end

local HEX = "0123456789abcdef"
local function hex2(n)
    local hi, lo = math.floor(n / 16), n % 16
    return string.sub(HEX, hi + 1, hi + 1) .. string.sub(HEX, lo + 1, lo + 1)
end

local function cellLine(scenario, sample, cell)
    local parts = {}
    for i = 0, 1023 do
        parts[#parts + 1] = hex2(cell:getChunk(i):getUnadjustedZombieIntensity())
    end
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"cell","sample":' .. sample
        .. ',"x":' .. int(cell:getX()) .. ',"y":' .. int(cell:getY())
        .. ',"rooms":' .. int(cell:getRoomCount()) .. ',"buildings":' .. int(cell:getBuildingCount())
        .. ',"intensity":"' .. table.concat(parts) .. '"}'
end

local function objectJson(o, special)
    local spr = o:getSprite()
    local name = spr and spr:getName() or nil
    local fields = { '"s":' .. (name and jsonString(name) or "null"), '"t":' .. jsonString(tostring(o:getObjectName())) }
    local okTile, tile = pcall(function() return o:getTile() end)
    if okTile and tile and tile ~= name then fields[#fields + 1] = '"tile":' .. jsonString(tile) end
    local attached = o:getAttachedAnimSprite()
    if attached and attached:size() > 0 then
        fields[#fields + 1] = '"a":' .. listJson(attached, function(inst)
            local p = inst:getParentSprite()
            return jsonString(tostring(p and p:getName()))
        end)
    end
    local n = o:getContainerCount()
    if n > 0 then
        local types = {}
        for i = 0, n - 1 do types[#types + 1] = jsonString(tostring(o:getContainerByIndex(i):getType())) end
        fields[#fields + 1] = '"c":[' .. table.concat(types, ",") .. "]"
    end
    if special[o] then fields[#fields + 1] = '"sp":true' end
    return "{" .. table.concat(fields, ",") .. "}"
end

local function squareLine(scenario, sample, sq)
    local special = {}
    local so = sq:getSpecialObjects()
    for i = 0, so:size() - 1 do special[so:get(i)] = true end
    local objs = sq:getObjects()
    local parts = {}
    for i = 0, objs:size() - 1 do parts[#parts + 1] = objectJson(objs:get(i), special) end
    local room = "-1"
    local def = getWorld():getMetaGrid():getRoomAt(sq:getX(), sq:getY(), sq:getZ())
    if def then room = idText(def) end
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"square","sample":' .. sample
        .. ',"x":' .. int(sq:getX()) .. ',"y":' .. int(sq:getY()) .. ',"z":' .. int(sq:getZ())
        .. ',"room":' .. jsonString(room) .. ',"objects":[' .. table.concat(parts, ",") .. "]}"
end

-- The chunks to sample, as a sorted list of {wx, wy, why}.
local function sampleChunks(mg, cells)
    local wanted, list = {}, {}
    local function want(wx, wy, why)
        local key = wx .. "," .. wy
        if not wanted[key] then
            wanted[key] = true
            list[#list + 1] = { wx = wx, wy = wy, why = why }
        end
    end
    for _, c in ipairs(cells) do
        if (c.x + c.y) % 2 == 0 then
            want(c.x * 32 + (c.x * S1_A + c.y * S1_B) % 32, c.y * 32 + (c.x * S1_C + c.y * S1_D) % 32, "S1")
        end
    end
    local buildings = mg:getBuildings()
    for i = 0, buildings:size() - 1 do
        local b = buildings:get(i)
        if not b:isBasement() then
            local lattice = math.floor(b:getX() / 8) % 16 == 0 and math.floor(b:getY() / 8) % 16 == 0
            local tall = b:getMaxLevel() >= 8 or b:getMinLevel() <= -2
            if lattice or tall then
                for wy = math.floor(b:getY() / 8), math.floor((b:getY2() - 1) / 8) do
                    for wx = math.floor(b:getX() / 8), math.floor((b:getX2() - 1) / 8) do
                        want(wx, wy, tall and "S2tall" or "S2")
                    end
                end
            end
        end
    end
    table.sort(list, function(a, b) if a.wy ~= b.wy then return a.wy < b.wy end return a.wx < b.wx end)
    return list
end

-- Scenario map_basements: the chunks a placed basement or access stamp can change. Every chunk that overlaps a
-- basement building (all its levels are below 0), and every chunk near the top stair square
-- of each Basement zone of the map folder (where the access stamp goes). Returns the same list form as sampleChunks.
local STAIR_BEFORE, STAIR_AFTER = 2, 5   -- an access stamp is at most 5 squares wide and starts at most 1 before the stair
local BASEMENT_CHUNK_KEEP = 3   -- one of every this many basement chunks (by position) is kept: the server's memory is limited
local function basementChunks(mg, cells)
    local wanted, list = {}, {}
    local function want(wx, wy, why)
        local key = wx .. "," .. wy
        if not wanted[key] then
            wanted[key] = true
            list[#list + 1] = { wx = wx, wy = wy, why = why }
        end
    end
    local buildings = mg:getBuildings()
    for i = 0, buildings:size() - 1 do
        local b = buildings:get(i)
        if b:isBasement() then
            for wy = math.floor(b:getY() / 8), math.floor((b:getY2() - 1) / 8) do
                for wx = math.floor(b:getX() / 8), math.floor((b:getX2() - 1) / 8) do
                    if (wx + 3 * wy) % BASEMENT_CHUNK_KEEP == 0 then want(wx, wy, "basement") end
                end
            end
        end
    end
    local savedObjects = objects
    objects = {}
    local ok = pcall(reloadLuaFile, "media/maps/Muldraugh, KY/objects.lua")
    if ok then
        for _, v in ipairs(objects) do
            if v.type == "Basement" then
                local props = v.properties or {}
                local sx, sy = v.x + (props.StairX or 0), v.y + (props.StairY or 0)
                for wy = math.floor((sy - STAIR_BEFORE) / 8), math.floor((sy + STAIR_AFTER) / 8) do
                    for wx = math.floor((sx - STAIR_BEFORE) / 8), math.floor((sx + STAIR_AFTER) / 8) do
                        want(wx, wy, "access")
                    end
                end
            end
        end
    end
    objects = savedObjects
    -- chunks a scratch experiment mod asks for (experiment E52 defines this global list of {wx, wy})
    if PzrBasementTestChunks then
        for _, c in ipairs(PzrBasementTestChunks) do want(c[1], c[2], "test") end
    end
    table.sort(list, function(a, b) if a.wy ~= b.wy then return a.wy < b.wy end return a.wx < b.wx end)
    return list
end
PzrMapDump.basementChunks = basementChunks

function PzrMapDump.start(write, scenario)
    local mg = getWorld():getMetaGrid()
    local dirs = getLotDirectories()
    local dirParts = {}
    for i = 0, dirs:size() - 1 do dirParts[#dirParts + 1] = jsonString(tostring(dirs:get(i))) end

    -- cells that exist in the meta grid, sorted by y then x
    local cells = {}
    for y = mg:getMinY(), mg:getMaxY() do
        for x = mg:getMinX(), mg:getMaxX() do
            local c = mg:getCellData(x, y)
            if c then cells[#cells + 1] = { x = x, y = y, cell = c } end
        end
    end
    local buildings = mg:getBuildings()
    write('{"scenario":' .. jsonString(scenario) .. ',"kind":"meta","sample":0,"lot_directories":[' .. table.concat(dirParts, ",") .. ']'
        .. ',"cell_bounds":[' .. int(getCellMinX()) .. "," .. int(getCellMinY()) .. "," .. int(getCellMaxX()) .. "," .. int(getCellMaxY()) .. "]"
        .. ',"grid_bounds":[' .. int(mg:getMinX()) .. "," .. int(mg:getMinY()) .. "," .. int(mg:getMaxX()) .. "," .. int(mg:getMaxY()) .. "]"
        .. ',"grid_size":[' .. int(mg:getWidth()) .. "," .. int(mg:getHeight()) .. "]"
        .. ',"cell_squares":' .. int(getCellSizeInSquares()) .. ',"chunk_squares":' .. int(getChunkSizeInSquares())
        .. ',"cell_chunks":' .. int(getCellSizeInChunks())
        .. ',"cells":' .. #cells .. ',"buildings":' .. int(buildings:size())
        .. ',"s1":[' .. S1_A .. "," .. S1_B .. "," .. S1_C .. "," .. S1_D .. "]}")

    local counts = { cell = 0, building = 0, room = 0, chunk = 0, square = 0 }
    local batch = {}
    local function out(line)
        batch[#batch + 1] = line
        if #batch >= 300 then write(table.concat(batch, "\n")); batch = {} end
    end
    for _, c in ipairs(cells) do
        counts.cell = counts.cell + 1
        out(cellLine(scenario, counts.cell, c.cell))
    end
    for i = 0, buildings:size() - 1 do
        local b = buildings:get(i)
        counts.building = counts.building + 1
        out(buildingLine(scenario, counts.building, i, b))
        for _, list in ipairs({ b:getRooms(), b:getEmptyOutside() }) do
            for j = 0, list:size() - 1 do
                counts.room = counts.room + 1
                out(roomLine(scenario, counts.room, list:get(j)))
            end
        end
    end
    local chooser = scenario == "map_basements" and basementChunks or sampleChunks
    local state = { counts = counts, out = out, chunks = chooser(mg, cells), next = 1, scenario = scenario,
                    flush = function() if #batch > 0 then write(table.concat(batch, "\n")); batch = {} end end }
    state.flush()
    return state
end

-- Creates chunk (wx, wy) from the map files and writes its chunk line and square lines through out(line).
local function dumpChunk(scenario, counts, out, cellObj, s)
    local ch = IsoChunk.new(cellObj)
    ch:assignLoadID()
    local okLoad, err = pcall(function() return ch:LoadChunk(s.wx, s.wy, nil) end)
    local empty = 0
    local squares = {}
    if okLoad then
        for z = ch:getMinLevel(), ch:getMaxLevel() do
            for y = 0, 7 do
                for x = 0, 7 do
                    local sq = ch:getGridSquare(x, y, z)
                    if sq then
                        if sq:getObjects():size() > 0 then squares[#squares + 1] = sq else empty = empty + 1 end
                    end
                end
            end
        end
    end
    counts.chunk = counts.chunk + 1
    out('{"scenario":' .. jsonString(scenario) .. ',"kind":"chunk","sample":' .. counts.chunk
        .. ',"wx":' .. int(s.wx) .. ',"wy":' .. int(s.wy) .. ',"why":' .. jsonString(s.why)
        .. ',"loaded":' .. tostring(okLoad) .. (okLoad and "" or (',"error":' .. jsonString(tostring(err))))
        .. ',"min_level":' .. int(ch:getMinLevel()) .. ',"max_level":' .. int(ch:getMaxLevel())
        .. ',"empty_squares":' .. empty .. "}")
    for _, sq in ipairs(squares) do
        counts.square = counts.square + 1
        out(squareLine(scenario, counts.square, sq))
    end

end
PzrMapDump.dumpChunk = dumpChunk
PzrMapDump.cellLine = cellLine
PzrMapDump.buildingLine = buildingLine
PzrMapDump.roomLine = roomLine

-- Loads and writes up to n sampled chunks; true when every chunk is done. Spread over server updates so the
-- server's own update work (pathfinding buffers of the loaded chunks) runs between batches.
function PzrMapDump.step(state, n)
    local counts, out, scenario = state.counts, state.out, state.scenario
    local cellObj = getCell()
    local last = math.min(#state.chunks, state.next + n - 1)
    for i = state.next, last do
        dumpChunk(scenario, counts, out, cellObj, state.chunks[i])
    end
    state.next = last + 1
    state.flush()
    return state.next > #state.chunks
end
