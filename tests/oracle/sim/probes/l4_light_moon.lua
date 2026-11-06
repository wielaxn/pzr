-- L4: the global light colour at 00:00 of every day of 1993 July to October (night strength 1), to read how the night colour moves with the date (the moon).
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local function ext()
  local ok, c = pcall(function() return cm:getGlobalLight():getExterior() end)
  if ok and c then return {c:getR(), c:getG(), c:getB()} end
  return {-1, -1, -1}
end
local n = 0
for month = 0, 11 do
  local days = gt:daysInMonth(1993, month)
  for day = 0, days - 1 do
    gt:setMonth(month); gt:setDay(day); gt:setTimeOfDay(0.0)
    gt:update(false); cm:update(); gt:update(false); cm:update()
    ctx.emit({tag = "m", mo = month, d = day, night = cm:getNightStrength(), amb = cm:getAmbient(), e = ext(), desat = cm:getDesaturation(), cloud = cm:getCloudIntensity()})
    n = n + 1
    if n % 20 == 0 then ctx.tick(1) end
  end
end
ctx.emit({tag = "done"})
