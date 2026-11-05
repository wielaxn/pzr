-- Experiment E50 probe (explore scenario): with the sandbox setting ZombieVoronoiNoise at its default (on) and a seed
-- given on the server command line, write the cell line (1024 stored zombie intensities) of every cell of the meta
-- grid. tests/oracle/maps/check_z3.py compares them with the mask the spec describes. Our own code.
local emit = ...
local mg = getWorld():getMetaGrid()
local n = 0
for y = mg:getMinY(), mg:getMaxY() do
    for x = mg:getMinX(), mg:getMaxX() do
        local c = mg:getCellData(x, y)
        if c then
            n = n + 1
            emit(PzrMapDump.cellLine("e50", n, c))
        end
    end
end
emit('{"kind":"count","cells":' .. n .. "}")
