-- an6c: when a young animal changes stage, against the growth days read from its genes. Age set to growth days minus 3, then 5 days hour by hour.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local young = {"chick", "cowcalf", "piglet", "lamb", "turkeypoult", "rabkitten", "fawn", "raccoonkit", "ratbaby", "mousepups"}
local list, n = {}, 0
for _, k in ipairs(young) do
  for rep = 1, 3 do
    n = n + 1
    local a = A.add(cell, k, bx + 1 + (n % 12) * 2, by + 40 + math.floor(n / 12) * 2)
    list[#list + 1] = {k = k, a = a, id = a:getAnimalID()}
  end
end
ctx.tick(5)
local function find(id)
  local an = cell:getAnimals()
  for i = 0, an:size() - 1 do local x = an:get(i) if x:getAnimalID() == id then return x end end
  return nil
end
for i, e in ipairs(list) do
  local d = e.a:getData()
  e.der = A.derived(e.a)
  e.der.tag = "derived" e.der.idx = i e.der.kind2 = e.k
  ctx.emit(e.der)
end
-- the growth days are not readable directly: use the whole-day step that weight shows. Start 3 days before the stage age of the definition (stage age plus a quarter of it at most).
for i, e in ipairs(list) do
  local start = 1
  local d = e.a:getData()
  e.start = start
end
local dayStart = {chick = 126, cowcalf = 180, piglet = 140, lamb = 180, turkeypoult = 126, rabkitten = 120, fawn = 60, raccoonkit = 60, ratbaby = 60, mousepups = 60}
for i, e in ipairs(list) do
  local g = e.der.genes.agetogrow
  local used = g[1].used and g[1].v or g[2].v
  local atg = dayStart[e.k]
  local G = atg + math.floor(atg * (1 - used) / 4)
  e.G = G
  local age = G - 3
  e.a:getData():setAge(age)
  e.a:setHoursSurvived(age * 24)
end
local function snap(label)
  local t = {tag = "st", label = label, rows = {}}
  for i, e in ipairs(list) do
    local x = find(e.id)
    if x then
      local r = A.read(x)
      r.same = (x == e.a); r.female = x:getData():isFemale(); r.kind = e.k; r.G = e.G; r.found = true
      t.rows[i] = r
    else
      t.rows[i] = {found = false, kind = e.k, G = e.G}
    end
  end
  ctx.emit(t)
end
snap(0)
for h = 1, 120 do
  A.hours(ctx, 1, 1)
  if h % 4 == 0 then snap(h) end
end
ctx.emit({tag = "done"})
