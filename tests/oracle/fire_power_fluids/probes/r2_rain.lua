-- r2: rain filling floor containers (rate per update, intensity, mixtures), fireplaces, a world radio's battery
local cm = getClimateManager()
local precip = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
local function setrain(v) if v <= 0 then precip:setEnableAdmin(false) else precip:setEnableAdmin(true); precip:setAdminValue(v) end end
local function putdown(t, sq, fill)
  local item = instanceItem(t)
  local fc = item:getFluidContainer()
  if fill then for _, f in ipairs(fill) do fc:addFluid(f[1], f[2]) end end
  pcall(function() sq:AddWorldInventoryItem(item, 0.5, 0.5, 0) end)
  return {item = item, fc = fc, t = t}
end
-- per update gain against the update multiplier, rain 1.0
setrain(1.0); ctx.tick(20)
local pot = putdown("Base.BucketLargeWood", OUT[20], nil)
local prev = pot.fc:getAmount()
for k = 1, 60 do
  ctx.tick(1)
  local a = pot.fc:getAmount()
  ctx.emit({kind = "raterow", k = k, gain = a - prev, mult = gt:getMultiplier(), amt = a})
  prev = a
end
-- intensity sweep: 100 updates each, fresh buckets
for i, v in ipairs({0.01, 0.03, 0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0}) do
  local b = putdown("Base.BucketLargeWood", OUT[20 + i], nil)
  setrain(v); ctx.tick(3)
  local a0 = b.fc:getAmount()
  ctx.tick(100)
  ctx.emit({kind = "sweep", rain = v, seen = cm:getRainIntensity(), gain = b.fc:getAmount() - a0, mult = gt:getMultiplier()})
  pcall(function() OUT[20 + i]:getWorldObjects() end)
end
-- what is already inside
setrain(0.5)
local mixes = {{"water", {{"Water", 2}}}, {"beer", {{"Beer", 2}}}, {"bleach", {{"Bleach", 2}}}, {"petrol", {{"Petrol", 2}}}, {"tainted", {{"TaintedWater", 2}}}, {"full", {{"Water", 20}}}}
local boxes = {}
for i, m in ipairs(mixes) do boxes[i] = putdown("Base.BucketLargeWood", OUT[40 + i], m[2]) end
ctx.tick(200)
for i, m in ipairs(mixes) do
  local fc = boxes[i].fc
  local row = {kind = "mixrain", name = m[1], amt = fc:getAmount(), prim = tostring(fc:getPrimaryFluid()), mixture = tostring(fc:isMixture()), tainted = tostring(fc:isTainted())}
  pcall(function() row.water = fc:getSpecificFluidAmount(Fluid.Get("Water")); row.tw = fc:getSpecificFluidAmount(Fluid.Get("TaintedWater")) end)
  ctx.emit(row)
end
setrain(0)
-- a roofed square: nothing falls
if INN[1] then
  local item = instanceItem("Base.BucketLargeWood"); local fc = item:getFluidContainer()
  pcall(function() INN[1]:AddWorldInventoryItem(item, 0.5, 0.5, 0) end)
  setrain(1.0); ctx.tick(100)
  ctx.emit({kind = "indoor", amt = fc:getAmount()})
  setrain(0)
end
-- an item in the player's bag does not collect
do
  local p = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), OUT[50]:getX() + 0.5, OUT[50]:getY() + 0.5, 0)
  local item = instanceItem("Base.BucketLargeWood"); p:getInventory():AddItem(item)
  setrain(1.0); ctx.tick(100)
  ctx.emit({kind = "carried", amt = item:getFluidContainer():getAmount()})
  setrain(0)
