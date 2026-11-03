-- pzr tiles dump: one JSON line per sprite the sprite manager holds after the server has started, with the values
-- a Lua script can read from the sprite and its property container. Written for this project; nothing here is
-- copied from the game.
--
-- Line fields: scenario, kind ("meta" once, then "sprite"), sample (1..N), name (the key in the sprite manager's
-- name table), id, values (sprite getters, encoded as in PzrItemsDump: "s:", "n:", "b:", "o:"; nil values left
-- out), props (the container's property names in the order the game returns them, each with its value text),
-- flags (the container's flag names in the order the game returns them), grid (only for a sprite in a sprite grid:
-- width, height, levels, the sprite's x, y, z and index in the grid, the grid's sprite count and its anchor's name).
-- Values that raise an error are encoded "e:<message>".
PzrTilesDump = {}

local function jsonString(s) return PzrItemsDump.jsonString(s) end

local function encodeScalar(v)
    local t = type(v)
    if t == "boolean" then return jsonString("b:" .. tostring(v)) end
    if t == "number" then return jsonString("n:" .. tostring(v)) end
    if t == "string" then return jsonString("s:" .. v) end
    return jsonString("o:" .. tostring(v))
end

-- Sprite getters read for every sprite (zero-argument, no side effect on the sprite manager).
local SPRITE_GETTERS = {
    "getName", "getID", "getTileType", "getType", "getParentObjectName", "isMoveWithWind",
    "getSheetGridIdFromName", "getFacing", "getFasciaEdge", "shouldHaveCollision", "isWallSE",
    "getSurface", "getItemHeight", "isTable", "isTableTop", "isSurfaceOffset", "getStackReplaceTileOffset",
    "getSlopedSurfaceDirection", "hasNoTextures", "getFrameCount", "hasAnimation",
}
-- Property container getters (zero-argument).
local PROP_GETTERS = { "getSlopedSurfaceHeightMin", "getSlopedSurfaceHeightMax" }

local function valuesJson(spr, props)
    local parts = {}
    local function add(key, fn)
        local ok, v = pcall(fn)
        if not ok then
            parts[#parts + 1] = jsonString(key) .. ":" .. jsonString("e:" .. tostring(v))
        elseif v ~= nil then
            parts[#parts + 1] = jsonString(key) .. ":" .. encodeScalar(v)
        end
    end
    for _, g in ipairs(SPRITE_GETTERS) do add(g, function() return spr[g](spr) end) end
    for _, g in ipairs(PROP_GETTERS) do add("props:" .. g, function() return props[g](props) end) end
    add("getSnowSprite", function()
        local s = spr:getSnowSprite()
        if s == nil then return nil end
        return s:getName()
    end)
    return "{" .. table.concat(parts, ",") .. "}"
end

local function propsJson(props)
    local names = props:getPropertyNames()
    local out = {}
    for i = 0, names:size() - 1 do
        local n = names:get(i)
        local v = props:get(n)
        out[#out + 1] = "[" .. jsonString(n) .. "," .. (v == nil and "null" or jsonString(v)) .. "]"
    end
    return "[" .. table.concat(out, ",") .. "]"
end

local function flagsJson(props)
    local list = props:getFlagsList()
    local out = {}
    for i = 0, list:size() - 1 do out[#out + 1] = jsonString(tostring(list:get(i))) end
    return "[" .. table.concat(out, ",") .. "]"
end

local function gridJson(spr)
    local grid = spr:getSpriteGrid()
    if grid == nil then return nil end
    local anchor = grid:getAnchorSprite()
    return '{"w":' .. grid:getWidth() .. ',"h":' .. grid:getHeight() .. ',"levels":' .. grid:getLevels()
        .. ',"x":' .. grid:getSpriteGridPosX(spr) .. ',"y":' .. grid:getSpriteGridPosY(spr)
        .. ',"z":' .. grid:getSpriteGridPosZ(spr) .. ',"index":' .. grid:getSpriteIndex(spr)
        .. ',"count":' .. grid:getSpriteCount()
        .. ',"anchor":' .. (anchor and jsonString(tostring(anchor:getName())) or "null") .. "}"
end

local function spriteLine(scenario, sample, name, spr)
    local props = spr:getProperties()
    local fields = {
        '"scenario":' .. jsonString(scenario), '"kind":"sprite"', '"sample":' .. sample,
        '"name":' .. jsonString(name), '"id":' .. tostring(spr:getID()),
    }
    local function part(key, fn)
        local ok, text = pcall(fn)
        if not ok then text = jsonString("e:" .. tostring(text)) end
        if text ~= nil then fields[#fields + 1] = jsonString(key) .. ":" .. text end
    end
    part("values", function() return valuesJson(spr, props) end)
    part("props", function() return propsJson(props) end)
    part("flags", function() return flagsJson(props) end)
    part("grid", function() return gridJson(spr) end)
    return "{" .. table.concat(fields, ",") .. "}"
end

PzrTilesDump.spriteLine = spriteLine

local function enumNames(enumClass)
    local ok, t = pcall(function() return enumClass.values() end)
    if not ok or type(t) ~= "table" then return "null" end
    local out = {}
    for i = 1, #t do out[#out + 1] = jsonString(tostring(t[i])) end
    return "[" .. table.concat(out, ",") .. "]"
end

-- write(text) appends text and a newline; lines are written in batches to keep file opens few.
function PzrTilesDump.run(write, scenario)
    local map = getSpriteManager(""):getNamedMap()
    local all = transformIntoKahluaTable(map)
    local names = {}
    for k, _ in pairs(all) do names[#names + 1] = k end
    table.sort(names)
    write('{"scenario":' .. jsonString(scenario) .. ',"kind":"meta","sprites":' .. #names
        .. ',"map_size":' .. tostring(map:size())
        .. ',"flag_types":' .. enumNames(IsoFlagType) .. ',"object_types":' .. enumNames(IsoObjectType) .. "}")
    local batch = {}
    for i, name in ipairs(names) do
        batch[#batch + 1] = spriteLine(scenario, i, name, all[name])
        if #batch >= 400 then
            write(table.concat(batch, "\n"))
            batch = {}
        end
    end
    if #batch > 0 then write(table.concat(batch, "\n")) end
    return #names
end
