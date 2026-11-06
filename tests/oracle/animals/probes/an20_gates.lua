-- an20: what gates wool and milk (hunger and thirst level), and the age option values 5 and 6 over several days.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local so = getSandboxOptions()
local function setopt(name, v) local o = so:getOptionByName(name) o:setValue(v) pcall(function() so:applySettings() end) return o:getValue() end
local levels = {0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.8}
local list = {}
for i, L in ipairs(levels) do
  local e = {L = L, ewe = A.add(cell, "ewe", bx + 2 * i, by + 110), cow = A.add(cell, "cow", bx + 2 * i, by + 113)}
  list[#list + 1] = e
end
local age = {A.add(cell, "cowcalf", bx + 40, by + 110), A.add(cell, "cowcalf", bx + 42, by + 110)}
ctx.tick(5)
for _, e in ipairs(list) do e.cow:getData():setCanHaveMilk(true) end
local function S(a, h, t) a:getStats():set(CharacterStat.HUNGER, h) a:getStats():set(CharacterStat.THIRST, t) end
-- phase 1: hunger level, thirst 0
for _, mode in ipairs({"hunger", "thirst"}) do
  for _, e in ipairs(list) do
    S(e.ewe, mode == "hunger" and e.L or 0, mode == "thirst" and e.L or 0)
    S(e.cow, mode == "hunger" and e.L or 0, mode == "thirst" and e.L or 0)
    e.ewe:getData():setWoolQuantity(0) e.cow:getData():setMilkQuantity(0)
    e.w0 = e.ewe:getData():getWoolQuantity() e.m0 = e.cow:getData():getMilkQuantity()
  end
  for h = 1, 6 do
    A.hours(ctx, 1, 1)
    for _, e in ipairs(list) do S(e.ewe, mode == "hunger" and e.L or 0, mode == "thirst" and e.L or 0) S(e.cow, mode == "hunger" and e.L or 0, mode == "thirst" and e.L or 0) end
  end
  local rows = {}
  for i, e in ipairs(list) do
    rows[i] = {L = e.L, wool = e.ewe:getData():getWoolQuantity() - e.w0, milk = e.cow:getData():getMilkQuantity() - e.m0, woolInc = e.ewe:getData():getWoolInc(), milkInc = e.cow:getData():getMilkInc()}
  end
  ctx.emit({tag = "gate", mode = mode, rows = rows})
end
-- phase 2: the age option 5 and 6 over 5 days
for _, v in ipairs({5, 6, 4}) do
  setopt("AnimalAgeModifier", v)
  local r0 = {A.read(age[1]), A.read(age[2])}
  for h = 1, 120 do A.hours(ctx, 1, 1) end
  local r1 = {A.read(age[1]), A.read(age[2])}
  ctx.emit({tag = "agemod", value = v, age0 = {r0[1].age, r0[2].age}, age1 = {r1[1].age, r1[2].age}, w0 = {r0[1].weight, r0[2].weight}, w1 = {r1[1].weight, r1[2].weight}, hours = {r0[1].hours, r1[1].hours}})
end
setopt("AnimalAgeModifier", 4)
ctx.emit({tag = "done"})
