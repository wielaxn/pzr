-- dc3: which foods the world brings up to date, the rotten-removal threshold at fine steps, drain of lit items, cooking against the multiplier.
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local found = findContainers({counter=true, fridge=true, freezer=true, stove=true})
local names = {}
for t in pairs(found) do names[#names + 1] = t end
table.sort(names)
ctx.emit({kind="found", types=names, wa=gt:getWorldAgeHours()})
so:getOptionByName("DaysForRottenFoodRemoval"):setValue(-1)
local veh = VL.spawn(ctx, "Base.CarNormal")
local bag = instanceItem("Base.Bag_Schoolbag"); found.counter.cont:AddItem(bag)
local sqf = freeSquare(true)
local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0)
local places = {counter=found.counter.cont, bag=bag:getInventory(), trunk=veh and veh:getPartById("TruckBed"):getItemContainer(), glove=veh and veh:getPartById("GloveBox"):getItemContainer(), pinv=p:getInventory(), botinv=bot:getInventory()}
if found.fridge then places.fridge = found.fridge.cont end
if found.freezer then places.freezer = found.freezer.cont end
local foods = {"Base.Apple", "Base.Bread", "Base.Cheese", "Base.Steak", "Base.TinnedBeans", "Base.Acorn", "Base.Egg"}
local tracked = {}
local function snap(it)
  local s = {}
  local function g(n, f) local ok, v = pcall(f); if ok then s[n] = v end end
  g("up", function() return it:shouldUpdateInWorld() end)
  g("heat", function() return it:getHeat() end)
  g("ft", function() return it:getFreezingTime() end)
  g("frozen", function() return it:isFrozen() end)
  g("cook", function() return it:getCookingTime() end)
  return s
