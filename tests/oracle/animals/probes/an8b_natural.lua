-- an8b: events and the animals' hour step when the clock passes an hour and midnight by itself (not set).
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local cnt = {ten = 0, hour = 0, day = 0}
Events.EveryTenMinutes.Add(function() cnt.ten = cnt.ten + 1 end)
Events.EveryHours.Add(function() cnt.hour = cnt.hour + 1 end)
Events.EveryDays.Add(function() cnt.day = cnt.day + 1 end)
local a = A.add(cell, "cow", bx + 3, by + 3)
ctx.tick(3)
local function run(label, from, ticks)
  gt:setTimeOfDay(from)
  ctx.tick(2)
  local c0 = {ten = cnt.ten, hour = cnt.hour, day = cnt.day}
  local r0 = A.read(a)
  local d0, m0 = gt:getDay(), gt:getMonth()
  local t0 = gt:getTimeOfDay()
  local events = {}
  for i = 1, ticks do
    ctx.tick(1)
    local t = gt:getTimeOfDay()
    local ev = {}
    if cnt.ten ~= c0.ten then ev.ten = cnt.ten - c0.ten end
    if cnt.hour ~= c0.hour then ev.hour = cnt.hour - c0.hour end
    if cnt.day ~= c0.day then ev.day = cnt.day - c0.day end
    local rr = A.read(a)
    if (ev.ten or ev.hour or ev.day or rr.hours ~= r0.hours or rr.age ~= r0.age) and #events < 40 then
      events[#events + 1] = {i = i, t = t, ten = cnt.ten - c0.ten, hour = cnt.hour - c0.hour, day = cnt.day - c0.day, hours = rr.hours - r0.hours, age = rr.age - r0.age, hunger = rr.hunger - r0.hunger, dom = gt:getDay(), mo = gt:getMonth()}
      c0 = {ten = cnt.ten, hour = cnt.hour, day = cnt.day}; r0 = rr
    end
  end
  ctx.emit({tag = "nat", label = label, from = t0, day0 = d0, month0 = m0, events = events})
end
run("across 11:00", 10.9, 330)
run("across midnight", 23.88, 330)
ctx.emit({tag = "done"})
