-- W1 (light variant: no channel internals): the weather generator over many game days in one world: step the clock in ten-minute updates with the climate updated at each step (as probe k7),
-- one row per game hour (channels, the period's state, the day's fog), one row per weather-period event (start, stage, stop, complete) with the period's
-- whole stage list at its start, one row per hour with the thunder events counted.
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local so = getSandboxOptions()
local wp = cm:getWeatherPeriod()
local ts = cm:getThunderStorm()
local DAYS = 366
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local mpd = gt:getMinutesPerDay()
setm((10 / 60) * 120 * mpd)            -- ten game minutes per update
local function pc(f) local ok, v = pcall(f) if ok then return v end return "ERR" end
ctx.emit({tag = "setup", mpd = mpd, offsets = {cm:getSimplexOffsetA(), cm:getSimplexOffsetB(), cm:getSimplexOffsetC(), cm:getSimplexOffsetD()},
  rain = so:getOptionByName("Rain"):getValue(), temperature = so:getOptionByName("Temperature"):getValue(), cycle = so:getOptionByName("ClimateCycle"):getValue(),
  fogcycle = so:getOptionByName("FogCycle"):getValue(), start = {gt:getYear(), gt:getMonth(), gt:getDay(), gt:getTimeOfDay()}, days = DAYS})

local function stages_of(p)
  local out, list = {}, p:getWeatherStages()
  for i = 0, list:size() - 1 do
    local s = list:get(i)
    out[#out + 1] = {s:getStageID(), s:getStageDuration(), s:getStageStart()}
  end
  return out
end
local function period_fields(p)
  local s = cm:getSeason()
  return {front = p:getFrontType(), strength = p:getTotalStrength(), angle = p:getWindAngleDegrees(), duration = p:getDuration(),
    storm = p:hasStorm(), tropical = p:hasTropical(), blizzard = p:hasBlizzard(), heavy = p:hasHeavyRain(), cloud = tostring(p:getCloudColor():getExterior()),
    season = s:getSeason(), mean = s:getDayMeanTemperature(), month = gt:getMonth(), day = gt:getDay(), year = gt:getYear(), tod = gt:getTimeOfDay(), temp = cm:getTemperature()}
end
local function ev(name)
  return function(p)
    local r = period_fields(p)
    r.tag = "ev"; r.ev = name; r.age = gt:getWorldAgeHours(); r.stage = p:getCurrentStageID(); r.running = p:isRunning(); r.real = p:equals(wp)
    if name == "start" then r.stages = stages_of(p) end
    ctx.emit(r)
  end
end
Events.OnWeatherPeriodStart.Add(ev("start"))
Events.OnWeatherPeriodStage.Add(ev("stage"))
Events.OnWeatherPeriodStop.Add(ev("stop"))
Events.OnWeatherPeriodComplete.Add(ev("complete"))
local thunder = {n = 0, strike = 0, light = 0, rumble = 0}
Events.OnThunderEvent.Add(function(x, y, strike, light, rumble)
  thunder.n = thunder.n + 1
  if strike then thunder.strike = thunder.strike + 1 end
  if light then thunder.light = thunder.light + 1 end
  if rumble then thunder.rumble = thunder.rumble + 1 end
end)

local function internals()
  local a, o, oi = {}, {}, {}
  for i = 0, 12 do
    local c = cm:getClimateFloat(i)
    a[#a + 1] = c:getInternalValue(); o[#o + 1] = c:getOverride(); oi[#oi + 1] = c:getOverrideInterpolate()
  end
  return a, o, oi
end
local function row()
  local s, n = cm:getSeason(), cm:getNextDay():getSeason()
  local internal, override, interp = nil, nil, nil
  local gl = cm:getGlobalLight():getExterior()
  ctx.emit({tag = "h", age = gt:getWorldAgeHours(), tod = gt:getTimeOfDay(), y = gt:getYear(), mo = gt:getMonth(), d = gt:getDay(),
    temp = cm:getTemperature(), air = cm:getAirMass(), airT = cm:getAirMassTemperature(), hum = cm:getHumidity(),
    wind = cm:getWindIntensity(), windAng = cm:getWindAngleDegrees(), windAngI = cm:getWindAngleIntensity(), cloud = cm:getCloudIntensity(), fog = cm:getFogIntensity(),
    precip = cm:getPrecipitationIntensity(), isSnow = cm:getPrecipitationIsSnow(), night = cm:getNightStrength(), day = cm:getDayLightStrength(),
    glob = cm:getGlobalLightIntensity(), amb = cm:getAmbient(), desat = cm:getDesaturation(), view = cm:getViewDistance(),
    snowStr = cm:getSnowStrength(), snowFrac = cm:getSnowFracNow(), glr = pc(function() return gl:getR() end), glg = pc(function() return gl:getG() end), glb = pc(function() return gl:getB() end), gla = pc(function() return gl:getAlpha() end),
    dawn = s:getDawn(), dusk = s:getDusk(), noon = s:getDayHighNoon(), mean = s:getDayMeanTemperature(), season = s:getSeason(), seasonProg = s:getSeasonProgression(),
    nmean = n:getDayMeanTemperature(), pct = s:getCurDayPercent(), npct = n:getCurDayPercent(), base = cm:getBaseTemperature(), internal = internal, override = override, interp = interp,
    windPower = cm:getWindPower(), windKph = cm:getWindspeedKph(), humidityDay = cm:getHumidity(), frontStr = cm:getFrontStrength(),
    run = wp:isRunning(), stage = wp:getCurrentStageID(), pstr = wp:getCurrentStrength(), pnoise = wp:getWeatherNoise(), pthr = wp:getRainThreshold(),
    pfinal = wp:getPrecipitationFinal(), ptotal = wp:getTotalProgress(), thundering = cm:getIsThunderStorming(), interference = cm:getWeatherInterference(),
    clouds = ts:getClouds():size(), tn = thunder.n, ts = thunder.strike, tl = thunder.light, tr = thunder.rumble})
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
