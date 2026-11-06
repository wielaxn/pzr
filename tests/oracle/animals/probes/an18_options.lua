-- an18: the speed options of the animal sandbox page: age, milk, wool, pregnancy time, egg hatch, and the stats option's effect on the health loss. Values 1 to 6 each.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local so = getSandboxOptions()
local function setopt(name, v) local o = so:getOptionByName(name) o:setValue(v) pcall(function() so:applySettings() end) return o:getValue() end
local function try(label, fn) local ok, v = pcall(fn) if not ok then ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) end return ok and v or nil end
local kinds = {"cowcalf", "cow", "ewe", "doe", "ratfemale", "hen", "turkeyhen", "mousefemale", "sow"}
local an = {}
for i, k in ipairs(kinds) do an[k] = A.add(cell, k, bx + 2 + i * 2, by + 80) end
local cows = {A.add(cell, "cow", bx + 30, by + 80), A.add(cell, "cow", bx + 32, by + 80)}
local ewes = {A.add(cell, "ewe", bx + 34, by + 80), A.add(cell, "ewe", bx + 36, by + 80)}
ctx.tick(5)
for _, a in ipairs(cows) do a:getData():setCanHaveMilk(true) end
for i, a in ipairs(cows) do local t = A.derived(a) t.tag = 'derived' t.kind2 = 'cow' t.idx = i ctx.emit(t) end
for i, a in ipairs(ewes) do local t = A.derived(a) t.tag = 'derived' t.kind2 = 'ewe' t.idx = 10 + i ctx.emit(t) end
for _, k in ipairs(kinds) do local t = A.derived(an[k]) t.tag = 'derived' t.kind2 = k t.idx = 100 ctx.emit(t) end
local function rd(a) local d = a:getData() local r = A.read(a) r.period = d:getPregnantPeriod() r.next = d:getTimeBeforeNextPregnancy() r.fert = a:getFertilizedTimeMax() r.eggs = a:getEggsPerDay() r.milkInc = d:getMilkInc() r.woolInc = d:getWoolInc() r.maxMilk = d:getMaxMilkActual() r.maxWool = d:getMaxWool() r.minBaby = a:getMinAgeForBaby() r.ger = d:getMaxAgeGeriatric() return r end
for _, optname in ipairs({"AnimalAgeModifier", "AnimalMilkIncModifier", "AnimalWoolIncModifier", "AnimalPregnancyTime", "AnimalEggHatch", "AnimalStatsModifier"}) do
  for v = 1, 6 do
    setopt(optname, v)
    -- put every animal in the same start state
    local before = {}
    for _, k in ipairs(kinds) do local a = an[k] a:getStats():set(CharacterStat.HUNGER, 0) a:getStats():set(CharacterStat.THIRST, 0) a:setHealth(1) end
    for _, a in ipairs(cows) do a:getData():setMilkQuantity(0) end
    local snapB = {}
    for _, k in ipairs(kinds) do snapB[k] = rd(an[k]) end
    local cb, wb = {}, {}
    for i, a in ipairs(cows) do cb[i] = rd(a) end
    for i, a in ipairs(ewes) do wb[i] = rd(a) end
    -- one full day of own hours: 24 hour steps
    for h = 1, 24 do A.hours(ctx, 1, 1) end
    local snapA = {}
    for _, k in ipairs(kinds) do snapA[k] = rd(an[k]) end
    local ca, wa = {}, {}
    for i, a in ipairs(cows) do ca[i] = rd(a) end
    for i, a in ipairs(ewes) do wa[i] = rd(a) end
    ctx.emit({tag = "opt", option = optname, value = v, before = snapB, after = snapA, cowsB = cb, cowsA = ca, ewesB = wb, ewesA = wa})
  end
  setopt(optname, 4)
end
ctx.emit({tag = "done"})
