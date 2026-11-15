-- W3: the snow on the ground through a winter, one game minute per update (the climate works once a game minute, and the snow rule counts minutes):
-- the clock is stepped in ten-minute updates to the first of December, then in one-minute updates for 120 days; per game hour one row with the hour's
-- inputs (the largest snowfall, the summed rain, the largest melt term, as the rule reads them minute by minute) and the snow strength the manager reports.
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local so = getSandboxOptions()
local wp = cm:getWeatherPeriod()
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local mpd = gt:getMinutesPerDay()
ctx.emit({tag = "setup", mpd = mpd, offsets = {cm:getSimplexOffsetA(), cm:getSimplexOffsetB(), cm:getSimplexOffsetC(), cm:getSimplexOffsetD()},
  rain = so:getOptionByName("Rain"):getValue(), temperature = so:getOptionByName("Temperature"):getValue(), start = {gt:getYear(), gt:getMonth(), gt:getDay(), gt:getTimeOfDay()}})
setm((10 / 60) * 120 * mpd)
local n = 0
while not (gt:getMonth() == 11 and gt:getDay() == 0) do
  gt:update(false); cm:update(); n = n + 1
  if n % 300 == 0 then ctx.tick(1) end
end
ctx.emit({tag = "winter_start", age = gt:getWorldAgeHours(), year = gt:getYear(), month = gt:getMonth(), day = gt:getDay(), snowStr = cm:getSnowStrength()})
setm((1 / 60) * 120 * mpd)
local agg = {fall = 0, rain = 0, melt = 0, ticks = 0, jump = false}
local last_age, last_hour = gt:getWorldAgeHours(), gt:getHour()
local steps = 120 * 1440
for i = 1, steps do
  gt:update(false); cm:update()
  local age = gt:getWorldAgeHours()
  if math.abs(age - last_age - 1 / 60) > 1e-4 then agg.jump = true end
  last_age = age
  local p, snow, t, d = cm:getPrecipitationIntensity(), cm:getPrecipitationIsSnow(), cm:getTemperature(), cm:getDayLightStrength()
  agg.ticks = agg.ticks + 1
  if snow and p > agg.fall then agg.fall = p end
  if t > 0 then local m = t / 10; m = m * 0.2 + m * 0.8 * d; if m > agg.melt then agg.melt = m end end
  if (not snow) and p > 0 then agg.rain = agg.rain + p end
  local h = gt:getHour()
  if h ~= last_hour then
    last_hour = h
    ctx.emit({tag = "h", age = age, tod = gt:getTimeOfDay(), mo = gt:getMonth(), d = gt:getDay(), y = gt:getYear(), snowStr = cm:getSnowStrength(), snowFrac = cm:getSnowFracNow(),
      fall = agg.fall, rain = agg.rain, melt = agg.melt, ticks = agg.ticks, jump = agg.jump, temp = t, precip = p, isSnow = snow, day = d, season = cm:getSeason():getSeason(),
      run = wp:isRunning(), stage = wp:getCurrentStageID(), cellTarget = (pcall(function() return getCell():getSnowTarget() end) and getCell():getSnowTarget() or -1)})
    agg = {fall = 0, rain = 0, melt = 0, ticks = 0, jump = false}
  end
  if i % 1000 == 0 then ctx.tick(1) end
end
ctx.emit({tag = "done"})
