-- Evolved recipe follow-up (spec/sim/crafting.md): refusals, base and ingredient states, ingredient limits, single-factor probes of unhappiness and spices.
-- Input pzr_evolved_list.txt (same file as evolved_batch.lua: recipe<TAB>short names). One `ev2` line per addition.
local ctx = ...
local sm = getScriptManager()
local p0 = ctx.player()
local function newPlayer() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local KEYS = { "getHungerChange", "getThirstChange", "getCalories", "getCarbohydrates", "getLipids", "getProteins", "getUnhappyChange", "getBoredomChange",
  "getStressChange", "getPoisonPower", "getActualWeight", "getAge" }
local FLAGS = { "isCooked", "isBurnt", "isRotten", "isFrozen", "isSpice" }
local function state(it)
  local s = { t = it:getFullType() }
  for _, g in ipairs(KEYS) do local ok, v = pcall(function() return it[g](it) end) if ok and type(v) == "number" then s[g] = v end end
  for _, g in ipairs(FLAGS) do local ok, v = pcall(function() return it[g](it) end) if ok and type(v) == "boolean" then s[g] = v end end
  pcall(function() local l = it:getExtraItems() s.extra = l and l:size() or 0 end)
  pcall(function() local l = it:getSpices() s.spices = l and l:size() or 0 end)
  return s
end
local SETTERS = {
  cooked = function(it) it:setCooked(true) end,
  burnt = function(it) it:setBurnt(true) end,
  rotten = function(it) it:setAge(it:getOffAgeMax() + 1) end,
  rottenflag = function(it) it:setRotten(true) end,
  frozen = function(it) it:setFrozen(true) end,
}
local function apply(it, setup)
  if not setup then return end
  for name, v in pairs(setup) do
    if SETTERS[name] then pcall(SETTERS[name], it, v)
    else pcall(function() it[name](it, v) end) end
  end
end
local function add(tag, rname, baseSetup, usedFull, usedSetup, extra)
  local rec = { kind = "ev2", tag = tag, recipe = rname, used = usedFull }
  local recipe = sm:getEvolvedRecipe(rname)
  if not recipe then rec.err = "no recipe" ctx.emit(rec) return end
  local p = newPlayer()
  local baseFull = tostring(recipe:getBaseItem())
  local base, used = instanceItem(baseFull), instanceItem(usedFull)
  apply(base, baseSetup) apply(used, usedSetup)
  rec.base_full = baseFull
  rec.before, rec.used_state = state(base), state(used)
  pcall(function() rec.needCooked = recipe:needToBeCooked(used) end)
  pcall(function() rec.minWater = recipe:getMinimumWater() rec.hasWater = recipe:hasMinimumWater(base) end)
  pcall(function() rec.maxItems = recipe:getMaxItems() end)
  pcall(function() rec.usable = recipe:isItemUsableInRecipe(p, used, 0) end)
  pcall(function() rec.isResult = recipe:isResultItem(base) end)
  local ok, res = pcall(function() return recipe:addItem(base, used, p) end)
  rec.ok = ok
  if not ok then rec.err = tostring(res) end
  rec.after = state(base)
  if ok and res and res ~= base then rec.ret_state = state(res) end
  rec.ret_nil = ok and res == nil
  ctx.emit(rec)
  return rec, base
end
local function entryUse(rname, short)
  local r = sm:getEvolvedRecipe(rname)
  local e = r and r:getItemsList():get(short)
  return e and e:getUse(), e and e:getFullType()
end

