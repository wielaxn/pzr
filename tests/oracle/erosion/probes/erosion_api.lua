-- Erosion API survey for the `explore` scenario (spec writer research, R-erosion-table). Written for this project.
-- Usage: python3 tools/oracle/run.py --scenario explore --map-setup --probe-lua tests/oracle/erosion/probes/erosion_api.lua
local emit = ...
local function try(label, fn)
    local ok, v = pcall(fn)
    emit(label .. " -> " .. (ok and ("ok:" .. tostring(v)) or ("ERR:" .. tostring(v))))
    return ok, v
end

local main
try("getErosion", function() main = getErosion(); return main end)
try("ErosionMain.getInstance", function() return ErosionMain.getInstance() end)
if main then
    try("getEtick", function() return main:getEtick() end)
    try("getSeasons", function() return main:getSeasons() end)
    try("getConfig", function() return main:getConfig() end)
    try("season:getSeason", function() return main:getSeasons():getSeason() end)
    try("season:getSeasonDay", function() return main:getSeasons():getSeasonDay() end)
    try("season:getSeasonDays", function() return main:getSeasons():getSeasonDays() end)
    try("config.seeds", function() return main:getConfig().seeds end)
    try("config:getSeeds", function() return main:getConfig():getSeeds() end)
end

local ch = IsoChunk.new(getCell())
ch:assignLoadID()
try("LoadChunk", function() return ch:LoadChunk(1336, 1172, nil) end)  -- 10688..10695, 9376..9383
local sq
try("getGridSquare", function() sq = ch:getGridSquare(3, 3, 0); return sq end)
if sq then
    try("sq x y", function() return sq:getX() .. "," .. sq:getY() end)
    try("sq objects", function() return sq:getObjects():size() end)
    local ed
    try("getErosionData", function() ed = sq:getErosionData(); return ed end)
    if ed then
        for _, name in ipairs({ "init", "doNothing", "noiseMainInt", "noiseMain", "noiseMainByte", "magicNum", "magicNumByte", "soil", "noiseKudzu" }) do
            try("field " .. name, function() return ed[name] end)
        end
        for _, name in ipairs({ "getMagicNum", "getNoiseMain", "getSoil", "isInit", "getNoiseMainInt", "getRegions", "hashCode", "toString" }) do
            try("method " .. name, function() return ed[name](ed) end)
        end
    end
    try("sq.chunk", function() return sq.chunk end)
    try("sq:getChunk", function() return sq:getChunk() end)
    try("chunk:getErosionData", function() return ch:getErosionData() end)
    try("LoadGridsquare", function() ErosionMain.LoadGridsquare(sq); return sq:getObjects():size() end)
    if ed then
        for _, name in ipairs({ "init", "noiseMainInt", "magicNum", "soil" }) do
            try("after field " .. name, function() return ed[name] end)
        end
    end
end
