-- W5: the wet ground, the puddles and the muddy puddles under a set rain and after it, at normal game speed: an admin precipitation value is set
-- (0.25, 0.5, 1.0, each for the same number of server updates), then 0; every 20 updates one row with the three values, the rain the manager reports,
-- the time multipliers and the wall clock; the rates per update and per second are read from it.
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local pud = IsoPuddles.getInstance()
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local function pc(f) local ok, v = pcall(f) if ok then return v end return "ERR" end
setm(1.0)
cm:stopWeatherAndThunder()
local P = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
ctx.emit({tag = "setup", mpd = gt:getMinutesPerDay(), mult = gt:getMultiplier(), thirty = gt:getThirtyFPSMultiplier(), temp = cm:getTemperature()})
local function row(phase)
  ctx.emit({tag = "r", phase = phase, tick = ctx.ticks(), ms = ctx.ms(), wet = pud:getWetGroundFinalValue(), size = pud:getPuddlesSizeFinalValue(), mud = pud:getMuddyPuddlesFinalValue(),
    rain = cm:getRainIntensity(), precip = cm:getPrecipitationIntensity(), mult = gt:getMultiplier(), thirty = gt:getThirtyFPSMultiplier(), temp = cm:getTemperature(),
    age = gt:getWorldAgeHours(), tod = gt:getTimeOfDay()})
end
local function hold(phase, ticks)
  for i = 1, ticks do
    ctx.tick(1)
    if i % 20 == 0 then row(phase) end
  end
end
row("start")
hold("dry0", 100)
for _, v in ipairs({0.25, 0.5, 1.0}) do
  P:setEnableAdmin(true); P:setAdminValue(v)
  hold("rain" .. v, 400)
end
P:setEnableAdmin(false)
hold("dry1", 1200)
ctx.emit({tag = "done"})
