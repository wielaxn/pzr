-- K2: step the world clock with its own update across midnight and 07:00 and report every change of date, night count, days survived
local ctx = ...
local gt = getGameTime()
local function setm(m) gt:setMultiplier(1.0); gt:setMultiplier(m / gt:getMultiplier()) end
local function snap() return {year = gt:getYear(), month = gt:getMonth(), day = gt:getDay(), hour = gt:getHour(), min = gt:getMinutes(), tod = gt:getTimeOfDay(), nights = gt:getNightsSurvived(), days = gt:getDaysSurvived(), age = gt:getWorldAgeHours()} end
local function same(a, b) return a.year == b.year and a.month == b.month and a.day == b.day and a.nights == b.nights and a.days == b.days end
local function run(label, y, m, d, nights, tod, steps, mult)
  gt:setYear(y); gt:setMonth(m); gt:setDay(d); gt:setNightsSurvived(nights); gt:setTimeOfDay(tod); setm(mult)
  local prev = snap()
  ctx.emit({tag = "start", label = label, s = prev, mult = gt:getMultiplier()})
  for i = 1, steps do
    gt:update(false)
    local now = snap()
    if not same(prev, now) then ctx.emit({tag = "change", label = label, step = i, before = prev, after = now}) end
    prev = now
    if i % 400 == 0 then ctx.tick(1) end
  end
  ctx.emit({tag = "end", label = label, s = snap()})
end
-- one and a half days from 22:00, a plain mid month
run("midmonth", 1993, 6, 14, 5, 22.0, 4000, 100)
-- end of January, end of February in leap and common years, end of December
ctx.emit({tag = "done"})
