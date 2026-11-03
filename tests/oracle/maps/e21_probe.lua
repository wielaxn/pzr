-- Experiment E21 probe (explore scenario): with Map=PzrTestMap;Muldraugh, KY, write the map_dump lines of the cells,
-- buildings, rooms and chunks the test map touches (tests/oracle/maps/make_map_mod.py). Our own code.
local emit = ...
local scenario = "e21"
local mg = getWorld():getMetaGrid()
local dirs = getLotDirectories()
local names = {}
for i = 0, dirs:size() - 1 do names[#names + 1] = tostring(dirs:get(i)) end
emit('{"kind":"meta","lot_directories":["' .. table.concat(names, '","') .. '"],"buildings":' .. mg:getBuildings():size() .. "}")
local CELLS = { { 4, 28 }, { 5, 28 }, { 4, 29 }, { 5, 29 }, { 3, 28 }, { 80, 10 } }
local counts = { cell = 0, building = 0, room = 0, chunk = 0, square = 0 }
for _, c in ipairs(CELLS) do
    local cell = mg:getCellData(c[1], c[2])
    if cell then
        counts.cell = counts.cell + 1
        emit(PzrMapDump.cellLine(scenario, counts.cell, cell))
    else
        emit('{"kind":"nocell","x":' .. c[1] .. ',"y":' .. c[2] .. "}")
    end
end
-- every entry of the building list whose bounds touch the cells above (duplicates kept, with their list position)
local buildings = mg:getBuildings()
for i = 0, buildings:size() - 1 do
    local b = buildings:get(i)
    local cx, cy = math.floor(b:getX() / 256), math.floor(b:getY() / 256)
    if (cx >= 3 and cx <= 5 and cy >= 28 and cy <= 29) or (cx == 80 and cy == 10) then
        counts.building = counts.building + 1
        emit(PzrMapDump.buildingLine(scenario, counts.building, i, b))
        for _, list in ipairs({ b:getRooms(), b:getEmptyOutside() }) do
            for j = 0, list:size() - 1 do
                counts.room = counts.room + 1
                emit(PzrMapDump.roomLine(scenario, counts.room, list:get(j)))
            end
        end
    end
end
local CHUNKS = { { 4 * 32 + 25, 28 * 32 + 12 }, { 4 * 32 + 1, 28 * 32 + 1 }, { 4 * 32 + 26, 28 * 32 + 12 },
    { 80 * 32, 10 * 32 } }
local cellObj = getCell()
for _, w in ipairs(CHUNKS) do
    PzrMapDump.dumpChunk(scenario, counts, emit, cellObj, { wx = w[1], wy = w[2], why = "E21" })
end
-- rooms of squares across the test rooms (R4), on both levels
for _, p in ipairs({ { 1224, 7268, 0 }, { 1224, 7268, 1 }, { 1228, 7268, 0 }, { 1034, 7178, 0 }, { 20482, 2562, 0 } }) do
    local r = mg:getRoomAt(p[1], p[2], p[3])
    emit('{"kind":"roomat","x":' .. p[1] .. ',"y":' .. p[2] .. ',"z":' .. p[3] .. ',"room":"'
        .. (r and r:getIDString() or "-1") .. '"}')
end
