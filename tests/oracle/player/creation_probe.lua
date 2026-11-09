-- F1 creation probe: what the engine does with a profession, a trait set and a fresh descriptor at character creation.
-- Reproduces the steps the new-game path and the create-player handler run, from Lua, for a script-made player:
-- descriptor with the profession's boosts, trait list with granted traits, apply traits, apply recipes.
local ctx = ...
local p0 = ctx.player()
local function perkrow(p)
  local t = {}
  for i = 0, PerkFactory.PerkList:size() - 1 do
    local pk = PerkFactory.PerkList:get(i)
    local lv, xp = p:getPerkLevel(pk:getType()), p:getXp():getXP(pk:getType())
    if lv ~= 0 or xp ~= 0 then t[#t+1] = tostring(pk:getType()) .. "=" .. lv .. "/" .. xp end
  end
  return table.concat(t, " ")
end
local function traitlist(p)
  local t = {}
  local list = p:getCharacterTraits():getKnownTraits()
  for i = 0, list:size() - 1 do t[#t+1] = tostring(list:get(i)) end
  table.sort(t)
  return table.concat(t, ",")
end
local function recipes(p)
  local t = {}
  local list = p:getKnownRecipes()
  for i = 0, list:size() - 1 do t[#t+1] = tostring(list:get(i)) end
  table.sort(t)
  return t
end
local function boostmap(p)
  local t = {}
  for k, v in pairs(transformIntoKahluaTable(p:getDescriptor():getXPBoostMap())) do t[#t+1] = tostring(k) .. "=" .. tostring(v) end
  table.sort(t)
  return table.concat(t, " ")
end
local n = 0
local function newp(desc)
  n = n + 1
  return IsoPlayer.new(getCell(), desc, p0:getX() + 3, p0:getY() + (n % 7), 0)
end
local function closure(list, def, seen)
  -- granted traits, and the traits those grant (as the creation screen adds them)
  local g = def:getGrantedTraits()
  for i = 0, g:size() - 1 do
    local t = g:get(i)
    if not seen[tostring(t)] then
      seen[tostring(t)] = true
      list:add(t)
      closure(list, CharacterTraitDefinition.getCharacterTraitDefinition(t), seen)
    end
  end
end
local function snapshot(kind, name, p, extra)
  local row = { kind = kind, name = name, perks = perkrow(p), traits = traitlist(p), boost = boostmap(p), weight = p:getNutrition():getWeight(),
    maxw = p:getMaxWeight(), recipes = table.concat(recipes(p), ";"), nrecipes = #recipes(p), prof = tostring(p:getDescriptor():getCharacterProfession()) }
  if extra then for k, v in pairs(extra) do row[k] = v end end
  ctx.emit(row)
end

-- A. every profession
local profs = CharacterProfessionDefinition.getProfessions()
for i = 0, profs:size() - 1 do
  local def = profs:get(i)
  local desc = SurvivorFactory.CreateSurvivor()
  desc:setProfessionSkills(def)
  desc:setCharacterProfession(def:getType())
  local list = ArrayList.new()
  closure(list, def, {})
  local p = newp(desc)
  p:applyTraits(list)
  p:applyProfessionRecipes()
  p:applyCharacterTraitsRecipes()
  snapshot("prof", tostring(def:getType()), p, { cost = def:getCost() })
end
-- B. every trait alone (unemployed), with the traits it grants
local traits = CharacterTraitDefinition.getTraits()
for i = 0, traits:size() - 1 do
  local def = traits:get(i)
  local desc = SurvivorFactory.CreateSurvivor()
  local list = ArrayList.new()
  list:add(def:getType())
  closure(list, def, { [tostring(def:getType())] = true })
  local p = newp(desc)
  p:applyTraits(list)
  p:applyProfessionRecipes()
  p:applyCharacterTraitsRecipes()
  snapshot("trait", tostring(def:getType()), p, { cost = def:getCost(), free = tostring(def:isFree()) })
end
-- C. no traits, no profession, with and without the apply step
do
  local p = newp(SurvivorFactory.CreateSurvivor())
  snapshot("plain", "fresh_no_apply", p)
  p:applyTraits(ArrayList.new())
  snapshot("plain", "applied_empty", p)
end

-- D. the connected bot's character (made by the server's create-player handler): inventory, worn, place, direction, start state
local function inv_list(c, depth)
  local t = {}
  local items = c:getItems()
  for i = 0, items:size() - 1 do
    local it = items:get(i)
    local s = it:getFullType()
    if it:IsInventoryContainer() then s = s .. "[" .. inv_list(it:getInventory(), depth + 1) .. "]" end
    t[#t+1] = s
  end
  return table.concat(t, ",")
end
local function startstate(tag, p)
  local row = { kind = "start", tag = tag }
  local function f(name, fn) local ok, v = pcall(fn) row[name] = ok and ((type(v) == "number" or type(v) == "boolean") and v or tostring(v)) or ("ERR " .. tostring(v)) end
  f("x", function() return p:getX() end) f("y", function() return p:getY() end) f("z", function() return p:getZ() end)
  f("dir", function() return p:getDir() end) f("inv", function() return inv_list(p:getInventory(), 0) end)
  f("inv_weight", function() return p:getInventory():getCapacityWeight() end) f("cap", function() return p:getInventory():getCapacity() end)
  f("maxw", function() return p:getMaxWeight() end) f("nutrition_w", function() return p:getNutrition():getWeight() end)
  f("cal", function() return p:getNutrition():getCalories() end) f("carb", function() return p:getNutrition():getCarbohydrates() end)
  f("lip", function() return p:getNutrition():getLipids() end) f("prot", function() return p:getNutrition():getProteins() end)
  f("health", function() return p:getBodyDamage():getHealth() end) f("overall", function() return p:getBodyDamage():getOverallBodyHealth() end)
  f("btemp", function() return p:getBodyDamage():getTemperature() end) f("female", function() return p:isFemale() end)
  f("forename", function() return p:getDescriptor():getForename() end) f("surname", function() return p:getDescriptor():getSurname() end)
  f("voice", function() return p:getDescriptor():getVoicePrefix() end) f("primary", function() return p:getPrimaryHandItem() end)
  f("secondary", function() return p:getSecondaryHandItem() end) f("god", function() return p:isGodMod() end) f("ghost", function() return p:isGhostMode() end)
  f("sneaking", function() return p:isSneaking() end) f("running", function() return p:isRunning() end)
  f("alive", function() return p:isAlive() end) f("fitness_stat", function() return p:getFitness() ~= nil end)
  f("worn", function()
    local worn = p:getWornItems()
    local w = {}
    for i = 0, worn:size() - 1 do local it = worn:getItemByIndex(i) if it then w[#w+1] = tostring(worn:getLocation(it)) .. "=" .. it:getFullType() end end
    return table.concat(w, ",") end)
  local s = p:getStats()
  for _, nme in ipairs({ "ANGER","BOREDOM","DISCOMFORT","ENDURANCE","FATIGUE","FITNESS","FOOD_SICKNESS","HUNGER","IDLENESS","INTOXICATION","MORALE","NICOTINE_WITHDRAWAL","PAIN","PANIC","POISON","SANITY","SICKNESS","STRESS","TEMPERATURE","THIRST","UNHAPPINESS","WETNESS","ZOMBIE_FEVER","ZOMBIE_INFECTION" }) do
    f("stat." .. nme, function() return s:get(CharacterStat[nme]) end)
  end
  ctx.emit(row)
end
startstate("bot", p0)
startstate("script_made", newp(SurvivorFactory.CreateSurvivor()))

-- E. exercise regularity at the start for the three professions that get one, against a control (player:getFitness():init() as the new-game event does)
local function regularity_row(profname, trials)
  local def
  local profs2 = CharacterProfessionDefinition.getProfessions()
  for i = 0, profs2:size() - 1 do if tostring(profs2:get(i):getType()) == profname then def = profs2:get(i) end end
  local vals = {}
  for t = 1, trials do
    local desc = SurvivorFactory.CreateSurvivor()
    desc:setProfessionSkills(def)
    desc:setCharacterProfession(def:getType())
    local p = newp(desc)
    p:getFitness():init()
    local row = {}
    for _, ex in ipairs({ "squats", "pushups", "situps", "burpees", "barbellcurl", "dumbbellpress", "bicepscurl" }) do
      local ok, v = pcall(function() return p:getFitness():getRegularity(ex) end)
      row[#row+1] = ex .. "=" .. (ok and tostring(v) or "ERR")
    end
    vals[#vals+1] = table.concat(row, " ")
  end
  ctx.emit({ kind = "regularity", prof = profname, trials = vals })
end
for _, pn in ipairs({ "base:unemployed", "base:fitnessinstructor", "base:fireofficer", "base:securityguard", "base:veteran" }) do regularity_row(pn, 12) end

-- F. profession names as the lookup tables see them
do
  local names = {}
  local profs3 = CharacterProfessionDefinition.getProfessions()
  for i = 0, profs3:size() - 1 do
    local t = profs3:get(i):getType()
    names[#names+1] = tostring(t) .. "|" .. tostring(t:getName()) .. "|" .. tostring(ClothingSelectionDefinitions and ClothingSelectionDefinitions[t:getName()] ~= nil)
  end
  ctx.emit({ kind = "profnames", names = table.concat(names, ";") })
end

-- G. profession plus traits (boosts of the descriptor and of the traits add; levels clamp to 0..10; boost map holds min(3, level))
local function findprof(name) local l = CharacterProfessionDefinition.getProfessions() for i = 0, l:size() - 1 do if tostring(l:get(i):getType()) == name then return l:get(i) end end end
local function findtrait(name) local l = CharacterTraitDefinition.getTraits() for i = 0, l:size() - 1 do if tostring(l:get(i):getType()) == name then return l:get(i) end end end
local function combo(profname, tnames)
  local def = findprof(profname)
  local desc = SurvivorFactory.CreateSurvivor()
  desc:setProfessionSkills(def)
  desc:setCharacterProfession(def:getType())
  local list = ArrayList.new()
  closure(list, def, {})
  for _, tn in ipairs(tnames) do
    local td = findtrait(tn)
    local seen = {}
    list:add(td:getType())
    closure(list, td, { [tn] = true })
  end
  local p = newp(desc)
  p:applyTraits(list)
  p:applyProfessionRecipes()
  p:applyCharacterTraitsRecipes()
  snapshot("combo", profname .. "+" .. table.concat(tnames, "+"), p)
end
combo("base:carpenter", { "base:handy" })
combo("base:carpenter", { "base:handy", "base:fit", "base:strong" })
combo("base:fitnessinstructor", { "base:athletic", "base:strong" })
combo("base:fitnessinstructor", { "base:unfit", "base:weak" })
combo("base:farmer", { "base:feeble" })
combo("base:unemployed", { "base:weightgain" })
combo("base:unemployed", { "base:obese", "base:athletic" })
combo("base:veteran", { "base:brave" })
combo("base:doctor", { "base:firstaid" })

-- H. the level handler that rewrites the Fitness and Strength traits: raise one level at a time from 0
for _, perkname in ipairs({ "Strength", "Fitness" }) do
  local p = newp(SurvivorFactory.CreateSurvivor())
  local steps = {}
  for lvl = 1, 10 do
    p:LevelPerk(Perks[perkname])
    steps[#steps+1] = lvl .. ":" .. p:getPerkLevel(Perks[perkname]) .. ":" .. traitlist(p)
  end
  ctx.emit({ kind = "levelhandler", perk = perkname, steps = table.concat(steps, " | ") })
end
ctx.emit({ kind = "end" })
