local emit = ...
local function try(label, f)
  local ok, r = pcall(f)
  emit(label .. " :: " .. (ok and tostring(r) or ("ERR " .. tostring(r))))
  return ok, r
end
local function methods(obj)
  local mt = getmetatable(obj); local names = {}
  if mt and mt.__index then for k, _ in pairs(mt.__index) do names[#names+1] = tostring(k) end end
  table.sort(names); return table.concat(names, " ")
end
local ok, d = try("create", function() return SurvivorFactory.CreateSurvivor(SurvivorType.Neutral, true) end)
if ok then
  try("desc methods", function() return methods(d) end)
  local hv = d:getHumanVisual()
  try("hv methods", function() return methods(hv) end)
  try("dress Police", function() d:dressInNamedOutfit("Police"); return "ok" end)
  local iv = ItemVisuals.new()
  try("itemvisuals methods", function() return methods(iv) end)
  try("dress2", function() hv:dressInNamedOutfit("Police", iv); return iv:size() end)
  for i = 0, iv:size() - 1 do
    local v = iv:get(i)
    if i == 0 then try("itemvisual methods", function() return methods(v) end) end
    emit("  v " .. tostring(v:getItemType()) .. " cn=" .. tostring(v:getClothingItemName()) .. " hue=" .. tostring(v:getHue()) .. " tint=" .. tostring(v:getTint()) .. " bt=" .. tostring(v:getBaseTexture()) .. " tc=" .. tostring(v:getTextureChoice()) )
  end
  emit("hair=" .. tostring(hv:getHairModel()) .. " beard=" .. tostring(hv:getBeardModel()) .. " hairColor=" .. tostring(hv:getHairColor()))
end
emit("done")
