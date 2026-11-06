-- f1: drinking a fluid from an item's container: API shape, effects on stats, per-fluid effect.
local ctx = ...
local cell = getCell()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "try", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local spot
for r = 1, 30 do
  for dx = -r, r do for dy = -r, r do
    if math.max(math.abs(dx), math.abs(dy)) == r and not spot then
      local sq = cell:getGridSquare(px + dx, py + dy, 0)
      if sq and sq:isFree(false) and sq:isOutside() and not sq:isInARoom() then spot = sq end
    end
  end end
end
local STATS = {"HUNGER","THIRST","FATIGUE","BOREDOM","STRESS","ENDURANCE","UNHAPPINESS","PANIC","SICKNESS","INTOXICATION","POISON","FOOD_SICKNESS","PAIN","MORALE"}
local function newplayer()
  return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), spot:getX() + 0.5, spot:getY() + 0.5, 0)
end
local function stats(p)
  local s, st = {}, p:getStats()
  for _, n in ipairs(STATS) do
    local ok, v = pcall(function() return st:get(CharacterStat[n]) end)
    s[n] = ok and v or nil
  end
  return s
end
local function body(p)
  local b = p:getBodyDamage()
  local r = {}
  for _, f in ipairs({"getPoisonLevel", "getFoodSicknessLevel", "getInfectionLevel", "getHealth", "getOverallBodyHealth", "getUnhappynessLevel", "getBoredomLevel", "getApparentInfectionLevel", "getCalories"}) do
    local ok, v = pcall(function() return b[f](b) end)
    if ok and type(v) == "number" then r[f] = v end
  end
  local ok, n = pcall(function() return p:getNutrition():getCalories() end)
  if ok then r.calories = n end
  ok, n = pcall(function() return p:getNutrition():getLipids() end); if ok then r.lipids = n end
  ok, n = pcall(function() return p:getNutrition():getCarbohydrates() end); if ok then r.carbs = n end
  ok, n = pcall(function() return p:getNutrition():getProteins() end); if ok then r.proteins = n end
  return r
end
local function drow(kind, extra, p)
  local row = {kind = kind}
  for k, v in pairs(extra) do row[k] = v end
  for k, v in pairs(stats(p)) do row["s_" .. k] = v end
  for k, v in pairs(body(p)) do row["b_" .. k] = v end
  ctx.emit(row)
end
local p = newplayer()
drow("start", {}, p)
-- API shape
local bottle = instanceItem("Base.WaterBottleEmpty")
local fc = bottle:getFluidContainer()
try("bottle", function() return "cap=" .. fc:getCapacity() .. " amt=" .. fc:getAmount() end)
try("fill", function() fc:addFluid("Water", 0.5) return fc:getAmount() end)
try("methods", function()
  local t = {}
  for _, m in ipairs({"DrinkFluid", "drinkFluid", "autoDrink", "useFluid"}) do t[#t+1] = m .. "=" .. type(p[m]) end
  return table.concat(t, " ")
end)
try("DrinkFluid(item,1)", function() p:DrinkFluid(bottle, 1.0) return "ok amt=" .. fc:getAmount() end)
drow("after_try1", {}, p)
try("DrinkFluid(item,1,false)", function() p:DrinkFluid(bottle, 1.0, false) return "ok amt=" .. fc:getAmount() end)
try("DrinkFluid(fc,0.5)", function() p:DrinkFluid(fc, 0.5) return "ok amt=" .. fc:getAmount() end)
try("DrinkFluid(fc,0.5,item?)", function() p:DrinkFluid(fc, 0.5, false) return "ok amt=" .. fc:getAmount() end)
drow("after_tries", {amt = fc:getAmount()}, p)
-- f2: poison, taint, purity, water-source readings of a container holding mixtures; the survey of item fluid containers
local function readfc(tag, c)
  local row = {kind = "fc", tag = tag, amt = c:getAmount(), cap = c:getCapacity()}
  local function g(name, fn) local ok, v = pcall(fn); if ok and (type(v) == "number" or type(v) == "boolean") then row[name] = v elseif ok and v ~= nil then row[name] = tostring(v) end end
  g("prim", function() return c:getPrimaryFluid() end)
  g("poisonous", function() return c:isPoisonous() end)
  g("poisonratio", function() return c:getPoisonRatio() end)
  g("poisoneffect", function() return c:getPoisonEffect() end)
  g("tainted", function() return c:isTainted() end)
  g("taintknown", function() return c:isTaintedStatusKnown() end)
  g("cleanwater", function() return c:isFilledWithCleanWater() end)
  g("watersource", function() return c:isWaterSource() end)
  g("wateronly", function() return c:isWaterOnlySource() end)
  g("pureWater", function() return c:isPureFluid(Fluid.Get("Water")) end)
  g("mixture", function() return c:isMixture() end)
  g("filledratio", function() return c:getFilledRatio() end)
  g("perceived", function() return c:isPerceivedFluidToPlayer(Fluid.Get("Water")) end)
  ctx.emit(row)
end
local function mk(cap) local c = FluidContainer.CreateContainer(); c:setCapacity(cap); return c end
local poisons = {"TaintedWater", "Bleach", "PoisonPotent", "PoisonWeak", "Petrol", "Beer", "Blood", "RubbingAlcohol", "CleaningLiquid", "Acid"}
for _, pf in ipairs(poisons) do
  local f = Fluid.Get(pf)
  if f then
    local info = {kind = "fluidinfo", name = pf}
    pcall(function() info.poisonous = f:isPoisonous() end)
    pcall(function() local pi = f:getPoisonInfo(); if pi then info.poisonlevel = tostring(pi:getMaxEffect()) end end)
    ctx.emit(info)
    for _, ratio in ipairs({1, 0.5, 0.25, 0.1, 0.05, 0.01}) do
      local c = mk(10)
      pcall(function() c:addFluid("Water", 1 - ratio) end)
      pcall(function() c:addFluid(pf, ratio) end)
      readfc("mix_" .. pf .. "_" .. ratio, c)
    end
  end
end
local cw = mk(10); cw:addFluid("Water", 5); readfc("water5", cw)
local ce = mk(10); readfc("empty", ce)
-- survey of the item fluid containers: every item the script manager holds that makes a fluid container
local all = getScriptManager():getAllItems()
local seen, n = {}, 0
for i = 0, all:size() - 1 do
  local si = all:get(i)
  local ft = si:getFullName()
  local ok, it = pcall(function() return instanceItem(ft) end)
  if ok and it then
    local fcok, fc = pcall(function() return it:getFluidContainer() end)
    if fcok and fc then
      n = n + 1
      local row = {kind = "itemfc", item = ft, cap = fc:getCapacity(), amt = fc:getAmount(), prim = tostring(fc:getPrimaryFluid()), rain = fc:getRainCatcher(), rate = fc:getTransferRate(), canempty = fc:canPlayerEmpty(), wt = it:getActualWeight(), uiname = tostring(fc:getContainerName())}
      pcall(function() row.hidden = fc:isHiddenAmount(); row.inputlocked = fc:isInputLocked() end)
      ctx.emit(row)
    end
  end
end
ctx.emit({kind = "itemfc_count", n = n})
