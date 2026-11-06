-- V3: put a script-made driver in a spawned car and start the engine.
local ctx = ...
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local function snap(tag, veh)
  ctx.emit({tag = tag, tick = ctx.ticks(), state = tostring(veh:getEngineState()), run = veh:isEngineRunning(), started = veh:isEngineStarted(), starting = veh:isStarting(),
    bat = veh:getBatteryCharge(), gas = veh:getRemainingFuelPercentage(), rpm = veh:getEngineSpeed(), spd = veh:getCurrentSpeedKmHour(), thr = veh:getThrottle(),
    x = veh:getX(), y = veh:getY(), keys = veh:isKeysInIgnition(), hl = veh:getHeadlightsOn(), working = veh:isEngineWorking(), delay = veh:getStateEventDelayTimer(),
    drv = tostring(veh:getDriver())})
end
local sq = getCell():getGridSquare(math.floor(bot:getX()) + 4, math.floor(bot:getY()), 0)
local veh = addVehicleDebug("Base.CarNormal", IsoDirections.N, nil, sq)
ctx.tick(2)
local tank = veh:getPartById("GasTank")
try("fill", function() tank:setContainerContentAmount(tank:getContainerCapacity()) veh:transmitPartModData(tank) return tank:getContainerContentAmount() end)
local q = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
try("enter", function() return veh:enter(0, q) end)
ctx.tick(2)
try("driver", function() return tostring(veh:getDriver()) end)
try("seat", function() return tostring(veh:getSeat(q)) end)
try("q vehicle", function() return tostring(q:getVehicle()) end)
snap("before", veh)
try("keys", function() veh:setKeysInIgnition(true) return veh:isKeysInIgnition() end)
try("hotwired", function() veh:setHotwired(true) return veh:isHotwired() end)
try("tryStartEngine", function() return veh:tryStartEngine(false) end)
snap("after_call", veh)
for i = 1, 6 do ctx.tick(3) snap("w" .. i, veh) end
try("startEvent", function() return veh:startEvent() end)
snap("after_startEvent", veh)
for i = 1, 12 do ctx.tick(3) snap("x" .. i, veh) end
