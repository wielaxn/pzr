-- f3: drinking fluids: stat changes by fluid, amount, share; poison and taint; alcohol.
local spot = OUT[5]
local STATS = {"HUNGER", "THIRST", "FATIGUE", "BOREDOM", "STRESS", "ENDURANCE", "UNHAPPINESS", "SICKNESS", "INTOXICATION", "POISON", "FOOD_SICKNESS", "PAIN"}
local function newplayer()
  return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), spot:getX() + 0.5, spot:getY() + 0.5, 0)
end
local function readstats(p, tag, row)
  local st = p:getStats()
  for _, n in ipairs(STATS) do
    local ok, v = pcall(function() return st:get(CharacterStat[n]) end)
    if ok then row[tag .. n] = v end
  end
  local b = p:getBodyDamage()
  for _, f in ipairs({"getPoisonLevel", "getFoodSicknessLevel", "getInfectionLevel", "getUnhappynessLevel", "getBoredomLevel"}) do
    local ok, v = pcall(function() return b[f](b) end)
    if ok and type(v) == "number" then row[tag .. f] = v end
  end
  pcall(function() row[tag .. "cal"] = p:getNutrition():getCalories() end)
  pcall(function() row[tag .. "lip"] = p:getNutrition():getLipids() end)
  pcall(function() row[tag .. "car"] = p:getNutrition():getCarbohydrates() end)
  pcall(function() row[tag .. "pro"] = p:getNutrition():getProteins() end)
end
local function props(name)
  local f = Fluid.Get(name)
  local row = {kind = "fprops", fluid = name}
  if not f then row.missing = true; ctx.emit(row); return false end
  local ok, pr = pcall(function() return f:getProperties() end)
  if ok and pr then
    for _, g in ipairs({"getThirstChange", "getHungerChange", "getStressChange", "getFatigueChange", "getUnhappyChange", "getCalories", "getCarbohydrates", "getLipids", "getProteins", "getAlcohol", "getFluReduction", "getPainReduction", "getEnduranceChange", "getFoodSicknessChange", "getPoison"}) do
      local ok2, v = pcall(function() return pr[g](pr) end)
      if ok2 then row[g] = type(v) == "number" and v or tostring(v) end
    end
  end
  ctx.emit(row)
  return true
end
-- drink: fluid, amount in the container, share asked, starting stats
local function drink(tag, fluid, amount, share, start, call)
  local p = newplayer()
  local st = p:getStats()
  for n, v in pairs(start or {}) do pcall(function() st:set(CharacterStat[n], v) end) end
  local item = instanceItem("Base.WaterBottleEmpty")
  local fc = item:getFluidContainer()
  fc:Empty()
  if type(fluid) == "table" then for _, f in ipairs(fluid) do fc:addFluid(f[1], f[2]) end else fc:addFluid(fluid, amount) end
  local row = {kind = "drink", tag = tag, fluid = type(fluid) == "table" and "mix" or fluid, amount0 = fc:getAmount(), share = share}
  readstats(p, "b_", row)
  local ok, err = pcall(function()
    if call == "item3" then p:DrinkFluid(item, share, false) else p:DrinkFluid(item, share) end
  end)
  row.ok = ok; row.err = (not ok) and tostring(err) or nil
  row.amount1 = fc:getAmount()
  readstats(p, "a_", row)
  ctx.emit(row)
  return p
end
local START = {THIRST = 0.8, HUNGER = 0.8, FATIGUE = 0.5, STRESS = 0.5, UNHAPPINESS = 50, BOREDOM = 50, ENDURANCE = 0.5}
local FLUIDS = {"Water", "TaintedWater", "Beer", "Whiskey", "Wine", "Cola", "CowMilk", "Coffee", "Tea", "Blood", "Bleach", "Petrol", "Acid", "PoisonPotent", "CarbonatedWater", "RubbingAlcohol", "Honey", "CleaningLiquid", "JuiceOrange", "Cologne", "SpiffoJuice", "AnimalBlood", "Mead", "SodaPop"}
for _, f in ipairs(FLUIDS) do props(f) end
-- the same share and amount for every fluid
for _, f in ipairs(FLUIDS) do
  if Fluid.Get(f) then drink("all_" .. f, f, 0.5, 1.0, START) end
end
-- share and amount: Water, Beer, TaintedWater, Bleach
for _, f in ipairs({"Water", "Beer", "TaintedWater", "Bleach", "Cola"}) do
  for _, a in ipairs({0.1, 0.25, 0.5, 1.0}) do
    for _, s in ipairs({0.1, 0.25, 0.5, 1.0}) do
      drink("grid_" .. f .. "_" .. a .. "_" .. s, f, a, s, START)
    end
  end
end
-- share above one, zero, negative
for _, s in ipairs({0, -0.5, 1.5, 3}) do drink("share_" .. s, "Water", 0.5, s, START) end
-- thirst already low: clamping
for _, t in ipairs({0, 0.05, 0.2}) do drink("clamp_" .. t, "Water", 0.5, 1.0, {THIRST = t}) end
-- mixtures: poison dilution and alcohol dilution
for _, r in ipairs({1, 0.5, 0.25, 0.1, 0.05, 0.01}) do
  drink("mixbleach_" .. r, {{"Water", 1 - r}, {"Bleach", r}}, 1, 1.0, START)
  drink("mixtainted_" .. r, {{"Water", 1 - r}, {"TaintedWater", r}}, 1, 1.0, START)
  drink("mixbeer_" .. r, {{"Water", 1 - r}, {"Beer", r}}, 1, 1.0, START)
  drink("mixpotent_" .. r, {{"Water", 1 - r}, {"PoisonPotent", r}}, 1, 1.0, START)
end
-- repeated drinks add up? Beer thrice
do
  local p = newplayer()
  pcall(function() p:getStats():set(CharacterStat.THIRST, 0.9) end)
  local item = instanceItem("Base.WaterBottleEmpty"); local fc = item:getFluidContainer(); fc:Empty(); fc:addFluid("Beer", 1)
  for k = 1, 4 do
    pcall(function() p:DrinkFluid(item, 0.25) end)
    local row = {kind = "repeat", k = k, amt = fc:getAmount()}
    readstats(p, "a_", row)
    ctx.emit(row)
  end
end
-- drinking from a real item: stock bottles
for _, ft in ipairs({"Base.WaterBottleFull", "Base.Pop", "Base.BeerBottle", "Base.WhiskeyFull", "Base.Milk", "Base.BleachBottle", "Base.WineOpen"}) do
  local ok, item = pcall(function() return instanceItem(ft) end)
  if ok and item then
    local fc = item:getFluidContainer()
    if fc then
      local p = newplayer()
      for n, v in pairs(START) do pcall(function() p:getStats():set(CharacterStat[n], v) end) end
      local row = {kind = "real", item = ft, cap = fc:getCapacity(), amount0 = fc:getAmount(), prim = tostring(fc:getPrimaryFluid())}
      readstats(p, "b_", row)
      pcall(function() p:DrinkFluid(item, 1.0) end)
      row.amount1 = fc:getAmount()
      readstats(p, "a_", row)
      ctx.emit(row)
    end
  end
end
