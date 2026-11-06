-- K7: step the world clock for many days in ten minute steps, with the climate manager updated at every step; write one row per game hour
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local DAYS = 60
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local mpd = gt:getMinutesPerDay()
setm((10 / 60) * 120 * mpd)            -- ten game minutes per update
local so = getSandboxOptions()
ctx.emit({tag = "setup", mpd = mpd, offsets = {cm:getSimplexOffsetA(), cm:getSimplexOffsetB(), cm:getSimplexOffsetC(), cm:getSimplexOffsetD()},
  rain = so:getOptionByName("Rain"):getValue(), temperature = so:getOptionByName("Temperature"):getValue(), cycle = so:getOptionByName("ClimateCycle"):getValue(), start = {gt:getYear(), gt:getMonth(), gt:getDay(), gt:getTimeOfDay()}})
local function row()
  local s, n = cm:getSeason(), cm:getNextDay():getSeason()
  ctx.emit({tag = "h", age = gt:getWorldAgeHours(), tod = gt:getTimeOfDay(), y = gt:getYear(), mo = gt:getMonth(), d = gt:getDay(),
    temp = cm:getTemperature(), base = cm:getBaseTemperature(), air = cm:getAirMass(), airT = cm:getAirMassTemperature(), hum = cm:getHumidity(),
    wind = cm:getWindIntensity(), windAng = cm:getWindAngleDegrees(), windAngI = cm:getWindAngleIntensity(), cloud = cm:getCloudIntensity(), fog = cm:getFogIntensity(),
    rain = cm:getRainIntensity(), snow = cm:getSnowIntensity(), precip = cm:getPrecipitationIntensity(), night = cm:getNightStrength(), day = cm:getDayLightStrength(),
    glob = cm:getGlobalLightIntensity(), amb = cm:getAmbient(), desat = cm:getDesaturation(), front = cm:getFrontStrength(), raining = cm:isRaining(),
    dawn = s:getDawn(), dusk = s:getDusk(), noon = s:getDayHighNoon(), mean = s:getDayMeanTemperature(), dtemp = s:getDayTemperature(), pct = s:getCurDayPercent(),
    nmean = n:getDayMeanTemperature(), ndtemp = n:getDayTemperature(), npct = n:getCurDayPercent(), ndawn = n:getDawn(), ndusk = n:getDusk(), season = s:getSeason(), seasonProg = s:getSeasonProgression()})
end
local steps = DAYS * 144
local last_hour = -1
for i = 1, steps do
  gt:update(false); cm:update()
  local h = gt:getHour()
  if h ~= last_hour then last_hour = h; row() end
  if i % 300 == 0 then ctx.tick(1) end
end
ctx.emit({tag = "done"})
