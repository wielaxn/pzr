-- wf3: plants with less water than their need (stage hours, health), and the stress of animals under noise, rain, hunger and the character's presence.
local sys = SFarmingSystem.instance
local Cmd = SFarmingSystemCommands
local function newPlantAt(sq, name)
  local args = {x = sq:getX(), y = sq:getY(), z = 0, skill = 0, typeOfSeed = name, uses = 10}
  pcall(function() Cmd.plow(bot, args) end)
  pcall(function() Cmd.seed(bot, args) end)
  return sys:getLuaObjectAt(sq:getX(), sq:getY(), 0)
end
local sq_free = sites(2, 40, function(sq) return sq:isOutside() and not sq:isInARoom() and sq:getObjects():size() == 1 and sq:TreatAsSolidFloor() and sq:isFree(false) end, 60)
local cm = getClimateManager()
local precip = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
precip:setEnableAdmin(true); precip:setAdminValue(0)
opt("PlantGrowingSeasons", false); gt:setMonth(6); ctx.tick(10)
do
  local waters = {0, 20, 40, 60, 70, 100}
  local list = {}
  for i, w in ipairs(waters) do
    for rep = 1, 2 do
      local sq = sq_free[(i - 1) * 2 + rep]
      local pl = newPlantAt(sq, rep == 1 and "Carrots" or "Tomato")
      if pl then pl.health = 50; pl.waterLvl = w; list[#list + 1] = {w = w, pl = pl, crop = rep == 1 and "Carrots" or "Tomato", rows = {}} end
    end
  end
  local base = sys.hoursElapsed
  for s = 1, 6 * 48 do
    local t = gt:getTimeOfDay() + 1 / 6
    if t >= 24 then t = t - 24 end
    gt:setTimeOfDay(t)
    ctx.tick(1)
    if s % 36 == 0 then
      for _, e in ipairs(list) do e.rows[#e.rows + 1] = string.format("%d:w%.1f:h%.1f:g%d:n%.0f:%s", s / 6, e.pl.waterLvl, e.pl.health, e.pl.nbOfGrow, e.pl.nextGrowing - sys.hoursElapsed, e.pl.state) end
    end
  end
  for _, e in ipairs(list) do ctx.emit({kind = "w_need", crop = e.crop, water0 = e.w, need = e.pl.waterNeeded, rows = table.concat(e.rows, " ")}) end
end

-- stress of animals
do
  local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
  local OUT = sites(3, 40, function(sq) return sq:isOutside() and not sq:isInARoom() and sq:getObjects():size() == 1 and sq:isFree(false) end, 20)
  local list = {}
  for i, k in ipairs({"cow", "hen", "ewe", "sow"}) do
    local a = A.add(cell, k, OUT[i]:getX() + 0.5, OUT[i]:getY() + 0.5)
    list[#list + 1] = {k = k, a = a, id = a:getAnimalID()}
  end
  ctx.tick(5)
  for _, e in ipairs(list) do e.a:getData():setAge(500); e.a:setHoursSurvived(500 * 24); e.a:getStats():set(CharacterStat.HUNGER, 0); e.a:getStats():set(CharacterStat.THIRST, 0) end
  local function st(e) local ok, v = pcall(function() return e.a:getStress() end); return ok and v or -1 end
  local function phase(tag, hours, fn)
    local rows = {}
    for _, e in ipairs(list) do rows[e.k] = {string.format("%.4f", st(e))} end
    for h = 1, hours do
      if fn then fn(h) end
      A.hours(ctx, 1, 2)
      for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.THIRST, 0); table.insert(rows[e.k], string.format("%.4f", st(e))) end
    end
    local parts = {}
    for k, v in pairs(rows) do parts[#parts + 1] = k .. "=" .. table.concat(v, ",") end
    table.sort(parts)
    ctx.emit({kind = "stress", tag = tag, rows = table.concat(parts, " ")})
  end
  phase("control", 12, function() for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0) end end)
  phase("noise", 12, function() for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0); pcall(function() addSound(nil, math.floor(e.a:getX()), math.floor(e.a:getY()), 0, 20, 100) end) end end)
  phase("rain", 12, function() precip:setAdminValue(1.0); for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0) end end)
  precip:setAdminValue(0); ctx.tick(10)
  phase("hunger", 12, function() for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0.9) end end)
  phase("hurt", 6, function() for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0); e.a:setHealth(0.5) end end)
  for _, e in ipairs(list) do pcall(function() e.a:setHealth(0) end) end
end
precip:setEnableAdmin(false); opt("PlantGrowingSeasons", true)
