-- an24: what care does to a crop: water, fertiliser (once, twice), mildew, aphids, flies, slugs. Seasons off so that no plant is cursed by the month. 48 clock hours in ten-minute updates.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local so = getSandboxOptions()
local sys = SFarmingSystem.instance
local Cmd = SFarmingSystemCommands
so:getOptionByName("PlantGrowingSeasons"):setValue(false)
pcall(function() so:applySettings() end)
gt:setMonth(6)
local squares = {}
for dx = 3, 24 do for dy = 3, 24 do
  local s = cell:getGridSquare(bx + dx, by + dy, 0)
  if s and s:isOutside() and s:getObjects():size() == 1 and s:TreatAsSolidFloor() then squares[#squares + 1] = s end
end end
local conds = {"water", "dry", "fert1", "fert2", "fert3", "mildew", "aphid", "flies", "slugs", "weedy"}
local crops = {"Carrots", "Tomato", "Kale"}
local list, ix = {}, 0
for _, c in ipairs(crops) do
  for _, cd in ipairs(conds) do
    ix = ix + 1
    local sq = squares[ix * 2]
    local args = {x = sq:getX(), y = sq:getY(), z = 0, typeOfSeed = c, skill = 0, uses = 10}
    pcall(function() Cmd.plow(p, args) end)
    pcall(function() Cmd.seed(p, args) end)
    local pl = sys:getLuaObjectAt(sq:getX(), sq:getY(), 0)
    pl.health = 50
    pl.waterLvl = (cd == "dry") and 0 or 100
    if cd == "fert1" or cd == "fert2" or cd == "fert3" then
      for i = 1, tonumber(cd:sub(5)) do pcall(function() pl:fertilize({skill = 0}) end) end
    end
    if cd == "mildew" then pl.mildewLvl = 50 end
    if cd == "aphid" then pl.aphidLvl = 50 end
    if cd == "flies" then pl.fliesLvl = 50 end
    if cd == "slugs" then pl.slugsLvl = 50 end
    list[#list + 1] = {crop = c, cond = cd, pl = pl, sq = sq}
  end
end
local function weather()
  local w = "?"
  pcall(function() w = tostring(getWorld():getWeather()) end)
  local rain = false
  pcall(function() rain = RainManager.isRaining() end)
  local season = "?"
  pcall(function() season = getClimateManager():getSeasonName() end)
  return {weather = w, rain = rain, season = season}
end
local function snap(label)
  local t = {tag = "care", label = label, hoursElapsed = sys.hoursElapsed, wx = weather(), rows = {}}
  for i, e in ipairs(list) do
    local pl = e.pl
    t.rows[i] = {crop = e.crop, cond = e.cond, health = pl.health, water = pl.waterLvl, fert = pl.fertilizer, mildew = pl.mildewLvl, aphid = pl.aphidLvl, flies = pl.fliesLvl, slugs = pl.slugsLvl, weeds = pl.hasWeeds, cursed = pl.cursed, state = pl.state, nb = pl.nbOfGrow}
  end
  ctx.emit(t)
end
snap("start")
for s = 1, 48 * 6 do
  local t = gt:getTimeOfDay() + 1 / 6
  if t >= 24 then t = t - 24 end
  gt:setTimeOfDay(t)
  for _, e in ipairs(list) do if e.cond ~= "dry" and e.pl.waterLvl < 100 and s % 6 == 0 then e.pl.waterLvl = 100 end end
  ctx.tick(1)
  if s % 6 == 0 and (s <= 36 or s % 36 == 0) then snap("h" .. (s / 6)) end
end
ctx.emit({tag = "done"})