local lines = ctx.read_lines("pzr_evolved_list.txt")
local recipes = {}
for _, line in ipairs(lines) do
  local rname, items = string.match(line, "^([^\t]+)\t(.*)$")
  if rname then local l = {} for it in string.gmatch(items, "[^,]+") do l[#l + 1] = it end recipes[#recipes + 1] = { name = rname, items = l } end
end
local last_yield = ctx.ms()
local function yield() if ctx.ms() - last_yield > 400 then ctx.tick(1) last_yield = ctx.ms() end end

-- 1. the refused pairs, with the ingredient cooked or the base cooked
for _, pair in ipairs({ { "FruitSalad", "Base.BerryGeneric4" }, { "Stir fry", "Base.MushroomGeneric2" }, { "Roasted Vegetables", "Base.MushroomGeneric2" } }) do
  add("refused", pair[1], nil, pair[2], nil)
  add("refused+ingredient cooked", pair[1], nil, pair[2], { cooked = true })
  add("refused+base cooked", pair[1], { cooked = true }, pair[2], nil)
  add("refused+both cooked", pair[1], { cooked = true }, pair[2], { cooked = true })
  yield()
end
-- the ingredients' own values (what could make an ingredient refused)
for _, full in ipairs({ "Base.BerryGeneric4", "Base.MushroomGeneric2", "Base.BerryGeneric1", "Base.MushroomGeneric1" }) do
  local it = instanceItem(full)
  local s = state(it)
  pcall(function() s.dangerous = it:isbDangerousUncooked() s.poisonLevel = it:getPoisonLevelForRecipe() s.useForPoison = it:getUseForPoison() s.cookable = it:isCookable() end)
  ctx.emit({ kind = "ev2", tag = "ingredient values", used = full, used_state = s })
end

-- 2. state matrix: 10 recipes spaced over the list, the first and the last of their 5 ingredients
local picks = {}
for i = 1, 10 do picks[#picks + 1] = recipes[math.floor((i - 1) * (#recipes - 1) / 9) + 1] end
local states = { "cooked", "burnt", "rotten", "rottenflag", "frozen" }
for _, r in ipairs(picks) do
  for _, short in ipairs({ r.items[1], r.items[#r.items] }) do
    local _, full = entryUse(r.name, short)
    full = full or ("Base." .. short)
    add("fresh", r.name, nil, full, nil)
    for _, st in ipairs(states) do
      add("base " .. st, r.name, { [st] = true }, full, nil)
      add("ingredient " .. st, r.name, nil, full, { [st] = true })
    end
  end
  yield()
end

-- 3. ingredient limits: the same accepted ingredient 14 times into one dish
for _, r in ipairs(picks) do
  local recipe = sm:getEvolvedRecipe(r.name)
  local _, full = entryUse(r.name, r.items[1])
  full = full or ("Base." .. r.items[1])
  local p = newPlayer()
  local base = instanceItem(tostring(recipe:getBaseItem()))
  local row = { kind = "ev2", tag = "limit", recipe = r.name, used = full, maxItems = recipe:getMaxItems(), steps = {} }
  local cur = base
  for k = 1, 14 do
    local ok, res = pcall(function() return recipe:addItem(cur, instanceItem(full), p) end)
    local nxt = (ok and res) or cur
    local s = state(nxt)
    row.steps[#row.steps + 1] = { ok = ok, extra = s.extra, hunger = s.getHungerChange, t = s.t, newobj = (ok and res ~= nil and res ~= cur) or false }
    cur = nxt
  end
  ctx.emit(row)
  yield()
end

-- 4. minimum water and base facts of every recipe
for _, r in ipairs(recipes) do
  local recipe = sm:getEvolvedRecipe(r.name)
  local row = { kind = "ev2", tag = "recipe facts", recipe = r.name }
  pcall(function() row.maxItems = recipe:getMaxItems() row.minWater = recipe:getMinimumWater() row.cookable = recipe:isCookable() row.resultType = tostring(recipe:getFullResultItem()) row.base = tostring(recipe:getBaseItem()) row.hidden = recipe:isHidden() row.allowFrozen = recipe:isAllowFrozenItem() end)
  ctx.emit(row)
end

-- 5. single-factor probes: unhappiness and spices
local function probe(tag, rname, short, baseSetup, usedSetup)
  local _, full = entryUse(rname, short)
  full = full or ("Base." .. short)
  local rec = add(tag, rname, baseSetup, full, usedSetup)
end
for _, u in ipairs({ -20, -10, 0, 10, 30 }) do
  for _, b in ipairs({ -10, 0, 20 }) do
    probe("unhappy ing=" .. u .. " base=" .. b, "Bread", "Chocolate_Deux", { setUnhappyChange = b }, { setUnhappyChange = u })
  end
  yield()
end
for _, h in ipairs({ -0.05, -0.1, -0.2, -0.4 }) do probe("hunger of ingredient " .. h, "Bread", "Chocolate_Deux", nil, { setHungChange = h }) end
for _, spice in ipairs({ { "BagelPlain", "Lemon" }, { "PastaPot", "Salt" }, { "Taco", "Margarine" }, { "Soup", "Lime" } }) do
  for _, cal in ipairs({ 0, 10, 100 }) do probe("spice calories " .. cal, spice[1], spice[2], nil, { setCalories = cal }) end
  for _, uh in ipairs({ 0, 10, 30 }) do probe("spice unhappy " .. uh, spice[1], spice[2], nil, { setUnhappyChange = uh }) end
  probe("spice plain", spice[1], spice[2], nil, nil)
  yield()
end
-- 6. are the six refusals of the first run repeatable? 12 repeats each, with a fresh player and with one player, and the first run's order
for _, pair in ipairs({ { "FruitSalad", "Base.BerryGeneric4" }, { "Stir fry", "Base.MushroomGeneric2" }, { "FruitSalad", "Base.Apple" } }) do
  local acc = 0
  for k = 1, 12 do
    local rec = add("repeat " .. k, pair[1], nil, pair[2], nil)
    if rec and (rec.ret_state or (rec.after and rec.after.extra ~= rec.before.extra)) then acc = acc + 1 end
  end
  ctx.emit({ kind = "ev2", tag = "repeat summary", recipe = pair[1], used = pair[2], accepted = acc })
end
do
  local recipe = sm:getEvolvedRecipe("FruitSalad")
  local p = newPlayer()
  for _, short in ipairs({ "Apple", "BerryGeneric4", "Cherry", "Mango", "WinterBerry" }) do
    local base, used = instanceItem("Base.Bowl"), instanceItem("Base." .. short)
    local ok, res = pcall(function() return recipe:addItem(base, used, p) end)
    ctx.emit({ kind = "ev2", tag = "first-run order", used = short, ok = ok, got = res and tostring(res) or "nil" })
  end
  local p2 = newPlayer()
  local base, used = instanceItem("Base.Bowl"), instanceItem("Base.BerryGeneric4")
  local ok, res = pcall(function() return recipe:addItem(base, used, p2) end)
  ctx.emit({ kind = "ev2", tag = "first-run order", used = "BerryGeneric4 alone, new player", ok = ok, got = res and tostring(res) or "nil" })
end
ctx.emit({ kind = "batch_end" })
