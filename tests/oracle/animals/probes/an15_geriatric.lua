-- an15: health lost in one hour by age relative to the geriatric age; and the stretched ages (stage, life, first litter) read from the object.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local kinds = {"hen", "cow", "sow", "ewe", "rat", "rabdoe", "turkeyhen", "doe"}
local fracs = {0.3, 0.6, 0.8, 0.9, 0.95, 0.97, 0.98, 0.99, 1.0, 1.02, 1.1}
local list, n = {}, 0
for _, k in ipairs(kinds) do
  for _, f in ipairs(fracs) do
    n = n + 1
    local a = A.add(cell, k, bx + 1 + (n % 16) * 2, by + 30 + math.floor(n / 16) * 2)
    list[#list + 1] = {k = k, f = f, a = a, id = a:getAnimalID()}
  end
end
ctx.tick(5)
for _, e in ipairs(list) do
  local d = e.a:getData()
  e.ger = d:getMaxAgeGeriatric()
  local age = math.floor(e.ger * e.f)
  d:setAge(age)
  e.a:setHoursSurvived(age * 24)
  e.a:setHealth(1.0)
  e.before = A.read(e.a)
  e.before.gerPct = d:getGeriatricPercentage()
  e.before.isGeriatric = tostring(pcall(function() return e.a:isGeriatric() end) and e.a:isGeriatric())
end
local function find(id)
  local an = cell:getAnimals()
  for i = 0, an:size() - 1 do local x = an:get(i) if x:getAnimalID() == id then return x end end
  return nil
end
A.hours(ctx, 1, 1)
local t = {tag = "ger", rows = {}}
for i, e in ipairs(list) do
  local x = find(e.id)
  local r = x and A.read(x) or {gone = true}
  r.k = e.k; r.f = e.f; r.ger = e.ger; r.before = e.before
  t.rows[i] = r
end
ctx.emit(t)
ctx.emit({tag = "done"})
