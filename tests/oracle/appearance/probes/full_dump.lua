-- Explore probe: everything Lua can read about the appearance data of the stock install.
-- Lines: "<kind> <key> :: <value>" (kind = outfits, hair, beard, voice, cloth, decal).
local emit = ...
local function js(list)
  local t = {}
  for i = 0, list:size() - 1 do t[#t+1] = tostring(list:get(i)) end
  return table.concat(t, "|")
end
emit("outfits female :: " .. js(getAllOutfits(true)))
emit("outfits male :: " .. js(getAllOutfits(false)))
emit("hairsorted female :: " .. js(getAllHairStyles(true)))
emit("hairsorted male :: " .. js(getAllHairStyles(false)))
emit("beardsorted all :: " .. js(getAllBeardStyles()))
local hs = getHairStylesInstance()
local function dumpHair(g, list)
  local names = {}
  for i = 0, list:size() - 1 do
    local s = list:get(i)
    names[#names+1] = s:getName()
    local alts = {}
    for _, c in ipairs({"default","Group01","Group02","Group03","Group04","Group05","Group06","Group07","nohair","nohairnobeard","nobeard","zzNone"}) do
      alts[#alts+1] = c .. ">" .. tostring(s:getAlternate(c))
    end
    emit("hair " .. g .. " " .. i .. " " .. s:getName() .. " :: level=" .. s:getLevel() .. " trim=" .. js(s:getTrimChoices()) .. " attached=" .. tostring(s:isAttachedHair()) .. " grow=" .. tostring(s:isGrowReference()) .. " nochoose=" .. tostring(s:isNoChoose()) .. " valid=" .. tostring(s:isValid()) .. " alts=" .. table.concat(alts, ","))
  end
end
dumpHair("female", hs:getAllFemaleStyles())
dumpHair("male", hs:getAllMaleStyles())
local bs = getBeardStylesInstance()
local bl = bs:getAllStyles()
for i = 0, bl:size() - 1 do
  local s = bl:get(i)
  emit("beard " .. i .. " " .. s:getName() .. " :: level=" .. s:getLevel() .. " trim=" .. js(s:getTrimChoices()) .. " valid=" .. tostring(s:isValid()))
end
local vl = getVoiceStylesInstance():getAllStyles()
for i = 0, vl:size() - 1 do
  local s = vl:get(i)
  emit("voice " .. i .. " " .. s:getName() .. " :: prefix=" .. s:getPrefix() .. " type=" .. s:getVoiceType() .. " body=" .. s:getBodyTypeDefault() .. " valid=" .. tostring(s:isValid()))
end
local vl2 = getAllVoiceStyles()
local t = {}
for i = 0, vl2:size() - 1 do t[#t+1] = vl2:get(i):getName() end
emit("voicesorted all :: " .. table.concat(t, "|"))
emit("text Hair_Bald :: " .. tostring(getText("IGUI_Hair_Bald")) .. " Beard_Full=" .. tostring(getText("IGUI_Beard_Full")) .. " Voice_Kate=" .. tostring(getText("IGUI_Voice_Kate")))
-- clothing assets
local all = getScriptManager():getAllItems()
local n = 0
for i = 0, all:size() - 1 do
  local it = all:get(i)
  local ok, c = pcall(function() return it:getClothingItemAsset() end)
  if ok and c ~= nil then
    n = n + 1
    local o, line = pcall(function()
      return "script=" .. it:getFullName() .. " item=" .. tostring(it:getClothingItem())
        .. " asset=" .. tostring(c)
        .. " male=" .. tostring(c:getMaleModel()) .. " female=" .. tostring(c:getFemaleModel())
        .. " altmale=" .. tostring(c:getAltMaleModel()) .. " altfemale=" .. tostring(c:getAltFemaleModel())
        .. " hasModel=" .. tostring(c:hasModel())
        .. " base=" .. js(c:getBaseTextures()) .. " choices=" .. js(c:getTextureChoices())
        .. " spawn=" .. js(c:getSpawnWith())
        .. " hue=" .. tostring(c:getAllowRandomHue()) .. " tint=" .. tostring(c:getAllowRandomTint())
        .. " decal=" .. tostring(c:getDecalGroup()) .. " hat=" .. tostring(c:isHat()) .. " mask=" .. tostring(c:isMask())
        .. " empty=" .. tostring(c:isEmpty()) .. " ready=" .. tostring(c:isReady())
    end)
    emit("cloth " .. it:getFullName() .. " :: " .. (o and line or ("ERR " .. tostring(line))))
  end
end
emit("cloth count :: " .. n)
-- decal group expansion per clothing item
for i = 0, all:size() - 1 do
  local it = all:get(i)
  local ok, c = pcall(function() return it:getClothingItemAsset() end)
  if ok and c ~= nil and c:getDecalGroup() ~= nil then
    local o, line = pcall(function()
      local inst = instanceItem(it:getFullName())
      return "group=" .. tostring(c:getDecalGroup()) .. " list=" .. js(getAllDecalNamesForItem(inst))
    end)
    emit("decals " .. it:getFullName() .. " :: " .. (o and line or ("ERR " .. tostring(line))))
  end
end
-- style lookups
local function nm(s) if s == nil then return "nil" end return s:getName() end
for _, q in ipairs({"", "bald", "BALD", "Picard", "picard", "PICARD", "nonexistent", "zzhairm1", "ZZHAIRM1", "zzhairdup", "bob", "BOB", " "}) do
  emit("find male [" .. q .. "] :: " .. nm(hs:FindMaleStyle(q)) .. "  female :: " .. nm(hs:FindFemaleStyle(q)) .. "  beard :: " .. nm(bs:FindStyle(q)) .. "  voice :: " .. nm(getVoiceStylesInstance():FindStyle(q)))
end
for _, q in ipairs({"VoiceMale", "voicemale", "VOICEFEMALE", "ZzVoice", "zzvoice", "ZZVOICE", "ZzVoiceOther", ""}) do
  local v = getVoiceStylesInstance():FindStyle(q)
  emit("find voice prefix [" .. q .. "] :: " .. (v and (v:getName() .. "/" .. v:getVoiceType()) or "nil"))
end
for _, g in ipairs({"male", "female"}) do
  local st = (g == "male") and hs:FindMaleStyle("Recede") or hs:FindFemaleStyle("Spike")
  for _, cat in ipairs({"default", "Group01", "group01", "GROUP02", "Group03", "nohair", "NoHair", "nohairnobeard", "NOHAIRNOBEARD", "nobeard", "zz"}) do
    local r = hs:getAlternateForHat(st, cat)
    emit("altforhat " .. g .. " " .. nm(st) .. " [" .. cat .. "] :: " .. nm(r))
  end
end
emit("done")
