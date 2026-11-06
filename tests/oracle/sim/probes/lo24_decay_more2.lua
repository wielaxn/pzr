-- lo24: oven cooking rate against the clock, frozen state in a powered freezer, rotten food removal, vehicle trunk
local ctx = ...
local bot = ctx.player()
local cell = getCell()
local gt = getGameTime()
local so = getSandboxOptions()
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind="try", label=label, ok=ok, v=(type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local function findContainers(wanted)
  local found = {}
  for x = px - 40, px + 40 do for y = py - 40, py + 40 do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        for c = 0, o:getContainerCount() - 1 do
          local cont = o:getContainerByIndex(c)
          local t = cont:getType()
          if wanted[t] and not found[t] then found[t] = {cont=cont, obj=o, sq=sq} end
        end
      end
    end
  end end
  return found
end
local function jump(hours)
  local tod = gt:getTimeOfDay() + hours
  while tod >= 24 do tod = tod - 24; gt:setNightsSurvived(gt:getNightsSurvived() + 1) end
  gt:setTimeOfDay(tod)
end
local found = findContainers({stove=true, freezer=true, counter=true, fridge=true})
-- A: oven cooking progress per update at different clock speeds, default stove settings
if found.stove then
  local st = found.stove
  try("stove default", function() return "max=" .. tostring(st.obj:getMaxTemperature()) .. " cur=" .. tostring(st.obj:getCurrentTemperature()) end)
  st.obj:setActivated(true)
  for _, mpd in ipairs({90, 8, 3}) do
    gt:setMinutesPerDay(mpd)
    local steak = instanceItem("Base.Steak")
    st.cont:AddItem(steak)
    ctx.tick(300)  -- warm up
    local c0, t0, a0 = steak:getCookingTime(), gt:getTimeOfDay(), steak:getAge()
    local h0 = steak:getHeat()
    ctx.tick(200)
    ctx.emit({kind="cookrate", mpd=mpd, heat0=h0, heat1=steak:getHeat(), d_cook=steak:getCookingTime() - c0, d_tod=gt:getTimeOfDay() - t0, d_age=steak:getAge() - a0, cur=st.obj:getCurrentTemperature(), cooked=steak:isCooked()})
    st.cont:Remove(steak)
  end
  gt:setMinutesPerDay(90)
  st.obj:setActivated(false)
end
-- B: frozen state
if found.freezer then
  local f = instanceItem("Base.Steak")
  found.freezer.cont:AddItem(f)
  ctx.tick(10)
  jump(6); ctx.tick(100)
  ctx.emit({kind="frozen", age=f:getAge(), freezing=tostring(pcall(function() return f:isFreezing() end) and f:isFreezing()), ftime=tostring(pcall(function() return f:getFreezingTime() end) and f:getFreezingTime()), heat=f:getHeat(), temp=tostring(found.freezer.cont:getTemperature())})
  jump(6); ctx.tick(100)
  ctx.emit({kind="frozen", age=f:getAge(), ftime=tostring(pcall(function() return f:getFreezingTime() end) and f:getFreezingTime()), temp=tostring(found.freezer.cont:getTemperature())})
end
-- C: rotten food removal option
if found.counter then
  local cont = found.counter.cont
  local before = cont:getItems():size()
  so:getOptionByName("DaysForRottenFoodRemoval"):setValue(1)
  local fs = {}
  for i = 1, 3 do local f = instanceItem("Base.Steak"); cont:AddItem(f); f:setAge(f:getOffAgeMax() + 0.1 * i); fs[i] = f end
  ctx.emit({kind="rot0", n=cont:getItems():size() - before, offmax=fs[1]:getOffAgeMax(), ages={fs[1]:getAge(), fs[2]:getAge(), fs[3]:getAge()}})
  for k = 1, 4 do
    jump(12); ctx.tick(100)
    ctx.emit({kind="rot", k=k, n=cont:getItems():size() - before, ages={fs[1]:getAge(), fs[2]:getAge(), fs[3]:getAge()}, rotten=tostring(fs[1]:isRotten())})
  end
  so:getOptionByName("DaysForRottenFoodRemoval"):setValue(-1)
end
-- D: vehicle trunk
local vsq
for x = px - 12, px + 12 do for y = py - 12, py + 12 do
  local s = cell:getGridSquare(x, y, 0)
  if s and not vsq and s:isFree(false) and s:isOutside() then vsq = s end
end end
if vsq then
  local veh
  try("addVehicle", function()
    veh = addVehicleDebug("Base.CarNormal", IsoDirections.N, 0, vsq)
    return tostring(veh)
  end)
  if veh then
    ctx.tick(20)
    local trunk = veh:getPartById("TruckBed")
    local tc = trunk and trunk:getItemContainer()
    try("trunk", function() return tostring(trunk) .. " cont=" .. tostring(tc) .. " type=" .. tostring(tc and tc:getType()) end)
    if tc then
      local f = instanceItem("Base.Steak")
      tc:AddItem(f)
      ctx.tick(10)
      jump(6); ctx.tick(100)
      ctx.emit({kind="trunk", age=f:getAge(), temp=tostring(tc:getTemperature()), agefac=tostring(tc:getAgeFactor())})
    end
    try("remove vehicle", function() veh:permanentlyRemove() return "ok" end)
  end
end
