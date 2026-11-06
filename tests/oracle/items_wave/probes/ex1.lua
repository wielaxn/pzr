-- ex1: exploration for the items wave (loot with synthetic lists and zones, region reads, clean water flag, eating shape, food custom weight, categories)
local function section(name, fn)
  local ok, err = pcall(fn)
  ctx.emit({kind="section", name=name, ok=ok, err=ok and nil or tostring(err)})
end
section("pcall_yield", function() local a = ctx.ticks(); ctx.tick(2); ctx.emit({kind="yield_ok", dt=ctx.ticks() - a}) end)
-- representative squares
local rooms = {}
for x = px - 40, px + 40 do for y = py - 40, py + 40 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and sq:getRoom() then
    local n = sq:getRoom():getName()
    rooms[n] = rooms[n] or {}
    if #rooms[n] < 40 then rooms[n][#rooms[n] + 1] = sq end
  end
end end
local rn = {}
for n, l in pairs(rooms) do rn[#rn + 1] = n .. ":" .. #l end
table.sort(rn)
ctx.emit({kind="rooms", list=rn})

section("loot_synth", function()
  local sq = rooms.bedroom and rooms.bedroom[1]
  if not sq then error("no bedroom") end
  local D = Distributions[1]
  ctx.emit({kind="dist_types", d=type(D), bed=type(D.bedroom), proc=type(ProceduralDistributions), list=ProceduralDistributions and type(ProceduralDistributions.list)})
  D.bedroom.pzrbox = {procedural=true, procList={
    {name="PzrA", min=0, max=99, weightChance=1},
    {name="PzrB", min=0, max=99, weightChance=2},
    {name="PzrC", min=0, max=99, weightChance=3}}}
  ProceduralDistributions.list.PzrA = {rolls=1, items={"Base.Pen", 1000}}
  ProceduralDistributions.list.PzrB = {rolls=1, items={"Base.Pencil", 1000}}
  ProceduralDistributions.list.PzrC = {rolls=1, items={"Base.Eraser", 1000}}
  local ok, e = pcall(function() ItemPicker.Parse() end)
  ctx.emit({kind="parse", ok=ok, err=tostring(e)})
  local c = ItemContainer.new("pzrbox", sq, nil)
  c:setSourceGrid(sq)
  local rd = sq:getRoom():getRoomDef()
  local tally = {}
  for k = 1, 2000 do
    rd:getProceduralSpawnedContainer():clear()
    c:removeAllItems()
    ItemPicker.fillContainer(c, bot)
    local items = c:getItems()
    local key = ""
    for i = 0, items:size() - 1 do key = key .. items:get(i):getFullType() .. "," end
    tally[key] = (tally[key] or 0) + 1
  end
  ctx.emit({kind="synth_tally", tally=tally})
  local ok2, e2 = pcall(function() return ItemPicker.hasDistributionForContainerInRoom("pzrbox", "bedroom") end)
  ctx.emit({kind="hasdist", ok=ok2, v=tostring(e2)})
  -- an old pair after the re-parse (sanity): bedroom dresser items still come
  local c2 = ItemContainer.new("dresser", sq, nil); c2:setSourceGrid(sq)
  ItemPicker.fillContainer(c2, bot)
  ctx.emit({kind="old_after_parse", n=c2:getItems():size()})
end)

section("zones", function()
  local sq = rooms.bedroom[1]
  local mg = getWorld():getMetaGrid()
  local before = ItemPicker.squareHasZone(sq, "Rich")
  local z = mg:registerZone("PzrRich", "Rich", sq:getX() - 1, sq:getY() - 1, 0, 3, 3)
  local after = ItemPicker.squareHasZone(sq, "Rich")
  local zs = getZones(sq:getX(), sq:getY(), 0)
  local names = {}
  for i = 0, zs:size() - 1 do names[#names + 1] = tostring(zs:get(i).type) .. ":" .. tostring(zs:get(i).name) end
  ctx.emit({kind="zone", before=before, after=after, zones=names, z=tostring(z)})
  mg:removeZone(z)
  ctx.emit({kind="zone_removed", has=ItemPicker.squareHasZone(sq, "Rich")})
end)

section("regions", function()
  local rows = {}
  for x = px - 44, px + 44, 8 do for y = py - 44, py + 44, 8 do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      local zs = getZones(x, y, 0)
      local names = {}
      for i = 0, zs:size() - 1 do names[#names + 1] = tostring(zs:get(i).type) .. ":" .. tostring(zs:get(i).name) end
      rows[#rows + 1] = {x=x, y=y, region=tostring(ItemPicker.getSquareRegion(sq)), bname=tostring(ItemPicker.getSquareBuildingName(sq)), zt=tostring(ItemPicker.getSquareZombiesType(sq)), zones=names, room=sq:getRoom() and sq:getRoom():getName() or "", outside=sq:isOutside()}
    end
  end end
  ctx.emit({kind="regions", rows=rows})
end)

section("cleanwater", function()
  local function read(tag, c)
    local row = {kind="clean", tag=tag, amt=c:getAmount(), cap=c:getCapacity()}
    for _, m in ipairs({"isFilledWithCleanWater", "isWaterSource", "isWaterOnlySource", "isTainted", "isPoisonous", "isFull", "isEmpty", "isPureFluid"}) do
      local ok, v = pcall(function() if m == "isPureFluid" then return c:isPureFluid(Fluid.Get("Water")) end return c[m](c) end)
      row[m] = ok and v or ("err")
    end
    ctx.emit(row)
  end
  for _, t in ipairs({"Base.WaterBottle", "Base.WaterBottleEmpty", "Base.BucketEmpty", "Base.Bucket", "Base.Pot", "Base.PopBottle", "Base.WaterPopBottle", "Base.CanteenWater", "Base.Mugl", "Base.WaterJug"}) do
    local ok, it = pcall(instanceItem, t)
    if ok and it and it:getFluidContainer() then
      local fc = it:getFluidContainer()
      read(t .. ":new", fc)
      if fc:isEmpty() then fc:addFluid(Fluid.Get("Water"), fc:getCapacity()); read(t .. ":filled", fc) end
      pcall(function() fc:unseal() end); read(t .. ":unsealed", fc)
      pcall(function() fc:unsealIfNotFull() end); read(t .. ":unsealIfNotFull", fc)
      pcall(function() fc:removeFluid(fc:getAmount() * 0.5) end); read(t .. ":half", fc)
    else ctx.emit({kind="clean_skip", t=t, ok=ok}) end
  end
  local c = FluidContainer.CreateContainer(); c:setCapacity(10); c:addFluid("Water", 10); read("free_full", c)
  local c = FluidContainer.CreateContainer(); c:setCapacity(10); c:addFluid("Water", 10); pcall(function() c:unseal() end); read("free_full_unsealed", c)
end)

section("eat", function()
  local sqf = freeSquare(true)
  local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
  local STAT = {"HUNGER","THIRST","FATIGUE","BOREDOM","STRESS","ENDURANCE","UNHAPPINESS","SICKNESS","FOOD_SICKNESS","PAIN","MORALE"}
  local function snap(p)
    local s = {}
    for _, n in ipairs(STAT) do local ok, v = pcall(function() return p:getStats():get(CharacterStat[n]) end); if ok then s[n] = v end end
    local nu = p:getNutrition()
    s.cal = nu:getCalories(); s.lip = nu:getLipids(); s.car = nu:getCarbohydrates(); s.pro = nu:getProteins()
    pcall(function() s.unh = p:getBodyDamage():getUnhappynessLevel(); s.bor = p:getBodyDamage():getBoredomLevel() end)
    return s
  end
  for _, spec in ipairs({{"Base.Apple", 1.0}, {"Base.Apple", 0.5}, {"Base.Apple", 0.25}, {"Base.Steak", 1.0}, {"Base.Burger", 0.5}, {"Base.Cereal", 1.0}}) do
    local p = newp()
    p:getStats():set(CharacterStat.HUNGER, 0.8); p:getStats():set(CharacterStat.THIRST, 0.8)
    local f = instanceItem(spec[1])
    p:getInventory():AddItem(f)
    local before = snap(p)
    local fb = {hung=f:getHungChange(), thirst=f:getThirstChange(), w=f:getActualWeight(), cal=f:getCalories()}
    local ok, err = pcall(function() p:Eat(f, spec[2], false) end)
    local after = snap(p)
    local rem = nil
    pcall(function() rem = f:getHungChange() end)
    ctx.emit({kind="eat", item=spec[1], frac=spec[2], ok=ok, err=ok and nil or tostring(err), before=before, after=after, item_before=fb, item_after_hung=rem, inInv=p:getInventory():contains(f), w_after=f:getActualWeight()})
  end
end)

section("foodweight", function()
  local f = instanceItem("Base.Apple")
  local row = {w0=f:getActualWeight(), wt0=f:getWeight(), hung0=f:getHungChange()}
  f:setActualWeight(2.0)
  row.w1 = f:getActualWeight(); row.wt1 = f:getWeight()
  f:setHungChange(f:getHungChange() / 2)
  row.w2 = f:getActualWeight(); row.wt2 = f:getWeight()
  pcall(function() f:setCustomWeight(true) end)
  row.w3 = f:getActualWeight()
  local ok, v = pcall(function() return f:isCustomWeight() end)
  row.custom = ok and v or "n/a"
  ctx.emit({kind="foodweight", row=row})
end)

section("categories", function()
  local all = getScriptManager():getAllItems()
  local cat = {}
  for i = 0, all:size() - 1 do
    local full = all:get(i):getFullName()
    local ok, it = pcall(instanceItem, full)
    if ok and it then
      local cls = (string.gsub(tostring(it:getClass()), "^class zombie%.inventory%.types%.", ""))
      local key = cls .. "|" .. tostring(it:getCategory())
      local e = cat[key]
      if not e then cat[key] = {n=1, ex=full} else e.n = e.n + 1 end
    end
  end
  ctx.emit({kind="categories", cat=cat})
end)

section("cook_direct", function()
  local function fresh(h)
    local f = instanceItem("Base.Steak")
    f:setHeat(h)
    return f
  end
  local rows = {}
  for _, h in ipairs({1.0, 1.3, 1.6, 1.7, 2.0, 2.5, 3.0, 4.0}) do
    local f = fresh(h)
    local row = {heat=h, info={min=f:getMinutesToCook(), burn=f:getMinutesToBurn()}}
    local firstSteps = {}
    local tc, tb
    local ok, err = pcall(function()
      for k = 1, 3200 do
        f:update()
        if k <= 4 then firstSteps[#firstSteps + 1] = f:getCookingTime() end
        if not tc and f:isCooked() then tc = k end
        if not tb and f:isBurnt() then tb = k; break end
      end
    end)
    row.err = ok and nil or tostring(err)
    row.first = firstSteps; row.cooked_at = tc; row.burnt_at = tb; row.final_cook = f:getCookingTime(); row.final_heat = f:getHeat()
    rows[#rows + 1] = row
  end
  ctx.emit({kind="cook_direct", rows=rows})
  -- multiplier dependence at heat 3
  local ms = {}
  for _, fac in ipairs({0.5, 1.0, 2.0}) do
    gt:setMultiplier(fac)
    local f = fresh(3.0)
    for k = 1, 200 do f:update() end
    ms[#ms + 1] = {fac=fac, raw=gt:getMultiplier(), cook=f:getCookingTime()}
  end
  gt:setMultiplier(1.0)
  ctx.emit({kind="cook_mult", rows=ms})
end)

section("battery_direct", function()
  local torch = instanceItem("Base.HandTorch")
  torch:setActivated(true)
  local u0 = torch:getCurrentUsesFloat()
  local ok = pcall(function() for k = 1, 200 do torch:update() end end)
  ctx.emit({kind="torch_direct", ok=ok, u0=u0, u1=torch:getCurrentUsesFloat(), act=torch:isActivated(), delta=torch:getUseDelta()})
  bot:getInventory():AddItem(torch)
  bot:setPrimaryHandItem(torch)
  local u2 = torch:getCurrentUsesFloat()
  ctx.tick(300)
  ctx.emit({kind="torch_held", u2=u2, u3=torch:getCurrentUsesFloat(), act=torch:isActivated()})
  bot:setPrimaryHandItem(nil); bot:getInventory():Remove(torch)
end)

section("rot_removal", function()
  local found = findContainers({counter=true})
  local cont = found.counter and found.counter.cont
  if not cont then error("no counter") end
  so:getOptionByName("DaysForRottenFoodRemoval"):setValue(1)
  local rows = {}
  for _, x in ipairs({0.0, 0.3, 0.5, 0.8, 1.0, 1.2, 1.6}) do
    local f = instanceItem("Base.Apple")
    cont:AddItem(f)
    f:setAge(f:getOffAgeMax() + x)
    local row = {x=x, age=f:getAge(), rottenAge=f:getOffAgeMax()}
    pcall(function() f:update() end)
    row.after_update = cont:contains(f)
    ctx.tick(30)
    row.after_ticks = cont:contains(f)
    row.age2 = f:getAge()
    rows[#rows + 1] = row
    pcall(function() cont:Remove(f) end)
  end
  so:getOptionByName("DaysForRottenFoodRemoval"):setValue(-1)
  ctx.emit({kind="rot_removal", rows=rows})
end)

ctx.emit({kind="ex1_done"})
