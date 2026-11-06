-- e1: water and electricity shut-off, and generator reach. Exploration + measurement.
local ctx = ...
local cell = getCell()
local gt = getGameTime()
local so = getSandboxOptions()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "try", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local indoor, outdoor
for r = 1, 30 do
  for dx = -r, r do for dy = -r, r do
    if math.max(math.abs(dx), math.abs(dy)) == r then
      local sq = cell:getGridSquare(px + dx, py + dy, 0)
      if sq and sq:isFree(false) then
        if sq:isInARoom() and not indoor then indoor = sq end
        if sq:isOutside() and not sq:isInARoom() and not outdoor then outdoor = sq end
      end
    end
  end end
  if indoor and outdoor then break end
end
ctx.emit({kind = "squares", indoor = indoor and (indoor:getX() .. "," .. indoor:getY()) or "none", outdoor = outdoor and (outdoor:getX() .. "," .. outdoor:getY()) or "none", bot = px .. "," .. py})
local function setclock(age)       -- world age in hours -> nights, hour
  local n = math.floor(age / 24)
  local h = age - 24 * n + 7
  if h >= 24 then h = h - 24; n = n + 1 end
  gt:setNightsSurvived(n); gt:setTimeOfDay(h)
end
local function opt(name, v) so:getOptionByName(name):setValue(v) end
local function optget(name) return so:getOptionByName(name):getValue() end
ctx.emit({kind = "opts", elecshut = optget("ElecShut"), elecmod = optget("ElecShutModifier"), watershut = optget("WaterShut"), watermod = optget("WaterShutModifier"), pm = tostring(so:getElecShutModifier()), wm = tostring(so:getWaterShutModifier()), grid = tostring(so:doesPowerGridExist())})
-- A: boundary of the electricity shut day
local function read(tag, extra)
  local row = {kind = "shut", tag = tag, age = gt:getWorldAgeHours(), nights = gt:getNightsSurvived(), tod = gt:getTimeOfDay()}
  for k, sq in pairs({["in"] = indoor, out = outdoor}) do
    if sq then
      row["elec_" .. k] = sq:haveElectricity()
      row["grid_" .. k] = sq:hasGridPower()
      row["nopow_" .. k] = sq:isNoPower()
      row["water_" .. k] = sq:hasWater()
      row["nowater_" .. k] = sq:isNoWater()
    end
  end
  for k, v in pairs(extra or {}) do row[k] = v end
  ctx.emit(row)
end
opt("ElecShutModifier", 5); opt("WaterShutModifier", 7)
for _, age in ipairs({0, 1, 24, 100, 118, 119, 119.5, 119.9, 120, 120.1, 121, 143, 144, 150, 167, 168, 169, 300, 1000}) do
  setclock(age); ctx.tick(2); read("m5_7", {t = age})
end
for _, m in ipairs({-1, 0, 1}) do
  opt("ElecShutModifier", m); opt("WaterShutModifier", m)
  for _, age in ipairs({0, 5, 24, 25, 100}) do setclock(age); ctx.tick(2); read("m" .. m, {t = age}) end
end
-- enum value against modifier: does the enum matter once the modifier is set?
opt("ElecShutModifier", 5); opt("WaterShutModifier", 5)
for e = 1, 9 do
  opt("ElecShut", e); opt("WaterShut", e)
  for _, age in ipairs({0, 100, 130}) do setclock(age); ctx.tick(2); read("enum" .. e, {t = age}) end
end
opt("ElecShut", 2); opt("WaterShut", 2)
-- B: the random draw of the shut day from the enum
for e = 1, 9 do
  opt("ElecShut", e); opt("WaterShut", e)
  local ev, wv = {}, {}
  for i = 1, 60 do
    local ok1 = pcall(function() so:randomElectricityShut() end)
    local ok2 = pcall(function() so:randomWaterShut() end)
    ev[#ev + 1] = optget("ElecShutModifier"); wv[#wv + 1] = optget("WaterShutModifier")
  end
  ctx.emit({kind = "draw", enum = e, elec = table.concat(ev, ","), water = table.concat(wv, ",")})
end
opt("ElecShut", 2); opt("WaterShut", 2); opt("ElecShutModifier", 14); opt("WaterShutModifier", 14)
-- C: generator reach (grid off)
setclock(2000); opt("ElecShutModifier", 5); ctx.tick(2)
try("hydro", function() return tostring(getWorld():isHydroPowerOn()) end)
if outdoor then
  local gen
  local ok = try("gen new", function()
    local item = instanceItem("Base.Generator")
    gen = IsoGenerator.new(item, cell, outdoor)
    gen:setCondition(100); gen:setFuel(10); gen:setConnected(true); gen:setActivated(true)
    return "fuel=" .. gen:getFuel() .. " max=" .. gen:getMaxFuel() .. " use=" .. gen:getTotalPowerUsing() .. " base=" .. tostring(gen:getBasePowerConsumption()) .. " min=" .. gen:getMinAffectedLevel() .. " max=" .. gen:getMaxAffectedLevel()
  end)
  if gen then
    ctx.tick(20)
    local gx, gy = outdoor:getX(), outdoor:getY()
    try("gen state", function() return "act=" .. tostring(gen:isActivated()) .. " conn=" .. tostring(gen:isConnected()) .. " use=" .. gen:getTotalPowerUsing() .. " min=" .. gen:getMinAffectedLevel() .. " max=" .. gen:getMaxAffectedLevel() .. " soundprefix=" .. tostring(gen:getSoundPrefix()) end)
    -- reach: all existing squares in a box around the generator, at levels -1..6; report by distance
    local rows = {}
    for dz = -2, 6 do
      for dx = -26, 26 do for dy = -26, 26 do
        local sq = cell:getGridSquare(gx + dx, gy + dy, dz)
        if sq then
          local d = math.max(math.abs(dx), math.abs(dy))
          local key = dz .. ":" .. d .. ":" .. (sq:isInARoom() and "in" or "out")
          local r = rows[key] or {n = 0, e = 0}
          r.n = r.n + 1; if sq:haveElectricity() then r.e = r.e + 1 end
          rows[key] = r
        end
      end end
    end
    local keys = {}
    for k in pairs(rows) do keys[#keys + 1] = k end
    table.sort(keys)
    for _, k in ipairs(keys) do ctx.emit({kind = "reach", key = k, n = rows[k].n, powered = rows[k].e}) end
    -- euclid vs chebyshev: report the farthest powered and the nearest unpowered at level 0 with true distances
    local far, near = 0, 1e9
    for dx = -26, 26 do for dy = -26, 26 do
      local sq = cell:getGridSquare(gx + dx, gy + dy, 0)
      if sq then
        local e = math.sqrt(dx * dx + dy * dy)
        if sq:haveElectricity() then if e > far then far = e end else if e < near then near = e end end
      end
    end end
    ctx.emit({kind = "reach_eu", farthest_powered = far, nearest_unpowered = near})
    try("gen off", function() gen:setActivated(false) ctx.tick(2) return tostring(outdoor:haveElectricity()) end)
    try("gen remove", function() gen:remove() return "ok" end)
  end
end
-- restore: the options and the clock a later script expects
opt("ElecShutModifier", 14); opt("WaterShutModifier", 14); opt("ElecShut", 2); opt("WaterShut", 2)
gt:setNightsSurvived(0); gt:setTimeOfDay(9.0)