end
local function add(label, cont, fn)
  local it = instanceItem(fn)
  if cont then cont:AddItem(it) end
  tracked[#tracked + 1] = {label=label, item=it, last=-1, key=""}
  return it
end
local pnames = {}
for k in pairs(places) do if places[k] then pnames[#pnames + 1] = k end end
table.sort(pnames)
for _, pn in ipairs(pnames) do for _, fn in ipairs(foods) do add(pn .. ":" .. fn, places[pn], fn) end end
for _, fn in ipairs(foods) do
  local it = instanceItem(fn); sqf:AddWorldInventoryItem(it, 0.5, 0.5, 0)
  tracked[#tracked + 1] = {label="floor:" .. fn, item=it, last=-1, key=""}
end
local function watch(phase, n)
  for k = 1, n do
    ctx.tick(1)
    for _, tr in ipairs(tracked) do
      local a = tr.item:getAge()
      local s = snap(tr.item)
      local key = tostring(s.up) .. "|" .. string.format("%.4f", s.heat or -1) .. "|" .. string.format("%.3f", s.ft or -1) .. "|" .. tostring(s.frozen)
      if a ~= tr.last or key ~= tr.key then
        ctx.emit({kind="chg", phase=phase, label=tr.label, k=k, d=(tr.last >= 0) and (a - tr.last) or 0, age=a, s=s})
        tr.last = a; tr.key = key
      end
    end
  end
  local row = {}
  for _, tr in ipairs(tracked) do row[tr.label] = tr.item:getAge() end
  ctx.emit({kind="ages", phase=phase, ages=row, wa=gt:getWorldAgeHours()})
end
watch("t0", 700)
jumpHours(6); ctx.emit({kind="jump", hours=6, wa=gt:getWorldAgeHours()}); watch("j6", 200)
-- manual catch-up of the stale ones
for _, tr in ipairs(tracked) do pcall(function() tr.item:updateAge() end) end
local row = {}
for _, tr in ipairs(tracked) do row[tr.label] = tr.item:getAge() end
ctx.emit({kind="ages", phase="after_updateAge", ages=row, wa=gt:getWorldAgeHours()})
-- the character's update
jumpHours(6)
p:update()
local row = {}
for _, tr in ipairs(tracked) do if string.find(tr.label, "pinv:", 1, true) then row[tr.label] = tr.item:getAge() end end
ctx.emit({kind="ages", phase="after_p_update", ages=row, wa=gt:getWorldAgeHours()})
watch("j6b", 200)

-- rotten removal at fine steps around N days
local function rotTest(opt, steps)
  so:getOptionByName("DaysForRottenFoodRemoval"):setValue(opt)
  local made = {}
  for _, x in ipairs(steps) do
    local f1 = instanceItem("Base.Apple"); found.counter.cont:AddItem(f1); f1:setAge(f1:getOffAgeMax() + x)
    local f2 = instanceItem("Base.Apple"); sqf:AddWorldInventoryItem(f2, 0.5, 0.5, 0); f2:setAge(f2:getOffAgeMax() + x)
    made[#made + 1] = {x=x, c=f1, f=f2}
  end
  local snaps = {}
  for _, t in ipairs({60, 120, 240, 480}) do
    ctx.tick(t - (snaps.last or 0)); snaps.last = t
    local row = {}
    for _, m in ipairs(made) do row[#row + 1] = {m.x, found.counter.cont:contains(m.c) and 1 or 0, (m.f:getWorldItem() ~= nil) and 1 or 0, m.c:getAge() - (m.c:getOffAgeMax() + m.x), m.f:getAge() - (m.f:getOffAgeMax() + m.x)} end
    ctx.emit({kind="rotfine", option=opt, t=t, rows=row})
  end
  for _, m in ipairs(made) do pcall(function() found.counter.cont:Remove(m.c) end); pcall(function() if m.f:getWorldItem() then m.f:getWorldItem():removeFromWorld(); m.f:getWorldItem():removeFromSquare() end end) end
end
rotTest(1, {-0.2, -0.05, -0.01, 0, 0.01, 0.05, 0.2})
rotTest(3, {-0.05, -0.01, 0, 0.01, 0.05})
rotTest(0, {-0.5, -0.01, 0, 0.01, 0.5})
so:getOptionByName("DaysForRottenFoodRemoval"):setValue(-1)

-- drain of lit items
local torch = instanceItem("Base.HandTorch"); bot:getInventory():AddItem(torch); bot:setPrimaryHandItem(torch); torch:setActivated(true)
local torch2 = instanceItem("Base.HandTorch"); bot:getInventory():AddItem(torch2); torch2:setActivated(true)
local torch3 = instanceItem("Base.HandTorch"); torch3:setActivated(true); sqf:AddWorldInventoryItem(torch3, 0.2, 0.2, 0)
local torch4 = instanceItem("Base.HandTorch"); found.counter.cont:AddItem(torch4); torch4:setActivated(true)
local candle = instanceItem("Base.Candle"); bot:getInventory():AddItem(candle); bot:setSecondaryHandItem(candle)
local lit = false
pcall(function() candle:setActivated(true); lit = candle:isActivated() end)
local lastu = {torch=torch:getCurrentUsesFloat(), torch2=torch2:getCurrentUsesFloat(), torch3=torch3:getCurrentUsesFloat(), torch4=torch4:getCurrentUsesFloat(), candle=candle:getCurrentUsesFloat()}
ctx.emit({kind="drain_start", u=lastu, candle_lit=lit})
local items = {torch=torch, torch2=torch2, torch3=torch3, torch4=torch4, candle=candle}
for k = 1, 1800 do
  ctx.tick(1)
  for name, it in pairs(items) do
    local u = it:getCurrentUsesFloat()
    if u ~= lastu[name] then ctx.emit({kind="drain", name=name, k=k, from=lastu[name], to=u, act=it:isActivated(), wa=gt:getWorldAgeHours()}); lastu[name] = u end
  end
end
ctx.emit({kind="drain_end", u=lastu})
jumpHours(1); ctx.tick(60)
local u2 = {}
for name, it in pairs(items) do u2[name] = it:getCurrentUsesFloat() end
ctx.emit({kind="drain_after_jump1h", u=u2})
bot:setPrimaryHandItem(nil); bot:setSecondaryHandItem(nil)
bot:getInventory():Remove(torch); bot:getInventory():Remove(torch2); bot:getInventory():Remove(candle)

-- cooking against the multiplier at full heat
if found.stove then
  local st = found.stove
  local steak = instanceItem("Base.Steak"); st.cont:AddItem(steak)
  st.obj:setMaxTemperature(200); st.obj:setActivated(true)
  ctx.tick(450)
  ctx.emit({kind="warm", heat=steak:getHeat(), cook=steak:getCookingTime(), cur=st.obj:getCurrentTemperature()})
  local baseMult = gt:getMultiplier()
  for _, fac in ipairs({1.0, 0.5, 2.0, 1.0}) do
    gt:setMultiplier(1.0); gt:setMultiplier(fac)
    local m = gt:getMultiplier()
    local c0 = steak:getCookingTime()
    ctx.tick(200)
    ctx.emit({kind="cookmult", fac=fac, raw=m, d=steak:getCookingTime() - c0, heat=steak:getHeat()})
  end
  gt:setMultiplier(1.0)
  gt:setMinutesPerDay(30)
  local c0 = steak:getCookingTime()
  ctx.tick(200)
  ctx.emit({kind="cookmpd30", d=steak:getCookingTime() - c0})
  gt:setMinutesPerDay(90)
  st.obj:setActivated(false)
  st.cont:Remove(steak)
end
ctx.emit({kind="dc3_done"})
