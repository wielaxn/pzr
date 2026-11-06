-- dc2: ageing, freezing, cooking, battery and rotten-food removal in the running world, with a correct clock (lib.lua setWorldAge).
-- Replaces the jumps of lo20 to lo24 (their clock moved backwards over 07:00). No pcall around anything that ticks.
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local found = findContainers({counter=true, fridge=true, freezer=true, bin=true, dresser=true, stove=true, microwave=true})
local names = {}
for t in pairs(found) do names[#names + 1] = t end
table.sort(names)
ctx.emit({kind="found", types=names, wa=gt:getWorldAgeHours()})
so:getOptionByName("FridgeFactor"):setValue(3)
local tracked = {}
local function track(label, cont, fn)
  local it = instanceItem(fn)
  cont:AddItem(it)
  tracked[#tracked + 1] = {label=label, item=it, last=it:getAge(), fz=-1}
  return it
end
for _, t in ipairs({"counter", "fridge", "freezer"}) do
  if found[t] then for _, fn in ipairs({"Base.Apple", "Base.Steak"}) do track(t .. ":" .. fn, found[t].cont, fn) end end
end
-- vehicle containers
local veh = VL.spawn(ctx, "Base.CarNormal")
ctx.emit({kind="veh", ok=veh ~= nil})
if veh then
  for _, id in ipairs({"TruckBed", "GloveBox", "SeatFrontLeft"}) do
    local part = veh:getPartById(id)
    local c = part and part:getItemContainer()
    ctx.emit({kind="vpart", id=id, has=c ~= nil, cap=c and c:getCapacity() or -1, type=c and c:getType() or "?"})
    if c then for _, fn in ipairs({"Base.Apple", "Base.Steak"}) do track("veh_" .. id .. ":" .. fn, c, fn) end end
  end
end
local fsq = freeSquare(true)
local floorBag
do
  for _, fn in ipairs({"Base.Apple", "Base.Steak"}) do
    local it = instanceItem(fn)
    fsq:AddWorldInventoryItem(it, 0.5, 0.5, 0)
    tracked[#tracked + 1] = {label="floor:" .. fn, item=it, last=it:getAge(), fz=-1}
  end
end
local function frz(it)
  local s = {}
  local function g(n, f) local ok, v = pcall(f); if ok then s[n] = v end end
  g("ft", function() return it:getFreezingTime() end)
  g("frozen", function() return it:isFrozen() end)
  g("freezing", function() return it:isFreezing() end)
  g("thawing", function() return it:isThawing() end)
  g("heat", function() return it:getHeat() end)
  return s
end
local function watch(phase, n)
  for k = 1, n do
    ctx.tick(1)
    for _, tr in ipairs(tracked) do
      local a = tr.item:getAge()
      local f = frz(tr.item)
      local fz = (f.ft or 0) * 1000 + (f.frozen and 1 or 0) + (f.freezing and 2 or 0) + (f.thawing and 4 or 0)
      if a ~= tr.last or fz ~= tr.fz then
        ctx.emit({kind="chg", phase=phase, label=tr.label, k=k, from=tr.last, to=a, f=f, wa=gt:getWorldAgeHours()})
        tr.last = a; tr.fz = fz
      end
    end
  end
  local row = {}
  for _, tr in ipairs(tracked) do row[tr.label] = tr.item:getAge() end
  ctx.emit({kind="ages", phase=phase, ages=row, wa=gt:getWorldAgeHours()})
end
watch("t0", 120)
jumpHours(6); ctx.emit({kind="jump", hours=6, wa=gt:getWorldAgeHours()}); watch("j6", 150)
jumpHours(24); ctx.emit({kind="jump", hours=24, wa=gt:getWorldAgeHours()}); watch("j24", 150)
-- power cut: the shut-off day is passed
local wa = gt:getWorldAgeHours()
so:getOptionByName("ElecShutModifier"):setValue(1)
ctx.emit({kind="powercut", wa=wa})
watch("cut", 200)
jumpHours(12); watch("cut_j12", 150)
so:getOptionByName("ElecShutModifier"):setValue(14)
ctx.emit({kind="powerback"})
watch("back", 200)
-- new items into the cold containers, freezing progress
local fresh = {}
for _, t in ipairs({"fridge", "freezer"}) do
  if found[t] then track(t .. "_new:Base.Apple", found[t].cont, "Base.Apple") end
end
watch("new", 300)
jumpHours(24); watch("new_j24", 150)
-- fridge factor options with a clean clock
for fv = 1, 6 do
  so:getOptionByName("FridgeFactor"):setValue(fv)
  if found.fridge then track("ff" .. fv .. ":fridge", found.fridge.cont, "Base.Bread") end
  jumpHours(6)
  watch("ff" .. fv, 60)
end
so:getOptionByName("FridgeFactor"):setValue(3)
-- rotten food removal: apples with age beyond the rotten age by x days, options 1, 2, 5, 10
local xs = {0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.8, 2.0, 2.2, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0}
local places = {}
places.counter = found.counter.cont
if found.fridge then places.fridge = found.fridge.cont end
local bag = instanceItem("Base.Bag_Schoolbag"); found.counter.cont:AddItem(bag)
places.bag = bag:getInventory()
tracked = {}
for _, opt in ipairs({-1, 1, 2, 5, 10}) do
  so:getOptionByName("DaysForRottenFoodRemoval"):setValue(opt)
  local made = {}
  for pname, cont in pairs(places) do
    for _, x in ipairs(xs) do
      local f = instanceItem("Base.Apple")
      cont:AddItem(f)
      f:setAge(f:getOffAgeMax() + x)
      made[#made + 1] = {p=pname, x=x, item=f, cont=cont, cooked=false}
    end
  end
  local fl = {}
  for _, x in ipairs(xs) do
    local f = instanceItem("Base.Apple"); fsq:AddWorldInventoryItem(f, 0.5, 0.5, 0); f:setAge(f:getOffAgeMax() + x)
    made[#made + 1] = {p="floor", x=x, item=f, cont=nil}
  end
  for _, x in ipairs({0.5, 1.5, 3.0}) do
    local f = instanceItem("Base.Steak"); found.counter.cont:AddItem(f); f:setAge(f:getOffAgeMax() + x); f:setCooked(true)
    made[#made + 1] = {p="counter_cooked_steak", x=x, item=f, cont=found.counter.cont}
  end
  ctx.tick(120)
  local gone = {}
  for _, m in ipairs(made) do
    local present
    if m.cont then present = m.cont:contains(m.item) else present = (m.item:getWorldItem() ~= nil) end
    local key = m.p
    gone[key] = gone[key] or {}
    gone[key][#gone[key] + 1] = {m.x, present and 1 or 0}
  end
  ctx.emit({kind="rotremoval", option=opt, gone=gone, wa=gt:getWorldAgeHours()})
  for _, m in ipairs(made) do pcall(function() if m.cont then m.cont:Remove(m.item) end end) end
end
so:getOptionByName("DaysForRottenFoodRemoval"):setValue(-1)
-- the torch battery, held lit by the connected player, with updates passing
local torch = instanceItem("Base.HandTorch")
bot:getInventory():AddItem(torch)
bot:setPrimaryHandItem(torch)
torch:setActivated(true)
local u0 = torch:getCurrentUsesFloat()
ctx.tick(300)
ctx.emit({kind="torch_held", u0=u0, u1=torch:getCurrentUsesFloat(), act=torch:isActivated(), wa=gt:getWorldAgeHours()})
jumpHours(1); ctx.tick(100)
ctx.emit({kind="torch_held_1h", u1=torch:getCurrentUsesFloat(), act=torch:isActivated()})
bot:setPrimaryHandItem(nil); bot:getInventory():Remove(torch)
-- cooking in the oven and the microwave
local function cookRun(name, st, foodsList, ticks, setup)
  local items = {}
  for _, fn in ipairs(foodsList) do
    local f = instanceItem(fn)
    st.cont:AddItem(f)
    items[#items + 1] = {fn=fn, item=f, cooked_at=nil, burnt_at=nil}
  end
  local setupOk, setupErr = pcall(setup)
  ctx.emit({kind="cook_setup", name=name, ok=setupOk, err=tostring(setupErr)})
  for k = 1, ticks do
    ctx.tick(1)
    for _, it in ipairs(items) do
      if not it.cooked_at and it.item:isCooked() then it.cooked_at = k end
      if not it.burnt_at and it.item:isBurnt() then it.burnt_at = k end
    end
    if k % 50 == 0 then
      local row = {}
      for _, it in ipairs(items) do row[#row + 1] = {fn=it.fn, heat=it.item:getHeat(), cook=it.item:getCookingTime(), cooked=it.item:isCooked(), burnt=it.item:isBurnt(), age=it.item:getAge()} end
      local cur, act = -1, false
      pcall(function() cur = st.obj:getCurrentTemperature(); act = st.obj:Activated() end)
      ctx.emit({kind="cook", name=name, k=k, cur=cur, act=act, items=row, tod=gt:getTimeOfDay(), mult=gt:getMultiplier()})
    end
  end
  for _, it in ipairs(items) do ctx.emit({kind="cookdone", name=name, fn=it.fn, min=it.item:getMinutesToCook(), burn=it.item:getMinutesToBurn(), cooked_at=it.cooked_at, burnt_at=it.burnt_at, final=it.item:getCookingTime()}) end
  for _, it in ipairs(items) do st.cont:Remove(it.item) end
end
local foodsList = {"Base.Acorn", "Base.Bacon", "Base.Chicken", "Base.Centipede", "Base.Steak", "Base.BagelPlain"}
if found.stove then
  local st = found.stove
  cookRun("oven200", st, foodsList, 2200, function() st.obj:setMaxTemperature(200); st.obj:setActivated(true) end)
  pcall(function() st.obj:setActivated(false) end)
  ctx.tick(300)
  local cur = -1; pcall(function() cur = st.obj:getCurrentTemperature() end)
  ctx.emit({kind="oven_cooldown", cur=cur})
  cookRun("oven100", st, {"Base.Steak", "Base.Acorn"}, 1500, function() st.obj:setMaxTemperature(100); st.obj:setActivated(true) end)
  pcall(function() st.obj:setActivated(false) end)
end
if found.microwave then
  local st = found.microwave
  cookRun("microwave", st, {"Base.Steak", "Base.Acorn", "Base.Bacon"}, 800, function() st.obj:setActivated(true); pcall(function() st.obj:setTimer(30) end) end)
  pcall(function() st.obj:setActivated(false) end)
end
ctx.emit({kind="dc2_done"})
