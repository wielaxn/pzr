local ctx_outer = ...
do local ok, err = pcall(function()
-- F1 creation probe: what the engine does with a profession, a trait set and a fresh descriptor at character creation.
-- Reproduces the steps the new-game path and the create-player handler run, from Lua, for a script-made player:
-- descriptor with the profession's boosts, trait list with granted traits, apply traits, apply recipes.
local ctx = ctx_outer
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


end)
if not ok then ctx_outer.emit({ kind = "part_error", part = 1, err = tostring(err) }) end end
do local ok, err = pcall(function()
-- F1 probe 2: the shipped creation-screen Lua run on the dedicated server with plain tables as "self":
-- the point balance, the negative-trait penalty, and the random default outfit. Reports require errors instead of failing.
local ctx = ctx_outer
local p0 = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({ label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v) })
  return ok and v or nil
end
try("require profession screen", function() require("OptionScreens/CharacterCreationProfession") return "ok" end)
try("require main screen", function() require("OptionScreens/CharacterCreationMain") return "ok" end)
try("have CharacterCreationProfession", function() return tostring(CharacterCreationProfession ~= nil) .. " " .. tostring(CharacterCreationMain ~= nil) end)

-- points: mock selected list
local function mock(point_to_spend, cost, costs)
  local items = {}
  for _, c in ipairs(costs or {}) do items[#items+1] = { item = { getCost = function() return c end } } end
  return { pointToSpend = point_to_spend, cost = cost, listboxTraitSelected = { items = items } }
end
local opt = getSandboxOptions():getOptionByName("NegativeTraitsPenalty")
for pen = 1, 4 do
  opt:setValue(pen)
  for _, nneg in ipairs({ 0, 1, 2, 3, 4, 5, 6, 7, 8 }) do
    local costs = {}
    for i = 1, nneg do costs[#costs+1] = -2 end
    local self = mock(0, 8, costs)
    local r = try("points pen=" .. pen .. " neg=" .. nneg, function() return CharacterCreationProfession.PointToSpend(self) .. "/" .. CharacterCreationProfession.negativeTraitOffset(self) end)
  end
end
opt:setValue(1)

-- outfit: presence rate of each body location and item choice, default list and profession list
local function outfit_stats(prof_key, female, trials)
  local presence, picks = {}, {}
  for t = 1, trials do
    local desc = SurvivorFactory.CreateSurvivor()
    desc:setFemale(female)
    MainScreen = MainScreen or { instance = {} }
    MainScreen.instance.desc = desc
    local self = { clothingDebugCreated = false }
    local default = ClothingSelectionDefinitions.default
    CharacterCreationMain.dressWithDefinitions(self, female and default.Female or default.Male, true)
    local prof = ClothingSelectionDefinitions[prof_key]
    if prof then CharacterCreationMain.dressWithDefinitions(self, female and prof.Female or (prof.Male or prof.Female), false) end
    local worn = desc:getWornItems()
    for i = 0, worn:size() - 1 do
      local it = worn:getItemByIndex(i)
      if it then
        local loc = tostring(worn:getLocation(it))
        presence[loc] = (presence[loc] or 0) + 1
        local key = loc .. "=" .. it:getFullType()
        picks[key] = (picks[key] or 0) + 1
      end
    end
  end
  local pr, pk = {}, {}
  for k, v in pairs(presence) do pr[#pr+1] = k .. ":" .. v end
  for k, v in pairs(picks) do pk[#pk+1] = k .. ":" .. v end
  table.sort(pr) table.sort(pk)
  ctx.emit({ kind = "outfit", prof = prof_key, female = female, trials = trials, presence = table.concat(pr, " "), picks = table.concat(pk, " ") })
end
try("outfit default f", function() outfit_stats("default_only", true, 400) return "done" end)
try("outfit default m", function() outfit_stats("default_only", false, 400) return "done" end)
try("outfit police f", function() outfit_stats("policeofficer", true, 300) return "done" end)
try("outfit police m", function() outfit_stats("policeofficer", false, 300) return "done" end)
try("outfit chef m", function() outfit_stats("chef", false, 200) return "done" end)
-- names
try("random names", function()
  local t = {}
  for i = 1, 6 do local d = SurvivorFactory.CreateSurvivor() t[#t+1] = (d:isFemale() and "F " or "M ") .. d:getForename() .. " " .. d:getSurname() end
  return table.concat(t, "; ")
end)


end)
if not ok then ctx_outer.emit({ kind = "part_error", part = 2, err = tostring(err) }) end end
do local ok, err = pcall(function()
-- F1 probe 3: the starting items the new-game event gives, per profession and trait, by firing the event on a script-made player.
local ctx = ctx_outer
local p0 = ctx.player()
local n = 0
local function newp(desc)
  n = n + 1
  return IsoPlayer.new(getCell(), desc, p0:getX() + 3, p0:getY() + (n % 7), 0)
end
local function inv_list(c)
  local t = {}
  local items = c:getItems()
  for i = 0, items:size() - 1 do
    local it = items:get(i)
    local s = it:getFullType()
    if it:IsInventoryContainer() then s = s .. "[" .. inv_list(it:getInventory()) .. "]" end
    t[#t+1] = s
  end
  table.sort(t)
  return table.concat(t, ",")
end
local function made(def_prof, traitdefs)
  local desc = SurvivorFactory.CreateSurvivor()
  if def_prof then desc:setProfessionSkills(def_prof) desc:setCharacterProfession(def_prof:getType()) end
  local list = ArrayList.new()
  for _, t in ipairs(traitdefs or {}) do list:add(t:getType()) end
  local p = newp(desc)
  p:applyTraits(list)
  return p
end
local function fire(p) triggerEvent("OnNewGame", p, nil) end
local profs = CharacterProfessionDefinition.getProfessions()
for i = 0, profs:size() - 1 do
  local def = profs:get(i)
  local counts = {}
  local first
  for t = 1, 8 do
    local p = made(def, {})
    fire(p)
    local s = inv_list(p:getInventory())
    first = first or s
    counts[s] = (counts[s] or 0) + 1
  end
  local variants = 0 for _ in pairs(counts) do variants = variants + 1 end
  ctx.emit({ kind = "items", prof = tostring(def:getType()), variants = variants, inv = first })
end
-- ID card type and key ring type over many unemployed characters
local passports, ids, rings = 0, 0, {}
local udef
for i = 0, profs:size() - 1 do if tostring(profs:get(i):getType()) == "base:unemployed" then udef = profs:get(i) end end
for t = 1, 400 do
  local p = made(udef, {})
  fire(p)
  if p:getInventory():containsType("Passport") then passports = passports + 1 end
  if p:getInventory():containsType("IDcard") then ids = ids + 1 end
  local all = p:getInventory():getAllType("KeyRing")
  local kr = inv_list(p:getInventory())
  for name in string.gmatch(kr, "(Base%.KeyRing[%w_]*)") do rings[name] = (rings[name] or 0) + 1 end
end
local rr = {}
for k, v in pairs(rings) do rr[#rr+1] = k .. ":" .. v end
table.sort(rr)
ctx.emit({ kind = "idcards", trials = 400, passports = passports, idcards = ids, rings = table.concat(rr, " ") })
-- starter kit option
local sb = getSandboxOptions():getOptionByName("StarterKit")
sb:setValue(true)
do local p = made(udef, {}) fire(p) ctx.emit({ kind = "starterkit", inv = inv_list(p:getInventory()), bag = tostring(p:getClothingItem_Back()) }) end
sb:setValue(false)
-- trait-dependent: speed demon ticket (1 percent), dog tag naming, trait key rings (1 percent special)
local tdefs = CharacterTraitDefinition.getTraits()
local sd
for i = 0, tdefs:size() - 1 do if tostring(tdefs:get(i):getType()) == "base:speeddemon" then sd = tdefs:get(i) end end
local tickets = 0
for t = 1, 400 do local p = made(udef, { sd }) fire(p) if p:getInventory():containsType("SpeedingTicket") then tickets = tickets + 1 end end
ctx.emit({ kind = "speeding", trials = 400, tickets = tickets })
-- name on cards
do local p = made(udef, {}) fire(p) local c = p:getInventory():getFirstType("IDcard") or p:getInventory():getFirstType("Passport")
  ctx.emit({ kind = "cardname", forename = p:getDescriptor():getForename(), surname = p:getDescriptor():getSurname(), card = c and c:getName() or "nil", ring = (function() local k = p:getInventory():getFirstTypeRecurse("KeyRing") return k and k:getName() or "nil" end)() }) end


end)
if not ok then ctx_outer.emit({ kind = "part_error", part = 3, err = tostring(err) }) end end
ctx_outer.emit({ kind = "end" })
