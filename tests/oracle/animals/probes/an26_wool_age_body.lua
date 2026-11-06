-- an26: wool against age (sheep around their first-litter age, fast wool option), and where a killed animal's body is.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local so = getSandboxOptions()
local function setopt(name, v) local o = so:getOptionByName(name) o:setValue(v) pcall(function() so:applySettings() end) end
setopt("AnimalWoolIncModifier", 1)
local ages = {100, 180, 200, 220, 230, 235, 240, 260, 300, 400}
local list = {}
for i, age in ipairs(ages) do
  for rep = 1, 2 do
    local a = A.add(cell, rep == 1 and "ewe" or "ram", bx + 2 * i, by + 140 + rep * 2)
    list[#list + 1] = {a = a, age = age}
  end
end
ctx.tick(5)
for _, e in ipairs(list) do
  e.a:getData():setAge(e.age) e.a:setHoursSurvived(e.age * 24)
  e.minBaby = e.a:getMinAgeForBaby()
  e.grow = e.a:getData():getWoolQuantity()
end
for h = 1, 24 do
  for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0) e.a:getStats():set(CharacterStat.THIRST, 0) end
  A.hours(ctx, 1, 1)
end
local rows = {}
for i, e in ipairs(list) do
  local d = e.a:getData()
  rows[i] = {age0 = e.age, age1 = d:getAge(), kind = e.a:getAnimalType(), wool = d:getWoolQuantity() - e.grow, inc = d:getWoolInc(), max = d:getMaxWool(), minBaby = e.minBaby, hunger = e.a:getHunger()}
end
ctx.emit({tag = "woolage", rows = rows})
setopt("AnimalWoolIncModifier", 4)
-- body search
local v = A.add(cell, "hen", bx + 4, by + 150)
local v2 = A.add(cell, "cow", bx + 8, by + 150)
ctx.tick(5)
local pos = {{math.floor(v:getX()), math.floor(v:getY())}, {math.floor(v2:getX()), math.floor(v2:getY())}}
v:setHealth(0) v2:setHealth(0)
local function scan(label)
  local found = {}
  for _, ps in ipairs(pos) do
    for dx = -4, 4 do for dy = -4, 4 do
      local sq = cell:getGridSquare(ps[1] + dx, ps[2] + dy, 0)
      if sq then
        local l = sq:getStaticMovingObjects()
        for i = 0, l:size() - 1 do found[#found + 1] = {x = ps[1] + dx, y = ps[2] + dy, o = tostring(l:get(i)):sub(1, 60)} end
        local l2 = sq:getMovingObjects()
        for i = 0, l2:size() - 1 do found[#found + 1] = {x = ps[1] + dx, y = ps[2] + dy, mo = tostring(l2:get(i)):sub(1, 60)} end
        local db = nil
        pcall(function() db = sq:getDeadBody() end)
        if db then found[#found + 1] = {x = ps[1] + dx, y = ps[2] + dy, dead = tostring(db):sub(1, 60)} end
      end
    end end
  end
  ctx.emit({tag = "scan", label = label, n = #found, found = found})
end
scan("after kill")
ctx.tick(30); scan("+30 ticks")
A.hours(ctx, 1, 2); scan("+1h")
A.hours(ctx, 1, 2); scan("+2h")
for h = 1, 10 do A.hours(ctx, 1, 2) end
scan("+12h")
ctx.emit({tag = "done"})
