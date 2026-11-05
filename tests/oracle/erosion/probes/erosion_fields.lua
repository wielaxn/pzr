-- Reads the erosion data of one square through the Lua-visible reflection helpers (spec writer research, R-erosion-table).
-- Usage: python3 tools/oracle/run.py --scenario explore --map-setup --probe-lua tests/oracle/erosion/probes/erosion_fields.lua
local emit = ...
local ch = IsoChunk.new(getCell())
ch:assignLoadID()
ch:LoadChunk(1336, 1172, nil)
local sq = ch:getGridSquare(3, 3, 0)
ErosionMain.LoadGridsquare(sq)
local ed = sq:getErosionData()
local ok, n = pcall(getNumClassFields, ed)
emit("getNumClassFields -> " .. tostring(ok) .. " " .. tostring(n))
if ok then
    for i = 0, n - 1 do
        local f = getClassField(ed, i)
        local okv, v = pcall(getClassFieldVal, ed, f)
        emit(tostring(f) .. " = " .. tostring(okv) .. " " .. tostring(v))
    end
end
