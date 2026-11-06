-- an21: where a baby's alleles come from. Parents get distinct allele values (mother 0.10 and 0.12, father 0.90 and 0.92 in every gene); babies are read after birth.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local function try(label, fn) local ok, v = pcall(fn) if not ok then ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) end return ok and v or nil end
local list = {}
local variants = {"fertilize", "fertilize+male"}
for vi, variant in ipairs(variants) do
  for i = 1, 8 do
    local x, y = bx + 1 + ((vi - 1) * 8 + i) * 2, by + 100
    local f = A.add(cell, "sow", x, y)
    local m = A.add(cell, "boar", x + 1, y)
    list[#list + 1] = {f = f, m = m, variant = variant, fid = f:getAnimalID(), mid = m:getAnimalID()}
  end
end
ctx.tick(5)
local known = {}
local an = cell:getAnimals()
for i = 0, an:size() - 1 do known[an:get(i):getAnimalID()] = true end
local function setAll(a, v1, v2)
  local gl = a:getFullGenomeList()
  for i = 0, gl:size() - 1 do
    local ge = gl:get(i)
    ge:getAllele1():setCurrentValue(v1)
    ge:getAllele2():setCurrentValue(v2)
  end
end
for _, e in ipairs(list) do
  local age = e.f:getMinAgeForBaby() + 2
  e.f:getData():setAge(age) e.f:setHoursSurvived(age * 24)
  e.m:getData():setAge(age) e.m:setHoursSurvived(age * 24)
  try("setAll f", function() setAll(e.f, 0.10, 0.12) end)
  try("setAll m", function() setAll(e.m, 0.90, 0.92) end)
  try("fert", function() e.f:fertilize(e.m, true) end)
  if e.variant == "fertilize+male" then try("male genome", function() e.f:getData():setMaleGenome(e.m:getFullGenome()) end) end
  e.f:getData():setPregnancyTime(e.f:getData():getPregnantPeriod() - 2)
  ctx.emit({tag = "pair", variant = e.variant, fid = e.fid, mid = e.mid, preg = e.f:getData():isPregnant()})
end
local seen = 0
for h = 1, 72 do
  A.hours(ctx, 1, 1)
  local an = cell:getAnimals()
  local out = {}
  for i = 0, an:size() - 1 do
    local x = an:get(i)
    local id = x:getAnimalID()
    if not known[id] then
      known[id] = true
      local mid = -1
      pcall(function() mid = x:getMother():getAnimalID() end)
      local g = A.derived(x).genes
      local flat = {}
      for name, al in pairs(g) do flat[name] = {al[1].v, al[2].v, al[1].used, al[2].used, al[1].dom, al[2].dom, al[1].dis, al[2].dis} end
      out[#out + 1] = {id = id, mother = mid, female = x:getData():isFemale(), genes = flat}
    end
  end
  if #out > 0 then ctx.emit({tag = "born", label = h, babies = out}) end
end
ctx.emit({tag = "done"})
