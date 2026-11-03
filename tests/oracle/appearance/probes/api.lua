-- Explore probe: which appearance-related Lua functions exist and what the managers return.
local emit = ...
local function methods(obj)
  local mt = getmetatable(obj)
  local names = {}
  if mt and mt.__index then
    for k, _ in pairs(mt.__index) do names[#names+1] = tostring(k) end
  end
  table.sort(names)
  return table.concat(names, " ")
end
local function try(label, f)
  local ok, r = pcall(f)
  emit(label .. " :: " .. (ok and tostring(r) or ("ERR " .. tostring(r))))
end
try("getAllOutfits(true).size", function() return getAllOutfits(true):size() end)
try("getAllOutfits(false).size", function() return getAllOutfits(false):size() end)
try("getAllHairStyles(true).size", function() return getAllHairStyles(true):size() end)
try("getAllHairStyles(false).size", function() return getAllHairStyles(false):size() end)
try("getAllBeardStyles.size", function() return getAllBeardStyles():size() end)
try("getAllVoiceStyles.size", function() return getAllVoiceStyles():size() end)
try("hs methods", function() return methods(getHairStylesInstance()) end)
try("bs methods", function() return methods(getBeardStylesInstance()) end)
try("vs methods", function() return methods(getVoiceStylesInstance()) end)
try("hairstyle methods", function() return methods(getHairStylesInstance():getAllMaleStyles():get(1)) end)
try("beardstyle methods", function() return methods(getBeardStylesInstance():getAllStyles():get(1)) end)
try("voicestyle methods", function() return methods(getAllVoiceStyles():get(0)) end)
local it = getScriptManager():getItem("Base.Shirt_Denim")
try("item shirt", function() return tostring(it) end)
try("item clothingItem", function() return tostring(it:getClothingItem()) end)
try("item methods clothing", function()
  local mt = getmetatable(it); local n = {}
  for k, _ in pairs(mt.__index) do local s = tostring(k); if s:lower():find("cloth") or s:lower():find("visual") or s:lower():find("outfit") then n[#n+1]=s end end
  table.sort(n); return table.concat(n, " ") end)
try("getClothingItemAsset", function() local c = it:getClothingItemAsset(); return methods(c) end)
-- global function names containing outfit/hair/beard/voice/cloth/decal
local g = {}
for k, v in pairs(_G) do
  local s = tostring(k):lower()
  if type(v) == "function" and (s:find("outfit") or s:find("hair") or s:find("beard") or s:find("voice") or s:find("clothing") or s:find("decal")) then g[#g+1] = tostring(k) end
end
table.sort(g)
emit("globals :: " .. table.concat(g, " "))
emit("done")
