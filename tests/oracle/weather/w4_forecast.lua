-- W4: the forecast against what happens: at the start the forecast of the days 0 to 29 ahead is read (does weather start, at which hour, the stages, the fog of the day, the
-- day's temperature and wind), then the clock runs 30 days in ten-minute steps and every real weather period start is recorded with its date and hour.
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local fc = cm:getClimateForecaster()
local wp = cm:getWeatherPeriod()
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local mpd = gt:getMinutesPerDay()
local function pc(f) local ok, v = pcall(f) if ok then return v end return "ERR" end
ctx.emit({tag = "setup", mpd = mpd, offsets = {cm:getSimplexOffsetA(), cm:getSimplexOffsetB(), cm:getSimplexOffsetC(), cm:getSimplexOffsetD()}, start = {gt:getYear(), gt:getMonth(), gt:getDay(), gt:getTimeOfDay()},
  age = gt:getWorldAgeHours(), first = fc:getDaysTillFirstWeather(), n = fc:getForecasts():size()})
for k = -10, 29 do
  local f = fc:getForecast(k)
  if f then
    local stages = {}
    local sl = f:getWeatherStages()
    for i = 0, sl:size() - 1 do stages[#stages + 1] = sl:get(i) end
    ctx.emit({tag = "fc", offset = k, starts = f:isWeatherStarts(), t0 = f:getWeatherStartTime(), t1 = f:getWeatherEndTime(), stages = stages, front = f:getAirFrontString(),
      fog = f:isHasFog(), fogStr = f:getFogStrength(), fogDur = f:getFogDuration(), snow = f:isChanceOnSnow(), heavy = f:isHasHeavyRain(), storm = f:isHasStorm(), tropical = f:isHasTropicalStorm(),
      blizzard = f:isHasBlizzard(), dawn = f:getDawn(), dusk = f:getDusk(), tmean = f:getTemperature():getTotalMean(), tday = f:getTemperature():getDayMean(), tnight = f:getTemperature():getNightMean(),
      tmin = f:getTemperature():getTotalMin(), tmax = f:getTemperature():getTotalMax(), hum = f:getHumidity():getTotalMean(), wind = f:getWindPower():getTotalMean(), cloud = f:getCloudiness():getTotalMean(),
      winddir = f:getWindDirection():getTotalMean(), overlap = (f:getWeatherOverlap() ~= nil), strength = (f:getWeatherPeriod() and f:getWeatherPeriod():getTotalStrength() or -1),
      dur = (f:getWeatherPeriod() and f:getWeatherPeriod():getDuration() or -1), name = pc(function() return f:getName() end)})
  end
end
Events.OnWeatherPeriodStart.Add(function(p)
  if p:equals(wp) then
    local s, l = {}, p:getWeatherStages()
    for i = 0, l:size() - 1 do s[#s + 1] = l:get(i):getStageID() end
    ctx.emit({tag = "real_start", age = gt:getWorldAgeHours(), y = gt:getYear(), mo = gt:getMonth(), d = gt:getDay(), tod = gt:getTimeOfDay(), strength = p:getTotalStrength(), front = p:getFrontType(),
      stages = s, duration = p:getDuration()})
  end
end)
setm((10 / 60) * 120 * mpd)
local last_day, n = -1, 0
for i = 1, 31 * 144 do
  gt:update(false); cm:update()
  if i % 300 == 0 then ctx.tick(1) end
  local d = gt:getDay()
  if d ~= last_day then
    last_day = d
    ctx.emit({tag = "day", age = gt:getWorldAgeHours(), y = gt:getYear(), mo = gt:getMonth(), d = d, fog = cm:getFogIntensity(), dawn = cm:getSeason():getDawn()})
  end
end
ctx.emit({tag = "done"})
