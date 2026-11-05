local emit = ...
local function try(label, fn)
    local ok, r = pcall(fn)
    emit(label .. " => " .. (ok and tostring(r) or ("ERROR " .. tostring(r))))
end
TileGeometryManager.getInstance():init()
SpriteModelManager.getInstance():init()
local gm = TileGeometryManager.getInstance()
local l = gm:getGeometry("game", "furniture_bedding_01", 0, 0)
try("asBox", function() local b = l:get(0):asBox() return tostring(b) end)
try("field translate", function() local b = l:get(0):asBox() return tostring(b.translate) end)
try("field min x", function() local b = l:get(0):asBox() return b.min:x() end)
try("field min y", function() local b = l:get(0):asBox() return b.min:y() .. " " .. b.min:z() .. " max " .. b.max:x() .. " " .. b.max:y() .. " " .. b.max:z() end)
try("isBox", function() return tostring(l:get(0):isBox()) end)
local l2 = gm:getGeometry("game", "furniture_bedding_01", 0, 0)
try("cyl/poly any", function()
    for _, ts in ipairs({"vegetation_trees_01","walls_exterior_house_01","location_trailer_01"}) do
        local g = gm:getGeometry("game", ts, 0, 0)
        if g and g:size() > 0 then return ts .. " " .. tostring(g:get(0):isCylinder()) .. " " .. tostring(g:get(0):isPolygon()) end
    end
    return "none"
end)
try("tile props", function() return gm:getTileProperty("game", "furniture_bedding_01", 0, 0, "Translucent") end)
local sm = SpriteModelManager.getInstance():getTileProperties("game", "appliances_radio_01", 0, 0)
try("sm fields", function() return sm:getTranslate():x() .. " " .. sm:getRotate():y() .. " " .. tostring(sm:getAnimationName()) .. " " .. tostring(sm:getAnimationTime()) .. " " .. tostring(sm:getRuntimeString()) .. " " .. tostring(sm:getTextureName()) end)
