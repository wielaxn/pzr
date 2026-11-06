-- an30: plant water against the resilience option (5 values), pests on their own, and a fast crop left dry. Seasons off. Ten-minute updates.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local so = getSandboxOptions()
local sys = SFarmingSystem.instance
local Cmd = SFarmingSystemCommands
local function setopt(name, v) local o = so:getOptionByName(name) o:setValue(v) pcall(function() so:applySettings() end) end
setopt("PlantGrowingSeasons", false)
gt:setMonth(6)
local squares = {}
for dx = 3, 24 do for dy = 3, 24 do
  local s = cell:getGridSquare(bx + dx, by + dy, 0)
  if s and s:isOutside() and s:getObjects():size() == 1 and s:TreatAsSolidFloor() then squares[#squares + 1] = s end
end end
local ix = 0
local function plant(name)
  ix = ix + 1
  local sq = squares[ix * 2]
  local args = {x = sq:getX(), y = sq:getY(), z = 0, typeOfSeed = name, skill = 0}
  pcall(function() Cmd.plow(p, args) end)
  pcall(function() Cmd.seed(p, args) end)
  return sys:getLuaObjectAt(sq:getX(), sq:getY(), 0)
end
local function step(n, each)
  for s = 1, n do
    local t = gt:getTimeOfDay() + 1 / 6
    if t >= 24 then t = t - 24 end
    gt:setTimeOfDay(t)
    ctx.tick(1)
    if each and s % 6 == 0 then each(s / 6) end
  end
end
local function weather() local w = "?" pcall(function() w = tostring(getWorld():getWeather()) end) return w end
for r = 1, 5 do
  setopt("PlantResilience", r)
  local ps = {plant("Carrots"), plant("Tomato")}
  for _, pl in ipairs(ps) do pl.waterLvl = 100 end
  local series = {}
  step(48 * 6, function(h)
    if h <= 12 or h % 6 == 0 then series[#series + 1] = {h = h, w = {ps[1].waterLvl, ps[2].waterLvl}, wx = weather()} end
  end)
  ctx.emit({tag = "water", resilience = r, series = series, pests = {{ps[1].mildewLvl, ps[1].aphidLvl, ps[1].fliesLvl, ps[1].slugsLvl}, {ps[2].mildewLvl, ps[2].aphidLvl, ps[2].fliesLvl, ps[2].slugsLvl}}})
end
setopt("PlantResilience", 3)
-- a fast crop left dry for 10 days
local dry = {plant("Radishes"), plant("Radishes")}
dry[1].waterLvl = 0 dry[2].waterLvl = 0
local wet = {plant("Radishes"), plant("Radishes")}
local serie = {}
step(10 * 24 * 6, function(h)
  for _, pl in ipairs(wet) do if pl.waterLvl < 100 then pl.waterLvl = 100 end end
  if h % 12 == 0 then serie[#serie + 1] = {h = h, dry = {dry[1].nbOfGrow, dry[1].nextGrowing - sys.hoursElapsed, dry[1].health, dry[1].state, dry[1].waterLvl}, wet = {wet[1].nbOfGrow, wet[1].nextGrowing - sys.hoursElapsed, wet[1].health, wet[1].state}} end
end)
ctx.emit({tag = "dry", series = serie})
ctx.emit({tag = "done"})
