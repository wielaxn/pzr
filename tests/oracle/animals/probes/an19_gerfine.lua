-- an19: the old-age health loss near the geriatric age, finer steps, and the reading of the geriatric percentage.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local kinds = {"hen", "cow", "rat", "doe"}
local list, n = {}, 0
for _, k in ipairs(kinds) do
  for i = 0, 24 do
    n = n + 1
    local f = 0.94 + i * 0.0025
    local a = A.add(cell, k, bx + 1 + (n % 20) * 2, by + 90 + math.floor(n / 20) * 2)
    list[#list + 1] = {k = k, f = f, a = a, id = a:getAnimalID()}
  end
end
ctx.tick(5)
for _, e in ipairs(list) do
  local d = e.a:getData()
  e.ger = d:getMaxAgeGeriatric()
  local age = math.floor(e.ger * e.f)
  d:setAge(age) e.a:setHoursSurvived(age * 24)
  e.a:setHealth(1.0)
  e.age = age
  e.pct = d:getGeriatricPercentage()
  e.before = A.read(e.a)
end
A.hours(ctx, 1, 1)
local an = cell:getAnimals()
local byid = {}
for i = 0, an:size() - 1 do byid[an:get(i):getAnimalID()] = an:get(i) end
local t = {tag = "gerfine", rows = {}}
for i, e in ipairs(list) do
  local x = byid[e.id]
  local r = x and A.read(x) or {gone = true}
  r.k = e.k r.f = e.f r.ger = e.ger r.age = e.age r.pct = e.pct r.before = e.before
  t.rows[i] = r
end
ctx.emit(t)
ctx.emit({tag = "done"})
