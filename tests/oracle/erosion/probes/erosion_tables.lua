-- Erosion position-fixed tables through the game's debug reflection helpers (needs -Ddebug=true; see
-- tests/oracle/erosion/run_dump.py). Spec writer research, R-erosion-table. Written for this project.
-- Emits: kind=magic (8100 numbers), kind=soiltab (the 10 by 10 table), kind=seeds, kind=layers (noise layer parameters).
local emit = ...

local function fieldsOf(o)
    local t = {}
    for i = 0, getNumClassFields(o) - 1 do
        local f = getClassField(o, i)
        local name = tostring(f):match("([%w_]+)$")
        t[name] = getClassFieldVal(o, f)
    end
    return t
end

local function line(kind, body) emit('{"kind":"' .. kind .. '",' .. body .. '}') end

local function list(tbl, n)
    local out = {}
    for i = 1, n do out[#out + 1] = tostring(tbl[i]) end
    return "[" .. table.concat(out, ",") .. "]"
end

local ch = IsoChunk.new(getCell())
ch:assignLoadID()
ch:LoadChunk(1336, 1172, nil)
local sq = ch:getGridSquare(3, 3, 0)
ErosionMain.LoadGridsquare(sq)
local sqf = fieldsOf(sq:getErosionData())
local rands = sqf.rands
local n = 0
for _ in pairs(rands) do n = n + 1 end
-- 8100 numbers, 90 per row, in the order of the game's list
for row = 0, 89 do
    local out = {}
    for c = 1, 90 do out[#out + 1] = tostring(rands[row * 90 + c]) end
    emit('{"kind":"magic","row":' .. row .. ',"count":' .. n .. ',"v":[' .. table.concat(out, ",") .. ']}')
end

local main = getErosion()
local mf = fieldsOf(main)
for k, v in pairs(mf) do
    if k == "soilTable" then
        for r = 1, 10 do line("soiltab", '"row":' .. (r - 1) .. ',"v":' .. list(v[r], 10)) end
    end
end
local cfg = fieldsOf(mf.cfg)
local seeds = fieldsOf(cfg.seeds)
local names = {}
for k, v in pairs(seeds) do names[#names + 1] = '"' .. k .. '":' .. tostring(v) end
table.sort(names)
line("seeds", table.concat(names, ","))
for _, key in ipairs({ "noiseMain", "noiseMoisture", "noiseMinerals", "noiseKudzu" }) do
    local noise = fieldsOf(mf[key])
    local layers = noise.layers
    for i = 0, layers:size() - 1 do
        local lf = fieldsOf(layers:get(i))
        local p = {}
        for j = 1, 512 do p[#p + 1] = tostring(lf.p[j]) end
        line("layer", '"noise":"' .. key .. '","index":' .. i .. ',"freq":' .. tostring(lf.freq) .. ',"amp":' .. tostring(lf.amp)
            .. ',"p":[' .. table.concat(p, ",") .. ']')
    end
end

-- the season object's own noise (year boundaries and day noise)
local sf = fieldsOf(main:getSeasons())
local layers = fieldsOf(sf.per).layers
for i = 0, layers:size() - 1 do
    local lf = fieldsOf(layers:get(i))
    line("season_layer", '"index":' .. i .. ',"freq":' .. tostring(lf.freq) .. ',"amp":' .. tostring(lf.amp) .. ',"p0":' .. tostring(lf.p[1]))
end
line("season_seeds", '"a":' .. main:getSeasons():getSeedA() .. ',"b":' .. main:getSeasons():getSeedB() .. ',"c":' .. main:getSeasons():getSeedC())
