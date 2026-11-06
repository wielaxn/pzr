-- an9: milk, wool and eggs over clock days. Milk: females that can give milk. Wool: sheep. Eggs: hens and turkey hens in a hutch.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local list, n = {}, 0
local function add(kind, tag)
  n = n + 1
  local a = A.add(cell, kind, bx + 1 + (n % 12) * 2, by + 12 + math.floor(n / 12) * 2)
  local e = {k = kind, a = a, tag = tag}
  list[#list + 1] = e
  return e
end
local milkers = {}
for _, k in ipairs({"cow", "cow", "cow", "ewe", "ewe", "sow", "rabdoe", "ratfemale"}) do milkers[#milkers + 1] = add(k, "milk") end
local woolers = {}
for _, k in ipairs({"ewe", "ewe", "ewe", "ram", "ram"}) do woolers[#woolers + 1] = add(k, "wool") end
ctx.tick(5)
for _, e in ipairs(milkers) do
  try("canHaveMilk " .. e.k, function() e.a:getData():setCanHaveMilk(true) return e.a:getData():canHaveMilk() end)
end
local function rd(e)
  local d = e.a:getData()
  local t = A.read(e.a)
  t.canMilk = d:canHaveMilk()
  t.milkMax = d:getMaxMilkActual()
  t.milkInc = d:getMilkInc()
  t.woolInc = d:getWoolInc()
  t.maxWool = d:getMaxWool()
  t.readyMilk = e.a:readyToBeMilked()
  t.readyShear = e.a:readyToBeSheared()
  t.lastMilkHour = d:getLastTimeMilkedInHour()
  t.k = e.k
  return t
end
local function snap(label)
  local t = {tag = "pr", label = label, rows = {}}
  for i, e in ipairs(list) do t.rows[i] = rd(e) end
  ctx.emit(t)
end
snap(0)
for h = 1, 240 do
  A.hours(ctx, 1, 1)
  if h <= 48 or h % 6 == 0 then snap(h) end
end
-- eggs: a hutch with hens
local def = HutchDefinitions.hutchs["hutchhen"]
local hutch
try("hutch", function()
  local sq = cell:getGridSquare(bx + 6, by + 6, 0)
  hutch = IsoHutch.new(sq, true, def.baseSprite, def, nil)
  return tostring(hutch)
end)
local hens = {}
for i = 1, 6 do try("hen in " .. i, function() local a = A.add(cell, "hen", bx + 6, by + 6) a:getData():setPreferredHutchPosition(i) hutch:addAnimalInside(a) hens[#hens + 1] = a return "ok" end) end
try("cockerel in", function() local a = A.add(cell, "cockerel", bx + 6, by + 6) a:getData():setPreferredHutchPosition(7) hutch:addAnimalInside(a) return "ok" end)
local function eggs()
  local t = {}
  for i = 0, 3 do
    local ok, v = pcall(function() return hutch:getNestBox(i):getEggsNb() end)
    t[#t + 1] = ok and v or "ERR"
  end
  return t
end
ctx.emit({tag = "eggs", label = 0, nest = eggs(), inside = hutch:getAnimalInside():size()})
for h = 1, 240 do
  A.hours(ctx, 1, 1)
  if h % 6 == 0 then
    local per = {}
    for i, a in ipairs(hens) do per[i] = A.read(a) end
    ctx.emit({tag = "eggs", label = h, nest = eggs(), inside = hutch:getAnimalInside():size(), hens = per[1], hutchDirt = hutch:getHutchDirt(), nestDirt = hutch:getNestBoxDirt()})
  end
end
ctx.emit({tag = "done"})
