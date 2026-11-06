-- K1: what the world clock exposes about the calendar, and what each setter does
local ctx = ...
local gt = getGameTime()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = tostring(v)})
  return ok, v
end
local function state(tag)
  ctx.emit({tag = tag, year = gt:getYear(), month = gt:getMonth(), day = gt:getDay(), dayp1 = gt:getDayPlusOne(), hour = gt:getHour(), minutes = gt:getMinutes(),
    tod = gt:getTimeOfDay(), nights = gt:getNightsSurvived(), days = gt:getDaysSurvived(), age = gt:getWorldAgeHours(), hs = gt:getHoursSurvived(),
    startY = gt:getStartYear(), startM = gt:getStartMonth(), startD = gt:getStartDay(), startT = gt:getStartTimeOfDay(), mpd = gt:getMinutesPerDay(), minstamp = gt:getMinutesStamp()})
end
state("initial")
local so = getSandboxOptions()
for _, n in ipairs({"StartYear","StartMonth","StartDay","StartTime","DayLength","Temperature","Rain","DayNightCycle","ClimateCycle","FogCycle","NightLength","NightDarkness"}) do
  local o = so:getOptionByName(n)
  ctx.emit({tag = "option", name = n, value = o and o:getValue() or nil})
end
try("calender", function() local c = gt:getCalender(); return tostring(c) end)
try("calender fields", function() local c = gt:getCalender(); return c:get(1) .. "/" .. c:get(2) .. "/" .. c:get(5) .. "/" .. c:get(11) .. "/" .. c:get(12) end)
for y = 1992, 2001 do for m = 0, 11 do
  local ok, v = pcall(function() return gt:daysInMonth(y, m) end)
  ctx.emit({tag = "dim", y = y, m = m, ok = ok, v = ok and v or tostring(v)})
end end
-- set fields
gt:setYear(1993); gt:setMonth(1); gt:setDay(27)
state("after setYear 1993 setMonth 1 setDay 27")
gt:setNightsSurvived(10); gt:setTimeOfDay(13.5)
state("after nights 10 tod 13.5")
gt:setTimeOfDay(23.9); state("tod 23.9")
gt:setTimeOfDay(0.5); state("tod 0.5")
gt:setTimeOfDay(6.99); state("tod 6.99")
gt:setTimeOfDay(7.01); state("tod 7.01")
gt:setTimeOfDay(7.0); state("tod 7.0")
ctx.emit({tag = "done"})
