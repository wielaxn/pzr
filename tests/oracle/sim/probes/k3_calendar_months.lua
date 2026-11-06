-- K3: month and year rollovers, day of week, and whether init() re-reads the start options
local ctx = ...
local gt = getGameTime()
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local function snap() return {year = gt:getYear(), month = gt:getMonth(), day = gt:getDay(), hour = gt:getHour(), nights = gt:getNightsSurvived(), dow = gt:getCalender():get(7), doy = gt:getCalender():get(6)} end
local function same(a, b) return a.year == b.year and a.month == b.month and a.day == b.day end
setm(100)
-- last day of every month, 1992..2001: how long until the date changes, and to what
for y = 1992, 2001 do
  for m = 0, 11 do
    local dim = gt:daysInMonth(y, m)
    gt:setYear(y); gt:setMonth(m); gt:setDay(dim - 1); gt:setNightsSurvived(3); gt:setTimeOfDay(23.5)
    local before = snap()
    local after, steps = nil, 0
    for i = 1, 400 do
      gt:update(false); steps = i
      local now = snap()
      if not same(before, now) then after = now; break end
    end
    ctx.emit({tag = "rollover", y = y, m = m, dim = dim, before = before, after = after, steps = steps})
  end
  ctx.tick(1)
end
-- a day index past the end of the month
gt:setYear(1993); gt:setMonth(1); gt:setDay(30); gt:setNightsSurvived(3); gt:setTimeOfDay(23.5)
local b = snap()
for i = 1, 400 do gt:update(false); local n = snap(); if not same(b, n) then ctx.emit({tag = "overlong day", before = b, after = n}); break end end
-- the calendar object follows the setters?
gt:setYear(1996); gt:setMonth(1); gt:setDay(28)
ctx.emit({tag = "calendar after setters 1996-02-29", s = snap(), cal = {gt:getCalender():get(1), gt:getCalender():get(2), gt:getCalender():get(5)}})
-- init() with other start options
local so = getSandboxOptions()
local function opt(n, v) so:getOptionByName(n):setValue(v) end
local ok, err = pcall(function() opt("StartYear", 3); opt("StartMonth", 2); opt("StartDay", 5); opt("StartTime", 1); gt:init() end)
ctx.emit({tag = "init", ok = ok, err = tostring(err), s = snap(), tod = gt:getTimeOfDay(), startY = gt:getStartYear(), startM = gt:getStartMonth(), startD = gt:getStartDay(), startT = gt:getStartTimeOfDay(), age = gt:getWorldAgeHours()})
ctx.emit({tag = "done"})
