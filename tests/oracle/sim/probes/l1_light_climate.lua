-- L1: the climate numbers the client light follows, over a game day, for the 15th of each month: one row per ten game minutes.
-- Row: date, time of day, night strength, daylight, ambient, global light intensity, desaturation, cloud, fog, precipitation, snow flag and the global light colour
-- (exterior and interior), the fog colour. Written with the clock stepped by hand and the climate manager updated at every step (as k7 does).
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local mpd = gt:getMinutesPerDay()
setm((10 / 60) * 120 * mpd)            -- ten game minutes per update
local function colour(ci)
  local out = {}
  for _, which in ipairs({"getExterior", "getInterior"}) do
    local ok, c = pcall(function() return ci[which](ci) end)
    if ok and c then out[#out + 1] = {c:getR(), c:getG(), c:getB()} else out[#out + 1] = {-1, -1, -1} end
  end
  return out
end
local function row(tag)
  local g = colour(cm:getGlobalLight())
  local f = colour(cm:getColorNewFog())
  local s = cm:getSeason()
  ctx.emit({tag = tag, y = gt:getYear(), mo = gt:getMonth(), d = gt:getDay(), tod = gt:getTimeOfDay(), night = cm:getNightStrength(), day = cm:getDayLightStrength(),
    amb = cm:getAmbient(), glob = cm:getGlobalLightIntensity(), desat = cm:getDesaturation(), cloud = cm:getCloudIntensity(), fog = cm:getFogIntensity(),
    precip = cm:getPrecipitationIntensity(), snow = cm:getSnowIntensity(), isSnow = cm:getPrecipitationIsSnow(), gext = g[1], gint = g[2], fext = f[1], fint = f[2],
    temp = cm:getTemperature(), dawn = s:getDawn(), dusk = s:getDusk(), season = s:getSeason(), seasonProg = s:getSeasonProgression()})
end
for month = 0, 11 do
  gt:setMonth(month); gt:setDay(14); gt:setTimeOfDay(0.0)
  gt:update(false); cm:update()
  for i = 1, 144 do
    gt:update(false); cm:update()
    row("h")
    if i % 36 == 0 then ctx.tick(1) end
  end
  ctx.emit({tag = "month_done", month = month})
end
ctx.emit({tag = "done"})
