-- shared helpers of the animals probes (loaded with --data alib.lua)
local M = {}
M.fields = {"age", "hours", "hunger", "thirst", "health", "stress", "weight", "size", "milk", "wool", "preg", "alive"}
function M.read(a)
  local d = a:getData()
  local function g(f) local ok, v = pcall(f) if ok then return v end return "ERR" end
  return {
    age = g(function() return d:getAge() end),
    hours = g(function() return a:getHoursSurvived() end),
    hunger = g(function() return a:getHunger() end),
    thirst = g(function() return a:getThirst() end),
    health = g(function() return a:getHealth() end),
    stress = g(function() return a:getStress() end),
    weight = g(function() return d:getWeight() end),
    size = g(function() return d:getSize() end),
    milk = g(function() return d:getMilkQuantity() end),
    wool = g(function() return d:getWoolQuantity() end),
    preg = g(function() return d:isPregnant() end),
    alive = g(function() return a:isAlive() end),
    type = g(function() return a:getAnimalType() end),
    asleep = g(function() return a:isAsleep() end),
    sitting = g(function() return a:isAnimalSitting() end),
    moving = g(function() return a:isAnimalMoving() end),
    eating = g(function() return a:isAnimalEating() end),
    state = g(function() return tostring(a:getCurrentStateName()) end),
  }
end
-- add an animal of a type (first breed unless given) at a square near the bot
function M.add(cell, kind, x, y, breedIndex)
  local d = AnimalDefinitions.getDef(kind)
  local br = d:getBreeds():get(breedIndex or 0)
  return addAnimal(cell, x, y, 0, kind, br)
end
-- advance the game clock by whole hours, one hour at a time, letting `ticks` server updates pass after each
function M.hours(ctx, n, ticks)
  local gt = getGameTime()
  for i = 1, n do
    local t = gt:getTimeOfDay() + 1
    if t >= 24 then t = t - 24 gt:setNightsSurvived(gt:getNightsSurvived()) end
    gt:setTimeOfDay(t)
    ctx.tick(ticks or 2)
  end
end

-- derived getters of one animal (the numbers the update rules use) and its genome as {name = {a1 value, a1 dominant, a1 used, a2 ...}}
function M.derived(a)
  local d = a:getData()
  local t = {}
  local function g(k, f) local ok, v = pcall(f) if ok then t[k] = v else t[k] = "ERR" end end
  g("hungerMult", function() return a:getHungerMultiplier() end)
  g("thirstMult", function() return a:getThirstMultiplier() end)
  g("ageGrowMod", function() return d:getAgeGrowModifier() end)
  g("maxSize", function() return d:getMaxSize() end)
  g("minSize", function() return d:getMinSize() end)
  g("maxWeight", function() return d:getMaxWeight() end)
  g("minWeight", function() return d:getMinWeight() end)
  g("maxMilk", function() return d:getMaxMilk() end)
  g("maxMilkActual", function() return d:getMaxMilkActual() end)
  g("minMilk", function() return d:getMinMilk() end)
  g("milkInc", function() return d:getMilkInc() end)
  g("woolInc", function() return d:getWoolInc() end)
  g("maxWool", function() return d:getMaxWool() end)
  g("maxAgeGer", function() return d:getMaxAgeGeriatric() end)
  g("geriatricPct", function() return d:getGeriatricPercentage() end)
  g("healthLoss", function() return d:getHealthLoss() end)
  g("pregPeriod", function() return d:getPregnantPeriod() end)
  g("timeBeforeNextPreg", function() return d:getTimeBeforeNextPregnancy() end)
  g("clutchMin", function() return a:getMinClutchSize() end)
  g("clutchMax", function() return a:getMaxClutchSize() end)
  g("meatRatio", function() return a:getMeatRatio() end)
  g("female", function() return d:isFemale() end)
  g("breed", function() return d:getBreed():getName() end)
  g("eggsPerDay", function() return a:getEggsPerDay() end)
  g("fertilizedMax", function() return a:getFertilizedTimeMax() end)
  g("minAgeForBaby", function() return a:getMinAgeForBaby() end)
  g("origSize", function() return d:getOriginalSize() end)
  local genes = {}
  pcall(function()
    local gl = a:getFullGenomeList()
    for i = 0, gl:size() - 1 do
      local ge = gl:get(i)
      local e = {}
      for n, al in ipairs({ge:getAllele1(), ge:getAllele2()}) do
        e[#e + 1] = {v = al:getCurrentValue(), tr = al:getTrueRatioValue(), dom = al:isDominant(), used = al:isUsed(), dis = tostring(al:getGeneticDisorder())}
      end
      genes[tostring(ge:getName())] = e
    end
  end)
  t.genes = genes
  return t
end
return M
