-- an7: what makes the daily growth step happen (age, weight, size).
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local exps = {
  {name = "fresh", set = nil, ticks = 1},
  {name = "fresh_t3", set = nil, ticks = 3},
  {name = "setAge10", set = 10, ticks = 1},
  {name = "setAge10_t3", set = 10, ticks = 3},
}
local list = {}
for i, e in ipairs(exps) do
  e.a = A.add(cell, "cowcalf", bx + 2 + i * 3, by + 3)
  e.b = A.add(cell, "cow", bx + 2 + i * 3, by + 6)
end
ctx.tick(5)
for _, e in ipairs(exps) do if e.set then e.a:getData():setAge(e.set) e.b:getData():setAge(e.set + 180) end end
local function snap(label)
  local t = {tag = "ds", label = label, clock = gt:getTimeOfDay(), nights = gt:getNightsSurvived(), day = gt:getDay(), rows = {}}
  for _, e in ipairs(exps) do t.rows[e.name .. ".calf"] = A.read(e.a) t.rows[e.name .. ".cow"] = A.read(e.b) end
  ctx.emit(t)
end
snap(0)
for h = 1, 72 do
  local t = gt:getTimeOfDay() + 1
  if t >= 24 then t = t - 24 end
  gt:setTimeOfDay(t)
  ctx.tick(1)
  if h % 6 == 0 then snap(h) end
end
ctx.emit({tag = "done"})
