-- an28: the health-loss line between 0.75 and 0.8, the speed option's effect on the health loss, and the weight lost while starving (health kept up by the script).
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local so = getSandboxOptions()
local function setopt(name, v) local o = so:getOptionByName(name) o:setValue(v) pcall(function() so:applySettings() end) end
local kinds = {"hen", "cow", "ewe", "sow", "cockerel", "turkeyhen"}
local an = {}
for i, k in ipairs(kinds) do an[k] = A.add(cell, k, bx + 2 * i, by + 170) end
ctx.tick(5)
local function S(a, h, t) a:getStats():set(CharacterStat.HUNGER, h) a:getStats():set(CharacterStat.THIRST, t) end
local function hour(setup)
  local before = {}
  for _, k in ipairs(kinds) do local a = an[k] a:setHealth(1) setup(a) before[k] = A.read(a) end
  A.hours(ctx, 1, 1)
  local rows = {}
  for _, k in ipairs(kinds) do local r = A.read(an[k]) r.before = before[k] rows[k] = r end
  return rows
end
for _, L in ipairs({0.75, 0.76, 0.77, 0.78, 0.79, 0.795, 0.8, 0.81}) do
  ctx.emit({tag = "line", level = L, rows = hour(function(a) S(a, L, 0) end)})
end
for v = 1, 6 do
  setopt("AnimalStatsModifier", v)
  ctx.emit({tag = "statsopt", value = v, rows = hour(function(a) S(a, 0, 0.9) end)})
end
setopt("AnimalStatsModifier", 4)
-- starving weight: both at 0.9 for 48 hours with health reset every hour
for h = 1, 48 do
  for _, k in ipairs(kinds) do S(an[k], 0.9, 0.9) an[k]:setHealth(1) end
  A.hours(ctx, 1, 1)
  local t = {tag = "starve", label = h, rows = {}}
  for _, k in ipairs(kinds) do local r = A.read(an[k]) local d = an[k]:getData() r.minW = d:getMinWeight() r.maxW = d:getMaxWeight() t.rows[k] = r end
  ctx.emit(t)
end
ctx.emit({tag = "done"})
