-- Explore probe: random hair, beard and hair colour choice by outfit name (HairOutfitDefinitions).
local emit = ...
local N = 6000
local D = HairOutfitDefinitions
table.insert(D.haircutDefinition, { name = "Messy", onlyFor = "ZzO_HairA", minWorldAge = 0 })
table.insert(D.haircutDefinition, { name = "Short", onlyFor = "ZzO_HairA,ZzO_HairB", minWorldAge = 100000 })
table.insert(D.haircutOutfitDefinition, { outfit = "ZzO_HairA", haircut = "CrewCut:20;Picard:10" })
table.insert(D.haircutOutfitDefinition, { outfit = "ZzO_HairB", femaleHaircut = "Long:30;null:10", maleHaircut = "Recede:25;random:15", beard = "Full:30;null:20" })
table.insert(D.haircutOutfitDefinition, { outfit = "ZzO_HairC", haircut = "MohawkFan:100", beard = "Goatee:100" })
table.insert(D.haircutOutfitDefinition, { outfit = "ZzO_HairE", haircut = "Recede:70;Short:50", haircutColor = "0.1,0.2,0.3:40" })
table.insert(D.haircutOutfitDefinition, { outfit = "ZzO_Hair", haircutColor = "0.1,0.2,0.3:40" })
table.insert(D.haircutOutfitDefinition, { outfit = "ZzO_HairF", haircut = "null:100", beard = "null:100" })
table.insert(D.haircutOutfitDefinition, { outfit = "ZzO_HairG", haircut = "Recede:30", femaleHaircut = "Long:50" })
table.insert(D.haircutOutfitDefinition, { outfit = "zzo_hairH", haircut = "Recede:100" })
table.insert(D.haircutOutfitDefinition, { outfit = "ZzO_HairI", haircut = "Recede:100" })
table.insert(D.haircutOutfitDefinition, { outfit = "ZzO_HairI", haircut = "Short:100" })
local hs, bs = getHairStylesInstance(), getBeardStylesInstance()
local function hist(t)
  local k = {}
  for key, _ in pairs(t) do k[#k+1] = key end
  table.sort(k)
  local p = {}
  for _, key in ipairs(k) do p[#p+1] = (key == "" and "<empty>" or key) .. "=" .. t[key] end
  return table.concat(p, " ")
end
local function sample(f, name)
  local h = {}
  for i = 1, N do local r = f(name); h[r] = (h[r] or 0) + 1 end
  return h
end
-- expected valid set: styles that are not noChoose and not restricted for the outfit
local function validSet(list, outfit)
  local out = {}
  for i = 0, list:size() - 1 do
    local s = list:get(i)
    local ok = not s:isNoChoose()
    for _, d in ipairs(D.haircutDefinition) do
      if d.name == s:getName() then
        local only = false
        for o in string.gmatch(d.onlyFor or "", "[^,]+") do if o == outfit then only = true end end
        if not only then ok = false end
        if (d.minWorldAge or 0) > 0 then ok = false end   -- world age is 0 here
      end
    end
    if ok then out[#out+1] = s:getName() end
  end
  return out
end
for _, o in ipairs({ "ZzO_HairA", "ZzO_HairB", "ZzO_HairC", "ZzO_HairE", "ZzO_HairF", "ZzO_HairG", "zzo_hairH", "ZzO_HairH", "ZzO_HairI", "ZzO_None", "", "Punk" }) do
  emit("valid male " .. o .. " :: " .. #validSet(hs:getAllMaleStyles(), o) .. " " .. table.concat(validSet(hs:getAllMaleStyles(), o), ","))
  emit("valid female " .. o .. " :: " .. #validSet(hs:getAllFemaleStyles(), o) .. " " .. table.concat(validSet(hs:getAllFemaleStyles(), o), ","))
  emit("male " .. o .. " N=" .. N .. " :: " .. hist(sample(function(n) return hs:getRandomMaleStyle(n) end, o)))
  emit("female " .. o .. " N=" .. N .. " :: " .. hist(sample(function(n) return hs:getRandomFemaleStyle(n) end, o)))
  emit("beard " .. o .. " N=" .. N .. " :: " .. hist(sample(function(n) return bs:getRandomStyle(n) end, o)))
end
-- colours through a dressed survivor (the outfit names must exist: ZzO_Hair is defined by the ZzApp mod)
local d = SurvivorFactory.CreateSurvivor(SurvivorType.Neutral, false)
local common = d:getCommonHairColor()
local cl = {}
for i = 0, common:size() - 1 do cl[#cl+1] = tostring(common:get(i)) end
emit("common colours :: " .. common:size() .. " " .. table.concat(cl, " "))
for _, o in ipairs({ "ZzO_Hair", "ZzO_HairE", "ZzO_Names" }) do
  local hv = d:getHumanVisual()
  local h, other, seen = 0, 0, {}
  for i = 1, N do
    local iv = ItemVisuals.new()
    hv:dressInNamedOutfit(o, iv)
    hv:synchWithOutfit(hv:getOutfit())
    local c = tostring(hv:getHairColor())
    seen[c] = (seen[c] or 0) + 1
  end
  emit("colour " .. o .. " N=" .. N .. " :: " .. hist(seen))
end
emit("done")
