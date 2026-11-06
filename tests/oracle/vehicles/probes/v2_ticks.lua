-- V2: what changes in a spawned vehicle over server updates (parked, nobody near, key absent).
local ctx = ...
local bot = ctx.player()
local function snap(tag, veh)
  local t = {tag = tag, tick = ctx.ticks(), mass = veh:getMass(), eq = veh:getEngineQuality(), el = veh:getEngineLoudness(), ep = veh:getEnginePower(),
    bat = veh:getBatteryCharge(), gas = veh:getRemainingFuelPercentage(), maxs = veh:getMaxSpeed(), state = tostring(veh:getEngineState()),
    run = veh:isEngineRunning(), x = veh:getX(), y = veh:getY(), z = veh:getZ(), spd = veh:getCurrentSpeedKmHour(), init = veh:getInitialMass(), fudged = veh:getFudgedMass(),
    op = veh:isOperational(), drv = veh:isDriveable(), sim = veh:getCurrentSimulationLevel(), hl = veh:getHeadlightsOn(), alarm = veh:isAlarmed()}
  local n, inst = 0, 0
  for i = 0, veh:getPartCount() - 1 do local p = veh:getPartByIndex(i) n = n + 1 if p:getInventoryItem() then inst = inst + 1 end end
  t.parts = n t.installed = inst
  local eng = veh:getPartById("Engine")
  if eng then t.engcond = eng:getCondition() t.engitem = eng:getInventoryItem() and eng:getInventoryItem():getFullType() or "" end
  local gt = veh:getPartById("GasTank")
  if gt then t.tankcond = gt:getCondition() t.tankamt = gt:getContainerContentAmount() t.tankcap = gt:getContainerCapacity() end
  local b = veh:getPartById("Battery")
  if b then t.batcond = b:getCondition() t.batitem = b:getInventoryItem() and b:getInventoryItem():getFullType() or "" t.batdelta = b:getInventoryItem() and b:getInventoryItem():getCurrentUsesFloat() or -1 end
  ctx.emit(t)
end
local sq = getCell():getGridSquare(math.floor(bot:getX()) + 4, math.floor(bot:getY()), 0)
local veh = addVehicleDebug("Base.CarNormal", IsoDirections.N, nil, sq)
snap("t0", veh)
ctx.tick(1) snap("t1", veh)
ctx.tick(5) snap("t6", veh)
ctx.tick(50) snap("t56", veh)
ctx.tick(300) snap("t356", veh)
