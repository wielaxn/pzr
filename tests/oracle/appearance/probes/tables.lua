-- Explore probe: the tables that the dressing rules take as input (body locations, default clothing, hair
-- definitions, common hair colours), read through the Lua view the game gives.
-- Lines: "<kind> <key> :: <value>".
local emit = ...
local g = BodyLocations.getGroup("Human")
local locs = g:getAllLocations()
local ids = {}
for i = 0, locs:size() - 1 do
  local l = locs:get(i)
  ids[#ids+1] = tostring(l:getId())
  emit("location " .. i .. " " .. tostring(l:getId()) .. " :: multi=" .. tostring(l:isMultiItem()))
end
emit("location count :: " .. #ids)
local okMethod = nil
for i = 0, locs:size() - 1 do
  local a = locs:get(i)
  local ex = {}
  for j = 0, locs:size() - 1 do
    local b = locs:get(j)
    local ok, r = pcall(function() return a:isExclusive(b:getId()) end)
    if not ok then emit("exclusive error " .. tostring(r)); break end
    if r then ex[#ex+1] = tostring(b:getId()) end
  end
  emit("exclusive " .. tostring(a:getId()) .. " :: " .. table.concat(ex, ","))
end
local function listText(t)
  local out = {}
  for _, v in ipairs(t) do out[#out+1] = tostring(v) end
  return table.concat(out, "|")
end
for _, sub in ipairs({ "Pants", "TShirt", "TShirtDecal", "Vest" }) do
  for _, form in ipairs({ "hue", "texture", "tint" }) do
    local list = DefaultClothing[sub] and DefaultClothing[sub][form]
    emit("default " .. sub .. " " .. form .. " :: " .. (list and (#list .. " " .. listText(list)) or "nil"))
  end
end
local function fieldsOf(t)
  local keys = {}
  for k, _ in pairs(t) do keys[#keys+1] = tostring(k) end
  table.sort(keys)
  local out = {}
  for _, k in ipairs(keys) do out[#out+1] = k .. "=" .. tostring(t[k]) end
  return table.concat(out, "\t")
end
for i, d in ipairs(HairOutfitDefinitions.haircutDefinition) do emit("haircutDefinition " .. i .. " :: " .. fieldsOf(d)) end
for i, d in ipairs(HairOutfitDefinitions.haircutOutfitDefinition) do emit("haircutOutfitDefinition " .. i .. " :: " .. fieldsOf(d)) end
local d = SurvivorFactory.CreateSurvivor(SurvivorType.Neutral, false)
local common = d:getCommonHairColor()
local cl = {}
for i = 0, common:size() - 1 do cl[#cl+1] = tostring(common:get(i)) end
emit("common colours :: " .. common:size() .. " " .. table.concat(cl, " "))
emit("done")
