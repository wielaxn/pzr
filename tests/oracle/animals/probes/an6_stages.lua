-- an6: stage changes and old age. Young animals set to two days before their stage age, then six days hour by hour; adults near their geriatric age.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local young = {chick = 126, cowcalf = 180, piglet = 140, lamb = 180, turkeypoult = 126, rabkitten = 120, fawn = 60, raccoonkit = 60, ratbaby = 60, mousepups = 60}
local old = {"hen", "cow", "sow", "ewe", "turkeyhen", "rabdoe", "doe", "rat"}
local list, n = {}, 0
for k, atg in pairs(young) do
  for rep = 1, 3 do
    n = n + 1
    local a = A.add(cell, k, bx + 1 + (n % 12) * 2, by + 3 + math.floor(n / 12) * 2)
    list[#list + 1] = {k = k, a = a, id = a:getAnimalID(), mode = "young"}
    a:getData():setAge(atg - 2)
    a:setHoursSurvived((atg - 2) * 24)
  end
end
for _, k in ipairs(old) do
  for rep = 1, 2 do
    n = n + 1
    local a = A.add(cell, k, bx + 1 + (n % 12) * 2, by + 3 + math.floor(n / 12) * 2)
    list[#list + 1] = {k = k, a = a, id = a:getAnimalID(), mode = "old"}
  end
end
ctx.tick(5)
for _, e in ipairs(list) do
  if e.mode == "old" then
    local d = e.a:getData()
    local ger = d:getMaxAgeGeriatric()
    e.ger = ger
    d:setAge(ger - 2)
    e.a:setHoursSurvived((ger - 2) * 24)
  end
end
local function find(id)
  local an = cell:getAnimals()
  for i = 0, an:size() - 1 do local x = an:get(i) if x:getAnimalID() == id then return x end end
  return nil
end
local function snap(label)
  local t = {tag = "st", label = label, rows = {}}
  for i, e in ipairs(list) do
    local x = find(e.id)
    if x then
      local r = A.read(x)
      r.same = (x == e.a)
      r.female = x:getData():isFemale()
      r.ger = x:getData():getGeriatricPercentage()
      r.id = e.id
      r.kind = e.k
      r.maxAgeGer = x:getData():getMaxAgeGeriatric()
      r.found = true
      t.rows[i] = r
    else
      t.rows[i] = {found = false, id = e.id, kind = e.k}
    end
  end
  ctx.emit(t)
end
snap("t0")
for h = 1, 144 do
  A.hours(ctx, 1, 1)
  if h % 6 == 0 or h < 60 then snap(h) end
end
ctx.emit({tag = "done"})
