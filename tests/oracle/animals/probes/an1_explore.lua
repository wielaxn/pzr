-- an1: explore the animal API on the stock server (bot connected). Read-only exploration, then one animal watched over clock steps.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
ctx.emit({tag = "bot", x = bx, y = by, z = p:getZ(), nights = gt:getNightsSurvived(), tod = gt:getTimeOfDay(), age = gt:getWorldAgeHours()})
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) return ok and v or nil end

-- types in the definitions table
local types = {}
for k, _ in pairs(AnimalDefinitions.animals) do types[#types + 1] = k end
table.sort(types)
ctx.emit({tag = "types", n = #types, list = table.concat(types, ",")})

local def = AnimalDefinitions.getDef("hen")
try("def type", function() return tostring(def) end)
-- what an animal object exposes
local sq = cell:getGridSquare(bx + 3, by + 3, 0)
local a
try("add", function()
  local d = AnimalDefinitions.getDef("hen")
  a = addAnimal(cell, bx + 3, by + 3, 0, "hen", d:getBreeds():get(0))
  return tostring(a)
end)
if a then
  local data = a:getData()
  local function snap(label)
    local t = {tag = "snap", label = label}
    local function g(k, f) local ok, v = pcall(f) if ok then t[k] = v else t[k] = "ERR" end end
    g("age", function() return data:getAge() end)
    g("size", function() return data:getSize() end)
    g("weight", function() return data:getWeight() end)
    g("hunger", function() return a:getHunger() end)
    g("thirst", function() return a:getThirst() end)
    g("health", function() return a:getHealth() end)
    g("stress", function() return a:getStress() end)
    g("stage", function() return data:getGrowStage() end)
    g("fem", function() return data:isFemale() end)
    g("preg", function() return data:isPregnant() end)
    g("milk", function() return data:getMilkQuantity() end)
    g("eggs", function() return a:getEggsPerDay() end)
    g("type", function() return a:getAnimalType() end)
    g("alive", function() return a:isAlive() end)
    g("x", function() return a:getX() end)
    g("y", function() return a:getY() end)
    g("hoursSurvived", function() return a:getHoursSurvived() end)
    g("dead", function() return a:isDead() end)
    ctx.emit(t)
  end
  snap("t0")
  ctx.tick(30)
  snap("t30")
  ctx.tick(100)
  snap("t130")
  -- an hour of the clock
  gt:setTimeOfDay((gt:getTimeOfDay() + 1) % 24)
  ctx.tick(30)
  snap("+1h")
  gt:setNightsSurvived(gt:getNightsSurvived() + 1)
  ctx.tick(60)
  snap("+1d")
  gt:setNightsSurvived(gt:getNightsSurvived() + 5)
  ctx.tick(60)
  snap("+6d")
end
ctx.emit({tag = "done"})
