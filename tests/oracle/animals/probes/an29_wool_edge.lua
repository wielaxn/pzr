-- an29: the age at which sheep start to grow wool (181 to 199 set by script; and two ewes aged by the clock across 200), with the fast wool option.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local so = getSandboxOptions()
local function setopt(name, v) local o = so:getOptionByName(name) o:setValue(v) pcall(function() so:applySettings() end) end
setopt("AnimalWoolIncModifier", 1)
local list = {}
for age = 181, 199 do
  list[#list + 1] = {a = A.add(cell, "ewe", bx + (age - 180) * 2, by + 180), set = age}
end
local aged = {A.add(cell, "ewe", bx + 2, by + 184), A.add(cell, "ewe", bx + 4, by + 184)}
local twice = A.add(cell, "ewe", bx + 6, by + 184)
ctx.tick(5)
for _, e in ipairs(list) do e.a:getData():setAge(e.set) e.a:setHoursSurvived(e.set * 24) end
for _, a in ipairs(aged) do a:getData():setAge(195) a:setHoursSurvived(195 * 24) end
twice:getData():setAge(150) twice:getData():setAge(250) twice:setHoursSurvived(250 * 24)
local function w(a) return a:getData():getWoolQuantity() end
for h = 1, 24 do
  for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0) end
  A.hours(ctx, 1, 1)
end
local rows = {}
for i, e in ipairs(list) do rows[i] = {set = e.set, age = e.a:getData():getAge(), wool = w(e.a), inc = e.a:getData():getWoolInc()} end
ctx.emit({tag = "edge", rows = rows, twice = {age = twice:getData():getAge(), wool = w(twice), inc = twice:getData():getWoolInc()}})
for h = 25, 240 do
  A.hours(ctx, 1, 1)
  for _, a in ipairs(aged) do a:getStats():set(CharacterStat.HUNGER, 0) a:getStats():set(CharacterStat.THIRST, 0) end
  if h % 12 == 0 then ctx.emit({tag = "aged", label = h, rows = {{age = aged[1]:getData():getAge(), wool = w(aged[1])}, {age = aged[2]:getData():getAge(), wool = w(aged[2])}}}) end
end
setopt("AnimalWoolIncModifier", 4)
ctx.emit({tag = "done"})
