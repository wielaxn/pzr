-- dc4: lit items against the day length, microwave, cooking per world update, rotten removal at the threshold, floor items under removal.
local found = findContainers({counter=true, stove=true, microwave=true})
local sqf = freeSquare(true)
ctx.emit({kind="found", types=(function() local r = {} for k in pairs(found) do r[#r + 1] = k end table.sort(r) return r end)()})
so:getOptionByName("DaysForRottenFoodRemoval"):setValue(-1)
-- 1. lit items against the length of the day
local function drainRun(label, mpd, ticks)
  gt:setMinutesPerDay(mpd)
  local torch = instanceItem("Base.HandTorch"); bot:getInventory():AddItem(torch); torch:setActivated(true)
  local candle = instanceItem("Base.Candle"); bot:getInventory():AddItem(candle)
  local lit = pcall(function() candle:setActivated(true) end)
  local lighter = instanceItem("Base.Lighter"); bot:getInventory():AddItem(lighter)
  pcall(function() lighter:setActivated(true) end)
  local setup = {}
  if label == "torch_primary_candle_secondary" then bot:setPrimaryHandItem(torch); bot:setSecondaryHandItem(candle)
  elseif label == "candle_primary_torch_secondary" then bot:setPrimaryHandItem(candle); bot:setSecondaryHandItem(torch)
  else bot:setPrimaryHandItem(lighter); bot:setSecondaryHandItem(torch) end
  local items = {torch=torch, candle=candle, lighter=lighter}
  local last = {}
  for n, it in pairs(items) do last[n] = it:getCurrentUsesFloat() end
  ctx.emit({kind="drain4_start", label=label, mpd=mpd, u=last, act={torch=torch:isActivated(), candle=candle:isActivated(), lighter=lighter:isActivated()}, mult=gt:getMultiplier()})
  for k = 1, ticks do
    ctx.tick(1)
    for n, it in pairs(items) do
      local u = it:getCurrentUsesFloat()
      if u ~= last[n] then ctx.emit({kind="drain4", label=label, name=n, k=k, from=last[n], to=u, wa=gt:getWorldAgeHours()}); last[n] = u end
    end
  end
  bot:setPrimaryHandItem(nil); bot:setSecondaryHandItem(nil)
  bot:getInventory():Remove(torch); bot:getInventory():Remove(candle); bot:getInventory():Remove(lighter)
end
drainRun("torch_primary_candle_secondary", 30, 900)
drainRun("candle_primary_torch_secondary", 30, 900)
drainRun("lighter_primary_torch_secondary", 90, 900)
gt:setMinutesPerDay(90)

-- 2. the microwave
if found.microwave then
  local mw = found.microwave
  local steak = instanceItem("Base.Steak"); mw.cont:AddItem(steak)
  local function state(tag)
    local r = {kind="mw", tag=tag}
    pcall(function() r.act = mw.obj:Activated() end)
    pcall(function() r.timer = mw.obj:getTimer() end)
    pcall(function() r.cur = mw.obj:getCurrentTemperature() end)
    pcall(function() r.micro = mw.obj:isMicrowave() end)
    r.heat = steak:getHeat(); r.cook = steak:getCookingTime()
    ctx.emit(r)
  end
  state("start")
  pcall(function() mw.obj:setTimer(30) end); state("timer30")
  pcall(function() mw.obj:Toggle() end); state("toggled")
  pcall(function() mw.obj:setActivated(true) end); state("activated")
  ctx.tick(200); state("after200")
  ctx.tick(300); state("after500")
  pcall(function() mw.obj:setActivated(false) end)
  mw.cont:Remove(steak)
end

-- 3. cooking per world update in the oven at full heat: write every change of the cooking time
if found.stove then
  local st = found.stove
  local steak = instanceItem("Base.Steak"); st.cont:AddItem(steak)
  st.obj:setMaxTemperature(200); st.obj:setActivated(true)
  local last = steak:getCookingTime()
  local lastHeat = steak:getHeat()
  local prevK = 0
  for k = 1, 700 do
    ctx.tick(1)
    local c = steak:getCookingTime()
    if c ~= last then
      ctx.emit({kind="cookev", k=k, dk=k - prevK, d=c - last, cook=c, heat=steak:getHeat(), cur=st.obj:getCurrentTemperature(), wa=gt:getWorldAgeHours()})
      last = c; prevK = k
    end
  end
  -- stop heating: the oven cools, the food cools
  st.obj:setActivated(false)
  local c0 = steak:getCookingTime()
  for k = 1, 500 do
    ctx.tick(1)
    local c = steak:getCookingTime()
    if c ~= last then ctx.emit({kind="coolev", k=k, d=c - last, cook=c, heat=steak:getHeat(), cur=st.obj:getCurrentTemperature()}); last = c end
  end
  st.cont:Remove(steak)
end

-- 4. rotten removal at the threshold, containers and floor
local function rotTest(opt, offsets)
  so:getOptionByName("DaysForRottenFoodRemoval"):setValue(opt)
  local made = {}
  for _, dx in ipairs(offsets) do
    local x = opt + dx
    local f1 = instanceItem("Base.Apple"); found.counter.cont:AddItem(f1); f1:setAge(f1:getOffAgeMax() + x)
    local f2 = instanceItem("Base.Apple"); sqf:AddWorldInventoryItem(f2, 0.5, 0.5, 0); f2:setAge(f2:getOffAgeMax() + x)
    made[#made + 1] = {dx=dx, c=f1, f=f2, cgone=nil, fgone=nil}
  end
  for k = 1, 600 do
    ctx.tick(1)
    for _, m in ipairs(made) do
      if not m.cgone and not found.counter.cont:contains(m.c) then m.cgone = k end
      if not m.fgone and m.f:getWorldItem() == nil then m.fgone = k end
    end
  end
  local rows = {}
  for _, m in ipairs(made) do rows[#rows + 1] = {m.dx, m.cgone or -1, m.fgone or -1} end
  ctx.emit({kind="rot4", option=opt, rows=rows})
  for _, m in ipairs(made) do pcall(function() found.counter.cont:Remove(m.c) end); pcall(function() if m.f:getWorldItem() then m.f:getWorldItem():removeFromWorld(); m.f:getWorldItem():removeFromSquare() end end) end
end
rotTest(1, {-0.02, -0.001, 0, 0.001, 0.02})
rotTest(2, {-0.02, -0.001, 0, 0.001, 0.02})
-- 5. floor items under removal: when are they updated (ageing of a fresh apple on the floor)
so:getOptionByName("DaysForRottenFoodRemoval"):setValue(3)
local fl = instanceItem("Base.Apple"); sqf:AddWorldInventoryItem(fl, 0.5, 0.5, 0)
local lastA = fl:getAge()
for k = 1, 700 do
  ctx.tick(1)
  local a = fl:getAge()
  if a ~= lastA then ctx.emit({kind="floorev", k=k, d=a - lastA, wa=gt:getWorldAgeHours()}); lastA = a end
end
so:getOptionByName("DaysForRottenFoodRemoval"):setValue(-1)
ctx.emit({kind="dc4_done"})
