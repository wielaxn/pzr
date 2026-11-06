-- wa3: animals, third pass, all inside the loaded area (the old body search looked 90..150 squares away, outside it). B1 bodies; B2 milk cap schedule; B3 troughs and hutches of the world; B4 eggs.
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local function addan(kind, x, y, breed) return A.add(cell, kind, x, y, breed) end
local OUTSQ = sites(3, 40, function(sq) return sq:isOutside() and not sq:isInARoom() and sq:getObjects():size() == 1 and sq:isFree(false) end, 40)
ctx.emit({kind = "b_sites", n = #OUTSQ, bot = px .. "," .. py})

-- B1: bodies
section("B1_bodies", function()
  local function scan(sq, r)
    local found = {}
    for dx = -r, r do for dy = -r, r do
      local s = cell:getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
      if s then
        local l = s:getStaticMovingObjects()
        for i = 0, l:size() - 1 do found[#found + 1] = dx .. "," .. dy .. ":" .. tostring(l:get(i)):sub(1, 70) end
        local db = nil
        pcall(function() db = s:getDeadBody() end)
        if db then found[#found + 1] = dx .. "," .. dy .. ":dead:" .. tostring(db):sub(1, 70) end
        local wi = s:getWorldObjects()
        for i = 0, wi:size() - 1 do found[#found + 1] = dx .. "," .. dy .. ":world:" .. tostring(wi:get(i)):sub(1, 70) end
      end
    end end
    return table.concat(found, " | ")
  end
  local kinds = {"hen", "cow", "ewe", "rabdoe"}
  for i, k in ipairs(kinds) do
    for mode = 1, 3 do
      local sq = OUTSQ[(i - 1) * 3 + mode]
      if sq then
        local a = addan(k, sq:getX() + 0.5, sq:getY() + 0.5)
        ctx.tick(3)
        a:getData():setAge(500); a:setHoursSurvived(500 * 24)
        local w = a:getData():getWeight()
        local sqa = a:getCurrentSquare() or sq
        if mode == 1 then a:setHealth(0)
        elseif mode == 2 then pcall(function() a:Kill(nil) end)
        else pcall(function() IsoDeadBody.new(a, false) end) end
        ctx.tick(3)
        local s1 = scan(sqa, 2)
        for h = 1, 3 do local t = gt:getTimeOfDay() + 1; if t >= 24 then t = t - 24 end; gt:setTimeOfDay(t); ctx.tick(3) end
        local s2 = scan(sqa, 2)
        ctx.emit({kind = "b1", animal = k, mode = ({"health0", "Kill", "IsoDeadBody.new"})[mode], weight = w, now = s1, later = s2, alive = tostring(a:isAlive())})
      end
    end
  end
end)

-- B2: milk cap against what is done with the milk
section("B2_milk", function()
  local schedules = {
    {tag = "never", every = 0}, {tag = "zero_hourly", every = 1, to = 0}, {tag = "zero_6h", every = 6, to = 0}, {tag = "zero_daily", every = 24, to = 0},
    {tag = "half_hourly", every = 1, frac = 0.5}, {tag = "set_to_cap_hourly", every = 1, to = "cap"},
  }
  local list = {}
  for i, sc in ipairs(schedules) do
    local sq = OUTSQ[i]
    local a = addan("cow", sq:getX() + 0.5, sq:getY() + 0.5)
    list[#list + 1] = {sc = sc, a = a, id = a:getAnimalID(), rows = {}}
  end
  ctx.tick(5)
  for _, e in ipairs(list) do
    local d = e.a:getData()
    d:setCanHaveMilk(true); d:setAge(540); e.a:setHoursSurvived(540 * 24)
  end
  for h = 1, 72 do
    for _, e in ipairs(list) do
      e.a:getStats():set(CharacterStat.HUNGER, 0); e.a:getStats():set(CharacterStat.THIRST, 0)
      local d = e.a:getData()
      local sc = e.sc
      if sc.every > 0 and (h - 1) % sc.every == 0 then
        if sc.to == "cap" then d:setMilkQuantity(d:getMaxMilkActual())
        elseif sc.frac then d:setMilkQuantity(d:getMilkQuantity() * sc.frac)
        else d:setMilkQuantity(sc.to) end
      end
    end
    A.hours(ctx, 1, 1)
    for _, e in ipairs(list) do
      local d = e.a:getData()
      e.rows[#e.rows + 1] = string.format("%.4f/%.4f", d:getMaxMilkActual(), d:getMilkQuantity())
    end
  end
  for _, e in ipairs(list) do ctx.emit({kind = "b2", tag = e.sc.tag, min = e.a:getData():getMinMilk(), max = e.a:getData():getMaxMilk(), rows = table.concat(e.rows, " ")}) end
  for _, e in ipairs(list) do pcall(function() e.a:setHealth(0) end) end
  ctx.tick(3)
end)

-- B3: troughs, hutches, compost of the world
section("B3_world_objects", function()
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
          if #found[n] < 4 then found[n][#found[n] + 1] = {o = o, sq = sq} end
        end
      end
    end
  end end
  for n, list in pairs(found) do
    ctx.emit({kind = "b3_methods", cls = n, n = #list, v = filt(methods(list[1].o), "Feed|Water|Amount|Capacity|Max|Fill|Food|Animal|Egg|Nest|Dirt|Door|Compost|Hour|Rain|Zone|Hatch|Fertil")})
  end
  -- one trough: fill it, put hungry animals beside it, run hours, read feed and water
  local tr = found["FeedingTrough"] and found["FeedingTrough"][1]
  if tr then
    local o = tr.o
    local function g(m) local ok, v = pcall(function() return o[m](o) end); return ok and v or "ERR" end
    local row = {kind = "b3_trough", spr = tostring(o:getSprite():getName()), maxfeed = g("getMaxFeed"), maxwater = g("getMaxWater"), feed0 = g("getFeedAmount")}
    for _, m in ipairs({"getFeed", "getWater", "getFeedAmount", "getWaterAmount", "getFluidAmount", "getFluidCapacity", "getEatTypes", "getFoodTypes", "getTroughType", "getAcceptedTypes"}) do row[m] = (function() local v = g(m); return (type(v) == "number" or type(v) == "boolean") and v or tostring(v):sub(1, 60) end)() end
    ctx.emit(row)
  end
  local hs = found["IsoHutch"]
  if hs then
    for i, e in ipairs(hs) do
      local o = e.o
      local n = 0
      pcall(function() for _ in pairs({}) do end end)
      local ins = o:getAnimalInside()
      local kinds = {}
      pcall(function()
        local it = ins:values():iterator()
        while it:hasNext() do local a = it:next(); local t = tostring(a:getAnimalType()); kinds[t] = (kinds[t] or 0) + 1; n = n + 1 end
      end)
      local ks = {}
      for k, v in pairs(kinds) do ks[#ks + 1] = k .. "=" .. v end
      ctx.emit({kind = "b3_hutch", i = i, x = e.sq:getX(), y = e.sq:getY(), count = n, kinds = table.concat(ks, " "), dirt = o:getHutchDirt(), nestdirt = o:getNestBoxDirt()})
    end
  end
end)

-- B4: eggs in the world hutch that holds hens (or the first hutch with hens added), 30 days
section("B4_eggs", function()
  local hutch
  local R = 56
  local best = -1
  for dx = -R, R do for dy = -R, R do
    local sq = cell:getGridSquare(px + dx, py + dy, 0)
    if sq then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        local n = ""
        pcall(function() n = tostring(o:getObjectName()) end)
        if n == "IsoHutch" then
          local c = 0
          pcall(function() local it = o:getAnimalInside():values():iterator(); while it:hasNext() do it:next(); c = c + 1 end end)
          if c > best then best = c; hutch = o end
        end
      end
    end
  end end
  if not hutch then ctx.emit({kind = "b4", err = "no hutch"}); return end
  local function census()
    local hens, cks, other = 0, 0, 0
    pcall(function()
      local it = hutch:getAnimalInside():values():iterator()
      while it:hasNext() do
        local a = it:next(); local t = tostring(a:getAnimalType())
        if t == "hen" then hens = hens + 1 elseif t == "cockerel" then cks = cks + 1 else other = other + 1 end
      end
    end)
    return hens, cks, other
  end
  local function eggs()
    local t = {}
    for i = 0, 5 do
      local ok, v = pcall(function() return hutch:getNestBox(i):getEggsNb() end)
      if ok then t[#t + 1] = v end
    end
    return table.concat(t, ",")
  end
  local h0, c0, o0 = census()
  ctx.emit({kind = "b4_start", hens = h0, cockerels = c0, other = o0, eggs = eggs()})
  local added = 0
  if h0 + c0 + o0 < 12 then
    for i = 1, 12 do
      local sq = OUTSQ[i + 10]
      local a = addan("hen", sq:getX() + 0.5, sq:getY() + 0.5)
      a:getData():setAge(400); a:setHoursSurvived(400 * 24)
      local ok = pcall(function() a:getData():setPreferredHutchPosition(i + 4); hutch:addAnimalInside(a) end)
      if ok then added = added + 1 end
    end
    ctx.emit({kind = "b4_added", added = added, census = table.concat({census()}, ",")})
  end
  for day = 1, 30 do
    for h = 1, 24 do A.hours(ctx, 1, 2) end
    local hn, cn, on = census()
    ctx.emit({kind = "b4_day", day = day, hens = hn, cockerels = cn, other = on, eggs = eggs(), dirt = hutch:getHutchDirt(), nestdirt = hutch:getNestBoxDirt()})
  end
end)
