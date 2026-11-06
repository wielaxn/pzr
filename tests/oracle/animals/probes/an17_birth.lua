-- an17: pregnancy to birth. Adult females (age raised above the first-litter age), fertilised by a male of their kind, pregnancy time put two days before the period, four days stepped.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local function try(label, fn) local ok, v = pcall(fn) if not ok then ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) end return ok and v or nil end
local pairsDef = {
  {f = "cow", m = "bull", n = 4}, {f = "ewe", m = "ram", n = 4}, {f = "sow", m = "boar", n = 12}, {f = "rabdoe", m = "rabbuck", n = 12},
  {f = "ratfemale", m = "rat", n = 12}, {f = "mousefemale", m = "mouse", n = 12}, {f = "raccoonsow", m = "raccoonboar", n = 6}, {f = "doe", m = "buck", n = 6},
}
local list, n = {}, 0
for _, pd in ipairs(pairsDef) do
  for i = 1, pd.n do
    n = n + 1
    local x, y = bx + 1 + (n % 16) * 2, by + 60 + math.floor(n / 16) * 3
    local fe = A.add(cell, pd.f, x, y)
    local ma = A.add(cell, pd.m, x + 1, y)
    list[#list + 1] = {fk = pd.f, mk = pd.m, f = fe, m = ma, fid = fe:getAnimalID(), mid = ma:getAnimalID()}
  end
end
ctx.tick(5)
local known = {}
local an = cell:getAnimals()
for i = 0, an:size() - 1 do known[an:get(i):getAnimalID()] = true end
for i, e in ipairs(list) do
  local d = e.f:getData()
  local minAge = e.f:getMinAgeForBaby()
  local age = minAge + 2
  d:setAge(age) e.f:setHoursSurvived(age * 24)
  local ma = e.m:getData()
  ma:setAge(age) e.m:setHoursSurvived(age * 24)
  e.minAge = minAge
  e.period = d:getPregnantPeriod()
  e.mother = {age = age, ger = d:getMaxAgeGeriatric()}
end
for i, e in ipairs(list) do
  local d = e.f:getData()
  try("fert", function() e.f:fertilize(e.m, true) end)
  e.r1 = {preg = d:isPregnant(), ptime = d:getPregnancyTime(), canPreg = d:canBePregnant(), period = e.period}
  d:setPregnancyTime(math.max(e.period - 2, 0))
  e.mg = A.derived(e.m)
  e.fg = A.derived(e.f)
  ctx.emit({tag = "preg1", idx = i, kind = e.fk, fid = e.fid, mid = e.mid, r1 = e.r1, mother = e.mother, genes_f = e.fg.genes, genes_m = e.mg.genes, litterMin = e.fg.clutchMin, litterMax = e.fg.clutchMax, babyNbr = tostring(try("babytype", function() return e.f:getBabyType() end))})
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
      local mid, fid = -2, -2
      pcall(function() mid = x:getMother() and x:getMother():getAnimalID() or -1 end)
      local derived = A.derived(x)
      out[#out + 1] = {id = id, type = x:getAnimalType(), female = d:isFemale(), age = d:getAge(), mother = mid, weight = d:getWeight(), size = d:getSize(), breed = d:getBreed():getName(), genes = derived.genes}
    end
  end
  return out
end
local function pstate() local t = {} for i, e in ipairs(list) do local d = e.f:getData() t[i] = {preg = d:isPregnant(), ptime = d:getPregnancyTime(), nextPreg = d:getTimeBeforeNextPregnancy(), lastPreg = d:getLastPregnancyPeriod(), milk = d:canHaveMilk()} end return t end
ctx.emit({tag = "pst", label = 0, rows = pstate()})
for h = 1, 96 do
  A.hours(ctx, 1, 1)
  local b = babies()
  if #b > 0 then ctx.emit({tag = "born", label = h, babies = b}) end
  if h % 12 == 0 then ctx.emit({tag = "pst", label = h, rows = pstate()}) end
end
ctx.emit({tag = "done"})
