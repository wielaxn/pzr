-- c_probe_climate: sandbox effects, part C, run 2: the climate options by stepping the clock in ten-minute updates (as probe k7), one session.
-- R: Rain 1..5 (25 game days each, hourly rows: air mass, precipitation, wind, temperature), C: ClimateCycle 2..6, F: FogCycle 2..3,
-- D: DayNightCycle 1..3 and NightLength 1..5 at four times of day, T: Temperature 1..5 (season mean), M: MaxFogIntensity and MaxRainFxIntensity (read only).
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local so = getSandboxOptions()
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local mpd = gt:getMinutesPerDay()
setm((10 / 60) * 120 * mpd)            -- ten game minutes per update
local function opt(name, v) so:getOptionByName(name):setValue(v) end
local function pc(f) local ok, v = pcall(f) if ok then return v end return "ERR" end
ctx.emit({tag = "setup", mpd = mpd, offsets = {cm:getSimplexOffsetA(), cm:getSimplexOffsetB(), cm:getSimplexOffsetC(), cm:getSimplexOffsetD()},
  start = {gt:getYear(), gt:getMonth(), gt:getDay(), gt:getTimeOfDay()}})
local function step() gt:update(false); cm:update() end
local function row(tag, extra)
  local s = cm:getSeason()
  local r = {tag = tag, age = gt:getWorldAgeHours(), tod = gt:getTimeOfDay(), mo = gt:getMonth(), d = gt:getDay(),
    air = cm:getAirMass(), airT = cm:getAirMassTemperature(), temp = cm:getTemperature(), wind = cm:getWindIntensity(), precip = cm:getPrecipitationIntensity(),
    rain = cm:getRainIntensity(), snow = cm:getSnowIntensity(), fog = cm:getFogIntensity(), cloud = cm:getCloudIntensity(), night = cm:getNightStrength(), day = cm:getDayLightStrength(),
    dawn = s:getDawn(), dusk = s:getDusk(), mean = s:getDayMeanTemperature(), isday = pc(function() return gt:isDay() end), isnight = pc(function() return gt:isNight() end),
    raining = cm:isRaining(), snowing = pc(function() return cm:isSnowing() end)}
  for k, v in pairs(extra or {}) do r[k] = v end
  ctx.emit(r)
end
local function run_days(days, tag, extra)
  local last = -1
  for i = 1, days * 144 do
    step()
    local h = gt:getHour()
    if h ~= last then last = h; row(tag, extra) end
    if i % 300 == 0 then ctx.tick(1) end
  end
end
local function run_hours(hours, tag, extra)
  local last = -1
  for i = 1, hours * 6 do
    step()
    local h = gt:getHour()
    if h ~= last then last = h; row(tag, extra) end
  end
end

-- Rain
for r = 1, 5 do
  opt("Rain", r)
  ctx.emit({tag = "rain_start", rain = r})
  run_days(25, "R", {opt = r})
end
opt("Rain", 3)

-- ClimateCycle
for c = 2, 6 do
  opt("ClimateCycle", c)
  ctx.emit({tag = "cycle_start", cycle = c})
  run_hours(8, "C", {opt = c})
end
opt("ClimateCycle", 1)
run_hours(2, "C", {opt = 1})

-- FogCycle
for f = 2, 3 do
  opt("FogCycle", f)
  ctx.emit({tag = "fog_start", fog = f})
  run_hours(30, "F", {opt = f})
end
opt("FogCycle", 1)
run_hours(2, "F", {opt = 1})

-- DayNightCycle and NightLength at fixed times of day
local function set_tod(h)
  gt:setTimeOfDay(h)
  step(); step()
end
for dn = 1, 3 do
  opt("DayNightCycle", dn)
  for _, h in ipairs({3.0, 8.0, 13.0, 22.0}) do
    set_tod(h)
    row("D", {opt = dn, setting = "DayNightCycle", at = h})
  end
end
opt("DayNightCycle", 1)
for nl = 1, 5 do
  opt("NightLength", nl)
  for _, h in ipairs({3.0, 13.0, 22.0}) do
    set_tod(h)
    row("D", {opt = nl, setting = "NightLength", at = h})
  end
end
opt("NightLength", 3)

-- Temperature: the day's mean temperature the season reports and the air temperature at noon
for t = 1, 5 do
  opt("Temperature", t)
  for _ = 1, 144 do step() end
  set_tod(12.5)
  row("T", {opt = t, setting = "Temperature"})
end
opt("Temperature", 3)

-- the visual caps are read by the client only: record that the server keeps the stored values
ctx.emit({tag = "caps", fog = so:getOptionByName("MaxFogIntensity"):getValue(), rainfx = so:getOptionByName("MaxRainFxIntensity"):getValue(), snow = so:getOptionByName("EnableSnowOnGround"):getValue()})
ctx.emit({tag = "done"})
