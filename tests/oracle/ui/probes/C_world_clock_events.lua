-- context: world
-- Spec: spec/ui/events.md E13. Order and count of EveryOneMinute / EveryTenMinutes / EveryHours / EveryDays when the clock crosses a minute, ten minutes,
-- an hour and midnight. The probe moves the time of day (getGameTime():setTimeOfDay) to just before each boundary at speed 1 and records the events per update.
local gt = getGameTime()
local tick = -1
Events.OnTick.Add(function(n) tick = n end)
local log = {}
for _, n in ipairs({ "EveryOneMinute", "EveryTenMinutes", "EveryHours", "EveryDays" }) do
	Events[n].Add(function(...) log[#log + 1] = { n, tick, select("#", ...), gt:getHour(), gt:getMinutes(), gt:getDay() } end)
end
local function cross(label, tod)
	log = {}
	local ok = pcall(function() gt:setTimeOfDay(tod) end)
	local day0 = gt:getDay()
	P.wait(40)
	P.emit("clock_" .. label, { set_ok = ok, from = tod, day_before = day0, day_after = gt:getDay(), tod_after = gt:getTimeOfDay(), events = log })
end
cross("minute", 9.9986)     -- 9:59:55 -> crosses 10:00 within about 20 frames at speed 1 (hour, ten minutes, minute); run 1 started 3.7 s too early
cross("ten", 10.1650)       -- 10:09.9 -> 10:10 (minute, ten minutes)
cross("midnight", 23.9975)  -- crosses 24:00 (day, hour, ten minutes, minute)
-- clock multiplier 1000 (setGameSpeed does not change it): about 4.4 game minutes pass per update, so "no catch-up" shows as one EveryOneMinute per update
local okm = pcall(function() gt:setMultiplier(1000) end)
log = {}
local n0 = gt:getWorldAgeHours()
local u0 = tick
P.wait(60)
pcall(function() gt:setMultiplier(1) end)
local cnt = {}
for _, e in ipairs(log) do cnt[e[1]] = (cnt[e[1]] or 0) + 1 end
P.emit("clock_fast", { set_ok = okm, minutes_passed = (gt:getWorldAgeHours() - n0) * 60, updates = tick - u0, counts = cnt, first = { log[1], log[2], log[3] }, multiplier_after = gt:getTrueMultiplier() })
