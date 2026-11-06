-- C1: what can Lua do on the stock dedicated server with nobody connected? (sim oracle capabilities)
local emit = ...
local function try(label, fn)
  local ok, v = pcall(fn)
  emit(label .. " => " .. tostring(ok) .. " " .. tostring(v))
  return ok, v
end
-- random: override the Lua global and see whether Lua callers see it
try("ZombRand type", function() return type(ZombRand) end)
local orig = ZombRand
try("ZombRand(100) x5", function() local t = {} for i=1,5 do t[#t+1]=orig(100) end return table.concat(t, ",") end)
ZombRand = function(a, b) return 7 end
try("overridden ZombRand(100)", function() return ZombRand(100) end)
ZombRand = orig
try("Rand global?", function() return type(Rand) end)
try("newrandom", function() return type(newrandom) end)
try("ZombRandFloat", function() return ZombRandFloat(0, 1) end)
-- time
local gt = getGameTime()
try("gt class", function() return tostring(gt) end)
try("time of day", function() return gt:getTimeOfDay() end)
try("world age hours", function() return gt:getWorldAgeHours() end)
try("night days", function() return gt:getNightsSurvived() end)
try("year month day", function() return gt:getYear() .. " " .. gt:getMonth() .. " " .. gt:getDay() end)
try("set time of day 12", function() gt:setTimeOfDay(12.0) return gt:getTimeOfDay() end)
try("getMinutesPerDay", function() return gt:getMinutesPerDay() end)
try("getMultiplier", function() return gt:getMultiplier() end)
try("getTrueMultiplier", function() return gt:getTrueMultiplier() end)
try("setMultiplier", function() gt:setMultiplier(1.0) return gt:getMultiplier() end)
try("getCalender", function() return tostring(gt:getCalender()) end)
try("getGameTime update?", function() return tostring(gt.update) end)
try("worldage set", function() gt:setWorldAgeHours(5000) return gt:getWorldAgeHours() end)
try("timestamp", function() return getTimestampMs() end)
try("timestamp2", function() return getTimestamp() end)
-- items
try("create item", function() local it = instanceItem("Base.Axe") return it:getFullType() .. " w=" .. it:getActualWeight() .. " cond=" .. it:getCondition() end)
try("InventoryItemFactory", function() local it = InventoryItemFactory.CreateItem("Base.Apple") return it:getFullType() .. " age=" .. it:getAge() .. " hunger=" .. it:getHungChange() end)
try("container new", function() local c = ItemContainer.new() c:setCapacity(10) return c:getCapacity() end)
try("sandbox", function() return tostring(SandboxVars.DayLength) .. " " .. tostring(SandboxVars.StartMonth) end)
try("getSandboxOptions", function() return tostring(getSandboxOptions()) end)
try("cell", function() return tostring(getCell()) end)
try("world", function() return tostring(getWorld()) end)
try("onlineplayers", function() return getOnlinePlayers():size() end)
try("isServer", function() return tostring(isServer()) .. " " .. tostring(isClient()) end)
try("getDebug", function() return tostring(getDebug()) end)
-- player objects
try("SurvivorFactory", function() return tostring(SurvivorFactory) end)
local desc
try("create desc", function() desc = SurvivorFactory.CreateSurvivor() return tostring(desc) end)
local p
try("IsoPlayer.new", function() p = IsoPlayer.new(getCell(), desc, 10650, 9410, 0) return tostring(p) end)
if p then
  try("p stats", function() local s = p:getStats() return tostring(s) end)
  try("p hunger", function() return p:getStats():getHunger() end)
  try("p nutrition", function() return tostring(p:getNutrition()) end)
  try("p body", function() return tostring(p:getBodyDamage()) end)
  try("p inv", function() return tostring(p:getInventory()) end)
  try("p add item", function() local it = p:getInventory():AddItem("Base.Axe") return tostring(it) end)
  try("p xp", function() return tostring(p:getXp()) end)
  try("p max weight", function() return p:getMaxWeight() end)
  try("p inv weight", function() return p:getInventoryWeight() end)
  try("p update", function() p:update() return "ok" end)
  try("p hunger after update", function() return p:getStats():getHunger() end)
  try("p bd update", function() p:getBodyDamage():Update() return "ok" end)
end
