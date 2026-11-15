-- W2s: thunder and lightning in the stock client's own solo world (a dedicated server only sends the strikes to its clients, so the server cannot count them):
-- a custom storm period is started (start 1 h, storm 1 h, clearing 1 h; strength 0.95), the script waits for the storm stage, then records every OnThunderEvent
-- with the update counter and the wall clock, and the clouds' numbers every 300 updates, for about 150 seconds.
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label w2s --script tests/oracle/weather/w2s_thunder_solo.lua --seconds 1500
local cm = getClimateManager()
local ts = cm:getThunderStorm()
local wp = cm:getWeatherPeriod()
local gt = getGameTime()
local function num(f) local ok, v = pcall(f) if ok then return v end return nil end
Pz.log({ ev = "start", mpd = gt:getMinutesPerDay(), mult = gt:getMultiplier() })
Pz.time(12)
Pz.wait(120)
cm:stopWeatherAndThunder()
local ok = cm:triggerCustomWeatherStage(3, 1.0)
Pz.log({ ev = "trigger", ok = ok, running = wp:isRunning(), stage = wp:getCurrentStageID(), duration = wp:getDuration(), strength = wp:getTotalStrength() })
Events.OnThunderEvent.Add(function(x, y, strike, light, rumble)
  local p = Pz.player()
  Pz.log({ ev = "thunder", x = x, y = y, strike = strike, light = light, rumble = rumble, n = Pz.n(), ms = getTimestampMs(), px = p:getX(), py = p:getY(), age = gt:getWorldAgeHours(),
    sky = num(function() return gt:getSkyLightLevel(0) end) })
end)
local function clouds(tag)
  local list = ts:getClouds()
  for i = 0, list:size() - 1 do
    local c = list:get(i)
    if c:isRunning() then Pz.log({ ev = "cloud", tag = tag, i = i, strength = c:getStrength(), radius = c:getRadius(), cx = c:getCurrentX(), cy = c:getCurrentY(), n = Pz.n(), ms = getTimestampMs() }) end
  end
end
local waited = 0
while not (wp:isRunning() and wp:getCurrentStageID() == 3) and waited < 30000 do
  Pz.wait(60) waited = waited + 60
  if waited % 1200 == 0 then Pz.log({ ev = "waiting", stage = wp:getCurrentStageID(), age = gt:getWorldAgeHours(), n = Pz.n() }) end
end
Pz.log({ ev = "storm", n = Pz.n(), ms = getTimestampMs(), stage = wp:getCurrentStageID(), waited = waited, age = gt:getWorldAgeHours() })
clouds("start")
local t0 = getTimestampMs()
local k = 0
while getTimestampMs() - t0 < 150000 and wp:isRunning() and wp:getCurrentStageID() == 3 do
  Pz.wait(300)
  k = k + 1
  if k % 2 == 0 then clouds("run") end
end
Pz.log({ ev = "end", n = Pz.n(), ms = getTimestampMs(), wall = getTimestampMs() - t0, stage = wp:getCurrentStageID() })
cm:stopWeatherAndThunder()
Pz.log({ ev = "done" })
Pz.done()
