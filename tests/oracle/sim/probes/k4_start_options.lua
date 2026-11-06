-- K4: the start options (year, month, day, time) and the day length option, applied the way a new world does
local ctx = ...
local gt = getGameTime()
local so = getSandboxOptions()
local function opt(n, v) so:getOptionByName(n):setValue(v) end
local function state(tag, extra)
  local s = {tag = tag, year = gt:getYear(), month = gt:getMonth(), day = gt:getDay(), tod = gt:getTimeOfDay(), hour = gt:getHour(), mpd = gt:getMinutesPerDay(),
    startY = gt:getStartYear(), startM = gt:getStartMonth(), startD = gt:getStartDay(), startT = gt:getStartTimeOfDay(), age = gt:getWorldAgeHours(), nights = gt:getNightsSurvived()}
  for k, v in pairs(extra or {}) do s[k] = v end
  ctx.emit(s)
end
local ok, err = pcall(function() so:applySettings() end)
ctx.emit({tag = "applySettings available", ok = ok, err = tostring(err)})
for t = 1, 9 do
  opt("StartTime", t); so:applySettings(); gt:init(); state("StartTime", {opt = t})
end
opt("StartTime", 2)
for _, y in ipairs({1, 2, 3, 8, 50, 100}) do
  opt("StartYear", y); so:applySettings(); gt:init(); state("StartYear", {opt = y})
end
opt("StartYear", 1)
for m = 1, 12 do opt("StartMonth", m); so:applySettings(); gt:init(); state("StartMonth", {opt = m}) end
for _, d in ipairs({1, 15, 28, 29, 30, 31}) do opt("StartDay", d); so:applySettings(); gt:init(); state("StartDay", {opt = d}) end
-- day 31 of a 30 day month and of February
opt("StartMonth", 2); opt("StartDay", 31); so:applySettings(); gt:init(); state("StartDay 31 February", {cal = {gt:getCalender():get(1), gt:getCalender():get(2), gt:getCalender():get(5)}})
local n = 0
for i = 1, 400 do gt:update(false) end
state("after 400 updates from February day index 30", {})
opt("StartMonth", 7); opt("StartDay", 9)
for v = 1, 27 do opt("DayLength", v); so:applySettings(); state("DayLength", {opt = v, daysp = gt:getDeltaMinutesPerDay()}) end
-- the sandbox minutes setter against the clock's day length: does setMinutesPerDay change the start value (minutesPerDayStart)?
opt("DayLength", 4); so:applySettings()
-- 2100 and other century years
for _, y in ipairs({1900, 2000, 2096, 2100, 2200, 2400}) do ctx.emit({tag = "feb", y = y, dim = gt:daysInMonth(y, 1)}) end
ctx.emit({tag = "done"})
