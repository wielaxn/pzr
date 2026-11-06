-- an13: crops. Every crop type planted on its own plowed square near the bot, watered, then the clock stepped in ten-minute updates for DAYS days.
local ctx = ...
local DAYS = 14
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local function plain(v, depth)
  local tv = type(v)
  if tv == "number" or tv == "string" or tv == "boolean" then return v end
  if tv == "table" then
    if depth <= 0 then return "<table>" end
    local out = {}
    for k, x in pairs(v) do local px = plain(x, depth - 1) if px ~= nil then out[tostring(k)] = px end end
    return out
  end
  return nil
end
local names = {}
for k, v in pairs(farming_vegetableconf.props) do names[#names + 1] = k end
table.sort(names)
ctx.emit({tag = "crops", n = #names, list = table.concat(names, ",")})
for _, k in ipairs(names) do ctx.emit({tag = "props", crop = k, v = plain(farming_vegetableconf.props[k], 3)}) end
ctx.emit({tag = "sandbox", farming = SandboxVars.Farming, resil = SandboxVars.PlantResilience, abundance = SandboxVars.PlantAbundance, seasons = tostring(SandboxVars.PlantGrowingSeasons), speedNew = tostring(SandboxVars.FarmingSpeedNew), amountNew = tostring(SandboxVars.FarmingAmountNew), month = gt:getMonth(), day = gt:getDay()})
local sys = SFarmingSystem.instance
ctx.emit({tag = "sys0", hoursElapsed = sys.hoursElapsed, previousHour = sys.previousHour, objects = sys:getLuaObjectCount()})
-- squares
local squares = {}
for dx = 3, 24 do for dy = 3, 24 do
  local sq = cell:getGridSquare(bx + dx, by + dy, 0)
  if sq and sq:isOutside() and sq:getObjects():size() == 1 and sq:TreatAsSolidFloor() then squares[#squares + 1] = sq end
end end
ctx.emit({tag = "squares", n = #squares})
local plants = {}
local ix = 0
local Cmd = SFarmingSystemCommands
for _, name in ipairs(names) do
  ix = ix + 1
  local sq = squares[ix * 2]
  if not sq then break end
  local args = {x = sq:getX(), y = sq:getY(), z = 0, typeOfSeed = name, skill = 0}
  local ok1, e1 = pcall(function() Cmd.plow(p, args) end)
  local ok2, e2 = pcall(function() Cmd.seed(p, args) end)
  local pl = sys:getLuaObjectAt(sq:getX(), sq:getY(), 0)
  plants[#plants + 1] = {name = name, sq = sq, args = args, plant = pl}
  ctx.emit({tag = "planted", crop = name, ok1 = ok1, e1 = (not ok1) and tostring(e1) or nil, ok2 = ok2, e2 = (not ok2) and tostring(e2) or nil, found = pl ~= nil, state = pl and pl.state, health = pl and pl.health, cursed = pl and pl.cursed, bonus = pl and pl.bonusYield, nbOfGrow = pl and pl.nbOfGrow, nextGrowing = pl and pl.nextGrowing, waterNeeded = pl and pl.waterNeeded})
end
local function rd(pl)
  return {state = pl.state, nb = pl.nbOfGrow, next = pl.nextGrowing, water = pl.waterLvl, wneed = pl.waterNeeded, health = pl.health, mildew = pl.mildewLvl, aphid = pl.aphidLvl, flies = pl.fliesLvl, slugs = pl.slugsLvl, weeds = pl.hasWeeds, seed = pl.hasSeed, veg = pl.hasVegetable, fert = pl.fertilizer, cursed = pl.cursed, bonus = pl.bonusYield, sprite = pl.spriteName}
end
local function snap(label)
  local t = {tag = "plants", label = label, hoursElapsed = sys.hoursElapsed, clock = gt:getWorldAgeHours(), rows = {}}
  for _, e in ipairs(plants) do if e.plant then t.rows[e.name] = rd(e.plant) end end
  ctx.emit(t)
end
snap("start")
local steps = DAYS * 144
for s = 1, steps do
  local t = gt:getTimeOfDay() + 1 / 6
  if t >= 24 then t = t - 24 end
  gt:setTimeOfDay(t)
  ctx.tick(1)
  if s % 6 == 0 then
    local h = s / 6
    for _, e in ipairs(plants) do
      -- keep the plants watered by the script (no rain here): top up the water level every 12 hours
      if h % 12 == 0 and e.plant and e.plant.state == "seeded" then pcall(function() e.plant:water(nil, 50) end) end
    end
    if h % 6 == 0 or h <= 24 then snap("h" .. h) end
  end
end
ctx.emit({tag = "done"})
