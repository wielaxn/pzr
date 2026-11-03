local emit = ...
local c = getScriptManager():getItem("ZzApp.ZzP_Empty"):getClothingItemAsset()
emit("ZzP_Empty sizes :: base=" .. c:getBaseTextures():size() .. " choices=" .. c:getTextureChoices():size() .. " spawn=" .. c:getSpawnWith():size() .. " male=[" .. tostring(c:getMaleModel()) .. "] hasModel=" .. tostring(c:hasModel()))
local d = getScriptManager():getItem("ZzApp.ZzP_Order"):getClothingItemAsset()
emit("ZzP_Order sizes :: base=" .. d:getBaseTextures():size() .. " choices=" .. d:getTextureChoices():size())
emit("done")
