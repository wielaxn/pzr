-- wf1: farming. M1 sowing luck for all 12 months and skill 0/5/10; W1 water loss by PlantResilience (sunny, forced); W2 rain on outside plants; W3 inside plants.
local sys = SFarmingSystem.instance
local Cmd = SFarmingSystemCommands
local names = {}
for k in pairs(farming_vegetableconf.props) do names[#names + 1] = k end
table.sort(names)
local fsq
for dx = 3, 24 do for dy = 3, 24 do
  local s = cell:getGridSquare(px + dx, py + dy, 0)
  if not fsq and s and s:isOutside() and s:getObjects():size() == 1 and s:TreatAsSolidFloor() then fsq = s end
end end
local function newPlantAt(sq, name, skill)
  local args = {x = sq:getX(), y = sq:getY(), z = 0, skill = skill or 0, typeOfSeed = name, uses = 10}
  pcall(function() Cmd.plow(bot, args) end)
  pcall(function() Cmd.seed(bot, args) end)
  return sys:getLuaObjectAt(sq:getX(), sq:getY(), 0)
end

section("M1_months", function()
  for m = 0, 11 do
    gt:setMonth(m)
    for _, skill in ipairs({0, 5, 10}) do
      for _, name in ipairs(names) do
        local cursed, bonus, hs = 0, 0, {}
        local reps = 8
        for r = 1, reps do
          local base = sys.hoursElapsed
          local pl = newPlantAt(fsq, name, skill)
          if pl then
            if pl.cursed then cursed = cursed + 1 end
            if pl.bonusYield then bonus = bonus + 1 end
            hs[#hs + 1] = string.format("%.2f", pl.health)
          end
          sys.hoursElapsed = base
        end
        ctx.emit({kind = "m1", month = m, skill = skill, crop = name, n = #hs, cursed = cursed, bonus = bonus, health = table.concat(hs, " ")})
      end
    end
  end
  gt:setMonth(6)
end)

local cm = getClimateManager()
local precip = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
local function setrain(v)
  if v > 0 then precip:setEnableAdmin(true); precip:setAdminValue(v) else precip:setEnableAdmin(true); precip:setAdminValue(0) end
  ctx.tick(10)
end
local function freeSquares(n, outside)
  local out = {}
  for dx = 3, 40 do for dy = 3, 40 do
    local s = cell:getGridSquare(px + dx, py + dy, 0)
    if s and #out < n and s:TreatAsSolidFloor() and s:getObjects():size() == 1 and s:isFree(false) then
      if outside and s:isOutside() and not s:isInARoom() then out[#out + 1] = s end
      if (not outside) and s:isInARoom() and not s:isOutside() then out[#out + 1] = s end
    end
  end end
  return out
end
local function snap(tag, list)
  local rows = {}
  for i, e in ipairs(list) do
    local pl = e.pl
    rows[#rows + 1] = string.format("%s:%s:w%.1f:h%.2f:g%d:n%.0f:m%.1f:a%.1f:f%.1f:s%.1f:wd%s:%s", e.crop, pl.state, pl.waterLvl, pl.health, pl.nbOfGrow or -1, (pl.nextGrowing or 0) - sys.hoursElapsed,
      pl.mildewLvl or -1, pl.aphidLvl or -1, pl.fliesLvl or -1, pl.slugsLvl or -1, tostring(pl.hasWeeds), tostring(pl.cursed))
  end
  ctx.emit({kind = "w_snap", tag = tag, hours = sys.hoursElapsed, rows = table.concat(rows, " ")})
end
local function runclock(hours, list, tag, every, topup)
  local steps = hours * 6
  for s = 1, steps do
    local t = gt:getTimeOfDay() + 1 / 6
    if t >= 24 then t = t - 24 end
    gt:setTimeOfDay(t)
    ctx.tick(1)
    if s % (every * 6) == 0 then snap(tag .. "_h" .. (s / 6), list) end
  end
end
local function sow(squares, crops, water)
  local list = {}
  for i, sq in ipairs(squares) do
    local name = crops[(i - 1) % #crops + 1]
    local pl = newPlantAt(sq, name, 0)
    if pl then
      pl.health = 50
      pl.waterLvl = water
      list[#list + 1] = {crop = name, pl = pl, sq = sq}
    end
  end
  return list
end

section("W1_resilience", function()
  opt("PlantGrowingSeasons", false)
  gt:setMonth(6)
  setrain(0)
  local sqs = freeSquares(12, true)
  local list = sow(sqs, {"Carrots", "Tomato", "Kale"}, 100)
  snap("start", list)
  for r = 1, 5 do
    opt("PlantResilience", r)
    for _, e in ipairs(list) do e.pl.waterLvl = 100 end
    runclock(24, list, "res" .. r, 3)
  end
  opt("PlantResilience", 3)
  -- a second pass with the water left to fall from 100 for 72 hours at the default
  for _, e in ipairs(list) do e.pl.waterLvl = 100 end
  runclock(72, list, "default", 6)
end)

section("W2_rain", function()
  opt("PlantGrowingSeasons", false)
  gt:setMonth(6)
  local sqs = freeSquares(12, true)
  local list = sow(sqs, {"Carrots", "Tomato", "Kale"}, 0)
  for _, lv in ipairs({1.0, 0.3, 0.1}) do
    for _, e in ipairs(list) do e.pl.waterLvl = 0 end
    setrain(lv)
    runclock(12, list, "rain" .. lv, 1)
  end
  setrain(0)
end)

section("W3_inside", function()
  opt("PlantGrowingSeasons", false)
  gt:setMonth(6)
  local sqs = freeSquares(6, false)
  ctx.emit({kind = "w3_squares", n = #sqs})
  local list = sow(sqs, {"Carrots", "Tomato", "Kale"}, 50)
  ctx.emit({kind = "w3_sown", n = #list})
  if #list > 0 then
    snap("in_start", list)
    setrain(1.0)
    runclock(12, list, "in_rain", 2)
    setrain(0)
    runclock(12, list, "in_dry", 2)
    opt("KillInsideCrops", true)
    runclock(12, list, "in_kill", 2)
    opt("KillInsideCrops", false)
  end
  opt("PlantGrowingSeasons", true)
  precip:setEnableAdmin(false)
end)
