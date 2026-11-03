-- Explore probe (spec writer, tile definitions): what the sprite manager and a sprite expose to Lua.
local emit = ...
local sm = getSpriteManager("")
local map = sm:getNamedMap()
emit("named map size " .. tostring(map:size()))
local t = transformIntoKahluaTable(map)
local n = 0
for k, v in pairs(t) do n = n + 1 end
emit("table entries " .. n)
local spr = map:get("constructedobjects_signs_01_96")
emit("sign sprite " .. tostring(spr))
local mt = getmetatable(spr)
local names = {}
for k, v in pairs(mt.__index) do if type(k) == "string" then names[#names + 1] = k end end
table.sort(names)
emit("sprite methods " .. table.concat(names, ","))
local props = spr:getProperties()
local pm = getmetatable(props)
names = {}
for k, v in pairs(pm.__index) do if type(k) == "string" then names[#names + 1] = k end end
table.sort(names)
emit("props methods " .. table.concat(names, ","))
local pn = props:getPropertyNames()
local out = {}
for i = 0, pn:size() - 1 do out[#out + 1] = pn:get(i) .. "=" .. tostring(props:get(pn:get(i))) end
emit("sign props " .. table.concat(out, ";"))
local fl = props:getFlagsList()
out = {}
for i = 0, fl:size() - 1 do out[#out + 1] = tostring(fl:get(i)) end
emit("sign flags " .. table.concat(out, ","))
emit("sign id " .. tostring(spr:getID()) .. " type " .. tostring(spr:getTileType()) .. " name " .. tostring(spr:getName()))
local ok, e = pcall(function() return IsoFlagType.fromIndex(0) end)
emit("flag fromIndex " .. tostring(ok) .. " " .. tostring(e))
ok, e = pcall(function() return IsoFlagType.values() end)
emit("flag values " .. tostring(ok) .. " " .. tostring(e))
local odd = {}
for k, v in pairs(t) do
    if type(k) ~= "string" or not string.find(k, "_%d+$") then odd[#odd + 1] = tostring(k) end
end
table.sort(odd)
emit("names without _N suffix " .. #odd .. ": " .. table.concat(odd, " | ", 1, math.min(#odd, 60)))
local g = map:get("d_streetcracks_1_0")
emit("dup tileset sprite id " .. tostring(g:getID()))
local j = map:get("jumbo_tree_01_0")
emit("jumbo " .. tostring(j and j:getID()))
local tex = 0
for k, v in pairs(t) do if not v:hasNoTextures() then tex = tex + 1 end end
emit("sprites with textures " .. tex)
