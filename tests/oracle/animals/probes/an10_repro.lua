-- an10: pregnancy and birth. Pairs fertilised by script; pregnancy time read, then moved to just before the end and the clock stepped through the birth.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local pairsDef = {
  {f = "cow", m = "bull", n = 3}, {f = "ewe", m = "ram", n = 3}, {f = "sow", m = "boar", n = 6}, {f = "rabdoe", m = "rabbuck", n = 6},
  {f = "ratfemale", m = "rat", n = 6}, {f = "mousefemale", m = "mouse", n = 6}, {f = "raccoonsow", m = "raccoonboar", n = 3}, {f = "doe", m = "buck", n = 3},
}
local list, n = {}, 0
for _, pd in ipairs(pairsDef) do
  for i = 1, pd.n do
    n = n + 1
    local x, y = bx + 1 + (n % 14) * 2, by + 14 + math.floor(n / 14) * 3
    local fe = A.add(cell, pd.f, x, y)
    local ma = A.add(cell, pd.m, x + 1, y)
    list[#list + 1] = {fk = pd.f, mk = pd.m, f = fe, m = ma, fid = fe:getAnimalID()}
  end
end
ctx.tick(5)
local known = {}
local an = cell:getAnimals()
for i = 0, an:size() - 1 do known[an:get(i):getAnimalID()] = true end
for _, e in ipairs(list) do
  local d = e.f:getData()
  e.r0 = {canPreg = d:canBePregnant(), canBaby = d:canHaveBaby(), season = e.f:isInMatingSeason(), period = d:getPregnantPeriod(), nextPreg = d:getTimeBeforeNextPregnancy(), minAgeBaby = e.f:getMinAgeForBaby(), age = d:getAge(), clutch = e.f:getMaxClutchSize()}
  local ok, v = pcall(function() e.f:fertilize(e.m) end)
  e.r1 = {ok = ok, err = (not ok) and tostring(v) or nil, preg = d:isPregnant(), ptime = d:getPregnancyTime(), fert = d:isFertilized()}
  ctx.emit({tag = "preg0", kind = e.fk, r0 = e.r0, r1 = e.r1})
end
local function babies()
  local out = {}
  local an = cell:getAnimals()
  for i = 0, an:size() - 1 do
    local x = an:get(i)
    local id = x:getAnimalID()
    if not known[id] then
      known[id] = true
      local d = x:getData()
      local mid = "ERR"
      pcall(function() mid = x:getMother() and x:getMother():getAnimalID() or -1 end)
      out[#out + 1] = {id = id, type = x:getAnimalType(), female = d:isFemale(), age = d:getAge(), mother = mid, weight = d:getWeight(), size = d:getSize(), breed = d:getBreed():getName()}
    end
  end
  return out
end
-- move each pregnancy to two days before its end (read from the object's own period), keep own hours counter consistent
for _, e in ipairs(list) do
  local d = e.f:getData()
  local period = d:getPregnantPeriod()
  e.period = period
  pcall(function() d:setPregnancyTime(math.max(period - 2, 0)) end)
  ctx.emit({tag = "preg1", kind = e.fk, period = period, ptime = d:getPregnancyTime(), preg = d:isPregnant()})
end
local function pstate() local t = {} for i, e in ipairs(list) do local d = e.f:getData() t[i] = {preg = d:isPregnant(), ptime = d:getPregnancyTime(), baby = tostring(d:canHaveBaby())} end return t end
ctx.emit({tag = "pst", label = 0, rows = pstate()})
for h = 1, 96 do
  A.hours(ctx, 1, 1)
  local b = babies()
  if #b > 0 then ctx.emit({tag = "born", label = h, babies = b}) end
  if h % 12 == 0 then ctx.emit({tag = "pst", label = h, rows = pstate()}) end
end
ctx.emit({tag = "done"})
