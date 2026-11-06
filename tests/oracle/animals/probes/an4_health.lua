-- an4: health loss against hunger and thirst level, one clock hour at a time; the stats modifier option; weight loss.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local so = getSandboxOptions()
local function mk(kind, i) return A.add(cell, kind, bx + 2 + (i % 6) * 3, by + 3 + math.floor(i / 6) * 3) end
local kinds = {"hen", "cow", "ewe", "sow", "cockerel", "cowcalf", "chick", "lamb"}
local an = {}
for i, k in ipairs(kinds) do an[k] = mk(k, i) end
ctx.tick(5)
local function S(a, stat, v) a:getStats():set(stat, v) end
-- phase 1: level sweep
local levels = {0.3, 0.5, 0.6, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0}
for _, mode in ipairs({"hunger", "thirst", "both"}) do
  for _, L in ipairs(levels) do
    for _, k in ipairs(kinds) do
      local a = an[k]
      S(a, CharacterStat.HUNGER, (mode ~= "thirst") and L or 0)
      S(a, CharacterStat.THIRST, (mode ~= "hunger") and L or 0)
      a:setHealth(1.0)
    end
    local before = {}
    for _, k in ipairs(kinds) do before[k] = A.read(an[k]) end
    A.hours(ctx, 1, 1)
    local t = {tag = "e2", mode = mode, level = L, rows = {}}
    for _, k in ipairs(kinds) do local r = A.read(an[k]) r.before = before[k] t.rows[k] = r end
    ctx.emit(t)
  end
end
-- phase 2: stats modifier option
for _, k in ipairs(kinds) do local a = an[k] a:setHealth(1.0) S(a, CharacterStat.HUNGER, 0) S(a, CharacterStat.THIRST, 0) end
local function setopt(name, v) local o = so:getOptionByName(name) o:setValue(v) return o:getValue() end
for mod = 1, 6 do
  setopt("AnimalStatsModifier", mod)
  pcall(function() so:applySettings() end)
  for _, k in ipairs(kinds) do local a = an[k] S(a, CharacterStat.HUNGER, 0) S(a, CharacterStat.THIRST, 0) a:setHealth(1.0) end
  local before = {}
  for _, k in ipairs(kinds) do before[k] = A.read(an[k]) end
  A.hours(ctx, 1, 1)
  local t = {tag = "e3", opt = "AnimalStatsModifier", value = mod, rows = {}}
  for _, k in ipairs(kinds) do local r = A.read(an[k]) r.before = before[k] t.rows[k] = r end
  ctx.emit(t)
end
setopt("AnimalStatsModifier", 4)
ctx.emit({tag = "done"})
