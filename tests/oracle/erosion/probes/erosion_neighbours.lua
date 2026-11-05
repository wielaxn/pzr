-- Does a square of a freshly loaded chunk see its neighbours? (decides whether wall growth can be dumped without a player)
local emit = ...
local ch = IsoChunk.new(getCell())
ch:assignLoadID()
ch:LoadChunk(1336, 1172, nil)
local sq = ch:getGridSquare(3, 3, 0)
local function try(label, fn) local ok, v = pcall(fn); emit(label .. " -> " .. tostring(ok) .. " " .. tostring(v)) end
try("north neighbour", function() return sq:getTileInDirection(IsoDirections.N) end)
try("west neighbour", function() return sq:getTileInDirection(IsoDirections.W) end)
try("cell square", function() return getCell():getGridSquare(sq:getX(), sq:getY(), 0) end)
try("world square", function() return getWorld():getCell():getGridSquare(sq:getX(), sq:getY() - 1, 0) end)
try("isWallTo nil", function() return sq:isWallTo(sq:getTileInDirection(IsoDirections.N)) end)
