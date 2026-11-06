-- L2: the climate numbers the client light follows under forced weather, at noon and at 18:00 of the start day: rain, snow, fog and cloud at several strengths.
-- The weather is started with the manager's custom weather call (rain, snow) or an admin value (fog, cloud); the clock is stepped by one game minute per update with
-- the manager updated every step, one row per step for the first minutes and then every five.
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local mpd = gt:getMinutesPerDay()
setm((1 / 60) * 120 * mpd)             -- one game minute per update
local function colour(ci)
  local out = {}
  for _, which in ipairs({"getExterior", "getInterior"}) do
    local ok, c = pcall(function() return ci[which](ci) end)
    if ok and c then out[#out + 1] = {c:getR(), c:getG(), c:getB()} else out[#out + 1] = {-1, -1, -1} end
  end
  return out
end
local function row(tag, label, step)
  local g = colour(cm:getGlobalLight())
  ctx.emit({tag = tag, label = label, step = step, tod = gt:getTimeOfDay(), night = cm:getNightStrength(), day = cm:getDayLightStrength(), amb = cm:getAmbient(),
    glob = cm:getGlobalLightIntensity(), desat = cm:getDesaturation(), cloud = cm:getCloudIntensity(), fog = cm:getFogIntensity(), precip = cm:getPrecipitationIntensity(),
    rain = cm:getRainIntensity(), snow = cm:getSnowIntensity(), isSnow = cm:getPrecipitationIsSnow(), wind = cm:getWindIntensity(), gext = g[1], gint = g[2], temp = cm:getTemperature()})
end
local function clearAll()
  pcall(function() cm:stopWeatherAndThunder() end)
  pcall(function() cm:resetAdmin() end)
  for _, name in ipairs({"FLOAT_FOG_INTENSITY", "FLOAT_CLOUD_INTENSITY", "FLOAT_PRECIPITATION_INTENSITY"}) do
    pcall(function() cm:getClimateFloat(ClimateManager[name]):setEnableAdmin(false) end)
  end
end
local function run(label, start, hour)
  clearAll()
  gt:setTimeOfDay(hour)
  for i = 1, 30 do gt:update(false); cm:update() end
  row("base", label, 0)
  local ok, err = pcall(start)
  ctx.emit({tag = "start", label = label, ok = ok, err = tostring(err)})
  for i = 1, 90 do
    gt:update(false); cm:update()
    if i <= 20 or i % 5 == 0 then row("w", label, i) end
    if i % 30 == 0 then ctx.tick(1) end
  end
end
local function admin(name, v)
  return function()
    local c = cm:getClimateFloat(ClimateManager[name])
    c:setEnableAdmin(true); c:setAdminValue(v)
  end
end
for _, hour in ipairs({12.0, 18.0}) do
  local h = string.format("%02d", hour)
  run("clear_" .. h, function() end, hour)
  for _, i in ipairs({0.1, 0.3, 0.6, 1.0}) do run("rain" .. i .. "_" .. h, function() cm:triggerCustomWeather(i, false) end, hour) end
  for _, i in ipairs({0.3, 1.0}) do run("snow" .. i .. "_" .. h, function() cm:triggerCustomWeather(i, true) end, hour) end
  for _, i in ipairs({0.3, 0.6, 1.0}) do run("fog" .. i .. "_" .. h, admin("FLOAT_FOG_INTENSITY", i), hour) end
  for _, i in ipairs({0.5, 1.0}) do run("cloud" .. i .. "_" .. h, admin("FLOAT_CLOUD_INTENSITY", i), hour) end
end
ctx.emit({tag = "done"})
