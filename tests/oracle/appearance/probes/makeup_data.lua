-- Explore probe (spec/render/models-materials.md, rules MM20 to MM30): what a make-up item is and which outfits dress it.
-- Part 1: for each make-up item type, its body location, make-up type, whether the clothing asset has a model, its base textures.
-- Part 2: whether any other worn location hides, alternates or excludes a make-up location (and the reverse).
-- Part 3: dress every outfit that names a make-up item N times (a survivor of the right sex) and count the make-up items worn, with the
--         position of the first make-up item in the worn list and the location order of the whole list.
-- Two header lines before this text may define OUTFITS = { {name, female, count}, ... } .
local emit = ...
local TYPES = {
  "FullFaceCamo1:MakeUp_CamoFullFace1", "FullFaceCamo2:MakeUp_CamoFullFace2", "FullFaceWarrior:MakeUp_BraveHeart",
  "FullFaceClown1:MakeUp_ClownFace1", "FullFaceClown2:MakeUp_ClownFace2", "FullFaceSkull1:MakeUp_SkullFace1", "FullFaceSkull2:MakeUp_SkullFace2",
  "EyesCrow:MakeUp_Crow", "EyesRedStripes1:MakeUp_RedStripes1", "EyesRedStripes2:MakeUp_RedStripes2", "EyesCamo1:MakeUp_CamoEyes1",
  "EyesCamo2:MakeUp_CamoEyes2", "EyesCamoStripes:MakeUp_CamoStripes", "EyesFootball:MakeUp_Football",
  "EyeShadowWhite:MakeUp_EyesShadowWhite", "EyeShadowLightBlue:MakeUp_EyesShadowLightBlue", "EyeShadowBlue:MakeUp_EyesShadowBlue",
  "EyeShadowRed:MakeUp_EyesShadowRed", "EyeShadowPink:MakeUp_EyesShadowPink", "EyeShadowGreen:MakeUp_EyesShadowGreen",
  "EyeShadowYellow:MakeUp_EyesShadowYellow",
  "LipsRed:MakeUp_LipsRed", "LipsLightBlue:MakeUp_LipsLightBlue", "LipsBlue:MakeUp_LipsBlue", "LipsBlack:MakeUp_LipsBlack",
  "LipsGreen:MakeUp_LipsGreen", "LipsPink:MakeUp_LipsPink", "RedLipStick:MakeUp_RedLipStick",
}
local function try(label, fn)
  local ok, res = pcall(fn)
  emit(label .. " :: " .. (ok and tostring(res) or ("ERR " .. tostring(res))))
end
for _, s in ipairs(TYPES) do
  local name, item = s:match("^(.-):(.*)$")
  try("item " .. item, function()
    local it = instanceItem("Base." .. item)
    local ci = it:getClothingItem()
    local bt = ci and ci:getBaseTextures()
    local list = {}
    if bt then for i = 0, bt:size() - 1 do list[#list + 1] = "[" .. tostring(bt:get(i)) .. "]" end end
    return string.format("loc=%s type=%s hasModel=%s male=[%s] baseTextures=%s tc=%s tint=%s hue=%s",
      tostring(it:getBodyLocation()), tostring(it:getMakeUpType()), tostring(ci and ci:hasModel()),
      tostring(ci and ci:getMaleModel()), table.concat(list, ","), tostring(ci and ci:getTextureChoices():size()),
      tostring(ci and ci:getAllowRandomTint()), tostring(ci and ci:getAllowRandomHue()))
  end)
end
try("mask_combined", function()
  local ci = instanceItem("Base.MakeUp_CamoFullFace1"):getClothingItem()
  return tostring(ci:getCombinedMask())
end)
try("locations", function()
  local g = BodyLocations.getGroup("Human")
  local n = g:size()
  local mk, ids = {}, {}
  for i = 0, n - 1 do
    local id = tostring(g:getLocationByIndex(i):getId())
    ids[#ids + 1] = i .. ":" .. id
    if id:lower():find("make") then mk[#mk + 1] = i end
  end
  local hideTo, hideFrom, altTo, exclusive = {}, {}, {}, {}
  for _, m in ipairs(mk) do
    local lm = g:getLocationByIndex(m):getId()
    for j = 0, n - 1 do
      local lj = g:getLocationByIndex(j):getId()
      if g:isHideModel(lj, lm) then hideTo[#hideTo + 1] = tostring(lj) .. ">" .. tostring(lm) end
      if g:isHideModel(lm, lj) then hideFrom[#hideFrom + 1] = tostring(lm) .. ">" .. tostring(lj) end
      if g:isAltModel(lj, lm) then altTo[#altTo + 1] = tostring(lj) .. ">" .. tostring(lm) end
      if lj ~= lm and g:isExclusive(lj, lm) then exclusive[#exclusive + 1] = tostring(lj) .. "x" .. tostring(lm) end
    end
  end
  emit("makeup_indices " .. table.concat(mk, ","))
  emit("hiddenBy " .. table.concat(hideTo, " "))
  emit("hides " .. table.concat(hideFrom, " "))
  emit("alt " .. table.concat(altTo, " "))
  emit("exclusive " .. table.concat(exclusive, " "))
  return "first 14 ids " .. table.concat(ids, ",", 1, 14)
end)
local surv = {}
surv[true] = SurvivorFactory.CreateSurvivor(SurvivorType.Neutral, true)
surv[false] = SurvivorFactory.CreateSurvivor(SurvivorType.Neutral, false)
local function sortedKeys(t)
  local k = {}
  for key, _ in pairs(t) do k[#k + 1] = key end
  table.sort(k, function(a, b) return tostring(a) < tostring(b) end)
  return k
end
for _, spec in ipairs(OUTFITS or {}) do
  local name, female, n = spec[1], spec[2], spec[3]
  local hv = surv[female]:getHumanVisual()
  local presence, combos, firstPos, total = {}, {}, {}, 0
  for i = 1, n do
    local iv = ItemVisuals.new()
    hv:dressInNamedOutfit(name, iv)
    local mk = {}
    local seq = {}
    for j = 0, iv:size() - 1 do
      local t = iv:get(j):getItemType()
      if t:find("MakeUp_") then
        mk[#mk + 1] = t:gsub("^Base%.MakeUp_", "")
        presence[t] = (presence[t] or 0) + 1
        firstPos[j] = (firstPos[j] or 0) + 1
      end
      seq[#seq + 1] = t:gsub("^Base%.", "")
    end
    table.sort(mk)
    local key = #mk == 0 and "none" or table.concat(mk, "+")
    combos[key] = (combos[key] or 0) + 1
    total = total + 1
    if i == 1 then emit("sample " .. name .. " female=" .. tostring(female) .. " :: " .. table.concat(seq, ">")) end
  end
  local parts = {}
  for _, k in ipairs(sortedKeys(presence)) do parts[#parts + 1] = k .. "=" .. presence[k] end
  emit("outfit " .. name .. " female=" .. tostring(female) .. " n=" .. total .. " :: " .. table.concat(parts, " "))
  parts = {}
  for _, k in ipairs(sortedKeys(combos)) do parts[#parts + 1] = k .. "=" .. combos[k] end
  emit("combos " .. name .. " female=" .. tostring(female) .. " :: " .. table.concat(parts, " "))
  parts = {}
  for _, k in ipairs(sortedKeys(firstPos)) do parts[#parts + 1] = k .. "=" .. firstPos[k] end
  emit("positions " .. name .. " female=" .. tostring(female) .. " :: " .. table.concat(parts, " "))
end
emit("done")