end
-- fireplaces made from tile sprites
local list = {{"fireplace", "crafted_01_26"}, {"brazier", "crafted_02_42"}, {"woodstove", "appliances_cooking_01_16"}, {"campfire", "camping_03_16"}}
local fps = {}
for i, e in ipairs(list) do
  local o, ok, err = make(e[2], OUT[60 + i * 3])
  ctx.emit({kind = "made", name = e[1], sprite = e[2], class = o and tostring(o:getObjectName()) or "nil", err = (not o) and tostring(err) or ""})
  if o then
    local w = {}
    for _, m in ipairs({"addFuel", "getFuelAmount", "useFuel", "getTemperature", "isSmouldering", "hasFuel", "isLit", "setLit", "extinguish", "setFuelAmount", "isTemperatureChanging", "Activated", "setActivated"}) do w[#w + 1] = m .. "=" .. type(o[m]) end
    ctx.emit({kind = "fpapi", name = e[1], v = table.concat(w, " ")})
    fps[#fps + 1] = {name = e[1], o = o, sq = OUT[60 + i * 3]}
  end
end
for _, f in ipairs(fps) do
  local o = f.o
  local row = {kind = "fp0", name = f.name}
  pcall(function() row.fuel = o:getFuelAmount() end)
  pcall(function() row.lit = tostring(o:isLit()) end)
  pcall(function() row.temp = o:getTemperature() end)
  pcall(function() o:addFuel(2) end)
  pcall(function() row.fuel2 = o:getFuelAmount() end)
  pcall(function() row.hasfuel = tostring(o:hasFuel()) end)
  ctx.emit(row)
end
-- light them and watch fuel, temperature and the heat the cell reports at distances
gt:setMinutesPerDay(8)
for _, f in ipairs(fps) do
  local o = f.o
  pcall(function() o:addFuel(10) end)
  pcall(function() o:setLit(true) end)
end
ctx.tick(5)
for step = 1, 12 do
  ctx.tick(60)
  for _, f in ipairs(fps) do
    local o = f.o
    local row = {kind = "fpt", name = f.name, step = step, tod = gt:getTimeOfDay()}
    pcall(function() row.fuel = o:getFuelAmount() end)
    pcall(function() row.lit = tostring(o:isLit()) end)
    pcall(function() row.temp = o:getTemperature() end)
    pcall(function() row.smoulder = tostring(o:isSmouldering()) end)
    pcall(function() row.fire = tostring(f.sq:haveFire()) end)
    local heat = {}
    for d = 0, 8 do
      local ok, v = pcall(function() return cell:getHeatSourceTemperature(f.sq:getX() + d, f.sq:getY(), 0) end)
      heat[#heat + 1] = ok and string.format("%.2f", v) or "e"
    end
    row.heat = table.concat(heat, " ")
    ctx.emit(row)
  end
end
gt:setMinutesPerDay(90)
-- a world radio with a battery
do
  local o = make("appliances_com_01_0", OUT[80])
  local dd
  if o then pcall(function() dd = o:getDeviceData() end) end
  ctx.emit({kind = "radio", made = tostring(o), dd = tostring(dd)})
  if dd then
    local row = {kind = "radio0"}
    for _, g in ipairs({"getPower", "getIsBatteryPowered", "getHasBattery", "getIsTurnedOn", "getUseDelta", "canBePoweredHere", "getIsPortable"}) do
      local ok, v = pcall(function() return dd[g](dd) end)
      row[g] = ok and (type(v) == "number" and v or tostring(v)) or "err"
    end
    ctx.emit(row)
    pcall(function() dd:setIsBatteryPowered(true) end)
    pcall(function() dd:setHasBattery(true) end)
    pcall(function() dd:setPower(1.0) end)
    pcall(function() dd:setIsTurnedOn(true) end)
    gt:setMinutesPerDay(8)
    for k = 1, 6 do
      ctx.tick(100)
      local row2 = {kind = "radiot", k = k, tod = gt:getTimeOfDay()}
      pcall(function() row2.power = dd:getPower() end)
      pcall(function() row2.on = tostring(dd:getIsTurnedOn()) end)
      ctx.emit(row2)
    end
    gt:setMinutesPerDay(90)
  end
end
setrain(0)
