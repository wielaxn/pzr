-- c16: how an item's water resistance (set by a script) and the number of parts it covers change its wetting in rain; wetting at rain levels; drying
local _ok, _err = pcall(function()
local cm = getClimateManager()
local precip, temperature = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY), cm:getClimateFloat(ClimateManager.FLOAT_TEMPERATURE)
local function force(rain, temp)
  cm:resetOverrides(); cm:resetAdmin()
  precip:setEnableAdmin(true); precip:setAdminValue(rain)
  temperature:setEnableAdmin(true); temperature:setAdminValue(temp)
  gt:setTimeOfDay(12.0 + ((ctx.ticks() * 7) % 600) / 60.0); gt:update(false); cm:update()
end
local sq = OUT[4]
local function step(p, its, n)
  local before = {}
  for i, it in ipairs(its) do before[i] = it:getWetness() end
  for u = 1, n do set_m(4.5); p:update() end
  local t = {}
  for i, it in ipairs(its) do t[#t + 1] = (it:getWetness() - before[i]) / n end
  return t
end
-- 1 water resistance 0 to 1 on one shirt at rain 1
force(1.0, 15)
for k = 0, 20 do
  local w = k / 20
  local p = newp(0, 0, sq)
  local it = wear(p, "Base.Tshirt_Sport")
  it:setWaterResistance(w)
  local d = step(p, {it}, 4)
  ctx.emit({kind = "wres", w = w, per_update = d[1], read_back = it:getWaterResistance()})
end
-- 2 several items at water resistance 0.5 set by hand: does the number of covered parts matter
for _, f in ipairs({"Base.Hat_WinterHat", "Base.Tshirt_Sport", "Base.Jacket_Padded", "Base.Trousers_Denim", "Base.Shoes_Black", "Base.Gloves_LeatherGlovesBrown"}) do
  local p = newp(0, 0, sq)
  local it = wear(p, f)
  it:setWaterResistance(0.5)
  local d = step(p, {it}, 4)
  ctx.emit({kind = "wparts", full = f, covered = it:getNbrOfCoveredParts(), per_update = d[1]})
end
-- 3 two layers: the shirt under a jacket
do
  local p = newp(0, 0, sq)
  local a, b = wear(p, "Base.Tshirt_Sport"), wear(p, "Base.Jacket_Padded")
  local d = step(p, {a, b}, 4)
  ctx.emit({kind = "wlayers", shirt = d[1], jacket = d[2], body = p:getStats():get(CharacterStat.WETNESS)})
end
-- 4 drying: wetness 100, no rain, a range of air temperatures, one update at a time, outdoors
for _, temp in ipairs({-20, -5, 0, 4, 5, 6, 10, 15, 20, 25, 30, 35, 40}) do
  force(0, temp)
  local p = newp(0, 0, sq)
  local it = wear(p, "Base.Tshirt_Sport")
  it:setWetness(100)
  local d = step(p, {it}, 10)
  ctx.emit({kind = "dry", temp = temp, air = cm:getTemperature(), per_update = d[1]})
end
-- 4b the multiplier of an update, and the day length: rain 1, one shirt
force(1.0, 15)
for _, m in ipairs({1, 2, 4.5, 9}) do
  for _, mpd in ipairs({90, 180}) do
    gt:setMinutesPerDay(mpd)
    local p = newp(0, 0, sq)
    local it = wear(p, "Base.Tshirt_Sport")
    local before = it:getWetness()
    set_m(m); p:update()
    ctx.emit({kind = "wmult", m = m, minutes_per_day = mpd, raw = gt:getMultiplier(), per_update = it:getWetness() - before, body = p:getStats():get(CharacterStat.WETNESS)})
  end
end
gt:setMinutesPerDay(90)
-- 5 drying of several items at 15 degrees outdoors, with their own values and with water resistance and insulation changed by the script
force(0, 15)
for _, f in ipairs({"Base.Tshirt_Sport", "Base.Jacket_Padded", "Base.Hat_WinterHat", "Base.Trousers_Denim", "Base.Shoes_Black", "Base.Gloves_LeatherGlovesBrown", "Base.Apron_Garbage"}) do
  for _, cfg in ipairs({"own", "wres0", "wres1", "ins0", "wind0"}) do
    local p = newp(0, 0, sq)
    local it = wear(p, f)
    if cfg == "wres0" then it:setWaterResistance(0) elseif cfg == "wres1" then it:setWaterResistance(1) elseif cfg == "ins0" then it:setInsulation(0) elseif cfg == "wind0" then it:setWindresistance(0) end
    it:setWetness(100)
    local d = step(p, {it}, 4)
    ctx.emit({kind = "dryitem", full = f, cfg = cfg, covered = it:getNbrOfCoveredParts(), per_update = d[1], wres = it:getWaterResistance(), ins = it:getInsulation(), wind = it:getWindresistance()})
  end
end
cm:resetOverrides(); cm:resetAdmin()
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c16", err = tostring(_err)}) end
