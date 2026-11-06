-- wa1: animals. S1 clock.002 (lost day step), S2 starve.001, S3 wool.001, S4 milkcap.001, S5 agemod.001, S6 season.001.
-- run with --data alib.lua=tests/oracle/animals/probes/alib.lua (after wlib.lua in the same session)
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local function addan(kind, x, y, breed) return A.add(cell, kind, x, y, breed) end
local function findan(id)
  local an = cell:getAnimals()
  for i = 0, an:size() - 1 do local x = an:get(i); if x:getAnimalID() == id then return x end end
  return nil
end
local function clearan(list)
  for _, e in ipairs(list) do
    local a = e.a or e
    pcall(function() a:setHealth(0) end)
  end
  ctx.tick(3)
end
local AX, AY = px + 4, py + 40          -- animals are put in a strip south of the bot (the old probes used by+40..by+150)
local function slot(n) return AX + (n % 20) * 2, AY + math.floor(n / 20) * 2 end

-- ---------- S1: 144 hour steps, hourly (age, hours, kind) for young animals around their stage change and for adults
section("S1_clock", function()
  local young = {"chick", "cowcalf", "piglet", "lamb", "turkeypoult", "rabkitten", "fawn", "raccoonkit", "ratbaby", "mousepups"}
  local adults = {"hen", "cow", "sow", "ewe", "turkeyhen", "rabdoe", "doe", "raccoonsow", "ratfemale", "mousefemale"}
  local dayStart = {chick = 126, cowcalf = 180, piglet = 140, lamb = 180, turkeypoult = 126, rabkitten = 120, fawn = 60, raccoonkit = 60, ratbaby = 60, mousepups = 60}
  local list, n = {}, 0
  for _, k in ipairs(young) do for rep = 1, 3 do
    n = n + 1
    local x, y = slot(n)
    local a = addan(k, x, y)
    list[#list + 1] = {k = k, a = a, id = a:getAnimalID(), grp = "young"}
  end end
  for _, k in ipairs(adults) do for rep = 1, 3 do
    n = n + 1
    local x, y = slot(n)
    local a = addan(k, x, y)
    list[#list + 1] = {k = k, a = a, id = a:getAnimalID(), grp = "adult"}
  end end
  ctx.tick(5)
  for i, e in ipairs(list) do
    local d = e.a:getData()
    local age
    if e.grp == "young" then
      local der = A.derived(e.a)
      local g = der.genes.agetogrow
      local used = g[1].used and g[1].v or g[2].v
      local atg = dayStart[e.k]
      e.G = atg + math.floor(atg * (1 - used) / 4)
      age = e.G - 3
    else
      age = 400
    end
    d:setAge(age); e.a:setHoursSurvived(age * 24)
    e.age0 = age; e.series = {}
  end
  for h = 1, 144 do
    A.hours(ctx, 1, 1)
    for i, e in ipairs(list) do
      local x = findan(e.id)
      if x then
        e.a = x
        e.series[#e.series + 1] = string.format("%d/%d/%s", x:getData():getAge(), x:getHoursSurvived(), x:getAnimalType())
      else
        e.series[#e.series + 1] = "gone"
      end
    end
  end
  for i, e in ipairs(list) do ctx.emit({kind = "s1", i = i, k = e.k, grp = e.grp, G = e.G or -1, age0 = e.age0, series = table.concat(e.series, " ")}) end
  clearan(list)
end)

-- ---------- S2: the weight of starving and refed animals, hour by hour
section("S2_starve", function()
  local kinds = {"hen", "cow", "sow", "ewe", "rabdoe"}
  local levels = {0.8, 0.9, 1.0}
  local list, n = {}, 0
  for _, k in ipairs(kinds) do for _, lv in ipairs(levels) do
    n = n + 1
    local x, y = slot(n)
    local a = addan(k, x, y)
    list[#list + 1] = {k = k, lv = lv, a = a, id = a:getAnimalID(), w = {}}
  end end
  ctx.tick(5)
  for i, e in ipairs(list) do
    local d = e.a:getData()
    d:setAge(500); e.a:setHoursSurvived(500 * 24)
    local mid = 0.5 * (d:getMinWeight() + d:getMaxWeight())
    d:setWeight(mid)
    e.min, e.max, e.mid = d:getMinWeight(), d:getMaxWeight(), mid
  end
  local function setneeds(e, v)
    e.a:getStats():set(CharacterStat.HUNGER, v); e.a:getStats():set(CharacterStat.THIRST, v)
    e.a:setHealth(1.0)
  end
  for h = 1, 240 do
    for _, e in ipairs(list) do setneeds(e, e.lv) end
    A.hours(ctx, 1, 1)
    for _, e in ipairs(list) do
      local x = findan(e.id) or e.a
      e.a = x
      e.w[#e.w + 1] = string.format("%.5f", x:getData():getWeight())
    end
  end
  for _, e in ipairs(list) do ctx.emit({kind = "s2", phase = "starve", k = e.k, lv = e.lv, min = e.min, max = e.max, mid = e.mid, w = table.concat(e.w, " ")}); e.w = {} end
  for h = 1, 240 do
    for _, e in ipairs(list) do setneeds(e, 0) end
    A.hours(ctx, 1, 1)
    for _, e in ipairs(list) do
      e.w[#e.w + 1] = string.format("%.5f", e.a:getData():getWeight())
    end
  end
  for _, e in ipairs(list) do ctx.emit({kind = "s2", phase = "refed", k = e.k, lv = e.lv, min = e.min, max = e.max, mid = e.mid, w = table.concat(e.w, " ")}) end
  clearan(list)
end)

-- ---------- S3: wool against hunger, thirst, the share of the maximum
section("S3_wool", function()
  opt("AnimalWoolIncModifier", 1)
  local cases = {
    {h = 0, t = 0}, {h = 0.5, t = 0}, {h = 0.7, t = 0}, {h = 0.79, t = 0}, {h = 0.8, t = 0}, {h = 0.85, t = 0}, {h = 0.9, t = 0}, {h = 1.0, t = 0},
    {h = 0, t = 0.9}, {h = 0, t = 1.0}, {h = 0.9, t = 0.9},
    {h = 0, t = 0, share = 0.5}, {h = 0, t = 0, share = 0.9}, {h = 0, t = 0, share = 0.99}, {h = 0, t = 0, share = 1.0},
  }
  local list = {}
  for i, c in ipairs(cases) do
    local x, y = slot(i)
    local a = addan("ewe", x, y)
    list[#list + 1] = {c = c, a = a, id = a:getAnimalID(), w = {}}
  end
  ctx.tick(5)
  for _, e in ipairs(list) do
    local d = e.a:getData()
    d:setAge(260); e.a:setHoursSurvived(260 * 24)
    d:setWoolQuantity(e.c.share and (e.c.share * d:getMaxWool()) or 0)
    e.max, e.inc = d:getMaxWool(), d:getWoolInc()
  end
  for h = 1, 60 do
    for _, e in ipairs(list) do
      e.a:getStats():set(CharacterStat.HUNGER, e.c.h); e.a:getStats():set(CharacterStat.THIRST, e.c.t); e.a:setHealth(1.0)
    end
    A.hours(ctx, 1, 1)
    for _, e in ipairs(list) do e.w[#e.w + 1] = string.format("%.5f", e.a:getData():getWoolQuantity()) end
  end
  for _, e in ipairs(list) do ctx.emit({kind = "s3", h = e.c.h, t = e.c.t, share = e.c.share or -1, max = e.max, inc = e.inc, w = table.concat(e.w, " ")}) end
  opt("AnimalWoolIncModifier", 4)
  clearan(list)
end)

-- ---------- S4: the actual maximum of milk against age, weight, births, taking milk out
section("S4_milk", function()
  local ages = {100, 200, 360, 540, 720, 1080, 1440, 2000}
  local list = {}
  for i, ag in ipairs(ages) do
    local x, y = slot(i)
    local a = addan("cow", x, y)
    list[#list + 1] = {age = ag, a = a, id = a:getAnimalID(), rows = {}}
  end
  ctx.tick(5)
  for _, e in ipairs(list) do
    local d = e.a:getData()
    d:setCanHaveMilk(true)
    d:setAge(e.age); e.a:setHoursSurvived(e.age * 24)
  end
  local function snap(e, label)
    local d = e.a:getData()
    e.rows[#e.rows + 1] = string.format("%s:%d:%.4f:%.4f:%.4f:%.4f", label, d:getAge(), d:getWeight(), d:getMaxMilkActual(), d:getMinMilk(), d:getMilkQuantity())
  end
  for _, e in ipairs(list) do snap(e, "0") end
  for day = 1, 12 do
    for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0); e.a:getStats():set(CharacterStat.THIRST, 0) end
    for h = 1, 24 do A.hours(ctx, 1, 1) end
    for _, e in ipairs(list) do snap(e, tostring(day)) end
  end
  for _, e in ipairs(list) do ctx.emit({kind = "s4", age = e.age, maxmilk = e.a:getData():getMaxMilk(), rows = table.concat(e.rows, " ")}) end
  -- milk taken out each day, and the age option at 1 (90 days a day)
  for _, e in ipairs(list) do e.rows = {} end
  opt("AnimalAgeModifier", 1)
  for _, e in ipairs(list) do e.a:getData():setAge(e.age); e.a:setHoursSurvived(e.age * 24); snap(e, "0") end
  for day = 1, 8 do
    for _, e in ipairs(list) do e.a:getStats():set(CharacterStat.HUNGER, 0); e.a:getStats():set(CharacterStat.THIRST, 0); e.a:getData():setMilkQuantity(0) end
    for h = 1, 24 do A.hours(ctx, 1, 1) end
    for _, e in ipairs(list) do snap(e, tostring(day)) end
  end
  for _, e in ipairs(list) do ctx.emit({kind = "s4b", age = e.age, rows = table.concat(e.rows, " ")}) end
  opt("AnimalAgeModifier", 4)
  clearan(list)
end)

-- ---------- S5: does the age option change the limits of an animal that exists
section("S5_agemod", function()
  local kinds = {"cow", "hen", "sow", "ewe"}
  local list = {}
  for i, k in ipairs(kinds) do
    local x, y = slot(i)
    local a = addan(k, x, y)
    list[#list + 1] = {k = k, a = a}
  end
  ctx.tick(3)
  for opt_v = 1, 6 do
    opt("AnimalAgeModifier", opt_v)
    ctx.tick(2)
    for _, e in ipairs(list) do
      local d = e.a:getData()
      ctx.emit({kind = "s5", opt = opt_v, k = e.k, ger = d:getMaxAgeGeriatric(), minBaby = e.a:getMinAgeForBaby(), period = d:getPregnantPeriod(), nextPreg = d:getTimeBeforeNextPregnancy(), pct = d:getGeriatricPercentage()})
    end
  end
  opt("AnimalAgeModifier", 4)
  clearan(list)
end)

-- ---------- S6: the mating season by month
section("S6_season", function()
  local kinds = {"ewe", "ram", "sow", "boar", "cow", "bull", "hen", "cockerel", "turkeyhen", "gobblers", "rabdoe", "rabbuck", "doe", "buck", "raccoonsow", "raccoonboar", "ratfemale", "rat", "mousefemale", "mouse"}
  local list = {}
  for i, k in ipairs(kinds) do
    local x, y = slot(i)
    local a = addan(k, x, y)
    list[#list + 1] = {k = k, a = a}
  end
  ctx.tick(3)
  for m = 0, 11 do
    for _, day in ipairs({0, 14}) do
      gt:setMonth(m); gt:setDay(day)
      ctx.tick(2)
      local row = {}
      for _, e in ipairs(list) do
        local ok, v = pcall(function() return e.a:isInMatingSeason() end)
        row[#row + 1] = e.k .. "=" .. (ok and tostring(v) or "ERR")
      end
      ctx.emit({kind = "s6", month = m, day = day, row = table.concat(row, " ")})
    end
  end
  opt("AnimalMatingSeason", false)
  ctx.tick(2)
  do
    local row = {}
    for _, e in ipairs(list) do
      local ok, v = pcall(function() return e.a:isInMatingSeason() end)
      row[#row + 1] = e.k .. "=" .. (ok and tostring(v) or "ERR")
    end
    ctx.emit({kind = "s6", month = 6, day = 0, seasonoption = false, row = table.concat(row, " ")})
  end
  opt("AnimalMatingSeason", true)
  clearan(list)
end)
