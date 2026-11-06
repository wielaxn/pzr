-- s7: can the creation-time handling of traits be reached from a script (applyTraits, modifyTraitXPBoost), and the small stores around skills
local ctx = ...
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local function state(p)
  local t = {}
  local list = p:getCharacterTraits():getKnownTraits()
  for i = 0, list:size() - 1 do t[#t+1] = tostring(list:get(i)) end
  local lv = {}
  for _, perk in ipairs({ Perks.Fitness, Perks.Strength, Perks.Woodwork, Perks.Sprinting, Perks.Cooking }) do lv[#lv+1] = tostring(perk) .. "=" .. p:getPerkLevel(perk) .. "/" .. p:getXp():getXP(perk) end
  return "traits=" .. table.concat(t, ",") .. " levels=" .. table.concat(lv, " ") .. " boost=" .. tostring(p:getDescriptor():getXPBoostMap())
end
try("fresh", function() return state(newp()) end)
try("applyTraits list of strings", function() local p = newp() local l = ArrayList.new() l:add("base:athletic") l:add("base:handy") p:applyTraits(l) return state(p) end)
try("applyTraits after add", function() local p = newp() p:getCharacterTraits():add(CharacterTrait.ATHLETIC) p:getCharacterTraits():add(CharacterTrait.HANDY) p:applyTraits(ArrayList.new()) return state(p) end)
try("modifyTraitXPBoost add athletic", function() local p = newp() p:modifyTraitXPBoost(CharacterTrait.ATHLETIC, false) return state(p) end)
try("modifyTraitXPBoost remove athletic", function() local p = newp() p:modifyTraitXPBoost(CharacterTrait.ATHLETIC, true) return state(p) end)
try("modifyTraitXPBoost add handy", function() local p = newp() p:modifyTraitXPBoost(CharacterTrait.HANDY, false) return state(p) end)
try("setProfessionSkills then fresh player", function()
  local desc = SurvivorFactory.CreateSurvivor()
  local defs = CharacterProfessionDefinition.getProfessions()
  for i = 0, defs:size() - 1 do if tostring(defs:get(i):getType()) == "base:carpenter" then desc:setProfessionSkills(defs:get(i)) end end
  local p = IsoPlayer.new(getCell(), desc, p0:getX() + 3, p0:getY(), 0)
  return state(p) end)
-- stores
local B = "Base.BookCarpentry1"
try("literature read store", function()
  local p = newp()
  local a = tostring(p:isLiteratureRead(B))
  p:addReadLiterature(B)
  local item = instanceItem(B)
  return a .. " -> " .. tostring(p:isLiteratureRead(B)) .. " list=" .. tostring(p:getReadLiterature()) .. " pages=" .. tostring(p:getAlreadyReadPages(B)) .. " itemPages=" .. tostring(item:getAlreadyReadPages()) end)
try("setAlreadyReadPages", function() local p = newp() p:setAlreadyReadPages(B, 100) return tostring(p:getAlreadyReadPages(B)) .. " " .. tostring(p:isLiteratureRead(B)) end)
try("setAlreadyReadPages beyond", function() local p = newp() p:setAlreadyReadPages(B, 5000) return tostring(p:getAlreadyReadPages(B)) .. " " .. tostring(p:isLiteratureRead(B)) end)
try("item data", function() local it = instanceItem(B) return it:getNumberOfPages() .. " " .. it:getLvlSkillTrained() .. " " .. it:getNumLevelsTrained() .. " " .. it:getMaxLevelTrained() .. " " .. tostring(it:getSkillTrained()) end)
-- level helpers
try("getLevelUpMultiplier", function() local p = newp() return tostring(p:getLevelUpMultiplier(Perks.Cooking)) end)
try("setLevelUpMultiplier", function() local p = newp() p:setLevelUpMultiplier(Perks.Cooking, 2.0) return tostring(p:getLevelUpMultiplier(Perks.Cooking)) end)
try("getLevelMaxForXp", function() local p = newp() return tostring(p:getLevelMaxForXp()) end)
try("getLevelUpLevels", function() local p = newp() return tostring(p:getLevelUpLevels()) end)
try("getXpForLevel", function() local p = newp() local t = {} for l = 0, 10 do t[#t+1] = tostring(p:getXpForLevel(l)) end return table.concat(t, ",") end)
try("getPerkToUnit", function() local p = newp() return tostring(p:getPerkToUnit()) end)
try("getPerkInfo", function() local p = newp() return tostring(p:getPerkInfo(Perks.Cooking)) end)
-- mods by level
for _, perk in ipairs({ Perks.Lightfoot, Perks.Nimble, Perks.Sprinting, Perks.Sneak }) do
  for _, level in ipairs({ 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 }) do
    local p = newp(); p:setPerkLevelDebug(perk, level)
    local r = {}
    for _, fn in ipairs({ "getLightfootMod", "getNimbleMod", "getSprintMod", "getSneakSpotMod", "getSneakLimpSpeedScale", "getBarricadeStrengthMod", "getMetalBarricadeStrengthMod" }) do
      local ok, v = pcall(function() return p[fn](p) end)
      r[#r+1] = fn .. "=" .. (ok and tostring(v) or "err")
    end
    ctx.emit({label = "mods " .. tostring(perk) .. " " .. level, v = table.concat(r, " ")})
  end
end
ctx.emit({kind = "end"})
