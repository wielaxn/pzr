-- W2: a storm stage at normal game speed: when the storm clouds start, the clock goes back to speed 1 and every thunder event is recorded with the
-- server update count and the wall clock, with the clouds' numbers (strength, radius, position); the strike spacing and the strike spread are read from it.
local ctx = ...
local gt = getGameTime()
local cm = getClimateManager()
local ts = cm:getThunderStorm()
local wp = cm:getWeatherPeriod()
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local mpd = gt:getMinutesPerDay()
cm:stopWeatherAndThunder()
ctx.emit({tag = "setup", mpd = mpd, offsets = {cm:getSimplexOffsetA(), cm:getSimplexOffsetB(), cm:getSimplexOffsetC(), cm:getSimplexOffsetD()}})
local events = {}
Events.OnThunderEvent.Add(function(x, y, strike, light, rumble)
  events[#events + 1] = {x = x, y = y, strike = strike, light = light, rumble = rumble, tick = ctx.ticks(), ms = ctx.ms(), age = gt:getWorldAgeHours()}
end)
local ok = cm:triggerCustomWeatherStage(3, 3.0)           -- start, a 3 hour storm, clearing
ctx.emit({tag = "trigger", ok = ok, running = wp:isRunning(), stage = wp:getCurrentStageID(), duration = wp:getDuration()})
setm((10 / 60) * 120 * mpd)
local steps = 0
while steps < 400 and not (wp:isRunning() and wp:getCurrentStageID() == 3 and ts:getClouds():get(0):isRunning()) do
  gt:update(false); cm:update(); steps = steps + 1
  if steps % 5 == 0 then ctx.tick(1) end
end
local function clouds()
  local out, list = {}, ts:getClouds()
  for i = 0, list:size() - 1 do
    local c = list:get(i)
    if c:isRunning() then out[#out + 1] = {i = i, strength = c:getStrength(), radius = c:getRadius(), x = c:getCurrentX(), y = c:getCurrentY()} end
  end
  return out
end
ctx.emit({tag = "storm_started", steps = steps, stage = wp:getCurrentStageID(), age = gt:getWorldAgeHours(), clouds = clouds(), frontStrength = wp:getTotalStrength(), angle = wp:getWindAngleDegrees(),
  thunderStorm = wp:isThunderStorm(), tick = ctx.ticks(), ms = ctx.ms()})
events = {}
setm(1.0)
local t0 = ctx.ms()
local last_report = 0
while ctx.ms() - t0 < 420000 and wp:isRunning() and wp:getCurrentStageID() == 3 do
  ctx.tick(10)
  if #events > last_report then
    for i = last_report + 1, #events do events[i].tag = "thunder" ctx.emit(events[i]) end
    last_report = #events
  end
end
ctx.emit({tag = "storm_end", wall_ms = ctx.ms() - t0, ticks = ctx.ticks(), clouds = clouds(), multiplier = gt:getMultiplier(), events = #events, age = gt:getWorldAgeHours()})
cm:stopWeatherAndThunder()
ctx.emit({tag = "done"})
