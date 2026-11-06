-- K5: climate manager: channels, current values, overrides, stepping the clock with the climate update
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = tostring(v)})
  return ok, v
end
ctx.emit({tag = "max", floats = cm:getFloatMax(), colors = cm:getColorMax(), bools = cm:getBoolMax()})
for i = 0, cm:getFloatMax() - 1 do
  local f = cm:getClimateFloat(i)
  ctx.emit({tag = "float", i = i, name = f:getName(), min = f:getMin(), max = f:getMax(), internal = f:getInternalValue(), final = f:getFinalValue(), adminOn = f:isEnableAdmin(), ovOn = f:isEnableOverride()})
end
for i = 0, cm:getColorMax() - 1 do local c = cm:getClimateColor(i); ctx.emit({tag = "color", i = i, name = c:getName()}) end
for i = 0, cm:getBoolMax() - 1 do local c = cm:getClimateBool(i); ctx.emit({tag = "bool", i = i, name = c:getName(), v = c:getInternalValue()}) end
local function snapshot(tag)
  ctx.emit({tag = tag, temp = cm:getTemperature(), hum = cm:getHumidity(), cloud = cm:getCloudIntensity(), wind = cm:getWindIntensity(), windKph = cm:getWindspeedKph(), fog = cm:getFogIntensity(),
    rain = cm:getRainIntensity(), snow = cm:getSnowIntensity(), precip = cm:getPrecipitationIntensity(), night = cm:getNightStrength(), day = cm:getDayLightStrength(), glob = cm:getGlobalLightIntensity(),
    base = cm:getBaseTemperature(), daymean = cm:getDayMeanTemperature(), season = cm:getSeasonName(), seasonProg = cm:getSeasonProgression(), seasonStr = cm:getSeasonStrength(),
    air = cm:getAirMass(), airT = cm:getAirMassTemperature(), front = cm:getFrontStrength(), tod = gt:getTimeOfDay(), age = gt:getWorldAgeHours(), isSnowing = cm:isSnowing(), isRaining = cm:isRaining(), amb = cm:getAmbient(), desat = cm:getDesaturation()})
end
ctx.emit({tag = "offsets", a = cm:getSimplexOffsetA(), b = cm:getSimplexOffsetB(), c = cm:getSimplexOffsetC(), d = cm:getSimplexOffsetD()})
snapshot("before update")
cm:update(); snapshot("after update 1")
gt:setTimeOfDay(12.0); snapshot("tod 12 no update"); cm:update(); snapshot("tod 12 after update")
ctx.emit({tag = "enabled", sim = cm:getEnabledSimulation(), gen = cm:getEnabledWeatherGeneration(), fx = cm:getEnabledFxUpdate()})
-- step: update the clock by game minutes and the climate each time
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
setm(180)  -- about one game minute per update at 90 minute days
local t0 = gt:getTimeOfDay()
gt:update(false)
ctx.emit({tag = "step size hours", d = gt:getTimeOfDay() - t0, minstamp = gt:getMinutesStamp()})
for h = 1, 30 do
  for s = 1, 60 do gt:update(false); cm:update() end
  snapshot("hourly")
end
-- override
local t = cm:getClimateFloat(ClimateManager.FLOAT_TEMPERATURE)
try("enable override", function() t:setEnableOverride(true); t:setOverride(-5.0, 1.0); return "ok" end)
cm:update(); snapshot("after override -5 + update")
try("admin", function() t:setEnableOverride(false); t:setEnableAdmin(true); t:setAdminValue(33.0); return "ok" end)
cm:update(); snapshot("after admin 33 + update")
t:setEnableAdmin(false)
ctx.emit({tag = "done"})
