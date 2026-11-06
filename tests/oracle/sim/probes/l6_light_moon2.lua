-- L6: the moon. For every day of the years 1993 and 1994: the moon object asked for that date (phase number, name, float) and the night's exterior light colour at 00:00 after
-- the climate has been updated for that date. Run: python3 tools/oracle/sim.py --script tests/oracle/sim/probes/l6_light_moon2.lua --id l6_light_moon2 --bot --fast-stop
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local moon = getClimateMoon()
local function ext()
  local ok, c = pcall(function() return cm:getGlobalLight():getExterior() end)
  if ok and c then return {c:getR(), c:getG(), c:getB()} end
  return {-1, -1, -1}
end
local n = 0
for _, year in ipairs({1993, 1994}) do
  for month = 0, 11 do
    local days = gt:daysInMonth(year, month)
    for day = 0, days - 1 do
      gt:setYear(year); gt:setMonth(month); gt:setDay(day); gt:setTimeOfDay(0.0)
      local okm = pcall(function() moon:updatePhase(year, month, day) end)
      gt:update(false); cm:update(); gt:update(false); cm:update()
      ctx.tick(3)
      ctx.emit({tag = "m", y = year, mo = month, d = day, okm = okm, phase = moon:getCurrentMoonPhase(), name = moon:getPhaseName(), mf = moon:getMoonFloat(),
                night = cm:getNightStrength(), amb = cm:getAmbient(), e = ext(), cloud = cm:getCloudIntensity()})
      n = n + 1
    end
  end
end
ctx.emit({tag = "done"})
