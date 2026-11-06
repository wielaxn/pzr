-- wa2: animals, second pass. A1 the lost hour step with sleep state and start hour; A2 weight floor under starvation; A3 milk cap (age, milking, option separately);
-- A4 trough, hutch and compost objects of the loaded world; A5 body of a dead animal; A6 eggs in a world hutch over 30 days.
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local function addan(kind, x, y, breed) return A.add(cell, kind, x, y, breed) end
local function findan(id)
  local an = cell:getAnimals()
  for i = 0, an:size() - 1 do local x = an:get(i); if x:getAnimalID() == id then return x end end
  return nil
end
local function clearan(list)
  for _, e in ipairs(list) do local a = e.a or e; pcall(function() a:setHealth(0) end) end
  ctx.tick(3)
end
local AX, AY = px + 4, py + 40
local function slot(n) return AX + (n % 20) * 2, AY + math.floor(n / 20) * 2 end
local function filt(ms, pat)
  local r = {}
  for m in string.gmatch(ms, "[^,]+") do if string.find(m, pat) then r[#r + 1] = m end end
  return table.concat(r, " ")
end

-- A1: the lost hour step
section("A1_lost_step", function()
  for _, startHour in ipairs({0.5, 6.5, 12.5, 18.5}) do
    gt:setTimeOfDay(startHour); ctx.tick(3)
    local list = {}
    for i, k in ipairs({"hen", "cow", "sow", "ewe", "rabdoe", "ratfemale"}) do
      for rep = 1, 4 do
        local x, y = slot((i - 1) * 4 + rep)
        local a = addan(k, x, y)
        list[#list + 1] = {k = k, a = a, id = a:getAnimalID(), ser = {}}
      end
    end
    ctx.tick(5)
    for _, e in ipairs(list) do e.a:getData():setAge(400); e.a:setHoursSurvived(400 * 24) end
    for h = 1, 100 do
      local t = gt:getTimeOfDay() + 1
      if t >= 24 then t = t - 24; gt:setNightsSurvived(gt:getNightsSurvived()) end
      gt:setTimeOfDay(t)
      ctx.tick(1)
      for _, e in ipairs(list) do
        local x = findan(e.id) or e.a
        e.a = x
        local st = ""
        pcall(function() st = (x:isAsleep() and "S" or "-") .. tostring(x:getCurrentStateName()):sub(1, 6) end)
        e.ser[#e.ser + 1] = string.format("%d/%d/%s", x:getData():getAge(), x:getHoursSurvived(), st)
      end
    end
    for i, e in ipairs(list) do ctx.emit({kind = "a1", start = startHour, k = e.k, i = i, ser = table.concat(e.ser, " ")}) end
    clearan(list)
  end
end)

-- A2: does starvation stop at the minimum weight
section("A2_floor", function()
  local list = {}
  for i, k in ipairs({"hen", "cow", "rabdoe", "ewe"}) do
    local x, y = slot(i)
    local a = addan(k, x, y)
    list[#list + 1] = {k = k, a = a, id = a:getAnimalID(), w = {}}
  end
  ctx.tick(5)
  for _, e in ipairs(list) do
    local d = e.a:getData()
    d:setAge(500); e.a:setHoursSurvived(500 * 24)
    local mn, mx = d:getMinWeight(), d:getMaxWeight()
    d:setWeight(mn + 0.02 * (mx - mn))
    e.min, e.max = mn, mx
  end
  for h = 1, 120 do
    for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0.9); e.a:getStats():set(CharacterStat.THIRST, 0.9); e.a:setHealth(1.0) end
    A.hours(ctx, 1, 1)
    for _, e in ipairs(list) do e.w[#e.w + 1] = string.format("%.5f", e.a:getData():getWeight()) end
  end
  for _, e in ipairs(list) do ctx.emit({kind = "a2", k = e.k, min = e.min, max = e.max, w = table.concat(e.w, " ")}) end
  clearan(list)
end)

-- A3: milk cap, three separate experiments
section("A3_milk", function()
  local ages = {200, 540, 1080, 2000}
  local function snap(e, label)
    local d = e.a:getData()
    e.rows[#e.rows + 1] = string.format("%s:%d:%.4f:%.4f:%.4f", label, d:getAge(), d:getWeight(), d:getMaxMilkActual(), d:getMilkQuantity())
  end
  local function exp(tag, days, setup, perday, option)
    local list = {}
    for i, ag in ipairs(ages) do
      local x, y = slot(i)
      local a = addan("cow", x, y)
      list[#list + 1] = {age = ag, a = a, id = a:getAnimalID(), rows = {}}
    end
    ctx.tick(5)
    for _, e in ipairs(list) do e.a:getData():setCanHaveMilk(true); e.a:getData():setAge(e.age); e.a:setHoursSurvived(e.age * 24) end
    if option then opt("AnimalAgeModifier", option) end
    for _, e in ipairs(list) do snap(e, "0") end
    for day = 1, days do
      for h = 1, 24 do
        for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0); e.a:getStats():set(CharacterStat.THIRST, 0); if perday == "hourly" then e.a:getData():setMilkQuantity(0) end end
        A.hours(ctx, 1, 1)
      end
      for _, e in ipairs(list) do snap(e, tostring(day)); if perday == "daily" then e.a:getData():setMilkQuantity(0) end end
    end
    for _, e in ipairs(list) do ctx.emit({kind = "a3", tag = tag, age = e.age, rows = table.concat(e.rows, " ")}) end
    opt("AnimalAgeModifier", 4)
    clearan(list)
  end
  exp("default_milked_daily", 10, nil, "daily", nil)
  exp("default_milked_hourly", 6, nil, "hourly", nil)
  exp("fast_age_no_milking", 6, nil, "none", 1)
end)

-- A4: objects of the world: troughs, hutches, compost
section("A4_world_objects", function()
  local found = {}
  local R = 56
  for dx = -R, R do for dy = -R, R do
    local sq = cell:getGridSquare(px + dx, py + dy, 0)
    if sq then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local n = ""
        pcall(function() n = tostring(o:getObjectName()) end)
        if n == "FeedingTrough" or n == "IsoHutch" or n == "IsoCompost" then
          found[n] = found[n] or {}
          if #found[n] < 3 then found[n][#found[n] + 1] = {o = o, sq = sq} end
        end
      end
    end
  end end
  for n, list in pairs(found) do
    ctx.emit({kind = "a4_methods", cls = n, n = #list, v = filt(methods(list[1].o), "Feed|Water|Amount|Capacity|Max|Fill|Food|Type|Animal|Egg|Nest|Dirt|Door|Compost|Hour|Age|Rain|Zone|Size")})
    for i, e in ipairs(list) do
      local row = {kind = "a4_obj", cls = n, i = i, x = e.sq:getX(), y = e.sq:getY(), spr = tostring(e.o:getSprite():getName())}
      for _, m in ipairs({"getFeedAmount", "getMaxFeedAmount", "getWaterAmount", "getMaxWater", "getWaterMax", "getFoodAmount", "getCapacity", "getMaxAnimals", "getAnimalInside", "getHutchDirt", "getNestBoxDirt",
          "getCompost", "getCompostValue", "isFull", "getFluidAmount", "getAnimalSize", "getTroughType", "getFoodType", "getType", "getWater", "getFeed", "getMaxFeed", "getRainFactor", "getHutchDef"}) do
        local ok, v = pcall(function() return e.o[m](e.o) end)
        if ok then row[m] = (type(v) == "number" or type(v) == "boolean" or type(v) == "string") and v or tostring(v):sub(1, 40) end
      end
      ctx.emit(row)
    end
  end
end)

-- A5: the body of an animal that died
do
  local a = addan("hen", px + 6, py + 90)
  local c = addan("cow", px + 10, py + 90)
  ctx.tick(5)
  a:getData():setAge(400); a:setHoursSurvived(400 * 24)
  local before = {a:getData():getWeight(), c:getData():getWeight(), a:getMeatRatio(), c:getMeatRatio()}
  ctx.emit({kind = "a5_pre", hen_w = before[1], cow_w = before[2], hen_meat = before[3], cow_meat = before[4], mc = methods(c):sub(1, 0)})
  ctx.emit({kind = "a5_methods", v = filt(methods(c), "Dead|Corpse|Body|Butcher|Kill|Die|Death|Hook|Carcass|Meat|Skin|Bone")})
  local ok1, e1 = pcall(function() local d = IsoDeadBody.new(a, false); return tostring(d) end)
  ctx.emit({kind = "a5_deadbody", ok = ok1, v = tostring(e1)})
  local ok2, e2 = pcall(function() a:setHealth(0) end)
  ctx.tick(3)
  local sq = cell:getGridSquare(px + 6, py + 90, 0)
  local found = {}
  for dx = -3, 3 do for dy = -3, 3 do
    local s = cell:getGridSquare(px + 6 + dx, py + 90 + dy, 0)
    if s then
      local l = s:getStaticMovingObjects()
      for i = 0, l:size() - 1 do found[#found + 1] = (px + 6 + dx) .. "," .. (py + 90 + dy) .. ":" .. tostring(l:get(i)):sub(1, 50) end
      local db = nil
      pcall(function() db = s:getDeadBody() end)
      if db then found[#found + 1] = "dead:" .. tostring(db):sub(1, 50) end
    end
  end end
  ctx.emit({kind = "a5_after_death", n = #found, found = table.concat(found, " | ")})
  local k1, k2 = pcall(function() c:Kill(nil) end)
  ctx.tick(3)
  local found2 = {}
  for dx = -3, 3 do for dy = -3, 3 do
    local s = cell:getGridSquare(px + 10 + dx, py + 90 + dy, 0)
    if s then
      local l = s:getStaticMovingObjects()
      for i = 0, l:size() - 1 do found2[#found2 + 1] = tostring(l:get(i)):sub(1, 50) end
    end
  end end
  ctx.emit({kind = "a5_after_kill", ok = k1, err = k1 and "" or tostring(k2), n = #found2, found = table.concat(found2, " | ")})
  -- the data the butchering reads, as the running game holds it
  local parts = {}
  pcall(function()
    for k, v in pairs(AnimalPartsDefinitions) do parts[#parts + 1] = tostring(k) .. ":" .. type(v) end
  end)
  ctx.emit({kind = "a5_parts_defs", v = table.concat(parts, " "):sub(1, 600)})
  pcall(function()
    local d = AnimalPartsDefinitions.animals or AnimalPartsDefinitions
    local ks = {}
    for k, v in pairs(d) do ks[#ks + 1] = tostring(k) end
    ctx.emit({kind = "a5_parts_keys", v = table.concat(ks, " "):sub(1, 600)})
  end)
end

-- A6: eggs in a hutch of the world over 30 days
section("A6_eggs", function()
  local hutch
  local R = 56
  for dx = -R, R do for dy = -R, R do
    local sq = cell:getGridSquare(px + dx, py + dy, 0)
    if sq and not hutch then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local n = ""
        pcall(function() n = tostring(o:getObjectName()) end)
        if n == "IsoHutch" then hutch = o end
      end
    end
  end end
  if not hutch then ctx.emit({kind = "a6", err = "no hutch"}); return end
  ctx.emit({kind = "a6_methods", v = filt(methods(hutch), "Egg|Nest|Animal|Hatch|Dirt|Door|Fertil|Capacity|Max|Size|Type")})
  local inside0 = hutch:getAnimalInside():size()
  local hens = {}
  for i = 1, 12 do
    local a = addan("hen", px + 6, py + 6)
    a:getData():setAge(400); a:setHoursSurvived(400 * 24)
    pcall(function() a:getData():setPreferredHutchPosition(i) end)
    pcall(function() hutch:addAnimalInside(a) end)
    hens[#hens + 1] = a
  end
  local ck = addan("cockerel", px + 6, py + 6)
  ck:getData():setAge(400); ck:setHoursSurvived(400 * 24)
  pcall(function() ck:getData():setPreferredHutchPosition(13); hutch:addAnimalInside(ck) end)
  local function eggs()
    local t = {}
    for i = 0, 5 do
      local ok, v = pcall(function() return hutch:getNestBox(i):getEggsNb() end)
      if ok then t[#t + 1] = v end
    end
    return table.concat(t, ",")
  end
  ctx.emit({kind = "a6_start", inside0 = inside0, inside = hutch:getAnimalInside():size(), eggs = eggs()})
  for day = 1, 30 do
    for h = 1, 24 do
      for _, a in ipairs(hens) do a:getStats():set(CharacterStat.HUNGER, 0); a:getStats():set(CharacterStat.THIRST, 0) end
      A.hours(ctx, 1, 2)
    end
    ctx.emit({kind = "a6_day", day = day, inside = hutch:getAnimalInside():size(), eggs = eggs(), hutchDirt = hutch:getHutchDirt(), nestDirt = hutch:getNestBoxDirt()})
  end
end)
