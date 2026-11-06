-- an25: wool growth over 200 hours at the fast option (fed and unfed ewes, a ram), and the milk cap over 30 days.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local so = getSandboxOptions()
local function setopt(name, v) local o = so:getOptionByName(name) o:setValue(v) pcall(function() so:applySettings() end) end
setopt("AnimalWoolIncModifier", 1)
local ewes = {fed = A.add(cell, "ewe", bx + 3, by + 130), unfed = A.add(cell, "ewe", bx + 5, by + 130), fed2 = A.add(cell, "ewe", bx + 7, by + 130), ram = A.add(cell, "ram", bx + 9, by + 130)}
local cow = A.add(cell, "cow", bx + 11, by + 130)
local cow2 = A.add(cell, "cow", bx + 13, by + 130)
ctx.tick(5)
cow:getData():setCanHaveMilk(true) cow2:getData():setCanHaveMilk(true)
for k, a in pairs(ewes) do local t = A.derived(a) t.tag = "derived" t.kind2 = "sheep_" .. k ctx.emit(t) end
for _, a in ipairs({cow, cow2}) do local t = A.derived(a) t.tag = "derived" t.kind2 = "cow" ctx.emit(t) end
local function S(a) a:getStats():set(CharacterStat.HUNGER, 0) a:getStats():set(CharacterStat.THIRST, 0) end
local function snap(label)
  local t = {tag = "wool", label = label, rows = {}}
  for k, a in pairs(ewes) do
    local d = a:getData()
    t.rows[k] = {wool = d:getWoolQuantity(), hunger = a:getHunger(), age = d:getAge(), hours = a:getHoursSurvived(), woolInc = d:getWoolInc(), maxWool = d:getMaxWool(), ready = a:readyToBeSheared()}
  end
  t.cow = {milk = cow:getData():getMilkQuantity(), cap = cow:getData():getMaxMilkActual(), inc = cow:getData():getMilkInc(), age = cow:getData():getAge()}
  t.cow2 = {milk = cow2:getData():getMilkQuantity(), cap = cow2:getData():getMaxMilkActual(), age = cow2:getData():getAge()}
  ctx.emit(t)
end
snap(0)
for h = 1, 200 do
  S(ewes.fed) S(ewes.fed2) S(ewes.ram) S(cow) S(cow2)
  A.hours(ctx, 1, 1)
  if h <= 30 or h % 10 == 0 then snap(h) end
end
-- the milk cap over 30 days at the default speed
setopt("AnimalWoolIncModifier", 4)
for h = 201, 200 + 30 * 24 do
  S(cow) S(cow2)
  A.hours(ctx, 1, 1)
  if h % 24 == 0 then snap(h) end
end
ctx.emit({tag = "done"})
